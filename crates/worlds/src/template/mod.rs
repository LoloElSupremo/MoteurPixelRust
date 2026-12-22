//! Point de départ d'un nouveau monde pixel art : un bloc de terre, une pierre dressée, de l'herbe.
//!
//! 1. copier ce dossier sous un autre nom, et le déclarer dans `lib.rs` ;
//! 2. changer `id`, `name` et `tint` ci-dessous ;
//! 3. ajouter sa carte à `WORLDS` : le menu fabrique la vignette tout seul.

mod layout;
mod textures;

use layout::*;
use pixel_engine::pixel::block::{block, Block, Cave, Tone};
use pixel_engine::pixel::builder::{o, Builder, Opts};
use pixel_engine::pixel::foliage::{grass, Grass, Leaves, Sprite, Sprites, GRASS_TONE};
use pixel_engine::pixel::particles::dust;
use pixel_engine::pixel::Look as Materials;
use pixel_engine::scene::NodeId;
use pixel_engine::world::{Growth, Life, Light, Look, Meta, Solid, Stage, Tick, World};
use textures::{ramp, sprite};

pub const META: Meta = Meta {
    id: "template",
    name: "Monde modèle",
    tint: "#ffd08a", // couleur de la carte sous le pointeur
    drawn: false,
    // lieux à voir de près : lacet, tangage, zoom, point visé
    views: &[
        ("centre", [0.785, 0.45, 2.4, 0.0, 0.6, 0.0]),
        ("face0", [0.1, 0.22, 2.4, 0.0, -2.3, 5.5]),
        ("face1", [1.45, 0.22, 2.4, 5.5, -2.3, 0.0]),
        ("face2", [3.25, 0.22, 2.4, 0.0, -2.3, -5.5]),
        ("face3", [-1.4, 0.22, 2.4, -5.5, -2.3, 0.0]),
    ],
    build,
};

/// Une cavité par face : milieu `s`, sol `y`, demi-largeur `w`, hauteur `h`, profondeur `d`.
const fn hollow(f: usize) -> Cave {
    Cave { f, s: 0.0, y: -3.3, w: 1.6, h: 1.8, d: 1.5, c: "#4b4350", mat: "stone", round: false, frame: false }
}
const CAVES: [Cave; 4] = [hollow(0), hollow(1), hollow(2), hollow(3)];

/// Ce que l'intro et la vie du monde doivent retrouver.
struct Template {
    cube: NodeId,
    hero: NodeId,
    folk: NodeId,
}

fn build() -> World {
    let mut stage = Stage::new(Look::Pixel(Light {
        key: ("#ffe0b8", 4.0),
        rim: ("#8fa0ff", 0.8),
        fill: ("#aab4ff", 1.0),
        sky: "#9fb4ff",
        earth: "#7a6a70",
        sky_power: 1.4,
        rays: ["#c9a070", "#fff0d0"],
        pool: [3.0, 2.6, 2.1],
    }));
    let (s, root) = (&mut stage.scene, stage.root);
    let m = &mut Materials::new();
    let mut leaves = Leaves::new(&textures::RAMPS);
    let mut sprites = Sprites::new(textures::sprite_texture(), 0.0);
    let ground = textures::ground_texture();

    let parts = block(
        s,
        root,
        &mut leaves,
        &mut sprites,
        Block {
            half: S,
            ground: Some(ground.clone()),
            side: &textures::side_texture,
            height: &height,
            caves: &CAVES,
            gap: None,
            wet: &|_, _| false,
            turf: [sprite::DRIP, sprite::DRIP2],
            vine: ramp::LEAF,
            tone: Tone {
                rim: &|_| "#8a7f8c",
                boulder: &|y| if y > -2.0 { "#8f8078" } else { "#6e6788" },
                root: "#8a6a55",
                shard: &["#403c5a", "#4f4a6c"],
            },
            seed: 21,
            boulders: 26,
            roots: 7,
            vines: 6,
        },
    );
    // ici, `parts.b` permet de meubler les cavités (voir garden/cube.rs)
    let cube = parts.finish(m, s);

    // la grande chose
    let mut b = Builder::new();
    b.rock("stone", "#8f8894", 1.2, [HERO.x, 0.9, HERO.z], Opts { s: [1.0, 1.5, 1.0], ..o() });
    let hero = b.build(m, s, root, "héros");

    // quelques plantes
    let r = &mut Rng::new(3);
    for i in 0..40 {
        let (x, z) = ((r.next() * 2.0 - 1.0) * (S - 0.5), (r.next() * 2.0 - 1.0) * (S - 0.5));
        if hero_d(x, z) > 0.3 {
            sprites.add([x, height(x, z), z], if i % 4 == 0 { sprite::BLOOM } else { sprite::TUFT }, 0.7, Sprite::default());
        }
    }

    // ce qui bouge : à remplir, puis à animer dans `update`
    let folk = s.group(root, "habitants");

    grass(m, s, root, Grass { ground, height: &height, bare: &|x, z| hero_d(x, z) < 0.3, tone: GRASS_TONE, size: 1.0, half: S, tile: None });
    leaves.build(m, s, root);
    sprites.build(s, root);
    let air = s.group(root, "air");
    dust(s, air, "#ffe2a0");
    stage.air = vec![air]; // particules, laissées hors de la vignette

    stage.lamps = vec![]; // six au plus
    // ce que le pointeur peut viser en zoomant
    stage.solids = vec![Solid::Cuboid([-S, -H, -S], [S, 0.12, S]), Solid::Ball([HERO.x, 1.0, HERO.z], 1.4)];
    World { stage, life: Box::new(Template { cube, hero, folk }) }
}

impl Life for Template {
    fn grow(&mut self, stage: &mut Stage, g: &Growth) {
        let s = &mut stage.scene;
        g.block(s, self.cube);
        g.sprout(s, self.hero, 1.1);
        g.after(s, self.folk, 2.2);
    }
    fn update(&mut self, stage: &mut Stage, t: &Tick) {
        // par exemple : tourner lentement sur place
        stage.scene.turn(self.folk, 0.0, t.time * 0.2, 0.0);
    }
}
