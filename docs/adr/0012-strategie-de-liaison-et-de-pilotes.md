# ADR-0012 : Stratégie de liaison et cascade de pilotes

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (moteur)
- Liés : ADR-0007, ADR-0008, ADR-0011

## Contexte

« Relier un poste à une imprimante » recouvre trois réalités Windows différentes, et le **pilote** est la principale cause d'échec :

1. **Imprimante réseau** : il faut un port (TCP/IP standard, RAW 9100) et un pilote adapté au modèle et à l'architecture du poste (x86 ou x64).
2. **Imprimante USB branchée sur un autre poste** : il faut la partager sur le poste hôte, puis s'y connecter depuis le poste client (`\\hôte\partage`) ; Windows transfère alors le pilote du poste hôte (« Point and Print »).
3. **Imprimante par défaut** : propre à chaque utilisateur.

Faits Windows qui contraignent la décision :
- Depuis la mise à jour du 10 août 2021 (KB5005652, faille « PrintNightmare »), `RestrictDriverInstallationToAdministrators` vaut 1 par défaut : un utilisateur standard ne peut plus installer de pilote via Point and Print.
- Windows 7 embarque de nombreux pilotes dans `ntprint.inf` ; les versions récentes de Windows 10 et 11 en embarquent beaucoup moins et s'appuient sur Windows Update et sur des pilotes de classe Microsoft. Les pilotes de classe « Microsoft PCL6 Class Driver » et « Microsoft PS Class Driver » existent à partir de Windows 8.
- Windows 11 24H2 propose le **Windows Protected Print Mode** (facultatif) : lorsqu'il est actif, seuls les pilotes de classe IPP de Microsoft sont admis ; tout pilote tiers est refusé.
- Sur Windows 10 et 11, l'option « Laisser Windows gérer mon imprimante par défaut » (valeur `LegacyDefaultPrinterMode` = 0) remplace l'imprimante par défaut choisie par la dernière utilisée.
- En groupe de travail (sans domaine), se connecter à `\\hôte\partage` exige un compte reconnu par le poste hôte ; l'accès invité est désactivé par défaut sur Windows 10 et 11.

## Forces en présence

- Taux de réussite sans intervention vs. justesse (un pilote générique imprime, mais sans recto-verso ni bacs).
- Sécurité (ne pas réactiver Point and Print pour les non-administrateurs) vs. simplicité.
- Continuité : ne jamais redémarrer le spouleur pendant que des documents s'impriment.

## Options étudiées

### Option A : pilote unique générique partout
- Pour : simple.
- Contre : « Generic / Text Only » n'imprime pas de graphismes ; les pilotes de classe n'existent pas sur Windows 7.

### Option B : abaisser `RestrictDriverInstallationToAdministrators` pour laisser Point and Print agir
- Pour : Point and Print fonctionne à nouveau pour tous.
- Contre : réouvre la faille PrintNightmare. Écartée définitivement.

### Option C : cascade de pilotes côté agent SYSTEM, pré-installation du pilote avant connexion utilisateur (retenue)
- Pour : l'agent étant administrateur, il installe le pilote en toute légitimité, sans abaisser la protection ; l'utilisateur standard se connecte ensuite à une imprimante dont le pilote est déjà présent.
- Contre : logique plus longue ; cas sans pilote disponible à expliquer à l'utilisateur.

## Décision

**Imprimante réseau** (agent, contexte machine) :
1. Port TCP/IP standard RAW 9100 via `XcvDataW` (`"AddPort"`, structure `PORT_DATA_1`) sur `",XcvMonitor Standard TCP/IP Port"` ; nom de port `IP_<adresse>` réutilisé s'il existe.
2. Pilote, dans cet ordre, en s'arrêtant au premier qui convient :
   a. pilote **déjà installé** dont le nom correspond au modèle lu en SNMP (correspondance normalisée : casse, espaces, suffixes « PCL6 », « PS », « series ») ;
   b. pilote **fourni par Windows** pour ce modèle : `printui.dll,PrintUIEntry /ia /m "<modèle>" /f "%windir%\inf\ntprint.inf"` (architecture native, voir ADR-0003) ;
   c. **pilote de classe Microsoft** (Windows 8 et plus) : « Microsoft PCL6 Class Driver » si l'imprimante annonce PCL, sinon « Microsoft PS Class Driver » si elle annonce PostScript ;
   d. sinon : **échec explicite**, avec une phrase simple (« Il manque le pilote de cette imprimante sur cet ordinateur. Installez-le une fois depuis le site du fabricant, puis cliquez sur Réessayer. »). Jamais de « Generic / Text Only » silencieux.
3. `AddPrinterW` niveau 2, nom affiché choisi par l'utilisateur, imprimante machine (visible par tous les utilisateurs).

**Imprimante branchée sur un autre poste** :
1. Agent hôte : partage via `SetPrinterW` niveau 2 (`PRINTER_ATTRIBUTE_SHARED`, nom de partage nettoyé : caractères interdits retirés, longueur bornée, unicité) ; ouverture du groupe de règles de pare-feu « Partage de fichiers et d'imprimantes » par son nom indirect `@FirewallAPI.dll,-28502` (indépendant de la langue d'affichage) via `netsh advfirewall firewall set rule group="@FirewallAPI.dll,-28502" new enable=Yes`, profils privé et domaine.
2. Agent client (SYSTEM) : pré-installation du pilote en établissant lui-même la connexion (`AddPrinterConnection2W`, puis retrait de sa connexion propre), puis connexion **par machine** pour tous les utilisateurs (`printui /ga /n"\\hôte\partage"`), effective à l'ouverture de session suivante sans redémarrer le spouleur.
3. Assistant de session : `AddPrinterConnectionW` immédiat pour l'utilisateur ouvert (ADR-0007).

**Imprimante par défaut** : assistant de session uniquement ; si l'utilisateur l'a choisie dans ImpriLien, positionner `HKCU\Software\Microsoft\Windows NT\CurrentVersion\Windows\LegacyDefaultPrinterMode` = 1 (DWORD) puis `SetDefaultPrinterW`. Jamais sans demande explicite.

**Toujours** : aucun redémarrage du spouleur ; imprimantes virtuelles ignorées (Microsoft Print to PDF, Microsoft XPS Document Writer, OneNote, Fax ; ports `PORTPROMPT:`, `nul:`, `SHRFAX:`) ; Windows Protected Print Mode détecté si possible, avec un échec expliqué simplement lorsqu'il refuse un pilote tiers.

## Conséquences

- Positives : réussite sans intervention dans la grande majorité des cas ; protection PrintNightmare conservée.
- Négatives : sur Windows 7, un modèle absent de `ntprint.inf` exige une installation manuelle du pilote (une fois par poste) ; un pilote de classe offre moins de fonctions que le pilote du fabricant.
- Risques : groupe de travail sans compte commun → connexion au partage refusée (échec expliqué : « L'ordinateur X refuse la connexion. Il faut un même compte sur les deux ordinateurs. ») ; un pilote de l'hôte d'une autre architecture que le client (hôte 64 bits, client 32 bits) → pré-installation impossible sans pilote x86 sur l'hôte : cascade a–d appliquée côté client.

## Vérification

- Tests unitaires : normalisation et correspondance modèle ↔ pilote ; nettoyage des noms de partage ; filtrage des imprimantes virtuelles.
- Essais réels (matrice) : Windows 7 32/64, 10, 11 (dont 24H2 avec et sans Protected Print) × imprimante réseau (avec/sans SNMP) × imprimante USB partagée, en domaine et en groupe de travail ; vérifier : impression d'une page de test, aucun redémarrage du spouleur (`Get-Service Spooler`, heure de démarrage inchangée).

## Références

- KB5005652, « Manage new Point and Print default driver installation behavior (CVE-2021-34481) ».
- Microsoft Learn, « XcvData function », « PORT_DATA_1 structure », « AddPrinterW function », « SetPrinterW function », « AddPrinterConnection2W function ».
- Microsoft Learn, « rundll32 printui.dll,PrintUIEntry » (options `/ia`, `/ga`).
- Microsoft Learn, « Windows protected print mode ».
- Microsoft Learn, « Microsoft IPP Class Driver » et pilotes de classe d'impression Microsoft.
