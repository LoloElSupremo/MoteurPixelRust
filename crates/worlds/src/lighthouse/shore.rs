//! Tout ce qui ne bouge pas : le phare, la cabane du gardien et son ponton, les pierres et les touffes ;
//! l'eau et le faisceau de la lampe.

use super::layout::*;
use pixel_engine::cel::shapes::{at, ink, o, rot, Builder, Opts};
use pixel_engine::cel::Look;
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::liquid::surface;
use pixel_engine::scene::{Material, NodeId, Scene};

const SIDES: [f64; 2] = [-1.0, 1.0];

fn foot() -> f64 {
    height(TOWER.x, TOWER.z) - 0.15
}
fn top() -> f64 {
    foot() + STRIPE * 5.0 + 0.3
}
pub fn lamp() -> [f64; 3] {
    [TOWER.x, top() + 0.62, TOWER.z]
}
fn around(n: usize) -> impl Iterator<Item = (f64, f64)> {
    (0..n).map(move |i| {
        let (s, c) = ((i as f64 / n as f64) * PI * 2.0 + 0.3).sin_cos();
        (c, s)
    })
}

pub fn tower(look: &Look, scene: &mut Scene, parent: NodeId) -> NodeId {
    let mut b = Builder::new();
    let (x, z, h, foot, top) = (TOWER.x, TOWER.z, STRIPE, foot(), top());
    let wide = |t: f64| lerp(0.98, 0.6, t);
    b.cyl("stone", c::ROCK2, [1.35, 1.15, 0.4], [x, foot + 0.12, z], o());
    for i in 0..5 {
        let k = i as f64;
        b.cyl("stone", if i % 2 == 1 { c::WHITE } else { c::RED }, [wide(k / 5.0), wide((k + 1.0) / 5.0), h], [x, foot + 0.3 + h * (k + 0.5), z], o());
    }
    // le côté tourné vers le spectateur
    b.within(at(x, foot + 0.3, z, PI / 4.0), |b| {
        b.cuboid("wood", c::WOOD, [0.5, 0.85, 0.12], [0.0, 0.45, 0.95], Opts { round: 0.2, ..o() });
        b.ball("gold", c::GOLD, 0.05, [0.15, 0.45, 1.03], o());
        b.cuboid("stone", c::ROCK, [0.75, 0.14, 0.4], [0.0, 0.02, 1.1], o());
        for (i, a) in [(1.6, 0.35), (2.7, -0.3), (3.8, 0.25)] {
            b.within(at(0.0, i * h, 0.0, a), |b| {
                let r = wide(i / 5.0);
                b.cuboid("glow", "#ffe6a0", [0.24, 0.36, 0.08], [0.0, 0.0, r - 0.01], Opts { round: 0.5, ..o() });
                b.cuboid("wood", c::DARK, [0.36, 0.08, 0.14], [0.0, -0.23, r + 0.02], o());
            });
        }
    });
    b.cyl("iron", c::DARK, [0.72, 0.98, 0.2], [x, top, z], o());
    for (cx, s) in around(12) {
        b.limb("iron", c::IRON, [x + cx * 0.9, top + 0.1, z + s * 0.9], [x + cx * 0.9, top + 0.44, z + s * 0.9], [0.025; 2], o());
    }
    b.add(&Geo::torus(0.9, 0.035, 8, 40, PI * 2.0), "iron", c::IRON, Opts { p: [x, top + 0.45, z], r: [PI / 2.0, 0.0, 0.0], ..o() });
    b.ball("glow", "#fff3c4", 0.34, lamp(), o());
    b.halo(c::GOLD, 2.6, lamp());
    for (cx, s) in around(6) {
        b.limb("iron", c::DARK, [x + cx * 0.5, top + 0.1, z + s * 0.5], [x + cx * 0.5, top + 1.12, z + s * 0.5], [0.035; 2], o());
    }
    b.lathe("metal", c::RED, &[[0.001, 0.0], [0.7, 0.0], [0.72, 0.08], [0.5, 0.4], [0.18, 0.62], [0.001, 0.68]], Opts { p: [x, top + 1.12, z], seg: 28, ..o() });
    b.limb("gold", c::GOLD, [x, top + 1.75, z], [x, top + 2.1, z], [0.04, 0.02], o());
    b.ball("gold", c::GOLD, 0.09, [x, top + 1.86, z], o());
    b.build(look, scene, parent, "phare", true)
}

pub fn shore(look: &Look, scene: &mut Scene, parent: NodeId) -> NodeId {
    let mut b = Builder::new();
    let mut r = Rng::new(5);
    // la cabane
    b.within(at(HUT.x, height(HUT.x, HUT.z) - 0.05, HUT.z, 0.25), |b| {
        let mut wall = Geo::extrude(&[[-0.75, 0.0], [0.75, 0.0], [0.75, 1.1], [0.0, 1.75], [-0.75, 1.1]], 2.0);
        wall.transform(&(DMat4::from_translation(DVec3::new(-1.0, 0.0, 0.0)) * DMat4::from_rotation_y(PI / 2.0)));
        b.add(&wall, "wood", c::WHITE, Opts { sharp: true, ..o() });
        for s in SIDES {
            for i in 0..6 {
                let p = [-1.05 + i as f64 * 0.42, 1.46, s * 0.44];
                b.cuboid("wood", if i % 2 == 1 { c::ROOF } else { "#6292c2" }, [0.42, 0.1, 1.15], p, Opts { r: [s * 0.72, 0.0, 0.0], ..ink(0.6) });
            }
        }
        b.limb("wood", c::WOOD2, [-1.28, 1.86, 0.0], [1.28, 1.86, 0.0], [0.08; 2], o());
        b.cuboid("wood", c::RED, [0.5, 0.85, 0.1], [-0.45, 0.45, 0.76], o());
        b.cuboid("glow", "#ffe09a", [0.46, 0.4, 0.06], [0.52, 0.65, 0.76], o());
        b.cuboid("wood", c::WOOD, [0.6, 0.08, 0.14], [0.52, 0.42, 0.8], o());
        b.cuboid("stone", c::ROCK, [0.34, 0.8, 0.34], [0.6, 1.95, -0.3], o());
    });
    // le ponton
    for i in 0..6 {
        let z = -2.7 + i as f64 * 0.39;
        b.cuboid("wood", if i % 2 == 1 { c::WOOD3 } else { c::WOOD }, [0.95, 0.1, 0.36], [3.1, 0.42, z], ink(0.7));
        if i % 2 == 1 {
            for s in SIDES {
                b.limb("wood", c::WOOD2, [3.1 + s * 0.46, -0.6, z], [3.1 + s * 0.46, 0.62, z], [0.07; 2], o());
            }
        }
    }
    for [x, z, k] in [
        [4.9, -5.2, 0.42], [5.3, -4.4, 0.3], [-5.2, 0.6, 0.5], [-4.7, 1.4, 0.3], [-0.2, -4.6, 0.55], [0.4, -4.1, 0.3],
        [5.5, 5.3, 0.4], [-4.6, 5.0, 0.55], [-3.9, 5.4, 0.32], [-1.0, -1.4, 0.4], [4.7, 2.2, 0.35],
    ] {
        b.rock("stone", if k > 0.38 { c::ROCK2 } else { c::ROCK }, k, [x, height(x, z) + k * 0.35, z], rot([r.next() * 3.0, r.next() * 3.0, 0.0]));
    }
    // touffes d'herbe
    for _ in 0..90 {
        let x = (r.next() * 2.0 - 1.0) * (S - 0.4);
        let z = (r.next() * 2.0 - 1.0) * (S - 0.4);
        let y = height(x, z);
        if y < 0.3 || (x - TOWER.x).hypot(z - TOWER.z) < 1.4 || ((x - HUT.x).abs() < 1.4 && (z - HUT.z).abs() < 1.2) {
            continue;
        }
        for k in -1..2 {
            let to = [x + k as f64 * 0.1, y + 0.2 + r.next() * 0.16, z + (r.next() - 0.5) * 0.1];
            b.limb("leaf", if k != 0 { c::GRASS2 } else { c::GRASS }, [x, y - 0.03, z], to, [0.035, 0.008], ink(0.5));
        }
    }
    // étoiles de mer
    for (x, z, color) in [(-5.3, 3.4, c::COAT), (0.9, 5.7, "#ff8f7a"), (5.6, 0.2, c::PEARL)] {
        for i in 0..5 {
            let (s, co) = (i as f64 * 1.257).sin_cos();
            b.limb("star", color, [x, height(x, z) + 0.05, z], [x + co * 0.22, height(x, z) + 0.04, z + s * 0.22], [0.075, 0.03], ink(0.6));
        }
    }
    b.build(look, scene, parent, "rivage", true)
}

pub fn water(scene: &mut Scene, parent: NodeId) -> NodeId {
    let mut m = Material::new("lighthouse/sea", include_str!("shaders/sea.wgsl"));
    for (i, k) in [c::WATER, c::WATER2, c::FOAM].into_iter().enumerate() {
        let [r, g, b] = Color::from(k).f32();
        m = m.param(i, [r, g, b, 0.0]);
    }
    let mut g = Geo::circle(1.0, 80);
    g.transform(&DMat4::from_rotation_x(-PI / 2.0));
    let sea = scene.group(parent, "mer");
    scene.mesh(sea, surface(&g, m, false));
    scene.at(sea, BAY.x, SEA, BAY.z);
    scene[sea].scale = DVec3::new(BAY_R[0] * 1.12, 1.0, BAY_R[1] * 1.12);
    sea
}

/// Deux cônes de lumière qui tournent avec la lampe.
pub fn beam(scene: &mut Scene, parent: NodeId) -> NodeId {
    let node = scene.group(parent, "faisceau");
    let [x, y, z] = lamp();
    scene.at(node, x, y, z);
    for s in SIDES {
        let mut g = Geo::cylinder_with(0.0, 1.25, 7.5, 40, 12, true, 0.0, PI * 2.0);
        g.translate(0.0, -3.75, 0.0);
        g.transform(&DMat4::from_rotation_z((s * PI) / 2.0));
        let m = Material::new("lighthouse/beam", include_str!("shaders/beam.wgsl")).double_sided().additive();
        let mut mesh = surface(&g, m, false);
        mesh.order = 8;
        scene.mesh(node, mesh);
    }
    node
}
