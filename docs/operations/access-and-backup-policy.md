# Lumina OS — access and backup operating policy

**Status:** operating baseline for the current founder-led project. This document does not prove that every control is configured.

## 1. Identity and access

- Each collaborator uses an individual account.
- Enable MFA on GitHub, Hostinger, Supabase and the primary email account.
- Do not share passwords or recovery codes in chat, issues, source files or email.
- Use the minimum permissions required for each role.
- Keep production and test credentials separate.
- Remove access promptly when a contributor leaves.
- Review collaborators, GitHub Apps and connected integrations monthly.
- Store recovery codes offline in a secure place.

## 2. Secrets

- Never commit API keys, service-role keys, passwords, private signing keys or .env files.
- Keep browser-exposed Supabase keys limited to publishable/anon keys protected by RLS.
- Keep service-role and secret keys server-side only.
- Rotate credentials after suspected exposure or loss of control.
- Use provider secret storage for CI and hosting.
- Review Git history, not only the current working tree, when investigating accidental secret publication.

## 3. Repository integrity

- Use pull requests for shared changes.
- Require CI checks before merge when repository settings allow it.
- Protect release tags and signing keys.
- Review third-party dependencies and update alerts.
- Keep release artifacts and checksums with the corresponding source commit.
- Do not distribute unsigned or untraceable system images as official releases.

## 4. Backups

Minimum backup targets:
- Git repository: hosted Git plus periodic independent mirror/export.
- Documentation and website source: Git plus reproducible build.
- Supabase schema: migration files in Git.
- Supabase user data: only after launch, with a tested provider backup/export plan.
- Signing keys: encrypted offline backup with restricted access.
- Hostinger website: source remains in Git; confirm provider backup availability and restore procedure.

## 5. Restore tests

A backup is not considered reliable until restoration has been tested. Record:
- date and operator;
- source backup and checksum;
- restored target;
- duration;
- data loss / recovery point;
- errors and corrective actions.

## 6. Incident response

For suspected compromise:
1. Stop using the affected credential or integration.
2. Revoke or rotate the credential using the provider.
3. Preserve relevant logs and timestamps.
4. Determine affected systems and data.
5. Restore from a known-good state if necessary.
6. Notify affected users or authorities where legally required.
7. Record the incident and corrective actions.

## 7. Current validation status

- [ ] MFA verified on every project account.
- [ ] Collaborator and app permissions reviewed.
- [ ] Supabase RLS and account flows tested.
- [ ] Hostinger backup/restore capability confirmed.
- [ ] Git mirror/export procedure tested.
- [ ] Secret scanning completed.
- [ ] Signing-key custody procedure established.

Do not describe the project as fully secured until these checks have evidence.
