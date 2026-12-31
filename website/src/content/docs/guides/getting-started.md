---
title: Bien démarrer
description: Préparer un environnement de développement pour contribuer à Lumina OS.
---

# Bien démarrer

Ce guide concerne le développement du projet, pas l'installation d'un système Lumina sur un ordinateur. Aucun installateur public n'est disponible.

## 1. Préparer les outils

L'environnement de développement évolue avec le dépôt. Les outils de base attendus sont :

- Git pour récupérer le code et gérer les changements.
- Rust stable et Cargo pour les composants Rust.
- rustfmt et Clippy pour le formatage et l'analyse statique.
- LLVM et les outils de compilation croisée lorsque les cibles bas niveau en ont besoin.
- QEMU et OVMF pour les futurs tests de démarrage UEFI.
- GDB ou LLDB pour le débogage.

Les versions exactes et les commandes de compilation doivent être prises dans le README et les workflows du dépôt. Ne suppose pas qu'une commande expérimentale est déjà un chemin de build officiel.

## 2. Récupérer le dépôt

```bash
git clone https://github.com/LuminaBelgium/lumina-os.git
cd lumina-os
```

## 3. Comprendre la structure

Le dépôt sépare les composants du noyau, la documentation, les politiques du projet et le site web. Avant de modifier un module, lis son README et les documents d'architecture associés.

## 4. Vérifier les changements Rust

Depuis la racine du dépôt, les contrôles de base configurés dans la CI sont :

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Ces commandes vérifient le workspace Rust actuel. Elles ne prouvent pas qu'un noyau démarre sur du matériel réel.

## 5. Modifier le site

Le site se trouve dans `website/`. Pour travailler localement :

```bash
cd website
npm install
npm run dev
```

Pour générer le site statique :

```bash
npm run build
npm run preview
```

Vérifie les liens internes et les pages générées avant de proposer une modification.

## 6. Proposer une contribution

1. Vérifie les issues et discussions existantes.
2. Ouvre une issue pour les changements d'architecture ou les fonctionnalités importantes.
3. Crée une branche dédiée.
4. Ajoute des tests et mets à jour la documentation.
5. Ouvre une pull request avec le problème, la solution et les limites connues.

## Important : le statut réel

Le dépôt possède un socle initial et des contrôles CI. Le chargeur UEFI, le noyau amorçable et les tests QEMU de démarrage restent à réaliser. Consulte [l'état des fonctionnalités](/guides/feature-status/) avant de présenter un composant comme opérationnel.
