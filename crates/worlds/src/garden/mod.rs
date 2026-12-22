//! Cottage Garden : une maison à colombages, un étang qui se déverse dans une grotte, un chêne et un cerisier.

mod air;
mod critters;
mod cube;
pub(crate) mod house;
pub(crate) mod layout;
mod plants;
pub(crate) mod textures;
mod water;
pub(crate) mod witch;

use critters::Critters;
use layout::*;
use pixel_engine::pixel::foliage::{grass, Grass, Leaves, Sprites, GRASS_TONE};
use pixel_engine::pixel::Look as Materials;
use pixel_engine::scene::NodeId;
use pixel_engine::world::{Growth, Lamp, Life, Light, Look, Meta, Solid, Stage, Tick, World};
use witch::Witch;

pub const META: Meta = Meta {
    id: "garden",
    name: "Cottage Garden",
    tint: "#ffd08a",
    drawn: false,
    views: &[
        ("house", [0.6, 0.5, 2.6, -1.3, 1.4, -0.6]),
        ("pond", [0.9, 0.5, 2.6, 3.0, -0.8, 2.4]),
        ("burrow", [0.2, 0.25, 3.0, -1.4, -2.0, 5.5]),
        ("fall", [1.3, 0.35, 3.0, 5.5, -1.4, 2.4]),
        ("beds", [0.3, 0.6, 3.4, -3.2, 0.2, 4.0]),
        ("oak", [1.2, 0.45, 2.4, 3.0, 2.4, -2.6]),
        ("cherry", [-0.3, 0.45, 2.6, -3.6, 1.6, 1.8]),
        ("geode", [-1.2, 0.3, 3.0, -5.5, -2.2, 0.5]),
        ("witch", [0.7, 0.45, 3.6, -0.6, 0.7, 2.1]),
        ("mine", [3.5, 0.3, 3.0, -1.0, -2.4, -5.5]),
    ],
    build,
};

struct Garden {
    witch: Witch,
    cube: NodeId,
    water: NodeId,
    garden: NodeId,
    house: NodeId,
    oak: NodeId,
    cherry: NodeId,
    swing: NodeId,
    critters: Critters,
}

fn build() -> World {
    let mut stage = Stage::new(Look::Pixel(Light {
        key: ("#ffd9a0", 4.1),
        rim: ("#ff8fa8", 0.55),
        fill: ("#aab4ff", 1.0),
        sky: "#9fb4ff",
        earth: "#8f6a78",
        sky_power: 1.4,
        rays: ["#ffc47c", "#ffefc8"],
        pool: [3.4, 2.7, 1.9],
    }));
    let (s, root) = (&mut stage.scene, stage.root);
    let m = &mut Materials::new();
    let mut leaves = Leaves::new(&textures::RAMPS);
    let mut sprites = Sprites::new(textures::sprite_texture(), 0.0);
    let ground = textures::ground_texture();

    let cube = cube::build(m, s, root, &ground, &mut leaves, &mut sprites);
    let house = house::build(m, s, root, &mut leaves, &mut sprites, [HOUSE.x, 0.0, HOUSE.z]);
    let oak = plants::oak(m, s, root, &mut leaves);
    let cherry = plants::cherry(m, s, root, &mut leaves);
    let garden = plants::garden(m, s, root, &mut leaves, &mut sprites);
    let swing = plants::swing(m, s, oak);
    let water = water::build(s, root);
    plants::planting(&mut leaves, &mut sprites);
    let critters = Critters::new(m, s, root);
    let witch = Witch::new(m, s, root);
    let bare = |x: f64, z: f64| {
        pond_d(x, z) < 0.24 || path_d(x, z) < 0.12 || house_d(x, z) < 0.12 || bed_d(x, z) < 0.08 || (x - OAK.x).hypot(z - OAK.z) < 0.4 || (x - CHERRY.x).hypot(z - CHERRY.z) < 0.25
    };
    grass(m, s, root, Grass { ground, height: &height, bare: &bare, tone: GRASS_TONE, size: 1.0, half: S, tile: None });
    leaves.build(m, s, root);
    sprites.build(s, root);
    stage.air = vec![air::build(s, root)];

    let lamp = |color, power, reach, at| Lamp { color, power, reach, at };
    stage.lamps = vec![
        lamp("#ffb45a", 5.0, 4.5, [HOUSE.x - 0.05, 1.35, HOUSE.z + HOUSE.d / 2.0 + 0.45]),
        lamp("#4fe6ff", 6.5, 5.0, [S - 0.1, POOL_Y + 0.9, 2.5]),
        lamp("#ff9d45", 3.2, 3.6, [-1.2, BURROW_Y + 1.0, S - 0.4]),
        lamp("#b46bff", 3.4, 5.0, [-S + 0.3, GEODE_Y, 0.5]),
        lamp("#ffa24a", 9.0, 4.5, [-1.0, MINE_Y + 1.35, -S + 0.7]),
        lamp("#ffb45a", 2.6, 3.4, [1.02, 1.15, 1.85]),
    ];
    stage.solids = vec![
        Solid::Cuboid([-S, -H, -S], [S, 0.12, S]),
        Solid::Cuboid([HOUSE.x - HOUSE.w / 2.0, 0.0, HOUSE.z - HOUSE.d / 2.0], [HOUSE.x + HOUSE.w / 2.0, 3.2, HOUSE.z + HOUSE.d / 2.0]),
        Solid::Ball([OAK.x, 3.75, OAK.z], 1.6),
        Solid::Ball([CHERRY.x, 2.4, CHERRY.z], 0.95),
    ];
    World { stage, life: Box::new(Garden { cube, water, garden, house, oak, cherry, swing, critters, witch }) }
}

impl Life for Garden {
    fn grow(&mut self, stage: &mut Stage, g: &Growth) {
        let s = &mut stage.scene;
        g.block(s, self.cube);
        g.after(s, self.water, 1.15);
        g.sprout(s, self.garden, 1.0);
        g.sprout(s, self.house, 1.15);
        g.sprout(s, self.oak, 1.3);
        g.sprout(s, self.cherry, 1.45);
    }
    fn update(&mut self, stage: &mut Stage, t: &Tick) {
        self.critters.update(&mut stage.scene, t);
        self.witch.update(&mut stage.scene, t);
        stage.scene.turn(self.swing, (t.time * 1.5).sin() * 0.05, 0.0, (t.time * 1.25).sin() * 0.2);
    }
}
