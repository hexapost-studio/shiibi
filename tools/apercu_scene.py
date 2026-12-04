#!/usr/bin/env python3
"""Planche « scène » d'un skin à actions : séquence de tir puis de grenade, posée comme
le moteur le fait (mascotte, cible, projectiles, effets, image d'impact, tremblement).
Le panneau « invert » reste possible pour un rendu d'essai, le moteur ne l'utilise pas.

    python3 tools/apercu_scene.py skins/nora apercus/nora-scene.png
"""
import os
import sys
import tomllib
from PIL import Image, ImageDraw, ImageFont

d = sys.argv[1]
out = sys.argv[2]
t = tomllib.load(open(os.path.join(d, "template.toml"), "rb"))
body = Image.open(os.path.join(d, "textures", "body.png")).convert("RGBA")
props = Image.open(os.path.join(d, "textures", "props.png")).convert("RGBA")
idx = t["props"]["index"]
C = 256


def cell(img, i):
    c = img.width // C
    return img.crop(((i % c) * C, (i // c) * C, (i % c + 1) * C, (i // c + 1) * C))


def prop(name, flip=False):
    im = cell(props, idx[name])
    return im.transpose(Image.FLIP_LEFT_RIGHT) if flip else im


W, H, GROUND = 1100, 330, 300  # px (densité 2)
font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 22)
bold = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 26)


def panel(label, pose, items, shake=(0, 0), invert=False):
    p = Image.new("RGBA", (W, H), (232, 236, 242, 255))
    dr = ImageDraw.Draw(p)
    dr.line([(0, GROUND), (W, GROUND)], fill=(150, 160, 175, 255), width=3)
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    layer.alpha_composite(cell(body, pose), (80, GROUND - 248))
    for name, cx, cy, *fl in items:
        im = prop(name, bool(fl and fl[0]))
        layer.alpha_composite(im, (int(cx - C / 2), int(cy - C / 2)))
    p.alpha_composite(layer, shake)
    if invert:
        # image d'impact : une image en contraste inversé, très brève dans le moteur
        r, g, b, a = p.split()
        from PIL import ImageOps
        p = Image.merge("RGBA", (*ImageOps.invert(Image.merge("RGB", (r, g, b))).split(), a))
    dr = ImageDraw.Draw(p)
    dr.rectangle([0, 0, W - 1, H - 1], outline=(120, 130, 150, 255), width=2)
    dr.text((14, 10), label, fill=(40, 30, 50, 255) if not invert else (230, 230, 230, 255), font=font)
    return p


mz = t["actions"]["muzzle"]
mx, my = 80 + mz[0] * 2, GROUND - 248 + mz[1] * 2
TX = 820
TY = GROUND - 62  # centre de la cible (124 px de haut)
panels = [
    ("1. Elle épaule (clic sur Nora quand une cible est posée)", 64, [("cible", TX, TY)]),
    ("2. Le coup part : éclair de bouche + lignes de vitesse", 66, [("cible", TX, TY), ("flash2", mx + 28, my), ("vitesse1", mx + 140, my), ("balle", mx + 330, my)]),
    ("3. Touché : étincelle, la cible se troue", 67, [("cible_trouee", TX, TY), ("etincelle", TX, my + 10)]),
    ("4. 3e coup : image d'impact, éclats, la cible casse (petit tremblement)", 68, [("cible_cassee", TX, TY), ("impact1", TX, TY - 10), ("eclats", TX, TY)], (4, -2)),
    ("5. Grenade : dégoupille, lance (vol en arc)", 74, [("cible", TX, TY), ("grenade", 470, 120), ("grenade", 620, 150), ("poussiere1", 760, GROUND - 16)]),
    ("6. Explosion : image d'impact (rayons noirs puis blancs, 2 images brèves)", 75, [("cible", TX, TY), ("impact1", 760, GROUND - 68)], (3, 2)),
    ("7. Boule de feu, la cible vole en éclats, l'écran tremble, Nora se protège", 75, [("boom", 760, GROUND - 68), ("eclats", TX, TY)], (7, 4)),
    ("8. Fumée, puis la cible se remet debout après 4 s", 75, [("cible_cassee", TX, TY), ("fumee2", 760, GROUND - 80), ("volute", 700, GROUND - 160)]),
]
board = Image.new("RGBA", (W * 2 + 60, (H + 20) * 4 + 80), (205, 214, 224, 255))
ImageDraw.Draw(board).text((20, 18), "Nora : mise en scène du tir et de la grenade (aperçu du moteur)", fill=(40, 30, 50, 255), font=bold)
for i, (lab, pose, items, *rest) in enumerate(panels):
    pn = panel(lab, pose, items, *rest)
    board.alpha_composite(pn, (20 + (i % 2) * (W + 20), 70 + (i // 2) * (H + 20)))
board.convert("RGB").save(out, quality=88)
print("écrit", out)
