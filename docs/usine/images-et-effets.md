# Images, effets et fonds : comment shiibi les gère

## Ce qui est affiché

- **Pas de fond.** La mascotte vit dans une petite fenêtre transparente (128 x 128 pt), toujours
  au-dessus des autres. Tout ce qui n'est pas dessiné est transparent : on voit le bureau derrière.
  Les murs, rebords et fenêtres sur lesquels elle grimpe ou s'assoit sont les **vraies fenêtres**
  du bureau ; ils ne sont jamais dessinés dans les sprites.
- **Corps** : une planche `textures/body.png`, 8 colonnes de cases de 256 px (128 pt à densité 2).
  Pieds sur la ligne de sol y = 124 pt. Au chargement, chaque case est rognée à son contenu
  (moins de mémoire) ; sa position d'origine est gardée.
- **Visage** (facultatif) : calque séparé `face.png` posé sur le corps à l'ancre de chaque image.
- **Émotes** : `emotes.png`, cases de 64 px, posées au-dessus de la tête.
- **Accessoires et effets** (cibles, grenade, explosions, fumée, gags) : `props.png`, affichés dans
  une **deuxième fenêtre transparente de la taille de l'écran** (la « scène »), sous la mascotte.
  Ils ne sont donc pas limités à la case du personnage.
- **Déformations** (squash & stretch, recul) : appliquées par le moteur à tout le calque du
  personnage, autour des pieds.

## D'où viennent les images

- Mochi : dessiné par le code (`tools/gen_mochi.py`).
- Kaze, Pip, Nora : planches générées sur fond blanc, puis `tools/assembler_*.py` :
  effacement des traits de décor (murs, rebords, ligne de sol), détourage du fond par remplissage
  depuis les bords, découpe des poses, mise à l'échelle commune, rangement par `tools/importer.py`.

## Garantie « rien n'est coupé »

Trois verrous, du dessin à l'écran :

1. **À la fabrication.** `importer.py` réduit toute pose trop grande pour sa case et garde 4 pt de
   marge. `gen_mochi.py` dessine chaque image avec 16 pt de marge autour de la case, puis
   `cadrer()` la ramène dans la case sans rien perdre : même remontée et **même réduction pour
   toutes les images** (la taille ne saute pas d'une image à l'autre), puis glissement vers
   l'intérieur si une image dépasse encore.
2. **Au contrôle.** `tools/verifier_skins.py` vérifie chaque case utilisée de chaque planche :
   2 pt de marge pour le corps (seul « coucou » peut toucher le bas, coupé net par le rebord),
   1 px pour visages, émotes et accessoires. Il tourne à la fin de chaque import et **dans la CI**
   (job « tests ») : une image coupée bloque la publication.
3. **À l'affichage.** Le moteur plafonne l'étirement des sauts et le recul pour que le dessin reste
   dans la fenêtre (`Pose::fit`), et garde la bulle d'émote entière même quand le personnage est
   collé au bord (escalade).
