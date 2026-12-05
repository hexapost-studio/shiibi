#!/usr/bin/env python3
"""Vérifie qu'aucune image d'un skin n'est coupée par le bord de sa case.

    python3 tools/verifier_skins.py [skins/<id> ...]      (sans argument : tous les skins)

Pour chaque planche déclarée dans template.toml ([sheets.*]), chaque case utilisée doit
garder une marge transparente sur ses 4 côtés :
  - corps : 2 pt (4 px à densité 2) ; seules les images de l'état « peek » (coucou) peuvent
    toucher le bas, puisqu'elles sont coupées net par le rebord ;
  - visage, émotes, accessoires : 1 px.
Une image qui touche le bord a presque toujours été coupée au dessin ou au détourage.
Code de sortie 1 s'il y a un problème : la CI s'arrête (job « tests »).
"""
import os
import sys
import tomllib

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SEUIL = 40          # alpha au-dessus duquel un pixel compte comme dessiné
MARGE_CORPS_PT = 2
COUPE_EN_BAS = {"peek"}


def cases_utilisees(t):
    """Index des cases du corps utilisées par au moins un état, avec les états concernés."""
    out = {}
    for st, v in t.get("states", {}).items():
        for i in v.get("frames", []):
            out.setdefault(i, set()).add(st)
    return out


def verifier(skin):
    with open(os.path.join(skin, "template.toml"), "rb") as f:
        t = tomllib.load(f)
    dens = t.get("render", {}).get("density", 2)
    corps = cases_utilisees(t)
    erreurs = []
    for nom, sh in t.get("sheets", {}).items():
        img = Image.open(os.path.join(skin, sh["file"])).convert("RGBA")
        cw, ch = sh["cell"]
        a = img.getchannel("A").point(lambda v: 255 if v > SEUIL else 0)
        cols = img.width // cw
        n = cols * (img.height // ch)
        for i in range(n):
            if nom == "body" and i not in corps:
                continue
            x, y = (i % cols) * cw, (i // cols) * ch
            bb = a.crop((x, y, x + cw, y + ch)).getbbox()
            if not bb:
                continue
            m = MARGE_CORPS_PT * dens if nom == "body" else 1
            bas_libre = nom == "body" and corps.get(i, set()) <= COUPE_EN_BAS
            cotes = []
            if bb[0] < m:
                cotes.append("gauche")
            if bb[1] < m:
                cotes.append("haut")
            if bb[2] > cw - m:
                cotes.append("droite")
            if bb[3] > ch - m and not bas_libre:
                cotes.append("bas")
            if cotes:
                etats = ",".join(sorted(corps.get(i, ()))) if nom == "body" else ""
                erreurs.append(f"{os.path.basename(skin)} {nom} case {i}{' (' + etats + ')' if etats else ''} : touche le bord ({', '.join(cotes)})")
    return erreurs


def main():
    skins = sys.argv[1:] or sorted(os.path.join(ROOT, "skins", d) for d in os.listdir(os.path.join(ROOT, "skins"))
                                   if os.path.exists(os.path.join(ROOT, "skins", d, "template.toml")))
    erreurs = [e for s in skins for e in verifier(s)]
    for e in erreurs:
        print("  ! " + e)
    print(f"{len(skins)} skin(s) vérifié(s) : " + ("aucune image coupée" if not erreurs else f"{len(erreurs)} image(s) coupée(s)"))
    sys.exit(1 if erreurs else 0)


if __name__ == "__main__":
    main()
