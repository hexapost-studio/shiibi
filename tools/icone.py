"""Icône de l'application (1024 px) : buste de Kaze sur fond pastel arrondi.

    python3 tools/icone.py   ->  packaging/icone-1024.png
"""
from pathlib import Path
from PIL import Image, ImageDraw
import sys

R = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(R / "tools"))
from importer import cut_out  # noqa: E402

S = 1024
ref = Image.open(R / "personnages/kaze/generations/A-reference.jpg")
vue = cut_out(ref.crop((0, 0, ref.width // 3, ref.height)), 40)  # vue de face
bb = vue.getbbox()
vue = vue.crop(bb)
buste = vue.crop((0, 0, vue.width, int(vue.width * 1.0)))  # tête, oreilles, épaules
k = 860 / max(buste.size)
buste = buste.resize((round(buste.width * k), round(buste.height * k)), Image.LANCZOS)

fond = Image.new("RGBA", (S, S))
d = ImageDraw.Draw(fond)
haut, bas = (255, 222, 234), (226, 214, 255)
for y in range(S):
    t = y / S
    d.line([(0, y), (S, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(haut, bas)) + (255,))
masque = Image.new("L", (S, S), 0)
ImageDraw.Draw(masque).rounded_rectangle((40, 40, S - 40, S - 40), radius=200, fill=255)
icone = Image.new("RGBA", (S, S), (0, 0, 0, 0))
icone.paste(fond, (0, 0), masque)
calque = Image.new("RGBA", (S, S), (0, 0, 0, 0))
calque.alpha_composite(buste, ((S - buste.width) // 2, S - 40 - buste.height))
calque.putalpha(Image.composite(calque.getchannel("A"), Image.new("L", (S, S), 0), masque))
icone.alpha_composite(calque)
sortie = R / "packaging" / "icone-1024.png"
icone.save(sortie, optimize=True)
print(sortie)
