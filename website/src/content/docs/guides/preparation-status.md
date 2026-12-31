---
title: État de préparation du projet
description: Avancement vérifié des six chantiers préparatoires de Lumina OS.
---

# État de préparation du projet

Cette page distingue les documents préparés, les opérations réellement exécutées et les validations encore nécessaires.

| Chantier | État actuel |
|---|---|
| Identité, domaine et marque | Lumina conservé comme nom de travail ; recherche juridique complète et domaine personnalisé encore à faire |
| Juridique et propriété intellectuelle | Dossier de brouillons et registre IP préparés ; revue juridique et licence à finaliser |
| Site et services numériques | Build Hostinger réussi le 31/12/2026 ; 33 pages générées et publiées ; test navigateur public encore nécessaire |
| GitHub, Supabase et sécurité | CI, lockfile et Dependabot en place ; règles de branche, licence et tests Supabase encore à finaliser |
| Organisation et communauté | Gouvernance, contribution, sécurité et onboarding mainteneur documentés ; contrôles d'accès à vérifier |
| Business plan et modèle commercial | Business plan, modèle commercial et registre de validation préparés ; entretiens, devis et prix encore à valider |

## Site et services : dernière vérification

Le dernier build Hostinger a été terminé avec succès depuis le dépôt LuminaBelgium/lumina-os, branche main, commit cfd458c24dd9ef44aded8c06f8f5a21d9a0fdb2c.

- 33 pages statiques ont été générées.
- Les pages de compte et de documentation sont incluses.
- Les fichiers ont été publiés dans public_html.
- Le scan de dépendances Hostinger après ce déploiement n'a retourné aucun finding.

Le site n'a pas encore passé un test complet dans un navigateur externe. Le build réussi ne prouve pas à lui seul que chaque parcours utilisateur fonctionne.

## Points restant à traiter

- Le nom Lumina est conservé comme nom de travail, mais la recherche BOIP/EUIPO complète reste nécessaire.
- Aucun domaine personnalisé n'a été acheté.
- Les documents juridiques sont des brouillons ; l'opérateur légal, l'adresse et la structure d'entreprise restent à clarifier.
- Les variables Hostinger actuellement visibles (SUPABASE_URL, SUPABASE_API_KEY) ne correspondent pas aux noms attendus par le code Astro (PUBLIC_SUPABASE_URL, PUBLIC_SUPABASE_PUBLISHABLE_KEY). Les valeurs sont masquées et doivent être vérifiées dans les dashboards avant toute modification.
- Les migrations Supabase, les politiques RLS et l'isolation entre comptes doivent être testées.
- Les règles de protection de la branche principale, GitHub Discussions et les topics du dépôt restent à configurer.
- Le dépôt n'a pas encore de licence logicielle déclarée.
- Aucun entretien de validation du marché ni prévisionnel financier fondé sur des devis n'est encore enregistré.

## Dossier détaillé

Le suivi, les preuves et les critères de passage sont dans le [registre de préparation pré-lancement](https://github.com/LuminaBelgium/lumina-os/blob/main/docs/strategy/pre-launch-readiness.md).

Le projet ne prétend pas être une société constituée, une marque déposée ou un OS commercial prêt à l'emploi.
