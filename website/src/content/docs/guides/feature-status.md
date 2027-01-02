---
title: État des fonctionnalités
description: Ce qui existe aujourd'hui, ce qui est en conception et ce qui reste à développer.
---

# État des fonctionnalités

Cette page distingue le code présent dans le dépôt des objectifs à long terme. Une ligne de roadmap n'est pas une fonction disponible.

## Fondations du projet

| Élément | État |
|---|---|
| Dépôt public et documentation | Disponible |
| Site de présentation | Code publié, déploiement à vérifier |
| CI Rust de base | Configurée |
| Socle Rust `no_std` | Fondation initiale |
| Spécification de démarrage | À approfondir |
| Licence définitive du système | À décider |

## Noyau et démarrage

| Élément | État |
|---|---|
| Chargeur UEFI | Testé dans QEMU/OVMF uniquement |
| Noyau amorçable | Noyau minimal testé dans QEMU/OVMF |
| Gestion mémoire complète | Partielle, QEMU uniquement |
| Interruptions et exceptions | Exceptions et timer, QEMU uniquement |
| Ordonnanceur préemptif | Threads, un seul processeur, QEMU uniquement |
| Mode utilisateur et syscalls | Processus de test isolés, QEMU uniquement |
| IPC utilisable | À développer |
| Support multicœur | À développer |

## Plateformes et périphériques

| Élément | État |
|---|---|
| Cible de développement x86_64 | Prioritaire |
| ARM64 | Prévu, non pris en charge |
| RISC-V | Envisagé à long terme |
| Pilotes matériels certifiés | Aucun |
| Liste de matériel compatible | Non publiée |

## Expérience et services

| Élément | État |
|---|---|
| Interface graphique Lumina | Direction de conception |
| Gestionnaire de paquets | À concevoir |
| Boutique d'applications | À concevoir |
| Réseau et stockage | Conception initiale |
| Compatibilité Linux/Windows | Objectif futur |
| Cloud et synchronisation | Concept produit |
| Compte Lumina | Prototype web expérimental |

## Comment interpréter ces statuts ?

- **Disponible** : une ressource ou un composant existe et peut être consulté.
- **Fondation initiale** : une structure de code existe, mais elle ne constitue pas un système complet.
- **En conception** : les objectifs et interfaces sont étudiés.
- **À développer** : aucune implémentation utilisable n'est annoncée.
- **Prévu** : une intention de projet, sans garantie de calendrier.

Pour connaître les prochaines étapes, consulte la [feuille de route](/guides/roadmap/).
