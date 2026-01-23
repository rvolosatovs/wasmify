use core::array;

use std::collections::HashMap;

use anyhow::{Context, anyhow, bail, ensure};
use object::macho::MH_TWOLEVEL;
use object::read::macho::{MachHeader, MachOFile, Nlist as _, Section};
use object::{Architecture, Endianness, Object, ObjectSection, ObjectSymbol, ReadRef, SymbolIndex};

use crate::aarch64;
use crate::aarch64::ImmExt as _;

/// Translates a Mach-O binary to a Wasm module.
pub fn translate<'data, Mach: MachHeader<Endian = Endianness>, R: ReadRef<'data>>(
    obj: &MachOFile<'data, Mach, R>,
) -> anyhow::Result<Vec<u8>> {
    let buf = obj.data();
    let endian = obj.endian();

    let mut dysymtab = None;
    let mut libs = Vec::default();
    let twolevel = obj.macho_header().flags(endian) & MH_TWOLEVEL != 0;
    if twolevel {
        libs.push(&[][..]);
    }
    let mut commands = obj.macho_load_commands()?;
    while let Some(command) = commands.next()? {
        if let Some(command) = command.dysymtab()? {
            dysymtab = Some(command);
        }
        if twolevel && let Some(dylib) = command.dylib()? {
            let name = command.string(endian, dylib.dylib.name)?;
            libs.push(name);
        }
    }

    let mut indirectsymoff = 0;
    let mut nindirectsyms = 0;
    let mut iundefsym = 0;
    let mut nundefsym = 0;
    if let Some(cmd) = dysymtab {
        indirectsymoff = cmd.indirectsymoff.get(endian);
        nindirectsyms = cmd.nindirectsyms.get(endian);
        iundefsym = cmd.iundefsym.get(endian);
        nundefsym = cmd.nundefsym.get(endian);
    }

    let mut text = None;
    let mut stubs = None;
    let mut got = None;
    for sec in obj.sections() {
        match (sec.segment_name(), sec.name()) {
            (Ok(Some("__TEXT")), Ok("__text")) => text = Some(sec),
            (Ok(Some("__TEXT")), Ok("__stubs")) => stubs = Some(sec),
            (Ok(Some("__DATA") | Some("__DATA_CONST")), Ok("__got")) => got = Some(sec),
            _ => {}
        }
    }
    let mut imports = HashMap::with_capacity(nundefsym as _);
    if let Some(stubs) = stubs
        && let Some(got) = got
    {
        let indirectsyms: &[u32] = buf
            .read_slice_at(indirectsymoff.into(), nindirectsyms as _)
            .ok()
            .context("failed to read indirect symbol table")?;

        let stub_indirect_sym_offset = stubs.macho_section().reserved1(endian) as usize;
        let stub_syms = &indirectsyms[stub_indirect_sym_offset..];

        let got_indirect_sym_offset = got.macho_section().reserved1(endian) as usize;
        let got_syms = &indirectsyms[got_indirect_sym_offset..];

        let buf = stubs.data()?;
        match obj.architecture() {
            Architecture::Aarch64 => {
                use bad64::{Op::*, Operand, Reg};

                let mut instrs = bad64::disasm(buf, stubs.address());

                for i in 0..nundefsym {
                    let sym_idx = i.checked_add(iundefsym).context("invalid symbol index")?;
                    ensure!(stub_syms.get(i as usize) == Some(&sym_idx));

                    let [adrp, ldr, br] = array::from_fn(|_| {
                        let ins = instrs.next().context("stub instruction missing")?;
                        ins.map_err(|err| anyhow!(err).context("failed to parse stub instruction"))
                    });
                    let adrp = adrp?;
                    let ldr = ldr?;
                    let br = br?;

                    const X16_OPERAND: Operand = Operand::Reg {
                        reg: Reg::X16,
                        arrspec: None,
                    };
                    match (
                        adrp.op(),
                        adrp.operands(),
                        ldr.op(),
                        ldr.operands(),
                        br.op(),
                        br.operands(),
                    ) {
                        (
                            ADRP,
                            [X16_OPERAND, Operand::Label(got_addr)],
                            LDR,
                            [
                                X16_OPERAND,
                                Operand::MemOffset {
                                    reg: Reg::X16,
                                    mul_vl: false,
                                    arrspec: None,
                                    offset: got_offset,
                                },
                            ],
                            BR,
                            [X16_OPERAND],
                        ) => {
                            let got_addr = got_addr.try_as_u64().context("invalid GOT address")?;
                            ensure!(got_addr == got.address());

                            let got_offset =
                                got_offset.try_as_u64().context("invalid GOT offset")?;
                            ensure!(got_offset % 8 == 0);
                            ensure!(got_syms.get((got_offset / 8) as usize) == Some(&sym_idx));

                            let sym = obj
                                .symbol_by_index(SymbolIndex(sym_idx as _))
                                .context("failed to lookup symbol by index")?;
                            let name = sym.name().context("failed to query symbol name")?;
                            if !twolevel {
                                bail!("unknown `{name}` symbol import")
                            }
                            let lib = sym.macho_symbol().library_ordinal(endian);
                            let lib = libs.get(usize::from(lib)).context("library not found")?;
                            imports.insert(adrp.address(), (*lib, name));
                        }
                        instrs => bail!("unexpected stub instructions `{instrs:?}`"),
                    }
                }
            }
            arch => bail!("Mach-O binaries with architecture {arch:?} not supported yet"),
        }
    }

    let text = text.context("`__text` not found")?;
    let addr = text.address();
    let buf = text.data().context("failed to get `__text` data")?;
    match obj.architecture() {
        Architecture::Aarch64 => {
            aarch64::translate(&mut imports, buf, addr, |imports, instructions, addr| {
                let (lib, name) = imports
                    .get(&addr)
                    .with_context(|| format!("unknown import at address `{addr}`"))?;
                match (*lib, *name) {
                    (b"/usr/lib/libSystem.B.dylib", "_printf") => {
                        eprintln!("TODO: call _printf");
                        Ok(instructions)
                    }
                    (b"/usr/lib/libSystem.B.dylib", "___sprintf_chk") => {
                        eprintln!("TODO: call __sprintf_chk");
                        Ok(instructions)
                    }
                    (lib, name) => bail!(
                        "unknown `{name}` symbol import from library `{}`",
                        String::from_utf8_lossy(lib)
                    ),
                }
            })
        }
        arch => bail!("Mach-O binaries with architecture {arch:?} not supported yet"),
    }
}
