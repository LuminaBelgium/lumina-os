import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://luminabelgium.github.io',
  base: '/lumina-os',
  integrations: [
    starlight({
      title: 'Lumina OS',
      description: 'Documentation for the Lumina operating system project.',
      logo: {
        light: '/lumina-os/assets/brand/lumina-logo-light.svg',
        dark: '/lumina-os/assets/brand/lumina-logo-dark.svg',
        alt: 'Lumina OS'
      },
      customCss: ['./src/styles/custom.css'],
      sidebar: [
        {
          label: 'Start here',
          items: [
            { label: 'Welcome', slug: 'index' },
            { label: 'Project vision', slug: 'guides/vision' },
            { label: 'Product overview', slug: 'guides/product' },
            { label: 'Feature status', slug: 'guides/feature-status' }
          ]
        },
        {
          label: 'Engineering',
          items: [
            { label: 'Architecture', slug: 'guides/architecture' },
            { label: 'Security', slug: 'guides/security' },
            { label: 'Roadmap', slug: 'guides/roadmap' },
            { label: 'Testing', slug: 'guides/testing' },
            { label: 'Hardware policy', slug: 'guides/hardware' }
          ]
        },
        {
          label: 'Community',
          items: [
            { label: 'Contributing', slug: 'guides/contributing' },
            { label: 'Governance', slug: 'guides/governance' },
            { label: 'Community workflow', slug: 'guides/community-workflow' },
            { label: 'Labels and milestones', slug: 'guides/labels-and-milestones' },
            { label: 'Legal status', slug: 'guides/legal-status' }
          ]
        }
      ]
    })
  ]
});
