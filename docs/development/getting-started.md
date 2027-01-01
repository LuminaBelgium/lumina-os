# Development setup

## Host environment
The initial development host is Windows 10/11 with PowerShell, or a recent Linux distribution.

Install Git, Rust stable via rustup, an editor, and QEMU plus OVMF for later UEFI emulation.

## Clone
```powershell
git clone https://github.com/LuminaBelgium/lumina-os.git
cd lumina-os
```

## Build, test and run
See [BUILDING.md](BUILDING.md). `make test` runs every check, including the QEMU boot tests.

## Safe testing
Use QEMU for early boot experiments. Never test an experimental kernel as the host operating system or on a machine containing data you cannot afford to lose.

## Workflow
Create a focused branch, make a small reviewable change, run formatting/checks/tests, open a pull request with test evidence, and update docs when interfaces change.
