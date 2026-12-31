# Lumina OS — pre-development checklist

This checklist covers preparation work that can be completed without buying a domain, incorporating a company, filing a trademark or purchasing services. A checked item must have evidence; an intention is not completion.

## Project identity
- [x] Working name selected: Lumina OS.
- [x] Initial visual direction and SVG assets created.
- [ ] Search identical and similar names in BOIP and EUIPO databases.
- [ ] Record search date, queries, classes and results.
- [ ] Confirm logo source files, authorship and permitted use.
- [ ] Decide whether to retain the working name after clearance.

## Public presence
- [x] Public GitHub organisation and repository.
- [x] Documentation site source.
- [ ] Verify the production site from a normal browser on desktop and mobile.
- [ ] Check every navigation link, page title, metadata and 404 route.
- [ ] Check contact and account forms end-to-end.
- [ ] Ensure no draft legal page is presented as final legal advice.
- [ ] Keep an explicit product status page distinguishing available, experimental, planned and unavailable features.
- [ ] Add a press/contact page only when the contact channel is monitored.

## Repository and engineering operations
- [x] Public repository and contribution guidance.
- [x] CI workflows exist.
- [ ] Verify latest Rust CI result and fix any failures.
- [ ] Verify documentation build and deployment after latest changes.
- [ ] Enable branch protection or repository rules requiring CI checks, if the connected GitHub permissions and plan allow it.
- [ ] Require pull requests for shared branches once external contributors join.
- [ ] Review default permissions and remove unnecessary write access.
- [ ] Add dependency update automation and review its pull requests.
- [ ] Run secret scanning and inspect commit history for accidentally committed credentials.
- [ ] Create a release checklist and backup/restore procedure.

## Accounts and data
- [x] Supabase project and initial schema files exist.
- [ ] Verify migration history against the actual Supabase database.
- [ ] Verify RLS is enabled and policies restrict each user's rows.
- [ ] Verify auth-user trigger behaviour and error handling.
- [ ] Test signup, confirmation, login, logout and password recovery.
- [ ] Test deletion/export requirements before collecting real user data.
- [ ] Keep service-role and secret keys server-side only.
- [ ] Confirm production environment variables are set without exposing their values.
- [ ] Do not collect unnecessary profile data.

## Legal and ownership preparation
- [x] Draft legal documents and data inventory exist.
- [ ] Decide the intended licence for each repository component.
- [ ] Remove any accidental licence declaration that has not been approved.
- [ ] Inventory third-party code, fonts, icons, images and dependencies.
- [ ] Record the provenance and rights status of the logo and other brand assets.
- [ ] Define who owns contributions and how contributor licensing will work.
- [ ] Review privacy and cookie behaviour against actual site telemetry and services.
- [ ] Finalise legal notices only after the legal operator and contact details are settled.
- [ ] Obtain Belgian legal/accounting review before incorporation or commercial activity.

## Company and finance preparation
- [x] One owner today; future partners are possible.
- [x] Belgian SRL identified as a possible future structure, not created.
- [ ] Draft business plan and market-validation questions.
- [ ] Prepare a cost inventory using actual quotes and free-tier limits.
- [ ] Prepare conservative/base/optimistic cash-flow scenarios.
- [ ] Contact hub.brussels 1819 for free first-line guidance.
- [ ] Decide whether and when to incorporate; do not imply that the company already exists.
- [ ] If forming an SRL, prepare the required financial plan with a qualified professional.

## Organisation and communication
- [x] Contribution and security-reporting guidance.
- [ ] Create a public project status update cadence.
- [ ] Create an internal task board using an existing free tool.
- [ ] Define maintainer roles and approval rights before accepting more contributors.
- [ ] Prepare a contributor onboarding path.
- [ ] Prepare an incident communication template.
- [ ] Create official social accounts only if they can be actively maintained.
- [ ] Do not create fake followers, fake testimonials or misleading launch announcements.

## Go / no-go gate

The project is ready to begin focused kernel implementation when:
- [ ] The project scope and first milestone are frozen.
- [ ] Repository CI is green on the current main commit.
- [ ] Build and test instructions work from a clean checkout.
- [ ] Licensing and contribution rules are explicit enough for external contributions.
- [ ] Secrets and production account configuration have been reviewed.
- [ ] The project website accurately describes what exists today.
- [ ] The founder accepts that the first milestone is a developer proof, not a consumer-ready OS.

## Evidence log

| Date | Item | Evidence / URL | Result |
|---|---|---|---|
| 2026-12-31 | GitHub repository exists | https://github.com/LuminaBelgium/lumina-os | Verified |
| 2026-12-31 | GitHub Pages deployment | Actions run 52992886801 | Success |
| Pending | Current Rust CI | Add current run URL | Not verified |
| Pending | Hostinger production site | Add browser test evidence | Not verified |
| Pending | Supabase RLS/auth tests | Add test evidence | Not verified |
