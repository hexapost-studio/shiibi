#!/usr/bin/env python3
"""Planche d'aperçu du pack 3 de Nora (intervalles d'animateur, gags, gros plans).

    python3 tools/apercu_pack3.py      → apercus/nora-pack3.jpg
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N = os.path.join(ROOT, "personnages", "nora")
CELL = 256
font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
bold = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
BG, INK, SOFT = (244, 241, 234), (40, 34, 48), (120, 112, 128)

body = Image.open(os.path.join(ROOT, "skins", "nora", "textures", "body.png")).convert("RGBA")


def cell(i):
    return body.crop(((i % 8) * CELL, (i // 8) * CELL, (i % 8 + 1) * CELL, (i // 8 + 1) * CELL))


ROWS = [
    ("Saut : appel accroupi → envol étiré", [(37, "appel"), (38, "envol")]),
    ("Tir : le recul (yeux fermés, épaule qui encaisse) suit le coup", [(64, ""), (65, ""), (66, "coup"), (67, "recul"), (68, ""), (69, "")]),
    ("Lancer : fente d'élan → armé → smear → suivi", [(72, "élan"), (73, "armé"), (14, "smear"), (74, "suivi")]),
    ("Poses de gag : la pose remplace l'animation le temps du gag", [(3, "victoire"), (4, "sursaut"), (5, "colère"), (76, "KO crêpe")]),
]

W = 1800
gens = [Image.open(os.path.join(N, "generations", f"P3-{n}.jpg")).convert("RGB") for n in ("intervalles", "gags", "gros-plans")]
gw = (W - 80) // 3
gh = round(gens[0].height * gw / gens[0].width)
row_h = CELL + 40
faces_dir = os.path.join(N, "pieces", "gros-plans")
faces = [Image.open(os.path.join(faces_dir, f + ".png")).convert("RGBA") for f in ("fier", "panique", "suie", "rage", "larmes", "etoiles")]
H = 90 + gh + 60 + len(ROWS) * (row_h + 40) + 230
sheet = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(sheet)
d.text((20, 18), "Nora — pack 3 : poses d'animateur (3 images générées, 0,09 $)", font=bold, fill=INK)
d.text((20, 50), "Générations brutes : intervalles, gags, gros plans", font=font, fill=SOFT)
for i, g in enumerate(gens):
    sheet.paste(g.resize((gw, gh), Image.LANCZOS), (20 + i * (gw + 20), 80))
y = 80 + gh + 30
for title, cells in ROWS:
    d.text((20, y), title, font=bold, fill=INK)
    y += 32
    for j, (c, lab) in enumerate(cells):
        x = 20 + j * (CELL + 14)
        d.rounded_rectangle((x, y, x + CELL, y + CELL), 12, fill=(255, 255, 255))
        d.line((x + 8, y + 248, x + CELL - 8, y + 248), fill=(210, 200, 190), width=2)
        sheet.paste(cell(c), (x, y), cell(c))
        d.text((x + 8, y + 6), f"{c}  {lab}", font=font, fill=SOFT)
    y += row_h + 8
d.text((20, y), "Gros plans (rangés dans pieces/gros-plans, pour de futurs inserts de réaction)", font=bold, fill=INK)
y += 34
for j, f in enumerate(faces):
    f.thumbnail((180, 170))
    sheet.paste(f, (20 + j * 200, y), f)
out = os.path.join(ROOT, "apercus", "nora-pack3.jpg")
sheet.save(out, quality=88)
print(out)
