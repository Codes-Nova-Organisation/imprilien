# Registre des décisions d'architecture (ADR)

Toute décision qui engage ImpriLien (choix technique, format, protocole, compromis de sécurité, compatibilité Windows, dépendance, convention d'interface) est consignée ici **avant ou avec** le code qui l'applique. Règle fixée par [ADR-0001](0001-consigner-les-decisions-dans-des-adr.md).

## Plages de numéros

| Plage | Portée |
|---|---|
| 0001 – 0099 | Fondations, transverse (architecture, sécurité, compatibilité, livraison) |
| 0100 – 0199 | Moteur (`src/coeur`) : réseau, spouleur, pilotes, service, installation |
| 0200 – 0299 | Interface (`src/interface`) : fenêtre, dessin, interactions, accessibilité |
| 0300 – 0399 | Exploitation : construction, signature, distribution, support |

## Index

| N° | Titre | Statut |
|---|---|---|
| [0000](0000-modele.md) | Modèle d'ADR | — |
| [0001](0001-consigner-les-decisions-dans-des-adr.md) | Consigner toutes les décisions dans des ADR de niveau expert | Acceptée |
| [0002](0002-rust-1-77-2-epingle-pour-windows-7.md) | Rust 1.77.2 épinglé pour cibler Windows 7 | Acceptée |
| [0003](0003-executable-autonome-32-et-64-bits.md) | Exécutable autonome, CRT statique, builds 32 et 64 bits | Acceptée |
| [0004](0004-interface-win32-gdiplus.md) | Interface Win32 dessinée en GDI+ | Acceptée |
| [0005](0005-un-executable-plusieurs-roles.md) | Un exécutable, plusieurs rôles choisis par argument | Acceptée |
| [0006](0006-contrat-moteur-interface.md) | Contrat moteur ↔ interface : `ServiceParc` et `Instantane` | Acceptée |
| [0007](0007-agent-service-systeme-et-assistant-de-session.md) | Agent en service SYSTEM et assistant de session utilisateur | Acceptée |
| [0008](0008-etat-souhaite-et-reconciliation.md) | État souhaité et réconciliation plutôt qu'ordres ponctuels | Acceptée |
| [0009](0009-securite-cle-de-parc-hmac.md) | Sécurité : clé de parc, HMAC-SHA256, anti-rejeu, ACL | Acceptée |
| [0010](0010-rejoindre-le-parc-par-kit.md) | Rejoindre le parc par un kit, sans saisie | Acceptée |
| [0011](0011-decouverte-des-postes-et-imprimantes.md) | Découverte des postes (UDP) et des imprimantes (TCP + SNMP) | Acceptée |
| [0012](0012-strategie-de-liaison-et-de-pilotes.md) | Stratégie de liaison et cascade de pilotes | Acceptée |
| [0013](0013-dependances-minimales-et-msrv.md) | Dépendances minimales et résolution compatible 1.77 | Acceptée |
| [0014](0014-exigence-de-simplicite-et-de-finition.md) | Exigence de simplicité (« un enfant de 8 ans ») et de finition visuelle | Acceptée |

Les ADR des plages 0100+ et 0200+ sont ajoutés à cet index lors de la fusion des branches qui les apportent.

## Cycle de vie

`Proposée` → `Acceptée` → éventuellement `Remplacée par ADR-xxxx` ou `Abandonnée`. Un ADR accepté ne se réécrit pas : on en écrit un nouveau qui le remplace, et on met à jour le statut de l'ancien (seule modification permise, avec un lien).
