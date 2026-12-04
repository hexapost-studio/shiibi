<p align="center">
  <img src="docs/site/banniere.png" alt="La troupe shiibi : Kaze, Pip, Nora et Mochi" width="820">
</p>

<h1 align="center">shiibi</h1>
<p align="center"><b>Un petit chibi qui vit sur ton bureau.</b><br>
Mascottes de bureau en Rust, à skins interchangeables, qui ne consomment presque rien.</p>

<p align="center">
  <a href="https://hexapost-studio.github.io/shiibi/">Page du projet</a> ·
  <a href="#installer">Installer</a> ·
  <a href="#créer-son-personnage">Créer son personnage</a>
</p>

---

## Ce qu'il fait

- **Il se promène** sur le Dock, s'assoit, respire, s'endort après quelques minutes sans toi.
- **Attrape et lance** : prends-le à la souris et jette-le. Gravité, rebonds sur les bords de l'écran, atterrissage écrasé.
- **Gags d'animé** : lignes de vitesse, bulle de nez, veine de colère, étoiles du KO, squash & stretch.
- **Clics transparents** : à côté du personnage, tes clics passent aux fenêtres du dessous, au pixel près.
- **Ultra léger** : rendu CPU dans le calque de la fenêtre, aucun contexte GPU, aucune boucle à 60 images/s.
  Au repos : moins de 0,1 % d'un cœur et environ un réveil par seconde.
- **Une icône dans la barre des menus** : masquer, replacer, quitter. Pas d'icône dans le Dock.

## La troupe

| | Personnage | Mélange | Dossier |
|---|---|---|---|
| <img src="docs/site/sprites/kaze/idle.png" height="64"> | **Kaze** | yōkai renarde × néons cyberpunk | `skins/kaze` |
| <img src="docs/site/sprites/pip/idle.png" height="64"> | **Pip** | pirate des nuages × petite sorcière | `skins/pip` |
| <img src="docs/site/sprites/nora/idle.png" height="64"> | **Nora** | mage de l'air × uniforme d'époque (tir, grenades, gags) | `skins/nora` |
| <img src="docs/site/sprites/default/idle.png" height="64"> | **Mochi** | la mascotte par défaut | `skins/default` |

Tous les personnages sont originaux.

## Installer

macOS d'abord (Windows au prochain jalon).

```sh
xcode-select --install                    # outils en ligne de commande
curl https://sh.rustup.rs -sSf | sh       # Rust
git clone https://github.com/hexapost-studio/shiibi
cd shiibi
cargo run --release                       # Mochi
cargo run --release -- --skin skins/kaze  # ou un autre personnage
cargo run --release -- --stats            # affiche réveils/s et images/s toutes les 10 s
```

Mesurer la consommation : Moniteur d'activité, processus `shiibi`, colonnes % CPU, Mémoire et « Réveils inactifs » ;
ou `top -pid $(pgrep shiibi) -stats pid,cpu,mem,idlew`.

## Créer son personnage

Un personnage = un dossier : `template.toml` + `textures/body.png` (une case de 256 px par image, les pieds sur la même ligne).

```toml
[meta]
id = "kaze"
name = "Kaze"

[sheets.body]
file = "textures/body.png"
cell = [256, 256]

[states.walk]
frames = [8, 9, 10, 11, 12, 13]
fps = 10
```

1. Remplis une fiche à partir de [`personnages/_modele/fiche.md`](personnages/_modele/fiche.md).
2. Dessine ou génère la référence puis une planche par animation : gabarits et checklist dans [`docs/usine/`](docs/usine/).
3. Passe tes sprites à `tools/importer.py` (voir [`docs/usine/importer.md`](docs/usine/importer.md)).
4. `cargo run --release -- --skin skins/ton-perso`.

Merci de ne partager que des personnages originaux ou dont tu as les droits.

## Organisation

```
crates/shiibi-core     monde, physique, machine à états (pur Rust, testé : cargo test)
crates/shiibi-render   grilles de sprites PNG, alpha prémultiplié, masque de clic
crates/shiibi-app      binaire : boucle winit, couche système (platform/macos.rs), menu
skins/                 personnages livrés (template.toml + textures/)
personnages/           fiches, prompts et générations de chaque personnage
docs/usine/            l'usine à chibis : grille standard, gabarits de prompt, checklist
docs/index.html        la page du projet (GitHub Pages)
tools/                 import, assemblage, aperçus, export des sprites pour la page
```

Conception du moteur et de l'usine : [docs/usine/](docs/usine/).

## Licence

Code sous licence MIT ou Apache 2.0, au choix. Personnages et sprites de `skins/` et `personnages/` sous CC BY 4.0
(Mochi : CC0). Voir [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) et [LICENSE-ART.md](LICENSE-ART.md).
