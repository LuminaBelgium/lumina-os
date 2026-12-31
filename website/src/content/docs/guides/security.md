---
title: Security model
description: Security principles and planned controls.
---

# Security model

**This is a design target, not a claim that the controls are implemented.**

## Principles

- Least privilege for services and applications.
- Isolation between kernel, services and applications.
- Explicit capability-based access to protected resources.
- Secure boot and signed update concepts.
- Minimize data collection and make optional telemetry opt-in.
- Document vulnerabilities and coordinate remediation privately.

## Planned controls

The design considers sandboxing, per-application permissions, signed updates, key revocation, encryption, firewall controls and audit logging. Their scope and implementation will be documented as engineering work progresses.

## Reporting vulnerabilities

Do not publish exploitable vulnerability details in public issues. Follow the repository's SECURITY.md instructions and provide enough information to reproduce the issue safely.
