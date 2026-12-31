# Lumina OS website

The documentation site is built with Astro and Starlight.

## Requirements

- Node.js 20 or later
- npm

## Local development

```sh
npm install
npm run dev
```

## Production build

```sh
npm install
npm run build
npm run preview
```

## GitHub Pages deployment

The production site is configured for the repository Pages URL: https://luminabelgium.github.io/lumina-os/.

The workflow in `.github/workflows/deploy-pages.yml` builds the Astro site and publishes `website/dist` on pushes to `main`. In the repository settings, open **Settings → Pages** and set **Build and deployment → Source** to **GitHub Actions**. The first deployment will then publish the site automatically.

If a custom domain is adopted later, update the `site` and `base` values in `astro.config.mjs` and configure the domain in GitHub Pages.

Do not publish draft legal templates as final notices.
