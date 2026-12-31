# Lumina OS — pre-launch readiness status

**Review date:** 2026-12-31  
**Purpose:** one factual view of the preparation work before kernel implementation.  
**Important:** a document or configuration file being present does not prove that a service or legal obligation is operationally validated.

## 1. Identity, domain and brand

**Status: blocked on name clearance and paid domain decision.**

- [x] Working name and initial visual identity exist.
- [x] Logo variants and brand guide are in the repository.
- [x] Hostinger domain availability was checked.
- [x] A preliminary naming-risk log was recorded.
- [ ] Complete BOIP and EUIPO/TMview similarity searches.
- [ ] Decide whether to retain or replace Lumina.
- [ ] Confirm logo provenance and rights.
- [ ] Purchase and connect a custom domain after the name is cleared.

Domain snapshot from 2026-12-31: luminaos.be, .org and .dev were reported available; .com, .net and .io unavailable; .eu available with eligibility restrictions. No domain was bought or reserved. See docs/brand/name-clearance-log.md.

## 2. Legal dossier and intellectual property

**Status: drafts prepared; finalisation requires missing facts and professional review.**

- [x] Legal notice, privacy, cookies, terms, trademark and cloud-service drafts.
- [x] IP asset register and contributor terms preparation draft.
- [x] Founders' agreement outline.
- [x] Third-party notices and data inventory.
- [ ] Verify the actual legal operator disclosure requirements and address.
- [ ] Complete third-party asset and dependency licence inventory.
- [ ] Decide software and documentation licences.
- [ ] Choose DCO or CLA and publish approved contribution terms.
- [ ] Complete logo provenance and name clearance.
- [ ] Have Belgian counsel review publication and future company documents.
- [ ] If/when forming an SRL, prepare the required financial plan and transfer IP in writing.

No SRL exists. No trademark is registered by the project. The project-wide software licence remains undecided. Drafts are not final contracts or legal advice.

## 3. Website and digital services

**Status: source and files prepared; production verification incomplete.**

- [x] Astro/Starlight site and documentation.
- [x] Hostinger Git deployment configuration.
- [x] Generated files including index.html present in public_html.
- [x] Hostinger site is enabled; SSL active; HTTPS redirect enabled.
- [ ] Confirm latest Hostinger build completes (latest build record was pending).
- [ ] Verify homepage and subpages in a normal browser.
- [ ] Verify mobile layout, forms, links, metadata and accessibility.
- [ ] Publish the latest pages: Hostinger public_html currently lacks account-status, brand-status, commercial-model and preparation-status routes.
- [ ] Confirm the actual Hostinger plan, contract, processing terms and data location.
- [ ] Verify contact mailbox and custom domain after purchase.

The browser check could not access the public Hostinger URL. Files and SSL status alone do not prove that HTTP delivery works.

## 4. GitHub, Supabase and account security

**Status: repository controls improved; account backend still needs validation.**

- [x] Public repository, CI and documentation workflows.
- [x] Dependabot configuration for Cargo and GitHub Actions.
- [x] Security reporting and contribution guidance.
- [x] Supabase migration and browser client source.
- [ ] Verify the current CI and documentation build on the latest main commit.
- [ ] Configure branch protection / ruleset; none was found through the available API.
- [x] Commit website/package-lock.json and use npm ci in documentation and Pages workflows.
- [x] Enable npm Dependabot for the website.
- [x] Upgrade Astro/Starlight and resolve the npm audit findings in CI (0 findings on the merged PR build).
- [ ] Verify Supabase migration and RLS in the actual project.
- [ ] Fix Hostinger environment-variable name mismatch.
- [ ] Test signup, confirmation, login, logout, recovery and row isolation.
- [ ] Verify MFA, collaborators, integrations, secret scanning and backups.

Hostinger currently lists SUPABASE_URL and SUPABASE_API_KEY, while the Astro client expects PUBLIC_SUPABASE_URL and PUBLIC_SUPABASE_PUBLISHABLE_KEY. Values are masked and were not copied. Do not expose a service-role or secret key to the browser. See docs/operations/supabase-setup.md. The original dependency scan is documented in docs/security/dependency-audit-2026-12-31.md; upgrade PR #13 is merged. Hostinger's post-deploy scan remains pending.

## 5. Internal organisation and community

**Status: core documentation prepared; operational controls still need evidence.**

- [x] Code of Conduct.
- [x] Contribution guide and pull request template.
- [x] Issue templates and support policy.
- [x] Security disclosure instructions.
- [x] Project operating model.
- [x] Access and backup policy.
- [ ] Verify GitHub Discussions availability and enable only if desired.
- [ ] Review collaborator and app permissions.
- [ ] Configure branch protection.
- [ ] Test repository and service restore procedures.
- [ ] Assign and document a monitored security contact process.
- [ ] Recruit and formally onboard any future contributors.

## 6. Business plan and commercial model

**Status: strategic draft prepared; market and financial evidence not yet collected.**

- [x] Business plan draft.
- [x] Market validation plan and interview questions.
- [x] Commercial model hypotheses for Home, Professional and Server.
- [x] Blank 24-month financial model template.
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
