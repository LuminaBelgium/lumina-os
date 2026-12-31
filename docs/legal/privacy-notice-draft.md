# Privacy notice — working draft

**DRAFT — NOT FOR PUBLICATION. This document is incomplete and is not a privacy notice for users.**

Last reviewed: 2026-12-31

## 1. Operator and contact

- Project: Lumina OS
- Current project operator / proposed data controller for the project website: Yanni Krokos (natural person; confirm controller status against the actual processing)
- Contact email: parlonsystem@gmail.com
- Legal form: natural person; no Lumina company has been incorporated
- Postal address: [NOT PROVIDED — verify whether and how it must be disclosed before publication]

The actual data controller must be confirmed for each service and processing activity. GitHub, Hostinger and other vendors may act in different roles depending on the service, configuration and contract. Do not assume that one person is controller for processing independently carried out by a platform.

## 2. Services and providers covered

This notice must separately describe the public Lumina website and documentation, Git hosting and community participation, future downloads or update infrastructure, and any future Lumina account, synchronization, backup or cloud service.

- GitHub: repository and community platform. Its independent processing and its role in project-related processing must be distinguished.
- Hostinger: configured hosting provider. The site files are present in public_html and SSL is active, but the latest build remains pending and successful public HTTP delivery is not independently verified. The exact product/plan, contracting entity, data-centre location, processing terms, subprocessors, international transfer safeguards and log retention must be confirmed from the actual Hostinger account and contract before publication.
- Supabase: project and experimental account code exist. The website code expects PUBLIC_SUPABASE_URL and PUBLIC_SUPABASE_PUBLISHABLE_KEY, while Hostinger currently lists SUPABASE_URL and SUPABASE_API_KEY. The values are masked and key type has not been verified. Do not treat account processing as operational until the configuration, database migrations, RLS and account flows are tested.

Do not imply that planned services are available or that the Hostinger site is fully operational unless deployment is verified.

## 3. Data categories and purposes

A data inventory is required before publication. For each data category, document its source, purpose, legal basis, recipients, retention period and whether provision is required.

Potential categories to assess include website request and security logs; messages sent to the published contact address; public contributions, issues and pull requests hosted by GitHub; and, only if the experimental account becomes operational, email/authentication records handled by Supabase, profile display name/avatar URL, locale and theme preferences, and browser-persisted session tokens. Files and metadata for cloud storage are future-only because the cloud service is not launched. No project analytics or telemetry implementation was identified in the reviewed website source.

This list distinguishes code and planned processing from verified live processing. See the [privacy data inventory](privacy-data-inventory.md) for the current status.

## 4. Legal bases

For each actual processing purpose, identify and document the applicable GDPR legal basis. Do not use consent as a blanket basis for unrelated processing.

## 5. Recipients and transfers

List actual hosting, infrastructure, analytics, support and other providers, their roles, locations and applicable transfer safeguards. Hostinger is currently the intended hosting provider, but its precise role, contractual entity, subprocessors, data locations and transfer arrangements must be verified from the selected service and agreement. Do not guess these details.

## 6. Retention and security

Specify concrete retention periods or objective criteria. Describe security measures accurately without disclosing details that would weaken security.

## 7. Individual rights

Explain how people can exercise applicable GDPR rights, how identity is verified proportionately, and how they may complain to the competent supervisory authority.

## 8. Cookies and similar technologies

Document the technologies actually used by the website. If non-essential cookies or similar technologies are used, implement an appropriate consent mechanism before they are activated. Do not claim that the site is cookie-free until verified.

## 9. Changes

State how material changes will be communicated and provide an effective date once this notice is approved.

## Publication checklist

- [x] Add the project owner's supplied name and contact email as provisional contact details.
- [x] Record Hostinger as the hosting provider configured in the project.
- [x] Record Supabase as an experimental account provider with a known environment-variable mismatch.
- [ ] Confirm the controller for each actual processing activity.
- [ ] Verify whether the postal address must be disclosed and how.
- [ ] Confirm Hostinger's selected product, contracting entity, processing terms, subprocessors, data-centre location and transfer safeguards.
- [ ] Map every live website and service data flow.
- [ ] Confirm legal bases and retention periods.
- [ ] Identify processors, subprocessors and international transfers.
- [ ] Verify cookies, analytics, embeds and logs.
- [ ] Define rights-request and complaint handling.
- [ ] Obtain legal review.
- [ ] Add effective date and publish only after approval.
