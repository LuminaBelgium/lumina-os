---
title: Testing strategy
description: How Lumina intends to validate changes.
---

# Testing strategy

Testing will progress from formatting and static checks to unit tests, architecture-specific tests, emulator integration and documented hardware validation.

Every meaningful test result should identify the commit, toolchain, configuration, command and outcome.

The current repository has basic Rust CI checks. A bootable image and QEMU boot tests do not yet exist.
