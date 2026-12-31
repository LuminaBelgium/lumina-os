---
title: Compatibilité matérielle
description: Plateformes visées, méthode de validation et état du support matériel de Lumina OS.
---

# Compatibilité matérielle

Lumina ne publie pas encore de liste de matériel pris en charge. La compatibilité ne sera annoncée qu'après des tests reproductibles.

## Priorités de plateforme

| Plateforme | Intention | État |
|---|---|---|
| x86_64 + UEFI | Première cible de développement | En préparation |
| ARM64 | Port multi-architecture | Prévu |
| RISC-V | Port à plus long terme | À étudier |

Ces lignes décrivent des priorités, pas une compatibilité actuelle.

## Comment un appareil sera-t-il validé ?

Un rapport de compatibilité devra préciser :

- le fabricant, le modèle et la révision de l'appareil ;
- le processeur et les composants concernés ;
- la version du firmware et les réglages UEFI ;
- le commit et l'image testés ;
- l'environnement de test, notamment QEMU ou matériel physique ;
- les fonctions effectivement vérifiées et les limites rencontrées.

## Périphériques

Le support du stockage NVMe/SATA, des contrôleurs USB, des cartes réseau, du Wi-Fi, du Bluetooth et des périphériques graphiques devra être développé progressivement. La présence d'un standard ne garantit pas que chaque contrôleur qui l'implémente fonctionnera.

## Émulation avant matériel réel

QEMU et OVMF doivent permettre de reproduire les premiers scénarios de démarrage et de test. L'émulation facilite la CI, mais elle ne remplace pas les essais sur plusieurs appareils physiques.

## Signaler un appareil

Les rapports de test sont les bienvenus dans le dépôt. Inclue les informations ci-dessus et évite de publier des numéros de série ou d'autres identifiants personnels.
