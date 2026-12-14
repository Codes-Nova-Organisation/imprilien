# ADR-0004 : Interface Win32 dessinée en GDI+

- Statut : Acceptée
- Date : 2026-12-14
- Portée : fondations (interface)
- Liés : ADR-0002, ADR-0006

## Contexte

L'écran principal est un **graphe** : cartes d'ordinateurs à gauche, cartes d'imprimantes à droite, liens en courbes qu'on tire à la souris. Il faut un rendu lissé (anticourbes, texte net), des animations légères (lien en cours) et une mise à l'échelle correcte de 96 à 192 dpi.

Contraintes du parc :
- Windows 7 SP1 doit afficher l'interface.
- Les postes sont souvent pilotés en **bureau à distance** ; sur Windows 7, une session RDP n'expose que l'implémentation logicielle OpenGL 1.1 de Microsoft (« GDI Generic »), sans accélération.
- Postes anciens, parfois sans pilote graphique du constructeur (pilote VGA standard).

## Forces en présence

- Rendu moderne et animé vs. compatibilité Windows 7 / RDP / sans GPU.
- Taille et nombre de dépendances (ADR-0013) vs. confort de développement.

## Options étudiées

### Option A : egui / eframe (glow ou wgpu)
- Pour : productivité, rendu immédiat moderne.
- Contre : glow demande OpenGL ≥ 2.0 (ES 3.0 selon les versions) : écran noir ou échec de création du contexte sous RDP Windows 7 (OpenGL 1.1) et sur pilote VGA standard ; wgpu exige DirectX 12/Vulkan ou un repli GL. Versions compatibles 1.77 anciennes. Écartée.

### Option B : Tauri / WebView2
- Pour : HTML/CSS.
- Contre : WebView2 n'est plus pris en charge sur Windows 7 (depuis début 2023) ; runtime de ~100 Mio. Écartée.

### Option C : contrôles Win32 standard uniquement (listes, boutons)
- Pour : natif, accessible, minimal.
- Contre : aucun moyen natif de représenter des liens tirés à la souris entre deux listes ; l'interaction centrale du produit disparaît.

### Option D : Direct2D
- Pour : anticrénelage accéléré.
- Contre : sur Windows 7 nécessite la « Platform Update » (KB2670838) pour les versions récentes ; retombe en logiciel (WARP) sous RDP ; API COM plus lourde pour un gain faible.

### Option E : fenêtre Win32 + dessin GDI+ (retenue)
- Pour : GDI+ (`gdiplus.dll`) est présent sur toutes les versions de Windows depuis XP ; rendu entièrement logiciel donc identique en RDP, en VM et sans pilote ; anticrénelage (`SmoothingModeAntiAlias`), courbes de Bézier, chemins, texte ClearType (`TextRenderingHintClearTypeGridFit`) ; API plate C (`Gdip*`) exposée par `windows-sys`.
- Contre : tout est dessiné à la main (boutons, survols, défilement) ; performances logicielles (suffisantes pour quelques dizaines de cartes ; à mesurer au-delà de 200 éléments).

## Décision

- Fenêtre Win32 classique (`RegisterClassExW`, boucle `GetMessageW`), une surface de dessin unique peinte en GDI+ sur une **bitmap hors écran** (double tampon), recopiée en un seul `BitBlt`/`DrawImage` dans `WM_PAINT` ; `WM_ERASEBKGND` ignoré pour supprimer le scintillement.
- Saisie de texte, menus contextuels, boîtes de message, sélection de dossier : contrôles et boîtes natifs (`EDIT`, `TrackPopupMenu`, `MessageBoxW`, `SHBrowseForFolderW`), pour garder clavier, presse-papiers et IME sans réimplémentation.
- Police « Segoe UI » (présente depuis Windows Vista).
- DPI : manifeste per-monitor (v2 avec repli v1/système) ; facteur d'échelle lu par `GetDpiForWindow` chargé dynamiquement, à défaut `GetDeviceCaps(LOGPIXELSX)` ; `WM_DPICHANGED` traité. Toutes les dimensions sont exprimées à 96 dpi puis multipliées.
- Les choix détaillés de l'interface (machine à états du glisser, test de survol des courbes, couleurs et contrastes) sont consignés dans la plage 0200.

## Conséquences

- Positives : même rendu sur Windows 7 RDP et Windows 11 ; aucune dépendance graphique ; binaire léger.
- Négatives : coût de développement des composants dessinés ; accessibilité (lecteurs d'écran) à traiter explicitement, car un canevas n'expose pas d'arbre UI Automation (dette consignée, voir plage 0200).
- Risque : performances sur très grands parcs. Parade : ne redessiner que sur événement (pas de boucle continue hors animations) et mesurer.

## Vérification

- Mode capture déterministe (`IMPRILIEN_CAPTURE`) : captures PNG relues à 1,0 et 1,5 d'échelle.
- Essai sur Windows 7 SP1 en session RDP et sur une VM sans pilote graphique.

## Références

- Microsoft Learn, « GDI+ » (Windows GDI+ flat API) et « Antialiasing with Lines and Curves ».
- Microsoft Learn, « High DPI Desktop Application Development on Windows ».
- Microsoft Learn, « WM_DPICHANGED message », « GetDpiForWindow function ».
- Microsoft Edge, annonce de fin de prise en charge de WebView2 et Edge sur Windows 7 et 8.1 (janvier 2023).
