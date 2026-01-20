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
                    use mach::segment::{Section, Segment};

                    #[derive(Debug, Default)]
                    struct Binary<'a> {
                        text: Option<&'a Segment<'a>>,
                        pagezero: Option<&'a Segment<'a>>,
                        data_const: Option<&'a Segment<'a>>,
                        linkedit: Option<&'a Segment<'a>>,
                        data: Option<&'a Segment<'a>>,
                    }

                    let Binary { text, .. } =
                        obj.segments
                            .into_iter()
                            .fold(Binary::default(), |mut bin, seg| {
                                match seg.name() {
                                    Ok("__TEXT") => {
                                        bin.text = Some(seg);
                                    }
                                    Ok("__PAGEZERO") => {
                                        bin.pagezero = Some(seg);
                                    }
                                    Ok("__DATA_CONST") => {
                                        bin.data_const = Some(seg);
                                    }
                                    Ok("__LINKEDIT") => {
                                        bin.linkedit = Some(seg);
                                    }
                                    Ok("__DATA") => {
                                        bin.data = Some(seg);
                                    }
                                    _ => eprintln!(
                                        "skipping unknown segment `{}`",
                                        String::from_utf8_lossy(&seg.segname)
                                    ),
                                }
                                bin
                            });

                    let text = text.context("text segment not found")?;
                    let sections = text.sections().context("failed to extract text sections")?;

                    #[derive(Debug, Default)]
                    struct TextSegment<'a> {
                        text: Option<(Section, &'a [u8])>,
                        stubs: Option<(Section, &'a [u8])>,
                        stub_helper: Option<(Section, &'a [u8])>,
                        const_: Option<(Section, &'a [u8])>,
                        cstring: Option<(Section, &'a [u8])>,
                        unwind_info: Option<(Section, &'a [u8])>,
                        eh_frame: Option<(Section, &'a [u8])>,
                    }

                    let TextSegment { text, .. } =
                        sections
                            .into_iter()
                            .fold(TextSegment::default(), |mut seg, (sec, buf)| {
                                match sec.name() {
                                    Ok("__text") => {
                                        seg.text = Some((sec, buf));
                                    }
                                    Ok("__stubs") => {
                                        seg.stubs = Some((sec, buf));
                                    }
                                    Ok("__stub_helper") => {
                                        seg.stub_helper = Some((sec, buf));
                                    }
                                    Ok("__const") => {
                                        seg.const_ = Some((sec, buf));
                                    }
                                    Ok("__cstring") => {
                                        seg.cstring = Some((sec, buf));
                                    }
                                    Ok("__unwind_info") => {
                                        seg.unwind_info = Some((sec, buf));
                                    }
                                    Ok("__eh_frame") => {
                                        seg.eh_frame = Some((sec, buf));
                                    }
                                    _ => eprintln!(
                                        "skipping unknown text section `{}`",
                                        String::from_utf8_lossy(&sec.sectname)
                                    ),
                                }
                                seg
                            });

                    let (Section { addr, .. }, buf) = text.context("text section not found")?;
                    aarch64::translate(buf, addr)
                }
                ty => bail!("Mach-O binaries with CPU type {ty} not supported yet"),
            },
        },
        Object::Archive(_obj) => bail!("Unix archive objects not supported yet"),
        Object::Unknown(magic) => bail!("unknown magic: {magic:#x}"),
        _ => bail!("unknown object type"),
    }
}
