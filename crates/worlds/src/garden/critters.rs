//! Les animaux : poules et poussins, canards, chat, lapin et papillons.

use super::layout::*;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::DVec3;
use pixel_engine::pixel::builder::{o, rot, seg, Builder, Opts};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::Tick;

const SIDES: [f64; 2] = [-1.0, 1.0];

/// Tourne de `a` vers `b` par le plus court chemin.
fn turn(a: f64, b: f64, k: f64) -> f64 {
    let mut d = (b - a) % (PI * 2.0);
    if d > PI {
        d -= PI * 2.0;
    }
    if d < -PI {
        d += PI * 2.0;
    }
    a + d * k
}
fn size(s: [f64; 3]) -> Opts {
    Opts { s, ..o() }
}

struct Hen {
    node: NodeId,
    head: NodeId,
    k: f64,
    x: f64,
    z: f64,
    a: f64,
    to: [f64; 2],
    wait: f64,
    hop: f64,
    peck: f64,
    nod: f64,
    /// Un poussin suit la poule, d'un côté ou de l'autre.
    follow: Option<f64>,
}
struct Butterfly {
    node: NodeId,
    wings: [NodeId; 2],
    x: f64,
    z: f64,
    was: [f64; 2],
    yaw: f64,
}
pub struct Critters {
    all: NodeId,
    r: Rng,
    hens: Vec<Hen>,
    ducks: [NodeId; 3],
    cat: [NodeId; 2],
    bunny: NodeId,
    ears: [NodeId; 2],
    flies: Vec<Butterfly>,
}
const ROOST: [f64; 3] = [-0.95, 1.75, 0.85];

fn hen(look: &mut Look, scene: &mut Scene, all: NodeId, body: &str, wing: &str) -> (NodeId, NodeId) {
    let root = scene.group(all, "poule");
    let mut b = Builder::new();
    b.ball("flat", body, 0.17, [0.0, 0.2, 0.0], size([0.85, 0.85, 1.1]));
    b.ball("flat", wing, 0.1, [0.13, 0.21, -0.01], size([0.4, 0.75, 1.2]));
    b.ball("flat", wing, 0.1, [-0.13, 0.21, -0.01], size([0.4, 0.75, 1.2]));
    b.cuboid("flat", wing, [0.06, 0.18, 0.1], [0.0, 0.32, -0.17], rot([-0.5, 0.0, 0.0]));
    for s in SIDES {
        b.cuboid("flat", "#f0a030", [0.03, 0.1, 0.03], [s * 0.06, 0.04, 0.0], o());
    }
    b.build(look, scene, root, "corps");
    let mut h = Builder::new();
    h.cuboid("flat", body, [0.12, 0.2, 0.12], [0.0, 0.07, 0.03], o());
    h.cuboid("flat", "#e83c3c", [0.04, 0.08, 0.12], [0.0, 0.2, 0.03], o());
    h.cuboid("flat", "#ffb030", [0.05, 0.05, 0.08], [0.0, 0.1, 0.12], o());
    h.cuboid("flat", "#e83c3c", [0.04, 0.06, 0.03], [0.0, 0.03, 0.1], o());
    for s in SIDES {
        h.cuboid("flat", "#2a1d27", [0.02, 0.035, 0.035], [s * 0.06, 0.13, 0.06], o());
    }
    let head = h.build(look, scene, root, "tête");
    scene.at(head, 0.0, 0.26, 0.13);
    (root, head)
}

fn duck(look: &mut Look, scene: &mut Scene, all: NodeId, k: f64, body: &str, head: &str) -> NodeId {
    let mut b = Builder::new();
    b.ball("flat", body, 0.2, [0.0, 0.07, 0.0], size([0.8, 0.6, 1.2]));
    b.cuboid("flat", body, [0.12, 0.08, 0.12], [0.0, 0.14, -0.22], rot([0.5, 0.0, 0.0]));
    b.ball("flat", head, 0.1, [0.0, 0.27, 0.17], o());
    b.cuboid("flat", head, [0.09, 0.14, 0.09], [0.0, 0.18, 0.15], o());
    b.cuboid("flat", "#ffa42e", [0.09, 0.035, 0.11], [0.0, 0.25, 0.28], o());
    for s in SIDES {
        b.cuboid("flat", "#221822", [0.02, 0.035, 0.035], [s * 0.09, 0.29, 0.2], o());
    }
    let g = b.build(look, scene, all, "canard");
    scene[g].scale = DVec3::splat(k);
    g
}

fn cat(look: &mut Look, scene: &mut Scene, all: NodeId) -> [NodeId; 2] {
    let g = scene.group(all, "chat");
    scene.at(g, 1.95, 0.375, 0.42).turn(g, 0.0, 0.25, 0.0);
    let (c, d) = ("#f0a050", "#d07c38");
    let mut b = Builder::new();
    b.ball("flat", c, 0.2, [0.0, 0.12, 0.0], size([1.25, 0.72, 0.85]));
    for x in [-0.1, 0.02, 0.13] {
        b.cuboid("flat", d, [0.04, 0.04, 0.24], [x, 0.25, 0.0], o());
    }
    b.ball("flat", c, 0.125, [-0.2, 0.15, 0.1], o());
    for s in SIDES {
        b.add(&Geo::cone(0.05, 0.1, 4), "flat", d, Opts { p: [-0.2 + s * 0.065, 0.28, 0.09], ..o() });
    }
    b.cuboid("flat", "#fff0d8", [0.09, 0.05, 0.05], [-0.2, 0.11, 0.21], o());
    for s in SIDES {
        b.cuboid("flat", "#5a3028", [0.05, 0.02, 0.02], [-0.2 + s * 0.05, 0.17, 0.22], o());
    }
    let body = b.build(look, scene, g, "corps");
    let mut t = Builder::new();
    t.limb("flat", d, [0.0, 0.0, 0.0], [0.05, -0.16, 0.05], [0.04, 0.035], seg(5));
    t.limb("flat", "#fff0d8", [0.05, -0.15, 0.05], [0.0, -0.27, 0.06], [0.035, 0.03], seg(5));
    let tail = t.build(look, scene, g, "queue");
    scene.at(tail, 0.22, 0.08, 0.14);
    [body, tail]
}

fn bunny(look: &mut Look, scene: &mut Scene, all: NodeId) -> (NodeId, [NodeId; 2]) {
    let g = scene.group(all, "lapin");
    scene.at(g, -1.72, BURROW_Y + 0.05, S - 0.75).turn(g, 0.0, 0.25, 0.0);
    let c = "#fff4e6";
    let mut b = Builder::new();
    b.ball("flat", c, 0.24, [0.0, 0.2, 0.0], size([0.9, 0.85, 1.05]));
    b.ball("flat", "#ffffff", 0.08, [0.0, 0.2, -0.26], o());
    b.ball("flat", c, 0.17, [0.0, 0.46, 0.12], o());
    b.cuboid("flat", "#f59ab0", [0.05, 0.035, 0.03], [0.0, 0.45, 0.285], o());
    for s in SIDES {
        b.cuboid("flat", "#3a2230", [0.035, 0.055, 0.03], [s * 0.08, 0.5, 0.26], o());
        b.ball("flat", c, 0.08, [s * 0.12, 0.05, 0.17], size([0.8, 0.6, 1.3]));
    }
    b.build(look, scene, g, "corps");
    let ears = SIDES.map(|s| {
        let mut e = Builder::new();
        e.cuboid("flat", c, [0.08, 0.3, 0.05], [0.0, 0.14, 0.0], o());
        e.cuboid("flat", "#f7b0c0", [0.04, 0.2, 0.02], [0.0, 0.14, 0.03], o());
        let m = e.build(look, scene, g, "oreille");
        scene.at(m, s * 0.07, 0.58, 0.08);
        m
    });
    (g, ears)
}

fn butterfly(look: &mut Look, scene: &mut Scene, all: NodeId, c1: &str, c2: &str) -> (NodeId, [NodeId; 2]) {
    let g = scene.group(all, "papillon");
    let wings = SIDES.map(|s| {
        let mut b = Builder::new();
        b.cuboid("flat", c1, [0.15, 0.012, 0.13], [s * 0.085, 0.0, 0.05], o());
        b.cuboid("flat", c2, [0.11, 0.012, 0.1], [s * 0.065, 0.0, -0.07], o());
        b.build(look, scene, g, "aile")
    });
    (g, wings)
}

impl Critters {
    pub fn new(look: &mut Look, scene: &mut Scene, parent: NodeId) -> Self {
        let all = scene.group(parent, "animaux");
        let mut r = Rng::new(88);
        let hens = [("#fffaf0", "#e8dccc", 1.0, None), ("#c87848", "#a05a38", 0.95, None), ("#ffe07a", "#f5c84e", 0.5, Some(0.7)), ("#ffe07a", "#f5c84e", 0.5, Some(-0.7))]
            .into_iter()
            .enumerate()
            .map(|(i, (body, wing, k, follow))| {
                let (node, head) = hen(look, scene, all, body, wing);
                let t = i as f64;
                Hen {
                    node, head, k, follow, x: ROOST[0] + (t - 1.5) * 0.3, z: ROOST[1] + (i % 2) as f64 * 0.3, a: t, to: [ROOST[0], ROOST[1]],
                    wait: 1.0 + r.next() * 2.0, hop: 0.0, peck: 0.0, nod: 0.0,
                }
            })
            .collect();
        let ducks = [(1.0, "#fdf8f0", "#2f8a5c"), (0.55, "#ffe07a", "#ffe88e"), (0.55, "#ffe07a", "#ffe88e")].map(|(k, b, h)| duck(look, scene, all, k, b, h));
        let cat = cat(look, scene, all);
        let (bunny, ears) = bunny(look, scene, all);
        let flies = [
            ("#ffb03a", "#ff7f3a", -2.9, 0.6), ("#8fd0ff", "#5a9cf0", 1.0, 3.3), ("#fff2f8", "#ffb8d4", 3.0, 0.3), ("#ffe45e", "#ffc23a", -2.6, 3.7), ("#c8a0ff", "#9a70e8", 3.4, -1.3),
        ]
        .into_iter()
        .map(|(a, b, x, z)| {
            let (node, wings) = butterfly(look, scene, all, a, b);
            Butterfly { node, wings, x, z, was: [x, z], yaw: 0.0 }
        })
        .collect();
        Self { all, r, hens, ducks, cat, bunny, ears, flies }
    }

    pub fn update(&mut self, scene: &mut Scene, t: &Tick) {
        let (time, dt) = (t.time, t.dt);
        scene[self.all].visible = t.age > 2.2;
        let pop = clamp01((t.age - 2.2) / 0.5);
        for i in 0..self.hens.len() {
            let (lx, lz, la) = (self.hens[0].x, self.hens[0].z, self.hens[0].a);
            let r = &mut self.r;
            let h = &mut self.hens[i];
            let chick = h.follow.is_some();
            if let Some(o) = h.follow {
                h.to = [lx - (la + o).sin() * 0.36, lz - (la + o).cos() * 0.36];
            }
            let (dx, dz) = (h.to[0] - h.x, h.to[1] - h.z);
            let d = dx.hypot(dz);
            if h.wait > 0.0 && !chick {
                h.wait -= dt;
                h.peck += dt;
                if h.wait <= 0.0 {
                    let a = r.next() * 6.28;
                    let q = r.next().sqrt() * ROOST[2];
                    h.to = [ROOST[0] + a.cos() * q, ROOST[1] + a.sin() * q];
                    h.peck = 0.0;
                }
            } else if d > if chick { 0.1 } else { 0.06 } {
                let v = d.min(if chick { 0.6 } else { 0.42 } * dt);
                h.x += (dx / d) * v;
                h.z += (dz / d) * v;
                h.hop += dt * 13.0;
                h.a = turn(h.a, dx.atan2(dz), 1.0 - (-dt * 7.0).exp());
                h.peck = 0.0;
            } else if !chick {
                h.wait = 1.6 + r.next() * 3.5;
            } else {
                h.peck += dt;
            }
            let moving = h.peck == 0.0;
            let up = if moving { h.hop.sin().abs() * 0.045 } else { 0.0 };
            scene.at(h.node, h.x, height(h.x, h.z) + up, h.z).turn(h.node, 0.0, h.a, if moving { h.hop.sin() * 0.08 } else { 0.0 });
            let target = if moving {
                (h.hop * 2.0).sin() * 0.12
            } else {
                (h.peck * 5.5).sin().max(0.0) * if (h.peck * 0.9).sin() > -0.2 { 1.25 } else { 0.0 }
            };
            h.nod = lerp(h.nod, target, 1.0 - (-dt * 18.0).exp());
            scene.at(h.head, 0.0, 0.26 - h.nod * 0.06, 0.13).turn(h.head, h.nod, 0.0, 0.0);
            scene[h.node].scale = DVec3::splat(h.k * pop);
        }
        for (i, d) in self.ducks.iter().enumerate() {
            let k = i as f64;
            let a = time * 0.26 - k * 0.52 - if i > 0 { 0.1 } else { 0.0 };
            let q = 0.66 + (a * 2.0).sin() * 0.1;
            scene
                .at(*d, 2.3 + a.cos() * q * 1.1, WATER_Y - 0.01 + (time * 1.9 + k * 1.4).sin() * 0.018, 2.5 + a.sin() * q * 0.8)
                .turn(*d, (time * 1.9 + k).sin() * 0.05, -a, (time * 1.5 + k).sin() * 0.05);
        }
        let [body, tail] = self.cat;
        scene[body].scale.y = 1.0 + (time * 1.7).sin() * 0.035;
        scene.turn(tail, 0.0, 0.0, (time * 1.1).sin() * 0.35 * (0.5 + 0.5 * (time * 0.37).sin()));
        scene[self.bunny].scale.y = 1.0 + (time * 2.4).sin() * 0.025;
        for (i, e) in self.ears.iter().enumerate() {
            let side = if i == 1 { -1.0 } else { 1.0 };
            let twitch = (time * 0.9 + i as f64 * 0.7).sin().max(0.0).powi(24) * 0.5;
            scene.turn(*e, -0.15, 0.0, (0.12 + twitch) * side);
        }
        for (i, f) in self.flies.iter_mut().enumerate() {
            let i = i as f64;
            let k = time * 0.5 + i * 2.3;
            let x = f.x + (k * 1.1).sin() * 0.75 + (k * 2.7).sin() * 0.2;
            let z = f.z + (k * 0.9).cos() * 0.7 + (k * 2.3).cos() * 0.2;
            f.yaw = turn(f.yaw, (x - f.was[0]).atan2(z - f.was[1]), 1.0 - (-dt * 5.0).exp());
            f.was = [x, z];
            scene.at(f.node, x, 0.85 + (k * 1.9).sin() * 0.28 + (time * 9.0 + i).sin() * 0.03, z).turn(f.node, 0.0, f.yaw, 0.0);
            let w = (time * 15.0 + i * 2.0).sin() * 0.95 + 0.25;
            scene.turn(f.wings[0], 0.0, 0.0, -w).turn(f.wings[1], 0.0, 0.0, w);
        }
    }
}
