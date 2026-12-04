#!/usr/bin/env python3
"""Assemble le skin Nora (personnage original) à partir des générations des packs 1 et 2.

    python3 tools/assembler_nora.py

1. Prépare les sources par état dans personnages/nora/sources/ :
   pack 2 : attente, marche, joie, saut, saisie, chute, réception, assise, sommeil, caresse ;
   pack 1 : shoot = 5 poses du fusil, throw = 3 poses de la grenade, duck = pose accroupie.
2. Lance tools/importer.py.
3. Construit la planche d'accessoires (cibles, grenade, balle, effets, plus l'image
   d'impact et les lignes de vitesse dessinées ici) et la déclare dans template.toml.
4. Compile les aperçus, dont une planche « scène » qui montre une séquence de tir et
   une explosion telles que le moteur les pose.
"""
import math
import os
import subprocess
import sys
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from importer import cut_out, split_poses  # noqa: E402
from gags import gag_items, impact_silhouette, smear, soot  # noqa: E402

N = os.path.join(ROOT, "personnages", "nora")
GEN = os.path.join(N, "generations")
SRC = os.path.join(N, "sources")
PIECES = os.path.join(N, "pieces")
DST = os.path.join(ROOT, "skins", "nora")
CELL = 256  # 128 pt


def rows_of(img):
    a = img.getchannel("A").point(lambda v: 255 if v > 40 else 0)
    w, h = a.size
    filled = [a.crop((0, y, w, y + 1)).getbbox() is not None for y in range(h)]
    runs, s = [], None
    for y, f in enumerate(filled + [False]):
        if f and s is None:
            s = y
        if not f and s is not None:
            if y - s > 50:
                runs.append((s, y))
            s = None
    return [img.crop((0, y0, w, y1)) for y0, y1 in runs]


def strip(poses, gap=40):
    w = sum(p.width for p in poses) + gap * (len(poses) + 1)
    h = max(p.height for p in poses)
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    x = gap
    for p in poses:
        out.alpha_composite(p, (x, h - p.height))  # pieds alignés en bas
        x += p.width + gap
    return out


def cap_width(p):
    """Largeur de la casquette (haut de la pose) : sert d'étalon d'échelle entre planches."""
    a = p.getchannel("A").point(lambda v: 255 if v > 80 else 0)
    w = 0
    for y in range(int(p.height * 0.02), int(p.height * 0.2)):
        bb = a.crop((0, y, p.width, y + 1)).getbbox()
        if bb:
            w = max(w, bb[2] - bb[0])
    return w


def scaled(poses, k):
    if abs(k - 1) < 0.01:
        return poses
    return [p.resize((round(p.width * k), round(p.height * k)), Image.LANCZOS) for p in poses]


def sheet_rows(name, counts):
    img = cut_out(Image.open(os.path.join(GEN, name)), 40)
    return [split_poses(r, n, 6) for r, n in zip(rows_of(img), counts)]


def sources():
    """Pack 2 (marche, chute, assis/sommeil/caresse) + pack 1 (tir, lancer, à couvert).

    Toutes les poses sont ramenées à la taille de tête de la pose d'attente, mesurée à
    la largeur de la casquette (les planches générées n'ont pas toutes la même échelle).
    """
    os.makedirs(SRC, exist_ok=True)
    walk, calm = sheet_rows("P2-marche.jpg", (7, 6))
    held, ground = sheet_rows("P2-chute.jpg", (6, 5))
    seated, petted = sheet_rows("P2-assise.jpg", (5, 2))
    idle = calm[:3]
    ref = cap_width(idle[0])
    k = lambda poses, i=0: scaled(poses, ref / cap_width(poses[i]))  # noqa: E731
    out = {
        "idle": idle,
        # la 7e image de marche a des bottes floues : 6 images
        "walk": walk[:6],
        "happy": [calm[4], calm[5], calm[4]],
        "jump": [calm[3], ground[4]],
        "grab": held[:4],
        "fall": held[4:6],
        "land": [ground[3], ground[1], ground[2]],
        "ko": [ground[0]],
        "sit": k(seated[:2]),
        "sleep": k(seated[2:5], 0),
        # la main qui caresse fausse la mesure : même échelle que la pose assise
        "petted": scaled(petted, ref / cap_width(seated[0])),
    }
    act = cut_out(Image.open(os.path.join(GEN, "P1-actions.jpg")), 40)
    r0, r1 = rows_of(act)
    gun = k(split_poses(r0, 5, 6))
    nade = k(split_poses(r1, 4, 6))
    out["shoot"] = gun
    out["throw"] = nade[:3]
    out["duck"] = nade[3:4]
    for st, poses in out.items():
        strip(poses).save(os.path.join(SRC, st + ".png"))
    print("sources :", ", ".join(f"{st} {len(p)}" for st, p in out.items()))


def fit(img, max_w, max_h):
    k = min(max_w / img.width, max_h / img.height)
    return img.resize((max(1, round(img.width * k)), max(1, round(img.height * k))), Image.LANCZOS)


def burst(size, rays, inner, fill, line, seed):
    """Rayons d'impact : étoile irrégulière, contour épais (dessinée à 4x puis réduite)."""
    k = 4
    S = size * k
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    c = S / 2
    pts = []
    for i in range(rays * 2):
        a = i * math.pi / rays + (seed * 0.37)
        r = (c * (0.96 if (i + seed) % 3 else 0.78)) if i % 2 == 0 else c * inner
        pts.append((c + math.cos(a) * r, c + math.sin(a) * r))
    d.polygon(pts, fill=fill, outline=line)
    d.line(pts + [pts[0]], fill=line, width=7 * k // 2, joint="curve")
    return im.resize((size, size), Image.LANCZOS)


def speed_lines(w, h, n, seed):
    k = 4
    im = Image.new("RGBA", (w * k, h * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for i in range(n):
        y = (i + 0.5) * h * k / n + ((i * 37 + seed * 11) % 9 - 4) * k
        x0 = ((i * 53 + seed * 29) % 40) * k
        x1 = w * k - ((i * 31 + seed * 17) % 25) * k
        th = (2 + (i + seed) % 3) * k
        d.line([(x0, y), (x1, y)], fill=(255, 255, 255, 235), width=th + 3 * k)
        d.line([(x0, y), (x1, y)], fill=(40, 30, 50, 255), width=th)
    return im.resize((w, h), Image.LANCZOS)


def props():
    acc = os.path.join(PIECES, "accessoires")
    fx = os.path.join(PIECES, "effets")
    o = lambda d, n: Image.open(os.path.join(d, n + ".png")).convert("RGBA")  # noqa: E731
    items = []
    # taille max (px, densité 2) : la cible fait 62 pt de haut, comme dans world.rs
    for n in ("cible", "cible_trouee", "cible_cassee"):
        items.append((n, fit(o(acc, n), 120, 124)))
    items.append(("grenade", fit(o(acc, "grenade"), 26, 30)))
    items.append(("balle", fit(o(fx, "balle"), 70, 24)))
    for n, w in (("flash1", 50), ("flash2", 90), ("flash3", 76)):
        items.append((n, fit(o(fx, n), w, 70)))
    items.append(("etincelle", fit(o(fx, "etincelle"), 80, 80)))
    items.append(("etincelle2", fit(o(fx, "etincelle2"), 60, 60)))
    items.append(("eclats", fit(o(fx, "eclats"), 140, 140)))
    items.append(("flamme", fit(o(fx, "flamme"), 120, 140)))
    items.append(("boom", fit(o(fx, "boom"), 240, 240)))
    items.append(("fumee1", fit(o(fx, "fumee1"), 250, 250)))
    items.append(("fumee2", fit(o(fx, "fumee2"), 220, 220)))
    items.append(("volute", fit(o(fx, "volute"), 120, 120)))
    for n, w in (("poussiere1", 70), ("poussiere2", 110), ("poussiere3", 90)):
        items.append((n, fit(o(fx, n), w, w)))
    # image d'impact : deux images très brèves, contraste inversé (noir puis blanc)
    items.append(("impact1", burst(CELL, 14, 0.42, (24, 18, 30, 255), (255, 255, 255, 255), 1)))
    items.append(("impact2", burst(CELL, 11, 0.5, (255, 250, 235, 255), (24, 18, 30, 255), 2)))
    items.append(("vitesse1", speed_lines(CELL, 64, 7, 1)))
    items.append(("vitesse2", speed_lines(CELL, 64, 6, 2)))
    # gags de comédie d'anime (tools/gags.py) : silhouettes et suie viennent du corps
    body = Image.open(os.path.join(DST, "textures", "body.png")).convert("RGBA")
    items += [(n, im) for n, im in gag_items(body_cell(body, 0), body_cell(body, 66), body_cell(body, 74))
              if n not in ("impact_tir", "impact_lancer", "suie")]
    cols = 8
    rows = (len(items) + cols - 1) // cols
    sheet = Image.new("RGBA", (CELL * cols, CELL * rows), (0, 0, 0, 0))
    index = {}
    for i, (n, im) in enumerate(items):
        x, y = (i % cols) * CELL, (i // cols) * CELL
        sheet.alpha_composite(im, (x + (CELL - im.width) // 2, y + (CELL - im.height) // 2))
        index[n] = i
    sheet.save(os.path.join(DST, "textures", "props.png"), optimize=True)
    return index


def body_cell(body, i):
    return body.crop(((i % 8) * CELL, (i // 8) * CELL, (i % 8 + 1) * CELL, (i // 8 + 1) * CELL))


def gag_cells():
    """Cases de gag du corps : 77 = noircie de suie, 78-79 = silhouettes d'impact (tir, lancer),
    14 = smear du lancer (traînée du bras entre 73 et 74)."""
    path = os.path.join(DST, "textures", "body.png")
    body = Image.open(path).convert("RGBA")
    for i, im in ((77, soot(body_cell(body, 0))), (78, impact_silhouette(body_cell(body, 66))),
                  (79, impact_silhouette(body_cell(body, 74))), (14, smear(body_cell(body, 73), body_cell(body, 74)))):
        body.paste(im, ((i % 8) * CELL, (i // 8) * CELL))
    body.save(path, optimize=True)


def muzzle_and_hand():
    """Bout du canon (image de tir 66) et main qui lâche la grenade (image 74), en points."""
    body = Image.open(os.path.join(DST, "textures", "body.png")).convert("RGBA")

    def cell(i):
        return body.crop(((i % 8) * CELL, (i // 8) * CELL, (i % 8 + 1) * CELL, (i // 8 + 1) * CELL))

    a = cell(66).getchannel("A").point(lambda v: 255 if v > 80 else 0)
    bb = a.getbbox()
    # le canon : pixel opaque le plus à droite dans la moitié haute du personnage
    top = a.crop((0, bb[1], CELL, bb[1] + (bb[3] - bb[1]) // 2))
    tb = top.getbbox()
    xs = tb[2] - 1
    col = [y for y in range(top.height) if top.getpixel((xs, y))]
    muzzle = (round(xs / 2, 1), round((bb[1] + sum(col) / len(col)) / 2, 1))
    h = cell(73).getchannel("A").point(lambda v: 255 if v > 80 else 0)
    hb = h.getbbox()
    hand = (round(hb[2] / 2 - 6, 1), round((hb[1] + 30) / 2, 1))
    return muzzle, hand


def main():
    sources()
    subprocess.run([sys.executable, os.path.join(ROOT, "tools", "importer.py"), SRC, DST, "--name", "Nora", "--id", "nora",
                    "--license", "personnage original shiibi"], check=True)
    gag_cells()
    index = props()
    muzzle, hand = muzzle_and_hand()
    t = os.path.join(DST, "template.toml")
    with open(t, encoding="utf-8") as f:
        text = f.read()
    text = text.replace('[sheets.emotes]', '[sheets.props]\nfile = "textures/props.png"\ncell = [256, 256]\n\n[sheets.emotes]', 1)
    text += "\n[actions]\n# bout du canon (image de tir) et main de lancer, en points, personnage tourné vers la droite\n"
    text += f"muzzle = [{muzzle[0]}, {muzzle[1]}]\nhand = [{hand[0]}, {hand[1]}]\n"
    text += "# images d'impact (silhouettes) au départ du coup : [tir, lancer]\nimpact = [78, 79]\n\n"
    text += "[states.soot]\nframes = [77]\nfps = 1\nloop = true\n\n[props]\n"
    # lancer : armé, élan, smear (l'objet part), suivi ; un peu plus rapide
    text = text.replace("[states.throw]\nframes = [72, 73, 74]\nfps = 8", "[states.throw]\nframes = [72, 73, 14, 74]\nfps = 10")
    text += "index = { " + ", ".join(f'{k} = {v}' for k, v in index.items()) + " }\n"
    text += '\n[reactions.duck]\nface = "surprised"\nemote = "sweat"\n'
    with open(t, "w", encoding="utf-8") as f:
        f.write(text)
    print("canon", muzzle, "main", hand, "accessoires", len(index))


if __name__ == "__main__":
    main()
