# Lumina OS — project operating model

**Status:** proposed working rules for a founder-led project. These rules do not create employment, partnership or legal relationships.

## 1. Current organisation

Lumina is currently a founder-led project. There is one owner today. No co-founder, employee, contractor or legal entity should be implied unless a written agreement and the relevant legal steps exist.

### Roles as the project grows

| Role | Responsibility | Current status |
|---|---|---|
| Project owner | Direction, priorities, final project decisions | Active |
| Technical lead | Architecture and engineering quality | To be assigned/formalised |
| Kernel maintainers | Review and maintain kernel subsystems | Future |
| Website/documentation maintainer | Public information and docs | Founder-led |
| Security contact | Receive and coordinate private reports | Process documented; operational coverage to verify |
| Community moderators | Conduct and contributor support | Future |

One person may temporarily cover several roles. Avoid claiming a role is staffed when it is only planned.

## 2. Decision-making

- Product scope and release decisions are recorded in the decision log.
- Architecture changes require a short proposal explaining alternatives, risks and migration impact.
- Security-sensitive issues are handled privately until a fix or coordinated disclosure is ready.
- Public claims must match the current feature-status page.
- Contributors may propose changes; maintainers decide whether changes meet project standards.
- Commercial, legal and ownership decisions remain with the current owner until formal agreements state otherwise.

## 3. Work management

Every task should have:
- A clear problem statement.
- An owner or an explicit unassigned status.
- A priority and affected subsystem.
- Acceptance criteria.
- Test expectations.
- Dependencies and risks.
- A link to the relevant decision or issue.

Suggested priority levels:
- P0: security incident, data loss, release-blocking defect.
- P1: blocks the current milestone.
- P2: important but does not block the milestone.
- P3: improvement or future research.

Do not use priority labels to imply delivery dates.

## 4. Contribution workflow

1. Open an issue or discuss a substantial proposal first.
2. Keep changes focused and reasonably small.
3. Add tests or explain why tests are not practical.
4. Run formatting, linting and tests locally.
5. Submit a pull request with motivation, implementation notes and risks.
6. Obtain review from an authorised maintainer.
7. Merge only after required checks pass.
8. Update documentation and status pages when behaviour changes.

## 5. Meetings and reporting

A lightweight weekly review is sufficient while the project is small:
- What changed?
- What is blocked?
- What is the next verifiable outcome?
- Are there security, legal, cost or support risks?
- Do public status pages need updating?

A monthly public update should report shipped work, failed experiments, current limitations and next goals. Avoid vanity metrics.

## 6. Future partners and contributors

Before granting ownership, repository administration, access to production credentials or a commercial title:
- Verify identity and expected responsibilities.
- Agree on decision rights and time commitment.
- Document IP ownership and contribution licensing.
- Agree on confidentiality and security handling where appropriate.
- Define departure, inactivity and dispute processes.
- Use qualified Belgian legal advice for co-founder equity, vesting and company documents.

Never share personal passwords. Use individual accounts, least privilege and revocable access.

## 7. Access and security

- Use individual GitHub accounts with MFA.
- Give the minimum permissions required.
- Keep production secrets out of Git and issue trackers.
- Rotate any credential suspected of exposure.
- Review collaborators and integrations regularly.
- Keep a record of who can access production systems.
- Remove access promptly when a contributor leaves.

## 8. Status vocabulary

Use these labels consistently:
- **Implemented:** present in the repository and covered by evidence.
- **Experimental:** exists but is incomplete or not supported for production.
- **Planned:** approved direction, not implemented.
- **Under investigation:** being evaluated, no commitment.
- **Unavailable:** not currently provided.

This vocabulary applies to the kernel, desktop, cloud, compatibility and commercial services.
