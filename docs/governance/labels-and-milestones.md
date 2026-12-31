# Labels and milestones

**Status:** Proposed conventions.

## Label groups

Use GitHub's built-in labels where possible:

- `bug`: confirmed defect.
- `enhancement`: feature or improvement proposal.
- `documentation`: documentation-only change.
- `good first issue`: suitable for a first contribution after maintainer triage.
- `help wanted`: maintainer is explicitly seeking assistance.
- `question`: request for clarification.

Suggested future labels:

- `area:kernel`, `area:boot`, `area:memory`, `area:drivers`, `area:security`, `area:network`, `area:ui`, `area:website`.
- `priority:critical`, `priority:high`, `priority:normal`, `priority:low`.
- `status:needs-triage`, `status:blocked`, `status:in-progress`.
- `type:research`, `type:design`, `type:implementation`.

Only maintainers should apply priority and status labels. A label is metadata, not a promise of delivery.

## Milestones

Suggested initial milestones:

- **Foundation and public project setup:** documentation, legal review, brand, website and community process.
- **Lumina 0.1.0 planning:** scope freeze, architecture decisions, boot requirements and acceptance criteria.
- **Lumina 0.1.0 engineering:** UEFI boot path, early kernel initialization, serial output and QEMU smoke tests.

Create GitHub milestones only when scope and target dates are agreed. Do not attach speculative deadlines or imply that a milestone is a release commitment.
