# ADR-0002 : Rust 1.77.2 épinglé pour cibler Windows 7

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations
- Liés : ADR-0003, ADR-0013

## Contexte

Les entreprises visées font cohabiter Windows 7 SP1 (souvent des postes de caisse, de comptabilité ou de production jamais migrés, parfois en 32 bits), Windows 10 et Windows 11. ImpriLien doit s'exécuter sur **tous** les postes du parc, puisque chaque poste porte un agent (ADR-0007).

Depuis **Rust 1.78** (mai 2024), les cibles de premier rang `x86_64-pc-windows-msvc`, `i686-pc-windows-msvc` (et leurs équivalents `-gnu`) exigent **Windows 10** au minimum : la bibliothèque standard appelle directement des API absentes de Windows 7 (par exemple `ProcessPrng` pour l'aléa, `WaitOnAddress`/`WakeByAddress*` pour la synchronisation), sans repli. Le support de Windows 7 a été déplacé vers des cibles dédiées de troisième rang, `x86_64-win7-windows-msvc` et `i686-win7-windows-msvc`, sans binaires précompilés de la bibliothèque standard.

**Rust 1.77.2** (avril 2024) est la dernière version stable dont la bibliothèque standard prend en charge Windows 7 (chargement dynamique des API récentes avec repli).

## Forces en présence

- Compatibilité Windows 7 obligatoire (exigence du client) vs. accès aux versions récentes du langage et des crates.
- Reproductibilité de la construction (aucune chaîne nocturne) vs. sécurité de la chaîne d'outils (correctifs du compilateur).
- Coût de maintenance : épingler fige aussi les versions des crates (leur `rust-version`).

## Options étudiées

### Option A : Rust stable récent, Windows 10+ seulement
- Pour : langage et écosystème à jour.
- Contre : exclut les postes Windows 7, donc le cœur du besoin. Écartée.

### Option B : cibles `*-win7-windows-msvc` avec une chaîne nocturne et `-Z build-std`
- Pour : compilateur récent.
- Contre : troisième rang (aucune garantie de construction ni de test par le projet Rust), nocturne obligatoire (instabilité, reproductibilité difficile), `build-std` recompile la bibliothèque standard à chaque construction propre ; chaque crate doit en outre gérer ces cibles (`cfg(target_vendor = "win7")`). Risque d'incident plus élevé que le gain.

### Option C : Rust 1.77.2 stable, épinglé (retenue)
- Pour : chaîne stable, binaires officiels de la bibliothèque standard, compatibilité Windows 7 garantie par la version, cibles de premier rang.
- Contre : langage figé à 1.77 (pas de fonctionnalités ultérieures) ; crates limitées à celles dont la `rust-version` ≤ 1.77 ; plus de correctifs du compilateur.

### Option D : autre langage (C# .NET Framework 4.x, C++)
- Pour : .NET Framework 4.8 est présent sur Windows 10/11 et installable sur Windows 7 SP1 ; C++ Win32 tourne partout.
- Contre : le propriétaire a demandé Rust ; .NET impose un runtime (absent par défaut sur Windows 7 SP1 en version 4.8) ; C++ n'apporte pas la sûreté mémoire, alors qu'ImpriLien écoute sur le réseau avec des droits SYSTEM (ADR-0009).

## Décision

- `rust-toolchain.toml` : `channel = "1.77.2"`, cibles `x86_64-pc-windows-msvc` et `i686-pc-windows-msvc`, profil `minimal`.
- `Cargo.toml` : `rust-version = "1.77"`.
- Le code n'appelle **statiquement** aucune API Win32 apparue après Windows 7 ; toute API plus récente est chargée par `GetProcAddress` avec un chemin de repli (par exemple `GetDpiForWindow`, Windows 10 1607).
- Toute montée de version de Rust au-delà de 1.77.x exige un ADR qui acte l'abandon de Windows 7 ou le passage aux cibles `win7` (option B).

## Conséquences

- Positives : un seul binaire par architecture, valable de Windows 7 SP1 à Windows 11 ; construction reproductible.
- Négatives : pas de correctifs du compilateur après 1.77.2 ; écosystème de crates figé (voir ADR-0013 pour la résolution compatible).
- Risque : une crate transitive qui appelle une API Windows 8+ (cas réel : `getrandom` 0.3 et `ProcessPrng`). Parade : vérification des imports du binaire (ci-dessous) avant toute livraison.

## Vérification

- `rustup show` dans le dépôt indique 1.77.2.
- Avant chaque livraison : `dumpbin /imports dist\ImpriLien.exe` et `dist\ImpriLien-64.exe` ; aucune fonction importée statiquement ne doit être absente de Windows 7 SP1 (contrôle manuel ou liste de référence, notamment pas de `ProcessPrng`, `WaitOnAddress`, `GetSystemTimePreciseAsFileTime` en import direct, `GetDpiForWindow`, `SetThreadDescription`).
- Essai de lancement réel sur Windows 7 SP1 32 et 64 bits avant toute version publique.

## Références

- Rust Blog, « Updated baseline standards for Windows targets » (février 2024).
- Notes de version de Rust 1.78.0.
- The rustc book, « Platform Support » : `x86_64-win7-windows-msvc`, `i686-win7-windows-msvc`.
