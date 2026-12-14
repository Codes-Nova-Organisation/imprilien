# ADR-0009 : Sécurité : clé de parc, HMAC-SHA256, anti-rejeu, ACL

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (sécurité)
- Liés : ADR-0007, ADR-0010, ADR-0011

## Contexte

L'agent tourne en **SYSTEM** et écoute sur le réseau local. Quiconque peut lui parler peut installer des imprimantes, partager des périphériques et ouvrir le pare-feu : sans authentification, c'est une élévation de privilèges à distance. Le réseau local d'une petite entreprise est rarement de confiance (Wi-Fi invités, équipements non gérés). Il n'y a en général ni domaine Active Directory ni infrastructure à clés publiques.

## Forces en présence

- Sécurité réelle vs. zéro saisie pour l'utilisateur (ADR-0010).
- Aucune dépendance lourde (pas de TLS avec certificats à gérer sur Windows 7) vs. primitives éprouvées.
- Confidentialité des échanges : faible enjeu (noms de postes et d'imprimantes) ; **intégrité et authenticité** : enjeu fort.

## Options étudiées

### Option A : aucune authentification, réseau local supposé sûr
- Contre : élévation de privilèges à distance. Écartée.

### Option B : TLS mutuel avec certificats par poste
- Pour : confidentialité et authentification fortes.
- Contre : génération et distribution de certificats, Schannel de Windows 7 limité à TLS 1.0 par défaut (TLS 1.2 désactivé sans KB3140245 et réglages), ou crate TLS lourde ; complexité disproportionnée pour l'enjeu de confidentialité.

### Option C : clé symétrique de parc + HMAC-SHA256 + anti-rejeu (retenue)
- Pour : authenticité et intégrité de chaque message avec une primitive standard (RFC 2104 / FIPS 198-1) ; aucune infrastructure ; implémentation compacte (`hmac` + `sha2`).
- Contre : pas de confidentialité ; tout porteur de la clé (donc tout poste du parc, dont l'agent SYSTEM détient la clé) peut commander les autres ; la compromission d'un poste compromet le parc.

## Décision

- **Clé de parc** : 32 octets issus de `getrandom` (`BCryptGenRandom`, présent sur Windows 7), générée à la création du parc.
- **Enveloppe** de chaque message TCP : `{ v, horodatage (s Unix), nonce (16 octets aléatoires, hex), corps (JSON), mac }`, `mac = HMAC-SHA256(clé, v ‖ horodatage ‖ nonce ‖ corps)` encodé en hexadécimal ; comparaison en **temps constant** (`Mac::verify_slice`).
- **Anti-rejeu** : refus si |horodatage − maintenant| > 300 s ; refus si le nonce a déjà été vu dans cette fenêtre (mémoire bornée des nonces récents). Les réponses sont authentifiées de la même façon et liées à la requête (nonce de la requête repris dans le corps de la réponse).
- **Trames** : longueur u32 petit-boutiste puis JSON ; longueur maximale bornée (valeur dans un ADR moteur, de l'ordre de 1 Mio) pour éviter l'épuisement mémoire ; délai de lecture borné.
- **Découverte UDP** (non authentifiée, lecture seule) : la réponse ne contient que l'empreinte du parc = 8 premiers octets de SHA-256(`"imprilien-parc"` ‖ clé), le nom du poste et le port ; elle permet de filtrer les postes de son parc sans révéler la clé. La découverte ne déclenche jamais d'action.
- **Voie locale** de l'assistant de session : liaison sur `127.0.0.1` uniquement, lecture seule de l'état souhaité, aucune commande.
- **Stockage** de la clé (`C:\ProgramData\ImpriLien\parc.json`) : ACL explicite sans héritage. Poste de gestion : SYSTEM, Administrateurs, et le SID de l'utilisateur qui a créé le parc (lecture). Poste simple : SYSTEM et Administrateurs uniquement. Le fichier `parc.cle` du kit (ADR-0010) contient la clé : il est sensible et doit être supprimé après usage (message explicite dans l'interface).
- **Pare-feu** : règles entrantes limitées au programme ImpriLien et au profil de réseau privé/domaine (jamais « Public »).
- Rotation de la clé : hors périmètre de la version 0.1 ; consignée comme dette (un ADR la traitera : nouvelle clé diffusée signée par l'ancienne).

## Conséquences

- Positives : un attaquant sans la clé ne peut ni commander ni rejouer ; aucune infrastructure.
- Négatives : pas de chiffrement (noms et état lisibles sur le réseau local) ; clé commune à tout le parc ; un kit égaré équivaut à la clé.
- Risques : horloges désynchronisées de plus de 5 min (postes Windows 7 sans synchronisation NTP) → refus ; parade : la phrase d'échec le dit simplement, et la gestion peut joindre l'heure de référence dans la découverte pour signaler l'écart.

## Vérification

- Tests unitaires : message valide accepté ; mac modifié, corps modifié, horodatage hors fenêtre, nonce rejoué : refusés ; comparaison en temps constant utilisée.
- `icacls C:\ProgramData\ImpriLien\parc.json` : ACE attendues, aucune pour `Utilisateurs` sur un poste simple.
- Écoute : `netstat -ano` montre l'assistant de session uniquement sur `127.0.0.1`.

## Références

- RFC 2104, « HMAC: Keyed-Hashing for Message Authentication ».
- NIST FIPS 198-1, « The Keyed-Hash Message Authentication Code (HMAC) » ; FIPS 180-4 (SHA-256).
- Microsoft Learn, « BCryptGenRandom function ».
- Microsoft Learn, « SetNamedSecurityInfoW function », « Access Control Lists ».
- KB3140245, « Update to enable TLS 1.1 and TLS 1.2 as default secure protocols in WinHTTP in Windows ».
