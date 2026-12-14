# ADR-0001 : Consigner toutes les décisions dans des ADR de niveau expert

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations

## Contexte

ImpriLien touche à des zones de Windows où les comportements changent selon la version, le build et les correctifs : spouleur d'impression, Point and Print (durci depuis les correctifs « PrintNightmare » de 2021), pare-feu, services, contrôle de compte d'utilisateur (UAC), mise à l'échelle DPI. Une décision prise sans trace (« pourquoi Rust 1.77 ? », « pourquoi le spouleur n'est-il pas redémarré ? ») sera défaite par la première personne qui ne connaît pas la contrainte, et la régression n'apparaîtra que sur un Windows 7 chez un client. Le code est aussi écrit par plusieurs agents en parallèle : sans écrit commun, leurs choix divergent.

## Forces en présence

- Traçabilité et transmission vs. coût d'écriture.
- Les décisions doivent être relisibles par un expert Windows externe (dépôt public) : précision exigée, approximation interdite.
- Les ADR ne doivent pas devenir un roman : un ADR = une décision.

## Options étudiées

### Option A : commentaires dans le code et messages de commit
- Pour : aucun fichier de plus, proche du code.
- Contre : éclaté, introuvable, sans options écartées ni conséquences ; un commentaire suit le code qu'on supprime.

### Option B : un document d'architecture unique
- Pour : vue d'ensemble.
- Contre : grossit sans fin, réécrit en place, l'historique du raisonnement se perd ; conflits permanents entre contributeurs parallèles.

### Option C : ADR numérotés, un fichier par décision (retenue)
- Pour : une décision = un fichier immuable, contexte et options écartées conservés, plages de numéros sans conflit entre branches parallèles, relecture par revue de code.
- Contre : discipline à tenir ; risque de doublon avec `docs/ARCHITECTURE.md` (résolu : ce dernier résume et renvoie aux ADR).

## Décision

1. Toute décision technique significative fait l'objet d'un ADR dans `docs/adr/`, en français, selon le modèle [0000](0000-modele.md) : Contexte, Forces en présence, Options étudiées (au moins deux), Décision, Conséquences, Vérification, Références.
2. Est « significative » toute décision qui : fixe une version, une dépendance ou une cible ; définit un format, un protocole ou un port ; touche la sécurité, les droits ou les données ; dépend d'un comportement propre à une version de Windows ; change l'expérience de l'utilisateur ; ou serait coûteuse à défaire.
3. Niveau attendu : expert. Le **pourquoi** avant le quoi ; valeurs chiffrées (délais, tailles, ports) ; API et structures nommées exactement ; faits Windows datés et versionnés ; limites dites franchement.
4. Plages : 0001–0099 fondations, 0100–0199 moteur, 0200–0299 interface, 0300–0399 exploitation (voir [README](README.md)).
5. Un ADR accepté est immuable ; on le remplace par un nouveau et on met à jour son statut.
6. Une PR ou une branche qui applique une décision non consignée n'est pas fusionnée.
7. Les références ne citent que des documents vérifiables (titre exact) ; aucune URL inventée.

## Conséquences

- Positives : raisonnement conservé ; relecture externe possible ; agents parallèles alignés.
- Négatives : temps d'écriture (estimé à 10–20 % du temps d'une fonctionnalité structurante).
- Risque : ADR écrits après coup pour justifier un choix. Parade : l'ADR accompagne le commit qui applique la décision.

## Vérification

- Revue : chaque fusion vérifie qu'un ADR existe pour toute décision au sens du point 2.
- Index `docs/adr/README.md` à jour à chaque fusion.

## Références

- Michael Nygard, « Documenting Architecture Decisions » (2011).
- Projet « adr » (adr.github.io), modèles MADR.
