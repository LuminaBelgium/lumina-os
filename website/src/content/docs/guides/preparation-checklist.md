---
title: Préparation avant le développement
description: Liste de contrôle des éléments à préparer avant le premier jalon noyau.
---

# Préparation avant le développement

Cette liste distingue les éléments déjà présents des vérifications encore nécessaires. Une case n'est cochée que lorsqu'une preuve existe.

## Identité et marque

- [x] Nom de travail Lumina OS.
- [x] Première identité visuelle et fichiers SVG.
- [ ] Recherche de noms similaires dans les bases BOIP et EUIPO.
- [ ] Vérification de la provenance et des droits sur chaque élément graphique.
- [ ] Décision finale sur le nom après recherche.

## Site et présence publique

- [x] Source du site Astro/Starlight.
- [x] Documentation et page de statut.
- [ ] Vérifier toutes les pages en navigateur sur ordinateur et mobile.
- [ ] Tester les formulaires et le parcours de compte.
- [ ] Vérifier que les pages juridiques sont identifiées comme brouillons tant qu'elles ne sont pas validées.

## GitHub et sécurité

- [x] Dépôt public et documentation de contribution.
- [x] Workflows CI et publication documentaire.
- [ ] Vérifier que la CI Rust est verte sur le dernier commit.
- [ ] Configurer les règles de protection de branche si disponibles.
- [ ] Vérifier les permissions des collaborateurs et applications.
- [ ] Scanner l'historique pour détecter d'éventuels secrets publiés.
- [ ] Définir les licences des composants et les règles de contribution.

## Supabase et données

- [x] Projet Supabase et migration initiale présents dans le dépôt.
- [ ] Comparer la migration avec le schéma réellement appliqué.
- [ ] Tester RLS sur les deux tables.
- [ ] Tester inscription, confirmation, connexion et récupération du mot de passe.
- [ ] Garder toute clé secrète côté serveur.
- [ ] Définir export et suppression des données avant collecte réelle.

## Juridique et organisation

- [x] Brouillons de documents juridiques.
- [x] Modèle d'organisation du projet.
- [ ] Définir les licences et la propriété intellectuelle.
- [ ] Préparer les règles d'arrivée et de départ des futurs partenaires.
- [ ] Faire relire les documents avant une activité commerciale.
- [ ] Décider du moment de constitution de la société ; aucune société n'est actuellement déclarée ici.

## Critère de démarrage technique

Le premier jalon peut commencer lorsque le périmètre est gelé, les instructions de build reproductibles, la CI actuelle vérifiée, les licences clarifiées et le site honnête sur l'état réel du projet.

Cette checklist est un outil de suivi, pas une certification de conformité.
