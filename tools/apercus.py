#!/usr/bin/env python3
"""Compile les planches d'aperçu d'un skin (checklist de validation, section D).

Usage : python3 tools/apercus.py [dossier_du_skin] [prefixe] [dossier_de_sortie]
        (par défaut skins/default et « mochi » ; sorties dans apercus/)

Les calques sont posés exactement comme le moteur le fait (ancres et décalages
de template.toml) : ce que montre l'aperçu est ce que verra l'utilisateur.
"""
import os
import sys
import tomllib
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BG = (205, 214, 224, 255)
INK = (40, 30, 50, 255)


def font(size):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/System/Library/Fonts/Supplemental/Arial.ttf"):
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


class Skin:
    def __init__(self, d):
        self.d = d
        with open(os.path.join(d, "template.toml"), "rb") as f:
            self.t = tomllib.load(f)
        self.dens = self.t.get("render", {}).get("density", 2)
        sh = self.t["sheets"]
        self.body, self.bcell = self.sheet(sh["body"])
        self.face, self.fcell = self.sheet(sh["face"]) if "face" in sh else (None, None)
        self.emo, self.ecell = self.sheet(sh["emotes"]) if "emotes" in sh else (None, None)
        fc = self.t.get("face", {})
        self.anchors = {int(k): v for k, v in fc.get("anchors", {}).items()}
        self.anchor_default = fc.get("anchor_default", [71, 55])
        self.exprs = fc.get("expressions", [])
        em = self.t.get("emotes", {})
        self.eoff = em.get("offset", [22, -40])
        self.eidx = em.get("index", {})

    def sheet(self, s):
        return Image.open(os.path.join(self.d, s["file"])).convert("RGBA"), s["cell"]

    def cell(self, img, cell, i):
        cols = img.width // cell[0]
        x, y = (i % cols) * cell[0], (i // cols) * cell[1]
        return img.crop((x, y, x + cell[0], y + cell[1]))

    def compose(self, frame, expr="neutral", gaze=0, emote=None, mirrored=False):
        """Image du personnage telle que le moteur l'affiche (taille de cellule du corps)."""
        out = self.cell(self.body, self.bcell, frame).copy()
        ax, ay = self.anchors.get(frame, self.anchor_default)
        k = self.dens
        if self.face is not None and expr in self.exprs:
            fi = self.exprs.index(expr) * (self.face.width // self.fcell[0]) + gaze + 1
            f = self.cell(self.face, self.fcell, fi)
            out.alpha_composite(f, (int(round(ax * k - f.width / 2)), int(round(ay * k - f.height / 2))))
        if self.emo is not None and emote in self.eidx:
            e = self.cell(self.emo, self.ecell, self.eidx[emote])
            cx, cy = ax + self.eoff[0], max(ay + self.eoff[1], e.height / k / 2)
            out.alpha_composite(e, (int(round(cx * k - e.width / 2)), int(round(cy * k - e.height / 2))))
        if mirrored:
            out = out.transpose(Image.FLIP_LEFT_RIGHT)
        return out


def board(cells, cols, labels, title, cw, ch, bg=BG):
    f, ft = font(15), font(19)
    rows = (len(cells) + cols - 1) // cols
    W, H = cols * (cw + 10) + 30, rows * (ch + 30) + 50
    b = Image.new("RGBA", (W, H), bg)
    d = ImageDraw.Draw(b)
    d.text((15, 12), title, fill=INK, font=ft)
    for i, (c, lab) in enumerate(zip(cells, labels)):
        x, y = 15 + (i % cols) * (cw + 10), 45 + (i // cols) * (ch + 30)
        d.text((x + 4, y), lab, fill=INK, font=f)
        b.alpha_composite(c, (x + (cw - c.width) // 2, y + 22))
    return b.convert("RGB")


def main():
    d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "skins", "default")
    name = sys.argv[2] if len(sys.argv) > 2 else "mochi"
    out = sys.argv[3] if len(sys.argv) > 3 else os.path.join(ROOT, "apercus")
    os.makedirs(out, exist_ok=True)
    s = Skin(d)
    states = s.t.get("states", {})
    reac = s.t.get("reactions", {})
    cw = s.bcell[0]

    # 1. corps : toutes les images, par état
    cells, labels = [], []
    for st, v in states.items():
        for i in dict.fromkeys(v["frames"]):
            cells.append(s.cell(s.body, s.bcell, i))
            labels.append(f"{st} #{i}")
    board(cells, 8, labels, f"{s.t['meta']['name']} : corps (sans visage), par état", cw, cw).save(os.path.join(out, f"{name}-corps.png"))

    # 2. visages : expressions x regards, posés sur la tête d'attente
    cells, labels = [], []
    if s.face is None:
        s.exprs = []  # visage dessiné sur le corps : pas de planche de visages
    for e in s.exprs:
        for g, gl in ((-1, "arrière"), (0, "face"), (1, "avant")):
            c = s.compose(0, e, g).crop((40, 30, 216, 170))
            cells.append(c)
            labels.append(f"{e} / {gl}")
    if cells:
        board(cells, 6, labels, "Visages : 10 expressions x 3 regards (sur la tête d'attente)", 176, 140).save(os.path.join(out, f"{name}-visages.png"))

    # 3. composés : chaque état avec son visage et son émote, comme dans le moteur
    def emote_of(st):
        r = reac.get(st, {})
        e = r.get("emote")
        return {"zzz": "zzz2"}.get(e, e)

    cells, labels = [], []
    for st, v in states.items():
        r = reac.get(st, {})
        expr = r.get("face", "neutral")
        for j, i in enumerate(dict.fromkeys(v["frames"])):
            cells.append(s.compose(i, expr, 0, emote_of(st) if j == 0 else None))
            labels.append(f"{st} ({expr})")
    extra = [("grab_long", states.get("grab", {}).get("frames", [0])[0], False), ("cursor_near", 0, False), ("marche vers la gauche", states.get("walk", {}).get("frames", [0])[0], True)]
    for ev, i, mir in extra:
        r = reac.get(ev, {"face": "neutral"})
        cells.append(s.compose(i, r.get("face", "neutral"), 1 if ev == "cursor_near" else 0, r.get("emote"), mir))
        labels.append(ev)
    board(cells, 8, labels, "Composés : corps + visage + émote, tels que le moteur les affiche", cw, cw).save(os.path.join(out, f"{name}-composes.png"))

    # 4. fonds : lisibilité sur fond clair, sombre, chargé
    idle = s.compose(0, "neutral", 0)
    bgs = [Image.new("RGBA", (cw, cw), (250, 250, 250, 255)), Image.new("RGBA", (cw, cw), (30, 32, 40, 255))]
    busy = Image.new("RGBA", (cw, cw))
    dd = ImageDraw.Draw(busy)
    for y in range(0, cw, 16):
        for x in range(0, cw, 16):
            dd.rectangle([x, y, x + 15, y + 15], fill=((x * 7) % 255, (y * 5) % 255, ((x + y) * 3) % 255, 255))
    bgs.append(busy)
    cells = []
    for b in bgs:
        b = b.copy()
        b.alpha_composite(idle)
        cells.append(b)
    board(cells, 3, ["fond clair", "fond sombre", "fond chargé"], "Lisibilité sur fonds", cw, cw).save(os.path.join(out, f"{name}-fonds.png"))
    print("aperçus écrits dans", out)


if __name__ == "__main__":
    main()
