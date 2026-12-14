# ADR-0013 : Dépendances minimales et résolution compatible 1.77

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations
- Liés : ADR-0002, ADR-0009

## Contexte

Rust est figé à 1.77.2 (ADR-0002). Cargo 1.77 ne connaît pas le résolveur conscient de `rust-version` (stabilisé en 1.84) : laissé à lui-même, il choisit les dernières versions des crates, dont beaucoup exigent un compilateur plus récent (exemples observés le 2026-12-14 : `hmac` 0.13 exige 1.85, `sha2` 0.11 exige 1.88). Certaines crates changent aussi de comportement Windows d'une version majeure à l'autre : `getrandom` 0.3 appelle `ProcessPrng` (Windows 10 et plus).

Chaque dépendance d'un service SYSTEM exposé au réseau est aussi une surface d'attaque et un risque de chaîne d'approvisionnement.

## Forces en présence

- Productivité (crates prêtes) vs. surface d'attaque, taille, compatibilité Windows 7.
- Reproductibilité de la construction vs. mises à jour de sécurité des crates.

## Options étudiées

### Option A : écosystème courant (tokio, reqwest, egui, rand…)
- Contre : versions récentes incompatibles avec 1.77 ; versions anciennes non maintenues ; arbre de dépendances de plusieurs centaines de crates. Écartée.

### Option B : aucune dépendance, tout à la main
- Contre : réécrire JSON, SHA-256 et HMAC, c'est s'exposer à des erreurs cryptographiques. Écartée pour la cryptographie.

### Option C : un socle minimal, épinglé par le verrou (retenue)

## Décision

- Dépendances directes autorisées : `serde` (+ `derive`), `serde_json`, `hmac` 0.12, `sha2` 0.10, `getrandom` 0.2, `windows-sys` 0.59. Toute nouvelle dépendance directe exige un ADR (besoin, alternatives, compatibilité 1.77, comportement Windows 7, taille).
- Pas d'environnement asynchrone : fils `std::thread` et E/S bloquantes à délais bornés (quelques dizaines de connexions simultanées au plus, ce qui ne justifie pas un exécuteur).
- `Cargo.lock` versionné. Régénération : `cargo +stable generate-lockfile` avec `[resolver] incompatible-rust-versions = "fallback"` (`.cargo/config.toml`), qui retient pour chaque crate la plus récente version compatible avec `rust-version = "1.77"` ; puis construction et tests en 1.77.2.
- `getrandom` reste en 0.2 (`BCryptGenRandom`, disponible sur Windows 7) ; passage en 0.3 interdit tant que Windows 7 est pris en charge.
- `windows-sys` (liaisons brutes, sans surcouche) plutôt que `windows` : compilation plus rapide, aucune abstraction cachée, `rust-version` compatible.

## Conséquences

- Positives : arbre de dépendances court et auditable ; binaires petits ; construction reproductible.
- Négatives : plus de code écrit à la main (SNMP/BER, service, trames) ; pas de mises à jour majeures des crates.
- Risque : une faille publiée dans une version figée. Parade : `cargo audit` (installé avec un cargo récent) sur le verrou avant chaque livraison, et montée en version de correctif compatible 1.77 si disponible.

## Vérification

- `cargo tree` : nombre de crates et absence de crate non listée ci-dessus en dépendance directe.
- `cargo build` et `cargo test` en 1.77.2 réussissent avec le verrou commité.
- `cargo audit` sans alerte non traitée avant livraison.

## Références

- The Cargo Book, « Rust version » (`package.rust-version`) et « Resolver » (`incompatible-rust-versions`).
- Documentation de `getrandom`, sections « Supported targets » (0.2 et 0.3).
- RustSec Advisory Database et `cargo-audit`.
