# ADR-NNNN : Titre court à l'indicatif (« Utiliser X pour Y »)

- Statut : Proposée | Acceptée | Remplacée par ADR-NNNN | Abandonnée
- Date : AAAA-MM-JJ
- Portée : fondations | moteur | interface | exploitation
- Liés : ADR-NNNN, ADR-NNNN

## Contexte

Le problème, tel qu'il se pose réellement : contraintes du terrain (parc mixte Windows 7/10/11, utilisateurs non techniques, absence fréquente de domaine), faits techniques datés et versionnés (version de Windows, build, KB, version de Rust), ce qui rend la décision nécessaire maintenant.

## Forces en présence

Les exigences qui tirent dans des sens opposés (compatibilité, sécurité, simplicité d'usage, coût de maintenance, taille, performances). Quantifier dès que possible.

## Options étudiées

### Option A : …
- Pour : …
- Contre : …

### Option B : …
- Pour : …
- Contre : …

(Au moins deux options, dont celle retenue. Une option écartée l'est pour une raison vérifiable.)

## Décision

Ce qui est retenu, assez précisément pour être appliqué sans interprétation : API exactes, constantes, valeurs, formats, versions.

## Conséquences

- Positives : …
- Négatives et dette assumée : …
- Risques et parades : …

## Vérification

Comment on prouve que la décision est appliquée et tient : test automatisé, commande (`dumpbin /imports`, `cargo test`), mesure, capture, essai sur un poste réel (version de Windows précisée).

## Références

Titres exacts des documents (Microsoft Learn, KB, RFC, notes de version). Pas d'URL inventée : à défaut de certitude, le titre seul.
