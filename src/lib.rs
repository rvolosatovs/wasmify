mod aarch64;
mod mach;

use anyhow::{Context, bail};
use object::File;

/// Translates an object to a Wasm module.
pub fn translate(buf: impl AsRef<[u8]>) -> anyhow::Result<Vec<u8>> {
    let buf = buf.as_ref();
    let obj = File::parse(buf).context("failed to parse object")?;
    match obj {
        File::MachO32(obj) => mach::translate(&obj),
        File::MachO64(obj) => mach::translate(&obj),
        _ => bail!("unknown object type"),
    }
}
