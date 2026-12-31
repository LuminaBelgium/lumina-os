# Lumina OS — business plan (working draft)

**Status:** internal working document, not an offer to investors or a financial forecast.  
**Owner today:** project founder, acting in a personal capacity.  
**Legal entity:** none established at the time of writing.  
**Version:** 0.1

## 1. Executive summary

Lumina OS is a proposed general-purpose operating system developed from scratch. Its intended differentiators are a modular hybrid-microkernel architecture, security by default, a consistent user experience, and a transparent development process.

The project is in its preparation and early-foundation stage. It does not yet have a bootable public operating-system release, paying customers, validated market demand, or a registered company. All commercial projections therefore remain hypotheses.

## 2. Mission and positioning

**Mission:** build a secure, modular and approachable operating system whose architecture and development are understandable, testable and open to community contributions.

**Positioning hypothesis:** Lumina should not attempt to replace mature desktop systems on every use case at launch. It should first demonstrate a technically credible, secure and coherent platform, then validate one or two user segments before expanding.

### Product principles
- Security and stability before feature count.
- Clear separation between implemented, experimental, planned and unavailable features.
- Open development for the public core, with transparent governance.
- Optional account and cloud services, not prerequisites for using the OS.
- Respect for privacy and data minimisation.
- Hardware support based on a published compatibility policy.

## 3. Product and roadmap

### Initial technical proof
The first public technical milestone should be a reproducible UEFI x86_64 boot in QEMU, with a Rust kernel displaying a basic message. This is a developer milestone, not a consumer product.

### Product stages
1. Foundation: boot, memory management, exceptions, basic output and automated tests.
2. Kernel services: scheduling, IPC, user mode and essential drivers.
3. System experience: storage, networking, shell and basic graphical environment.
4. Developer preview: reproducible images, installation instructions and hardware limitations.
5. Public beta: security review, update strategy, recovery and support process.
6. Commercial validation: only after user demand, reliability and operating costs are measured.

No release date is promised in this draft.

## 4. Target users and market hypotheses

Potential segments to validate:
- Developers and operating-system enthusiasts who value experimentation and source transparency.
- Technical users seeking a controlled, privacy-oriented desktop.
- Organisations that may later require managed deployments or long-term support.

These are hypotheses, not confirmed customer segments. Before choosing a launch segment, conduct interviews, publish a landing-page interest test, and compare the problems users actually report.

## 5. Alternatives and competitive landscape

The relevant alternatives include established desktop operating systems, Linux distributions, BSD systems, and specialist or embedded operating systems. Lumina's challenge is not simply to offer a different kernel: it must prove application availability, hardware compatibility, security maintenance, accessibility, usability and long-term support.

A competitor matrix should be completed from current, sourced evidence before external investor use. Do not claim that Lumina is faster, safer or more private than another system without reproducible evidence.

## 6. Business model hypotheses

Possible future revenue streams:
- Free edition for individual users.
- Paid Professional edition or paid support, if there is a clear added value.
- Server-oriented subscriptions or support contracts, if operational maturity permits.
- OEM or integration partnerships, subject to certification and support capacity.
- Optional hosted services, with clear privacy terms and a self-hosting or export path where practical.

Do not charge for or advertise services that do not yet exist. Avoid building a cloud business before the OS and security foundations are credible.

## 7. Go-to-market approach

1. Publish transparent project status and technical milestones.
2. Recruit a small group of technical reviewers and contributors.
3. Release reproducible developer builds before promoting a consumer product.
4. Gather structured feedback and publish known limitations.
5. Validate a target segment through interviews and small pilots.
6. Introduce paid offers only after costs, support obligations and demand are measurable.

## 8. Organisation and governance

The project currently has one owner/founder. Future partners or employees are possibilities, not existing commitments. Before adding co-founders, document roles, decision rights, vesting or ownership expectations, intellectual-property assignment, confidentiality and departure scenarios with qualified advice.

Until a legal entity exists, avoid representing Lumina as an incorporated company or signing contracts in the name of a non-existent company.

## 9. Operations and risk

Key risks:
- Scope is too broad for the available team and resources.
- Hardware and application compatibility lag behind user expectations.
- Security claims exceed evidence.
- Maintainer capacity is insufficient for a commercial support promise.
- Legal and intellectual-property ownership is unclear.
- Cloud services create privacy, security and recurring-cost obligations.
- Project branding conflicts with an existing mark.

Mitigations include narrow milestones, public status labels, external review, reproducible CI, a dependency inventory, a security disclosure process, and delaying commercial promises until they can be met.

## 10. Financial model — not yet quantified

No reliable revenue or cost forecast is available yet. Do not invent a turnover target. Build a model only after collecting:
- Hosting, domain, email and CI costs.
- Hardware and test-device needs.
- Legal, accounting, insurance and company-formation costs.
- Security audit and certification estimates.
- Expected support hours per customer.
- Pricing interviews and willingness-to-pay evidence.
- Tax and social-security assumptions reviewed by a Belgian professional.

Prepare conservative, base and optimistic scenarios, including cash flow and a runway calculation. If a Belgian SRL is later formed, prepare the legally required financial plan with an appropriate professional.

## 11. Immediate validation actions

- Interview at least 10 potential users across the proposed segments.
- Ask about current workflows and unmet needs, not whether they like the idea.
- Record alternatives currently used and switching barriers.
- Publish a transparent feature-status page.
- Define measurable criteria for a developer preview.
- Revisit the target segment after evidence is collected.

## 12. Decision log

| Topic | Current position | Status |
|---|---|---|
| Project name | Lumina OS | Working name; trademark clearance pending |
| Legal structure | Belgian SRL considered later | Not incorporated |
| Founder | One owner today | Confirmed by project owner |
| Core model | Open development of public core | Project direction |
| Revenue | Free user edition; paid support/Pro/Server hypotheses | Not validated |
| First architecture target | UEFI x86_64 | Technical direction |
| Launch date | Not set | Open |

---
This document is a planning aid, not legal, tax, investment or accounting advice.
