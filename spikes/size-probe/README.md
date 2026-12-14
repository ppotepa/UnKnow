# Size probe

A throwaway program that measures what the platform surface of the game costs in a Rust binary. It is evidence for the size budget in [docs/FOUNDATION.md](../../docs/FOUNDATION.md#15-budgets), not part of the game.

## What it contains

One file, [src/main.rs](src/main.rs), with no external crates. It touches every platform surface the game needs:

- a Win32 window with a message loop and keyboard input;
- a 640×480 framebuffer of palette indexes, shown with `StretchDIBits` and scaled to the window;
- `waveOut` audio playing one second of a synthesized square wave;
- a worker thread with a channel, a child process and a loopback TCP request (the surface of the LLM adapters);
- `BinaryHeap`, `BTreeMap` and `format!` (what the simulation leans on).

`size-probe --frames N` exits with code 0 after N frames. Every variant below was run this way and exited 0.

## Results (2026-12-13)

Machine: Windows 10 x64. Stable is `rustc 1.99.0`; nightly is `rustc 1.96.0-nightly (2026-04-06)` with the `rust-src` component. All builds use the release profile in [Cargo.toml](Cargo.toml): `opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`, `strip = true`.

| # | Toolchain | C runtime | Size in bytes | Runs on a clean Windows 10 or later |
|---|---|---|---:|---|
| 1 | stable | dynamic (default) | 241,664 | no: needs `VCRUNTIME140.dll` |
| 2 | stable | static | 338,944 | yes |
| 3 | stable | hybrid | 263,168 | yes |
| 4 | nightly, rebuilt std | dynamic | 86,016 | no: needs `VCRUNTIME140.dll` |
| 5 | nightly, rebuilt std | static | 183,296 | yes |
| 6 | nightly, rebuilt std | hybrid | **94,208** | yes |

For comparison, the same window and framebuffer in Go 1.27 (no audio, no thread, no process) is 1,300,480 bytes after `-ldflags="-s -w"`. That measurement decided the language.

**Hybrid C runtime** means the small `vcruntime` part is linked statically and the Universal C Runtime is taken from the system, where it has been a Windows component since Windows 10. Variants 3 and 6 import only `USER32`, `GDI32`, `KERNEL32`, `WINMM`, `WS2_32`, `ntdll` and the `api-ms-win-crt-*` system libraries.

**Rebuilt std** means the standard library is compiled from source with size options, and a panic aborts at once without formatting a message.

gzip −9 of variant 3 is 130,533 bytes and of variant 5 is 97,792 bytes, so a compressed download is about half the size on disk.

## Reproduce

```sh
# 1: stable, dynamic C runtime
cargo build --release

# 3: stable, hybrid C runtime
RUSTFLAGS="-C target-feature=+crt-static -C link-arg=/NODEFAULTLIB:libucrt.lib -C link-arg=/DEFAULTLIB:ucrt.lib" \
  cargo build --release

# 6: nightly, rebuilt std, hybrid C runtime (needs: rustup component add rust-src --toolchain nightly)
RUSTFLAGS="-C target-feature=+crt-static -C link-arg=/NODEFAULTLIB:libucrt.lib -C link-arg=/DEFAULTLIB:ucrt.lib -Zunstable-options -Cpanic=immediate-abort" \
  cargo +nightly build --release -Z build-std=std,panic_abort -Z build-std-features=optimize_for_size \
  --target x86_64-pc-windows-msvc

target/release/size-probe.exe --frames 30   # exits 0
```

For variant 2 or 5 drop the two `link-arg` flags. For variant 4 drop `crt-static` as well.

## Limits of this measurement

- One machine, one compiler version each. The nightly flags are unstable and their spelling has already changed once: the older `-Z build-std-features=panic_immediate_abort` fails to compile `core` on this nightly.
- The probe has almost no logic. It gives the floor, not a forecast of the game's size.
- No executable packer was tried.
