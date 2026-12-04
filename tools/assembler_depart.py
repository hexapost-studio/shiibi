#!/usr/bin/env python3
"""Assemble les skins des personnages de départ (Kaze, Pip) à partir de leurs générations.

    python3 tools/assembler_depart.py [kaze] [pip]

Entrées : personnages/<id>/generations/B1-marche.jpg, B2-chute.jpg, B3-assise.jpg
(prompts : personnages/prompts-sprites-depart.md). Même mise en page pour les deux :
  B1 : ligne 1 = 8 images de marche ; ligne 2 = 3 attente + 3 joie
  B2 : ligne 1 = 4 attrapée + 2 chute ; ligne 2 = KO, rebond, debout, accroupie, en l'air
  B3 : ligne 1 = 2 assise + 2 sommeil ; ligne 2 = 2 caressée
  Q-geste (facultatif) : 7 images du geste signature (état quirk, cases 80 à 87)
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
K_QUIRK = {}
# coupes imposées (px) entre deux poses collées du geste : la longue-vue de Pip touche le chapeau voisin
COUPES_GESTE = {"pip": [1474, 1946]}


def sans_ligne_de_sol(img):
    """Efface les traits horizontaux de « sol » que le générateur ajoute parfois : une ligne
    sombre continue sur plus de la moitié de la largeur (un chapeau ou un bras ne l'est pas)."""
    img = img.convert("RGB")
    g = img.convert("L")
    w, h = g.size
    px = g.load()
    out = img.copy()
    d = out.load()
    for y in range(h):
        run = best = 0
        for x in range(0, w, 2):
            run = run + 1 if px[x, y] < 120 else 0
            best = max(best, run)
        if best * 2 > w * 0.5:
            for x in range(w):
                d[x, y] = (255, 255, 255)
    return out


def par_taches(img, n, forcees=()):
    """Sépare n poses régulièrement espacées qui peuvent se toucher (queue, longue-vue).
    Blocs de colonnes non vides ; un bloc trop large (deux poses collées) est coupé à sa
    colonne la moins remplie ; chaque bloc va à la pose dont la case contient son centre."""
    a = img.getchannel("A").point(lambda v: 1 if v > 40 else 0)
    w, h = a.size
    col = [a.crop((x, 0, x + 1, h)).histogram()[1] for x in range(w)]
    pas = w / n
    blocs, x0 = [], None
    for x, c in enumerate(col + [0]):
        if c and x0 is None:
            x0 = x
        if not c and x0 is not None:
            blocs.append((x0, x))
            x0 = None
    def couper(b):
        x0, x1 = b
        f = [x for x in forcees if x0 < x < x1]
        if f:
            return couper((x0, f[0])) + couper((f[0], x1))
        if x1 - x0 <= pas * 1.4:
            return [b]
        m = min(range(x0 + int(pas * 0.4), x1 - int(pas * 0.4)), key=lambda x: col[x])
        return couper((x0, m)) + couper((m + 1, x1))
    blocs = [c for b in blocs for c in couper(b) if sum(col[c[0]:c[1]]) > 30]
    groupes = [[] for _ in range(n)]
    for x0, x1 in blocs:
        groupes[min(n - 1, int((x0 + x1) / 2 / pas))].append((x0, x1))
    poses = []
    for g in groupes:
        if not g:
            continue
        x0, x1 = min(b[0] for b in g), max(b[1] for b in g)
        p = Image.new("RGBA", (x1 - x0, h), (0, 0, 0, 0))
        for b in g:
            p.alpha_composite(img.crop((b[0], 0, b[1], h)), (b[0] - x0, 0))
        poses.append(p.crop(p.getbbox()))
    return poses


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
    # geste signature (facultatif) : une ligne de 8 images, à l'échelle de l'attente
    if os.path.exists(os.path.join(gen, "Q-geste.jpg")):
        geste = par_taches(cut_out(sans_ligne_de_sol(Image.open(os.path.join(gen, "Q-geste.jpg"))), 40), 7,
                           COUPES_GESTE.get(pid, ()))
        # figures debout en entier : on compare les hauteurs (la dernière image est debout de profil)
        out["quirk"] = scaled(geste, K_QUIRK.get(pid) or calm[0].height / geste[-1].height)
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
