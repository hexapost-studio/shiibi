# Usine à chibis : documents de référence

shiibi produit des mascottes en série. Chaque nouveau personnage suit **le même chemin**, avec les mêmes documents, pour éviter de refaire les mêmes erreurs (débords, échelles qui changent, visage collé au corps, accessoires parasites).

| Document | Sert à |
|---|---|
| [grille-standard.md](grille-standard.md) | Le contrat entre les images et le moteur : tailles, cellules, index des états, ancres, calques. **Ne jamais s'en écarter.** |
| [../../personnages/_modele/fiche.md](../../personnages/_modele/fiche.md) | Fiche modèle à copier pour chaque personnage : proportions, palette, signes distinctifs, interdits. |
| [gabarit-prompt.md](gabarit-prompt.md) | Les prompts de génération IA, en 4 passes, avec les corrections apprises. |
| [checklist-validation.md](checklist-validation.md) | Les contrôles à passer avant d'accepter une planche, puis un skin. |
| [journal-essais.md](journal-essais.md) | Chaque essai de génération : prompt, coût, résultat, leçon. |
| [importer.md](importer.md) | Faire un skin à partir de sprites fournis (détourage, échelle, alignement, template.toml). |

## Le chemin d'un personnage

1. **Fiche** : copier `personnages/_modele/fiche.md` dans `personnages/<id>/fiche.md` et la remplir à partir des références.
2. **Planche de référence** (passe A du gabarit) : une vue de face, profil, dos, sur fond uni. Elle devient l'image de référence de toutes les passes suivantes.
3. **Corps par état** (passe B) : une bande par état, le nombre d'images exact de la grille, visage **neutre et yeux ouverts**.
4. **Visages** (passe C) : tête seule, 10 expressions dans l'ordre standard, même cadrage.
5. **Émotes** (passe D) : seulement si le personnage a des émotes propres, sinon celles du moteur.
6. **Assemblage** : `tools/` détoure, met à l'échelle, aligne les pieds sur la ligne de sol et range dans la grille.
7. **Planches d'aperçu** : toujours compilées dans `apercus/` et montrées avant d'accepter (règle permanente).
8. **Checklist** de validation, puis test sur le Mac (consommation inchangée).

## Où vont les fichiers

```
personnages/<id>/fiche.md          fiche du personnage (+ refs/ : images de référence)
personnages/<id>/generations/      sorties brutes de l'IA, jamais retouchées
skins/<id>/                        skin livré (personnages originaux seulement)
skins-perso/<id>/                  skin à usage personnel (hors dépôt, voir .gitignore)
apercus/                           planches d'aperçu compilées
```

Règles fixes : on ne supprime aucun fichier (on range les essais ratés dans `generations/rejetes/`) ; on ne génère aucun personnage existant ; les skins personnels importés restent dans `skins-perso/` (ignoré par git) ; aucun crédit de génération n'est dépensé sans accord.
