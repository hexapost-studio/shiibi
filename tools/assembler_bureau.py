#!/usr/bin/env python3
"""Ajoute les poses « bureau » (et le salut de Nora) aux skins déjà assemblés.

    python3 tools/assembler_bureau.py [kaze] [pip] [nora]

Entrées (prompts : personnages/prompts-poses-bureau.md) :
  C1-grimper.jpg : 4 images d'escalade (mur à droite), puis 2 suspendu
  C2-bord.jpg    : 2 « coucou » (tête au-dessus d'un rebord), puis 2 assis au bord
  (sur deux lignes ou sur une seule, de gauche à droite : le générateur choisit)
  Q-geste.jpg    : (Nora) 7 images du salut, état quirk
Le générateur dessine parfois le mur ou le rebord : ces traits fins sont effacés ici, car
le moteur se sert des vraies fenêtres du bureau.
Sorties : personnages/<id>/sources/{climb,hang,peek,ledge[,quirk]}.png, puis le skin est
reconstruit par son assembleur habituel (qui relit tout le dossier sources/).
"""
import os
import subprocess
import sys

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from importer import cut_out, split_poses  # noqa: E402
from assembler_nora import rows_of, strip, cap_width, scaled  # noqa: E402
from assembler_depart import par_taches  # noqa: E402

ASSEMBLEUR = {"kaze": "assembler_depart.py", "pip": "assembler_depart.py", "nora": "assembler_nora.py"}
# assis au bord dessiné vers la gauche : on le retourne (le personnage regarde à droite)
MIROIR_BORD = {"pip"}
# corrections à l'œil, après lecture de la planche d'aperçu
K_C1 = {}
# « coucou » de face : le chapeau de Pip vu de face paraît plus large
K_PEEK = {"pip": 0.85}
K_C2 = {}


def sans_traits(img, long_min=70, marge=5):
    """Efface les traits fins et droits (mur vertical, rebord horizontal) : suite d'au moins
    `long_min` px de pixels sombres et peu colorés, où le trait reste fin (pas sombre des
    deux côtés à `marge` px, contrairement à l'intérieur des cheveux ou d'un vêtement noir).
    Le moteur se sert des vraies fenêtres du bureau : rien de ce décor ne doit rester."""
    a = np.asarray(img.convert("RGB")).astype(np.int16)
    g = a.mean(axis=2)
    sat = a.max(axis=2) - a.min(axis=2)
    sombre = (g < 140) & (sat < 60)
    out = a.copy()

    def suites(m):
        # longueur de la suite de True qui contient chaque pixel, ligne par ligne
        L = np.zeros(m.shape, np.int32)
        for i in range(m.shape[0]):
            idx = np.flatnonzero(np.diff(np.concatenate(([0], m[i].astype(np.int8), [0]))))
            for s, e in zip(idx[::2], idx[1::2]):
                L[i, s:e] = e - s
        return L

    def fin(m, axe):
        av = np.zeros_like(m)
        ap = np.zeros_like(m)
        if axe == 0:
            av[marge:] = m[:-marge]
            ap[:-marge] = m[marge:]
        else:
            av[:, marge:] = m[:, :-marge]
            ap[:, :-marge] = m[:, marge:]
        return m & ~(av & ap)

    m = suites(fin(sombre, 0)) >= long_min            # traits horizontaux
    m |= suites(fin(sombre, 1).T).T >= long_min       # traits verticaux
    k = m.copy()
    for d in (1, 2, 3):
        k[d:] |= m[:-d]
        k[:-d] |= m[d:]
        k[:, d:] |= m[:, :-d]
        k[:, :-d] |= m[:, d:]
    k &= sat < 60  # ne repeint que le trait et son halo gris, jamais une couleur
    out[k] = 255
    return Image.fromarray(out.astype(np.uint8))


def lignes(gen, nom, comptes):
    img = cut_out(sans_traits(Image.open(os.path.join(gen, nom))), 40)
    rs = rows_of(img)
    if len(rs) == len(comptes):
        return [par_taches(r, n) for r, n in zip(rs, comptes)]
    if len(rs) == 1:
        # tout sur une ligne, de gauche à droite, dans l'ordre des groupes
        poses = par_taches(rs[0], sum(comptes))
        out, i = [], 0
        for n in comptes:
            out.append(poses[i:i + n])
            i += n
        return out
    raise SystemExit(f"{nom} : {len(rs)} lignes trouvées, {len(comptes)} attendues")


def premieres(src, st, n):
    return split_poses(Image.open(os.path.join(src, st + ".png")), n, 6)


def sources(pid):
    base = os.path.join(ROOT, "personnages", pid)
    gen, src = os.path.join(base, "generations"), os.path.join(base, "sources")
    idle = premieres(src, "idle", 3)[0]
    out = {}
    climb, hang = lignes(gen, "C1-grimper.jpg", (4, 2))
    # escalade de profil : même hauteur que l'attente (genou levé, bras tendus vers le haut)
    k1 = K_C1.get(pid) or idle.height / (sum(p.height for p in climb) / len(climb))
    out["climb"] = scaled(climb, k1)
    out["hang"] = scaled(hang, k1)  # même planche, même échelle
    # une version régénérée (-v2, -v3…) remplace la première sans l'effacer
    c2 = max((n for n in os.listdir(gen) if n.startswith("C2-bord")),
             key=lambda n: int(n.split("-v")[1].split(".")[0]) if "-v" in n else 1)
    peek, ledge = lignes(gen, c2, (2, 2))
    if pid in MIROIR_BORD:
        ledge = [p.transpose(Image.FLIP_LEFT_RIGHT) for p in ledge]
    # le haut de la tête sert d'étalon (même vue de trois quarts que l'attente)
    k2 = K_C2.get(pid) or cap_width(idle) / cap_width(ledge[0])
    out["peek"] = scaled(peek, k2 * K_PEEK.get(pid, 1.0))
    out["ledge"] = scaled(ledge, k2)
    if pid == "nora" and os.path.exists(os.path.join(gen, "Q-geste.jpg")):
        geste = par_taches(cut_out(sans_traits(Image.open(os.path.join(gen, "Q-geste.jpg"))), 40), 7)
        out["quirk"] = scaled(geste, idle.height / geste[-1].height)
    for st, poses in out.items():
        strip(poses).save(os.path.join(src, st + ".png"))
    print(pid, ":", ", ".join(f"{st} {len(p)}" for st, p in out.items()), f"(échelles C1 {k1:.2f}, C2 {k2:.2f})")


def main():
    for pid in sys.argv[1:] or list(ASSEMBLEUR):
        sources(pid)
        cmd = [sys.executable, os.path.join(ROOT, "tools", ASSEMBLEUR[pid])]
        if ASSEMBLEUR[pid] == "assembler_depart.py":
            cmd.append(pid)
        subprocess.run(cmd, check=True)


if __name__ == "__main__":
    main()
