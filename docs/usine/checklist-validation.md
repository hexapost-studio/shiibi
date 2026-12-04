# Checklist de validation

À cocher dans l'ordre. Une seule case non cochée = on corrige avant de continuer.

## A. Avant de générer

- [ ] La fiche du personnage est remplie (proportions, palette, signes distinctifs, interdits).
- [ ] Le prompt part du [gabarit](gabarit-prompt.md), avec le bloc personnage copié de la fiche.
- [ ] La référence maîtresse est jointe (passes B et C).
- [ ] Le prix est connu et l'utilisateur a validé le prompt et la dépense.

## B. Chaque planche générée (sortie brute)

- [ ] Rangée dans `personnages/<id>/generations/`, jamais modifiée (les retouches vont dans un autre fichier).
- [ ] Le nombre d'images correspond à la grille (ex. walk = 8).
- [ ] Rien d'étranger : pas de main, d'objet, de texte, de décor, d'ombre au sol.
- [ ] Aucune pose ne touche ni ne croise sa voisine ou le bord.
- [ ] Les signes distinctifs de la fiche sont tous présents, sur chaque image.
- [ ] Même échelle partout : écart de hauteur de tête < 3 %.
- [ ] Profil vers la droite (sauf passe A).
- [ ] Passe B : yeux ouverts et bouche neutre partout.

Sinon : déplacer vers `generations/rejetes/` (sans supprimer) et noter la cause dans le journal.

## C. Assemblage en grille

- [ ] Détourage propre : pas de halo blanc. Vérifier sur fond sombre **et** sur fond clair.
- [ ] Les pieds sont sur y = 124 pt dans toutes les images au sol.
- [ ] Rien ne dépasse de la cellule ; marge ≥ 4 pt en haut et sur les côtés.
- [ ] Ancres visage écrites dans `template.toml` ; le visage tombe sur la tête dans chaque image.
- [ ] Le corps n'a plus d'yeux ni de bouche là où le calque visage se pose.
- [ ] `cargo test` passe (le test de chargement du skin vérifie les index utilisés).

## D. Planches d'aperçu (obligatoire, montrées à l'utilisateur)

Dans `apercus/` :

- [ ] `<id>-corps.png` : toutes les images, étiquetées par état.
- [ ] `<id>-visages.png` : les 10 expressions × 3 regards.
- [ ] `<id>-composes.png` : chaque état avec son visage et son émote, tels que le moteur les affichera.
- [ ] `<id>-fonds.png` : la pose d'attente sur un fond clair, un fond sombre et un fond d'écran chargé.

## E. Sur le Mac

- [ ] Au repos : moins de 0,1 % de CPU et moins d'un réveil par seconde (`--stats`).
- [ ] En marche : environ 1 % de CPU.
- [ ] Mémoire : moins de 40 Mo (cible 30 Mo).
- [ ] À tester à la main : clic (joie), double-clic (saut), caresse (survol en va-et-vient), saisie et lancer, saisie de plus de 3 s (bouderie), curseur proche (curiosité, regard), sommeil après 3 min.
