# ADR-0007 : Agent en service SYSTEM et assistant de session utilisateur

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (moteur)
- Liés : ADR-0005, ADR-0008, ADR-0012

## Contexte

Relier un poste à une imprimante modifie la configuration de **ce** poste. Deux familles d'opérations, aux contextes de sécurité incompatibles :

- **Machine** (exige les droits administrateur) : créer un port TCP/IP standard, installer un pilote, ajouter une imprimante locale (`AddPrinterW`), partager une imprimante (`SetPrinterW`), ouvrir le pare-feu, ajouter une connexion par machine (`printui /ga`).
- **Utilisateur** (propre au profil) : connexion à une imprimante partagée `\\poste\partage` (`AddPrinterConnectionW`, stockée dans `HKCU\Printers\Connections`), imprimante par défaut (`SetDefaultPrinterW`, stockée dans `HKCU\Software\Microsoft\Windows NT\CurrentVersion\Windows\Device`).

Un service tournant en SYSTEM ne peut pas agir sur le profil d'un utilisateur : ses connexions et son imprimante par défaut sont celles du profil SYSTEM. Les utilisateurs du parc sont souvent des comptes standards (non administrateurs) et ne savent pas répondre à une invite UAC.

## Forces en présence

- Opérations machine sans invite UAC à chaque liaison vs. principe du moindre privilège.
- Effet immédiat pour l'utilisateur ouvert vs. persistance pour les utilisateurs futurs.
- Pas de redémarrage du spouleur (interrompt les impressions en cours) ni de fermeture de session.

## Options étudiées

### Option A : sans agent, administration à distance (WMI, `\\poste\ADMIN$`, PowerShell à distance)
- Pour : rien à installer sur les postes.
- Contre : exige des identifiants d'administrateur valides sur chaque poste (rare en groupe de travail), WinRM désactivé par défaut sur les clients, pare-feu fermé, PowerShell 2.0 sur Windows 7 ; aucune action possible dans la session de l'utilisateur. Écartée.

### Option B : agent en tâche planifiée au démarrage (SYSTEM)
- Pour : `schtasks` disponible sur Windows 7.
- Contre : pas de supervision ni de relance par le gestionnaire de services, arrêt brutal à l'extinction.

### Option C : service Windows SYSTEM + assistant de session par utilisateur (retenue)
- Pour : supervision par le SCM (démarrage automatique, actions de relance), droits machine permanents sans UAC, et un processus léger dans chaque session pour la partie utilisateur.
- Contre : deux processus par poste ; communication locale à sécuriser.

## Décision

- **Service** « ImpriLien » : `CreateServiceW`, `SERVICE_WIN32_OWN_PROCESS`, `SERVICE_AUTO_START`, compte `LocalSystem`, chemin `"C:\Program Files\ImpriLien\ImpriLien(-64).exe" --service` (entre guillemets : parade au chemin non cité). Actions de relance (`ChangeServiceConfig2W`, `SERVICE_CONFIG_FAILURE_ACTIONS`) : redémarrer après 5 s, 30 s, 60 s ; remise à zéro du compteur après 1 jour. Description lisible en français.
- L'agent porte les opérations machine et l'état souhaité du poste (ADR-0008).
- **Assistant de session** : valeur `ImpriLien` sous `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` → `"…\ImpriLien.exe" --session`, donc lancé à chaque ouverture de session, pour chaque utilisateur, sans fenêtre. Il lit l'état souhaité auprès de l'agent local sur `127.0.0.1` (lecture seule, aucune commande acceptée sur cette voie), applique les connexions `\\poste\partage` et l'imprimante par défaut, mémorise ce qu'il a créé sous `HKCU\Software\ImpriLien` pour ne retirer que cela, puis se resynchronise périodiquement (de l'ordre de 30 s, valeur exacte dans un ADR moteur) et sur signal de l'agent.
- L'installation de l'assistant n'est pas une seconde installation : il fait partie du même exécutable (ADR-0005).

## Conséquences

- Positives : aucune invite UAC après l'installation ; liaison effective tout de suite dans la session ouverte, et pour tout utilisateur qui se connecte ensuite.
- Négatives : un processus résident par session (empreinte mémoire à mesurer, cible < 10 Mio) ; un service SYSTEM écoutant sur le réseau élargit la surface d'attaque (traitée par ADR-0009).
- Risques : antivirus qui bloque un service non signé ; postes en Services Bureau à distance (plusieurs sessions) : chaque session a son assistant, ce qui est correct.

## Vérification

- `sc qc ImpriLien` : `START_TYPE AUTO_START`, `SERVICE_START_NAME LocalSystem`, chemin cité ; `sc qfailure ImpriLien` : trois relances.
- Session utilisateur : la connexion apparaît dans « Périphériques et imprimantes » sans redémarrage du spouleur ni fermeture de session.
- Arrêt du service pendant une liaison : reprise correcte au redémarrage (état souhaité persistant).

## Références

- Microsoft Learn, « CreateServiceW function », « SERVICE_FAILURE_ACTIONSW structure », « LocalSystem Account ».
- Microsoft Learn, « AddPrinterConnectionW function », « SetDefaultPrinterW function ».
- Microsoft Learn, « Run and RunOnce Registry Keys ».
- Microsoft Learn, « rundll32 printui.dll,PrintUIEntry » (référence des options `/ga`, `/gd`, `/ia`).
