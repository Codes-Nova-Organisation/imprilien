# ImpriLien : consignes du dépôt

## Décisions : tout passe par un ADR
- Toute décision technique significative (version, dépendance, cible, format, protocole, port, sécurité, droits, comportement propre à une version de Windows, expérience utilisateur, tout ce qui serait coûteux à défaire) est consignée dans `docs/adr/` **avec le commit qui l'applique** : règle et définition dans `docs/adr/0001-consigner-les-decisions-dans-des-adr.md`, modèle dans `docs/adr/0000-modele.md`.
- Niveau attendu : expert. Le pourquoi avant le quoi, au moins deux options étudiées, valeurs chiffrées, API nommées exactement, faits Windows datés et versionnés, limites dites franchement, section Vérification concrète, références vérifiables (titre exact, jamais d'URL inventée).
- Plages : 0001–0099 fondations, 0100–0199 moteur, 0200–0299 interface, 0300–0399 exploitation. Mettre à jour l'index `docs/adr/README.md`.
- Un ADR accepté ne se réécrit pas : on le remplace par un nouveau.

## Contraintes permanentes
- Windows 7 SP1, 10 et 11 (32 et 64 bits) : Rust 1.77.2 épinglé (ADR-0002), aucune API postérieure à Windows 7 en import statique, `dumpbin /imports` avant livraison.
- Simplicité « un enfant de 8 ans » et finition irréprochable (ADR-0014) : aucun terme technique à l'écran, aucune version sans revue de design sur captures.
- L'interface n'importe que `src/modele.rs` (ADR-0006).

## Dépôt
- Les skills et réglages d'agents (`.claude/`, `skills/`) ne sont jamais versionnés (voir `.gitignore`).
- Commits en français, sans ligne `Co-Authored-By` ni mention d'attribution.
- Pas d'intégration continue hébergée : construire et tester en local (`construire.ps1`, `cargo test`).
