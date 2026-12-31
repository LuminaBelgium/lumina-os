# Development setup

## Host environment
The initial development host is Windows 10/11 with PowerShell, or a recent Linux distribution.

Install Git, Rust stable via rustup, an editor, and QEMU plus OVMF for later UEFI emulation.

## Clone
```powershell
git clone https://github.com/LuminaBelgium/lumina-os.git
cd lumina-os
```

## Current Rust checks
```powershell
rustup update stable
rustup component add rustfmt clippy
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

These checks validate the starter Rust workspace only. They do not produce a bootable operating system.

## Safe testing
Use QEMU for early boot experiments. Never test an experimental kernel as the host operating system or on a machine containing data you cannot afford to lose.

## Workflow
Create a focused branch, make a small reviewable change, run formatting/checks/tests, open a pull request with test evidence, and update docs when interfaces change.
