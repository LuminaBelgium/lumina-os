# Software licensing decision

**Status: undecided. No project-wide license is granted by this document.**

## Current rights-holder position

The current project owner has stated that Lumina OS is personally owned by him for now. The working assumption is that he holds rights in original materials he personally authored, subject to confirmation of authorship and any employment, client, university or other contractual obligations.

This does not make him the owner of third-party dependencies, fonts, icons, images, contributions by other authors, or other material whose rights belong to someone else. The GitHub organization and repository do not themselves acquire copyright.

Do not add a license badge, SPDX identifier or claim that all source code is open source until the relevant rights holders approve and commit a license.

## Separate decisions

1. Kernel, system components, tools and SDK source code.
2. Documentation and website content.
3. Fonts, icons, images and other visual assets.
4. Third-party dependencies and bundled components.
5. Contributions from external authors.
6. Lumina name, logo and other marks.

A license for software does not automatically license the trademarks or unrelated artwork.

## Candidate evaluation

Evaluate licenses against:
- permission to use, modify and redistribute source and binaries;
- patent grants and termination provisions;
- copyleft obligations and derivative-work scope;
- compatibility with dependencies and intended commercial editions;
- obligations for source disclosure, notices and attribution;
- compatibility with proprietary add-ons or paid support, if desired;
- contributor expectations and long-term maintenance.

Potential candidates to evaluate include permissive licenses (MIT, BSD-2-Clause, Apache-2.0), reciprocal licenses (GPLv2/v3, LGPL where technically appropriate) and the EUPL. This list is not a recommendation or a decision. Kernel architecture and linking model matter when evaluating compatibility.

## Future partners and company ownership

Before substantial joint contributions:
- identify every contributor and the rights they hold in existing code, documentation, designs and assets;
- record whether each contribution is assigned, licensed or retained by its author;
- use a written collaboration/contribution agreement; repository access alone does not transfer copyright;
- do not assume that a future SRL will automatically own work created before its incorporation;
- if a future SRL is to own project IP, obtain a separate written assignment or license from the actual rights holder after incorporation;
- clearly specify the rights transferred, modes of exploitation, scope, duration and remuneration/consideration where required by applicable law;
- review any pre-existing employer, client, university or third-party obligations before contributing work.

Under Belgian guidance for software, an assignment by an individual author must be in writing and clearly define the rights and modes of exploitation transferred, the duration and remuneration arrangements. A license to use software is not the same thing as an assignment of ownership. Obtain Belgian legal review before signing an IP transfer.

## External contributions

Before accepting substantial third-party code:
- choose and publish the project license;
- decide whether to use a Developer Certificate of Origin or Contributor License Agreement;
- state the contribution terms in CONTRIBUTING.md;
- ensure contributors have authority to submit their work;
- record third-party code provenance and required notices.

## Release gate

Before distributing binaries, verify every component's license, preserve required notices, generate a software bill of materials, and review redistribution obligations. Obtain legal review before adopting the final licensing model.

Until a license is committed, all rights are reserved by default except rights expressly granted by third-party licenses or applicable law.
