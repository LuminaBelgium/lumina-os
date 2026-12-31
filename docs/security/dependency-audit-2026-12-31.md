# Lumina OS — dependency security snapshot

**Checked:** 2026-12-31  
**Source:** Hostinger Node.js dependency vulnerability scanner for the website.  
**Scope:** dependency inventory reported for the Hostinger website build. This is not a penetration test or a proof of exploitability.

## Snapshot

- 43 advisory records returned by the scanner.
- 0 records marked patchable through the Hostinger automatic patch operation.
- Astro installed version reported: 5.18.2.
- sharp installed version reported: 0.34.5.
- domutils installed version reported: 3.2.2.
- i18next installed version reported: 23.16.8.
- zod installed version reported: 3.25.76.
- esbuild installed versions reported: 0.25.12 and 0.27.7.
- The application is configured as a statically generated Astro site. Runtime logs returned no entries at the time of review.

The 43 records include multiple advisories for the same package and some findings that require specific code paths. They must not be interpreted as 43 confirmed exploitable vulnerabilities in the public website.

## High-priority advisories

| Package | Installed | Advisory | Severity | Fixed version indicated | Applicability note |
|---|---:|---|---|---:|---|
| astro | 5.18.2 | GHSA-26w7-cxv4-gfx2 | Critical | 7.2.8 | AVIF image optimization; requires untrusted AVIF processing |
| astro | 5.18.2 | GHSA-jhmh-4879-hhgp | Unknown | 7.5.4 | Development server only; do not expose dev server to untrusted networks |
| sharp | 0.34.5 | GHSA-wq5f-xc86-pv6w | High | 0.35.5 | Depends on affected SVG/librsvg processing and runtime conditions |
| domutils | 3.2.2 | GHSA-67qx-9g9r-35qr | High | 4.1.0 | Requires use of getFeed() on untrusted nested RSS/Atom input |
| i18next | 23.16.8 | GHSA-q76c-gcvw-89x9 | High | 27.1.3 | Requires server-side backend connector and attacker-controlled language identifiers |

Other reported records include advisories affecting domutils, css-what, zod, esbuild, i18next, Astro internals and Prism. Review the current Hostinger scanner output and the upstream GitHub advisories before changing transitive dependencies.

## Remediation started

Pull request [#13](https://github.com/LuminaBelgium/lumina-os/pull/13) proposes:
- Astro ^7.5.4 (resolved by npm to 7.5.6 in the CI build).
- Starlight ^0.43.4.
- sharp ^0.35.5 (resolved to 0.35.6).
- Removal of the duplicate custom 404 route.
- An npm audit summary in CI.

The PR documentation build passed after these changes. The duplicate 404 route warning is gone. However, npm audit still reports 7 findings: 2 high and 5 moderate, with no critical findings in that CI run. The two high findings are in css-select and domutils; the moderate findings include @astrojs/mdx, @astrojs/starlight, astro, css-what and svgo.

The npm audit output indicates that resolving the remaining findings may require major dependency changes. Do not force major overrides without compatibility testing. Some advisories require untrusted selectors, nested DOM/feed input or other specific code paths that the current static docs site does not expose, but this is not a reason to ignore them.

The security upgrade PR was merged into main as commit b0f828b29b67187b23df212e95f902221cdc1561. The package-lock.json is now committed, both documentation and GitHub Pages workflows use npm ci, and Dependabot is configured for npm. The latest pre-merge CI run reported 0 npm audit findings and the static build passed. Hostinger has not yet been verified on the upgraded dependency tree; rerun its scan after the automatic deployment completes.

## Follow-up

- [ ] Pass the documentation build on PR #13.
- [ ] Inspect the resolved dependency tree after npm install.
- [ ] Add and commit package-lock.json so builds are reproducible.
- [ ] Review remaining transitive advisories, especially domutils, i18next, zod, css-what and esbuild.
- [ ] Verify the static site does not process user-uploaded AVIF or untrusted feeds.
- [ ] Re-run the Hostinger scan after deployment.
- [ ] Keep the Astro development server private and never expose it as a production service.

## Upstream references

- Astro AVIF RCE: https://github.com/advisories/GHSA-26w7-cxv4-gfx2
- Astro development-server RCE: https://patchstack.com/database/npm/npm/astro/vulnerability/npm-remote-code-execution-in-the-development-server-via-unescaped-astro-module-ids
- sharp librsvg advisory: https://github.com/advisories/GHSA-wq5f-xc86-pv6w
- domutils nested feed advisory: https://github.com/advisories/GHSA-67qx-9g9r-35qr
