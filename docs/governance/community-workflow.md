# Community workflow

**Status:** Initial operating policy, subject to maintainer review.

## Issues

Use the bug report template for defects and the feature request template for proposals. Search existing issues first. Keep one issue focused on one problem or proposal. Add reproducible steps and sanitized logs where relevant.

## Pull requests

1. Open an issue first for large architectural or security-sensitive changes.
2. Keep pull requests focused and explain design trade-offs.
3. Include tests or explain why tests are not applicable.
4. Update docs and compatibility notes.
5. Wait for CI and maintainer review before merging.

## Review principles

- Correctness and memory safety take priority over speed of delivery.
- Unsafe Rust requires a documented safety argument.
- Architecture-specific code must remain isolated.
- New dependencies need a clear justification.
- Hardware support claims require reproducible evidence.

## Maintainers and authority

The repository owner currently acts as the initial project maintainer. Additional maintainers and review responsibilities must be explicitly appointed and documented. No team or reviewer availability is implied by these policies.

See [maintainer onboarding](maintainer-onboarding.md) for appointment, least-privilege access, review, security escalation, periodic access review and offboarding checklists.

## Licensing

The project license and external contribution terms remain undecided. Until they are published, do not assume that source code or contributions are licensed for reuse or redistribution. This policy must be resolved before accepting substantial third-party code.
