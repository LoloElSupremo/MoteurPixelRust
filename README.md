# Moteur Pixel

Un moteur 3D natif en Rust (wgpu, WGSL, winit) qui refait à l'identique le rendu de
[pixel-worlds](https://github.com/aimrdy/pixel-worlds), écrit à l'origine en JavaScript avec Three.js.

Les deux mondes d'essai y sont : **Cottage Garden** (pixel art) et **Whale Bay** (dessiné, contours à l'encre).
S'y ajoute **Windmill Plains**, une grande plaine à parcourir à pied, dans le style du jardin et bâtie comme une zone d'ARPG,
et **Scorpion Sands**, un désert de même taille, dessiné comme le phare.
La plaine existe aussi en deux versions à l'encre, avec rayons et brume : **Inked Plains**, aux couleurs du phare,
et **Withered Plains**, la même en dark fantasy.
Textures, bâtiments, plantes et animaux sont fabriqués par le code : il n'y a aucun fichier d'image à charger.

À gauche l'original, à droite ce moteur :

![Cottage Garden](docs/comparaison-jardin.png)
![Whale Bay](docs/comparaison-phare.png)

Windmill Plains, ses deux versions à l'encre et Scorpion Sands, qui n'existent que dans ce moteur :

![Windmill Plains](docs/plaine.webp)
![Inked Plains](docs/plaine-encre.webp)
![Withered Plains](docs/plaine-morte.webp)
![Scorpion Sands](docs/desert.webp)

## Lancer

```sh
cargo run --release                  # le menu
cargo run --release -- lighthouse    # directement un monde (ou garden, plains, plains-ink, plains-dark, desert)
```

Il faut un Rust récent (essayé avec 1.97) et une carte graphique Vulkan, DirectX 12 ou Metal. Sous Linux avec X11 :
`sudo apt install libxkbcommon-x11-0 libxcursor1 libxi6`.

| Geste | Effet |
|---|---|
| glisser | tourner autour du bloc, avec élan |
| molette, pincement | zoomer vers le pointeur |
| clic | dans la plaine et le désert : y aller à pied |
| ZQSD (WASD) | dans la plaine et le désert : marcher |
| flèches | tourner par petits pas, ou choisir une carte du menu |
| Entrée | ouvrir la carte choisie |
| E | déclencher le grand événement (la baleine, le ver des sables) |
| Échap | revenir au menu |
| F11 | plein écran |

`--help` donne les autres commandes : captures sans fenêtre, liste des vues, mode calme.

## Où changer quoi

```
crates/engine   le moteur ; ne connaît aucun monde
  studio.rs       le décor autour du bloc : sol, dalles, flottement
  view.rs         caméra, zoom, inertie
  world.rs        ce qu'un monde doit fournir : Stage, Life, Meta
  scene.rs        arbre d'objets, maillages, matières
  geometry.rs     formes de base
  texture.rs      outils pour dessiner textures et sprites
  pixel/          atelier pixel art : bloc de terre, constructeur, feuillages, liquides, particules
  cel/            atelier dessiné : formes encrées, bloc, plantations, étincelles, style ;
                  redraw.rs refait à l'encre ce qui a été bâti pour le pixel art
  render/         passes de rendu : ombres, scène, halo, finition
  shaders/        les shaders WGSL
crates/worlds   les mondes, un dossier chacun
  garden/  lighthouse/  plains/  desert/  template/
  zone.rs         ce que partagent les grandes zones : distances, obstacles, chemins, marche
crates/app      la fenêtre
  visit.rs        monde ouvert, intro, gestes
  menu.rs         galerie
  window.rs       clavier, souris, doigts, écran
  shot.rs         captures
```

Dans chaque monde, `layout.rs` dit où se trouve chaque chose. Textures, modèles et plantations le lisent tous :
déplacer la maison ou l'étang se fait là, en une ligne. Les couleurs du phare sont dans son `layout.rs`,
celles du jardin dans `textures.rs` et en tête de `house.rs`, `cube.rs`, etc.

La sorcière du jardin est dans `garden/witch.rs` : couleurs, taille (`SIZE`), bouts de sa promenade
(`DOOR`, `GATE`), trajet du vol en balai (`FLIGHT`) et durées sont en tête du fichier. Pour la voir de près : vue `witch`.

### La plaine

Le bloc fait 56 unités de côté, contre 11,5 pour le jardin. Une route mène du campement au portail ; le reste est en détours :

| Lieu | Ce qu'on y trouve |
|---|---|
| campement | la maison du jardin, feu, étal, forge, panneau de quêtes, borne de voyage |
| chapelle, cercle de pierres, cimetière | à l'ouest de la route ; coffre, relique, caveau |
| pont et gué | les deux passages de la rivière, donc une boucle |
| carrefour | seconde borne, poteau indicateur |
| ferme et lac | moulin, blés, ponton, coffre sur l'île |
| prairie, camp gobelin, tour, dragon | à l'est ; slimes et leur roi, convoi attaqué, deux coffres |
| donjon | une bouche dans la falaise |
| arène et portail | sur le plateau ; un golem s'éveille quand on approche |

C'est un décor vivant, pas encore un jeu : ni combat, ni butin, ni passage vers une autre zone.

`plains/layout.rs` tient le plan : lieux, routes, rivière, relief. Déplacer un point de route ou un lieu y suffit,
le terrain, la forêt, l'herbe et la marche suivent ; les tests disent si la route tombe à l'eau ou si un lieu
n'est plus accessible. Ensuite `places.rs` bâtit les lieux avec l'atelier de `kit.rs`, `folk.rs` les habitants,
`flora.rs` la végétation, et `walk.rs` dit où l'on peut marcher (la recherche de chemin est dans `zone.rs`).

### Les deux plaines à l'encre

`plains-ink` et `plains-dark` ne sont pas des copies : le plan, les lieux, les habitants et la marche sont ceux de la plaine,
et déplacer un lieu dans `plains/layout.rs` le déplace dans les trois. Seul change ce que contient `plains/ink/` :

| Fichier | Rôle |
|---|---|
| `palette.rs` | tout ce qui se règle : style, rayons, brume, étalonnage, couleurs du sol, conversion des autres couleurs |
| `ground.rs` | sol, tranche du bloc et eau en aplats |
| `plants.rs` | arbres, buissons, fleurs, blés et herbe, plantés là où la plaine avait semé les siens |
| `air.rs` | fumées, embruns, éclats, pollen ou cendre |

**La vérité de la plaine : elle se nourrit de ses morts.** La plaine morte ne change pas seulement de lumière, elle montre ce qu'est
chaque chose (`plains/truth.rs`, appelé par `k.dead()`) : la chaumière est d'os et de peau cousue, l'étal vend des yeux, des mains et
des bocaux, le blé est fait de mains, le moulin les broie, les pierres levées sont des dents, les coffres ont une gueule.

La plaine claire (`k.hints()`) en garde cinq indices, à chercher avant de lire la suite :

1. un œil parmi les fruits de l'étal ;
2. une tuile de peau recousue, sur le toit de la chaumière ;
3. quatre doigts sur la margelle du puits ;
4. un pied qui dépasse de la grande meule, près du moulin ;
5. une dent avec ses racines, parmi les pierres du cercle.

Deux réglages de `Style` servent à cela, et tout monde dessiné peut les prendre : `hatch` remplace les aplats d'ombre par des hachures
de gravure (nombre de traits sur la hauteur de l'image, clarté du papier ; 0 les éteint), et `line` donne la couleur et la largeur du
liseré posé autour de ce qui est bâti avec `Builder::lined` (personnages, ennemis, coffres).

Rayons, brume et halo viennent de `Style::air` : tout monde dessiné peut les allumer. Whale Bay et le désert les laissent éteints.

### Le désert

Même taille que la plaine, même principe : une piste mène du camp à la pyramide, le reste est en détours.
Même trait que Whale Bay : aplats, ombres nettes, contours à l'encre.

| Lieu | Ce qu'on y trouve |
|---|---|
| camp de la caravane | tentes, feu, épices, panneau de quêtes, dromadaires, borne de voyage |
| oasis | palmiers, ponton, flamants, kiosque et coffre caché |
| ville fortifiée | maisons de terre crue, dômes, minaret, fontaine, étals, borne |
| navire échoué, nid aux scarabées | au sud de la piste ; un coffre chacun, une idole d'or |
| ossements, arche, mer de dunes | la boucle de l'ouest ; le ver des sables y bondit |
| carrefour | la chatte de pierre, poteau indicateur, borne |
| convoi perdu, défilé, tombeau | la boucle de l'est ; une façade taillée dans la mesa |
| phare du désert | sur sa butte, le cousin de celui de Whale Bay |
| pillards, colosse | au nord ; une cage, une tête et une main sorties du sable |
| allée des sphinx, arène, pyramide | l'escalier, une reine scorpion qui se dresse quand on approche, et le portail |

Comme la plaine, c'est un décor vivant et pas encore un jeu. Les fichiers portent les mêmes noms et jouent les mêmes rôles :
`desert/layout.rs` tient le plan, les couleurs et le style, `places.rs` les lieux, `folk.rs` les habitants, le scorpion et le ver.
Pour voir l'arène éveillée : `HERO=-13.4,-13.4 cargo run --release -- --screenshot desert shots 960x800 arena`.

Tout monde peut devenir une zone : `stage.zone = Some(demi_largeur)`, puis `hero`, `go` et `walk` de `Life`.
Cela vaut pour les deux rendus, pixel et dessiné.

### Ajouter un monde

1. Copier `crates/worlds/src/template` sous un nouveau nom (par exemple `glacier`).
2. Dans son `mod.rs`, changer `id`, `name` et `tint`.
3. Dans `crates/worlds/src/lib.rs`, ajouter `pub mod glacier;` et `glacier::META` dans `WORLDS`.

Le menu fabrique la vignette tout seul. Pour voir le modèle tel quel :
`cargo run --release -- --screenshot template shots 960x800 centre`.
Pour un monde dessiné, partir plutôt de `lighthouse` : `Look::Drawn(style)` remplace `Look::Pixel(lumière)`.

### Essayer un shader sans recompiler

`PIXEL_SHADERS=mes-shaders cargo run --release` lit d'abord les shaders de ce dossier
(par exemple `mes-shaders/pixel/fall.wgsl`), et les siens pour le reste.

## Fidélité

Mesurée avant l'ajout de la sorcière, qui n'existe pas dans l'original, en 960 × 800 sur 18 vues, avec le même pilote graphique (SwiftShader) que l'original dans Chromium.
Un pixel compte comme identique si aucune de ses couleurs ne s'écarte de plus de 2 sur 255.

| | Pixels identiques | Écart moyen |
|---|---|---|
| Cottage Garden, vues générales | 98,0 à 98,9 % | 0,1 à 0,3 / 255 |
| Cottage Garden, vues de près | 92,9 à 99,4 % | 0,1 à 0,8 / 255 |
| Whale Bay, vues générales | 99,3 à 99,4 % | 0,1 à 0,2 / 255 |
| Whale Bay, vues de près | 98,7 à 99,9 % | 0,0 à 1,4 / 255 |

Le reste vient surtout de ce qui bouge au hasard (poules, papillons, fumée, écume) et de légères
différences de halo autour des lampes. D'une carte graphique à l'autre, quelques pixels changent aussi.

Différences voulues :

- le faisceau du phare s'arrête à la fin de l'intro, comme dans l'original ; `BEAM_TURNS` dans
  `lighthouse/mod.rs` le fait tourner sans fin ;
- les outils de l'atelier dessiné qu'aucun des deux mondes n'emploie ne sont pas repris : prairie, ciel peint,
  brume, fleurs, pétales, puits, âmes, objets à cliquer.

## Vérifier

`cargo test` compare les fonctions de hasard et de bruit aux valeurs de l'original, puis fait vivre
chaque monde pendant une minute, et envoie le héros à pied dans chaque lieu de la plaine et du désert.

## Crédits

Mondes, textures, formules de rendu et idée : [aimrdy/pixel-worlds](https://github.com/aimrdy/pixel-worlds),
licence MIT, © 2026 aimrdy. Cette adaptation garde la même licence (voir `LICENSE`).
Police du menu : Jersey 10, licence OFL (`crates/app/assets/Jersey10-OFL.txt`).
