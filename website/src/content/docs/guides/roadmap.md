---
title: Feuille de route
description: Les étapes techniques prioritaires pour construire Lumina OS jusqu'à son premier jalon amorçable.
---

# Feuille de route

Lumina 0.1.0 doit être un premier jalon technique vérifiable, pas une promesse de système prêt pour le grand public. L'ordre ci-dessous privilégie les fondations et les preuves de fonctionnement.

## Phase 0 · Fondations du projet

- Documentation produit et technique.
- Dépôt public, conventions de contribution et politiques de sécurité.
- CI Rust et construction du site.
- Stabilisation de la spécification de démarrage et de l'ABI BootInfo.
- Décision sur la licence et la gouvernance du code.

**Critère de sortie :** les choix structurants sont documentés et les contrôles de base sont reproductibles.

## Phase 1 · Premier démarrage x86_64

- Créer un chargeur UEFI minimal.
- Définir le transfert BootInfo vers le noyau.
- Préparer l'image de démarrage.
- Ajouter la sortie série et la gestion des paniques.
- Démarrer sous QEMU/OVMF.
- Automatiser un test de fumée dans la CI.

**Critère de sortie :** un artefact identifié par commit démarre de façon reproductible dans l'émulateur et produit des journaux vérifiables.

## Phase 2 · Primitives du noyau

- Gestionnaire de mémoire physique et virtuelle.
- Exceptions, interruptions et temporisation.
- Ordonnanceur et tâches de base.
- Frontière utilisateur/noyau.
- Première version testée de l'IPC.

**Critère de sortie :** les primitives ont des tests unitaires et d'intégration adaptés.

## Phase 3 · Services essentiels

- Gestionnaire de services.
- Première tâche en espace utilisateur.
- Service de journalisation.
- Prototype de stockage et de système de fichiers.
- Première interface réseau lorsque les fondations le permettent.

**Critère de sortie :** les services communiquent avec des interfaces documentées et des privilèges limités.

## Phase 4 · Expérience utilisateur

- Console système et outils d'administration.
- Environnement graphique progressif.
- Gestionnaire de paquets expérimental.
- Outils développeurs et SDK initial.

**Critère de sortie :** les scénarios d'utilisation annoncés sont documentés et testés.

## Après le premier jalon

ARM64, RISC-V, compatibilité applicative, cloud, boutique, certifications matérielles et éditions commerciales viendront après la stabilisation des interfaces et du modèle de sécurité.

## Comment suivre le travail ?

Les issues et pull requests du [dépôt GitHub](https://github.com/LuminaBelgium/lumina-os) montrent le travail concret. Une étape n'est terminée que lorsque le code est fusionné, les contrôles passent et les résultats sont documentés.
