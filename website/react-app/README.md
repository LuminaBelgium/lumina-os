# Lumina React website

Nouvelle interface React + TypeScript + Vite destinée à remplacer progressivement le frontend Astro/Starlight.

## Développement

```bash
cd website/react-app
npm install
npm run dev
```

## Build

```bash
npm run build
npm run preview
```

## État de migration

Cette application contient la nouvelle homepage React et ses interactions. Elle ne remplace pas encore le site public : les pages de documentation Starlight, l'authentification Supabase, les redirections historiques et la configuration de déploiement doivent être migrées et vérifiées avant de basculer Hostinger.

Ne pas supprimer l'ancien frontend avant validation de la parité fonctionnelle et du build de production.
