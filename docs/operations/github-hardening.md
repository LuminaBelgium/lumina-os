# GitHub repository hardening checklist

**Status:** implementation guide. The repository owner must apply and verify the account-level settings in GitHub.

## 1. Protect the main branch

In the repository, open Settings → Rules → Rulesets and create a branch ruleset:

- Target branch: main.
- Require a pull request before merging.
- Require the CI workflow and documentation build checks after confirming the exact check names from successful runs.
- Require at least one approval only when a second authorised reviewer exists. Until then, document the single-maintainer exception rather than creating a rule that makes the repository impossible to maintain.
- Dismiss stale approvals when new commits are pushed.
- Require conversation resolution.
- Block force pushes and branch deletion.
- Do not require signed commits until the owner has configured signing and tested the workflow.
- Keep an administrator recovery path and document how to disable or amend a broken ruleset.

After saving, inspect the ruleset and test it with a harmless pull request. Confirm that direct pushes to main are blocked and that the required checks are correctly recognised.

## 2. Collaborators and applications

- Review organisation and repository collaborators.
- Remove unknown or inactive accounts.
- Use the minimum role needed; reserve Admin for the owner.
- Review installed GitHub Apps and their repository access.
- Keep workflow permissions minimal. Workflows that only build documentation should not receive write permissions.
- Use individual accounts and MFA; never share passwords or recovery codes.
- Review deploy keys, personal access tokens and webhooks.

## 3. Actions and secrets

- Keep credentials in GitHub Actions secrets or the relevant hosting provider's secret store, never in source files or issue comments.
- Enable secret scanning and push protection if available on the current GitHub plan.
- Enable Dependabot alerts and security updates where supported.
- Keep dependency review enabled for pull requests where available.
- Pin third-party Actions to immutable commit SHAs when practical, and review updates.
- Rotate any credential suspected of exposure and inspect recent workflow logs.

## 4. Discussions and repository discovery

If a public community forum is wanted, enable Settings → General → Features → Discussions and create categories such as Announcements, General, Ideas and Q&A. Keep security reports out of Discussions; direct them to the private reporting route in SECURITY.md.

Add concise repository topics, for example: operating-system, osdev, rust, kernel, uefi, microkernel, x86-64, arm64. Remove any topic that no longer accurately describes the repository.

## 5. Backup and recovery

- Keep the canonical source in GitHub and maintain a separate backup of important release artifacts and project records.
- Document who controls organisation recovery and hosting account recovery.
- Test restoring a clone from GitHub and restoring a tagged release artifact.
- Keep Supabase backups and recovery settings separate from GitHub backups.
- Record the date, person and result of each restore test.

## 6. Current verification record

At the last repository inspection on 2026-12-31:
- Repository is public and issues are enabled.
- GitHub Discussions is disabled.
- No repository ruleset was returned by the available read endpoint.
- The branch-protection read endpoint returned 403 to the connected integration, so classic branch protection could not be independently inspected.
- Repository metadata reported no declared licence.
- Repository topics were empty.

The connected GitHub integration used for this review can read repository state and create source changes, but does not expose a repository-settings write action for branch rules, Discussions, topics, or licence metadata. Complete those settings in the GitHub web interface and record the result here.
