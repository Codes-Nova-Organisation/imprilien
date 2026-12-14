# ImpriLien

**Relier les ordinateurs aux imprimantes, à la souris, sans rien de technique.**

ImpriLien montre tous les ordinateurs et toutes les imprimantes d'une entreprise sur un seul écran. On glisse un ordinateur vers une imprimante : c'est relié. On peut relier plusieurs ordinateurs d'un coup, choisir l'imprimante par défaut, retirer une liaison. Ports, pilotes, partages, pare-feu et droits restent cachés.

- Fonctionne sur **Windows 7 SP1, Windows 10 et Windows 11**, en 32 et 64 bits, y compris en bureau à distance.
- Un seul fichier, rien à installer en plus (pas de .NET, pas de Visual C++ Redistributable).
- Ajout d'un ordinateur : une clé USB préparée par ImpriLien, un double-clic, un clic.

> État : en développement (version 0.1). Pas encore de version publiée.

## Comment ça marche

Chaque ordinateur relié reçoit un petit service ImpriLien. L'ordinateur de gestion décide quelles imprimantes chaque ordinateur doit avoir ; chaque service applique et maintient cet état, même si l'ordinateur était éteint au moment de la décision. Les échanges sont authentifiés par une clé propre à l'entreprise.

Détails : [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) et les décisions d'architecture dans [docs/adr/](docs/adr/README.md).

## Construire

Prérequis : Rust via `rustup` (la version 1.77.2 est choisie automatiquement par `rust-toolchain.toml`), Visual Studio Build Tools (MSVC, x86 et x64).

```powershell
cargo build --release --target i686-pc-windows-msvc     # ImpriLien.exe (32 bits, universel)
cargo build --release --target x86_64-pc-windows-msvc   # ImpriLien-64.exe
cargo test --target x86_64-pc-windows-msvc
```

Démonstration sans réseau : `ImpriLien.exe --demo`.

## Décisions d'architecture

Toutes les décisions sont consignées dans des ADR : [docs/adr/](docs/adr/README.md).

---

Un produit CodesNova.
