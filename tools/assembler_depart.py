#!/usr/bin/env python3
"""Assemble les skins des personnages de départ (Kaze, Pip) à partir de leurs générations.

    python3 tools/assembler_depart.py [kaze] [pip]

Entrées : personnages/<id>/generations/B1-marche.jpg, B2-chute.jpg, B3-assise.jpg
(prompts : personnages/prompts-sprites-depart.md). Même mise en page pour les deux :
  B1 : ligne 1 = 8 images de marche ; ligne 2 = 3 attente + 3 joie
  B2 : ligne 1 = 4 attrapée + 2 chute ; ligne 2 = KO, rebond, debout, accroupie, en l'air
  B3 : ligne 1 = 2 assise + 2 sommeil ; ligne 2 = 2 caressée
Sorties : personnages/<id>/sources/<état>.png, puis tools/importer.py -> skins/<id>/.
"""
import os
import subprocess
import sys
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from importer import cut_out, split_poses  # noqa: E402
from assembler_nora import rows_of, strip, cap_width, scaled  # noqa: E402

NOMS = {"kaze": "Kaze", "pip": "Pip"}
# correction à l'œil de l'échelle des poses assises (le chapeau de Pip vu d'en haut paraît plus large)
K3 = {"pip": 0.80}


def sans_ligne_de_sol(img):
    """Efface les traits horizontaux de « sol » que le générateur ajoute parfois."""
    img = img.convert("RGB")
    g = img.convert("L")
    w, h = g.size
    px = g.load()
    out = img.copy()
    d = out.load()
    for y in range(h):
        sombres = sum(1 for x in range(0, w, 4) if px[x, y] < 120)
        if sombres > (w // 4) * 0.6:
            for x in range(w):
                d[x, y] = (255, 255, 255)
    return out


def lignes(gen, nom, comptes):
    img = cut_out(sans_ligne_de_sol(Image.open(os.path.join(gen, nom))), 40)
    rs = rows_of(img)
    if len(rs) != len(comptes):
        raise SystemExit(f"{nom} : {len(rs)} lignes trouvées, {len(comptes)} attendues")
    return [split_poses(r, n, 6) for r, n in zip(rs, comptes)]


def sources(pid):
    base = os.path.join(ROOT, "personnages", pid)
    gen, src = os.path.join(base, "generations"), os.path.join(base, "sources")
    os.makedirs(src, exist_ok=True)
    walk, calm = lignes(gen, "B1-marche.jpg", (8, 6))
    held, ground = lignes(gen, "B2-chute.jpg", (6, 5))
    seated, petted = lignes(gen, "B3-assise.jpg", (4, 2))
    ref = cap_width(calm[0])
    # chaque planche est ramenée à l'échelle de l'attente (largeur du haut de la tête)
    k2 = ref / cap_width(ground[2])
    k3 = K3.get(pid) or ref / cap_width(seated[0])
    out = {
        "idle": calm[:3],
        "walk": walk,
        "happy": calm[3:6],
        "jump": scaled([ground[3], ground[4]], k2),
        "grab": scaled(held[:4], k2),
        "fall": scaled(held[4:6], k2),
        "land": scaled([ground[3], ground[1], ground[2]], k2),
        "ko": scaled([ground[0]], k2),
        "sit": scaled(seated[:2], k3),
        "sleep": scaled(seated[2:4], k3),
        "petted": scaled(petted, k3),
    }
    for st, poses in out.items():
        strip(poses).save(os.path.join(src, st + ".png"))
    print(pid, ":", ", ".join(f"{st} {len(p)}" for st, p in out.items()), f"(échelles B2 {k2:.2f}, B3 {k3:.2f})")
    return src


def main():
    for pid in sys.argv[1:] or list(NOMS):
        src = sources(pid)
        subprocess.run([sys.executable, os.path.join(ROOT, "tools", "importer.py"), src, os.path.join(ROOT, "skins", pid),
                        "--name", NOMS[pid], "--id", pid, "--license", "CC-BY-4.0"], check=True)


if __name__ == "__main__":
    main()
