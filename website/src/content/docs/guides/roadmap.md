---
title: Roadmap
description: The initial development milestones for Lumina 0.1.0.
---

# Roadmap

Lumina 0.1.0 is an early development milestone, not a production-ready operating system.

## Project foundation

- Public repository and initial documentation.
- Contribution and security policies.
- Validate CI and documentation builds.
- Decide license and governance process.

## Bootable x86_64 foundation

- Define a versioned BootInfo ABI.
- Build a minimal UEFI loader.
- Enter a documented kernel entry point.
- Establish serial logging and panic handling.
- Boot under QEMU/OVMF in CI.
- Add smoke tests and reproducible build instructions.

## Kernel primitives

- Physical and virtual memory management.
- Interrupt and exception handling.
- Timer and basic preemptive scheduling.
- Initial user/kernel boundary.
- IPC prototype with tests.

## User-space services

- Service manager prototype.
- First isolated driver or service.
- Storage and filesystem service design.
- Network service design.

A milestone is complete only when code is merged, automated checks pass and behavior is documented.
