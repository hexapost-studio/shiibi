#!/usr/bin/env python3
"""Génère le personnage placeholder original « Mochi » (skin par défaut).

Proportions chibi niveau 2,5 (tête ≈ 45-50 % de la hauteur, membres moignons),
contour sombre épais, aplats : règles tirées des planches de référence du projet.

Sortie : skins/default/textures/body.png
  grille 8 x 8, cellule 256 x 256 px (densité 2 : affichée en 128 x 128 points),
  personnage regardant à droite, pieds à y = 248.
Indices utilisés (cf. template.toml) :
  0-2 idle · 8-13 walk · 24 sit · 32-34 grab · 40-41 fall · 42-44 land · 48-49 sleep

Usage : python3 tools/gen_placeholder.py
"""
import math
import os
from PIL import Image, ImageDraw

CELL = 256          # taille finale d'une cellule
SS = 4              # sur-échantillonnage pour l'anticrénelage
COLS = ROWS = 8
U = CELL * SS / 128  # 1 unité de dessin = 1 point affiché (base 128)

OUTLINE = (43, 34, 51, 255)
SKIN = (255, 227, 208, 255)
HAIR = (58, 143, 138, 255)
HAIR_DARK = (40, 104, 101, 255)
HOOD = (243, 198, 74, 255)
HOOD_DARK = (214, 163, 52, 255)
LEGS = (91, 74, 107, 255)
BLUSH = (255, 159, 160, 255)
WHITE = (255, 255, 255, 255)
OW = int(2 * U)      # épaisseur du contour : 2 points


def s(v):
    return v * U


def ellipse(d, cx, cy, rx, ry, fill):
    d.ellipse([s(cx - rx), s(cy - ry), s(cx + rx), s(cy + ry)], fill=fill, outline=OUTLINE, width=OW)


def rrect(d, x0, y0, x1, y1, r, fill):
    d.rounded_rectangle([s(x0), s(y0), s(x1), s(y1)], radius=s(r), fill=fill, outline=OUTLINE, width=OW)


def draw_char(d, p):
    """p : dictionnaire de pose. Coordonnées en points, cellule 128 x 128, pieds à y=124."""
    bob = p.get("bob", 0.0)
    sq = p.get("squash", 1.0)           # < 1 : écrasé à l'atterrissage
    sit = p.get("sit", False)
    base = 124.0
    # hauteur des parties, écrasées autour des pieds
    def Y(y):
        return base - (base - y) * sq + bob

    cx = 64.0 + p.get("dx", 0.0)

    # --- jambes ---
    if sit:
        rrect(d, cx - 4, 110, cx + 24, 123, 6, LEGS)             # jambes tendues devant, au sol
        ellipse(d, cx + 24, 116.5, 5, 7, OUTLINE)
    else:
        for side, (ldx, lift) in (("l", p.get("leg_l", (0, 0))), ("r", p.get("leg_r", (0, 0)))):
            lx = cx + (-9 if side == "l" else 9) + ldx
            ly0, ly1 = Y(104), Y(121) - lift
            rrect(d, lx - 6, ly0, lx + 6, ly1, 5, LEGS)
            ellipse(d, lx + 2, ly1, 8, 4.5, OUTLINE)                # chaussure

    # --- capuche (derrière la tête) ---
    ellipse(d, cx - 2, Y(50), 33, 31 * sq, HOOD_DARK)

    # --- torse (sweat à capuche) ---
    rrect(d, cx - 20, Y(72), cx + 20, Y(108), 12, HOOD)
    d.line([s(cx), s(Y(80)), s(cx), s(Y(104))], fill=HOOD_DARK, width=int(U * 1.5))

    # --- bras ---
    arms = p.get("arms", "down")
    for side in (-1, 1):
        ax = cx + side * 20
        if arms == "down":
            sw = p.get("swing", 0.0) * side
            rrect(d, ax - 6 + sw * 0.5, Y(76), ax + 6 + sw * 0.5, Y(98), 6, HOOD)
            ellipse(d, ax + sw * 0.5, Y(99), 5, 5, SKIN)
        elif arms == "up":
            rrect(d, ax - 6 + side * 4, Y(52), ax + 6 + side * 4, Y(80), 6, HOOD)
            ellipse(d, ax + side * 4, Y(50), 5, 5, SKIN)
        elif arms == "side":
            x0, x1 = (ax, ax + side * 18)
            rrect(d, min(x0, x1), Y(74), max(x0, x1), Y(85), 5, HOOD)
            ellipse(d, x1 + side * 2, Y(80), 5, 5, SKIN)

    # --- tête ---
    hx, hy = cx + 2, Y(46)
    ry = 27 * (0.92 + 0.08 * sq)
    ellipse(d, hx, hy, 29, ry, SKIN)
    # cheveux : calotte + mèches
    d.chord([s(hx - 30), s(hy - ry - 2), s(hx + 30), s(hy + ry * 0.55)], 180, 360,
            fill=HAIR, outline=OUTLINE, width=OW)
    for fx in (-18, -6, 6, 18):
        d.polygon([(s(hx + fx - 7), s(hy - 6)), (s(hx + fx + 7), s(hy - 6)), (s(hx + fx + 1), s(hy + 4))],
                  fill=HAIR)
    d.pieslice([s(hx - 34), s(hy - 10), s(hx - 20), s(hy + 22)], 90, 270, fill=HAIR, outline=OUTLINE, width=OW)
    # épi (antenne), signature chibi
    d.arc([s(hx - 2), s(hy - ry - 14), s(hx + 14), s(hy - ry + 2)], 180, 330, fill=OUTLINE, width=OW)

    # --- visage (regarde à droite : décalé de +4) ---
    fx, fy = hx + 5, hy + 6
    eyes = p.get("eyes", "open")
    for ex in (fx - 11, fx + 11):
        if eyes == "open":
            ellipse(d, ex, fy, 5, 7, OUTLINE)
            d.ellipse([s(ex - 1), s(fy - 5), s(ex + 2.5), s(fy - 1.5)], fill=WHITE)
        elif eyes == "wide":
            ellipse(d, ex, fy, 6, 8, WHITE)
            d.ellipse([s(ex - 2.5), s(fy - 2.5), s(ex + 2.5), s(fy + 2.5)], fill=OUTLINE)
        elif eyes == "half":
            d.chord([s(ex - 5), s(fy - 4), s(ex + 5), s(fy + 7)], 0, 180, fill=OUTLINE)
        else:  # closed
            d.arc([s(ex - 5), s(fy - 4), s(ex + 5), s(fy + 4)], 20, 160, fill=OUTLINE, width=OW)
    d.ellipse([s(fx - 22), s(fy + 7), s(fx - 14), s(fy + 11)], fill=BLUSH)
    d.ellipse([s(fx + 14), s(fy + 7), s(fx + 22), s(fy + 11)], fill=BLUSH)
    mouth = p.get("mouth", "smile")
    if mouth == "smile":
        d.arc([s(fx - 3), s(fy + 8), s(fx + 3), s(fy + 13)], 20, 160, fill=OUTLINE, width=int(U * 1.5))
    elif mouth == "o":
        ellipse(d, fx, fy + 13, 2.5, 3, (200, 80, 90, 255))
    if p.get("zzz"):
        pass


def render(pose):
    big = Image.new("RGBA", (CELL * SS, CELL * SS), (0, 0, 0, 0))
    draw_char(ImageDraw.Draw(big), pose)
    if pose.get("tilt"):
        big = big.rotate(pose["tilt"], resample=Image.BICUBIC, center=(CELL * SS / 2, CELL * SS * 0.9))
    return big.resize((CELL, CELL), Image.LANCZOS)


def walk_pose(i, n=6):
    ph = i / n * 2 * math.pi
    return {
        "leg_l": (5 * math.sin(ph), max(0.0, 3 * math.cos(ph))),
        "leg_r": (-5 * math.sin(ph), max(0.0, -3 * math.cos(ph))),
        "bob": -1.5 * abs(math.sin(ph)),
        "swing": 4 * math.sin(ph),
    }


POSES = {
    0: {},
    1: {"bob": 0.8, "squash": 0.985},
    2: {"bob": 1.2, "squash": 0.975, "eyes": "half"},
    24: {"sit": True, "bob": 12},
    32: {"arms": "up", "eyes": "wide", "mouth": "o", "leg_l": (-2, 2), "leg_r": (2, 0)},
    33: {"arms": "up", "eyes": "wide", "mouth": "o", "leg_l": (0, 0), "leg_r": (0, 1), "tilt": 4},
    34: {"arms": "up", "eyes": "wide", "mouth": "o", "leg_l": (2, 0), "leg_r": (-2, 2), "tilt": -4},
    40: {"arms": "up", "eyes": "wide", "mouth": "o", "leg_l": (-4, 3), "leg_r": (4, 0)},
    41: {"arms": "up", "eyes": "wide", "mouth": "o", "leg_l": (-3, 0), "leg_r": (3, 3)},
    42: {"squash": 0.78, "eyes": "closed", "arms": "side", "mouth": "o"},
    43: {"squash": 0.92, "eyes": "closed"},
    44: {"squash": 1.03, "bob": -2},
    48: {"sit": True, "bob": 13, "eyes": "closed", "mouth": "none", "tilt": 6},
    49: {"sit": True, "bob": 14, "eyes": "closed", "mouth": "none", "tilt": 8, "squash": 0.98},
}
for k in range(6):
    POSES[8 + k] = walk_pose(k)


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    out = os.path.join(root, "skins", "default", "textures", "body.png")
    sheet = Image.new("RGBA", (CELL * COLS, CELL * ROWS), (0, 0, 0, 0))
    for idx, pose in POSES.items():
        img = render(pose)
        sheet.paste(img, ((idx % COLS) * CELL, (idx // COLS) * CELL))
    sheet.save(out, optimize=True)
    prev = Image.new("RGBA", (CELL, CELL), (0, 0, 0, 0))
    prev.paste(render(POSES[0]))
    prev.resize((128, 128), Image.LANCZOS).save(os.path.join(root, "skins", "default", "preview.png"))
    print("écrit", out)


if __name__ == "__main__":
    main()
