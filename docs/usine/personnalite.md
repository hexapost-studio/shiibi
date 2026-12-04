# Personnalité d'un chibi (`[personality]`)

Tous les chibis partagent la même grille d'animations. Ce qui les rend différents, c'est leur **caractère** : ce qu'ils choisissent de faire quand on les laisse tranquilles, à quelle vitesse, et leur **geste signature**.

On l'écrit dans `personnages/<id>/personality.toml` ; `tools/importer.py` le recopie dans le `template.toml` du skin (on peut aussi l'écrire directement dans `template.toml`).

```toml
[personality]
walk_speed = 58          # points par seconde (40 par défaut)
sleep_after = 120        # secondes sans contact avant de s'endormir (180)
jump_speed = 500         # élan du saut au double-clic (430)
# envies, pesées entre elles à chaque fin de pause (pas besoin que la somme fasse 1)
mood = { walk = 0.50, sit = 0.10, happy = 0.15, quirk = 0.15, stay = 0.10 }
idle_secs = [1.2, 3.5]   # durée d'une pause debout (min, max)
walk_secs = [3.0, 9.0]   # durée d'une balade
sit_secs = [4.0, 10.0]   # temps assis
quirk_loops = 2          # nombre de fois que le geste est joué d'affilée

[reactions]              # dans personality.toml : remplacent celles par défaut
quirk = { face = "happy", emote = "sparkle", secs = 1.5 }
cursor_near = { face = "curious", emote = "question", radius = 200.0 }
```

| Envie | Ce que fait le chibi |
|---|---|
| `walk` | part se promener d'un côté ou de l'autre |
| `sit` | s'assoit un moment |
| `happy` | petit bond de joie, sans raison |
| `quirk` | son geste signature (s'il est dessiné, sinon jamais choisi) |
| `stay` | reste debout encore un peu |

Sans bloc `[personality]`, le chibi garde le comportement d'origine (marche 55 %, assis 20 %, reste 25 %).

## Le geste signature (état `quirk`)

Cases **80 à 87** de la grille du corps, 8 images au plus, en boucle. Une planche générée d'une seule ligne (`personnages/<id>/generations/Q-geste.jpg`, prompts dans `personnages/prompts-gestes-signature.md`), découpée par `tools/assembler_depart.py`.

| Chibi | Caractère | Geste |
|---|---|---|
| Kaze | vive, curieuse, s'endort tôt | court après sa queue puis la serre contre elle |
| Pip | flâneuse, fière, veille tard | regarde à la longue-vue puis redresse son chapeau |
| Nora | sérieuse, patrouille, sourit peu | salut au garde-à-vous (à générer) |
| Mochi | calme, casanier, s'assoit souvent | aucun pour l'instant |
