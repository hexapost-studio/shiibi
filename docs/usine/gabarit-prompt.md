# Gabarit de prompt (génération IA)

Modèle par défaut : **Gemini 3 Pro Image (Nano Banana Pro) via Treg, fournisseur reAPI**.
- Endpoint : `reapi.image-gen.gemini-3-pro-image`
- Coût : 0,03 $ en 1K ou 2K.
- Accepte jusqu'à 14 images de référence (`image_urls`).
- Rendu asynchrone : `reapi.tasks.get` avec l'id, gratuit.
- Le conteneur cloud ne peut pas télécharger le résultat (proxy) : on le télécharge depuis le Mac (curl), puis on le transfère.

Règles qui valent pour **toutes** les passes. Elles viennent de l'essai 1 (voir [journal-essais.md](journal-essais.md)) :

| Défaut observé | Correction dans le prompt |
|---|---|
| Une main étrangère dans la pose « caressé » | « no other characters, no hands, no props, no text » |
| Jambe coupée, morceau de la pose voisine | « each pose isolated in its own cell with wide empty margins, nothing crosses the cell borders » |
| Échelle variable selon la pose | « every pose exactly the same scale, same head size » + référence maîtresse |
| Visage dessiné dans le corps | passe B : « eyes open, neutral closed mouth » ; visages en passe C |
| Une seule image par état | passe B : une bande par état, nombre d'images imposé |
| Fond blanc à détourer | « flat pure white #FFFFFF background, no shadow on the ground » (détourage par remplissage depuis les bords) |

Toujours : **montrer le prompt et le prix à l'utilisateur avant d'appeler**, noter l'essai dans le journal, puis compiler une planche d'aperçu.

## Bloc personnage (repris de la fiche)

```
{NOM}: {niveau chibi, ex. 2.5-head-tall chibi}, {cheveux}, {yeux}, {tenue}, {signes distinctifs}.
Style: clean thick dark outline, two-tone cel shading, flat colors, anime chibi.
```

## Passe A : planche de référence (1 image)

```
Character reference sheet of {BLOC PERSONNAGE}
Three full-body views side by side: front, side view facing right, back.
Neutral standing pose, arms down, neutral expression with eyes open.
Every view exactly the same scale and height, feet on the same baseline.
Flat pure white #FFFFFF background, no ground shadow, no text, no other characters, no props.
```
Format : `size 16:9`, `2K`. Sortie : `personnages/<id>/generations/A-reference.jpg`.

## Passe B : bande d'un état (1 image par état)

À appeler avec la référence maîtresse dans `image_urls`.

```
Animation frames of the same character as the reference image: {BLOC PERSONNAGE}
{N} frames in a single horizontal row, left to right, showing {DESCRIPTION DE L'ÉTAT}.
Side 3/4 view facing right in every frame. Eyes open, neutral closed mouth in every frame.
Every frame exactly the same scale and head size as the reference, feet on the same baseline
(except airborne frames), each frame isolated with wide empty margins, nothing crosses
between frames. Flat pure white #FFFFFF background, no ground shadow, no text,
no other characters, no hands, no props, no motion lines.
```

| État | N | {DESCRIPTION DE L'ÉTAT} |
|---|---|---|
| idle | 3 | a calm breathing cycle while standing: neutral, body slightly lower, body lowest |
| walk | 8 | one full walk cycle, contact, down, passing, up, for each leg |
| sit | 2 | sitting on the ground with legs forward and hands in the lap, breathing in and out |
| happy | 3 | crouch to jump, small hop with both arms up, landing |
| grab | 4 | being held up by the hood from above (holder not shown), arms up, legs dangling and swinging left, center, right, center |
| fall | 2 | falling through the air, arms up, legs apart, two alternating positions |
| land | 3 | squashed flat on landing, bouncing up, standing again |
| jump | 2 | crouching before a jump, airborne with knees bent |
| sleep | 2 | sitting asleep, head tilted, hugging knees, breathing in and out |
| petted | 2 | leaning into an invisible head pat, eyes still open, shoulders raised happily |

Format : `size 21:9` pour 8 images, `16:9` pour 2 à 4. `2K`.

## Passe C : visages (1 image)

```
Facial expression sheet of the same character as the reference image, head only,
same 3/4 angle facing right, 10 expressions in a 5x2 grid, in this exact order:
neutral, eyes closed (blink), gentle closed-eye smile, surprised, puffed cheeks annoyed,
sad, curious head tilt, sleepy half-closed eyes, very happy open-mouth smile, pout.
Every head exactly the same size and position in its cell. Flat pure white background,
no text, no hands.
```
Le moteur n'utilise que l'intérieur du visage (yeux, sourcils, bouche, joues) : `tools/` le découpe sur l'ancre. Les regards gauche, face et droite sont produits par décalage de l'iris, pas par l'IA.

## Passe D : émotes (optionnelle)

```
Set of 10 manga emote symbols in a single row: heart, anger vein, sweat drop,
exclamation mark, question mark, small z, two z, three z, sparkles, music note.
Thick dark outline, flat bright colors, flat pure white background, no text, no character.
```

## Personnages existants

On ne génère jamais un personnage existant (anime, jeu, marque), même pour un usage personnel, et on ne donne pas d'images de ce personnage comme références. On peut s'inspirer d'un **style** (chibi, cel shading, contour épais), à condition que le design soit clairement original : autre nom, autre coiffure et couleur de cheveux, autres yeux, autre tenue et autres insignes.

Pour un skin personnel fait de sprites que l'utilisateur possède ou dessine lui-même : [importer.md](importer.md).
