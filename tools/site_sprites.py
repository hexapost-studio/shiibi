"""Exporte les animations de chaque skin de skins/ pour la page web (docs/site/sprites/).

Pour chaque skin : une bande PNG par état (cases réduites à 128 px) et un index skins.json
(nom, images, fps, boucle). La page docs/index.html joue ces bandes.
Usage : python3 tools/site_sprites.py
"""
import json, tomllib
from pathlib import Path
from PIL import Image

RACINE = Path(__file__).resolve().parent.parent
SORTIE = RACINE / "docs" / "site" / "sprites"
ETATS = ["idle", "walk", "happy", "jump", "sit", "sleep", "petted", "grab", "fall", "land", "quirk"]
TAILLE = 128
# expression du calque visage jouée par état (skins à visage séparé, comme Mochi)
EXPRESSION = {"sleep": "sleepy", "happy": "happy", "petted": "smile", "grab": "pout", "fall": "surprised", "land": "surprised"}


def exporter(skin_dir: Path):
    t = tomllib.loads((skin_dir / "template.toml").read_text())
    feuille = t["sheets"]["body"]
    cw, ch = feuille["cell"]
    planche = Image.open(skin_dir / feuille["file"]).convert("RGBA")
    cols = planche.width // cw
    dest = SORTIE / t["meta"]["id"]
    dest.mkdir(parents=True, exist_ok=True)
    visage = None
    if "face" in t.get("sheets", {}) and "anchors" in t.get("face", {}):
        fs = t["sheets"]["face"]
        visage = (Image.open(skin_dir / fs["file"]).convert("RGBA"), fs["cell"], t["face"])
    densite = t.get("render", {}).get("density", 2)
    etats = {}
    for nom in ETATS:
        e = t.get("states", {}).get(nom)
        if not e:
            continue
        bande = Image.new("RGBA", (TAILLE * len(e["frames"]), TAILLE))
        for i, f in enumerate(e["frames"]):
            x, y = (f % cols) * cw, (f // cols) * ch
            case = planche.crop((x, y, x + cw, y + ch))
            if visage and str(f) in visage[2]["anchors"]:
                img, (fw, fh), conf = visage
                expr = conf["expressions"].index(EXPRESSION.get(nom, "neutral"))
                v = img.crop((fw, expr * fh, 2 * fw, (expr + 1) * fh))  # colonne du milieu : regard de face
                ax, ay = conf["anchors"][str(f)]
                case.alpha_composite(v, (round(ax * densite - fw / 2), round(ay * densite - fh / 2)))
            case = case.resize((TAILLE, TAILLE), Image.LANCZOS)
            bande.paste(case, (i * TAILLE, 0))
        bande.save(dest / f"{nom}.png", optimize=True)
        etats[nom] = {"n": len(e["frames"]), "fps": e.get("fps", 4), "loop": e.get("loop", True)}
    return {"id": t["meta"]["id"], "name": t["meta"]["name"], "states": etats}


def main():
    skins = [exporter(d) for d in sorted((RACINE / "skins").iterdir()) if (d / "template.toml").exists()]
    SORTIE.mkdir(parents=True, exist_ok=True)
    (SORTIE / "skins.json").write_text(json.dumps(skins, ensure_ascii=False, indent=1))
    print("\n".join(f"{s['id']}: {', '.join(s['states'])}" for s in skins))


if __name__ == "__main__":
    main()
