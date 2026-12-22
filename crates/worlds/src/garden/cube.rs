//! Le bloc de terre et ce qui est creusé dans ses faces : grotte, terrier, géode et mine.

use super::layout::*;
use super::textures::{ramp, side_texture, sprite};
use pixel_engine::color::{glow_color, Color};
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::block::{block, Block, Cave, Tone};
use pixel_engine::pixel::builder::{crystals, lantern, o, rot, seg, Opts};
use pixel_engine::pixel::foliage::{Leaves, Sprites};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::texture::TextureRef;

const TIMBER: &str = "#7a4a36";
const TIMBER_L: &str = "#a26a45";

const CAVES: [Cave; 4] = [
    Cave { f: 1, s: -2.5, y: POOL_Y - 0.35, w: 1.35, h: 2.05, d: 2.0, c: "#7a7390", mat: "stone", round: false, frame: false },
    Cave { f: 0, s: -1.35, y: BURROW_Y, w: 1.25, h: 1.4, d: 1.6, c: "#8a5c44", mat: "flat", round: false, frame: false },
    Cave { f: 3, s: 0.5, y: GEODE_Y - 1.2, w: 1.5, h: 2.4, d: 1.9, c: "#372a58", mat: "stone", round: true, frame: false },
    Cave { f: 2, s: 1.0, y: MINE_Y, w: 0.95, h: 2.1, d: 2.6, c: "#5e5468", mat: "stone", round: false, frame: true },
];

fn lift(y: f64) -> DMat4 {
    DMat4::from_translation(DVec3::new(0.0, y, 0.0))
}

pub fn build(look: &mut Look, scene: &mut Scene, parent: NodeId, ground: &TextureRef, leaves: &mut Leaves, sprites: &mut Sprites) -> NodeId {
    let mut parts = block(
        scene,
        parent,
        leaves,
        sprites,
        Block {
            half: S,
            ground: Some(ground.clone()),
            side: &side_texture,
            height: &height,
            caves: &CAVES,
            gap: Some((1, -2.5)),
            wet: &|x, z| pond_d(x, z) < 0.1,
            turf: [sprite::drip, sprite::drip2],
            vine: ramp::ivy,
            tone: Tone {
                rim: &|f| ["#b08a6c", "#8f88a2", "#8f88a2", "#8478a0"][f],
                boulder: &|y| if y > -1.45 { "#b59275" } else if y > -2.3 { "#a89a9a" } else if y > -3.4 { "#8d859a" } else { "#6e6788" },
                root: "#a87b58",
                shard: &["#5f5878", "#6e6788", "#4e4866"],
            },
            seed: 21,
            boulders: 26,
            roots: 7,
            vines: 6,
        },
    );
    let (b, r) = (&mut parts.b, &mut parts.r);

    // --- grotte : bassin et cristaux bleus
    b.m = lift(POOL_Y + 5.0);
    b.add(&Geo::sphere_with(1.28, 12, 6, 0.0, PI * 2.0, PI / 2.0, PI / 2.0), "stone", "#837c98", Opts { p: [S - 0.02, -4.98, 2.5], s: [1.0, 0.72, 1.0], ..o() });
    for i in 0..=11 {
        let a = -PI / 2.0 + (i as f64 / 11.0) * PI;
        let k = 0.2 + r.next() * 0.05;
        let turn = [r.next() * 3.0, r.next() * 3.0, 0.0];
        b.rock("stone", if i % 2 == 1 { "#9a93ab" } else { "#857d98" }, k, [S + a.cos() * 1.2, -4.97, 2.5 + a.sin() * 1.2], Opts { r: turn, s: [1.0, 0.8, 1.0], ..o() });
    }
    let cyan = ["#2fb6d8", "#4fe0f0", "#b5fbff"];
    crystals(b, [S - 0.5, -5.05, 3.35], [0.25, 1.0, 0.1], cyan, 7, 1.15, r);
    crystals(b, [S - 0.55, -5.05, 1.6], [0.3, 1.0, -0.15], ["#2f8fd8", "#4fc4f0", "#c0f0ff"], 6, 0.95, r);
    crystals(b, [S, -5.75, 0.3], [1.0, 0.8, 0.2], cyan, 4, 0.55, r);

    // --- terrier : lampe, étagère et carottes
    b.m = lift(BURROW_Y + 3.5);
    let z0 = S - 0.75;
    b.cuboid("wood", "#b07a50", [0.95, 0.06, 0.26], [-1.0, -2.72, S - 1.12], o());
    for (x, c) in [(-1.3, "#e0705a"), (-1.05, "#6fb0c8"), (-0.8, "#e8c25a")] {
        b.cyl("flat", c, [0.07, 0.07, 0.17], [x, -2.6, S - 1.1], seg(6));
    }
    b.cyl("flat", "#c85a5a", [0.55, 0.55, 0.03], [-1.7, -3.47, z0], seg(14));
    b.cyl("flat", "#f0d0a0", [0.4, 0.4, 0.035], [-1.7, -3.465, z0], seg(14));
    for i in 0..6 {
        let p = [-0.55 + (i % 3) as f64 * 0.13, -3.42 + (i / 3) as f64 * 0.1, S - 0.35];
        b.add(&Geo::cone(0.06, 0.34, 6), "flat", "#f58a3c", Opts { p, r: [PI / 2.0, 0.0, 0.1], ..o() });
    }
    b.limb("flat", "#4a3a3a", [-1.35, -2.05, S - 0.5], [-1.35, -2.35, S - 0.5], [0.015, 0.015], seg(4));
    lantern(b, [-1.35, -2.5, S - 0.5], 1.0);

    // --- géode
    b.m = lift(GEODE_Y + 4.35);
    for i in 0..9 {
        let a = (i as f64 / 9.0) * PI * 2.0;
        let (x, y) = (0.5 + a.cos() * 1.05, -4.35 + a.sin() * 0.85);
        let at = [-S + 0.75 + r.next() * 0.5, y, x];
        crystals(b, at, [-0.7, -a.sin(), -a.cos()], ["#7a3fd0", "#a86bf0", "#e8c8ff"], 5, 0.8, r);
    }
    crystals(b, [-S + 1.5, -4.4, 0.5], [-1.0, 0.1, 0.0], ["#8a4ae0", "#c08aff", "#f4e0ff"], 7, 0.9, r);

    // --- mine : cadre de bois, rails et wagonnet d'or
    b.m = DMat4::IDENTITY;
    let (mx, my, mz) = (-1.0, MINE_Y, -S);
    let upright = Opts { turn: true, ..o() };
    for s in [-1.0, 1.0] {
        b.cuboid("wood", TIMBER_L, [0.2, 2.05, 0.24], [mx + s * 0.92, my + 1.02, mz - 0.03], upright.clone());
        b.cuboid("wood", TIMBER, [0.12, 0.6, 0.14], [mx + s * 0.68, my + 1.82, mz], rot([0.0, 0.0, s * 0.8]));
        b.cuboid("flat", "#b8b4c8", [0.06, 0.07, 2.4], [mx + s * 0.32, my + 0.1, mz + 0.55], o());
    }
    b.cuboid("wood", "#b87a50", [2.3, 0.24, 0.3], [mx, my + 2.12, mz - 0.05], o());
    b.cuboid("stone", "#7d7592", [2.3, 0.22, 0.75], [mx, my - 0.1, mz - 0.3], o());
    for i in 0..5 {
        b.cuboid("wood", TIMBER, [0.95, 0.05, 0.12], [mx, my + 0.04, mz - 0.5 + i as f64 * 0.4], o());
    }
    b.cuboid("wood", "#8a6a5a", [0.78, 0.42, 0.85], [mx, my + 0.5, mz + 0.35], o());
    b.cuboid("flat", "#6a6478", [0.84, 0.07, 0.91], [mx, my + 0.72, mz + 0.35], o());
    for x in [-0.33, 0.33] {
        for z in [0.08, 0.62] {
            b.cyl("flat", "#4e4860", [0.13, 0.13, 0.06], [mx + x, my + 0.24, mz + z], Opts { r: [0.0, 0.0, PI / 2.0], seg: 8, ..o() });
        }
    }
    for i in 0..9 {
        let (mat, c): (_, Color) = if i % 3 > 0 { ("flat", "#f0b83c".into()) } else { ("glow", glow_color("#ffd060", 1.3)) };
        let p = [mx + (r.next() - 0.5) * 0.5, my + 0.8 + r.next() * 0.1, mz + 0.35 + (r.next() - 0.5) * 0.55];
        b.rock(mat, c, 0.14, p, rot([r.next() * 3.0, r.next() * 3.0, 0.0]));
    }
    lantern(b, [mx, my + 1.82, mz - 0.12], 1.0);
    parts.finish(look, scene)
}
