# Lumina OS

**A modern, secure, modular operating system developed from scratch.**

Lumina is an independent operating-system project focused on security, modularity, maintainability, and a polished user experience.

> **Project status:** early development. A UEFI loader and a minimal kernel boot in QEMU; there is no release and no usable operating system yet. The initial implementation target is x86_64 with UEFI; ARM64 and RISC-V are planned architecture targets.

## Project goals

- Build a hybrid microkernel architecture with isolated user-space services.
- Prioritize x86_64 + UEFI for the first bootable milestone.
- Use Rust `no_std` for core kernel components, with C and assembly where appropriate.
- Establish reproducible builds, automated checks, and emulator-based testing.
- Design security around least privilege, capability-oriented access, and signed updates.
- Keep the core development process open and documented.

## Current status

Lumina is not production-ready and must not be used as a host operating system. The repository contains a UEFI x86_64 loader, a small Rust kernel (serial log, exceptions, timer interrupt, W^X paging, frame allocator, heap, preemptive kernel threads, isolated ring 3 processes with a first system call ABI), boot tests and project documentation. Milestones will be marked complete only when their implementation and tests exist.

See [the roadmap](docs/roadmap/0.1.0.md) for the initial milestones and [the architecture overview](docs/architecture/overview.md) for the proposed design. For pre-development readiness, consult the [business plan](docs/strategy/business-plan-draft.md), [pre-development checklist](docs/strategy/pre-development-checklist.md), [brand clearance log](docs/brand/name-clearance-log.md), and [legal/IP dossier](docs/legal/README.md).

The kernel draws its own boot screen ([details](docs/kernel/GRAPHICS.md)), loads `init` from ELF64 ([details](docs/kernel/USERSPACE.md)) and has no desktop yet ([plan](docs/desktop/ARCHITECTURE.md)). QEMU only.

## Repository layout

```text
.
├── boot/uefi/            # UEFI x86_64 loader
├── kernel/core/          # Architecture-independent no_std code (BootInfo, ELF reader)
├── kernel/arch/x86_64/   # x86_64 kernel
├── tools/                # Image build and QEMU test scripts
├── website/              # React site, independent from the kernel build
├── docs/                 # Project, architecture, security and development docs
└── Makefile
```

## Quick start

```sh
make prereqs   # check tools
make run       # build and boot in QEMU (serial output in the terminal)
make test      # lint, unit tests, boot tests
```

Details: [BUILDING.md](docs/development/BUILDING.md) and [BOOT_PROCESS.md](docs/kernel/BOOT_PROCESS.md).

## Further reading

1. [Project vision](docs/vision/project-vision.md)
2. [Architecture overview](docs/architecture/overview.md)
3. [Security model](docs/security/security-model.md)
4. [Roadmap for 0.1.0](docs/roadmap/0.1.0.md)
5. [Development guide](docs/development/getting-started.md)

## Contributing

Contributions are welcome. Please read the contribution guide before opening a pull request. Please read [CONTRIBUTING.md](.github/CONTRIBUTING.md) and open an issue before starting large changes.

## Security

Please do not report exploitable vulnerabilities in public issues. Follow [SECURITY.md](SECURITY.md).

## License

The project license has not yet been selected. Until a license is added, all rights are reserved by default. Do not assume that the source is available for redistribution or commercial reuse.

## Disclaimer

Lumina is an experimental operating-system project under active design. Features described in documentation are goals, not claims of implemented functionality.
