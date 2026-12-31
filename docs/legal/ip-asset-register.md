# Lumina OS — intellectual-property asset register

**Status:** working register. It is not proof of ownership and does not transfer rights.

This register tracks project assets, authorship, provenance, licences and the documents needed to establish a clear chain of title.

## Asset register

| Asset | Location / identifier | Current claimed owner | Evidence / provenance | Status / action |
|---|---|---|---|---|
| Project name “Lumina OS” | Project identity | Current individual project owner uses it as working name | No trademark registration established | Clearance unresolved; see brand clearance log |
| Logo symbol | assets/brand/lumina-symbol.svg | Owner reports creating logo assets | Project history includes AI-generated initial concept and later SVG preparation | Document exact human contribution and AI-assisted elements |
| Dark logo | assets/brand/lumina-logo-dark.svg | Same as above | SVG source in repository | Verify authorship and source |
| Light logo | assets/brand/lumina-logo-light.svg | Same as above | SVG source in repository | Verify authorship and source |
| Brand guide | assets/brand/BRAND.md | Project material | Repository file | Confirm whether original or AI-assisted content appears |
| Website source | website/ | Current individual owner for original material, subject to verification | Git history and dependency manifests | Inventory author contributions and dependencies |
| Kernel source | kernel/ and workspace | Current individual owner for original material, subject to verification | Git history | No project-wide licence selected |
| Documentation | docs/ and website docs | Current individual owner for original material, subject to verification | Git history | Decide documentation licence separately |
| Database schema | supabase/ | Current individual owner for original SQL, subject to verification | Migration files | Verify any generated/third-party snippets |
| Third-party packages | package manifests and Cargo manifests | Respective third-party rights holders | Dependency manifests | Generate SBOM and preserve notices before distribution |
| Domain | Hostinger subdomain | Provider/account terms apply; no custom domain registered by project | Existing *.hostingersite.com site | Confirm account contract and ownership rights |
| External contributions | GitHub pull requests | Respective contributors unless valid terms say otherwise | GitHub author and PR history | Do not merge substantial external contributions until contribution terms and licence are published |

## Evidence to preserve

For each asset, retain:
- author or creator identity;
- creation date and source files;
- original editable files and relevant drafts;
- third-party references and licences;
- AI-tool usage and human modifications, if any;
- repository commit and pull request;
- written assignments or licences;
- employer, client, university or contractor restrictions;
- any payment or consideration relevant to a transfer.

## Before accepting a contributor

1. Confirm that the contributor has the right to submit the material.
2. Identify third-party code or assets included in the contribution.
3. Obtain acceptance of the published licence and contribution terms.
4. Record the author and contribution in Git history.
5. Keep the relevant agreement or DCO evidence.
6. Reject contributions whose ownership or licence is unclear.

## Before transferring IP to a future SRL

- Confirm the actual owner of each asset.
- Exclude third-party components that cannot be assigned.
- Prepare an itemised assignment or licence with a Belgian professional.
- Identify the rights and modes of exploitation, territories, duration and consideration.
- Sign the transfer after the legal entity exists.
- Update the register and retain signed copies.

Incorporation does not automatically transfer personally owned IP to a future company. Do not claim that a future SRL owns the repository until the transfer has been completed.

## Open decisions

- [ ] Select separate licences for software and documentation.
- [ ] Choose DCO or CLA for external contributions.
- [ ] Complete the third-party software and asset inventory.
- [ ] Verify logo provenance and the exact human/AI contribution.
- [ ] Complete BOIP/EUIPO trademark clearance.
- [ ] Decide whether to retain or replace the Lumina working name.
- [ ] Prepare a future IP transfer instrument for legal review.
