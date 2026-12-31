# Lumina OS — software and documentation licence decision

**Status:** recommendation for the project owner. No licence has been selected or applied. This document does not grant rights.

## 1. Why the decision matters

The repository is public, but the GitHub API currently reports no repository licence and there is no approved root LICENSE file. Public visibility alone does not grant permission to reuse, modify or redistribute copyrighted code.

Before accepting substantial external contributions or distributing binaries, Lumina must select and publish clear licence terms.

## 2. Software licence options

| Licence | Model | Strengths | Trade-offs |
|---|---|---|---|
| Apache License 2.0 | Permissive | Explicit patent grant and retaliation clause; widely understood by commercial users | Requires preserving notices and including licence text; does not require derivatives to remain open |
| MIT | Permissive | Very short and simple; broad reuse | No express patent licence; fewer explicit contributor/patent protections |
| GPL-3.0-only | Strong copyleft | Derivative distributions generally remain under GPL; patent provisions | May complicate proprietary integration and some OEM/commercial models |
| EUPL-1.2 | European copyleft | EU-oriented licence with compatible downstream licensing provisions | More complex for teams unfamiliar with copyleft and licence compatibility |

## 3. Recommended starting point

For a project aiming to sell support, professional services and potentially commercial editions while keeping the core public, **Apache-2.0 is the recommended default for original software code**, subject to the owner's approval and Belgian legal review.

Reasons:
- commercial users can adopt and redistribute the code;
- patent licensing is explicit;
- the project can sell support, services and branded products without pretending the source is proprietary;
- contributors can use a clear, standard licence.

This does not mean all future components must use Apache-2.0. Drivers, firmware, bundled libraries and third-party components may retain their own licences.

## 4. Documentation and assets

Suggested separation:
- Original software source: Apache-2.0, if approved.
- Original documentation: CC BY 4.0, if approved.
- Logo and brand assets: separate copyright/licence terms; trademark rights are not granted by the software licence.
- Third-party code and assets: retain their original licences and notices.

Do not apply a software licence to the Lumina name or imply that a logo can be used as a product trademark merely because source files are public.

## 5. Contributor model

Two common choices:
- **DCO:** lightweight certification that the contributor has the right to submit work under the project licence. Contributors keep copyright; the project receives the licence grant defined by the project licence.
- **CLA:** a separate agreement granting or assigning defined rights. More flexibility for future relicensing, but more legal and administrative overhead.

Recommended starting point: DCO plus Apache-2.0, unless the owner has a concrete need for assignment or dual licensing. Have Belgian counsel review the final wording.

## 6. Required steps before publishing a licence

- [ ] Owner approves the selected software licence.
- [ ] Owner approves the documentation licence.
- [ ] Decide whether to use DCO or CLA.
- [ ] Inventory existing contributions and their authorship.
- [ ] Check third-party code and generated files.
- [ ] Add the complete licence text and copyright notices.
- [ ] Add contributor instructions and required sign-off.
- [ ] Confirm the licence does not conflict with future IP transfer plans.

## 7. Current decision

No licence has been applied. Do not copy a generic LICENSE file into the repository until the owner explicitly approves the choice. This avoids silently making a legal decision on behalf of the project.
