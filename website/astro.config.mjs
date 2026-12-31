import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://tuned-lavender-manatee-69.hostingersite.com',
  output: 'static',
  trailingSlash: 'always',
  integrations: [
    starlight({
      title: 'Lumina OS',
      description: 'Un système d’exploitation conçu pour la sécurité, la modularité et une expérience cohérente.',
      defaultLocale: 'fr',
      locales: {
        root: { label: 'Français', lang: 'fr' }
      },
      logo: {
        light: './src/assets/brand/lumina-logo-light.svg',
        dark: './src/assets/brand/lumina-logo-dark.svg',
        alt: 'Lumina OS'
      },
      head: [
        { tag: 'meta', attrs: { name: 'theme-color', content: '#faf9f5' } },
        { tag: 'meta', attrs: { property: 'og:type', content: 'website' } },
        { tag: 'meta', attrs: { property: 'og:site_name', content: 'Lumina OS' } },
        { tag: 'meta', attrs: { property: 'og:locale', content: 'fr_BE' } },
        { tag: 'meta', attrs: { name: 'twitter:card', content: 'summary' } }
      ],
      social: [
        { icon: 'github', label: 'GitHub', href: 'https://github.com/LuminaBelgium/lumina-os' }
      ],
      sidebar: [
        {
          label: 'Découvrir Lumina',
          items: [
            { label: 'Accueil', link: '/' },
            { label: 'Vision du projet', link: '/guides/vision/' },
            { label: 'Questions fréquentes', link: '/guides/faq/' },
            { label: 'Fonctionnalités', link: '/guides/features/' },
            { label: 'Feuille de route', link: '/guides/roadmap/' },
            { label: 'Vision produit', link: '/guides/product/' },
            { label: 'État de préparation', link: '/guides/preparation-status/' },
            { label: 'Préparation commerciale', link: '/guides/business-preparation/' },
            { label: 'Marque et identité', link: '/guides/brand-status/' },
            { label: 'Modèle commercial', link: '/guides/commercial-model/' },
            { label: 'Validation du marché', link: '/guides/market-validation/' },
            { label: 'Checklist pré-développement', link: '/guides/preparation-checklist/' }
          ]
        },
        {
          label: 'Technique',
          items: [
            { label: 'Architecture', link: '/guides/architecture/' },
            { label: 'Décisions techniques', link: '/guides/decisions/' },
            { label: 'Sécurité', link: '/guides/security/' },
            { label: 'Matériel', link: '/guides/hardware/' },
            { label: 'Tests et qualité', link: '/guides/testing/' },
            { label: 'Signaler un problème de sécurité', link: '/guides/security-reporting/' },
            { label: 'État des fonctionnalités', link: '/guides/feature-status/' }
          ]
        },
        {
          label: 'Participer',
          items: [
            { label: 'Bien démarrer', link: '/guides/getting-started/' },
            { label: 'Contribuer', link: '/guides/contributing/' },
            { label: 'Communauté', link: '/guides/community/' },
            { label: 'Gouvernance', link: '/guides/governance/' },
            { label: 'Organisation du projet', link: '/guides/project-organization/' },
            { label: 'Actualités', link: '/guides/news/' },
            { label: 'Téléchargements', link: '/guides/downloads/' },
            { label: 'Versions et publications', link: '/guides/release-policy/' }
          ]
        },
        {
          label: 'Informations',
          items: [
            { label: 'Informations légales', link: '/guides/legal-status/' },
            { label: 'État du compte', link: '/guides/account-status/' },
            { label: 'Compte Lumina', link: '/account/' }
          ]
        }
      ],
      customCss: ['./src/styles/custom.css']
    })
  ]
});
