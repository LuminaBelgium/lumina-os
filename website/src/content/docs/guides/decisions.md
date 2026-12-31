---
title: Décisions techniques
description: Les principes et choix structurants qui guident l'architecture de Lumina OS.
---

# Décisions techniques

Cette page résume les choix structurants connus. Elle n'est pas un substitut aux spécifications détaillées du dépôt. Les décisions peuvent être révisées lorsqu'un prototype apporte de nouvelles données.

## Architecture générale

| Sujet | Direction retenue | État |
|---|---|---|
| Modèle de noyau | Microkernel hybride | Choix de conception |
| Architectures | Multi-architecture | Stratégie |
| Première cible | x86_64 | Priorité |
| Démarrage | UEFI | À implémenter |
| Langage principal du noyau | Rust `no_std` | Socle initial |
| Code bas niveau complémentaire | C et assembleur | Selon le besoin |
| Services | Majoritairement en espace utilisateur | Objectif d'architecture |
| Communication | IPC explicite | À concevoir et tester |

## Pourquoi un noyau hybride ?

Le projet veut limiter les responsabilités du noyau et isoler autant que possible les services. Certaines opérations nécessitent néanmoins des chemins rapides ou des mécanismes intégrés au noyau. Le terme « hybride » décrit cette recherche d'équilibre, pas une permission de tout placer dans l'espace noyau.

## Pourquoi x86_64 en premier ?

Commencer par une architecture réduit le nombre de variables à déboguer. x86_64 sous QEMU/OVMF fournit une cible pratique pour construire et automatiser le premier démarrage. Les autres architectures doivent arriver après stabilisation des interfaces communes.

## Pourquoi Rust `no_std` ?

Le noyau ne peut pas dépendre de l'environnement standard d'un système hôte. Rust sans bibliothèque standard permet de conserver une partie de ses garanties de sûreté tout en contrôlant l'allocation, les interruptions et les interfaces matérielles. Les blocs `unsafe` devront être petits, documentés et justifiés.

## Principes non négociables

- Les frontières entre noyau et espace utilisateur doivent être documentées.
- Les interfaces binaires doivent être versionnées.
- Les privilèges doivent être minimisés.
- Les performances doivent être mesurées avant d'ajouter de la complexité.
- Les fonctionnalités annoncées doivent être vérifiables.
- Les décisions importantes doivent laisser une trace et expliquer leurs compromis.

## Proposer une évolution

Une modification d'architecture doit expliquer le problème, les alternatives considérées, les conséquences sur la sécurité et les performances, le plan de migration et les tests nécessaires. Utilise les issues GitHub pour discuter avant d'introduire une rupture.
