#!/usr/bin/env python3
"""Importe des sprites fournis par l'utilisateur et en fait un skin au format standard.

    python3 tools/importer.py <dossier_sprites> <dossier_skin> --name "Nom" [options]

Dossier source : une image par état, nommée comme l'état (idle.png, walk.jpg…).
Chaque image est soit une pose seule, soit une bande de poses côte à côte (de gauche à
droite), sur fond transparent ou sur un fond uni (blanc, vert…), détouré automatiquement.
Optionnel : face.png au format standard (10 lignes x 3 colonnes de 128 x 80 px),
emotes.png (10 cases de 64 px). Sans eux, le visage reste celui dessiné sur le corps et
les émotes du skin par défaut sont reprises.

Ce que fait l'outil (voir docs/usine/grille-standard.md) :
  1. détoure chaque image (fond transparent, ou remplissage depuis les bords) ;
  2. sépare les poses d'une bande (colonnes vides entre elles) ;
  3. met TOUTES les poses à la même échelle : la pose d'attente mesure 108 pt de haut ;
  4. pose les pieds sur la ligne de sol (y = 124 pt), centre le corps, vérifie les marges ;
  5. range les images aux index standard dans textures/body.png ;
  6. écrit template.toml, puis compile les planches d'aperçu dans <dossier_skin>/apercus/.

Le personnage doit regarder vers la droite (le moteur fait le miroir). --flip retourne
toutes les poses si elles regardent vers la gauche.
"""
import argparse
import os
import shutil
import subprocess
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CELL = 256
DENS = 2
FEET = 124 * DENS
HEIGHT = 108 * DENS          # hauteur visée de la pose d'attente, en px
MARGIN = 4 * DENS
COLS = 8

# état : (index de la grille, nombre d'images prévu, fps, boucle, en l'air)
STATES = {
    "idle": (0, 3, 4, False, False),
    "walk": (8, 8, 10, True, False),
    "sit": (16, 2, 0.5, True, False),
    "happy": (18, 3, 10, False, False),
    "grab": (24, 4, 6, True, True),
    "fall": (32, 2, 10, True, True),
    "land": (34, 3, 12, False, False),
    "jump": (37, 2, 10, False, True),
    "sleep": (40, 3, 1, True, False),
    "petted": (48, 2, 3, True, False),
    # poses bureau (facultatives) : assis au bord, grimper, suspendu, coucou
    "ledge": (50, 2, 3, True, False),
    "climb": (56, 4, 8, True, True),
    "hang": (60, 2, 3, True, True),
    "peek": (62, 2, 2, False, False),
    # actions (tir, lancer, se protéger) : facultatives, voir grille-standard.md
    "shoot": (64, 5, 8, False, False),
    "throw": (72, 3, 8, False, False),
    "duck": (75, 1, 1, True, False),
    # gag : assommée par terre après une grosse chute (facultatif)
    "ko": (76, 1, 1, True, False),
    # geste signature du personnage (facultatif, voir docs/usine/personnalite.md)
    "quirk": (80, 8, 8, True, False),
}
ACTIONS = ("shoot", "throw", "duck")
OPTIONAL = ACTIONS + ("ko", "quirk", "ledge", "climb", "hang", "peek")
# état absent : quel autre état le remplace (avant de retomber sur la pose d'attente)
STAND_IN = {"sit": "duck", "sleep": "duck", "petted": "idle", "happy": "idle", "ledge": "sit", "climb": "grab", "hang": "grab", "peek": "idle"}
EXTS = (".png", ".webp", ".jpg", ".jpeg")


def find(src, name):
    for e in EXTS:
        p = os.path.join(src, name + e)
        if os.path.isfile(p):
            return p
    return None


def cut_out(img, tol):
    """Image RGBA détourée. Si l'image a déjà de la transparence, on la garde."""
    img = img.convert("RGBA")
    a = img.getchannel("A")
    if a.getextrema()[0] < 250:
        return img
    rgb = img.convert("RGB")
    w, h = rgb.size
    key = (255, 0, 255)
    m = rgb.copy()
    seeds = [(x, y) for x in (0, w // 4, w // 2, 3 * w // 4, w - 1) for y in (0, h - 1)]
    seeds += [(x, y) for x in (0, w - 1) for y in (h // 4, h // 2, 3 * h // 4)]
    for s in seeds:
        if m.getpixel(s) != key:
            ImageDraw.floodfill(m, s, key, thresh=tol)
    diff = ImageChops.difference(m, Image.new("RGB", m.size, key)).convert("L")
    alpha = diff.point(lambda v: 255 if v > 24 else 0)
    # resserre d'un pixel (supprime le liseré du fond) puis adoucit le bord
    alpha = alpha.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
    img.putalpha(alpha)
    return img


def split_poses(img, expected, min_gap):
    """Découpe une bande en poses séparées par des colonnes vides."""
    a = img.getchannel("A").point(lambda v: 255 if v > 40 else 0)
    w, h = a.size
    cols = [a.crop((x, 0, x + 1, h)).getbbox() is not None for x in range(w)]
    runs, start, gap = [], None, 0
    for x, filled in enumerate(cols + [False] * (min_gap + 1)):
        if filled:
            if start is None:
                start = x
            gap = 0
        elif start is not None:
            gap += 1
            if gap > min_gap:
                runs.append((start, x - gap + 1))
                start, gap = None, 0
    # ignore les miettes (moins de 3 % de la largeur)
    runs = [r for r in runs if r[1] - r[0] > w * 0.03 / max(1, expected)]
    poses = []
    for x0, x1 in runs:
        crop = img.crop((x0, 0, x1, h))
        bb = crop.getchannel("A").point(lambda v: 255 if v > 40 else 0).getbbox()
        if bb:
            poses.append(crop.crop(bb))
    return poses


def place(pose, scale, airborne, flip, st=None):
    if flip:
        pose = pose.transpose(Image.FLIP_LEFT_RIGHT)
    w, h = max(1, round(pose.width * scale)), max(1, round(pose.height * scale))
    fit = min(1.0, (CELL - 2 * MARGIN) / w, (FEET - MARGIN) / h)
    warn = fit < 1.0
    w, h = max(1, int(w * fit)), max(1, int(h * fit))
    pose = pose.resize((w, h), Image.LANCZOS)
    cell = Image.new("RGBA", (CELL, CELL), (0, 0, 0, 0))
    x = (CELL - w) // 2 + 2 * DENS
    if st == "climb":
        x = CELL - MARGIN - w  # mur à droite : les mains touchent le bord droit de la cellule
    x = max(MARGIN, min(CELL - MARGIN - w, x))
    y = FEET - h - (6 * DENS if airborne else 0)
    if st == "hang":
        y = 8 * DENS  # rebord au-dessus : les mains en haut de la cellule
    y = max(MARGIN, y)
    cell.alpha_composite(pose, (x, y))
    return cell, warn, (x, y, w, h)


def toml_value(v):
    """Valeur TOML simple : nombre, texte, booléen, liste ou table en ligne."""
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return repr(v)
    if isinstance(v, str):
        return '"' + v.replace("\\", "\\\\").replace('"', '\\"') + '"'
    if isinstance(v, list):
        return "[" + ", ".join(toml_value(x) for x in v) + "]"
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {toml_value(x)}" for k, x in v.items()) + " }"
    raise ValueError(v)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--name", required=True)
    ap.add_argument("--id", default=None)
    ap.add_argument("--flip", action="store_true", help="les poses regardent vers la gauche")
    ap.add_argument("--tolerance", type=int, default=40, help="tolérance du détourage (0-255)")
    ap.add_argument("--gap", type=int, default=6, help="colonnes vides minimales entre deux poses (px)")
    ap.add_argument("--license", default="usage personnel")
    ap.add_argument("--marche-auto", action="store_true", help="sans walk : 4 images de marche fabriquées à partir de la pose d'attente (balancement)")
    args = ap.parse_args()

    found = {s: find(args.src, s) for s in STATES}
    if not found["idle"]:
        sys.exit("idle.<png|jpg> est obligatoire : c'est la pose qui fixe l'échelle.")
    poses = {}
    for st, path in found.items():
        if not path:
            continue
        img = cut_out(Image.open(path), args.tolerance)
        p = split_poses(img, STATES[st][1], args.gap)
        if not p:
            print(f"  ! {st} : aucune pose trouvée dans {os.path.basename(path)}")
            continue
        poses[st] = p

    ref = poses["idle"][0]
    scale = HEIGHT / ref.height
    if args.marche_auto and "walk" not in poses:
        # balancement : la pose d'attente penche et rebondit légèrement (marche « de jouet »)
        frames = []
        for ang, dy in ((2.5, 0), (0, -6), (-2.5, 0), (0, -6)):
            r = ref.rotate(ang, resample=Image.BICUBIC, expand=True)
            c = Image.new("RGBA", (r.width, r.height + 8), (0, 0, 0, 0))
            c.alpha_composite(r, (0, 8 + dy if dy else 8))
            bb = c.getchannel("A").getbbox()
            frames.append(c.crop((bb[0], 0, bb[2], c.height)))
        poses["walk"] = frames
    rows = max(i for i, *_ in STATES.values()) // COLS + 1
    body = Image.new("RGBA", (CELL * COLS, CELL * rows), (0, 0, 0, 0))
    states_out, anchors, report = {}, {}, []
    order = list(ACTIONS) + [k for k in STATES if k not in ACTIONS]
    for st in order:
        base, n, fps, loop, air = STATES[st]
        src = poses.get(st)
        if not src and st in OPTIONAL:
            continue  # pas d'actions dans ce skin : le moteur ne les propose pas
        if not src:
            sub = STAND_IN.get(st)
            if sub in states_out and sub != "idle":
                states_out[st] = (states_out[sub][0][-1:], fps, loop)
                report.append(f"  - {st} : absent, remplacé par {sub}")
            else:
                states_out[st] = ([0], fps, loop)
                report.append(f"  - {st} : absent, remplacé par la pose d'attente")
            continue
        if len(src) > n:
            report.append(f"  ! {st} : {len(src)} poses trouvées, {n} gardées")
            src = src[:n]
        elif len(src) < n:
            report.append(f"  - {st} : {len(src)} pose(s) sur {n} prévues (l'animation sera plus courte)")
        frames = []
        for k, pose in enumerate(src):
            idx = base + k
            cell, warn, (x, y, w, h) = place(pose, scale, air, args.flip, st)
            if warn:
                report.append(f"  ! {st} #{idx} : trop grande pour la cellule, réduite (vérifier l'échelle)")
            body.paste(cell, ((idx % COLS) * CELL, (idx // COLS) * CELL))
            frames.append(idx)
            # ancre des émotes : centre de la tête, estimé à 30 % de la hauteur
            anchors[idx] = (round((x + w / 2) / DENS, 1), round((y + h * 0.3) / DENS, 1))
        if st == "idle" and len(frames) == 3:
            frames = [frames[0], frames[1], frames[2], frames[1]]
        states_out[st] = (frames, fps, loop)

    os.makedirs(os.path.join(args.dst, "textures"), exist_ok=True)
    used = max(i for frames, *_ in states_out.values() for i in frames)
    body = body.crop((0, 0, body.width, CELL * (used // COLS + 1)))  # pas de lignes vides : moins de mémoire
    body.save(os.path.join(args.dst, "textures", "body.png"), optimize=True)
    face_src = find(args.src, "face")
    if face_src:
        shutil.copyfile(face_src, os.path.join(args.dst, "textures", "face.png"))
    emo_src = find(args.src, "emotes") or os.path.join(ROOT, "skins", "default", "textures", "emotes.png")
    shutil.copyfile(emo_src, os.path.join(args.dst, "textures", "emotes.png"))
    prev = body.crop((0, 0, CELL, CELL)).resize((128, 128), Image.LANCZOS)
    prev.save(os.path.join(args.dst, "preview.png"))

    sid = args.id or "".join(c for c in args.name.lower() if c.isalnum() or c == "-") or "skin"
    a0 = anchors.get(0, (64.0, 50.0))
    t = [
        f"# Skin « {args.name} » importé par tools/importer.py depuis des sprites fournis.",
        "# Format standard des skins shiibi (schéma 1) : docs/usine/grille-standard.md",
        "schema = 1", "",
        "[meta]", f'id = "{sid}"', f'name = "{args.name}"', f'license = "{args.license}"', 'version = "0.1.0"', 'preview = "preview.png"', "",
        "[render]", f"density = {DENS}", "",
        "[sheets.body]", 'file = "textures/body.png"', f"cell = [{CELL}, {CELL}]", "",
    ]
    if face_src:
        t += ["[sheets.face]", 'file = "textures/face.png"', "cell = [128, 80]", ""]
    t += ["[sheets.emotes]", 'file = "textures/emotes.png"', "cell = [64, 64]", "",
          "[body]", "feet_y = 124", "left = 36", "right = 94", "top = 16", "alpha_threshold = 32", "",
          "[face]",
          "# visage dessiné sur le corps : pas de calque visage ; ces ancres placent les émotes" if not face_src else "# ancres du visage (à ajuster si le visage tombe mal)",
          f"anchor_default = [{a0[0]}, {a0[1]}]",
          "anchors = { " + ", ".join(f'"{k}" = [{v[0]}, {v[1]}]' for k, v in sorted(anchors.items())) + " }",
          'expressions = ["neutral", "blink", "smile", "surprised", "puffed", "sad", "curious", "sleepy", "happy", "pout"]', "",
          "[emotes]", "offset = [22.0, -30.0]",
          "index = { heart = 0, anger = 1, sweat = 2, alert = 3, question = 4, zzz1 = 5, zzz2 = 6, zzz3 = 7, sparkle = 8, note = 9 }", ""]
    for st, (frames, fps, loop) in states_out.items():
        t += [f"[states.{st}]", f"frames = {frames}", f"fps = {fps}", f"loop = {'true' if loop else 'false'}", ""]
    # caractère du personnage : <sprites>/personality.toml, ou personnages/<id>/personality.toml
    # (le dossier au-dessus des sources). Ses [reactions] remplacent celles par défaut.
    reactions = {
        "sleep": {"face": "blink", "emote": "zzz"}, "grab": {"face": "surprised", "emote": "sweat"},
        "grab_long": {"face": "puffed", "emote": "anger", "after": 3.0}, "happy": {"face": "happy", "emote": "note"},
        "petted": {"face": "happy", "emote": "heart"}, "woken": {"face": "surprised", "emote": "alert"},
    }
    perso = next((c for c in (os.path.join(args.src, "personality.toml"),
                              os.path.join(os.path.dirname(os.path.abspath(args.src)), "personality.toml")) if os.path.exists(c)), None)
    pdata = {}
    if perso:
        import tomllib
        with open(perso, "rb") as f:
            pdata = tomllib.load(f)
        reactions.update(pdata.get("reactions", {}))
    t += ["[reactions]"] + [f"{k} = {toml_value(v)}" for k, v in reactions.items()] + [""]
    if "personality" in pdata:
        t += ["# caractère : " + os.path.relpath(perso, ROOT), "[personality]"]
        t += [f"{k} = {toml_value(v)}" for k, v in pdata["personality"].items()] + [""]
    with open(os.path.join(args.dst, "template.toml"), "w", encoding="utf-8") as f:
        f.write("\n".join(t))

    print(f"skin « {args.name} » écrit dans {args.dst}")
    print("\n".join(report) if report else "  toutes les poses attendues sont présentes")
    subprocess.run([sys.executable, os.path.join(ROOT, "tools", "apercus.py"), args.dst, sid, os.path.join(args.dst, "apercus")], check=False)
    # contrôle final : aucune image coupée par le bord de sa case (voir tools/verifier_skins.py)
    subprocess.run([sys.executable, os.path.join(ROOT, "tools", "verifier_skins.py"), args.dst], check=False)


if __name__ == "__main__":
    main()
