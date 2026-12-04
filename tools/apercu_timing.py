#!/usr/bin/env python3
"""Planche « timing » : les séquences clés telles que le moteur les déforme (squash &
stretch autour des pieds, recul, impact frame, smear, hit-stop), image par image.

    python3 tools/apercu_timing.py skins/nora apercus/nora-timing.jpg
"""
import math
import os
import sys
import tomllib
from PIL import Image, ImageDraw, ImageFont

d, out = sys.argv[1], sys.argv[2]
t = tomllib.load(open(os.path.join(d, "template.toml"), "rb"))
body = Image.open(os.path.join(d, "textures", "body.png")).convert("RGBA")
props = Image.open(os.path.join(d, "textures", "props.png")).convert("RGBA")
idx = t["props"]["index"]
C, FEET = 256, 2 * t["body"]["feet_y"]
font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
bold = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 21)


def cell(img, i):
    c = img.width // C
    return img.crop(((i % c) * C, (i // c) * C, (i % c + 1) * C, (i // c + 1) * C))


def pop(amp, hz, dur, tt, dx=0.0):
    k = max(0.0, 1 - tt / dur)
    return 1 - amp * k * k * math.cos(2 * math.pi * hz * tt), dx * k * k


def frame(i, sy=1.0, dx=0.0, lift=0, over=(), label=""):
    """Case 256 + marge, déformée autour des pieds comme le moteur (sx = 1 + (1 - sy) * 0.6)."""
    sx = 1 + (1 - sy) * 0.6
    W, H = 300, 380
    f = Image.new("RGBA", (W, H), (238, 241, 247, 255))
    ground = H - 40
    ImageDraw.Draw(f).line([(0, ground), (W, ground)], fill=(160, 168, 182, 255), width=2)
    c = cell(body, i)
    w, h = round(C * sx), round(C * sy)
    c = c.resize((w, h), Image.LANCZOS)
    x = (W - w) // 2 + int(dx * 2)
    y = ground - round(FEET * sy) - lift
    f.alpha_composite(c, (x, y))
    for name, ox, oy in over:
        p = cell(props, idx[name])
        f.alpha_composite(p, (W // 2 - C // 2 + ox, ground - FEET - C // 2 + oy))
    dr = ImageDraw.Draw(f)
    dr.text((8, H - 32), label, fill=(50, 45, 60, 255), font=font)
    return f


def row(title, frames):
    W = 300 * len(frames)
    r = Image.new("RGB", (W, 420), (214, 220, 232))
    ImageDraw.Draw(r).text((10, 8), title, fill=(30, 25, 40), font=bold)
    for k, f in enumerate(frames):
        r.paste(f.convert("RGB"), (k * 300, 38))
    return r


land = lambda tt: pop(0.2, 2.5, 0.3, tt)[0]  # noqa: E731
rows = [
    row("Chute et réception : étirée en vol, écrasée au contact, rebond", [
        frame(32, 1.12, lift=60, label="chute rapide : étirée"),
        frame(33, 1.08, lift=20, label="juste avant le sol"),
        frame(34, land(0.0), label="contact : écrasée"),
        frame(34, land(0.08), label="+80 ms : rebond"),
        frame(35, land(0.17), label="+170 ms : dépasse"),
        frame(36, 1.0, label="se stabilise"),
    ]),
    row("Tir : anticipation, impact frame + recul, hit-stop sur la cible", [
        frame(64, label="épaule (anticipation)"),
        frame(65, label="vise"),
        frame(78, *pop(0.05, 0, 0.14, 0.0, -4.0), over=[("flash2", 205, -40)], label="coup : silhouette, recul"),
        frame(66, *pop(0.05, 0, 0.14, 0.05, -4.0), label="+50 ms : recul"),
        frame(66, label="hit-stop 120 ms (figée)"),
        frame(19, pop(-0.14, 3.0, 0.7, 0.05)[0], over=[("concentration", 0, 50)], label="victoire : boing"),
    ]),
    row("Lancer : armé, élan, smear, suivi", [
        frame(72, label="armé"),
        frame(73, label="élan"),
        frame(14, *pop(-0.08, 0, 0.2, 0.0, 3.0), label="smear (l'objet part)"),
        frame(74, *pop(-0.08, 0, 0.2, 0.1, 3.0), label="suivi"),
        frame(72, label="retour"),
    ]),
    row("Gags : écrasée par le souffle, assommée, se relève d'un bond", [
        frame(77, pop(0.26, 2.5, 0.4, 0.0)[0], label="souffle : écrasée"),
        frame(77, pop(0.26, 2.5, 0.4, 0.12)[0], label="+120 ms : rebond"),
        frame(76, pop(0.32, 2.0, 0.45, 0.0)[0], label="KO : aplatie"),
        frame(76, pop(0.32, 2.0, 0.45, 0.2)[0], label="+200 ms"),
        frame(34, pop(-0.1, 2.5, 0.3, 0.02)[0], label="se relève d'un bond"),
    ]),
]
W = max(r.width for r in rows)
sheet = Image.new("RGB", (W + 20, 60 + sum(r.height + 10 for r in rows)), (200, 206, 220))
ImageDraw.Draw(sheet).text((12, 16), "Nora : timing et déformations (moteur)", fill=(25, 20, 35),
                           font=ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 26))
y = 60
for r in rows:
    sheet.paste(r, (10, y))
    y += r.height + 10
sheet.save(out, quality=88)
print("écrit", out)
