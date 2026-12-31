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
The repository has a basic Rust workspace and CI workflow. A bootable image and QEMU boot tests do not yet exist.
