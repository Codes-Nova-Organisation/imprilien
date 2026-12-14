# ADR-0008 : État souhaité et réconciliation plutôt qu'ordres ponctuels

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations
- Liés : ADR-0006, ADR-0007

## Contexte

Les postes s'éteignent, se mettent en veille, changent d'adresse (DHCP), se réinstallent ; les utilisateurs suppriment parfois une imprimante à la main ; une mise à jour Windows peut retirer un pilote. Un ordre ponctuel « ajoute l'imprimante X » envoyé à un poste éteint est perdu, et un ordre reçu deux fois peut créer un doublon (« Accueil (Copie 1) »).

## Forces en présence

- Fiabilité sur des postes intermittents vs. simplicité du protocole.
- Idempotence (rejouer sans effet de bord) vs. respect des modifications volontaires de l'utilisateur.

## Options étudiées

### Option A : ordres ponctuels avec file d'attente côté gestion
- Pour : intuitif.
- Contre : file à persister et à rejouer, ordre et doublons à gérer, dérive silencieuse si l'utilisateur supprime l'imprimante ensuite.

### Option B : état souhaité complet par poste + réconciliation (retenue)
- Pour : idempotent par construction (on compare l'état réel au souhaité) ; un poste éteint applique à son retour ; la dérive est corrigée et visible.
- Contre : il faut savoir distinguer ce qu'ImpriLien a créé de ce qui existait déjà, pour ne jamais supprimer l'existant de l'utilisateur.

## Décision

- La gestion tient le **plan** du parc (`C:\ProgramData\ImpriLien\plan.json`) : pour chaque poste, la liste complète des imprimantes souhaitées et celle par défaut, avec un numéro de version croissant.
- À chaque modification, et au retour en ligne d'un poste, la gestion envoie à l'agent **son état souhaité complet** (pas un delta) avec la version du plan. L'agent ignore une version inférieure ou égale à celle qu'il détient (pas de retour arrière en cas de messages croisés), l'enregistre (`C:\ProgramData\ImpriLien\etat.json`, écriture atomique : fichier temporaire puis `MoveFileExW` avec `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`) et réconcilie.
- Réconciliation de l'agent : au démarrage, à réception, puis périodiquement. Ajoute ce qui manque, retire **uniquement** ce qu'il a lui-même créé (inventaire de ses créations dans `etat.json`), ne touche jamais une imprimante préexistante sauf demande explicite (lien `Existante` retiré par l'utilisateur dans l'interface, après confirmation).
- Retour à la gestion : l'agent rapporte pour chaque lien l'état observé ; la gestion en déduit `EtatLien` (`Fait`, `EnCours`, `EnAttente` si le poste est hors ligne, `Echec(phrase)`).
- Une imprimante supprimée à la main sur le poste alors qu'elle est souhaitée est remise ; l'événement est journalisé et signalé par un message simple.

## Conséquences

- Positives : robustesse aux coupures ; aucun doublon ; état visible et vrai dans l'interface.
- Négatives : la gestion est l'autorité ; deux postes de gestion simultanés sur un même parc ne sont pas pris en charge (dernier écrit gagne). Un ADR ultérieur traitera la gestion multiple si le besoin apparaît.
- Risque : un plan corrompu supprimerait des liaisons. Parade : écriture atomique, sauvegarde de la version précédente (`plan.json.prec`), et l'agent ne supprime jamais que ses propres créations.

## Vérification

- Tests unitaires : calcul des actions (ajouter/retirer/conserver) à partir d'un état réel et d'un état souhaité, y compris idempotence (deux passes successives → aucune action à la seconde).
- Essai réel : lier un poste éteint, l'allumer, constater l'imprimante sans intervention ; supprimer l'imprimante à la main, constater sa remise.

## Références

- Microsoft Learn, « MoveFileExW function ».
- Principe des contrôleurs à boucle de réconciliation (modèle déclaratif), décrit notamment dans la documentation de Kubernetes, « Controllers ».
