# Lumina OS — pre-launch readiness status

**Review date:** 2026-12-31  
**Purpose:** one factual view of the preparation work before kernel implementation.  
**Important:** a document or configuration file being present does not prove that a service or legal obligation is operationally validated.

## 1. Identity, domain and brand

**Status: working identity chosen; legal clearance and domain decision remain open.**

- [x] Working name Lumina OS retained by the project owner.
- [x] Logo variants and brand guide are in the repository.
- [x] Hostinger domain availability was checked.
- [x] A preliminary naming-risk log was recorded.
- [ ] Complete BOIP and EUIPO/TMview similarity searches.
- [ ] Confirm logo provenance and rights.
- [ ] Purchase and connect a custom domain after clearance.

Domain snapshot from 2026-12-31: luminaos.be, .org and .dev were reported available; .com, .net and .io unavailable; .eu available with eligibility restrictions. No domain was bought or reserved. See docs/brand/name-clearance-log.md. The project owner's decision to retain Lumina as the working name does not establish trademark availability.

## 2. Legal dossier and intellectual property

**Status: drafts prepared; finalisation requires missing facts and professional review.**

- [x] Legal notice, privacy, cookies, terms, trademark and cloud-service drafts.
- [x] IP asset register and contributor terms preparation draft.
- [x] Founders' agreement outline.
- [x] Third-party notices and data inventory.
- [ ] Verify the actual legal operator disclosure requirements and address.
- [ ] Complete third-party asset and dependency licence inventory.
- [ ] Approve and publish software and documentation licences.
- [ ] Choose DCO or CLA and publish approved contribution terms.
- [ ] Complete logo provenance and name clearance.
- [ ] Have Belgian counsel review publication and future company documents.
- [ ] If/when forming an SRL, prepare the required financial plan and transfer IP in writing.

No SRL exists. No trademark is registered by the project. The project-wide software licence remains undecided. Drafts are not final contracts or legal advice.

## 3. Website and digital services

**Status: Hostinger build and publication succeeded; live browser and account-flow validation remain open.**

- [x] Astro/Starlight site and documentation.
- [x] Hostinger Git deployment configuration.
- [x] Hostinger build completed successfully on 2026-12-31 from main commit cfd458c24dd9ef44aded8c06f8f5a21d9a0fdb2c.
- [x] Build generated 33 static pages, including the account page and all current guide routes.
- [x] Hostinger published the generated output to public_html and restarted the application.
- [x] Hostinger dependency scan after the deployment returned an empty findings list.
- [x] Hostinger site is enabled; SSL active and HTTPS redirection enabled in the last account inspection.
- [ ] Verify homepage, documentation routes and account page in a normal browser.
- [ ] Verify mobile layout, forms, links, metadata and accessibility.
- [ ] Confirm the actual Hostinger plan, contract, processing terms and data location.
- [ ] Verify contact mailbox and custom domain after purchase.

The browser/web access path available during this review could not open the public Hostinger URL. A successful build and publication are confirmed, but an external HTTP/browser smoke test is not.

## 4. GitHub, Supabase and account security

**Status: CI and dependency controls are in place; repository administration and Supabase validation remain open.**

- [x] Public repository, CI and documentation workflows.
- [x] Rust CI and documentation build were previously verified green on the latest recorded main commit.
- [x] Dependabot configuration for Cargo, npm and GitHub Actions.
- [x] Website lockfile committed; CI and documentation/Pages workflows use npm ci.
- [x] Astro/Starlight dependency upgrade merged; CI npm audit reported zero findings.
- [x] Hostinger build completed and its post-deploy dependency scan returned no findings.
- [x] Security reporting and contribution guidance.
- [x] Supabase migration and browser client source.
- [ ] Configure branch protection / ruleset; no ruleset was found and branch protection could not be inspected with the available integration permissions.
- [ ] Enable GitHub Discussions if the project wants a public community forum.
- [ ] Add repository topics for discoverability.
- [ ] Decide and publish a project-wide software licence; GitHub currently reports no detected licence.
- [ ] Verify Supabase migration and RLS in the actual project.
- [ ] Fix Hostinger environment-variable name mismatch.
- [ ] Test signup, confirmation, login, logout, recovery and row isolation.
- [ ] Verify MFA, collaborators, integrations, secret scanning and backups.

Hostinger currently lists SUPABASE_URL and SUPABASE_API_KEY, while the Astro client expects PUBLIC_SUPABASE_URL and PUBLIC_SUPABASE_PUBLISHABLE_KEY. Values are masked and were not copied. Do not expose a service-role or secret key to the browser. See docs/operations/supabase-setup.md. The Hostinger scan result is time-specific and does not replace future dependency monitoring. Repository hardening steps for branch rules, collaborators, Actions, Discussions, topics and backups are documented in docs/operations/github-hardening.md.

## 5. Internal organisation and community

**Status: policies and onboarding instructions prepared; platform controls and staffing remain open.**

- [x] Code of Conduct.
- [x] Contribution guide and pull request template.
- [x] Issue templates and support policy.
- [x] Security disclosure instructions.
- [x] Project operating model.
- [x] Access and backup policy.
- [x] Maintainer onboarding and offboarding checklist added in docs/governance/maintainer-onboarding.md.
- [ ] Review collaborator and app permissions.
- [ ] Configure branch protection.
- [ ] Decide whether to enable GitHub Discussions.
- [ ] Test repository and service restore procedures.
- [ ] Confirm that the security contact mailbox is monitored.
- [ ] Recruit and formally onboard any future contributors.

The project currently has one owner. Additional maintainers, moderators and security responders are not staffed positions.

## 6. Business plan and commercial model

**Status: business preparation documents are in place; market and financial evidence has not yet been collected.**

- [x] Business plan draft.
- [x] Market validation plan and interview questions.
- [x] Commercial model hypotheses for Home, Professional and Server.
- [x] Blank 24-month financial model template.
- [x] Commercial validation register added in docs/strategy/commercial-validation-register.md.
- [ ] Conduct 10–15 user interviews.
- [ ] Validate a first target segment and application/hardware requirements.
- [ ] Collect actual hosting, legal, accounting, hardware and support cost quotes.
- [ ] Test willingness to pay before setting prices.
- [ ] Build conservative, base and optimistic 24-month cash-flow scenarios.
- [ ] Obtain free first-line guidance from hub.brussels 1819.
- [ ] Have a Belgian professional review the SRL financial plan before incorporation.

No prices, sales, customers, revenue forecasts or funding commitments are currently validated.

## Decision gate before kernel development

The project may begin its first focused kernel milestone when:
- [ ] Name and licensing risks are consciously accepted or resolved.
- [ ] Contribution and IP rules are clear enough for the planned contributors.
- [ ] CI is green on the latest main commit.
- [ ] Website status is accurate and production access is verified.
- [ ] Secrets and Supabase account setup have been reviewed.
- [ ] The initial technical scope is frozen.

This is a preparation gate, not a claim that the project must complete every commercial task before writing any kernel code.
