# Grille standard des skins (schéma 1)

Le contrat entre les images et le moteur. Un skin qui le respecte marche sans une ligne de code.

## Unités

- **Point** : unité d'écran logique. Une mascotte occupe **128 × 128 points**.
- **Densité 2** : 2 pixels de texture par point (écrans Retina). Une cellule de corps fait donc **256 × 256 px**.
- Origine en haut à gauche de la cellule, y vers le bas.

## Calques

Le moteur empile trois calques, chacun avec sa planche, sans jamais recomposer les pixels :

| Calque | Fichier | Cellule | Contenu |
|---|---|---|---|
| corps | `textures/body.png` | 256 × 256 px | personnage entier **sans yeux, sourcils ni bouche** |
| visage | `textures/face.png` | 128 × 80 px (64 × 40 pt) | yeux, sourcils, bouche, joues ; fond transparent |
| émote | `textures/emotes.png` | 64 × 64 px (32 × 32 pt) | symboles au-dessus de la tête |

Pourquoi le visage est à part : clignement, regard qui suit la souris et 10 expressions sur toutes les poses, pour 30 petits dessins au lieu de centaines de corps.

## Corps : cellule de 128 × 128 points

```
 0 ┌──────────────────────────────┐
   │  marge haute ≥ 4 pt (épi)    │
16 │ ─ ─ ─ top (haut du crâne) ─ ─│
   │        tête ≈ 55 %           │
   │   ancre visage (x, y)  ●     │  ≈ (71, 55)
   │        corps                 │
124│ ═══ ligne de sol (pieds) ════│  feet_y = 124
128└──────────────────────────────┘
     36 = left        94 = right     (bords du corps pour les murs)
```

- Le personnage **regarde vers la droite**. Le moteur fait le miroir pour la gauche : ne jamais dessiner les deux sens.
- **Pieds posés sur y = 124 pt** (248 px) dans toutes les images au sol. Seuls `jump` et `fall` décollent.
- Rien ne dépasse de la cellule : marge de 4 pt sur les côtés et en haut.
- Contour sombre de 2 pt autour de la silhouette (lisible sur tous les fonds d'écran).
- Échelle identique dans toutes les images : même hauteur de tête au pixel près.

## Index des images du corps (grille 8 colonnes)

| État | Index | Images | fps | Boucle | Pose |
|---|---|---|---|---|---|
| idle | 0, 1, 2 | 3 (lues 0-1-2-1) | 4 | non | debout, respiration (le corps descend de 0,5 puis 1 pt) |
| walk | 8 à 15 | 8 | 10 | oui | cycle de marche complet, pied avant au contact sur 8 |
| sit | 16, 17 | 2 | 0,5 | oui | assis au sol, respiration |
| happy | 18, 19, 20 | 3 (lues 18-19-19-20) | 10 | non | accroupi, bond bras levés, réception |
| grab | 24 à 27 | 4 | 6 | oui | tenu par le col, jambes qui pendent et se balancent |
| fall | 32, 33 | 2 | 10 | oui | bras en l'air, jambes écartées |
| land | 34, 35, 36 | 3 | 12 | non | écrasé, rebond, debout |
| jump | 37, 38 | 2 | 10 | non | appel, en l'air |
| sleep | 40, 41, 42 | 3 | 1 | oui | assis tête penchée, respiration |
| petted | 48, 49 | 2 | 3 | oui | blotti, tête inclinée |

### Poses facultatives

Un skin peut s'en passer : le moteur ne propose alors pas le comportement correspondant (pas de geste, pas d'escalade…).

| État | Index | Images | fps | Boucle | Pose |
|---|---|---|---|---|---|
| ledge | 50, 51 | 2 | 3 | oui | assis au bord d'une fenêtre, jambes qui pendent et battent ; **siège à y = 100 pt**, pieds plus bas |
| climb | 56 à 59 | 4 | 8 | oui | grimpe un mur placé **à droite**, mains plaquées au-dessus de la tête |
| hang | 60, 61 | 2 | 3 | oui | suspendu à un rebord placé **au-dessus**, mains en haut de la cellule (y ≈ 8 pt), jambes qui se balancent |
| peek | 62, 63 | 2 | 2 | non | tête, épaules et mains qui dépassent d'un rebord ; **coupé net à y = 124 pt** |
| shoot, throw, duck | 64 à 75 | 6 + 3 + 1 | 8 | — | actions (Nora) ; le coup part toujours à la 3e image du tir et du lancer |
| poses de gag | 3, 4, 5 | 1 + 1 + 1 | — | — | salut (victoire), sursaut, colère : déclarées dans `[actions] poses`, elles remplacent l'animation le temps du gag |
| ko | 76 | 1 | 1 | oui | assommé par terre après une grosse chute |
| quirk | 80 à 87 | jusqu'à 8 | 8 | oui | geste signature (voir [personnalite.md](personnalite.md)) |

Le mur, le rebord et la fenêtre ne sont jamais dessinés : ce sont les vraies fenêtres du bureau.
Aucune image ne doit toucher le bord de sa case : voir [images-et-effets.md](images-et-effets.md) (contrôlé par `tools/verifier_skins.py`).

### Ce que chaque personnage doit avoir pour être « complet »

Les 10 poses de base, `ko`, `quirk` et les 4 poses bureau (`ledge`, `climb`, `hang`, `peek`).
L'état de chaque personnage est dans `apercus/couverture-poses.png` (régénérée par `tools/couverture.py`).

## Ancre du visage

Pour chaque image du corps, `template.toml` donne le **centre du calque visage** en points (`[face] anchors`). Les générateurs l'écrivent automatiquement. Pour une image dessinée à la main : placer le centre entre les deux yeux, 2 pt au-dessus de la ligne des yeux.

## Visage : 10 lignes × 3 colonnes

Colonnes : regard **arrière**, **face**, **avant** (l'iris se décale de 2 pt). Lignes, dans cet ordre :

| # | Nom | Usage moteur |
|---|---|---|
| 0 | neutral | attente, marche |
| 1 | blink | clignement, atterrissage, sommeil |
| 2 | smile | assis |
| 3 | surprised | saisi, chute, réveil |
| 4 | puffed | saisi trop longtemps (joues gonflées) |
| 5 | sad | réservé |
| 6 | curious | curseur proche (tête penchée) |
| 7 | sleepy | réservé |
| 8 | happy | clic, saut, caresse |
| 9 | pout | réservé |

Le visage est dessiné **sur fond transparent**, sans peau autour : il se pose sur la tête du corps. Si une expression change la forme de la tête (joue gonflée), la déformation reste dans les 64 × 40 pt.

## Émotes : 10 cellules en ligne

`heart, anger, sweat, alert, question, zzz1, zzz2, zzz3, sparkle, note`, centrées, contour de 1,3 pt.

## Fichiers et nommage

- PNG RGBA 8 bits, **alpha non prémultiplié**, sans profil couleur exotique.
- Cellules vides = entièrement transparentes (le moteur les ignore).
- Poids visé d'un skin complet : moins de 1,5 Mo sur disque, moins de 10 Mo en mémoire.
