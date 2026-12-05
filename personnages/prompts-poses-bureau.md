# Poses « bureau » et poses manquantes (passe C)

But : que chaque personnage ait toutes les poses de la grille étendue (voir `docs/usine/grille-standard.md`),
y compris les 4 nouvelles poses des interactions bureau : grimper (`climb`), suspendu (`hang`),
coucou (`peek`), assis au bord (`ledge`).

Modèle Treg `reapi.image-gen.gemini-3-pro-image`, 21:9, 2K, 0,03 $ l'image.
Référence A du personnage dans `image_urls` (lien raw GitHub du dépôt public).

| Personnage | Images | Contenu | Prix |
|---|---|---|---|
| Kaze | C1, C2 | grimper 4 + suspendu 2 ; coucou 2 + assis au bord 2 | 0,06 $ |
| Pip | C1, C2 | idem | 0,06 $ |
| Nora | C1, C2, Q | idem + geste signature (salut militaire, 7 images) | 0,09 $ |
| Mochi | — | dessiné par le code (`tools/gen_mochi.py`) : K.O., geste, 4 poses bureau | 0 $ |
| **Total** | **7 images** | | **0,21 $** |

## Bloc commun (C1 et C2)

« Animation frames of the same chibi character as the reference image ({NOM}). Every frame exactly the same
scale and head size as the reference. Each frame isolated with wide empty margins, nothing crosses between
frames. Clean thick dark outline, two-tone cel shading, flat colors, cute anime chibi. Flat pure white #FFFFFF
background, no wall, no ledge, no window, no ground line, no ground shadow, no text, no other characters,
no motion lines, no props. Two rows, left to right. »

Le mur et le rebord ne sont **pas** dessinés : ce sont les vraies fenêtres du bureau.

## C1 : grimper et suspendu

« Row 1: 4 frames climbing up an invisible vertical wall that is just to the right of the character, side view
facing right: both hands pressed flat on the invisible wall above the head, one knee raised, then the other
hand reaching higher, then the other knee raised, then back to the first pose, a smooth climbing loop,
determined expression. Row 2: 2 frames hanging from an invisible horizontal ledge just above the head, front
view, both arms straight up holding on with both hands, legs dangling and swinging slightly left then right,
worried little face. {DÉTAIL C1} »

- Kaze : « Her tail hangs down and sways. »
- Pip : « Her hat stays on, tilted. »
- Nora : « Her cap stays on, serious face. »

## C2 : coucou et assis au bord

« Row 1: 2 frames peeking up from behind an invisible horizontal edge at the bottom of the frame: only the head,
the shoulders and both hands visible, hands gripping the invisible edge, the lower body hidden below the
edge and simply cut off by a straight horizontal line at chest height; first frame eyes looking right
curiously, second frame a big smile. Row 2: 2 frames sitting on an invisible edge, side 3/4 view facing right,
seat at mid-height of the body, both legs hanging down over the edge, kicking the feet alternately (left foot
forward, then right foot forward), relaxed happy face. {DÉTAIL C2} »

- Kaze : « Her tail hangs down over the edge. »
- Pip : « She leans back on her hands. »
- Nora : « She sits straight, hands on her knees. »

## Q : Nora, salut au garde-à-vous (geste signature)

Bloc de `prompts-gestes-signature.md` (une rangée de 8 images, boucle), puis :
« Nora stands at attention, heels together, brings her right hand up to the cap visor in a crisp military
salute, holds it for two frames, then lowers it and relaxes with a tiny proud smile. Side 3/4 view facing
right in every frame. No props. »

Sorties : `personnages/{id}/generations/C1-grimper.jpg`, `C2-bord.jpg`, `Q-geste.jpg` (Nora).

## C2 de Nora, version 2 (0,03 $)

La première C2 de Nora avait perdu la casquette (et ajoutait une natte). Régénérée avec le même prompt,
`A-reference-v2.jpg` et `Q-geste.jpg` en références, plus : « She always wears her olive officer peaked cap
with the brass aviator goggles on it, exactly as in the reference images, in every frame, including the
peeking frames. Same short blue-black bob with blunt bangs, no braid, white gloves, olive uniform, brown
boots. » Sortie : `nora/generations/C2-bord-v2.jpg` (l'assembleur prend la version la plus récente).
