# Lumina OS — free tooling and service policy

This document lists tools and services that can support preparation without an upfront purchase. Free tiers change and may impose usage, storage, seat or commercial-use limits. Verify current terms before relying on them.

## Existing project infrastructure

| Need | Current tool | Intended use | Validation still needed |
|---|---|---|---|
| Source hosting | GitHub | Source, issues, pull requests, CI | Permissions, branch rules and current CI |
| Website hosting | Hostinger | Existing project website | Confirm production availability and plan limits |
| Authentication/database | Supabase | Experimental account foundation | RLS, auth flows, backup and free-tier limits |
| Documentation | Astro + Starlight | Public documentation | Build and link checks |
| Kernel toolchain | Rust/Cargo/LLVM/QEMU | Local development | Reproducible clean-machine setup |

## Useful free resources

- **hub.brussels / 1819:** free first-line guidance for entrepreneurs in Brussels, including legal structure, financing, grants and support organisations. https://hub.brussels/fr/services/information-entreprendre/
- **Business Belgium:** official guidance on writing a business plan and the distinction between business and financial plans. https://business.belgium.be/fr/creer-votre-entreprise/avant-de-commencer/rediger-votre-business-plan
- **BOIP:** trademark database and information for Benelux trademark searches. Search before investing in branding; a free search is not a legal clearance opinion.
- **EUIPO:** EU trademark search tools and guidance. A database search is not a guarantee that a name is safe to use.
- **GitHub Actions:** use the available repository allowance carefully; check current limits and terms.
- **Rust, LLVM and QEMU:** open-source development tools; follow each project's licence and release guidance.

## Rules for free-tier use

1. Do not assume "free" means unlimited or suitable for commercial production.
2. Record current quotas, retention, backups, data region and export options.
3. Avoid placing sensitive production data in experimental services.
4. Keep secrets in the provider's secret manager, not in source files.
5. Maintain a migration/export plan to avoid provider lock-in.
6. Re-check terms before launch or when usage grows.
7. Do not promise uptime or support levels that a free tier cannot guarantee.

## No-cost does not mean no obligations

Even when a service is free, privacy, security, licence, consumer-protection and data-protection obligations may apply. Review the actual service configuration and legal terms before collecting user data or launching a paid offer.
