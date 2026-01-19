# [PoC] Wasmify

Experimental native binary -> Wasm translation tool.

Currently, only aarch64 Mach-O binaries are supported.

This cannot really do much and it's unlikely that it ever will, however this works (on an arm64 Mac):

```c
// hello.c

int main() { return 42; }
```

```shell
$ gcc hello.c

$ cargo run a.out a.wasm

$ wasmtime --invoke main a.wasm
42
```
