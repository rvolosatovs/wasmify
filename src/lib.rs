mod aarch64;

use anyhow::{Context, bail};
use goblin::mach::Mach;
use goblin::{Object, mach};

/// Translates an object to a Wasm module.
pub fn translate(buf: impl AsRef<[u8]>) -> anyhow::Result<Vec<u8>> {
    let obj = Object::parse(buf.as_ref()).context("failed to parse object")?;
    match obj {
        Object::Elf(_obj) => bail!("ELF objects not supported yet"),
        Object::PE(_obj) => bail!("PE objects not supported yet"),
        Object::TE(_obj) => bail!("TE objects not supported yet"),
        Object::COFF(_obj) => bail!("COFF objects not supported yet"),
        Object::Mach(obj) => match obj {
            Mach::Fat(_obj) => bail!("fat Mach-O containers not supported yet"),
            Mach::Binary(obj) => match obj.header.cputype() {
                mach::cputype::CPU_TYPE_ARM64 => {
                    for seg in &obj.segments {
                        let Ok("__TEXT") = seg.name() else { continue };
                        let sections = seg.sections().context("failed to extract text sections")?;
                        for (sec, buf) in sections {
                            let Ok("__text") = sec.name() else { continue };
                            return aarch64::translate(buf, sec.addr);
                        }
                        bail!("text section not found")
                    }
                    bail!("text segment not found")
                }
                ty => bail!("Mach-O binaries with CPU type {ty} not supported yet"),
            },
        },
        Object::Archive(_obj) => bail!("Unix archive objects not supported yet"),
        Object::Unknown(magic) => bail!("unknown magic: {magic:#x}"),
        _ => bail!("unknown object type"),
    }
}
