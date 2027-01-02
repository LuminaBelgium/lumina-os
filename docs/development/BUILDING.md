# Building, testing and debugging

## Requirements (Debian/Ubuntu, or WSL2 on Windows)
```sh
sudo apt-get install qemu-system-x86 ovmf mtools make
```
Rust comes from [rustup](https://rustup.rs); `rust-toolchain.toml` selects the version, components and targets.

## Commands
| Command | Effect |
|---|---|
| `make prereqs` | list missing tools |
| `make kernel` / `make loader` | build one component |
| `make boot-image` | create `build/lumina.img` (FAT, UEFI removable-media layout) |
| `make run` | boot it in QEMU, serial on the terminal (Ctrl-C to quit) |
| `make debug` | same, paused, GDB server on `:1234` |
| `make test` | format, Clippy, unit tests, QEMU boot tests |
| `make clean` | remove build output |

Plain `cargo build` / `cargo test` cover `kernel/core` only: the loader and kernel need bare-metal targets. The website build is independent.

## Boot tests
`make boot-test` boots twelve images and checks serial output and QEMU exit status: a normal boot, a missing kernel, a missing init, a missing service, an invalid init, no display adapter, and six deliberate faults (invalid opcode, write to code, execution of data, null read, boot stack overflow, thread stack overflow). Logs are in `build/*.log`.

`make run` boots on serial only; `make ui-test` drives the desktop with emulated mouse and keyboard (needs Pillow). `make screenshot` (needs python3) captures the display. To watch it in a window: `QEMU_CONSOLE="-serial stdio -display gtk" make run`.

## Debugging
```sh
make debug                      # terminal 1
gdb target/x86_64-unknown-none/release/lumina-kernel -ex 'target remote :1234' -ex 'hbreak *0x200000' -ex c    # not yet tried
```

## Without rustup targets (distribution Rust packages)
With Ubuntu's `rustc-1.97 cargo-1.97 rust-1.97-src rust-1.97-clippy rustfmt-1.97 lld`, build the core libraries from source. This relies on `RUSTC_BOOTSTRAP` and is a fallback, not the reference setup.
```sh
export PATH=/usr/lib/rust-1.97/bin:$PATH RUSTC_BOOTSTRAP=1
export CARGO_TARGET_X86_64_UNKNOWN_NONE_LINKER=ld.lld CARGO_TARGET_X86_64_UNKNOWN_UEFI_LINKER=lld-link
make test TARGET_FLAGS="-Zbuild-std=core,alloc,compiler_builtins"
```
