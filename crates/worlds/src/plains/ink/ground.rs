//! Le sol, la tranche du bloc et l'eau, en aplats.

use super::{palette, Mood};
use crate::plains::layout::*;
use crate::plains::terrain::{self, CAVES, FALL};
use pixel_engine::cel::block::{block, inside, Block, Tone};
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::block::Cave;
use pixel_engine::pixel::builder::Builder;
use pixel_engine::pixel::liquid::{fall_shape, surface};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{bounds, Material, Mesh, NodeId, Scene, Stream};
use pixel_engine::texture::{Format, Level, Texture, TextureRef};
use std::sync::Arc;

/// Mailles par carreau.
const PATCH: usize = 40;

/// Dallages : milieu et rayon. L'arène a le sien, dans le shader.
fn paved_d(x: f64, z: f64) -> f64 {
    [(&CAMP, 3.4), (&CROSS, 1.9), (&CIRCLE, 2.6), (&TOWER, 2.6)].iter().map(|(s, r)| (x - s.x).hypot(z - s.z) - r).fold(f64::INFINITY, f64::min)
}
/// Ce que lisent les shaders. D'abord les distances à la route, à l'eau, au champ et au dallage ;
/// puis à la falaise, l'ombre des arbres et la sécheresse.
pub fn plans(shade: &Field) -> [TextureRef; 2] {
    const N: usize = 640;
    let at = |i: usize| (i as f64 + 0.5) / N as f64 * R * 2.0 - R;
    let code = |d: f64| clamp01((d + 2.0) / 8.0);
    let make = |f: &dyn Fn(f64, f64) -> [f64; 4]| -> TextureRef {
        let bytes = (0..N * N).flat_map(|i| f(at(i % N), at(i / N)).map(|v| (v * 255.0) as u8)).collect();
        Arc::new(Texture { levels: vec![Level { w: N as u32, h: N as u32, bytes }], format: Format::Linear, repeat: false, smooth: true })
    };
    [
        make(&|x, z| [road_d(x, z), water_d(x, z), field_d(x, z), paved_d(x, z)].map(code)),
        make(&|x, z| [code(plateau_d(x, z)), clamp01(shade.at(x, z)), fbm(x * 0.16 + 60.0, z * 0.16 + 40.0) + smooth(5.0, 0.0, water_d(x, z)) * -0.25, 1.0]),
    ]
}

/// Le sol, en carreaux : seuls ceux qui se voient sont dessinés. L'encre suit la falaise et les berges.
pub fn ground(look: &Look, scene: &mut Scene, parent: NodeId, [plan, more]: &[TextureRef; 2], mood: Mood) -> NodeId {
    let node = scene.group(parent, "sol");
    let m = Material::new("plains/ink-terrain", include_str!("shaders/terrain.wgsl")).texture(plan).texture(more).texture(&palette::ground(mood));
    let m = m.param(0, [R as f32, if mood == Mood::Dark { 1.0 } else { 0.0 }, 0.0, 0.0]).param(1, [ARENA.x as f32, ARENA.z as f32, ARENA.r as f32, 0.0]);
    let m = Arc::new(m.double_sided());
    let outline = &look.redraw.as_ref().expect("matières dessinées").look.outline;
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
                    let w = lerp(0.35, 1.0, smooth(1.2, 0.3, plateau_d(x, z).abs())) * smooth(0.0, 0.3, edge_d(x, z));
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
            scene.mesh(node, mesh(outline.clone(), vec![3, 3, 3, 4], shell, false));
        }
    }
    node
}

pub fn slab(look: &mut Look, scene: &mut Scene, parent: NodeId, mood: Mood) -> NodeId {
    // les deux faces du fond, qu'on ne voit qu'en tournant, ont chacune leur trou
    let back = |f, s| Cave { f, s, y: -3.4, w: 2.4, h: 2.0, d: 2.2, c: "#54405a", mat: "stone", round: true, frame: false };
    let caves = [CAVES[1].clone(), CAVES[0].clone(), back(2, 4.0), back(3, -6.0)];
    let dead = mood == Mood::Dark;
    let caves = caves.map(|c| if dead { Cave { c: "#0e0d14", ..c } } else { c });
    let parts = block(Block {
        size: R,
        height: &height,
        caves: &caves,
        layers: if dead { ["#4a4245", "#37343f", "#292836", "#191925"] } else { ["#e6be88", "#cf9270", "#94748a", "#5d5984"] },
        lawn: None,
        fine: (R * 2.0 / CELL) as usize / 2,
        turf: if dead { &["#1b1d1c", "#262825", "#33342d"] } else { &["#6d9a58", "#8db56a", "#a9c87a"] },
        vine: if dead { &["#17131a", "#221d24", "#2c2529"] } else { &["#6d9a58", "#8db56a", "#5c8656"] },
        tone: Tone {
            rim: &|_, i| match (dead, i % 2) {
                (false, 0) => "#b9a4a0",
                (false, _) => "#8d7f92",
                (true, 0) => "#33323d",
                (true, _) => "#22212a",
            },
            boulder: &|y| match (dead, y > -2.0) {
                (false, true) => "#c99a6a",
                (false, false) => "#8d7f92",
                (true, true) => "#2a272d",
                (true, false) => "#191820",
            },
            root: if dead { "#1a1518" } else { "#94603f" },
            shard: if dead { &["#0c0c12", "#12121a", "#191924"] } else { &["#524e78", "#676290", "#7d77a4"] },
        },
        wet: &|x, z| water_d(x, z) < 0.1,
        seed: 33,
        boulders: 90,
        roots: if dead { 34 } else { 20 },
        vines: 16,
    });
    let mut b = Builder::new();
    terrain::dress(&mut b, &mut Rng::new(12));
    let more = b.build(look, scene, parent, "cavités");
    let node = parts.finish(&look.redraw.as_ref().expect("matières dessinées").look, scene, parent);
    scene.attach(more, node);
    node
}

pub fn water(look: &mut Look, scene: &mut Scene, parent: NodeId, plan: &TextureRef, mood: Mood) -> NodeId {
    const WATER: &str = include_str!("shaders/water.wgsl");
    let tones = match mood {
        Mood::Bright => ["#2596c4", "#5fcbe0", "#f3ffff"],
        Mood::Dark => ["#04060a", "#0f1721", "#77869a"],
    };
    let paint = |mut m: Material, w: f32| {
        for (i, c) in tones.into_iter().enumerate() {
            let [r, g, b] = Color::from(c).f32();
            m = m.param(i, [r, g, b, if i == 0 { R as f32 } else { w }]);
        }
        m
    };
    let group = scene.group(parent, "eau");
    let flat = DMat4::from_rotation_x(-PI / 2.0);
    let mut g = Geo::plane(R * 2.0 - 0.04, R * 2.0 - 0.04, 1, 1);
    g.transform(&flat);
    let open = scene.group(group, "rivière");
    scene.at(open, 0.0, WATER_Y, 0.0);
    scene.mesh(open, surface(&g, paint(Material::new("plains/ink-water", WATER).texture(plan), 0.0), false));

    let fall = scene.group(group, "chute");
    scene.mesh(fall, surface(&fall_shape(&FALL), paint(Material::new("plains/ink-fall", include_str!("shaders/fall.wgsl")).double_sided(), 0.0), true));

    let mut g = Geo::circle(2.0, 32);
    g.transform(&flat);
    let pool = scene.group(group, "bassin");
    scene.at(pool, R - 0.02, POOL_Y, FALL_Z);
    let m = paint(Material::new("plains/ink-water", WATER).texture(plan), 1.0).param(3, [R as f32 + 0.35, FALL_Z as f32, R as f32 - 0.02, 2.0]);
    scene.mesh(pool, surface(&g, m, false));
    terrain::ford(look, scene, group);
    group
}
