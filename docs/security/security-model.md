# Security model

Security requirements are design goals until implemented and independently tested.

## Core principles
- Least privilege for processes, services, and drivers.
- Isolation between kernel and user-space components.
- Explicit capabilities for sensitive resources.
- Secure defaults and understandable permission prompts.
- Signed update metadata and packages.
- Reproducible build inputs and protected release credentials.
- Audit logs for security-relevant events.
- Telemetry disabled by default.

## Threat-model work required
Document assets and trust boundaries, attacker assumptions, boot-chain and key-management risks, IPC spoofing and denial-of-service risks, driver compromise, and update rollback/key-revocation procedures before making public security claims.

Do not publish exploitable vulnerability details in public issues. Follow SECURITY.md.
