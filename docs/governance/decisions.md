# Architecture decision log

| Topic | Current direction | Status |
|---|---|---|
| Project name | Lumina OS | Confirmed |
| Development model | From scratch | Confirmed |
| Kernel | Hybrid microkernel | Confirmed direction |
| First boot target | UEFI x86_64 | Confirmed direction |
| Other architectures | ARM64, then RISC-V | Planned |
| Main kernel language | Rust no_std | Confirmed direction |
| Supporting languages | C and assembly where justified | Direction |
| Desktop | Native Lumina environment | Planned |
| Boot loader | Own UEFI loader built on the `uefi` crate | Accepted (ADR 1) |
| License | Not selected | Open |
| LTS policy | Not finalized | Open |
| Distribution model | To be defined | Open |

For significant changes, propose context, alternatives, security impact, compatibility impact, and migration plan. Record accepted decisions here.

## ADR 1: own UEFI loader

- **Context:** the first milestone needs to load a Rust ELF kernel on x86_64 UEFI.
- **Alternatives:** GRUB (mature, but Multiboot2 adds a second protocol and GPL-3.0 code to ship); Limine (small and capable, but an external C loader and its own protocol); an own loader on the `uefi` crate.
- **Decision:** own loader. The hand-over is our versioned `BootInfo`, and the same `uefi` crate targets AArch64.
- **Security impact:** we own kernel-image validation (`kernel/core/src/elf.rs`). No signature verification or Secure Boot yet.
- **Dependencies:** `uefi` is MIT OR Apache-2.0; its `ucs2` dependency is MPL-2.0 (file-level copyleft).
- **Migration:** a different loader only has to produce `BootInfo`.
