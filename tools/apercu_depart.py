"""Planche d'aperçu des personnages de départ + bannière du README.

    python3 tools/apercu_depart.py   (après tools/site_sprites.py)
Sorties : apercus/depart-kaze-pip.jpg, docs/site/banniere.png
"""
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

R = Path(__file__).resolve().parent.parent
SP = R / "docs" / "site" / "sprites"
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def font(n):
    try:
        return ImageFont.truetype(FONT, n)
    except OSError:
        return ImageFont.load_default()


def planche():
    skins = {s["id"]: s for s in json.loads((SP / "skins.json").read_text())}
    etats = ["idle", "walk", "happy", "jump", "grab", "fall", "land", "sit", "sleep", "petted", "quirk"]
    C, L = 128, 130
    largeur = L + 8 * C + 40
    blocs = []
    for pid, fond in (("kaze", (255, 236, 242)), ("pip", (232, 240, 255))):
        ref = Image.open(R / "personnages" / pid / "generations" / "A-reference.jpg").convert("RGB")
        ref = ref.resize((largeur - 40, (largeur - 40) * ref.height // ref.width))
        h = 60 + ref.height + 20 + len(etats) * (C + 6)
        b = Image.new("RGB", (largeur, h), fond)
        d = ImageDraw.Draw(b)
        d.text((20, 14), f"{skins[pid]['name']}  ·  référence + animations (images du skin)", fill=(42, 34, 51), font=font(30))
        b.paste(ref, (20, 60))
        y = 60 + ref.height + 20
        for e in etats:
            if e not in skins[pid]["states"]:
                continue
            st = Image.open(SP / pid / f"{e}.png").convert("RGBA")
            d.text((20, y + C // 2 - 12), e, fill=(107, 96, 120), font=font(22))
            bg = Image.new("RGBA", st.size, (255, 255, 255, 255))
            bg.alpha_composite(st)
            b.paste(bg.convert("RGB"), (L, y))
            y += C + 6
        blocs.append(b)
    out = Image.new("RGB", (largeur, sum(b.height for b in blocs)), "white")
    y = 0
    for b in blocs:
        out.paste(b, (0, y))
        y += b.height
    out.save(R / "apercus" / "depart-kaze-pip.jpg", quality=90)


def banniere():
    W, H, S = 1640, 400, 300
    im = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(im)
    haut, bas = (255, 236, 244), (238, 230, 255)
    for y in range(H):
        t = y / H
        d.line([(0, y), (W, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(haut, bas)) + (255,))
    for cx, cy, r, c in ((180, 110, 80, (255, 214, 228)), (1460, 90, 70, (214, 230, 255))):
        d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=c + (255,))
    poses = [("kaze", "idle", 0), ("pip", "happy", 2), ("nora", "idle", 0), ("default", "idle", 0)]
    x = (W - len(poses) * S) // 2
    for pid, e, f in poses:
        st = Image.open(SP / pid / f"{e}.png").convert("RGBA")
        c = st.crop((f * 128, 0, f * 128 + 128, 128)).resize((S, S), Image.LANCZOS)
        im.alpha_composite(c, (x, H - S - 30))
        x += S
    d.rounded_rectangle((60, H - 46, W - 60, H - 24), radius=11, fill=(255, 255, 255, 170))
    im.save(R / "docs" / "site" / "banniere.png", optimize=True)


if __name__ == "__main__":
    planche()
    banniere()
