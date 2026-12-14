# ImpriLien : architecture

But : dans une petite entreprise où cohabitent Windows 7, 10 et 11, une personne non technique voit tous les postes et toutes les imprimantes, et relie à la souris un ou plusieurs postes à une ou plusieurs imprimantes. Tout le technique (ports TCP/IP, pilotes, partages, pare-feu, droits) reste caché.

## Choix du langage et de l'interface

- **Rust 1.77.2, épinglé** (`rust-toolchain.toml`) : c'est la dernière version stable qui produit des exécutables pour Windows 7 ; 1.78 et suivantes exigent Windows 10. Ne pas monter la version sans abandonner Windows 7.
- **Un seul exécutable, sans installation de runtime** : CRT statique (`.cargo/config.toml`), aucune DLL à livrer, pas de .NET ni de Visual C++ Redistributable.
- **Deux builds** : `ImpriLien.exe` (32 bits, tourne partout, y compris Windows 7 32 bits encore courant) et `ImpriLien-64.exe`. Un exécutable 32 bits lancé sur un Windows 64 bits relance `ImpriLien-64.exe` s'il est à côté (les opérations de spouleur et de pilotes doivent tourner dans l'architecture native).
- **Interface Win32 dessinée en GDI+** (`windows-sys`) : GDI+ existe sur Windows 7 → 11, dessine des courbes et du texte lissés, et ne demande ni carte graphique ni OpenGL. Écarté : egui/eframe (OpenGL 2 ou wgpu ; en bureau à distance Windows 7 n'offre que OpenGL 1.1, l'écran resterait noir), Tauri/WebView2 (absent de Windows 7), .NET (choix de Rust par le propriétaire).
- **Dépendances au minimum** : `serde`, `serde_json`, `hmac`, `sha2`, `getrandom` 0.2 (la 0.3 appelle `ProcessPrng`, Windows 10 seulement), `windows-sys`. Pas de tokio : des fils `std` suffisent. `Cargo.lock` est généré avec `cargo +stable generate-lockfile` (résolveur qui respecte `rust-version = 1.77`), puis tout se compile en 1.77.2.
- **Pièges Windows 7 à respecter dans le code** : toute API apparue après Windows 7 (ex. `GetDpiForWindow`, `SetProcessDpiAwarenessContext`, `GetSystemDpiForProcess`) se charge dynamiquement (`GetProcAddress`) avec repli ; vérifier les imports du binaire avec `dumpbin /imports` avant livraison.

## Rôles d'un même exécutable

| Lancement | Rôle |
|---|---|
| double-clic | application : accueil (créer le parc, rejoindre le parc, poste relié) puis gestion |
| `--demo` | application avec données fictives (démonstration, captures, tests de l'interface) |
| `--service` | **agent**, service Windows « ImpriLien » (compte SYSTEM, démarrage automatique, redémarrage sur échec) |
| `--session` | **assistant de session**, lancé à chaque ouverture de session (clé `HKLM\…\Run`), dans le contexte de l'utilisateur |
| `--installer …`, `--desinstaller` | relancés par le moteur avec élévation UAC (`ShellExecuteExW` verbe `runas`, attente de fin) |

## Modules

- `src/modele.rs` : **contrat** entre moteur et interface (`ServiceParc`, `Instantane`). L'interface ne voit que lui.
- `src/coeur/` : moteur (découverte, protocole, sécurité, agent, assistant de session, spouleur, installation, stockage, journal).
- `src/interface/` : fenêtre, dessin GDI+, interactions, boîtes de dialogue, service de démonstration.

## Fonctionnement

### Le parc et sa clé
- **Créer le parc** (premier lancement, sur le poste de la personne qui gère) : génère une clé de 32 octets, l'enregistre dans `C:\ProgramData\ImpriLien\parc.json` (nom du parc, clé, rôle `console`), installe l'agent. Droits du fichier : SYSTEM, Administrateurs et l'utilisateur qui a créé le parc (l'application de gestion tourne sans élévation et doit lire la clé). Sur un simple poste, le fichier n'est lisible que par SYSTEM et les Administrateurs.
- **Ajouter un poste** : l'application prépare un **kit** sur une clé USB ou un dossier partagé (`ImpriLien - Ajouter un poste\` : les deux exécutables + `parc.cle`). Sur le poste, double-clic sur `ImpriLien.exe` du kit → « Relier ce poste au parc « X » » → un bouton → UAC → c'est fait. Aucune saisie.
- **Installation** : copie des exécutables dans `C:\Program Files\ImpriLien\`, service « ImpriLien » (SYSTEM, automatique, relance sur échec), clé `Run` pour l'assistant de session, règles de pare-feu entrantes pour le programme (`netsh advfirewall`, disponible sur Windows 7), raccourci Bureau « ImpriLien » sur le poste de gestion seulement.

### Réseau et sécurité
- **Agent** : écoute TCP 49731 ; **découverte** : UDP 49732 (diffusion sur l'adresse de diffusion de chaque interface IPv4, plus interrogation directe des adresses déjà connues).
- Trames : longueur u32 petit-boutiste + JSON. Enveloppe `{v, horodatage, nonce, corps, mac}` ; `mac` = HMAC-SHA256(clé du parc, horodatage ‖ nonce ‖ corps). Refus si écart d'horloge > 5 min ou nonce déjà vu. La réponse de découverte ne donne que l'empreinte du parc (8 premiers octets de SHA-256("imprilien-parc" ‖ clé)) pour ne montrer que les postes du même parc.
- Côté poste, l'assistant de session lit l'**état souhaité** auprès de l'agent local en boucle locale (127.0.0.1, lecture seule, sans commande possible).

### État souhaité (et non des ordres ponctuels)
La gestion envoie à chaque agent la **liste complète** des imprimantes que son poste doit avoir (avec la par défaut). L'agent l'enregistre (`C:\ProgramData\ImpriLien\etat.json`) et la **réconcilie** au démarrage puis en continu : un poste éteint au moment de la liaison la reçoit à son prochain démarrage (lien « En attente »). La gestion garde aussi son plan (`C:\ProgramData\ImpriLien\plan.json`).

### Ce que fait l'agent pour relier une imprimante
- **Imprimante réseau** : port TCP/IP standard (`XcvData` « AddPort », RAW 9100) ; pilote : un pilote déjà installé dont le nom correspond au modèle (lu en SNMP), sinon installation depuis les pilotes fournis par Windows (`printui.dll,PrintUIEntry /ia /m "<modèle>"`), sinon pilote générique de classe Microsoft (PCL6 ou PostScript, Windows 8 et plus) ; à défaut, échec avec une phrase simple (« Il manque le pilote de cette imprimante sur ce poste… »). Imprimante ajoutée pour toute la machine.
- **Imprimante branchée sur un autre poste** : l'agent du poste hôte la **partage** (nom de partage nettoyé) et ouvre la règle de pare-feu « Partage de fichiers et d'imprimantes » par son nom indirect `@FirewallAPI.dll,-28502` (indépendant de la langue de Windows). L'agent du poste client pré-installe le pilote en se connectant lui-même (SYSTEM) puis ajoute la connexion pour tous les utilisateurs (`printui /ga`) ; l'assistant de session l'ajoute aussitôt pour l'utilisateur ouvert (`AddPrinterConnectionW`), sans redémarrer le spouleur.
- **Imprimante par défaut** : propre à chaque utilisateur, appliquée par l'assistant de session (`SetDefaultPrinterW`).
- Imprimantes virtuelles masquées : Microsoft Print to PDF, XPS, OneNote, Fax, ports `PORTPROMPT:`, `nul:`, `SHRFAX:`, etc.

### Limites connues (à dire au client, jamais à cacher)
- Un poste en **groupe de travail** (sans domaine) qui se connecte à une imprimante partagée par un autre poste a besoin d'un compte reconnu sur le poste hôte : sinon l'échec l'explique en une phrase.
- Sans pilote disponible pour un modèle sur Windows 7, il faut l'installer une fois sur ce poste.
- L'exécutable n'est pas encore signé : SmartScreen avertit au premier lancement (signature de code : plage d'ADR 0300).

## Construire

```
cargo build --release --target i686-pc-windows-msvc     # ImpriLien.exe (32 bits, universel)
cargo build --release --target x86_64-pc-windows-msvc   # ImpriLien-64.exe
```
Le script `construire.ps1` produit `dist\ImpriLien.exe` et `dist\ImpriLien-64.exe`.
