#!/usr/bin/env python3
"""Assemble le skin Nora (personnage original) à partir des générations des packs 1 et 2.

    python3 tools/assembler_nora.py

1. Prépare les sources par état dans personnages/nora/sources/ :
   pack 2 : attente, marche, joie, saut, saisie, chute, réception, assise, sommeil, caresse ;
   pack 1 : shoot = 5 poses du fusil, throw = 3 poses de la grenade, duck = pose accroupie ;
   pack 3 (intervalles d'animateur) : appel et envol du saut, recul du tir, élan du lancer,
   KO « crêpe », et les poses de gag (salut, sursaut, colère) posées en cases 3 à 5.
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
    p3 = pack3()
    if p3:
        kk = lambda poses, f=1.0: scaled(poses, f * ref / cap_width(poses[0]))  # noqa: E731
        # saut : appel accroupi puis envol étiré (au lieu de debout puis en l'air)
        out["jump"] = kk([p3["appel"]]) + kk([p3["envol"]])
        # tir : le recul s'intercale après l'image du coup (le coup part toujours à l'image 3)
        out["shoot"] = gun[:3] + kk([p3["recul"]]) + gun[3:]
        # lancer : fente d'élan à la place de la pose debout grenade en main
        out["throw"] = kk([p3["elan"]]) + nade[1:3]
        # KO : à plat ventre, la casquette sur le nez
        out["ko"] = scaled([p3["crepe"]], ref / cap_width(p3["salut"]))
    for st, poses in out.items():
        strip(poses).save(os.path.join(SRC, st + ".png"))
    print("sources :", ", ".join(f"{st} {len(p)}" for st, p in out.items()))


# poses de gag du pack 3, posées hors des états : case du corps
GAG_CELLS = {"victory": 3, "startled": 4, "sulk": 5}


def par_composantes(img, n, k=4, dil=2):
    """Sépare n poses qui ne se touchent pas mais se chevauchent en colonnes (crêpe sous une
    botte, canon qui dépasse) : taches connexes du masque (réduit k fois, dilaté de `dil`) ;
    les n plus grandes sont les poses, chaque miette rejoint la pose la plus proche."""
    import numpy as np
    from collections import deque
    a = np.asarray(img.getchannel("A")) > 40
    h, w = a.shape
    m = np.asarray(img.getchannel("A").resize((w // k, h // k), Image.BOX)) > 10
    for _ in range(dil):
        d = m.copy()
        d[1:] |= m[:-1]; d[:-1] |= m[1:]; d[:, 1:] |= m[:, :-1]; d[:, :-1] |= m[:, 1:]  # noqa: E702
        m = d
    lab = np.zeros(m.shape, np.int32)
    sizes, nl = [0], 0
    for y0, x0 in zip(*np.nonzero(m)):
        if lab[y0, x0]:
            continue
        nl += 1
        lab[y0, x0] = nl
        q, c = deque([(y0, x0)]), 0
        while q:
            y, x = q.popleft()
            c += 1
            for yy, xx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= yy < m.shape[0] and 0 <= xx < m.shape[1] and m[yy, xx] and not lab[yy, xx]:
                    lab[yy, xx] = nl
                    q.append((yy, xx))
        sizes.append(c)
    big = sorted(range(1, nl + 1), key=lambda i: -sizes[i])[:n]
    ys, xs = {}, {}
    for i in range(1, nl + 1):
        yy, xx = np.nonzero(lab == i)
        ys[i], xs[i] = yy, xx
    owner = {i: i for i in big}
    for i in range(1, nl + 1):
        if i in owner:
            continue
        cy, cx = ys[i].mean(), xs[i].mean()
        owner[i] = min(big, key=lambda b: ((ys[b] - cy) ** 2 + (xs[b] - cx) ** 2).min())
    full = np.kron(lab, np.ones((k, k), np.int32))
    full = np.pad(full, ((0, h - full.shape[0]), (0, w - full.shape[1])))
    rgba = np.asarray(img).copy()
    poses = []
    for b in sorted(big, key=lambda b: xs[b].min()):
        mine = np.isin(full, [i for i, o in owner.items() if o == b])
        im = rgba.copy()
        im[~mine, 3] = 0
        pim = Image.fromarray(im)
        poses.append(pim.crop(pim.getchannel("A").point(lambda v: 255 if v > 40 else 0).getbbox()))
    return poses


def pack3():
    """Pack 3 : P3-intervalles (appel, envol, recul, élan, surprise) et P3-gags (salut, crêpe,
    colère, choc, pas de loup). Les gros plans (P3-gros-plans) sont rangés dans pieces/gros-plans."""
    gi = os.path.join(GEN, "P3-intervalles.jpg")
    gg = os.path.join(GEN, "P3-gags.jpg")
    if not (os.path.exists(gi) and os.path.exists(gg)):
        return None
    from assembler_bureau import sans_traits  # import tardif : assembler_bureau importe ce module
    # le générateur a tracé une ligne de sol sous les intervalles : effacée
    inter = par_composantes(cut_out(sans_traits(Image.open(gi)), 40), 5, k=2, dil=0)
    gags = par_composantes(cut_out(Image.open(gg), 40), 5)
    p = dict(zip(("appel", "envol", "recul", "elan", "surprise"), inter))
    p.update(zip(("salut", "crepe", "colere", "choc", "pas_de_loup"), gags))
    out = os.path.join(PIECES, "pack3")
    os.makedirs(out, exist_ok=True)
    for n, im in p.items():
        im.save(os.path.join(out, n + ".png"))
    gp = os.path.join(GEN, "P3-gros-plans.jpg")
    if os.path.exists(gp):
        faces = cut_out(Image.open(gp), 40)
        d = os.path.join(PIECES, "gros-plans")
        os.makedirs(d, exist_ok=True)
        noms = ("fier", "panique", "suie", "rage", "larmes", "etoiles")
        for n, im in zip(noms, [f for r in rows_of(faces) for f in split_poses(r, 3, 6)]):
            im.save(os.path.join(d, n + ".png"))
    return p


def gag_poses():
    """Cases 3 à 5 : salut (victoire), choc cheveux dressés (sursaut), colère (on range ses cibles).
    Renvoie les ancres des émotes de ces cases."""
    from importer import HEIGHT, place, DENS
    p3 = pack3()
    if not p3:
        return {}
    idle = split_poses(Image.open(os.path.join(SRC, "idle.png")), 3, 6)[0]
    scale = HEIGHT / idle.height
    ref = cap_width(idle)
    path = os.path.join(DST, "textures", "body.png")
    body = Image.open(path).convert("RGBA")
    anchors = {}
    # le choc a les cheveux dressés : l'étalon est la largeur du corps, pas la tête
    k = {"victory": ref / cap_width(p3["salut"]), "startled": ref / cap_width(p3["salut"]),
         "sulk": ref / cap_width(p3["colere"])}
    for key, name in (("victory", "salut"), ("startled", "choc"), ("sulk", "colere")):
        i = GAG_CELLS[key]
        cell, _, (x, y, w, h) = place(p3[name], scale * k[key], False, False)
        body.paste(cell, ((i % 8) * CELL, (i // 8) * CELL))
        anchors[i] = (round((x + w / 2) / DENS, 1), round((y + h * 0.3) / DENS, 1))
    body.save(path, optimize=True)
    return anchors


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
    anchors = gag_poses()
    index = props()
    muzzle, hand = muzzle_and_hand()
    t = os.path.join(DST, "template.toml")
    with open(t, encoding="utf-8") as f:
        text = f.read()
    text = text.replace('[sheets.emotes]', '[sheets.props]\nfile = "textures/props.png"\ncell = [256, 256]\n\n[sheets.emotes]', 1)
    text += "\n[actions]\n# bout du canon (image de tir) et main de lancer, en points, personnage tourné vers la droite\n"
    text += f"muzzle = [{muzzle[0]}, {muzzle[1]}]\nhand = [{hand[0]}, {hand[1]}]\n"
    text += "# images d'impact (silhouettes) au départ du coup : [tir, lancer]\nimpact = [78, 79]\n"
    if anchors:
        text += "# poses de gag (pack 3) : salut, sursaut, colère\n"
        text += "poses = { " + ", ".join(f"{k} = {v}" for k, v in GAG_CELLS.items()) + " }\n"
        extra = ", ".join(f'"{i}" = [{a[0]}, {a[1]}]' for i, a in sorted(anchors.items()))
        text = text.replace(" }\nexpressions", ", " + extra + " }\nexpressions", 1)
    text += "\n"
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
