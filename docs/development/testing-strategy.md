# Testing strategy

## Goals
Testing should catch regressions early and make claims about behavior auditable.

## Layers
1. Formatting, linting and static checks.
2. Unit tests for architecture-independent code.
3. Architecture-specific tests for CPU and boot behavior.
4. Integration tests for kernel/service interfaces.
5. Emulator tests using documented firmware and machine configurations.
6. Hardware tests recorded with exact device and firmware details.
7. Security tests, fuzzing and failure-injection where appropriate.

## Evidence
A test report should identify the commit, toolchain, configuration, command, result and relevant logs. A passing build is not proof of hardware compatibility or security.

## Current status
`make test` runs formatting, Clippy, unit tests for `kernel/core` and eight QEMU/OVMF boot tests (normal boot with preemption and ring 3 isolation checks, missing kernel and six deliberate faults, including the memory protections). See [BUILDING.md](BUILDING.md). No hardware tests, fuzzing or security tests exist yet.
