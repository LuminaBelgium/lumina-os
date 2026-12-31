---
title: Compte Lumina
description: État actuel du compte et des services connectés Lumina.
---

# Compte Lumina

L'espace de compte est expérimental. Il ne faut pas le considérer comme un service cloud prêt pour la production.

## Ce qui existe

- Une page de connexion et de création de compte.
- Un client navigateur Supabase.
- Une migration SQL initiale pour les profils et préférences.
- Des politiques Row Level Security prévues dans cette migration.
- Une migration complémentaire qui accorde explicitement les droits de lecture/écriture nécessaires au rôle authenticated et retire les droits de table à anon.

## Ce qui reste à valider

- Configuration des variables de build Hostinger.
- Application réelle de la migration dans le projet Supabase.
- Isolation des données entre deux comptes.
- Confirmation d'adresse e-mail.
- Connexion et déconnexion.
- Récupération et changement du mot de passe.
- Suppression du compte et traitement des données associées.

Le site attend les variables PUBLIC_SUPABASE_URL et PUBLIC_SUPABASE_PUBLISHABLE_KEY. Les noms actuellement visibles dans la configuration Hostinger ne correspondent pas encore à ces attentes. Aucune valeur de clé n'est publiée ici.

## Confidentialité et disponibilité

Le compte reste facultatif. Les fonctions de synchronisation, sauvegarde cloud et stockage Lumina ne sont pas disponibles. Ne saisis pas d'informations sensibles dans ce service expérimental.

[Consulter les instructions de configuration Supabase](https://github.com/LuminaBelgium/lumina-os/blob/main/docs/operations/supabase-setup.md).
