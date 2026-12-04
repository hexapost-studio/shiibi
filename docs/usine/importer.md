# Importer des sprites fournis

`tools/importer.py` transforme un dossier d'images de poses en skin au format standard. Il produit le skin complet (`template.toml`, `textures/`, `preview.png`) et ses planches d'aperçu.

```sh
python3 tools/importer.py <dossier_sprites> skins-perso/<id> --name "Nom" [--flip] [--tolerance 40] [--gap 6]
cargo run --release -- --skin skins-perso/<id>
```

## Ce qu'il faut fournir

Une image par état, nommée comme l'état : `idle`, `walk`, `sit`, `happy`, `grab`, `fall`, `land`, `jump`, `sleep`, `petted` (`.png`, `.webp`, `.jpg`).

| Règle | Pourquoi |
|---|---|
| `idle` est obligatoire | sa première pose fixe l'échelle de tout le skin (108 pt de haut) |
| Une pose seule, ou une bande de poses de gauche à droite | l'outil sépare les poses sur les colonnes vides |
| Au moins quelques pixels vides entre deux poses (`--gap`) | sinon deux poses sont lues comme une seule |
| Fond transparent, ou fond uni (blanc, vert…) | le fond uni est détouré depuis les bords (`--tolerance`) |
| Rien d'autre que le personnage : ni texte, ni décor, ni ombre au sol | tout ce qui n'est pas le fond est gardé |
| Même échelle d'une image à l'autre | l'outil applique une seule échelle à toutes les poses |
| Le personnage regarde vers la droite, sinon `--flip` | le moteur fait lui-même le miroir |

Nombre d'images prévu par état : idle 3, walk 8, sit 2, happy 3, grab 4, fall 2, land 3, jump 2, sleep 2, petted 2. S'il y en a moins, l'animation est plus courte. Si un état manque, la pose d'attente le remplace et l'outil le signale.

Facultatif : `face.png` au format standard (10 expressions × 3 regards, cellules 128 × 80 px) pour un visage animé, et `emotes.png` (10 cases de 64 px). Sans `face.png`, le visage reste celui dessiné sur le corps. Les clignements et le regard qui suit la souris ne s'appliquent alors pas, mais les émotes et toutes les interactions fonctionnent.

## Ce qu'il fait

1. Détoure (garde la transparence existante, sinon remplit le fond depuis les bords).
2. Sépare les poses d'une bande.
3. Met toutes les poses à l'échelle de la pose d'attente.
4. Pose les pieds sur y = 124 pt (un peu plus haut pour `jump`, `fall`, `grab`). Centre, réduit une pose trop grande et le signale.
5. Range les images aux index standard de [la grille](grille-standard.md), écrit `template.toml` (ancres des émotes estimées sur la tête).
6. Compile les planches d'aperçu dans `<skin>/apercus/`. On les regarde avant d'utiliser le skin ([checklist](checklist-validation.md), sections C et D).

Vérifier qu'un skin se charge dans le moteur : `SHIIBI_SKIN=<dossier> cargo test -p shiibi skin_externe`.

Les skins personnels vont dans `skins-perso/`, ignoré par git : ils ne quittent jamais la machine.
