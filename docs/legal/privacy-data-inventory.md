# Privacy data inventory — working record

**Internal working document. This is not a final GDPR assessment.** Distinguish code that exists from processing that has been tested in production.

## Current processing map

| Service or feature | Data / categories | Purpose | Legal basis | Provider / recipient | Retention and transfers | Status |
|---|---|---|---|---|---|---|
| Public website | Ordinary HTTP request metadata may be present in hosting access/security logs; exact fields must be confirmed | Deliver site, security and troubleshooting | To be assessed against actual provider logs and configuration | Hostinger hosting account | Retention, data centre, subprocessors and transfer safeguards not yet verified from contract | Website configured; production HTTP delivery not independently verified |
| GitHub repository and community | GitHub account identity, public profile, issues, pull requests, comments and contribution metadata | Source hosting, collaboration, support and security coordination | To be assessed; GitHub also processes data under its own terms | GitHub | Governed by GitHub settings and terms; international transfer details to be reviewed | Active public repository |
| Contact email | Sender email address, message contents and attachments voluntarily sent | Respond to project enquiries and security reports | To be assessed; likely steps requested by sender / legitimate interests depending on request | Gmail / Google account used for project contact | Account retention and Google processing terms to be reviewed | Contact address supplied; mailbox monitoring process to be confirmed |
| Lumina account | Intended: email address handled by Supabase Auth; profile display name and avatar URL; locale and theme preferences | Account login and profile/preferences | Not finalised; depends on actual feature and user choice | Supabase project | Region, subprocessors, retention, deletion and international transfer safeguards not verified | Experimental code and migrations exist; Hostinger variable names do not match code, so live operation is not confirmed |
| Browser authentication storage | If Supabase Auth is enabled, the client library may persist authentication session tokens in browser storage by default | Keep the user signed in | To be assessed; requires clear notice and storage assessment | User's browser and Supabase client | Exact storage settings and expiry behaviour must be confirmed in the deployed client | Conditional; account integration not validated |
| Lumina cloud files / sync | No data currently recorded | Future file storage, backup and synchronisation | Not applicable yet | Not launched | Not applicable yet | Future concept only |
| Diagnostics / analytics | No project analytics or telemetry implementation identified in the current website source reviewed | Not applicable | Not applicable | Not applicable | Not applicable | Not implemented in reviewed source; re-check before adding tools |

## Facts to confirm before launch

### Hostinger
- Exact hosting plan and contracting entity.
- Whether Hostinger is acting as a processor for the relevant logs and account data.
- Data centre / processing location and international transfer safeguards.
- Subprocessors and applicable data processing agreement.
- Access log fields, retention period and security logging configuration.
- Backup retention and deletion behaviour.

### Supabase
- Project region and data residency.
- Data processing agreement and subprocessors.
- Auth email provider and confirmation/reset email handling.
- Actual database migration state, RLS policies and grants.
- Session storage mode, token expiry and refresh behaviour.
- Account export, deletion and backup/retention procedure.
- Whether user profile fields are truly needed; avoid collecting optional data without a purpose.

### GitHub and email
- Account access and MFA.
- Public/private visibility of issues, pull requests and security reports.
- Retention of support messages and security correspondence.
- Who can access the contact mailbox and repository.

## Review checklist

- Identify the controller and any joint controllers.
- Identify processors and sign required processor agreements.
- Confirm the actual service, contract, subprocessors, data location and transfer safeguards before describing a provider as a processor.
- Determine whether a data protection officer is legally required.
- Record the purpose and legal basis for each operation.
- Apply data minimisation and define retention.
- Assess international transfers and safeguards.
- Define access controls, incident response and rights-request procedures.
- Assess whether a DPIA is required for high-risk processing.
- Reconcile this inventory with the privacy notice and actual deployed behaviour.

## Publication rule

Do not publish the privacy notice as final until the controller details, address/contact information, provider contracts, data locations, retention periods and actual deployed processing have been verified.
