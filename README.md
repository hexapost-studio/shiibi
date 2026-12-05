<p align="center">
  <img src="docs/site/banniere.png" alt="La troupe shiibi : Kaze, Pip, Nora et Mochi" width="820">
</p>

<h1 align="center">shiibi</h1>
<p align="center"><b>Un petit chibi qui vit sur ton bureau.</b><br>
Mascottes de bureau en Rust, à skins interchangeables, qui ne consomment presque rien.</p>

<p align="center">
  <a href="https://hexapost-studio.github.io/shiibi/">Page du projet</a> ·
  <a href="#installer">Installer</a> ·
  <a href="#créer-son-personnage">Créer son personnage</a> ·
  <a href="https://ko-fi.com/hexapost">☕ Soutenir</a>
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

| Système | Fichier | Première ouverture |
|---|---|---|
| macOS 11+ (Apple Silicon et Intel) | [shiibi-macos.dmg](https://github.com/hexapost-studio/shiibi/releases/latest/download/shiibi-macos.dmg) | glisser dans Applications ; si macOS bloque : Réglages Système → Confidentialité et sécurité → Ouvrir quand même |
| Windows 10 et 11 | [shiibi-windows-setup.exe](https://github.com/hexapost-studio/shiibi/releases/latest/download/shiibi-windows-setup.exe) ou [version portable](https://github.com/hexapost-studio/shiibi/releases/latest/download/shiibi-windows-portable.zip) | sans droits administrateur ; si SmartScreen s'affiche : Informations complémentaires → Exécuter quand même |
| Linux (X11, ou Wayland via XWayland) | [shiibi-linux-x86_64.AppImage](https://github.com/hexapost-studio/shiibi/releases/latest/download/shiibi-linux-x86_64.AppImage) | `chmod +x` puis lancer ; icône de menu sous KDE, Xfce, Cinnamon, GNOME avec l'extension AppIndicator |

L'icône de shiibi (barre des menus ou zone de notification) permet de choisir le personnage, d'en créer un
(atelier en ligne), d'ouvrir le dossier où déposer ses personnages (dossier ou `.zip`), de lancer shiibi à
l'ouverture de session, de masquer ou quitter la mascotte.
Réglages : `~/Library/Application Support/shiibi` (macOS), `%APPDATA%\shiibi` (Windows), `~/.config/shiibi` (Linux).

### Compiler soi-même

```sh
curl https://sh.rustup.rs -sSf | sh       # Rust
git clone https://github.com/hexapost-studio/shiibi
cd shiibi
cargo run --release                       # Mochi
cargo run --release -- --skin skins/kaze  # ou un autre personnage
cargo run --release -- --stats            # affiche réveils/s et images/s toutes les 10 s
```

Paquets : `sh packaging/macos.sh` (.app + .dmg), `sh packaging/linux.sh` (AppImage + .tar.gz),
`packaging/windows.iss` (installateur Inno Setup). La construction automatique (`.github/workflows/release.yml`)
fait les trois à chaque étiquette `v*` et publie une Release.

Mesurer la consommation (macOS) : Moniteur d'activité, processus `shiibi`, colonnes % CPU, Mémoire et « Réveils inactifs » ;
ou `top -pid $(pgrep shiibi) -stats pid,cpu,mem,idlew`.

## Créer son personnage

**Sans coder : [l'atelier en ligne](https://hexapost-studio.github.io/shiibi/atelier.html).** Il écrit les prompts
à coller dans une IA d'images (ou prend tes dessins), détoure et découpe les planches, montre chaque animation,
puis te donne un `.zip`. Dans shiibi : **Personnage › Ouvrir le dossier de mes personnages**, dépose le `.zip`,
puis **Actualiser la liste**. Même chose sur macOS, Windows et Linux.

Pour les développeurs :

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

## Soutenir

shiibi est gratuit, libre et sans pub. Si tu veux aider à financer de nouveaux personnages :
**[☕ offrir un café sur Ko-fi](https://ko-fi.com/hexapost)**.

## Licence

Code sous licence MIT ou Apache 2.0, au choix. Personnages et sprites de `skins/` et `personnages/` sous CC BY 4.0
(Mochi : CC0). Voir [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) et [LICENSE-ART.md](LICENSE-ART.md).
