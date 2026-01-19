use core::array;

use std::env;
use std::fs;

use anyhow::{Context, bail};

fn main() -> anyhow::Result<()> {
    let mut args = env::args_os();
    let exe = args.next().context("argv0 missing")?;
    let args = array::from_fn(|_| args.next());
    let (obj, out) = match args {
        [Some(obj), Some(out), None] => (obj, out),
        _ => bail!("Usage: {} OBJECT OUTPUT", exe.display()),
    };
    let obj = fs::read(&obj).with_context(|| format!("failed to read `{}`", obj.display()))?;
    let wasm = wasmify::translate(obj)?;
    fs::write(&out, wasm).with_context(|| format!("failed to write `{}`", out.display()))?;
    Ok(())
}
