//! Whale Bay : un phare au-dessus d'une petite baie. Toutes les trente secondes, une baleine remonte,
//! souffle, et secoue la barque du gardien.

mod caves;
mod folk;
mod layout;
mod shore;

use folk::Folk;
use layout::*;
use pixel_engine::cel::block::{block, Block, Tone};
use pixel_engine::cel::{flies, Flies, Look as Materials};
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::{Growth, Life, Look, Meta, Solid, Stage, Tick, World, INTRO};

pub const META: Meta = Meta {
    id: "lighthouse",
    name: "Whale Bay",
    tint: "#7fd6e8",
    drawn: true,
    views: &[
        ("bay", [0.785, 0.5, 2.0, 1.2, 0.4, 1.0]),
        ("lamp", [0.785, 0.25, 2.4, -2.9, 5.6, -2.9]),
        ("hut", [0.5, 0.4, 2.8, 2.6, 0.8, -4.2]),
        ("face0", [0.1, 0.18, 2.3, 0.0, -2.2, 6.0]),
        ("face1", [1.47, 0.18, 2.3, 6.0, -2.2, 0.0]),
        ("face2", [3.24, 0.18, 2.3, 0.0, -2.2, -6.0]),
        ("face3", [4.81, 0.18, 2.3, -6.0, -2.2, 0.0]),
    ],
    build,
};

/// Dans l'original, le faisceau s'arrête à la fin de l'intro. `true` : il tourne toujours.
const BEAM_TURNS: bool = false;

struct Lighthouse {
    cube: NodeId,
    tower: NodeId,
    shore: NodeId,
    beam: NodeId,
    folk: Folk,
}

fn build() -> World {
    let style = style();
    let mut stage = Stage::new(Look::Drawn(style.clone()));
    let (s, root) = (&mut stage.scene, stage.root);
    let m = &Materials::default();

    let mut ground = block(Block {
        size: S,
        height: &height,
        caves: &caves::CAVES,
        layers: ["#e6be88", "#cf9270", "#94748a", "#5d5984"],
        lawn: Some(&|x, z, y| {
            if y < 0.16 { c::WET } else if y < 0.62 { c::SAND } else if y < 1.15 { c::ROCK } else if (x * 3.0 + z * 5.0).sin() > 0.0 { c::GRASS } else { c::GRASS2 }
        }),
        fine: 170,
        turf: &[],
        vine: &[c::GRASS2, c::GRASS, "#a9cc7c"],
        tone: Tone {
            rim: &|_, i| if i % 2 == 1 { "#a48f9c" } else { "#c2aea8" },
            boulder: &|y| if y > -2.0 { "#b59888" } else { "#7f7698" },
            root: c::WOOD,
            shard: &["#524e78", "#676290", "#7d77a4"],
        },
        wet: &|_, _| false,
        seed: 21,
        boulders: 14,
        roots: 3,
        vines: 3,
    });
    caves::furnish(&mut ground.b);
    let cube = ground.finish(m, s, root);
    shore::water(s, cube);
    let tower = shore::tower(m, s, root);
    let shore = shore::shore(m, s, root);
    let beam = shore::beam(s, root);
    let folk = Folk::new(m, s, root);
    flies(s, Scene::ROOT, &style, Flies { n: 30, near: 1.0, far: 8.0, low: 0.6, tall: 6.0, size: 0.1 });

    stage.solids = vec![
        Solid::Cuboid([-S, -H, -S], [S, SEA + 0.1, S]),
        Solid::Cuboid([TOWER.x - 1.0, 0.0, TOWER.z - 1.0], [TOWER.x + 1.0, 8.0, TOWER.z + 1.0]),
    ];
    World { stage, life: Box::new(Lighthouse { cube, tower, shore, beam, folk }) }
}

impl Life for Lighthouse {
    fn grow(&mut self, stage: &mut Stage, g: &Growth) {
        let s = &mut stage.scene;
        g.block(s, self.cube);
        g.sprout(s, self.tower, 0.9);
        g.sprout(s, self.shore, 1.2);
    }
    fn update(&mut self, stage: &mut Stage, t: &Tick) {
        stage.scene[self.beam].visible = t.age > 2.4;
        if BEAM_TURNS || t.age < INTRO {
            stage.scene.turn(self.beam, 0.0, t.time * 0.55, 0.0);
        }
        self.folk.update(stage, t);
    }
    fn event(&mut self) {
        self.folk.begin();
    }
}
