# Lumina OS — maintainer onboarding

**Status:** operating checklist for future appointments. No additional maintainer is currently implied.
**Authority:** the project owner appoints maintainers and approves access.

## 1. Before appointment

- Confirm the person's identity and GitHub account.
- Agree on the subsystem and responsibilities in writing.
- Explain that maintainer status does not automatically grant company ownership, employment status or IP rights.
- Confirm that contribution terms and repository licensing are approved before accepting substantial third-party contributions.
- Agree on expected availability, review scope and escalation route.
- Record the appointment and date in the maintainers register.

## 2. Minimum onboarding

- Read the Code of Conduct, CONTRIBUTING guide, security policy and project operating model.
- Understand the current implemented / experimental / planned / unavailable status vocabulary.
- Review the architecture and decision log for the assigned subsystem.
- Set up an individual GitHub account with MFA.
- Use an individual account; never share passwords, recovery codes or API tokens.
- Receive the least repository permission required for the role.
- Confirm that production secrets are not needed for ordinary code review.
- Complete one supervised issue triage or pull-request review before receiving broader authority.

## 3. Permission model

| Responsibility | Suggested access |
|---|---|
| Community helper | Triage only |
| Documentation contributor | Write through pull requests |
| Subsystem maintainer | Maintain only where necessary; review and merge under project rules |
| Repository administrator | Owner-only unless an explicit operational need is approved |
| Production service operator | Separate, named access with MFA and documented recovery |

Do not grant organisation owner or production administrator access merely as a courtesy. Review GitHub App installations and connected services separately from human collaborator access.

## 4. Pull-request review checklist

- Is the change in scope and linked to an issue or decision?
- Are tests present and passing?
- Does CI pass on the proposed commit?
- Are unsafe Rust blocks documented with a safety argument?
- Are architecture-specific assumptions isolated?
- Are dependencies justified and licences compatible?
- Are security, privacy and data-loss implications considered?
- Are user-facing claims and documentation updated?
- Does the change preserve the project's stated compatibility and release policy?

A reviewer must not approve their own change when another authorised reviewer is available. Until more maintainers exist, the project owner records the single-maintainer exception.

## 5. Security escalation

- Suspected vulnerability: follow SECURITY.md and keep details out of public issues.
- Exposed credential: revoke or rotate it immediately, then review logs and access.
- Production outage or data loss: stop risky deployments, preserve evidence and notify the project owner.
- Conflict of interest or conduct concern: escalate privately to the project owner or the documented alternative contact if one is later appointed.

The published security email must be actively monitored before the project advertises a response-time commitment.

## 6. Periodic access review

At least quarterly, and whenever someone leaves:

- Review collaborators, teams, deploy keys, tokens and GitHub App installations.
- Remove access that is no longer needed.
- Confirm MFA and recovery ownership.
- Check that no secrets are present in repository history or build artifacts.
- Confirm backups and restore instructions are current.
- Record the date, reviewer and findings without storing secrets.

## 7. Offboarding

- Revoke repository, hosting, Supabase and other service access.
- Revoke or rotate any credentials the person could access.
- Transfer issue ownership and documentation.
- Confirm return or deletion of project data where applicable.
- Record the effective date and completed access review.
- Handle IP, confidentiality and compensation matters under the applicable written agreements and Belgian law.

## 8. Current staffing statement

The project currently has one owner. Technical lead, kernel maintainers, moderators and security responders are future roles, not staffed positions. Do not publish a team page implying otherwise.
