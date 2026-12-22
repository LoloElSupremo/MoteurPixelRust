//! Le sol, l'eau de l'oasis, et la tranche du bloc avec ce qu'elle cache.

use super::layout::*;
use pixel_engine::cel::block::{block, face_turn, inside, Block, Tone};
use pixel_engine::cel::shapes::{crystals, ink, o, rot, size, Builder, Opts};
use pixel_engine::cel::Look;
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::block::Cave;
use pixel_engine::pixel::liquid::surface;
use pixel_engine::scene::{bounds, Material, Mesh, NodeId, Scene, Stream};
use pixel_engine::texture::{Format, Level, Texture, TextureRef};
use std::sync::Arc;

/// Mailles par carreau.
const PATCH: usize = 40;

/// Les distances que lisent les shaders : piste, eau, dallage, roche.
pub fn plan() -> TextureRef {
    const N: usize = 640;
    let at = |i: usize| (i as f64 + 0.5) / N as f64 * R * 2.0 - R;
    let code = |d: f64| (clamp01((d + 2.0) / 8.0) * 255.0) as u8;
    let bytes = (0..N * N)
        .flat_map(|i| {
            let (x, z) = (at(i % N), at(i / N));
            [road_d(x, z), water_d(x, z), paved_d(x, z), rock_d(x, z)].map(code)
        })
        .collect();
    Arc::new(Texture { levels: vec![Level { w: N as u32, h: N as u32, bytes }], format: Format::Linear, repeat: false, smooth: true })
}

/// Le sol, en carreaux : seuls ceux qui se voient sont dessinés. L'encre suit les falaises et la crête des dunes.
pub fn ground(look: &Look, scene: &mut Scene, parent: NodeId, plan: &TextureRef) -> NodeId {
    let node = scene.group(parent, "sol");
    let m = Arc::new(Material::new("desert/terrain", include_str!("shaders/terrain.wgsl")).texture(plan).param(0, [R as f32, 0.0, 0.0, 0.0]).param(1, [PIT.x as f32, PIT.z as f32, PIT.r as f32, 0.0]).double_sided());
    let many = (R * 2.0 / CELL) as usize / PATCH;
    let p = |i: usize| i as f64 * CELL - R;
    for tj in 0..many {
        for ti in 0..many {
            let (mut data, mut shell) = (vec![], vec![]);
            for j in 0..=PATCH {
                for i in 0..=PATCH {
                    let [x, z] = inside(p(ti * PATCH + i), p(tj * PATCH + j), R);
                    let e = CELL;
                    let n = DVec3::new(height(x - e, z) - height(x + e, z), e * 2.0, height(x, z - e) - height(x, z + e)).normalize();
                    let v = [x, height(x, z), z, n.x, n.y, n.z].map(|v| v as f32);
                    data.extend(v);
                    let w = lerp(0.95, 0.4, smooth(0.0, 0.8, rock_d(x, z))) * smooth(0.0, 0.3, edge_d(x, z));
                    shell.extend(v);
                    shell.extend([n.x * w, n.y * w, n.z * w, 0.0, 0.0, 0.0, 0.0].map(|v| v as f32));
                }
            }
            let mut index = vec![];
            let at = |i: usize, j: usize| (j * (PATCH + 1) + i) as u32;
            for j in 0..PATCH {
                for i in 0..PATCH {
                    let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                    index.extend([a, c, b, b, c, d]);
                }
            }
            let round = bounds(&data, 6, 0.1);
            let mesh = |material: Arc<Material>, layout, data, cast_shadow| Mesh { material, vertices: Stream { layout, data }, index: index.clone(), instances: None, cast_shadow, order: 0, bounds: round };
            scene.mesh(node, mesh(m.clone(), vec![3, 3], data, true));
            scene.mesh(node, mesh(look.outline.clone(), vec![3, 3, 3, 4], shell, false));
        }
    }
    node
}

pub fn water(scene: &mut Scene, parent: NodeId, plan: &TextureRef) -> NodeId {
    let mut m = Material::new("desert/oasis", include_str!("shaders/oasis.wgsl")).texture(plan);
    for (i, k) in [c::WATER, c::WATER2, c::FOAM].into_iter().enumerate() {
        let [r, g, b] = Color::from(k).f32();
        m = m.param(i, [r, g, b, R as f32]);
    }
    let mut g = Geo::plane(13.0, 10.0, 1, 1);
    g.transform(&DMat4::from_rotation_x(-PI / 2.0));
    let node = scene.group(parent, "oasis");
    scene.mesh(node, surface(&g, m, false));
    scene.at(node, LAKE_MID[0], WATER_Y, LAKE_MID[1]);
    node
}

const fn cave(f: usize, s: f64, y: f64, [w, h, d]: [f64; 3], c: &'static str, round: bool) -> Cave {
    Cave { f, s, y, w, h, d, c, mat: "stone", round, frame: false }
}
/// Une par face. Les deux premières se voient d'abord : un tombeau, et une nappe d'eau sous le sable.
const CAVES: [Cave; 4] = [
    cave(0, 5.0, -3.6, [4.2, 2.6, 2.6], "#6b4a5c", false),
    cave(1, 2.0, -3.5, [4.6, 2.5, 2.6], "#3f4a6a", false),
    cave(2, 0.0, -3.5, [3.4, 2.4, 2.2], "#5a4450", false),
    cave(3, -4.0, -3.5, [2.4, 2.4, 2.0], "#54405a", true),
];

pub fn slab(look: &Look, scene: &mut Scene, parent: NodeId) -> NodeId {
    let mut parts = block(Block {
        size: R,
        height: &height,
        caves: &CAVES,
        layers: ["#ecc48a", "#d9905e", "#a8606a", "#5d4a80"],
        lawn: None,
        fine: (R * 2.0 / CELL) as usize / 2,
        turf: &[],
        vine: &["#8a6a4a", "#a58a58", "#8fa05c"],
        tone: Tone {
            rim: &|_, i| if i % 2 == 1 { "#b58a80" } else { "#d0a890" },
            boulder: &|y| if y > -2.0 { "#c98f68" } else { "#8d6a88" },
            root: c::WOOD,
            shard: &["#5a4678", "#6d5690", "#836aa4"],
        },
        wet: &|_, _| false,
        seed: 61,
        boulders: 70,
        roots: 9,
        vines: 0,
    });
    furnish(&mut parts.b);
    parts.finish(look, scene, parent)
}

/// Tout est modelé devant la face 0, puis tourné vers sa propre face.
fn furnish(b: &mut Builder) {
    let r = &mut Rng::new(17);
    // --- le tombeau oublié : sarcophage, jarres et or
    b.m = face_turn(0);
    let (x, y, z) = (5.0, -3.6, R - 1.0);
    b.cuboid("stone", c::STONE2, [7.0, 0.16, 1.7], [x, y + 0.06, z], o());
    b.cuboid("stone", c::STONE, [2.5, 0.5, 1.0], [x, y + 0.38, z], o());
    b.cuboid("gold", c::GOLD, [2.3, 0.3, 0.8], [x, y + 0.75, z], Opts { round: 0.45, ..o() });
    b.ball("gold", c::GOLD, 0.34, [x - 1.0, y + 0.95, z], size([1.1, 0.7, 1.0]));
    b.ball("skin", c::GOLD2, 0.2, [x - 0.98, y + 1.12, z], size([1.0, 0.7, 0.9]));
    for i in 0..4 {
        b.cuboid("paint", if i % 2 == 0 { c::BLUE } else { c::RED }, [0.14, 0.33, 0.84], [x - 0.4 + i as f64 * 0.42, y + 0.75, z], ink(0.5));
    }
    for (dx, k) in [(-2.4, 1.0), (-3.0, 0.75), (2.5, 1.0), (3.1, 0.7)] {
        super::kit::jar(b, [x + dx, y + 0.14, z + 0.15], k, if dx < 0.0 { c::CLAY2 } else { c::TEAL });
    }
    for i in 0..44 {
        let (dx, dz) = ((r.next() - 0.5) * 6.4, r.next() * 0.9 + 0.1);
        let turn = [r.next() - 0.5, 0.0, r.next() - 0.5];
        b.cyl("gold", if i % 4 > 0 { c::GOLD } else { c::EMBER }, [0.12, 0.12, 0.045], [x + dx, y + 0.18, z + dz * 0.7], Opts { r: turn, ..ink(0.5) });
    }
    b.halo(c::GOLD, 2.6, [x, y + 1.0, z]);

    // --- la nappe sous le sable : eau claire et cristaux
    b.m = face_turn(1);
    let (x, y, z) = (2.0, -3.5, R - 1.0);
    b.cuboid("glow", "#2787ad", [8.4, 0.1, 1.8], [x, y + 0.12, z], ink(0.0));
    for i in 0..13 {
        // de longues rides, et quelques éclats
        let (w, tone) = if i % 3 == 0 { (0.3, "#d9fbff") } else { (0.7, "#4fb4d0") };
        let (px, pz) = (x - 3.6 + i as f64 * 0.6, z - 0.6 + r.next() * 1.3);
        b.tube("glow", tone, &[[px - w, y + 0.17, pz], [px, y + 0.17, pz + 0.07], [px + w, y + 0.17, pz - 0.02]], [0.012, 0.03], ink(0.0));
    }
    let cyan = ["#3fa9c9", "#7fe0f0", "#e8ffff"];
    crystals(b, [x - 3.1, y, z - 0.2], [-0.2, 1.0, 0.3], cyan, 7, 1.5, r, 0.6);
    crystals(b, [x + 3.0, y, z - 0.2], [0.3, 1.0, 0.3], ["#7a55c0", "#b58af0", "#f0dcff"], 7, 1.4, r, 0.6);
    crystals(b, [x + 0.4, y, z - 0.7], [0.0, 1.0, 0.2], cyan, 5, 0.9, r, 0.6);
    b.halo(c::MAGIC, 2.8, [x, y + 0.8, z]);

    // --- une ammonite géante
    b.m = face_turn(2);
    let (x, y, z) = (0.0, -2.35, R - 1.0);
    for i in 0..34 {
        let a = i as f64 * 0.42;
        let q = 0.1 + i as f64 * 0.034;
        let k = 0.08 + i as f64 * 0.0085;
        b.ball("bone", if i % 2 == 0 { c::BONE } else { c::BONE2 }, k, [x + a.cos() * q, y + a.sin() * q, z], Opts { s: [1.0, 1.0, 0.8], ..ink(0.6) });
    }
    // --- un œuf de ver, tiède
    b.m = face_turn(3);
    let (x, y, z) = (-4.0, -3.2, R - 0.9);
    for i in 0..7 {
        let a = i as f64 / 7.0 * PI * 2.0;
        b.rock("stone", c::ROCK2, 0.34, [x + a.cos() * 0.9, y - 0.05, z + a.sin() * 0.5], rot(r.turn3()));
    }
    b.ball("glow", c::EMBER, 0.62, [x, y + 0.6, z], Opts { s: [0.85, 1.15, 0.85], ..ink(0.8) });
    b.halo(c::EMBER, 2.0, [x, y + 0.6, z]);
    b.m = DMat4::IDENTITY;
}
