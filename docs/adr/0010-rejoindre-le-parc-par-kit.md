# ADR-0010 : Rejoindre le parc par un kit, sans saisie

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (expérience, sécurité)
- Liés : ADR-0009, ADR-0014

## Contexte

Chaque poste doit recevoir l'agent et la clé du parc. Les personnes qui le font ne sont pas techniciennes : elles savent brancher une clé USB et double-cliquer, pas recopier une clé hexadécimale ni configurer un partage réseau. Un code court (6 chiffres) serait simple, mais sa faible entropie (10⁶) n'est acceptable que s'il sert à un appairage bref, surveillé, et non comme secret durable.

## Forces en présence

- Simplicité extrême (ADR-0014) vs. secret fort (ADR-0009).
- Fonctionnement sans réseau préalablement configuré (le poste n'est pas encore relié).

## Options étudiées

### Option A : saisie de la clé du parc
- Contre : 64 caractères hexadécimaux, erreurs de saisie, inenvisageable. Écartée.

### Option B : code d'appairage à 6 chiffres, valable tant que la fenêtre « Ajouter un ordinateur » est ouverte, puis échange de la clé
- Pour : rien à transporter.
- Contre : il faut un échange de clé protégé par un code faible (PAKE de type SPAKE2 pour ne pas exposer la clé à une écoute) : complexité cryptographique et dépendances ; double manipulation (deux écrans ouverts en même temps). À reconsidérer plus tard (ADR futur).

### Option C : kit sur clé USB ou dossier partagé (retenue)
- Pour : zéro saisie ; la clé forte voyage sur un support physique ; fonctionne même sans réseau au moment de l'installation.
- Contre : le support contient la clé du parc ; il faut le garder ou l'effacer.

## Décision

- « Ajouter un ordinateur » → « Préparer la clé USB… » → choix du dossier (`SHBrowseForFolderW`) → création de `ImpriLien - Ajouter un poste\` contenant `ImpriLien.exe`, `ImpriLien-64.exe` et `parc.cle` (nom du parc, clé, adresse du poste de gestion et port, en JSON).
- Au lancement, si `parc.cle` est présent à côté de l'exécutable et que le poste n'est pas déjà dans ce parc, l'accueil est `RejoindreParc` : un écran, un bouton « Relier cet ordinateur », une invite UAC, puis « C'est fait ».
- Si le poste appartient déjà à un autre parc, l'écran le dit et demande confirmation avant de changer de parc.
- Après l'installation, l'interface rappelle simplement de ranger ou d'effacer la clé USB (« Elle permet d'ajouter des ordinateurs à votre parc »).
- Le poste nouvellement installé s'annonce immédiatement à l'adresse de gestion contenue dans le kit, en plus de la découverte UDP (ADR-0011), pour apparaître sans attendre.

## Conséquences

- Positives : ajout d'un poste en un double-clic et un clic ; aucune donnée à recopier.
- Négatives : un kit égaré permet d'ajouter un poste au parc (donc de commander les autres) : risque assumé, rappelé à l'utilisateur, et traité à terme par la rotation de clé (ADR-0009, dette).
- Risque : SmartScreen bloque l'exécutable non signé lancé depuis une clé USB (« Windows a protégé votre ordinateur »). Parade : signature de code (plage 0300).

## Vérification

- Essai sur Windows 7, 10 et 11 : kit préparé, double-clic, un clic, UAC, poste visible dans la gestion en moins de 10 s.
- Kit d'un autre parc : demande de confirmation affichée.

## Références

- Microsoft Learn, « SHBrowseForFolderW function ».
- RFC 9382, « SPAKE2, a Password-Authenticated Key Exchange » (option B, écartée pour la 0.1).
