---
title: Community workflow
description: How to report issues and contribute to Lumina OS.
---

# Community workflow

Lumina is an early-stage project. Contributions should be focused, reviewable and supported by evidence.

## Issues

Use the bug report template for defects and the feature request template for proposals. Search existing issues first and keep each issue focused on one topic.

## Pull requests

1. Open an issue first for large architectural or security-sensitive changes.
2. Explain the problem, design and trade-offs.
3. Include tests or explain why they do not apply.
4. Update documentation and compatibility notes.
5. Wait for CI and maintainer review before merging.

## Review principles

Correctness and memory safety take priority. Unsafe Rust needs a documented safety argument. Architecture-specific code should remain isolated, and hardware support claims require reproducible evidence.

## Maintainers

The repository owner currently acts as the initial project maintainer. Additional maintainers and review responsibilities will be documented when appointed.

## Licensing

The project license and external contribution terms remain undecided. Do not assume source code or contributions are licensed for reuse or redistribution.
