#!/usr/bin/env python3
"""Découpe une planche générée (fond blanc uni) en éléments séparés.

    python3 tools/decouper.py <planche.jpg> <dossier_sortie> [--min 400] [--joindre 40] [--noms a,b,c]

Détoure le fond (remplissage depuis les bords, comme importer.py), trouve les
éléments (zones opaques séparées par du vide, petites miettes collées à l'élément
le plus proche), les range par lignes puis de gauche à droite, et écrit un PNG
détouré par élément (01.png, 02.png… ou les noms donnés), plus une planche
numérotée `_index.png` pour vérifier l'ordre.
"""
import argparse
import os
import sys
from PIL import Image, ImageDraw, ImageFilter, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from importer import cut_out  # noqa: E402


def components(alpha, min_area):
    """Boîtes englobantes des composantes connexes (4-voisinage) d'un masque binaire."""
    w, h = alpha.size
    px = alpha.load()
    seen = bytearray(w * h)
    boxes = []
    for y in range(h):
        for x in range(w):
            i = y * w + x
            if seen[i] or px[x, y] == 0:
                continue
            stack = [(x, y)]
            seen[i] = 1
            x0 = x1 = x
            y0 = y1 = y
            n = 0
            while stack:
                cx, cy = stack.pop()
                n += 1
                x0, x1, y0, y1 = min(x0, cx), max(x1, cx), min(y0, cy), max(y1, cy)
                for nx, ny in ((cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)):
                    if 0 <= nx < w and 0 <= ny < h:
                        j = ny * w + nx
                        if not seen[j] and px[nx, ny]:
                            seen[j] = 1
                            stack.append((nx, ny))
            boxes.append([x0, y0, x1 + 1, y1 + 1, n])
    big = [b for b in boxes if b[4] >= min_area]
    small = [b for b in boxes if b[4] < min_area]
    # les miettes (étincelles, éclats) rejoignent l'élément le plus proche s'il est à moins de 40 px
    for s in small:
        cx, cy = (s[0] + s[2]) / 2, (s[1] + s[3]) / 2
        best, bd = None, 1e18
        for b in big:
            dx = max(b[0] - cx, 0, cx - b[2])
            dy = max(b[1] - cy, 0, cy - b[3])
            d = dx * dx + dy * dy
            if d < bd:
                best, bd = b, d
        if best is not None and bd <= 40 * 40:
            best[0], best[1] = min(best[0], s[0]), min(best[1], s[1])
            best[2], best[3] = max(best[2], s[2]), max(best[3], s[3])
    return [tuple(b[:4]) for b in big]


def order(boxes):
    """Par lignes (recouvrement vertical), puis de gauche à droite."""
    boxes = sorted(boxes, key=lambda b: (b[1] + b[3]) / 2)
    rows = []
    for b in boxes:
        cy = (b[1] + b[3]) / 2
        for r in rows:
            if r["y0"] <= cy <= r["y1"]:
                r["items"].append(b)
                r["y0"], r["y1"] = min(r["y0"], b[1]), max(r["y1"], b[3])
                break
        else:
            rows.append({"y0": b[1], "y1": b[3], "items": [b]})
    out = []
    for r in sorted(rows, key=lambda r: r["y0"]):
        out += sorted(r["items"], key=lambda b: b[0])
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--min", type=int, default=400, help="aire minimale d'un élément (px)")
    ap.add_argument("--tolerance", type=int, default=40)
    ap.add_argument("--noms", default="")
    ap.add_argument("--joindre", type=int, default=0, help="réunit les morceaux distants de moins de N px (éclats, étincelles)")
    args = ap.parse_args()
    img = cut_out(Image.open(args.src), args.tolerance)
    small = img.reduce(2)  # recherche des composantes à mi-résolution (rapide)
    mask = small.getchannel("A").point(lambda v: 255 if v > 60 else 0)
    if args.joindre > 0:
        mask = mask.filter(ImageFilter.MaxFilter(2 * (args.joindre // 4) + 1))
    boxes = [(x0 * 2, y0 * 2, x1 * 2, y1 * 2) for x0, y0, x1, y1 in order(components(mask, args.min // 4))]
    names = [n for n in args.noms.split(",") if n]
    os.makedirs(args.dst, exist_ok=True)
    pad = 4
    W, H = img.size
    files = []
    for k, (x0, y0, x1, y1) in enumerate(boxes):
        crop = img.crop((max(0, x0 - pad), max(0, y0 - pad), min(W, x1 + pad), min(H, y1 + pad)))
        bb = crop.getchannel("A").point(lambda v: 255 if v > 20 else 0).getbbox()
        if bb:
            crop = crop.crop(bb)
        name = names[k] if k < len(names) else f"{k + 1:02d}"
        crop.save(os.path.join(args.dst, name + ".png"))
        files.append((name, (x0, y0, x1, y1)))
    # planche numérotée
    idx = img.convert("RGBA").copy()
    bg = Image.new("RGBA", idx.size, (205, 214, 224, 255))
    bg.alpha_composite(idx)
    d = ImageDraw.Draw(bg)
    try:
        f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 34)
    except OSError:
        f = ImageFont.load_default()
    for name, (x0, y0, x1, y1) in files:
        d.rectangle([x0, y0, x1, y1], outline=(220, 40, 60, 255), width=3)
        d.text((x0 + 4, y0 + 2), name, fill=(220, 40, 60, 255), font=f)
    bg.convert("RGB").save(os.path.join(args.dst, "_index.png"))
    print(f"{len(files)} éléments :", ", ".join(n for n, _ in files))


if __name__ == "__main__":
    main()
