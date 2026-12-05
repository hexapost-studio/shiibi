# Journal des essais de génération

Une ligne par appel payant. Les leçons remontent dans le [gabarit](gabarit-prompt.md).

| # | Date | Perso | Passe | Modèle | Coût | Fichier | Verdict | Leçon |
|---|---|---|---|---|---|---|---|---|
| 1 | 2026-11-27 | Mochi | planche de poses (8 poses, 4:3, 2K) | Gemini 3 Pro Image via Treg/reAPI | 0,03 $ | `apercus/ia-essai-1-mochi.jpg` | **Style excellent**, très au-dessus du dessin procédural. Inutilisable tel quel. | Une seule image par état ; visage dessiné dans le corps ; une main étrangère sur « caressé » ; une jambe coupée sur « chute » et un débord de la pose voisine sur « saut » ; l'échelle varie selon la pose. Il faut donc passer à des passes séparées (référence, bandes par état, visages), avec des marges imposées, sans accessoire, et la référence maîtresse jointe. |


## Essai 2 : Nora, passe A (planche de référence), 2026-11-27

- Personnage original (fiche `personnages/nora/fiche.md`), aucune image de référence externe.
- Modèle : gemini-3-pro-image-preview, 16:9, 2K. Coût : 0,03 $. Tâche `task_01a21e24b0da71f7a853dfb552fffe55`.
- Prompt : gabarit passe A + bloc Nora (carré noir bleuté, frange droite, tresse à gauche, yeux ambre, casquette marine à étoile ailée dorée, cape courte marine, chemisier blanc, aiguillette dorée, cravate rouge, gants blancs, jupe marine, bottines brunes).
- Résultat : `personnages/nora/generations/A-reference-v1.jpg`. Propre (3 vues, même échelle, fond blanc), mais trop « écolière » : l'utilisateur veut un univers plus proche de ses références.
- Leçon : vérifier que le Mac est connecté AVANT de lancer une génération.

## Essai 3 : Nora v2, passe A, 2026-11-27

- Même fiche, thème « mage-officière de l'air, fantasy militaire d'époque » : vareuse et culotte kaki olive, ceinturon et bandoulière en cuir, casquette olive à lunettes d'aviateur, insigne inventé (étoile ailée dans un cercle de runes), hautes bottes brunes, air sérieux.
- Coût : 0,03 $. Tâche `task_01a21f3b16657cbfaeab4e6e3cb052bd`. Sortie : `generations/A-reference-v2.jpg`. Aperçu : `apercus/nora-A-v1-v2.jpg`.
- Résultat : bon. 3 vues cohérentes, même échelle, pieds alignés, fond blanc pur. Défaut : la tresse n'est visible que de face (absente de profil et de dos) ; insigne peu lisible de dos (normal).
- Leçon : un thème (« aerial mage officer, early-20th-century ») oriente mieux le style qu'une liste d'accessoires. Le prompt ne nomme aucune œuvre.

## Essai 4 : Nora, pack 1 (rig, accessoires, effets, actions), 2026-11-27

- 4 images, référence maîtresse v2 dans `image_urls`, 0,12 $. Prompts : `personnages/nora/prompts-pack-1.md`. Sorties : `generations/P1-*.jpg`. Aperçu : `apercus/nora-pack1.jpg`.
- Rig : bon. Tête sans visage, casquette, cheveux arrière, tresse, bras en 2 segments, jambes, yeux et bouches séparés. Défaut : le buste est livré avec les jambes (corps entier sans tête) ; les jambes séparées existent à côté.
- Accessoires : très bon. Fusil à runes inventé, grenade à runes, lunettes, cible en 3 états, mannequin.
- Effets : bon. Ordre de l'explosion à réordonner au découpage (étincelle, flamme, boule de feu, fumée).
- Actions : bon. 9 poses au lieu de 8 (5 pour le fusil), sur 2 lignes : le découpage doit gérer plusieurs lignes.
- Incident : le téléchargement immédiat a renvoyé une page 404 (fichier pas encore publié) ; les pages HTML sont rangées dans `generations/rejetes/` sur le Mac. Leçon : attendre `status=completed` ET vérifier que le fichier est un JPEG.

## Essai 5 : Nora, pack 2 (animations de base), 2026-11-27

- 4 images, référence maîtresse v2 dans `image_urls`, 0,12 $. Prompts : `personnages/nora/prompts-pack-2.md`. Sorties : `generations/P2-{marche,chute,assise,visages}.jpg`. Aperçu : `apercus/nora-pack2.jpg`.
- Marche : bon. 7 images, la 7e a des bottes floues (écartée : 6 images). Ligne 2 : attente x3 (dont 2 avec souffle), préparation de saut, 2 poses de joie.
- Chute : bon. 4 poses tenues par une main (saisie), 2 de chute, réception accroupie, debout, saut. Une pose allongée non utilisée.
- Assise : bon, mais dessinée plus grande que les poses debout (casquette 10 % plus large). Leçon : `assembler_nora.py` ramène chaque planche à la taille de tête de l'attente (largeur de casquette). La caresse contient une main qui fausse la mesure : elle prend l'échelle de la pose assise.
- Visages : 12 têtes complètes (avec casquette), pas des visages seuls à la grille 128 x 80 ; vue de face alors que le corps est de trois quarts. Non utilisées comme calque visage (elles ne se superposeraient pas) : gardées comme référence d'expressions. Les expressions sont déjà dessinées dans chaque pose.
- Le sommeil passe à 3 images (40 à 42) dans la grille standard.
- Ancien skin (pack 1 seul) sauvegardé dans `personnages/nora/skin-v1-pack1/`, anciennes sources dans `sources/v1-pack1/`.

## Essai 6 : Nora, gags de comédie d'anime, 2026-11-28

- Aucun crédit : tout est dessiné par programme (`tools/gags.py`, réutilisable pour tout personnage) et posé par le moteur (`Pet::overlays`, dessinés dans la fenêtre de scène). Aperçu : `apercus/nora-gags.jpg` (`tools/apercu_gags.py`).
- Gags : image d'impact (silhouette noire cernée de blanc, 0,09 s) + « PAN ! » au tir ; « HOP ! » au lancer ; pose de victoire avec lignes de concentration, paillettes et « TA-DAM ! » quand une cible casse ; grenade qui glisse des mains (1 fois sur 4) ; explosion à ses pieds : noircie de suie, âme qui s'échappe, « BOUM ! » ; lâchée de haut : KO avec étoiles et « PAF ! », puis se relève ; tenue trop longtemps : veine, vapeur, « GRRR » ; bulle de nez en dormant ; réveil en sursaut ; boude quand on range ses cibles.
- Nouvelles cases du corps : 76 KO (pose allongée du pack 2), 77 suie (attente noircie), 78-79 silhouettes d'impact. Nouveaux états `ko` et `soot`, `[actions] impact = [78, 79]`.
- Leçon : la pose allongée générée « en trop » au pack 2 a servi au KO. Les lignes de concentration demandent un fondu circulaire, sinon le cadre carré de la case se voit.
- Coût mémoire : la planche d'accessoires passe à 2048 x 1536 (les petites pièces occupent une case de 256 px) ; à compacter au chantier mémoire.

## Essai 7 : Nora, finition d'animateur (timing et déformations), 2026-11-28

- Aucun crédit. Moteur : squash & stretch autour des pieds (transform du conteneur, `Pet::squash`), étirée en vol selon la vitesse, écrasée à la réception (selon la vitesse d'impact), rebonds amortis (victoire, sursaut, caresse, souffle, KO, relevé d'un bond). Recul de 4 points et micro-tremblement de caméra au coup de feu ; hit-stop de 120 ms quand le coup casse la cible.
- Lancer : 4 images à 10 i/s (armé, élan, smear, suivi). Le smear (case 14) est fabriqué par `gags.smear` : traînée de copies du bras et de la grenade entre les poses 73 et 74.
- Coût : 60 réveils/s seulement pendant une déformation (0,1 à 0,7 s) ; au repos rien ne change. Aperçu : `apercus/nora-timing.jpg` (`tools/apercu_timing.py`).

## Essai 8 : Kaze et Pip, personnages de départ du dépôt public, 2026-12-04

- 8 images, 0,24 $ : une référence (passe A, 16:9) puis 3 planches (passe B, 21:9) par personnage, la référence dans `image_urls`. Prompts : `personnages/prompts-sprites-depart.md`. Assemblage : `tools/assembler_depart.py` ; aperçu : `apercus/depart-kaze-pip.jpg` (`tools/apercu_depart.py`).
- Références : très bonnes du premier coup, les deux.
- Planches : bonnes. Le générateur a tracé un trait de sol sous la ligne « atterrissage » : `assembler_depart.sans_ligne_de_sol` l'efface. La main qui tient (attrapée) et celle qui caresse sont dessinées malgré le prompt, comme pour Nora : gardées.
- Échelle : les poses assises de Pip sortent trop petites avec la mesure par largeur du haut (chapeau vu d'en haut) ; corrigé à l'œil (0,80).
- Téléchargement : la tâche peut être `completed` alors que le fichier renvoie encore une page 404 pendant une minute ou deux. Toujours vérifier que c'est un JPEG.

## Essai 9 : personnalités et gestes signature, 2026-12-04

- Moteur : `[personality]` (envies pesées walk/sit/happy/quirk/stay, vitesse, sommeil, durées) et état `quirk` (cases 80 à 87). Doc : `docs/usine/personnalite.md`. Caractères dans `personnages/<id>/personality.toml`.
- 2 images, 0,06 $ : gestes de Kaze (court après sa queue) et Pip (longue-vue). Prompts : `personnages/prompts-gestes-signature.md`.
- Le générateur a donné 7 images au lieu de 8, collées entre elles (queue, longue-vue) : `assembler_depart.par_taches` découpe par blocs de colonnes, avec des coupes imposées pour Pip (`COUPES_GESTE`). Échelle du geste prise sur la hauteur (personnage debout), pas sur la largeur du haut.
- Le premier effaceur de « trait de sol » effaçait les chapeaux de Pip alignés : il ne retient maintenant qu'une ligne sombre continue sur plus de la moitié de la largeur.
- L'URL du résultat peut changer de dossier (`reapi/` au lieu de `reapi-slave1/`) : toujours prendre celle que renvoie `reapi.tasks.get`.

## Essai 10 : Nora, pack 3 de poses d'animateur, 2026-12-05

- 3 images, 0,09 $ (référence dans `image_urls`). Prompts : `personnages/nora/prompts-pack-3.md`. Aperçu : `apercus/nora-pack3.jpg` (`tools/apercu_pack3.py`).
- Intervalles : 5 poses au lieu des 6 demandées (l'armé et le suivi du lancer fusionnés en une fente d'élan). Branchées : saut = appel accroupi + envol étiré ; tir = 6 images, le recul s'intercale après le coup ; lancer = la fente remplace la pose debout. La surprise est gardée dans `pieces/pack3` (non utilisée).
- Gags : salut, crêpe (KO à plat ventre, remplace la pose allongée), colère, choc cheveux dressés, pas de loup (gardé pour plus tard). Moteur : `[actions] poses = { victory, startled, sulk }` ; la pose remplace l'animation le temps du gag, en attente, assise ou joyeuse (et pendant le lancer raté pour le sursaut), puis l'animation reprend au début. Avec la pose de colère, elle s'arrête de marcher et la déprime devient veine + vapeur.
- Gros plans : 6 visages propres, rangés dans `pieces/gros-plans` pour de futurs inserts de réaction (pas encore dans le moteur).
- Découpe : les poses se chevauchent en colonnes (crêpe sous une botte, canon qui dépasse) ; `assembler_nora.par_composantes` sépare par taches connexes, les miettes rejoignent la pose la plus proche. Une ligne de sol tracée sous les intervalles, effacée par `sans_traits`.
- Vues : les intervalles sont de profil alors que le tir est de trois quarts ; le recul ne dure qu'un huitième de seconde, ça passe. Le choc (cheveux dressés) et l'envol sont un peu réduits pour tenir dans la case.
