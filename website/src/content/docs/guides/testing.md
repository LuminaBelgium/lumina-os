---
title: Tests et qualité
description: La stratégie de validation logicielle, noyau, émulation et matériel de Lumina OS.
---

# Tests et qualité

Un système d'exploitation ne devient pas fiable parce qu'il compile une fois. Lumina doit construire une chaîne de validation progressive, reproductible et liée aux commits.

## Niveaux de validation

1. **Qualité du code** : formatage, lint, analyse statique et revue.
2. **Tests unitaires** : fonctions indépendantes, structures de données et invariants.
3. **Tests d'interfaces** : ABI, structures partagées et erreurs IPC.
4. **Tests d'intégration** : interactions entre noyau, services et pilotes.
5. **Émulation** : démarrage sous QEMU/OVMF, tests de fumée et scénarios de panne.
6. **Matériel physique** : validation sur appareils documentés et répétition des scénarios importants.

## Contrôles actuellement configurés

La CI du workspace Rust exécute actuellement :

```bash
make test
```

Ces contrôles démarrent le noyau minimal en UEFI dans QEMU. Ils ne valident ni un noyau complet, ni le matériel réel, ni les pilotes.

## Résultats reproductibles

Chaque rapport devrait indiquer le commit testé, le système hôte et les versions des outils, les commandes utilisées, le résultat attendu et observé, les journaux utiles sans secrets et les limites connues.

## Critères de fusion

Une modification doit inclure des tests adaptés à son risque. Le code `unsafe` nécessite une justification de sûreté. Les changements d'architecture doivent mettre à jour les documents et interfaces concernés. Une CI verte ne remplace pas la revue technique.

## Prochain jalon qualité

Les prochaines étapes sont des tests de la frontière entre noyau et espace utilisateur, puis des essais sur matériel réel. Aucun n'est encore disponible.
