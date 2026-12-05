"""Bannière de couverture pour la page Ko-fi (ko-fi.com/hexapost), sans génération payante.

Assemble les cases 256 px des skins (Kaze, Pip, Nora, Mochi + calque visage) sur un fond dégradé.
    python3 tools/couverture_kofi.py
Sortie : apercus/couverture-kofi.png (2400 x 800) + apercus/couverture-kofi-maquette.png (aperçu recadré façon Ko-fi)
"""
import random, tomllib
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageFont

R = Path(__file__).resolve().parent.parent
W, H = 2400, 800   # Ko-fi recommande 3:1 (1200 x 400) pour éviter le recadrage
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
POSES = [("kaze", 19, None), ("pip", 19, None), ("nora", 83, None), ("default", 19, "happy")]
EMOTES = [("kaze", "sparkle", -0.30, 0.10), ("pip", "note", 0.32, 0.08), ("nora", "sparkle", 0.30, 0.04), ("default", "heart", 0.34, 0.02)]


def case(skin, f, expr):
    t = tomllib.loads((R / "skins" / skin / "template.toml").read_text())
    fe = t["sheets"]["body"]
    cw, ch = fe["cell"]
    b = Image.open(R / "skins" / skin / fe["file"]).convert("RGBA")
    cols = b.width // cw
    c = b.crop(((f % cols) * cw, (f // cols) * ch, (f % cols + 1) * cw, (f // cols + 1) * ch))
    fc = t.get("face", {})
    if expr and str(f) in fc.get("anchors", {}):
        fs = t["sheets"]["face"]
        fw, fh = fs["cell"]
        img = Image.open(R / "skins" / skin / fs["file"]).convert("RGBA")
        i = fc["expressions"].index(expr)
        v = img.crop((fw, i * fh, 2 * fw, (i + 1) * fh))
        ax, ay = fc["anchors"][str(f)]
        d = t.get("render", {}).get("density", 2)
        c.alpha_composite(v, (round(ax * d - fw / 2), round(ay * d - fh / 2)))
    return c, t


def emote(skin, t, nom, taille):
    fe = t["sheets"]["emotes"]
    ew, eh = fe["cell"]
    img = Image.open(R / "skins" / skin / fe["file"]).convert("RGBA")
    i = t["emotes"]["index"][nom]
    cols = img.width // ew
    e = img.crop(((i % cols) * ew, (i // cols) * eh, (i % cols + 1) * ew, (i // cols + 1) * eh))
    return e.resize((taille, taille), Image.LANCZOS)


def fond():
    im = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(im)
    haut, bas = (255, 232, 242), (232, 226, 255)
    for x in range(W):
        t = x / W
        d.line([(x, 0), (x, H)], fill=tuple(round(a + (b - a) * t) for a, b in zip(haut, bas)) + (255,))
    couche = im.copy()   # flou sur le dégradé lui-même : pas de halo sombre
    dc = ImageDraw.Draw(couche)
    rnd = random.Random(7)
    for cx, cy, r, c in ((260, 120, 150, (255, 205, 224)), (2180, 140, 170, (205, 222, 255)),
                         (1200, 860, 300, (255, 240, 200)), (720, -40, 120, (220, 245, 240)), (1720, 740, 160, (240, 215, 255))):
        dc.ellipse((cx - r, cy - r, cx + r, cy + r), fill=c + (255,))
    im = couche.filter(ImageFilter.GaussianBlur(40))
    d = ImageDraw.Draw(im)
    for _ in range(70):  # petites étoiles
        x, y, r = rnd.randrange(W), rnd.randrange(H), rnd.choice((2, 3, 3, 4))
        d.ellipse((x - r, y - r, x + r, y + r), fill=(255, 255, 255, rnd.randrange(140, 230)))
    return im


def main():
    im = fond()
    S = 430                       # cases 256 → 430 px
    pas = 360
    x0 = (W - 3 * pas - S) // 2   # tout dans la zone centrale : Ko-fi rogne les côtés sur les écrans étroits                     # titre à gauche ; l'avatar Ko-fi masque le bas gauche
    sol = H - 34
    ombre = Image.new("RGBA", (W, H))
    do = ImageDraw.Draw(ombre)
    for i in range(len(POSES)):
        cx = x0 + i * pas + S // 2
        do.ellipse((cx - 95, sol - 16, cx + 95, sol + 10), fill=(120, 90, 150, 70))
    im.alpha_composite(ombre.filter(ImageFilter.GaussianBlur(6)))
    for i, ((skin, f, expr), (_, em, dx, dy)) in enumerate(zip(POSES, EMOTES)):
        c, t = case(skin, f, expr)
        c = c.resize((S, S), Image.LANCZOS)
        bbox = c.getbbox()
        x, y = x0 + i * pas, sol - bbox[3]
        im.alpha_composite(c, (x, y))
        e = emote(skin, t, em, 96)
        im.alpha_composite(e, (int(x + S / 2 + dx * S - 42), int(y + bbox[1] + dy * S - 30)))
    d = ImageDraw.Draw(im)
    f1 = ImageFont.truetype(FONT, 104)
    f2 = ImageFont.truetype(FONT, 38)
    titre, sous = "shiibi", "tiny chibis living on your desktop  ·  free & open source"
    def centre(y, txt, f, c, dx=0):
        w = d.textlength(txt, font=f)
        d.text(((W - w) / 2 + dx, y), txt, font=f, fill=c)
    centre(42 + 6, titre, f1, (190, 150, 210, 160), 5)
    centre(42, titre, f1, (70, 46, 96))
    centre(168, sous, f2, (110, 86, 140))
    out = im.convert("RGB")
    out.save(R / "apercus" / "couverture-kofi.png", optimize=True)
    # aperçu réseaux sociaux 2:1 (Ko-fi : 600 x 300 conseillé) : zone centrale de la couverture
    out.crop((450, 25, 1950, 775)).resize((1200, 600), Image.LANCZOS).save(R / "apercus" / "apercu-social-kofi.png", optimize=True)

    # maquette : comment Ko-fi l'affiche (bandeau ~ 4,3:1 sur ordinateur, avatar en bas à gauche)
    m = out.resize((1512, 504), Image.LANCZOS).convert("RGBA")
    dm = ImageDraw.Draw(m)
    dm.ellipse((272, 430, 392, 550), fill=(255, 255, 255, 255), outline=(220, 210, 230), width=3)
    dm.text((300, 480), "avatar", fill=(150, 150, 150))
    maq = Image.new("RGB", (1512, 600), (244, 238, 250))
    maq.paste(m.convert("RGB"), (0, 0))
    ImageDraw.Draw(maq).ellipse((272, 430, 392, 550), fill=(255, 255, 255), outline=(220, 210, 230), width=3)
    ImageDraw.Draw(maq).text((410, 525), "Hexapost   ko-fi.com/hexapost", fill=(40, 30, 50), font=ImageFont.truetype(FONT, 26))
    maq.save(R / "apercus" / "couverture-kofi-maquette.png")


if __name__ == "__main__":
    main()
