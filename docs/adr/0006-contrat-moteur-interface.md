# ADR-0006 : Contrat moteur ↔ interface : `ServiceParc` et `Instantane`

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations
- Liés : ADR-0004, ADR-0008

## Contexte

Le moteur (réseau, spouleur, service) et l'interface (dessin, souris) sont écrits en parallèle et n'évoluent pas au même rythme. L'utilisateur ne doit jamais voir un terme technique : il faut une frontière qui garantisse que l'interface n'a accès qu'à des notions métier (« ordinateur », « imprimante », « lien ») et à des phrases déjà rédigées.

## Forces en présence

- Développement parallèle et testabilité de l'interface sans réseau ni Windows configuré.
- Réactivité : l'interface ne doit jamais se figer pendant une opération réseau (délais de plusieurs secondes vers un poste éteint).
- Simplicité : pas de bus d'événements complexe.

## Options étudiées

### Option A : l'interface appelle directement les fonctions du moteur
- Pour : aucune abstraction.
- Contre : couplage, interface figée sur les appels bloquants, impossible à tester sans réseau.

### Option B : flux d'événements différentiels (ajouté, modifié, supprimé)
- Pour : efficace pour de grands volumes.
- Contre : ordre et pertes d'événements à gérer, état reconstruit côté interface ; complexité injustifiée pour quelques dizaines d'objets.

### Option C : instantané complet + notification + commandes non bloquantes (retenue)
- Pour : l'interface relit toujours un état cohérent ; aucune désynchronisation possible ; un service fictif (`--demo`) implémente le même trait.
- Contre : copie de l'état à chaque notification (négligeable : quelques Kio).

## Décision

- `src/modele.rs` définit le trait `ServiceParc: Send + Sync` et les types `Instantane`, `Poste`, `Imprimante`, `Lien`, `Message`, `Accueil`. C'est le **seul** module que l'interface importe.
- Notification : `abonner(Box<dyn Fn() + Send + Sync>)`. Le moteur l'appelle depuis n'importe quel fil ; l'interface y poste `WM_APP+1` (`PostMessageW`) et relit `instantane()` dans le fil de la fenêtre. Plusieurs notifications rapprochées se fusionnent naturellement (un message en attente suffit).
- Commandes (`relier`, `delier`, `definir_par_defaut`, `rechercher`, …) **non bloquantes** : elles enregistrent l'intention et rendent la main ; l'avancement apparaît dans l'instantané (`EtatLien::EnCours` → `Fait`/`EnAttente`/`Echec`). Exceptions documentées : `creer_parc` et `rejoindre_parc` bloquent (UAC + installation) et sont appelées depuis un fil de l'interface.
- Tous les textes visibles (`Message::texte`, `EtatLien::Echec`, `Err(String)`) sont rédigés par le moteur en français simple ; l'interface les affiche sans les transformer.
- Identifiants stables : `IdPoste` = `MachineGuid` (`HKLM\SOFTWARE\Microsoft\Cryptography`) ; `IdImprimante` = `ip:<adresse>` pour une imprimante réseau, `poste:<IdPoste>:<nom Windows>` pour une imprimante branchée.
- Toute modification de `modele.rs` passe par un ADR (contrat partagé).

## Conséquences

- Positives : interface testable et capturable sans réseau ; aucune opération réseau dans le fil de la fenêtre.
- Négatives : les textes visibles vivent dans le moteur (traduction future en arabe à prévoir côté moteur).
- Risque : `MachineGuid` dupliqué sur des postes clonés sans Sysprep. Parade (moteur) : détecter deux postes de même identifiant et de noms différents, et le signaler.

## Vérification

- L'interface compile en n'important que `crate::modele` (revue : `grep "crate::coeur" src/interface` vide).
- `--demo` fonctionne sans réseau.

## Références

- Microsoft Learn, « PostMessageW function », « Using Messages and Message Queues ».
