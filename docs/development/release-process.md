# Release process

## Release principles
Lumina releases must be traceable, reproducible where practical, and accompanied by honest notes. A version number is not proof of stability.

## Proposed stages
- **Development snapshots:** frequent, potentially breaking builds for contributors.
- **Alpha:** early public testing; major gaps and regressions are expected.
- **Beta:** feature scope is more stable, with focused compatibility and reliability testing.
- **Stable:** only after release criteria are met and support expectations are published.
- **LTS:** a possible future support track; duration and eligibility remain undecided.

## Required release material
Each public release should include:
- Version and publication date.
- Supported architectures and known tested environments.
- Installation and recovery instructions.
- Added, changed and removed functionality.
- Known issues and security advisories.
- Checksums and cryptographic signatures for distributed artifacts.
- Upgrade and rollback guidance.

## Release approval
A release must not be described as stable until the maintainers have documented test evidence, unresolved critical issues, update/recovery behavior and support scope.
