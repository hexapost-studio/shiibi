# Sprites de départ : Kaze et Pip (prompts)

Deux personnages **originaux**, livrés avec le dépôt public. Modèle Treg `reapi.image-gen.gemini-3-pro-image`, 2K, 0,03 $ l'image.
Par personnage : 1 référence (passe A, 16:9) + 3 planches d'animation (passe B, 21:9, référence dans `image_urls`) = 4 images = 0,12 $.
**Total : 8 images = 0,24 $** (solde Treg 10,02 $).

## Blocs personnage

**Kaze** (yōkai renarde × néon cyberpunk) :
`Kaze: 2.5-head-tall chibi girl, fluffy short white hair with teal tips, white fox ears with teal inner fur, one big fluffy fox tail with thin glowing teal circuit lines, large violet eyes, oversized red-and-white haori-style hoodie with small glowing teal tech panels on the sleeves, black shorts, white tabi socks, chunky black sneakers with teal soles, a tiny round paper-lantern charm on the hip.`

**Pip** (pirate des nuages × petite sorcière) :
`Pip: 2.5-head-tall chibi girl, copper-orange hair in two short thick braids, bright green eyes, freckles, a big floppy navy witch hat folded into a tricorn shape with a gold star buckle and a white feather, short navy captain coat with gold buttons over a cream blouse, a small red neck scarf, puffy brown shorts, purple-and-white striped stockings, brown cuffed boots.`

Commun aux deux : `Style: clean thick dark outline, two-tone cel shading, flat colors, cute anime chibi.`

## Passe A : référence (1 image, 16:9)

```
Character reference sheet of {BLOC}
Three full-body views side by side: front, side view facing right, back.
Neutral standing pose, arms down, neutral expression with eyes open.
Every view exactly the same scale and height, feet on the same baseline.
Flat pure white #FFFFFF background, no ground shadow, no text, no other characters, no props.
```

## Passe B : 3 planches (21:9), bloc commun

« Animation frames of the same chibi character as the reference image ({NOM}), empty hands. Side 3/4 view facing right in every frame. Every frame exactly the same scale and head size as the reference, feet on the same baseline except airborne frames. Each frame isolated with wide empty margins, nothing crosses between frames. Clean thick dark outline, two-tone cel shading, flat colors, cute anime chibi. Flat pure white #FFFFFF background, no ground shadow, no text, no other characters, no hands of anyone else, no props, no motion lines. Two rows, left to right. »

1. **Marche, repos, joie.** Row 1: 8 frames, one full walk cycle (Kaze : bouncy light-footed walk, tail swaying ; Pip : swaggering little sailor walk, arms swinging), contact, down, passing, up for each leg. Row 2: 3 frames calm breathing while standing (neutral, slightly lower, lowest), then 3 frames happy: small crouch, little hop with both arms up, landing with a big smile.
2. **Attrapée, chute, atterrissage, saut.** Row 1: 4 frames being lifted by the collar from above (holder not shown), legs dangling and swinging left, center, right, center, pouting; then 2 frames falling through the air, arms up (Kaze : ears flattened, tail puffed ; Pip : holding her hat on). Row 2: 3 frames landing (squashed flat, bouncing up, standing again), then 2 frames jump (crouch, airborne with knees bent).
3. **Assise, sommeil, caressée.** Row 1: 2 frames sitting on the ground, legs forward, breathing in and out; then 2 frames asleep sitting (Kaze : curled in her own tail ; Pip : hat slipping over her eyes), breathing in and out. Row 2: 2 frames leaning into an invisible head pat, eyes closed happily, shoulders raised (Kaze : tail wagging).

Sorties : `personnages/{kaze,pip}/generations/A-reference.jpg`, `B1-marche.jpg`, `B2-chute.jpg`, `B3-assise.jpg`. Assemblage en skin : `skins/{kaze,pip}/` comme Nora.
