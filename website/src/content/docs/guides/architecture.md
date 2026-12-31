---
title: Architecture
description: Les principes techniques et les frontières prévues dans l'architecture de Lumina OS.
---

# Architecture de Lumina OS

**Cette page décrit l'architecture visée, pas une implémentation complète.**

## Modèle de noyau

Lumina vise un noyau hybride inspiré des microkernels. Le noyau doit conserver les mécanismes qui nécessitent un privilège élevé, tandis que les services qui peuvent être isolés doivent fonctionner en espace utilisateur.

Les responsabilités envisagées du noyau comprennent :

- les primitives de mémoire et d'espaces d'adressage ;
- la gestion des threads et l'ordonnancement ;
- les interruptions et exceptions ;
- les primitives IPC ;
- le contrôle des capacités et des accès privilégiés ;
- l'accès matériel strictement nécessaire.

Les services prévus en espace utilisateur comprennent notamment les pilotes lorsque cela est possible, le stockage, les systèmes de fichiers, le réseau, la supervision des services, la configuration et les mises à jour.

## Démarrage

UEFI est le chemin de démarrage initial. Le premier jalon cible x86_64. Le chargeur devra vérifier l'environnement, préparer les informations nécessaires et transmettre au noyau une structure BootInfo versionnée.

Le contrat entre le chargeur et le noyau doit définir précisément les adresses, alignements, plages mémoire, versions et règles de propriété des données.

## Communication inter-processus

L'IPC est une frontière de sécurité centrale. Les messages devront avoir des contrats typés et documentés. Les capacités limiteront les ressources accessibles à chaque service.

Avant de stabiliser une ABI IPC, il faudra définir la propriété des buffers, leur durée de vie, l'annulation, les erreurs, les limites de taille et le comportement en cas de panne d'un service.

## Multi-architecture

Le code spécifique à une architecture doit rester derrière des interfaces étroites. Les abstractions communes ne doivent pas masquer les différences matérielles importantes.

ARM64 et RISC-V ne seront annoncés comme pris en charge qu'après des builds et tests indépendants sur chaque cible.

## Objectifs de conception

- Réduire la surface de code privilégié.
- Garder des interfaces explicites et versionnées.
- Prévoir les défaillances des services.
- Mesurer les coûts IPC et les chemins critiques.
- Documenter chaque bloc de code `unsafe`.
- Ne pas confondre architecture prévue et code fonctionnel.

Consulte aussi les [décisions techniques](/guides/decisions/) et la [feuille de route](/guides/roadmap/).
