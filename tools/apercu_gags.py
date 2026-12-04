#!/usr/bin/env python3
"""Planche « gags » d'un skin : chaque gag de comédie d'anime posé comme le moteur le fait
(mêmes pièces, mêmes positions que `Pet::overlays`, autour de la tête).

    python3 tools/apercu_gags.py skins/nora apercus/nora-gags.jpg
"""
import os
import sys
import tomllib
from PIL import Image, ImageDraw, ImageFont

d, out = sys.argv[1], sys.argv[2]
t = tomllib.load(open(os.path.join(d, "template.toml"), "rb"))
body = Image.open(os.path.join(d, "textures", "body.png")).convert("RGBA")
props = Image.open(os.path.join(d, "textures", "props.png")).convert("RGBA")
idx = t["props"]["index"]
C = 256
W, H, GROUND, PX = 620, 430, 400, 190  # px (densité 2) ; PX = gauche de la case du corps
font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 19)
small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
b = t["body"]
HX = PX + (b["left"] + b["right"])  # centre de la tête (px) : x = (left+right)/2 pt
HY = GROUND - 2 * b["feet_y"] + 2 * (b["top"] + 34)
MZ = t["actions"]["muzzle"]
HD = t["actions"]["hand"]


def cell(img, i):
    c = img.width // C
    return img.crop(((i % c) * C, (i // c) * C, (i % c + 1) * C, (i // c + 1) * C))


def prop(name):
    return cell(props, idx[name])


def panel(title, note, frame, back=(), front=(), shake=(0, 0)):
    p = Image.new("RGBA", (W, H), (236, 239, 245, 255))
    dr = ImageDraw.Draw(p)
    dr.line([(0, GROUND), (W, GROUND)], fill=(150, 160, 175, 255), width=3)
    lay = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    for n, dx, dy in back:  # (dx, dy) en points depuis la tête
        lay.alpha_composite(prop(n), (int(HX + dx * 2 - C / 2), int(HY + dy * 2 - C / 2)))
    lay.alpha_composite(cell(body, frame), (PX, GROUND - 2 * b["feet_y"]))
    for n, dx, dy in front:
        lay.alpha_composite(prop(n), (int(HX + dx * 2 - C / 2), int(HY + dy * 2 - C / 2)))
    p.alpha_composite(lay, shake)
    dr = ImageDraw.Draw(p)
    dr.rectangle([0, 0, W - 1, H - 1], outline=(120, 130, 150, 255), width=2)
    dr.text((14, 10), title, fill=(40, 30, 50, 255), font=font)
    dr.text((14, 36), note, fill=(90, 90, 110, 255), font=small)
    return p


# positions relatives à la tête debout, en points (mêmes valeurs que Pet::overlays, tournée à
# droite) ; assise ou allongée, la tête descend de 28 points (LOW_HEAD)
mz = (MZ[0] - (b["left"] + b["right"]) / 2, MZ[1] - (b["top"] + 34))
hd = (HD[0] - (b["left"] + b["right"]) / 2, HD[1] - (b["top"] + 34))
panels = [
    panel("1. Impact frame au départ du coup", "silhouette 2 images + « PAN ! »", 78,
          front=[("flash2", mz[0] + 22, mz[1]), ("sfx_pan", mz[0] + 20, mz[1] - 34)]),
    panel("2. « HOP ! » au lancer", "la grenade part en cloche", 74,
          front=[("sfx_hop", hd[0], hd[1] - 40), ("grenade", hd[0] + 30, hd[1] - 20)]),
    panel("3. Cible cassée : pose de héroïne", "lignes de concentration + paillettes + « TA-DAM ! »", 19,
          back=[("concentration", 0, 24), ("paillettes", 0, 14)], front=[("sfx_tadam", 0, -64)]),
    panel("4. La grenade lui glisse des mains", "sursaut : traits de choc + grosse goutte", 72,
          front=[("choc", 0, -14), ("goutte_geante", -30, -6), ("grenade", 8, 70)]),
    panel("5. BOUM à ses pieds : noircie de suie", "l'âme s'échappe, fumée, l'écran tremble", 77,
          front=[("volute", -14, -46), ("ame", 6, -52), ("sfx_boum", 50, -70)], shake=(6, -3)),
    panel("6. Lâchée de haut : KO", "étoiles qui tournent + « PAF ! », puis se relève", 76,
          front=[("tete_tourne2", -10, 28 + 12), ("sfx_paf", 40, -4)]),
    panel("7. Tenue trop longtemps", "veine de colère + vapeur + « GRRR »", 26,
          front=[("veine2", -18, -22), ("vapeur1", 30, -26), ("sfx_grr", 0, -60)]),
    panel("8. Sieste", "bulle de nez qui gonfle et dégonfle", 41,
          front=[("bulle3", 24, 28 - 4)]),
    panel("9. Réveillée en sursaut", "traits de choc + grosse goutte", 1,
          front=[("choc", 0, -14), ("goutte_geante", -30, -6)]),
    panel("10. On range ses cibles : elle boude", "nuage et rideau de déprime", 16,
          front=[("deprime", 0, 28 - 50)]),
]
cols = 2
sheet = Image.new("RGB", (cols * W + 30, 60 + ((len(panels) + 1) // cols) * (H + 10)), (210, 216, 228))
ImageDraw.Draw(sheet).text((12, 14), "Nora : gags de comédie d'anime (aperçu du moteur)", fill=(30, 25, 40),
                           font=ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24))
for i, p in enumerate(panels):
    sheet.paste(p.convert("RGB"), (10 + (i % cols) * (W + 10), 56 + (i // cols) * (H + 10)))
sheet.save(out, quality=88)
print("écrit", out)
