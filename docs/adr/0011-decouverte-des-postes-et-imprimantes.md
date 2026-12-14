# ADR-0011 : Découverte des postes (UDP) et des imprimantes (TCP + SNMP)

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (moteur)
- Liés : ADR-0009, ADR-0012

## Contexte

L'utilisateur doit voir **tout** sans rien saisir : les postes du parc et toutes les imprimantes, qu'elles soient en réseau (câble, Wi-Fi) ou branchées en USB sur un poste. Les réseaux de PME sont le plus souvent un unique sous-réseau /24 derrière une box, parfois deux (Wi-Fi séparé). Les imprimantes réseau exposent presque toutes le port RAW 9100 (« JetDirect »), souvent IPP 631 et LPD 515, et répondent en SNMP v1/v2c avec la communauté `public` en lecture.

## Forces en présence

- Exhaustivité vs. durée de recherche (cible : résultat utile en moins de 10 s sur un /24).
- Discrétion sur le réseau (pas de balayage agressif) vs. découverte sans configuration.
- Compatibilité Windows 7 (pas de nouvelles API de découverte).

## Options étudiées

### Option A : WSD (WS-Discovery, UDP 3702) et mDNS/DNS-SD (`_ipp._tcp`)
- Pour : protocoles prévus pour cela, noms et modèles fournis.
- Contre : désactivés sur nombre d'imprimantes et de réseaux ; mDNS non natif sur Windows 7 ; analyse SOAP/XML (WSD) ou DNS lourde. Complément possible, pas une base.

### Option B : API Windows de découverte (Function Discovery)
- Pour : natif.
- Contre : COM complexe, résultats dépendants des services « Hôte du fournisseur de découverte de fonctions », souvent arrêtés ; comportement variable 7/10/11.

### Option C : balayage TCP borné + SNMP pour l'identification (retenue), postes par diffusion UDP
- Pour : universel, déterministe, sans dépendance ; SNMP donne le modèle exact (utile au choix du pilote, ADR-0012) et l'état (papier, bourrage).
- Contre : connexions TCP vers chaque adresse du sous-réseau (léger mais visible par un IDS) ; SNMP parfois désactivé (on garde alors l'imprimante, sans modèle).

## Décision

- **Postes** : requête UDP vers le port 49732 sur l'adresse de diffusion **de chaque interface IPv4 active** (calculée depuis `GetAdaptersAddresses` : adresse et longueur de préfixe), plus `255.255.255.255`, plus envoi direct aux dernières adresses connues des postes du plan (cas des réseaux qui filtrent la diffusion ou d'un poste sur un autre sous-réseau). Réponse : empreinte du parc (ADR-0009), identifiant, nom, version de Windows, port TCP. Les postes d'un autre parc sont ignorés.
- **Imprimantes branchées sur un poste** : rapportées par l'agent de ce poste (`EnumPrintersW` niveau 2, `PRINTER_ENUM_LOCAL`), en excluant les imprimantes virtuelles et celles dont le port est un port TCP/IP (déjà vues comme imprimantes réseau, dédupliquées par adresse).
- **Imprimantes réseau** : pour chaque interface IPv4 privée (RFC 1918) de préfixe ≥ /22 (au plus 1 022 hôtes par interface ; au-delà, seul le /24 de l'adresse du poste est balayé), tentative de connexion TCP sur 9100, puis 631, puis 515, délai court par tentative et parallélisme borné (valeurs exactes dans un ADR moteur, ordre de grandeur : 300 ms et 64 connexions simultanées). Chaque adresse qui répond est interrogée en SNMP v1, communauté `public`, OID `sysDescr.0` (1.3.6.1.2.1.1.1.0), `sysName.0` (1.3.6.1.2.1.1.5.0), `hrDeviceDescr.1` (1.3.6.1.2.1.25.3.2.1.3.1), `hrPrinterStatus.1` (1.3.6.1.2.1.25.3.5.1.1.1), `hrPrinterDetectedErrorState.1` (1.3.6.1.2.1.25.3.5.1.2.1) ; codage BER écrit à la main (quelques centaines de lignes, sans dépendance).
- Les agents des postes situés sur d'autres sous-réseaux peuvent balayer leur propre sous-réseau à la demande de la gestion (même procédure), pour couvrir les sites à plusieurs segments.
- Ajout manuel par adresse (`ajouter_imprimante`) pour les imprimantes qui ne répondent à aucun des trois ports (rare) ou situées hors des sous-réseaux balayés.
- Résultats mémorisés : une imprimante vue reste affichée (état `HorsLigne`) si elle ne répond plus, tant qu'un lien l'utilise.

## Conséquences

- Positives : découverte complète sans configuration ; modèle et état de l'imprimante affichés en mots simples.
- Négatives : un balayage /24 génère jusqu'à 254 × 3 tentatives TCP ; à ne pas lancer en boucle (une recherche au démarrage et sur demande).
- Risques : SNMP désactivé → imprimante affichée sous son adresse, sans modèle (le choix de pilote en pâtit, ADR-0012) ; certains équipements (NAS, serveurs d'impression) ouvrent le 9100 sans être des imprimantes : filtrés quand le SNMP indique un autre type de périphérique.

## Vérification

- Tests unitaires : codage/décodage BER (vecteurs connus), calcul des adresses de diffusion et des plages à balayer à partir de (adresse, préfixe).
- Mesure sur un /24 réel : durée totale, nombre d'imprimantes trouvées comparé à l'inventaire connu.
- `--diagnostic` : interfaces, plages balayées, résultats SNMP bruts.

## Références

- RFC 1157, « A Simple Network Management Protocol (SNMP) » ; ITU-T X.690 (BER).
- RFC 2790, « Host Resources MIB » (hrDeviceDescr, hrPrinterStatus, hrPrinterDetectedErrorState).
- RFC 3805, « Printer MIB v2 ».
- RFC 1918, « Address Allocation for Private Internets ».
- Microsoft Learn, « GetAdaptersAddresses function », « EnumPrintersW function ».
