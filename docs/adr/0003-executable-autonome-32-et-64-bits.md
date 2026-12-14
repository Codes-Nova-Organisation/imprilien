# ADR-0003 : Exécutable autonome, CRT statique, builds 32 et 64 bits

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations
- Liés : ADR-0002, ADR-0005, ADR-0010

## Contexte

L'utilisateur ne doit rien installer d'autre qu'ImpriLien. Or un binaire MSVC lié dynamiquement dépend du « Microsoft Visual C++ Redistributable » (`vcruntime140.dll`, `ucrtbase.dll`). Sur Windows 7 SP1, l'UCRT n'est présent que si la mise à jour KB2999226 (ou un redistribuable) a été appliquée : fréquemment absent sur les postes jamais mis à jour.

Le parc contient des Windows 7 **32 bits** et des Windows 64 bits. Sur un Windows 64 bits, un processus 32 bits subit WOW64 : redirection du système de fichiers (`System32` → `SysWOW64`) et du registre (`HKLM\SOFTWARE` → `WOW6432Node`). Or l'installation de pilotes d'impression et l'appel à `rundll32 printui.dll` doivent se faire dans l'architecture native, sans quoi l'outil 32 bits de `SysWOW64` est lancé et installe des pilotes de la mauvaise architecture, ou échoue.

## Forces en présence

- Zéro prérequis vs. taille du binaire.
- Un seul fichier à distribuer (simplicité pour l'utilisateur) vs. justesse native sur 64 bits.

## Options étudiées

### Option A : CRT dynamique + redistribuable
- Pour : binaire plus petit.
- Contre : prérequis à installer ; échec silencieux (« VCRUNTIME140.dll introuvable ») sur Windows 7 non à jour. Écartée.

### Option B : un seul binaire 32 bits partout
- Pour : un seul fichier.
- Contre : sur 64 bits, opérations de spouleur et de pilotes sous WOW64 ; il faudrait contourner chaque redirection (`Sysnative`, `KEY_WOW64_64KEY`) et `splwow64` s'interpose ; source de défauts subtils.

### Option C : deux binaires, le 32 bits relance le 64 bits (retenue)
- Pour : tourne partout (le 32 bits est universel) et chaque opération sensible s'exécute nativement.
- Contre : deux fichiers dans le kit et dans `Program Files`.

## Décision

- CRT statique : `-C target-feature=+crt-static` pour les deux cibles (`.cargo/config.toml`). Aucun DLL hors système.
- Livrables : `ImpriLien.exe` (cible `i686-pc-windows-msvc`) et `ImpriLien-64.exe` (cible `x86_64-pc-windows-msvc`).
- Au démarrage, si le processus est 32 bits et que `IsWow64Process` indique un Windows 64 bits, et si `ImpriLien-64.exe` existe dans le même dossier, le processus relance celui-ci avec les mêmes arguments et se termine. S'il est absent, il continue en 32 bits en passant par `%windir%\Sysnative\` pour les outils système.
- L'installation copie, sur un Windows 64 bits, le binaire 64 bits comme exécutable du service.
- Profil `release` : `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- Manifeste incorporé à l'édition de liens (`/MANIFEST:EMBED /MANIFESTINPUT:`, voir `build.rs`) : `supportedOS` de Windows 7 à 10/11 (évite les shims de compatibilité et le mensonge de version), contrôles communs v6, `asInvoker` (l'élévation n'est demandée qu'au besoin, ADR-0005).

## Conséquences

- Positives : aucune installation préalable ; fonctionne sur un Windows 7 SP1 sans mise à jour.
- Négatives : binaires de quelques centaines de Kio à quelques Mio ; deux fichiers à maintenir dans le kit.
- Risque : un utilisateur ne copie que `ImpriLien.exe`. Parade : repli 32 bits avec `Sysnative` (fonctionnel, moins direct).

## Vérification

- `dumpbin /dependents dist\*.exe` : uniquement des DLL système (`KERNEL32`, `USER32`, `GDI32`, `gdiplus`, `WS2_32`, `ADVAPI32`, `winspool.drv`, `SHELL32`, `IPHLPAPI`…), aucun `VCRUNTIME*`, `MSVCP*`, `api-ms-win-crt-*`.
- `dumpbin /headers` : sous-système Windows, version de sous-système minimale ≤ 6.01 (Windows 7).

## Références

- Microsoft Learn, « C runtime (CRT) and C++ standard library (STL) .lib files ».
- Microsoft Learn, « File System Redirector » et « Registry Redirector » (WOW64).
- Microsoft Learn, « IsWow64Process function ».
- KB2999226, « Update for Universal C Runtime in Windows ».
