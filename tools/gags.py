#!/usr/bin/env python3
"""Éléments de gag « comédie d'anime » dessinés par programme, réutilisables pour tout
personnage de l'usine (aucune génération payante).

Chaque fonction rend une image RGBA (densité 2), dessinée à 4x puis réduite pour un trait
net. Les gags qui dépendent du personnage (silhouette d'impact, version noircie de suie)
prennent une case du corps en entrée.

    from gags import gag_items
    items = gag_items(body_cell)  # [(nom, image), ...]
"""
import math
import random
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageOps, ImageChops

K = 4
INK = (34, 26, 40, 255)
WHITE = (255, 255, 255, 255)
FONT = "/usr/share/fonts/opentype/inter/Inter-ExtraBold.otf"


def _canvas(w, h):
    im = Image.new("RGBA", (w * K, h * K), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)


def _down(im, w, h):
    return im.resize((w, h), Image.LANCZOS)


def focus_lines(size=256, n=46, seed=3, inner=0.34):
    """Lignes de concentration : traits noirs effilés qui convergent vers le centre."""
    rnd = random.Random(seed)
    im, d = _canvas(size, size)
    c = size * K / 2
    for i in range(n):
        a = i * 2 * math.pi / n + rnd.uniform(-0.05, 0.05)
        r0 = c * (inner + rnd.uniform(0, 0.18))
        r1 = c * 1.45
        wdt = rnd.uniform(0.018, 0.04)
        pts = [(c + math.cos(a) * r0, c + math.sin(a) * r0),
               (c + math.cos(a - wdt) * r1, c + math.sin(a - wdt) * r1),
               (c + math.cos(a + wdt) * r1, c + math.sin(a + wdt) * r1)]
        d.polygon(pts, fill=INK)
    im = _down(im, size, size)
    # fondu circulaire sur le bord : pas de cadre carré visible
    fade = Image.new("L", (size, size), 0)
    h = size / 2
    fade.putdata([max(0, min(255, int((0.98 - math.hypot(x - h, y - h) / h) * 255 / 0.2)))
                  for y in range(size) for x in range(size)])
    im.putalpha(ImageChops.multiply(im.getchannel("A"), fade))
    return im


def sparkles(size=256, n=9, seed=5):
    """Fond « héroïne » : étoiles à 4 branches et petites bulles brillantes."""
    rnd = random.Random(seed)
    im, d = _canvas(size, size)
    S = size * K
    for i in range(n):
        x, y = rnd.uniform(0.1, 0.9) * S, rnd.uniform(0.1, 0.9) * S
        r = rnd.uniform(0.04, 0.09) * S
        col = rnd.choice([(255, 236, 140, 255), (255, 255, 255, 255), (255, 200, 230, 255)])
        pts = []
        for k in range(8):
            a = k * math.pi / 4
            rr = r if k % 2 == 0 else r * 0.22
            pts.append((x + math.cos(a) * rr, y + math.sin(a) * rr))
        d.polygon(pts, fill=col, outline=(200, 150, 60, 255))
    for i in range(n):
        x, y = rnd.uniform(0.05, 0.95) * S, rnd.uniform(0.05, 0.95) * S
        r = rnd.uniform(0.012, 0.025) * S
        d.ellipse([x - r, y - r, x + r, y + r], fill=(255, 255, 255, 220))
    return _down(im, size, size)


def star(d, x, y, r, fill, line, w):
    pts = []
    for k in range(10):
        a = -math.pi / 2 + k * math.pi / 5
        rr = r if k % 2 == 0 else r * 0.45
        pts.append((x + math.cos(a) * rr, y + math.sin(a) * rr))
    d.polygon(pts, fill=fill)
    d.line(pts + [pts[0]], fill=line, width=w, joint="curve")


def dizzy(phase=0, w=128, h=56):
    """Étoiles qui tournent autour de la tête (assommée). phase 0..2 = rotation."""
    im, d = _canvas(w, h)
    cx, cy, rx, ry = w * K / 2, h * K / 2, w * K * 0.4, h * K * 0.3
    d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], outline=(255, 210, 80, 160), width=2 * K)
    for i in range(3):
        a = phase * 2 * math.pi / 9 + i * 2 * math.pi / 3
        x, y = cx + math.cos(a) * rx, cy + math.sin(a) * ry
        s = 1.0 + 0.25 * math.sin(a)  # plus grosse devant
        star(d, x, y, 11 * K * s, (255, 222, 70, 255), INK, int(1.6 * K))
    return _down(im, w, h)


def bubble(scale=1.0, size=64):
    """Bulle de nez du sommeil (gonfle et dégonfle)."""
    im, d = _canvas(size, size)
    r = size * K * 0.42 * scale
    c = size * K / 2
    d.ellipse([c - r, c - r, c + r, c + r], fill=(170, 215, 255, 120), outline=(90, 150, 220, 255), width=int(1.5 * K))
    d.ellipse([c - r * 0.55, c - r * 0.6, c - r * 0.15, c - r * 0.25], fill=(255, 255, 255, 230))
    return _down(im, size, size)


def vein(scale=1.0, size=64):
    """Veine de colère : quatre arcs épais qui se tournent le dos (croix « qui éclate »)."""
    im, d = _canvas(size, size)
    c = size * K / 2
    off = size * K * 0.2 * scale
    r = size * K * 0.2 * scale
    w = int(5 * K * scale)
    for sx, sy, a0 in ((1, 1, 180), (-1, 1, 270), (-1, -1, 0), (1, -1, 90)):
        ox, oy = c + sx * off, c + sy * off
        box = [ox - r, oy - r, ox + r, oy + r]
        d.arc(box, a0, a0 + 90, fill=(120, 8, 18, 255), width=w + int(2.5 * K))
        d.arc(box, a0, a0 + 90, fill=(240, 45, 55, 255), width=w)
    return _down(im, size, size)


def steam(seed=0, size=64):
    """Bouffée de vapeur (colère) : trois boules blanches cernées."""
    rnd = random.Random(seed)
    im, d = _canvas(size, size)
    S = size * K
    for i in range(3):
        x = S * (0.3 + 0.2 * i) + rnd.uniform(-4, 4) * K
        y = S * (0.65 - 0.17 * i)
        r = S * (0.2 - 0.03 * i)
        d.ellipse([x - r, y - r, x + r, y + r], fill=(250, 250, 250, 240), outline=(120, 120, 135, 255), width=int(1.5 * K))
    return _down(im, size, size)


def big_drop(size=80):
    """Grosse goutte de gêne (sur la tempe)."""
    im, d = _canvas(size, size)
    S = size * K
    pts = []
    for i in range(41):
        t = i / 40 * 2 * math.pi
        # goutte : cercle étiré vers le haut en pointe
        x = math.sin(t) * (0.5 - 0.5 * math.cos(t) * 0.0)
        y = -math.cos(t)
        k = (1 - y) / 2  # 0 en haut, 1 en bas
        pts.append((S / 2 + x * S * 0.42 * (k ** 0.7 + 0.02), S * 0.08 + (y + 1) / 2 * S * 0.84))
    d.polygon(pts, fill=(160, 210, 255, 235))
    d.line(pts + [pts[0]], fill=(60, 120, 200, 255), width=int(2 * K))
    d.ellipse([S * 0.5, S * 0.55, S * 0.6, S * 0.72], fill=WHITE)
    return _down(im, size, size)


def shock(size=128):
    """Traits de choc autour de la tête (« !! » sans texte)."""
    im, d = _canvas(size, size)
    c = size * K / 2
    for i in range(7):
        a = -math.pi * 0.95 + i * math.pi * 0.9 / 6
        r0, r1 = c * 0.62, c * 0.95
        d.line([(c + math.cos(a) * r0, c + math.sin(a) * r0), (c + math.cos(a) * r1, c + math.sin(a) * r1)],
               fill=INK, width=int(3 * K))
    return _down(im, size, size)


def gloom(size=128, seed=2):
    """Déprime : rideau de traits violets verticaux et petit nuage sombre."""
    rnd = random.Random(seed)
    im, d = _canvas(size, size)
    S = size * K
    for i in range(14):
        x = S * (0.08 + 0.84 * i / 13)
        y1 = S * rnd.uniform(0.45, 0.85)
        d.line([(x, S * 0.18), (x, y1)], fill=(90, 60, 130, 170), width=int(2 * K))
    for x, y, r in ((0.35, 0.16, 0.12), (0.5, 0.12, 0.14), (0.65, 0.17, 0.11)):
        d.ellipse([S * (x - r), S * (y - r * 0.8), S * (x + r), S * (y + r * 0.8)], fill=(70, 60, 90, 230))
    return _down(im, size, size)


def soul(size=96):
    """Âme qui s'échappe (petit fantôme blanc aux yeux en trait)."""
    im, d = _canvas(size, size)
    S = size * K
    d.ellipse([S * 0.28, S * 0.1, S * 0.72, S * 0.55], fill=(250, 250, 255, 235), outline=(140, 150, 190, 255), width=int(1.5 * K))
    tail = [(S * 0.28, S * 0.36), (S * 0.72, S * 0.36), (S * 0.6, S * 0.7), (S * 0.5, S * 0.92), (S * 0.42, S * 0.7)]
    d.polygon(tail, fill=(250, 250, 255, 235))
    d.line([(S * 0.38, S * 0.3), (S * 0.46, S * 0.3)], fill=INK, width=int(1.6 * K))
    d.line([(S * 0.54, S * 0.3), (S * 0.62, S * 0.3)], fill=INK, width=int(1.6 * K))
    return _down(im, size, size)


def sfx(text, size=(220, 110), fill=(255, 226, 60, 255), angle=-8):
    """Onomatopée de manga : lettres grasses, contour noir épais, inclinées."""
    w, h = size
    im = Image.new("RGBA", (w * K, h * K), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    fs = int(h * K * 0.62)
    font = ImageFont.truetype(FONT, fs)
    while d.textlength(text, font=font) > w * K * 0.86 and fs > 10:
        fs -= 4
        font = ImageFont.truetype(FONT, fs)
    tw = d.textlength(text, font=font)
    x, y = (w * K - tw) / 2, h * K * 0.12
    d.text((x, y), text, font=font, fill=fill, stroke_width=int(4.5 * K), stroke_fill=INK)
    im = im.rotate(angle, resample=Image.BICUBIC)
    return _down(im, w, h)


def impact_silhouette(cell):
    """Image d'impact : le personnage en aplat noir cerné de blanc (2 images très brèves)."""
    a = cell.getchannel("A").point(lambda v: 255 if v > 60 else 0)
    big = a.filter(ImageFilter.MaxFilter(9))
    out = Image.new("RGBA", cell.size, (0, 0, 0, 0))
    out.paste(Image.new("RGBA", cell.size, WHITE), (0, 0), big)
    out.paste(Image.new("RGBA", cell.size, (16, 10, 22, 255)), (0, 0), a)
    return out


def soot(cell, seed=4):
    """Version « explosée » : suie sur tout le corps, yeux blancs, fumée qui s'échappe."""
    rnd = random.Random(seed)
    r, g, b, a = cell.split()
    rgb = Image.merge("RGB", (r, g, b))
    dark = ImageOps.colorize(ImageOps.grayscale(rgb), (8, 6, 8), (95, 85, 80))
    mix = Image.blend(rgb, dark, 0.9)
    out = Image.merge("RGBA", (*mix.split(), a))
    # taches de suie plus claires (effet « charbon »)
    d = ImageDraw.Draw(out)
    bb = a.getbbox()
    if bb:
        for _ in range(10):
            x = rnd.uniform(bb[0], bb[2])
            y = rnd.uniform(bb[1] + (bb[3] - bb[1]) * 0.45, bb[3])
            if a.getpixel((int(min(x, a.width - 1)), int(min(y, a.height - 1)))) > 128:
                rr = rnd.uniform(2, 4)
                d.ellipse([x - rr, y - rr, x + rr, y + rr], fill=(60, 55, 55, 255))
    return out


def gag_items(idle_cell, shoot_cell, throw_cell):
    """Toutes les pièces de gag destinées à la planche d'accessoires."""
    it = [
        ("concentration", focus_lines()),
        ("concentration2", focus_lines(seed=9, n=40, inner=0.4)),
        ("paillettes", sparkles()),
        ("paillettes2", sparkles(seed=8)),
        ("tete_tourne1", dizzy(0)), ("tete_tourne2", dizzy(1)), ("tete_tourne3", dizzy(2)),
        ("bulle1", bubble(0.45)), ("bulle2", bubble(0.75)), ("bulle3", bubble(1.0)),
        ("veine1", vein(0.8)), ("veine2", vein(1.0)),
        ("vapeur1", steam(0)), ("vapeur2", steam(1)),
        ("goutte_geante", big_drop()),
        ("choc", shock()),
        ("deprime", gloom()),
        ("ame", soul()),
        ("sfx_pan", sfx("PAN !")),
        ("sfx_boum", sfx("BOUM !", fill=(255, 140, 40, 255), angle=6)),
        ("sfx_paf", sfx("PAF !", fill=(255, 255, 255, 255), angle=-12)),
        ("sfx_hop", sfx("HOP !", fill=(140, 230, 255, 255), angle=8)),
        ("sfx_tadam", sfx("TA-DAM !", fill=(255, 210, 230, 255), angle=-5)),
        ("sfx_grr", sfx("GRRR", fill=(255, 90, 80, 255), angle=4)),
        ("impact_tir", impact_silhouette(shoot_cell)),
        ("impact_lancer", impact_silhouette(throw_cell)),
        ("suie", soot(idle_cell)),
    ]
    return it


def smear(a, b, steps=5, spread=1.3):
    """Image « smear » entre deux poses (technique d'animation) : la partie qui bouge est
    répétée en traînée de copies de plus en plus transparentes, de la pose a vers la pose b.

    Renvoie une case de même taille que les poses (corps de b + traînée)."""
    am = a.getchannel("A").point(lambda v: 255 if v > 60 else 0)
    bm = b.getchannel("A").point(lambda v: 255 if v > 60 else 0)
    moving = ImageChops.subtract(bm, am).filter(ImageFilter.MaxFilter(5))
    bb_a = am.getbbox()
    # seulement le bras qui part : moitié haute du corps, côté avant (à droite)
    keep = Image.new("L", b.size, 0)
    cx0 = (bb_a[0] + bb_a[2]) // 2
    ImageDraw.Draw(keep).rectangle([cx0 + 10, bb_a[1] + (bb_a[3] - bb_a[1]) // 4, b.width, bb_a[1] + (bb_a[3] - bb_a[1]) * 3 // 5], fill=255)
    moving = ImageChops.multiply(moving, keep)
    part = Image.new("RGBA", b.size, (0, 0, 0, 0))
    part.paste(b, (0, 0), moving)
    bb_m = moving.getbbox()
    out = Image.new("RGBA", b.size, (0, 0, 0, 0))
    if not bb_m:
        return b.copy()
    # direction : du centre du corps vers la partie qui bouge (le bras part vers l'avant)
    cx = (bb_a[0] + bb_a[2]) / 2
    mx = (bb_m[0] + bb_m[2]) / 2
    dirx = -1 if mx > cx else 1
    w = (bb_m[2] - bb_m[0]) * 0.8 * spread
    for k in range(steps, 0, -1):
        off = int(dirx * w * k / steps)
        ghost = part.copy()
        al = ghost.getchannel("A").point(lambda v, k=k: int(v * (0.8 - 0.13 * k)))
        ghost.putalpha(al)
        out.alpha_composite(ghost, (off, 0))
    out.alpha_composite(b)
    return out
