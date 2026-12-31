---
title: Questions fréquentes
description: Les réponses essentielles sur Lumina OS, son développement et sa disponibilité.
---

# Questions fréquentes

## Lumina OS est-il déjà disponible ?

Non. Lumina est encore au début de son développement. Il n'existe pas encore d'image ISO amorçable, d'installateur public ni de version stable. La page [Téléchargements](/guides/downloads/) indique explicitement ce qui est disponible.

## Puis-je installer Lumina sur mon ordinateur ?

Pas pour le moment. Le chargeur UEFI, le noyau amorçable et les pilotes nécessaires doivent encore être développés et testés. N'essaie pas d'installer des fichiers non officiels qui prétendent être Lumina.

## Quel matériel est ciblé en premier ?

La première cible de développement est x86_64 avec démarrage UEFI. ARM64 est prévu dans la stratégie multi-architecture. RISC-V reste une cible à plus long terme. Cela ne signifie pas que ces plateformes sont déjà prises en charge.

## Pourquoi Rust ?

Rust offre des garanties de sûreté mémoire utiles pour un système bas niveau. Le projet prévoit aussi du C et de l'assembleur lorsque les interfaces matérielles ou les contraintes d'architecture le nécessitent. Les outils de développement pourront utiliser d'autres langages.

## Le noyau est-il un microkernel ?

La direction retenue est un noyau hybride inspiré des principes microkernel : mécanismes minimaux dans le noyau, services isolés et échanges explicites via IPC. La conception exacte évoluera avec les prototypes et les mesures.

## Lumina sera-t-il gratuit ?

L'intention actuelle est de proposer une édition grand public gratuite. Des offres professionnelles, serveur ou de support sont envisagées, mais aucun tarif, engagement commercial ni calendrier n'est défini.

## Faut-il un compte Lumina ?

Non. Le compte est envisagé comme facultatif pour de futurs services de synchronisation. Il ne doit pas devenir une condition d'utilisation du système. La page [Compte Lumina](/account/) est expérimentale et ne signifie pas que le cloud est déjà disponible.

## Comment contribuer ?

Consulte le [guide de contribution](/guides/contributing/), puis ouvre une issue pour discuter d'un changement important. Les contributions doivent être testables, documentées et respectueuses de la sécurité.

## Où signaler une vulnérabilité ?

N'envoie pas de détails exploitables dans une issue publique. Suis la procédure privée indiquée dans la politique de sécurité du [dépôt GitHub](https://github.com/LuminaBelgium/lumina-os/security/policy).

## Quand sortira Lumina 0.1.0 ?

Aucune date n'est annoncée. Le jalon dépendra notamment d'un démarrage reproductible sous QEMU, de tests automatisés et d'une documentation d'installation vérifiée.
