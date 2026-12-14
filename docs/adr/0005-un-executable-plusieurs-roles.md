# ADR-0005 : Un exécutable, plusieurs rôles choisis par argument

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations
- Liés : ADR-0003, ADR-0007, ADR-0010

## Contexte

ImpriLien exécute quatre natures de code aux privilèges différents : l'application (utilisateur standard, interactive), l'agent (service, compte SYSTEM), l'assistant de session (utilisateur, sans fenêtre) et l'installation (administrateur, après UAC). Le kit d'ajout d'un poste (ADR-0010) doit rester trivial : un double-clic.

## Forces en présence

- Séparation des privilèges vs. simplicité de distribution (un seul fichier par architecture).
- Surface d'attaque : un binaire SYSTEM ne doit pas embarquer de code inutile exposé au réseau.

## Options étudiées

### Option A : un binaire par rôle (application, service, assistant, installeur)
- Pour : chaque binaire minimal.
- Contre : 4 × 2 architectures = 8 fichiers ; versions à garder synchrones ; kit plus complexe.

### Option B : un installeur MSI + binaires
- Pour : standard en entreprise, déploiement par GPO.
- Contre : création et maintenance du MSI (WiX), signature, et l'utilisateur non technique ne déploie pas par GPO. À reconsidérer pour les clients gérés (plage 0300).

### Option D : un binaire, rôle choisi par le premier argument (retenue)
- Pour : un fichier par architecture ; la version est par construction la même pour tous les rôles ; l'élévation consiste à se relancer soi-même avec `runas`.
- Contre : le code de l'interface est présent dans le processus SYSTEM (non exécuté). Le binaire SYSTEM n'expose cependant que le protocole authentifié (ADR-0009).

## Décision

`main.rs` répartit selon le premier argument :

| Argument | Contexte | Rôle |
|---|---|---|
| (aucun) | utilisateur | application ; accueil selon l'état du poste (`Accueil`) |
| `--demo` | utilisateur | application sur données fictives |
| `--service` | SYSTEM, lancé par le SCM | agent (ADR-0007) |
| `--session` | utilisateur, clé `Run` | assistant de session (ADR-0007) |
| `--installer …`, `--desinstaller` | administrateur (UAC) | installation / retrait |
| `--diagnostic <fichier>` | quelconque | relevé en lecture seule pour le support |

- Sous-système `windows` (`#![windows_subsystem = "windows"]`) : aucune console ne s'ouvre, y compris pour les rôles sans fenêtre ; sorties dans le journal `C:\ProgramData\ImpriLien\journal.txt`.
- Élévation : `ShellExecuteExW` avec `lpVerb = "runas"`, `SEE_MASK_NOCLOSEPROCESS`, puis `WaitForSingleObject` et `GetExitCodeProcess` ; refus de l'UAC (`ERROR_CANCELLED`) traduit en phrase simple.
- Un argument inconnu termine avec le code 2 sans rien faire.

## Conséquences

- Positives : distribution et mise à jour d'un seul fichier par architecture.
- Négatives : binaire SYSTEM plus gros que nécessaire.
- Risque : un rôle invoqué par erreur dans le mauvais contexte (par exemple `--service` à la main). Parade : `--service` échoue proprement si `StartServiceCtrlDispatcherW` renvoie `ERROR_FAILED_SERVICE_CONTROLLER_CONNECT`.

## Vérification

- Tests : chaque rôle démarre et se termine avec le code attendu ; argument inconnu → 2.
- Sur poste réel : le service tourne sous `LocalSystem` (`sc qc ImpriLien`), l'assistant dans la session de l'utilisateur (Gestionnaire des tâches, colonne Nom d'utilisateur).

## Références

- Microsoft Learn, « ShellExecuteExW function », « SHELLEXECUTEINFOW structure ».
- Microsoft Learn, « StartServiceCtrlDispatcherW function ».
- Microsoft Learn, « /SUBSYSTEM (Specify Subsystem) ».
