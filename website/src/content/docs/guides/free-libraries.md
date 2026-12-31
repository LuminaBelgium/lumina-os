---
title: Bibliothèques gratuites et open source
description: Écosystème UI, outils et licences retenus pour développer Lumina sans dépendances payantes.
---

# Bibliothèques gratuites et open source

Lumina privilégie les bibliothèques dont le code est publiquement disponible, réutilisable et maintenu. Cette page distingue les dépendances déjà présentes dans le site des options validées pour de futures intégrations. Une bibliothèque listée ici n'est pas automatiquement installée dans le projet.

## Déjà utilisées dans le site

| Bibliothèque | Usage | Licence |
| --- | --- | --- |
| [React](https://react.dev/) et [React DOM](https://react.dev/) | Interface et composants | MIT |
| [React Router](https://reactrouter.com/) | Navigation | MIT |
| [Framer Motion](https://motion.dev/) | Transitions et animations | MIT |
| [Lucide React](https://lucide.dev/) | Icônes | ISC |
| [React Markdown](https://github.com/remarkjs/react-markdown) | Documentation Markdown | MIT |
| [remark-gfm](https://github.com/remarkjs/remark-gfm) et [rehype-slug](https://github.com/rehypejs/rehype-slug) | Markdown enrichi et ancres | MIT |
| [Supabase JS](https://supabase.com/docs/reference/javascript/introduction) | Client du service de compte expérimental | MIT |
| [Vite](https://vite.dev/) | Build et serveur de développement | MIT |

## Catalogue gratuit retenu

### Composants accessibles et primitives

- [Radix Primitives](https://www.radix-ui.com/primitives): composants non stylés, accessibles et composables. Licence MIT.
- [shadcn/ui](https://ui.shadcn.com/): composants dont le code est copié dans le projet et personnalisable. Licence MIT pour les composants open source; vérifier séparément chaque dépendance.
- [Headless UI](https://headlessui.com/): composants accessibles sans imposer de design. Licence MIT.
- [React Aria Components](https://react-spectrum.adobe.com/react-aria/): interactions et comportements accessibles. Licence Apache-2.0.
- [Floating UI](https://floating-ui.com/): positionnement des menus, popovers et tooltips. Licence MIT.

**Choix Lumina :** Radix comme base principale pour les primitives, CSS Lumina pour le style. Ne pas installer Radix, Headless UI et React Aria en doublon sur le même composant.

### Formulaires et validation

- [React Hook Form](https://react-hook-form.com/): gestion performante des formulaires. MIT.
- [Zod](https://zod.dev/): schémas et validation typée. MIT.
- [@hookform/resolvers](https://github.com/react-hook-form/resolvers): adaptateurs de validation. MIT.

**Choix Lumina :** React Hook Form + Zod pour les formulaires complexes. Les formulaires simples restent en React natif.

### Graphiques, tableaux et visualisation

- [TanStack Table](https://tanstack.com/table): tableaux headless, tri, filtres et pagination. MIT.
- [Recharts](https://recharts.org/): graphiques React. MIT.
- [Apache ECharts](https://echarts.apache.org/): visualisations riches. Apache-2.0.
- [XYFlow / React Flow](https://reactflow.dev/): éditeurs de graphes et cartes de systèmes. MIT pour le noyau open source.

**Choix Lumina :** Recharts pour les graphiques simples, TanStack Table pour les tableaux et XYFlow pour les diagrammes interactifs. Les données affichées doivent être réelles ou clairement marquées comme exemples.

### Navigation, commandes et notifications

- [cmdk](https://cmdk.paco.me/): palettes de commandes accessibles. MIT.
- [Sonner](https://sonner.emilkowal.ski/): notifications toast. MIT.
- [Vaul](https://vaul.emilkowal.ski/): drawers accessibles. MIT.
- [Embla Carousel](https://www.embla-carousel.com/): carrousels. MIT.
- [React Resizable Panels](https://github.com/bvaughn/react-resizable-panels): panneaux redimensionnables. MIT.

**Choix Lumina :** cmdk pour la recherche rapide, Sonner pour les retours d'action et Vaul pour les panneaux mobiles.

### Drag and drop et interactions

- [dnd-kit](https://dndkit.com/): glisser-déposer modulaire et accessible. MIT.
- [React Use](https://github.com/streamich/react-use): hooks React réutilisables. MIT.
- [use-gesture](https://use-gesture.netlify.app/): gestes tactiles et pointeur. MIT.

**Choix Lumina :** dnd-kit uniquement pour les interfaces qui nécessitent réellement le réordonnancement.

### Éditeurs et code

- [CodeMirror](https://codemirror.net/): éditeur de code modulaire. MIT.
- [Monaco Editor](https://microsoft.github.io/monaco-editor/): éditeur issu de VS Code. MIT.
- [Shiki](https://shiki.style/): coloration syntaxique. MIT.

**Choix Lumina :** CodeMirror pour les éditeurs intégrés légers, Monaco seulement pour un IDE web plus complet.

### Tests et qualité

- [Vitest](https://vitest.dev/): tests unitaires compatibles Vite. MIT.
- [Testing Library](https://testing-library.com/): tests centrés sur l'utilisateur. MIT.
- [Playwright](https://playwright.dev/): tests navigateur de bout en bout. Apache-2.0.
- [MSW](https://mswjs.io/): simulation contrôlée des API dans les tests. MIT.
- [axe-core](https://github.com/dequelabs/axe-core): contrôles automatisés d'accessibilité. MPL-2.0.

**Choix Lumina :** Vitest + Testing Library pour les composants, Playwright pour les parcours critiques et axe-core pour les contrôles d'accessibilité.

## Adaptation de l'architecture du site

| Zone Lumina | Base retenue | Règle |
| --- | --- | --- |
| Design system | React + CSS Lumina + Radix | Une seule source de tokens et de styles |
| Animations | Framer Motion | Respecter `prefers-reduced-motion` |
| Icônes | Lucide React | Pas de mélange de packs sans raison |
| Formulaires | React Hook Form + Zod | Validation côté client et côté serveur |
| Données tabulaires | TanStack Table | Séparer données, état et rendu |
| Graphiques | Recharts ou ECharts | Ne jamais présenter des données fictives comme télémétrie |
| Commandes | cmdk | Clavier, focus et fermeture accessibles |
| Notifications | Sonner | Messages utiles, non intrusifs |
| Éditeur | CodeMirror ou Monaco | Choisir selon le poids et les besoins |
| Tests | Vitest + Playwright | Couvrir les interactions et les routes |

## Politique de dépendances

1. Priorité aux licences MIT, Apache-2.0, ISC et BSD compatibles avec le projet, après vérification des dépendances transitives.
2. Pas de composants Pro, de clés commerciales obligatoires, ni de dépendance à un service SaaS payant pour le fonctionnement local.
3. Ne pas installer plusieurs bibliothèques qui résolvent le même problème.
4. Ajouter une dépendance seulement lorsqu'un composant l'utilise réellement. Cela évite de gonfler le bundle avec un entrepôt de paquets inutilisés.
5. Conserver les notices de copyright et les licences requises. Une licence open source n'autorise pas à supprimer l'attribution.
6. Vérifier la maintenance, les vulnérabilités, la taille du bundle, l'accessibilité et la compatibilité React avant chaque adoption.
7. Les licences et conditions peuvent évoluer. Revalider les fichiers LICENSE et les dépendances transitives au moment de chaque mise à jour.

## Ce qui n'est pas inclus

Les offres payantes et les bibliothèques propriétaires ne sont pas copiées. Les références visuelles servent à définir des besoins et des patterns, pas à réutiliser du code sous licence non compatible. Les composants de démonstration de Lumina restent des exemples d'interface et ne pilotent pas le noyau du système.

## Ressources

- [Bibliothèque interactive Lumina](/components/)
- [Design system Lumina](/design-system/)
- [Dépôt GitHub](https://github.com/LuminaBelgium/lumina-os)
