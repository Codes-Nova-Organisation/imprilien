# ADR-0014 : Exigence de simplicité (« un enfant de 8 ans ») et de finition visuelle

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (expérience)
- Liés : ADR-0004, ADR-0006, ADR-0010

## Contexte

Décision du propriétaire, le 2026-12-14 : ImpriLien doit pouvoir être manipulé par **un enfant de 8 ans**, et son design doit être irréprochable, car il porte l'image et la réputation de CodesNova. Les utilisateurs réels sont des personnes non techniques (accueil, secrétariat, gérance), sur des écrans variés (anciens moniteurs 1366×768 sous Windows 7, écrans 4K à 150 % sous Windows 11).

Un enfant de 8 ans lit des phrases courtes, reconnaît des images plus vite que des mots, comprend le glisser-déposer s'il est montré, et ne comprend aucun terme technique ni aucune boîte de dialogue à plusieurs choix.

## Forces en présence

- Puissance (multi-sélection, renommage, par défaut) vs. clarté de l'écran.
- Finition (animations, ombres) vs. moteur de rendu logiciel (ADR-0004) et postes lents.
- Prévention des erreurs vs. nombre de confirmations.

## Options étudiées

### Option A : interface d'administration classique (listes, onglets, propriétés)
- Contre : vocabulaire et densité de professionnels ; échoue au critère. Écartée.

### Option B : assistant pas à pas (« Étape 1 : choisissez un ordinateur… »)
- Pour : très guidé.
- Contre : lent, ne montre pas l'ensemble ; relier 10 postes devient 10 parcours.

### Option C : un seul écran visuel « ordinateurs ↔ imprimantes » avec glisser-déposer montré, alternative clic-clic, et pardon des erreurs (retenue)

## Décision

Règles qui s'imposent à toute l'interface (valeurs détaillées dans la plage 0200) :

1. **Une action évidente par écran** ; les écrans d'accueil n'ont qu'un bouton principal.
2. **Mots** : vocabulaire courant (« ordinateur », « imprimante », « relier », « retirer »), aucun terme technique, phrases d'au plus une douzaine de mots à l'écran ; les explications longues ne vivent que dans les infobulles.
3. **Images** : icônes dessinées reconnaissables (écran, imprimante, coche, étoile, prise) partout où elles peuvent doubler un mot.
4. **Glisser montré** : à la première ouverture, une indication dessinée (« Glissez un ordinateur vers une imprimante ») qui disparaît après la première liaison réussie ; une poignée visible sur chaque carte ; retour visuel continu (survol, cible valide ou non, succès).
5. **Alternative sans glisser** : sélectionner puis cliquer.
6. **Pardon** : après un retrait, bouton « Annuler » pendant 8 s ; confirmations réservées aux actions vraiment destructrices.
7. **Aucun message technique** : tout échec est une phrase qui dit quoi faire (ADR-0006).
8. **Finition** : grille d'espacement de 8 px (à 96 dpi), rayons constants, ombres douces, une couleur d'accent, contrastes de texte ≥ 7:1 pour le texte principal et ≥ 4,5:1 pour le secondaire (WCAG 2.x), animations courtes (150 à 250 ms, décélérées), aucun clignotement, aucun saut de mise en page.
9. **Signature** : nom du produit visible, mention discrète « par CodesNova » sur les écrans d'accueil.
10. **Contrôle qualité** : aucune version ne sort sans une revue de design experte sur captures à 100 % et 150 %, et un essai avec une personne non technique qui découvre l'outil sans explication (critère : première liaison réussie en moins d'une minute).

## Conséquences

- Positives : adoption sans formation ; image de marque soignée.
- Négatives : chaque fonction avancée doit trouver une forme simple ou attendre ; coût de finition élevé sur un rendu dessiné à la main.
- Risque : accessibilité aux lecteurs d'écran (canevas GDI+ sans arbre UI Automation) ; dette consignée, à traiter dans la plage 0200.

## Vérification

- Revue de design sur les captures du mode déterministe (`IMPRILIEN_CAPTURE`) à 1,0 et 1,5.
- Mesure des contrastes des couleurs retenues (ratios consignés dans les ADR 0200).
- Test utilisateur non technique, chronométré, avant chaque version publique.

## Références

- W3C, « Web Content Accessibility Guidelines (WCAG) 2.2 », critères 1.4.3 et 1.4.6 (contraste).
- Microsoft Learn, « Windows app design: Fluent Design » (espacements, typographie Segoe UI).
- Nielsen Norman Group, « 10 Usability Heuristics for User Interface Design » (prévention et réparation des erreurs).
