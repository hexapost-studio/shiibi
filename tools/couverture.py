"""Planche de couverture des poses : quelles poses chaque personnage livré possède.

    python3 tools/couverture.py   ->  apercus/couverture-poses.png
"""
import datetime
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
COLS = [("idle", "repos"), ("walk", "marche"), ("sit", "assis"), ("happy", "joie"), ("grab", "attrapé"),
        ("fall", "chute"), ("land", "atterrit"), ("jump", "saut"), ("sleep", "dodo"), ("petted", "câlin"),
        ("ko", "K.O."), ("quirk", "geste"), ("FACE", "visage séparé"), ("climb", "grimper"),
        ("hang", "suspendu"), ("peek", "coucou"), ("ledge", "assis au bord")]
CHARS = [("default", "Mochi"), ("kaze", "Kaze"), ("pip", "Pip"), ("nora", "Nora")]


def main():
    f, b, t = (ImageFont.truetype(FONT, 13), ImageFont.truetype(BOLD, 15), ImageFont.truetype(BOLD, 20))
    C, L, H = 96, 110, 40
    sheet = Image.new("RGB", (L + C * len(COLS) + 10, H + 60 + (C + 10) * len(CHARS) + 60), (250, 244, 236))
    d = ImageDraw.Draw(sheet)
    d.text((10, 10), f"Couverture des poses par personnage ({datetime.date.today():%d/%m/%Y})", font=t, fill=(40, 30, 50))
    for j, (_, lab) in enumerate(COLS):
        d.text((L + j * C + 4, 50), lab, font=f, fill=(40, 30, 50) if j < 12 else (120, 80, 160))
    d.text((L + 13 * C + 4, 32), "nouveaux (bureau) →", font=f, fill=(120, 80, 160))
    for i, (sid, name) in enumerate(CHARS):
        y = H + 40 + i * (C + 10)
        d.text((10, y + C // 2 - 8), name, font=b, fill=(40, 30, 50))
        tpl = tomllib.load(open(ROOT / f"skins/{sid}/template.toml", "rb"))
        sh = tpl["sheets"]["body"]
        im = Image.open(ROOT / f"skins/{sid}" / sh["file"]).convert("RGBA")
        cw, ch = sh["cell"]
        nc = im.width // cw
        for j, (k, _) in enumerate(COLS):
            x = L + j * C
            box = (x + 2, y, x + C - 2, y + C)
            if k == "FACE":
                ok = "face" in tpl["sheets"]
                d.rounded_rectangle(box, 8, fill=(220, 245, 225) if ok else (255, 225, 225))
                d.text((x + 10, y + C // 2 - 8), "oui" if ok else "non : peint\ndans le corps", font=f, fill=(40, 30, 50))
                continue
            st = tpl["states"].get(k)
            if not st:
                d.rounded_rectangle(box, 8, fill=(255, 225, 225))
                d.text((x + C // 2 - 22, y + C // 2 - 8), "manque", font=f, fill=(190, 40, 60))
                continue
            fr = st["frames"]
            i0 = fr[0] if k == "idle" else fr[len(fr) // 2]
            cell = im.crop(((i0 % nc) * cw, (i0 // nc) * ch, (i0 % nc) * cw + cw, (i0 // nc) * ch + ch))
            cell = cell.resize((C - 8, C - 8), Image.LANCZOS)
            d.rounded_rectangle(box, 8, fill=(255, 255, 255))
            sheet.paste(cell, (x + 4, y + 4), cell)
            d.text((x + 6, y + C - 16), f"{len(set(fr))} im.", font=f, fill=(120, 120, 120))
    yb = H + 40 + len(CHARS) * (C + 10) + 8
    d.text((10, yb), "Rose = pose absente. « visage séparé » = clignement, regard et expressions animés par le moteur.", font=f, fill=(40, 30, 50))
    d.text((10, yb + 20), "Les 4 poses violettes servent aux interactions bureau (grimper aux fenêtres, s'y suspendre, jeter un œil, s'asseoir au bord).", font=f, fill=(40, 30, 50))
    out = ROOT / "apercus/couverture-poses.png"
    sheet.save(out)
    print(out)


if __name__ == "__main__":
    main()
