# Initial audit (commit 4513a85, 2027-01-01)

## What existed
- Rust workspace with one crate, `kernel/core` (`no_std`, `BootInfo`, 2 tests). No loader, no bootable kernel, no `Cargo.lock`, no pinned toolchain.
- React/Vite site in `website/`, Supabase SQL in `supabase/`, project, legal and strategy documents.
- CI: Rust checks, website build, GitHub Pages deploy.
- No TODO/FIXME in Rust, JS, JSX or YAML files. A pattern search found no committed secret (not a full history scan).

## Fixed on this branch
- Boot loader, minimal kernel, boot tests, CI and build documentation added.

## Open, needs an owner decision
- **No licence.** The project aims to be open source, but without a `LICENSE` all rights are reserved. `docs/legal/licensing-decision.md` recommends Apache-2.0.

## Open, not changed
- `website/package-lock.json` still describes the former Astro site, so `npm ci` fails. Workflows use `npm install`, which works. A regenerated lockfile was tested (`npm ci`, build, agent-readiness test, 0 audit findings) and is to be committed separately.
- `docs/security/dependency-audit-2026-12-31.md` describes the former Astro dependencies and says workflows use `npm ci`; they use `npm install`.
- Astro leftovers in `website/`: `astro.config.mjs`, `db.js`, `src/pages/account.astro`, `src/components/InteractiveLab.astro`, `src/content.config.ts`, `src/content/docs/index.mdx`. `src/lib/supabase.js` is only imported by these, so the React site has no account page. `server.js` does read `src/content/docs/guides/`: keep that folder.
- The website bundle has a chunk over 500 kB.
- `docs.yml` ignores `npm audit` failures (`|| true`).
- Several dependabot and feature branches remain unmerged; not reviewed.

## Dependency licences (Rust)
MIT and/or Apache-2.0, except `ucs2` (MPL-2.0) and `unicode-ident` (also Unicode-3.0, build-time only). Website dependency licences were not reviewed.

## Not audited
Supabase live configuration, the deployed site, GitHub settings, legal documents' content.
