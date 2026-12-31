import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://tuned-lavender-manatee-69.hostingersite.com',
  integrations: [
    starlight({
      title: 'Lumina OS',
      description: 'Documentation for the Lumina operating system project.',
      logo: {
        light: './src/assets/brand/lumina-logo-light.svg',
        dark: './src/assets/brand/lumina-logo-dark.svg',
        alt: 'Lumina OS'
      },
      customCss: ['./src/styles/custom.css']
    })
  ]
});
