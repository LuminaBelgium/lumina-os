---
title: Versions et publications
description: Comment Lumina prévoit de préparer, vérifier et publier ses versions.
---

# Versions et publications

Aucune version stable de Lumina OS n'est actuellement publiée. Cette page décrit le processus visé, qui sera ajusté à mesure que le projet gagnera en maturité.

## Niveaux de maturité envisagés

- **Développement** : changements fréquents, interfaces susceptibles d'évoluer, usage réservé aux contributeurs.
- **Alpha** : premières images expérimentales, périmètre limité et avertissements clairs.
- **Bêta** : fonctions principales intégrées, campagne de tests plus large et suivi structuré des régressions.
- **Stable** : critères de qualité, sécurité, documentation et compatibilité définis et vérifiés.

## Conditions minimales d'une publication

Une publication devrait inclure :

- un tag Git signé lorsque l'infrastructure de signature sera en place ;
- les notes de version et les changements incompatibles ;
- les sommes de contrôle des artefacts ;
- les instructions de test et les limites connues ;
- les versions de compilateur et les paramètres de build ;
- les rapports de tests associés au commit publié.

## Numérotation

Le projet vise une version sémantique de la forme MAJEUR.MINEUR.CORRECTIF lorsque les interfaces seront suffisamment définies. Avant cela, les numéros de version ne doivent pas laisser croire à une stabilité inexistante.

## Mises à jour et retour arrière

Les mises à jour atomiques, la vérification cryptographique et le retour à une version précédente sont des objectifs de conception. Ils ne sont pas encore des fonctions livrées.

## LTS

Une politique de support à long terme pourra être définie pour les éditions professionnelles et serveur. Les durées, engagements et calendriers ne sont pas encore décidés.
