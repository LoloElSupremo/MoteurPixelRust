# Moteur Pixel

Un moteur 3D natif en Rust (wgpu, WGSL, winit) qui refait à l'identique le rendu de
[pixel-worlds](https://github.com/aimrdy/pixel-worlds), écrit à l'origine en JavaScript avec Three.js.

Les deux mondes d'essai y sont : **Cottage Garden** (pixel art) et **Whale Bay** (dessiné, contours à l'encre).
S'y ajoute **Windmill Plains**, une grande plaine à parcourir à pied, dans le style du jardin et bâtie comme une zone d'ARPG.
Textures, bâtiments, plantes et animaux sont fabriqués par le code : il n'y a aucun fichier d'image à charger.

À gauche l'original, à droite ce moteur :

![Cottage Garden](docs/comparaison-jardin.png)
![Whale Bay](docs/comparaison-phare.png)

Windmill Plains, qui n'existe que dans ce moteur :

![Windmill Plains](docs/plaine.webp)

## Lancer

```sh
cargo run --release                  # le menu
cargo run --release -- lighthouse    # directement un monde (ou garden, plains)
```

Il faut un Rust récent (essayé avec 1.97) et une carte graphique Vulkan, DirectX 12 ou Metal. Sous Linux avec X11 :
`sudo apt install libxkbcommon-x11-0 libxcursor1 libxi6`.

| Geste | Effet |
|---|---|
| glisser | tourner autour du bloc, avec élan |
| molette, pincement | zoomer vers le pointeur |
| clic | dans la plaine : y aller à pied |
| ZQSD (WASD) | dans la plaine : marcher |
| flèches | tourner par petits pas, ou choisir une carte du menu |
| Entrée | ouvrir la carte choisie |
| E | déclencher le grand événement (la baleine) |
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
  cel/            atelier dessiné : formes encrées, bloc, étincelles, style
  render/         passes de rendu : ombres, scène, halo, finition
  shaders/        les shaders WGSL
crates/worlds   les mondes, un dossier chacun
  garden/  lighthouse/  plains/  template/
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
`flora.rs` la végétation et `walk.rs` cherche les chemins.

Tout monde peut devenir une zone : `stage.zone = Some(demi_largeur)`, puis `hero`, `go` et `walk` de `Life`.

### Ajouter un monde

1. Copier `crates/worlds/src/template` sous un nouveau nom (par exemple `desert`).
2. Dans son `mod.rs`, changer `id`, `name` et `tint`.
3. Dans `crates/worlds/src/lib.rs`, ajouter `pub mod desert;` et `desert::META` dans `WORLDS`.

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
chaque monde pendant une minute.

## Crédits

Mondes, textures, formules de rendu et idée : [aimrdy/pixel-worlds](https://github.com/aimrdy/pixel-worlds),
licence MIT, © 2026 aimrdy. Cette adaptation garde la même licence (voir `LICENSE`).
Police du menu : Jersey 10, licence OFL (`crates/app/assets/Jersey10-OFL.txt`).
