#!/usr/bin/env python3
"""Génère le skin par défaut « Mochi » v2 (personnage original) au format Template Global.

Règles tirées des planches de référence du projet (planches chibi de référence) :
  - chibi niveau 2,5-3 : tête ≈ 55 % de la hauteur, membres moignons ;
  - ombrage cel à deux tons, reflet « anneau » dans les cheveux, contour sombre épais
    autour de la silhouette et traits intérieurs plus fins ;
  - yeux anime (iris en dégradé, deux reflets, cils supérieurs épais) ;
  - le visage est un calque séparé : 10 expressions x 3 directions de regard,
    posé sur l'ancre « tête » de chaque image du corps.

Sorties (dans skins/default/) :
  textures/body.png    grille 8 x 8 de cellules 256 px (densité 2 : 128 points)
  textures/face.png    10 lignes (expressions) x 3 colonnes (regard arrière, face, avant), cellules 128 x 80 px
  textures/emotes.png  10 cellules 64 px
  template.toml        décrit tout ce qui précède (format standard des skins)
  preview.png

Usage : python3 tools/gen_mochi.py   (Pillow requis)
"""
import math
import os
from PIL import Image, ImageDraw, ImageFilter, ImageChops

SS = 4                       # sur-échantillonnage (anticrénelage)
DENS = 2                     # pixels de sprite par point affiché
U = DENS * SS                # pixels de travail par point
CELL_PT = 128
COLS = 8

LINE = (43, 30, 52, 255)
SKIN, SKIN_SH = (255, 230, 214, 255), (246, 196, 184, 255)
HAIR, HAIR_SH, HAIR_HI = (64, 160, 156, 255), (38, 108, 112, 255), (150, 222, 210, 255)
HOOD, HOOD_SH, HOOD_HI = (247, 202, 82, 255), (216, 150, 52, 255), (255, 232, 150, 255)
LEGS, LEGS_SH = (92, 74, 112, 255), (64, 50, 84, 255)
SHOE, SHOE_HI = (60, 44, 70, 255), (120, 98, 132, 255)
CORD = (255, 248, 230, 255)
BLUSH = (255, 150, 160, 150)
IRIS_TOP, IRIS_BOT = (30, 92, 128, 255), (96, 206, 214, 255)
WHITE = (255, 255, 255, 255)
MOUTH = (176, 62, 82, 255)

W_OUT = 2.0                  # contour de silhouette (points)
W_IN = 1.1                   # traits intérieurs (points)


def P(v):
    return v * U


def box(cx, cy, rx, ry):
    return [P(cx - rx), P(cy - ry), P(cx + rx), P(cy + ry)]


class Canvas:
    """Image de travail ; chaque pièce est dessinée sur son calque puis ombrée dans sa forme."""

    def __init__(self, w_pt, h_pt):
        self.img = Image.new("RGBA", (int(P(w_pt)), int(P(h_pt))), (0, 0, 0, 0))

    def part(self, draw_base, shades=(), lines=None, rotate=None):
        layer = Image.new("RGBA", self.img.size, (0, 0, 0, 0))
        draw_base(ImageDraw.Draw(layer))
        alpha = layer.getchannel("A")
        for shade in shades:
            tmp = Image.new("RGBA", self.img.size, (0, 0, 0, 0))
            shade(ImageDraw.Draw(tmp))
            mask = ImageChops.multiply(alpha, tmp.getchannel("A"))
            layer.paste(tmp, (0, 0), mask)
        if lines:
            lines(ImageDraw.Draw(layer))
        if rotate:
            ang, cx, cy = rotate
            layer = layer.rotate(ang, resample=Image.BICUBIC, center=(P(cx), P(cy)))
        self.img.alpha_composite(layer)

    def outline(self, width_pt=W_OUT):
        a = self.img.getchannel("A")
        grown = a.filter(ImageFilter.GaussianBlur(P(width_pt) * 0.55)).point(lambda v: 255 if v > 8 else 0)
        grown = grown.filter(ImageFilter.GaussianBlur(SS * 0.6))
        out = Image.new("RGBA", self.img.size, LINE)
        out.putalpha(grown)
        out.alpha_composite(self.img)
        self.img = out

    def final(self):
        return self.img.resize((self.img.width // SS, self.img.height // SS), Image.LANCZOS)


# ----------------------------------------------------------------------------- corps

def draw_body(pose):
    """Dessine une image du corps (sans visage). Renvoie (image 256 px, ancre visage en points)."""
    c = Canvas(CELL_PT, CELL_PT)
    bob = pose.get("bob", 0.0)
    sq = pose.get("squash", 1.0)
    base = 124.0
    cx = 64.0 + pose.get("dx", 0.0)
    tilt = pose.get("tilt", 0.0)
    sit = pose.get("sit", False)
    lie = pose.get("lie", False)
    ledge = pose.get("ledge")       # assis au bord : (battement jambe arrière, jambe avant)

    def Y(y):  # écrasement autour des pieds + balancement vertical
        return base - (base - y) * sq + bob

    hx, hy = cx + 2.0, Y(48.0)
    hrx, hry = 31.0, 28.5 * (0.93 + 0.07 * sq)
    rot = (tilt, hx, Y(100)) if tilt else None
    w_in = P(W_IN)

    # --- cheveux arrière (carré court à pointes) ---
    def back_hair(d):
        d.ellipse(box(hx - 3, hy + 2, hrx + 3, hry + 4), fill=HAIR_SH)
        for tx in (-24, -12, 0):
            d.polygon([(P(hx + tx - 9), P(hy + 18)), (P(hx + tx + 9), P(hy + 18)), (P(hx + tx - 2), P(hy + 34))], fill=HAIR_SH)
    c.part(back_hair, rotate=rot)

    # --- jambes ---
    if sit:
        def legs(d):
            d.rounded_rectangle([P(cx - 6), P(110), P(cx + 26), P(123)], radius=P(6), fill=LEGS)
            d.ellipse(box(cx + 26, 116.5, 5.5, 7), fill=SHOE)
        c.part(legs, shades=[lambda d: d.rectangle([P(cx - 6), P(118), P(cx + 30), P(124)], fill=LEGS_SH)],
               lines=lambda d: d.line([P(cx + 8), P(111), P(cx + 8), P(122)], fill=LINE, width=int(w_in)))
    elif ledge:
        # siège à y ≈ 100 : les jambes pendent et battent (le pied avant part vers l'avant)
        for (kick, col, off) in ((ledge[0], LEGS_SH, -2), (ledge[1], LEGS, 8)):
            lx = cx + off

            def leg(d, lx=lx, kick=kick, col=col):
                d.polygon([(P(lx - 6), P(97)), (P(lx + 6), P(97)), (P(lx + 6 + kick), P(119)), (P(lx - 6 + kick), P(119))], fill=col)
                d.ellipse(box(lx + 2.5 + kick, 120, 8, 4.8), fill=SHOE)
            c.part(leg, shades=[lambda d, lx=lx, kick=kick: d.ellipse(box(lx + 4 + kick, 118, 4, 1.6), fill=SHOE_HI)])
    elif not lie:
        legs_pos = (("back", pose.get("leg_b", (0, 0)), LEGS_SH, -8), ("front", pose.get("leg_f", (0, 0)), LEGS, 8))
        for _, (ldx, lift), col, off in legs_pos:
            lx = cx + off + ldx
            y0, y1 = Y(102), Y(121) - lift

            def leg(d, lx=lx, y0=y0, y1=y1, col=col):
                d.rounded_rectangle([P(lx - 6), P(y0), P(lx + 6), P(y1)], radius=P(5), fill=col)
                d.ellipse(box(lx + 2.5, y1, 8, 4.8), fill=SHOE)
            c.part(leg, shades=[lambda d, lx=lx, y1=y1: d.ellipse(box(lx + 4, y1 - 2.2, 4, 1.6), fill=SHOE_HI)],
                   rotate=rot)

    # --- torse : sweat à capuche ---
    ty0, ty1 = (Y(70), Y(106)) if not sit else (Y(72), 113)
    if ledge:
        ty1 = 103

    def torso(d):
        d.rounded_rectangle([P(cx - 21), P(ty0), P(cx + 21), P(ty1)], radius=P(13), fill=HOOD)

    def torso_sh(d):
        d.rounded_rectangle([P(cx - 24), P(ty0 - 2), P(cx - 9), P(ty1 + 2)], radius=P(8), fill=HOOD_SH)
        d.ellipse(box(hx, ty0 - 1, 26, 7), fill=HOOD_SH)             # ombre portée de la tête

    def torso_lines(d):
        d.line([P(cx + 3), P(ty0 + 8), P(cx + 3), P(ty1 - 3)], fill=HOOD_SH, width=int(w_in))
        d.arc([P(cx - 12), P(ty1 - 15), P(cx + 18), P(ty1 - 2)], 200, 340, fill=HOOD_SH, width=int(w_in))
        for sx in (-3, 9):                                            # cordons de capuche
            d.line([P(cx + sx), P(ty0 + 5), P(cx + sx + 1), P(ty0 + 15)], fill=CORD, width=int(P(1.4)))
            d.ellipse(box(cx + sx + 1, ty0 + 16, 1.6, 1.8), fill=CORD)
    c.part(torso, shades=[torso_sh], lines=torso_lines, rotate=rot)

    # --- bras ---
    arms = pose.get("arms", "down")
    swing = pose.get("swing", 0.0)
    for side in (-1, 1):
        col = HOOD_SH if side < 0 else HOOD
        ax = cx + side * 19

        def arm(d, side=side, ax=ax, col=col):
            if arms == "down":
                sw = swing * side * 0.6
                d.rounded_rectangle([P(ax - 6 + sw), P(Y(74)), P(ax + 6 + sw), P(Y(96))], radius=P(6), fill=col)
                d.ellipse(box(ax + sw, Y(97), 5, 5), fill=SKIN)
            elif arms == "up":
                d.rounded_rectangle([P(ax - 6 + side * 5), P(Y(46)), P(ax + 6 + side * 5), P(Y(80))], radius=P(6), fill=col)
                d.ellipse(box(ax + side * 5, Y(45), 5, 5), fill=SKIN)
            elif arms == "side":
                x0, x1 = ax, ax + side * 19
                d.rounded_rectangle([P(min(x0, x1)), P(Y(73)), P(max(x0, x1)), P(Y(84))], radius=P(5), fill=col)
                d.ellipse(box(x1 + side * 2, Y(78.5), 5, 5), fill=SKIN)
            elif arms == "lap":
                d.rounded_rectangle([P(ax - 6), P(Y(76)), P(ax + 6), P(Y(98))], radius=P(6), fill=col)
                d.ellipse(box(cx + 6 + side * 4, Y(99), 5, 5), fill=SKIN)
            elif arms == "reach":
                # bras tendus au-dessus de la tête ; main à la hauteur donnée (arrière, avant)
                top = pose.get("reach", (14, 14))[0 if side < 0 else 1]
                x = ax + side * 3 + pose.get("reach_dx", 0.0)
                d.rounded_rectangle([P(x - 6), P(Y(top + 4)), P(x + 6), P(Y(80))], radius=P(6), fill=col)
                d.ellipse(box(x, Y(top), 5.5, 5.5), fill=SKIN)
            elif arms == "edge":
                # mains agrippées à un rebord en bas de la cellule (coucou)
                d.ellipse(box(ax + side * 3, 120, 6, 5), fill=SKIN)
            elif arms == "hug":
                d.rounded_rectangle([P(cx - 14), P(Y(84)), P(cx + 22), P(Y(95))], radius=P(5), fill=col)
                d.ellipse(box(cx + 22, Y(89.5), 5, 5), fill=SKIN)
        c.part(arm, lines=lambda d: None, rotate=rot)

    # --- tête ---
    def head(d):
        d.ellipse(box(hx, hy, hrx, hry), fill=SKIN)
        d.ellipse(box(hx - 27, hy + 4, 4.5, 6), fill=SKIN)             # oreille (côté arrière)

    def head_sh(d):
        d.chord(box(hx, hy - 4, hrx + 2, hry + 2), 180, 360, fill=SKIN_SH)   # ombre sous la frange
        d.ellipse(box(hx - 27, hy + 4, 2.5, 3.5), fill=SKIN_SH)
    c.part(head, shades=[head_sh], rotate=rot)

    # --- cheveux avant : calotte, frange en pointes, mèches latérales, reflet ---
    def hair(d):
        d.chord(box(hx, hy - 2, hrx + 3, hry + 4), 175, 365, fill=HAIR)
        for fx in (-22, -12, -2, 8, 18):
            d.polygon([(P(hx + fx - 8), P(hy - 4)), (P(hx + fx + 8), P(hy - 4)), (P(hx + fx + 2), P(hy + 4 - abs(fx) * 0.12))], fill=HAIR)
        d.polygon([(P(hx + 22), P(hy - 6)), (P(hx + 34), P(hy - 2)), (P(hx + 30), P(hy + 22)), (P(hx + 25), P(hy + 6))], fill=HAIR)
        d.polygon([(P(hx - 33), P(hy - 4)), (P(hx - 20), P(hy - 6)), (P(hx - 23), P(hy + 10)), (P(hx - 32), P(hy + 24))], fill=HAIR)

    def hair_sh(d):
        d.chord(box(hx - 6, hy - 2, hrx, hry + 4), 175, 250, fill=HAIR_SH)
        d.polygon([(P(hx - 33), P(hy - 4)), (P(hx - 26), P(hy - 4)), (P(hx - 32), P(hy + 24))], fill=HAIR_SH)

    def hair_hi(d):
        d.arc(box(hx + 2, hy - 10, hrx - 8, hry - 12), 200, 330, fill=HAIR_HI, width=int(P(2.4)))

    def hair_lines(d):
        for fx in (-12, -2, 8):
            d.line([P(hx + fx), P(hy - 18), P(hx + fx + 3), P(hy - 6)], fill=HAIR_SH, width=int(w_in))
    c.part(hair, shades=[hair_sh, hair_hi], lines=hair_lines, rotate=rot)

    # --- épi (antenne) ---
    def ahoge(d):
        d.arc([P(hx - 1), P(hy - hry - 15), P(hx + 15), P(hy - hry + 3)], 175, 320, fill=HAIR, width=int(P(2.6)))
    c.part(ahoge, rotate=rot)

    c.outline()
    img = c.final()
    face = (hx + 5.0, hy + 10.0)
    if tilt:
        # ancre du visage tournée avec la tête
        a = math.radians(-tilt)
        ox, oy = 5.0, hy + 10.0 - Y(100)
        ox, oy = ox * math.cos(a) - oy * math.sin(a), ox * math.sin(a) + oy * math.cos(a)
        face = (hx + ox, Y(100) + oy)
    return img, (round(face[0], 1), round(face[1], 1))


def walk_pose(i, n=8):
    ph = i / n * 2 * math.pi
    return {
        "leg_f": (5.5 * math.sin(ph), max(0.0, 3.2 * math.cos(ph))),
        "leg_b": (-5.5 * math.sin(ph), max(0.0, -3.2 * math.cos(ph))),
        "bob": -1.6 * abs(math.sin(ph)),
        "swing": 5 * math.sin(ph),
    }


BODY = {
    # attente : respiration
    0: {}, 1: {"bob": 0.6, "squash": 0.988}, 2: {"bob": 1.0, "squash": 0.978},
    # marche : 8 images
    **{8 + k: walk_pose(k) for k in range(8)},
    # assis (léger balancement), content (petit saut)
    16: {"sit": True, "bob": 12, "arms": "lap"}, 17: {"sit": True, "bob": 12.6, "arms": "lap", "squash": 0.99},
    18: {"squash": 0.86, "arms": "side"}, 19: {"bob": -3, "arms": "up", "leg_f": (2, 3), "leg_b": (-2, 3)}, 20: {"squash": 0.94},
    # saisi : les jambes pendent et se balancent
    24: {"arms": "up", "leg_f": (-2, 2), "leg_b": (2, 0)},
    25: {"arms": "up", "leg_f": (0, 0), "leg_b": (0, 1), "tilt": 5},
    26: {"arms": "up", "leg_f": (2, 0), "leg_b": (-2, 2)},
    27: {"arms": "up", "leg_f": (0, 1), "leg_b": (0, 0), "tilt": -5},
    # chute, atterrissage, saut
    32: {"arms": "up", "leg_f": (-4, 3), "leg_b": (4, 0)}, 33: {"arms": "up", "leg_f": (-3, 0), "leg_b": (3, 3)},
    34: {"squash": 0.76, "arms": "side"}, 35: {"squash": 0.9}, 36: {"squash": 1.04, "bob": -2},
    37: {"squash": 0.84, "arms": "down", "swing": -4}, 38: {"bob": -2, "arms": "up", "squash": 1.03},
    # sommeil (assis, tête penchée)
    40: {"sit": True, "bob": 13, "arms": "hug", "tilt": 6}, 41: {"sit": True, "bob": 13.6, "arms": "hug", "tilt": 7, "squash": 0.985},
    # caressé : se blottit
    48: {"squash": 0.97, "tilt": -4, "arms": "hug"}, 49: {"squash": 0.95, "tilt": -6, "arms": "hug", "bob": 0.5},
    # assis au bord d'une fenêtre (siège à y = 100), les pieds battent
    50: {"ledge": (-3, 6), "arms": "lap", "bob": -3}, 51: {"ledge": (4, -1), "arms": "lap", "bob": -3.4},
    # grimper un mur à droite : mains qui montent en alternance, genoux levés
    56: {"arms": "reach", "reach": (16, 8), "reach_dx": 6, "leg_f": (4, 8), "leg_b": (0, 0), "dx": -4, "tilt": -4},
    57: {"arms": "reach", "reach": (12, 12), "reach_dx": 6, "leg_f": (2, 4), "leg_b": (2, 4), "dx": -4, "tilt": -4, "bob": -2},
    58: {"arms": "reach", "reach": (8, 16), "reach_dx": 6, "leg_f": (0, 0), "leg_b": (4, 8), "dx": -4, "tilt": -4},
    59: {"arms": "reach", "reach": (12, 12), "reach_dx": 6, "leg_f": (2, 4), "leg_b": (2, 4), "dx": -4, "tilt": -4, "bob": -2},
    # suspendu à un rebord au-dessus : bras tendus, jambes qui se balancent
    60: {"arms": "reach", "reach": (12, 12), "leg_f": (-3, 2), "leg_b": (3, 0), "tilt": 3},
    61: {"arms": "reach", "reach": (12, 12), "leg_f": (3, 0), "leg_b": (-3, 2), "tilt": -3},
    # geste signature : petite danse de joie (balancement, bras en l'air, sautillé)
    80: {"arms": "side", "tilt": -7, "swing": 2}, 81: {"arms": "up", "tilt": -9, "bob": -3, "leg_f": (2, 3)},
    82: {"arms": "side", "tilt": -4, "squash": 0.95}, 83: {"arms": "up", "tilt": 0, "bob": -5, "leg_f": (1, 3), "leg_b": (-1, 3)},
    84: {"arms": "side", "tilt": 7, "swing": -2}, 85: {"arms": "up", "tilt": 9, "bob": -3, "leg_b": (-2, 3)},
    86: {"arms": "side", "tilt": 4, "squash": 0.95}, 87: {"arms": "up", "tilt": 0, "bob": -5, "leg_f": (1, 3), "leg_b": (-1, 3)},
}

# images retouchées après le dessin (coucou, K.O.) : voir special_frame()
SPECIAL = {62, 63, 76}


def special_frame(idx):
    """Renvoie (image 256 px, ancre visage ou None)."""
    cut = int(124 * DENS)
    if idx in (62, 63):
        # coucou : seuls la tête, les épaules et les mains dépassent du rebord (y = 124)
        img, anchor = draw_body({"bob": 46 if idx == 62 else 43, "arms": "edge", "tilt": 3 if idx == 62 else 0})
        a = img.getchannel("A")
        a.paste(0, (0, cut, img.width, img.height))
        img.putalpha(a)
        return img, anchor
    # K.O. : allongé sur le dos, yeux fermés (visage peint dans l'image, pas de calque visage)
    img, (fx, fy) = draw_body({"arms": "side"})
    face = draw_face("blink", 1)
    img.alpha_composite(face, (int((fx - FACE_W / 2) * DENS), int((fy - FACE_H / 2) * DENS)))
    img = img.rotate(90, resample=Image.BICUBIC, expand=False, center=(img.width / 2, img.height * 0.62))
    bb = img.getchannel("A").getbbox()
    out = Image.new("RGBA", img.size, (0, 0, 0, 0))
    part = img.crop(bb)
    out.alpha_composite(part, ((img.width - part.width) // 2, cut - part.height))
    return out, None

# ----------------------------------------------------------------------------- visage

FACE_W, FACE_H = 64, 40      # points
EXPRESSIONS = ["neutral", "blink", "smile", "surprised", "puffed", "sad", "curious", "sleepy", "happy", "pout"]
GAZE = [-2.0, 0.0, 2.0]       # arrière, face, avant (le personnage regarde vers la droite)


def iris(d, ex, ey, rx, ry, gx):
    """Iris en dégradé vertical + pupille + deux reflets."""
    steps = 10
    for i in range(steps):
        t = i / (steps - 1)
        col = tuple(int(IRIS_TOP[k] + (IRIS_BOT[k] - IRIS_TOP[k]) * t) for k in range(3)) + (255,)
        y0 = ey - ry + 2 * ry * i / steps
        d.chord(box(ex + gx, ey, rx, ry), 0, 360, fill=None)
        tmp_box = [P(ex + gx - rx), P(y0), P(ex + gx + rx), P(ey + ry)]
        d.ellipse(box(ex + gx, ey, rx, ry), fill=col) if i == 0 else None
        _ = tmp_box
    # dégradé par bandes clippées dans l'ellipse
    return


def draw_eye(img, ex, ey, kind, gx):
    W = img.size
    layer = Image.new("RGBA", W, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    lw = int(P(1.8))
    if kind in ("blink", "closed"):
        d.arc(box(ex, ey - 1, 6.5, 4.5), 20, 160, fill=LINE, width=lw)
        img.alpha_composite(layer)
        return
    if kind == "happy":
        d.arc(box(ex, ey + 2, 6.5, 6), 200, 340, fill=LINE, width=lw)
        img.alpha_composite(layer)
        return
    rx, ry = (6.0, 8.0)
    if kind == "surprised":
        rx, ry = 6.6, 8.8
    # blanc de l'œil
    d.ellipse(box(ex, ey, rx, ry), fill=WHITE)
    eye_mask = layer.getchannel("A").copy()
    # iris (dégradé) et pupille, découpés dans le blanc
    ir = Image.new("RGBA", W, (0, 0, 0, 0))
    di = ImageDraw.Draw(ir)
    irx, iry = (4.6, 6.8) if kind != "surprised" else (3.2, 4.6)
    n = 12
    for i in range(n):
        t = i / (n - 1)
        col = tuple(int(IRIS_TOP[k] + (IRIS_BOT[k] - IRIS_TOP[k]) * t) for k in range(3)) + (255,)
        di.ellipse(box(ex + gx, ey + t * 1.6, irx - t * 0.4, iry - t * 1.2), fill=col)
    di.ellipse(box(ex + gx, ey + 0.6, irx * 0.48, iry * 0.48), fill=(22, 30, 48, 255))
    di.ellipse(box(ex + gx - irx * 0.35, ey - iry * 0.38, 1.7, 2.0), fill=WHITE)
    di.ellipse(box(ex + gx + irx * 0.38, ey + iry * 0.42, 0.9, 0.9), fill=WHITE)
    layer.paste(ir, (0, 0), ImageChops.multiply(eye_mask, ir.getchannel("A")))
    # paupière : la peau ne recouvre que l'intérieur de l'œil (jamais les cheveux autour)
    lid = Image.new("RGBA", W, (0, 0, 0, 0))
    dl = ImageDraw.Draw(lid)
    lid_line = None
    if kind == "sleepy":
        dl.rectangle([P(ex - rx - 1), P(ey - ry - 1), P(ex + rx + 1), P(ey + 0.5)], fill=SKIN)
        lid_line = [P(ex - rx), P(ey + 0.5), P(ex + rx), P(ey + 0.5)]
    elif kind in ("puffed", "pout"):
        dl.polygon([(P(ex - rx - 1), P(ey - ry - 1)), (P(ex + rx + 1), P(ey - ry - 1)), (P(ex + rx + 1), P(ey - ry * 0.35 - 1.2)), (P(ex - rx - 1), P(ey - ry * 0.35))], fill=SKIN)
        lid_line = [P(ex - rx * 0.95), P(ey - ry * 0.35), P(ex + rx * 0.95), P(ey - ry * 0.35 - 1.2)]
    elif kind == "sad":
        dl.polygon([(P(ex - rx - 1), P(ey - ry - 1)), (P(ex + rx + 1), P(ey - ry - 1)), (P(ex + rx + 1), P(ey - ry + 1)), (P(ex - rx - 1), P(ey - ry * 0.2))], fill=SKIN)
        lid_line = [P(ex - rx * 0.95), P(ey - ry * 0.2), P(ex + rx * 0.95), P(ey - ry + 1.2)]
    layer.paste(lid, (0, 0), ImageChops.multiply(eye_mask, lid.getchannel("A")))
    d = ImageDraw.Draw(layer)
    if lid_line:
        d.line(lid_line, fill=LINE, width=lw)
    else:
        # cils supérieurs épais, petite virgule vers l'extérieur
        d.arc(box(ex, ey + 0.5, rx + 0.6, ry + 0.4), 195, 345, fill=LINE, width=int(P(2.2)))
        d.line([P(ex + rx * 0.85), P(ey - ry * 0.45), P(ex + rx + 2), P(ey - ry * 0.75)], fill=LINE, width=int(P(1.6)))
    # cils inférieurs
    d.arc(box(ex, ey - 0.5, rx * 0.8, ry), 60, 120, fill=LINE, width=int(P(0.8)))
    img.alpha_composite(layer)


def draw_face(expr, gx):
    c = Canvas(FACE_W, FACE_H)
    img = c.img
    d = ImageDraw.Draw(img)
    cx, cy = FACE_W / 2, 17
    # joues
    br = 1.3 if expr in ("puffed", "happy") else 1.0
    for bx in (cx - 18, cx + 17):
        d.ellipse(box(bx, cy + 9, 5 * br, 2.6 * br), fill=BLUSH)
        for k in (-2.2, 0, 2.2):
            d.line([P(bx + k - 0.8), P(cy + 10), P(bx + k + 0.8), P(cy + 8)], fill=(235, 110, 130, 200), width=int(P(0.6)))
    eye_kind = {
        "neutral": "open", "blink": "blink", "smile": "happy", "surprised": "surprised", "puffed": "puffed",
        "sad": "sad", "curious": "open", "sleepy": "sleepy", "happy": "happy", "pout": "pout",
    }[expr]
    for i, ex in enumerate((cx - 11, cx + 11)):
        k = eye_kind
        if expr == "curious" and i == 1:
            k = "surprised"
        draw_eye(img, ex, cy, k, gx if k not in ("blink", "happy") else 0)
    d = ImageDraw.Draw(img)
    # sourcils (seulement pour quelques expressions)
    if expr in ("sad",):
        d.line([P(cx - 15), P(cy - 11), P(cx - 7), P(cy - 13.5)], fill=LINE, width=int(P(1)))
        d.line([P(cx + 7), P(cy - 13.5), P(cx + 15), P(cy - 11)], fill=LINE, width=int(P(1)))
    if expr in ("puffed", "pout"):
        d.line([P(cx - 15), P(cy - 13), P(cx - 7), P(cy - 10.5)], fill=LINE, width=int(P(1)))
        d.line([P(cx + 7), P(cy - 10.5), P(cx + 15), P(cy - 13)], fill=LINE, width=int(P(1)))
    # bouche
    my = cy + 11
    mw = int(P(1.2))
    if expr in ("neutral", "blink", "curious", "sleepy"):
        d.arc(box(cx, my - 1.2, 2.2, 1.6), 20, 160, fill=LINE, width=mw)
    elif expr == "smile":
        d.arc(box(cx - 1.6, my - 1, 1.8, 1.8), 0, 180, fill=LINE, width=mw)
        d.arc(box(cx + 1.6, my - 1, 1.8, 1.8), 0, 180, fill=LINE, width=mw)
    elif expr == "happy":
        d.chord(box(cx, my, 3.6, 3.4), 0, 180, fill=MOUTH, outline=LINE, width=mw)
    elif expr == "surprised":
        d.ellipse(box(cx, my + 0.5, 2.2, 2.8), fill=MOUTH, outline=LINE, width=mw)
    elif expr == "sad":
        d.arc(box(cx, my + 1.5, 2.6, 1.8), 200, 340, fill=LINE, width=mw)
    elif expr == "puffed":
        d.line([P(cx - 2.5), P(my), P(cx + 2.5), P(my)], fill=LINE, width=mw)
    elif expr == "pout":
        d.arc(box(cx - 0.6, my - 1, 1.4, 1.4), 270, 90, fill=LINE, width=mw)
        d.arc(box(cx - 0.6, my + 1.6, 1.4, 1.4), 270, 90, fill=LINE, width=mw)
    return c.final()


# ----------------------------------------------------------------------------- émotes

EMOTES = ["heart", "anger", "sweat", "alert", "question", "zzz1", "zzz2", "zzz3", "sparkle", "note"]


def draw_emote(name):
    c = Canvas(32, 32)
    d = ImageDraw.Draw(c.img)
    lw = int(P(1.4))
    if name == "heart":
        d.ellipse(box(12, 13, 6, 6), fill=(255, 92, 120, 255))
        d.ellipse(box(20, 13, 6, 6), fill=(255, 92, 120, 255))
        d.polygon([(P(6.3), P(15)), (P(25.7), P(15)), (P(16), P(27))], fill=(255, 92, 120, 255))
        d.ellipse(box(11, 11, 2, 1.6), fill=(255, 210, 220, 255))
    elif name == "anger":
        for a in (0, 90, 180, 270):
            r = math.radians(a + 45)
            ox, oy = 16 + 6 * math.cos(r), 16 + 6 * math.sin(r)
            d.arc(box(ox, oy, 5, 5), a + 45 + 100, a + 45 + 260, fill=(230, 50, 60, 255), width=int(P(2.4)))
    elif name == "sweat":
        d.polygon([(P(16), P(5)), (P(23), P(19)), (P(9), P(19))], fill=(120, 190, 255, 255))
        d.ellipse(box(16, 20, 7, 7), fill=(120, 190, 255, 255))
        d.ellipse(box(13.5, 18, 1.8, 2.6), fill=WHITE)
    elif name == "alert":
        d.rounded_rectangle([P(13), P(4), P(19), P(20)], radius=P(3), fill=(255, 196, 40, 255))
        d.ellipse(box(16, 25.5, 3.2, 3.2), fill=(255, 196, 40, 255))
    elif name == "question":
        d.arc(box(16, 11, 7, 7), 180, 60, fill=(120, 160, 255, 255), width=int(P(3.2)))
        d.line([P(19.5), P(17), P(16), P(20.5)], fill=(120, 160, 255, 255), width=int(P(3.2)))
        d.ellipse(box(16, 26, 2.4, 2.4), fill=(120, 160, 255, 255))
    elif name.startswith("zzz"):
        k = int(name[-1])
        for i in range(k):
            s = 4 + i * 2.2
            x, y = 7 + i * 7, 25 - i * 8
            d.line([P(x), P(y - s), P(x + s), P(y - s), P(x), P(y), P(x + s), P(y)], fill=(150, 170, 255, 255), width=int(P(1.8)))
    elif name == "sparkle":
        for (x, y, s) in ((14, 15, 9), (25, 7, 4.5), (24, 25, 3.5)):
            d.polygon([(P(x), P(y - s)), (P(x + s * 0.28), P(y - s * 0.28)), (P(x + s), P(y)), (P(x + s * 0.28), P(y + s * 0.28)),
                       (P(x), P(y + s)), (P(x - s * 0.28), P(y + s * 0.28)), (P(x - s), P(y)), (P(x - s * 0.28), P(y - s * 0.28))],
                      fill=(255, 226, 90, 255))
    elif name == "note":
        d.ellipse(box(11, 23, 4.5, 3.5), fill=(120, 110, 220, 255))
        d.line([P(15), P(23), P(15), P(6), P(24), P(9), P(24), P(13)], fill=(120, 110, 220, 255), width=lw * 2)
    c.outline(1.3)
    return c.final()


# ----------------------------------------------------------------------------- sortie

STATES = {
    "idle": ([0, 1, 2, 1], 4, False),
    "walk": ([8, 9, 10, 11, 12, 13, 14, 15], 10, True),
    "sit": ([16, 17], 0.5, True),
    "happy": ([18, 19, 19, 20], 10, False),
    "grab": ([24, 25, 26, 27], 6, True),
    "fall": ([32, 33], 10, True),
    "land": ([34, 35, 36], 12, False),
    "jump": ([37, 38], 10, False),
    "sleep": ([40, 41], 1, True),
    "petted": ([48, 49], 3, True),
    "ledge": ([50, 51], 3, True),
    "climb": ([56, 57, 58, 59], 8, True),
    "hang": ([60, 61], 3, True),
    "peek": ([62, 63], 2, False),
    "ko": ([76], 1, True),
    "quirk": ([80, 81, 82, 83, 84, 85, 86, 87], 8, True),
}

TEMPLATE_HEAD = '''# Skin par défaut « Mochi » v2 : personnage original. Fichier généré par tools/gen_mochi.py.
# Format standard des skins shiibi (schéma 1). Voir docs/usine/grille-standard.md.
schema = 1

[meta]
id = "default"
name = "Mochi"
author = "shiibi"
license = "cc0"
version = "0.2.0"
preview = "preview.png"

[render]
density = 2                 # pixels de sprite par point affiché (@2x pour Retina)

[sheets.body]
file = "textures/body.png"
cell = [256, 256]           # 128 x 128 points

[sheets.face]
file = "textures/face.png"
cell = [128, 80]            # 64 x 40 points ; lignes = expressions, colonnes = regard (arrière, face, avant)

[sheets.emotes]
file = "textures/emotes.png"
cell = [64, 64]

[body]                      # en points, cellule 128 x 128
feet_y = 124
left = 36
right = 94
top = 16
alpha_threshold = 32

[face]
# centre du calque visage, en points, pour chaque image du corps (absent = pas de visage)
anchor_default = [{fx}, {fy}]
'''


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    skin = os.path.join(root, "skins", "default")
    os.makedirs(os.path.join(skin, "textures"), exist_ok=True)

    cell = CELL_PT * DENS
    rows = (max(BODY) // COLS) + 1
    body = Image.new("RGBA", (cell * COLS, cell * rows), (0, 0, 0, 0))
    anchors = {}
    rows = (max(max(BODY), max(SPECIAL)) // COLS) + 1
    body = Image.new("RGBA", (cell * COLS, cell * rows), (0, 0, 0, 0))
    frames = {idx: draw_body(pose) for idx, pose in BODY.items()}
    frames.update({idx: special_frame(idx) for idx in SPECIAL})
    for idx, (img, anchor) in sorted(frames.items()):
        body.paste(img, ((idx % COLS) * cell, (idx // COLS) * cell))
        if anchor:
            anchors[idx] = anchor
    body.save(os.path.join(skin, "textures", "body.png"), optimize=True)

    fw, fh = FACE_W * DENS, FACE_H * DENS
    face = Image.new("RGBA", (fw * len(GAZE), fh * len(EXPRESSIONS)), (0, 0, 0, 0))
    for r, expr in enumerate(EXPRESSIONS):
        for col, gx in enumerate(GAZE):
            face.paste(draw_face(expr, gx), (col * fw, r * fh))
    face.save(os.path.join(skin, "textures", "face.png"), optimize=True)

    em = Image.new("RGBA", (64 * len(EMOTES), 64), (0, 0, 0, 0))
    for i, name in enumerate(EMOTES):
        em.paste(draw_emote(name), (i * 64, 0))
    em.save(os.path.join(skin, "textures", "emotes.png"), optimize=True)

    # aperçu : corps 0 + visage neutre
    prev = Image.new("RGBA", (cell, cell), (0, 0, 0, 0))
    prev.alpha_composite(body.crop((0, 0, cell, cell)))
    fx, fy = anchors[0]
    fimg = face.crop((fw, 0, 2 * fw, fh))
    prev.alpha_composite(fimg, (int((fx - FACE_W / 2) * DENS), int((fy - FACE_H / 2) * DENS)))
    prev.resize((128, 128), Image.LANCZOS).save(os.path.join(skin, "preview.png"))

    fx0, fy0 = anchors[0]
    t = TEMPLATE_HEAD.format(fx=fx0, fy=fy0)
    t += "anchors = { " + ", ".join(f'"{k}" = [{v[0]}, {v[1]}]' for k, v in sorted(anchors.items())) + " }\n"
    t += "hidden = [" + ", ".join(str(i) for i in sorted(SPECIAL) if i not in anchors) + "]   # visage peint dans l'image (K.O.)\n"
    t += "expressions = [" + ", ".join(f'"{e}"' for e in EXPRESSIONS) + "]   # ligne n = expression n\n"
    t += "\n[emotes]\n"
    t += "offset = [22.0, -40.0]      # centre de l'émote, en points, par rapport à l'ancre du visage\n"
    t += "index = { " + ", ".join(f"{n} = {i}" for i, n in enumerate(EMOTES)) + " }   # case dans emotes.png\n"
    t += "\n# États : frames = indices dans body.png (gauche à droite, haut en bas), fps, loop\n"
    for name, (frames, fps, loop) in STATES.items():
        t += f"\n[states.{name}]\nframes = {frames}\nfps = {fps}\nloop = {'true' if loop else 'false'}\n"
    t += '''
# Réactions : expression affichée et émote, par événement
[reactions]
idle = { face = "neutral" }
walk = { face = "neutral" }
sit = { face = "smile" }
sleep = { face = "blink", emote = "zzz" }
grab = { face = "surprised", emote = "sweat" }
grab_long = { face = "puffed", emote = "anger", after = 3.0 }
fall = { face = "surprised" }
land = { face = "blink" }
jump = { face = "happy" }
happy = { face = "happy", emote = "note" }
petted = { face = "happy", emote = "heart" }
cursor_near = { face = "curious", radius = 140 }
woken = { face = "surprised", emote = "alert" }
quirk = { face = "happy", emote = "note", secs = 2.0 }

# caractère : Mochi est calme et casanier. Il marche peu et lentement, s'assoit
# souvent, s'endort vite et sautille de joie de temps en temps.
[personality]
walk_speed = 32
sleep_after = 150
mood = { walk = 0.30, sit = 0.30, happy = 0.08, quirk = 0.07, stay = 0.25 }
idle_secs = [3.0, 7.0]
walk_secs = [2.0, 5.0]
sit_secs = [10.0, 25.0]
quirk_loops = 2
'''
    with open(os.path.join(skin, "template.toml"), "w", encoding="utf-8") as f:
        f.write(t)
    print("skin écrit dans", skin)


if __name__ == "__main__":
    main()
