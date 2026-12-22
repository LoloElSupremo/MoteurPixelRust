//! Ceux qui vivent dans la zone : héros, villageois, moutons, slimes, gobelins, oiseaux et golem.

use super::kit::{skull, sized, upright, Kit, GOLD, IRON, SIDES, STONE, WOOD, WOOD_L};
use super::layout::*;
use super::truth;
use super::walk::floor;
use crate::garden::witch::{Figure, Pose};
use crate::zone::{turn, Ground, Walker};
use pixel_engine::color::glow_color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::DVec3;
use pixel_engine::pixel::builder::{o, rot, seg, Builder, Opts};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};

/// Proportions d'adulte de la plaine morte : corps élancé, tête plus petite.
const GRIM: DVec3 = DVec3::new(1.0, 1.28, 1.0);
const GRIM_HEAD: DVec3 = DVec3::new(0.8, 0.68, 0.8);

// ------------------------------------------------------------------ héros

/// La sorcière du jardin, partie à l'aventure.
pub struct Hero {
    fig: Figure,
    marker: NodeId,
    /// Carrure : la version sombre est plus grande et plus mince.
    frame: DVec3,
    pub walker: Walker,
}

impl Hero {
    pub fn new(look: &mut Look, scene: &mut Scene, root: NodeId, grim: bool) -> Self {
        let fig = Figure::new(look, scene, root);
        let mut b = Builder::new();
        for i in 0..4 {
            let a = i as f64 * PI / 2.0;
            b.cuboid("glow", glow_color("#fff0a8", 1.7), [0.2, 0.03, 0.07], [a.cos() * 0.3, 0.0, a.sin() * 0.3], rot([0.0, -a, 0.0]));
        }
        let marker = b.build(look, scene, root, "repère");
        scene[marker].visible = false;
        if grim {
            scene[fig.head].scale = GRIM_HEAD;
            let mut b = Builder::new();
            truth::mask(&mut b);
            b.build(look, scene, fig.head, "masque");
            let mut b = Builder::new();
            truth::clinging(&mut b);
            b.build(look, scene, fig.cloak, "mains");
        }
        let frame = if grim { GRIM } else { DVec3::ONE };
        Self { fig, marker, frame, walker: Walker::new(START, floor(START[0], START[1]), -2.0) }
    }
    pub fn update(&mut self, s: &mut Scene, ground: &Ground, time: f64, dt: f64, age: f64) {
        self.walker.update(ground, dt);
        let w = &self.walker;
        let (node, p) = (self.fig.root, w.feet());
        s[node].visible = age > 2.6;
        s.at(node, p.x, p.y + 0.03, p.z).turn(node, 0.0, w.yaw, 0.0);
        s[node].scale = self.frame * clamp((age - 2.6) / 0.5, 0.001, 1.0);
        self.fig.pose(s, &Pose { time, step: w.step, walk: w.walk, ..Default::default() });

        // le repère se referme là où l'on a cliqué
        let (at, t) = w.aim;
        s[self.marker].visible = t < 0.55;
        s.at(self.marker, at[0], floor(at[0], at[1]) + 0.08, at[1]).turn(self.marker, 0.0, t * 2.0, 0.0);
        s[self.marker].scale = DVec3::splat(1.35 - t * 1.6);
    }
}

// ------------------------------------------------------------------ promeneurs

/// Quelqu'un qui flâne autour d'un point.
struct Roamer {
    node: NodeId,
    kind: Kind,
    home: [f64; 2],
    reach: f64,
    at: [f64; 2],
    to: [f64; 2],
    yaw: f64,
    wait: f64,
    phase: f64,
    size: f64,
    /// Membres : jambes, bras ou tête, selon la bête.
    parts: Vec<NodeId>,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Slime,
    Goblin,
    Sheep,
}

impl Roamer {
    fn update(&mut self, s: &mut Scene, ground: &Ground, r: &mut Rng, time: f64, dt: f64) {
        let (dx, dz) = (self.to[0] - self.at[0], self.to[1] - self.at[1]);
        let d = dx.hypot(dz);
        let pace = match self.kind {
            Kind::Slime => 1.1,
            Kind::Goblin => 0.95,
            Kind::Sheep => 0.42,
        };
        let mut moving = 0.0;
        let (mut hop, mut squash) = (0.0, (time * 2.6 + self.phase).sin() * 0.05);
        if d < 0.06 {
            self.wait -= dt;
            if self.wait < 0.0 {
                self.wait = 0.8 + r.next() * if self.kind == Kind::Slime { 1.6 } else { 4.5 };
                let (a, q) = (r.next() * PI * 2.0, r.next().sqrt() * self.reach);
                let to = [self.home[0] + a.cos() * q, self.home[1] + a.sin() * q];
                if ground.clear(self.at, to) {
                    self.to = to;
                }
            }
        } else {
            let want = dx.atan2(dz);
            self.yaw = turn(self.yaw, want, 1.0 - (-7.0 * dt).exp());
            let mut go = pace * dt;
            if self.kind == Kind::Slime {
                // un slime n'avance qu'en l'air
                let t = (time * 1.35 + self.phase).rem_euclid(1.0);
                let up = clamp01((t - 0.3) / 0.6);
                hop = (up * PI).sin() * 0.42;
                go *= if up > 0.0 && up < 1.0 { 1.7 } else { 0.0 };
                squash = if t < 0.3 { -0.26 * (t / 0.3 * PI).sin() } else { 0.16 * (up * PI).sin() };
            }
            moving = 1.0;
            let k = (go / d).min(1.0);
            self.at = [self.at[0] + dx * k, self.at[1] + dz * k];
        }
        let [x, z] = self.at;
        let z3 = self.size;
        s.at(self.node, x, floor(x, z) + hop * z3, z).turn(self.node, 0.0, self.yaw, 0.0);
        s[self.node].scale = if self.kind == Kind::Slime { DVec3::new(1.0 - squash * 0.6, 1.0 + squash, 1.0 - squash * 0.6) * z3 } else { DVec3::splat(z3) };
        let stride = (time * if self.kind == Kind::Goblin { 9.0 } else { 7.0 } + self.phase).sin() * moving;
        match self.kind {
            Kind::Slime => {}
            Kind::Goblin => {
                for (i, p) in self.parts.iter().take(2).enumerate() {
                    s.turn(*p, stride * SIDES[i] * 0.7, 0.0, 0.0);
                }
                s.turn(self.parts[2], -stride * 0.5 - 0.15, 0.0, 0.0);
                s.turn(self.parts[3], stride * 0.35 - 0.5 + (time * 1.6 + self.phase).sin() * 0.06, 0.0, 0.0);
            }
            Kind::Sheep => {
                for (i, p) in self.parts.iter().take(4).enumerate() {
                    s.turn(*p, stride * [1.0, -1.0, -1.0, 1.0][i] * 0.45, 0.0, 0.0);
                }
                // à l'arrêt, il broute
                let graze = smooth(0.0, 0.6, (time * 0.5 + self.phase).sin()) * (1.0 - moving);
                s.turn(self.parts[4], graze * 0.85 + (time * 6.0).sin() * 0.05 * graze, 0.0, 0.0);
            }
        }
    }
}

fn slime(k: &mut Kit, home: [f64; 2], reach: f64, size: f64, [dark, base, light]: [&'static str; 3], king: bool) -> Roamer {
    let mut b = Builder::new();
    b.ball("flat", base, 0.42, [0.0, 0.29, 0.0], Opts { detail: 2, ..sized([1.0, 0.78, 1.0]) });
    b.cyl("flat", dark, [0.44, 0.4, 0.1], [0.0, 0.05, 0.0], seg(12));
    // un reflet mouillé ; sur la plaine morte, il ne brille plus
    b.ball(if k.dead() { "flat" } else { "glow" }, glow_color(light, 1.15), 0.12, [-0.16, 0.5, 0.17], sized([1.0, 0.6, 1.0]));
    b.ball("flat", light, 0.16, [0.06, 0.55, -0.02], sized([1.2, 0.5, 1.2]));
    for s in SIDES {
        if k.dead() {
            // plus rien de mignon : deux braises au fond d'une masse noire
            b.cuboid("glow", glow_color("#ff5a2a", 1.5), [0.12, 0.05, 0.05], [s * 0.14, 0.34, 0.4], rot([0.0, 0.0, s * 0.45]));
            continue;
        }
        b.cuboid("flat", "#2c1f35", [0.075, 0.14, 0.05], [s * 0.14, 0.32, 0.4], o());
        b.cuboid("flat", "#ffffff", [0.03, 0.045, 0.03], [s * 0.14 - 0.015, 0.36, 0.42], o());
    }
    b.cuboid("flat", "#2c1f35", [0.1, 0.035, 0.05], [0.0, 0.21, 0.405], o());
    if k.dead() {
        // les os de ce qu'il a avalé
        skull(&mut b, [0.2, 0.52, -0.12], 0.9, 0.8);
        for (from, to) in [([-0.3, 0.3, 0.1], [-0.5, 0.5, 0.16]), ([-0.1, 0.5, -0.2], [-0.2, 0.76, -0.3]), ([0.34, 0.2, 0.1], [0.52, 0.32, 0.24])] {
            b.limb("flat", "#f0e4cc", from, to, [0.03, 0.02], seg(5));
        }
    }
    if king {
        b.cyl("flat", GOLD, [0.17, 0.21, 0.13], [0.0, 0.67, 0.0], seg(8));
        for i in 0..5 {
            let a = i as f64 / 5.0 * PI * 2.0;
            b.add(&Geo::cone(0.055, 0.2, 4), "flat", GOLD, Opts { p: [a.sin() * 0.19, 0.82, a.cos() * 0.19], ..o() });
        }
        b.cuboid("glow", glow_color("#ff4a6a", 1.6), [0.07, 0.07, 0.04], [0.0, 0.65, 0.21], o());
    }
    roamer(k, b, Kind::Slime, home, reach, size, vec![])
}

fn goblin(k: &mut Kit, home: [f64; 2], reach: f64, cloth: &'static str) -> Roamer {
    const SKIN: &str = "#7fb84a";
    let mut b = Builder::new();
    b.cyl("flat", cloth, [0.21, 0.15, 0.36], [0.0, 0.42, 0.0], seg(8));
    b.cuboid("flat", WOOD, [0.36, 0.06, 0.32], [0.0, 0.34, 0.0], o());
    b.ball("flat", SKIN, 0.23, [0.0, 0.78, 0.02], sized([1.1, 0.92, 1.0]));
    b.cuboid("flat", "#6aa03c", [0.07, 0.07, 0.15], [0.0, 0.76, 0.27], o());
    for s in SIDES {
        b.add(&Geo::cone(0.085, 0.36, 4), "flat", SKIN, Opts { p: [s * 0.36, 0.84, 0.0], ..rot([0.0, 0.0, -s * 1.25]) });
        b.cuboid("glow", glow_color("#ffe25a", 1.4), [0.08, 0.06, 0.04], [s * 0.1, 0.83, 0.22], o());
        b.cuboid("flat", "#fff8e8", [0.035, 0.07, 0.03], [s * 0.07, 0.68, 0.22], o());
    }
    if k.dead() {
        truth::stolen_face(&mut b);
    }
    b.cyl("flat", "#8d8494", [0.25, 0.16, 0.13], [0.0, 0.98, -0.02], seg(7));
    b.add(&Geo::cone(0.05, 0.16, 4), "flat", "#f0e4cc", Opts { p: [0.0, 1.1, -0.02], ..o() });
    let mut limbs = vec![];
    for s in SIDES {
        let mut b = Builder::new();
        b.limb("flat", "#6aa03c", [0.0; 3], [0.0, -0.22, 0.0], [0.06, 0.055], seg(5));
        b.cuboid("flat", "#6e4636", [0.11, 0.06, 0.18], [0.0, -0.23, 0.03], o());
        limbs.push(([s * 0.1, 0.27, 0.0], b));
    }
    for s in SIDES {
        let mut b = Builder::new();
        b.limb("flat", SKIN, [0.0; 3], [s * 0.05, -0.28, 0.02], [0.06, 0.05], seg(5));
        if s > 0.0 {
            // une massue cloutée
            b.limb("wood", WOOD_L, [0.05, -0.28, -0.06], [0.05, -0.24, 0.5], [0.035, 0.08], seg(6));
            b.rock("flat", "#8d8494", 0.09, [0.05, -0.24, 0.5], o());
        }
        limbs.push(([s * 0.19, 0.57, 0.0], b));
    }
    roamer(k, b, Kind::Goblin, home, reach, 1.0, limbs)
}

fn sheep(k: &mut Kit, home: [f64; 2], reach: f64, size: f64, black: bool) -> Roamer {
    let wool = if black || k.dead() { ["#5a4d5e", "#6c5e70"] } else { ["#fff6e8", "#f0e2d4"] };
    let mut b = Builder::new();
    if k.dead() {
        truth::carcass(&mut b);
    }
    for (i, [x, y, z, r]) in [[0.0, 0.52, 0.0, 0.33], [0.13, 0.6, 0.24, 0.22], [-0.13, 0.6, 0.2, 0.22], [0.14, 0.58, -0.22, 0.23], [-0.14, 0.57, -0.24, 0.22], [0.0, 0.72, 0.0, 0.22]].into_iter().enumerate().filter(|_| !k.dead()) {
        b.ball("flat", wool[i % 2], r, [x, y, z], o());
    }
    let face = if black || k.dead() { "#3a2f42" } else { "#6e5a62" };
    let mut limbs: Vec<_> = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
        .map(|[x, z]| {
            let mut b = Builder::new();
            b.cuboid("flat", face, [0.09, 0.3, 0.09], [0.0, -0.14, 0.0], o());
            ([x * 0.15, 0.3, z * 0.2], b)
        })
        .into_iter()
        .collect();
    let mut b2 = Builder::new();
    b2.cuboid("flat", face, [0.2, 0.22, 0.27], [0.0, 0.0, 0.14], o());
    b2.ball("flat", wool[0], 0.14, [0.0, 0.12, 0.05], o());
    for s in SIDES {
        b2.cuboid("flat", face, [0.15, 0.06, 0.08], [s * 0.16, 0.04, 0.07], rot([0.0, 0.0, -s * 0.4]));
        if k.dead() {
            // des boucs, aux yeux qui luisent
            b2.cuboid("glow", glow_color("#ff5a2a", 1.5), [0.035, 0.03, 0.03], [s * 0.07, 0.04, 0.275], o());
            for (from, to, w) in [([0.06, 0.12, 0.02], [0.17, 0.3, -0.06], 0.045), ([0.17, 0.3, -0.06], [0.3, 0.3, -0.2], 0.036), ([0.3, 0.3, -0.2], [0.35, 0.16, -0.24], 0.024)] {
                b2.limb("flat", "#d9c9b0", [s * from[0], from[1], from[2]], [s * to[0], to[1], to[2]], [w, w * 0.7], seg(6));
            }
            continue;
        }
        b2.cuboid("flat", "#ffffff", [0.04, 0.05, 0.03], [s * 0.07, 0.04, 0.275], o());
    }
    if k.dead() {
        truth::human_muzzle(&mut b2);
    }
    limbs.push(([0.0, 0.66, 0.38], b2));
    roamer(k, b, Kind::Sheep, home, reach, size, limbs)
}

fn roamer(k: &mut Kit, b: Builder, kind: Kind, home: [f64; 2], reach: f64, size: f64, limbs: Vec<([f64; 3], Builder)>) -> Roamer {
    let node = b.build(k.look, k.scene, k.root, "promeneur");
    let parts = limbs.into_iter().map(|(at, b)| k.part(node, "membre", at, b)).collect();
    let r = &mut k.r;
    let (a, q) = (r.next() * PI * 2.0, r.next().sqrt() * reach);
    let at = [home[0] + a.cos() * q, home[1] + a.sin() * q];
    Roamer { node, kind, home, reach, at, to: at, yaw: r.next() * 6.0, wait: r.next() * 2.0, phase: r.next() * 6.0, size, parts }
}

// ------------------------------------------------------------------ villageois

struct Villager {
    arm: NodeId,
    head: NodeId,
    /// Vrai s'il frappe l'enclume.
    works: bool,
    phase: f64,
}
/// Tenue : tunique, tablier, cheveux, chapeau.
fn villager(k: &mut Kit, at: [f64; 2], yaw: f64, [cloth, apron, hair, hat]: [&'static str; 4], tool: Tool) -> Villager {
    const SKIN: &str = "#ffd3ae";
    let mut b = Builder::new();
    for s in SIDES {
        b.cuboid("flat", "#5a4458", [0.13, 0.34, 0.15], [s * 0.1, 0.17, 0.0], o());
        b.cuboid("flat", "#4a3340", [0.14, 0.09, 0.22], [s * 0.1, 0.05, 0.04], o());
    }
    b.cyl("flat", cloth, [0.26, 0.19, 0.56], [0.0, 0.6, 0.0], seg(9));
    b.cuboid("flat", apron, [0.3, 0.42, 0.06], [0.0, 0.52, 0.22], rot([-0.1, 0.0, 0.0]));
    b.cyl("flat", WOOD, [0.24, 0.235, 0.06], [0.0, 0.58, 0.0], seg(9));
    b.limb("flat", cloth, [-0.2, 0.84, 0.0], [-0.27, 0.56, 0.08], [0.085, 0.07], seg(6));
    b.ball("flat", SKIN, 0.06, [-0.28, 0.51, 0.1], o());
    if tool == Tool::Spear {
        b.cuboid("wood", WOOD, [0.05, 1.9, 0.05], [-0.33, 0.95, 0.14], upright());
        b.add(&Geo::cone(0.08, 0.3, 4), "flat", "#dfe4f2", Opts { p: [-0.33, 2.02, 0.14], ..o() });
    }
    let node = b.build(k.look, k.scene, k.root, "villageois");
    let node = if k.dead() {
        // l'intro règle l'échelle du nœud posé : la carrure se règle un cran plus bas
        let outer = k.scene.group(k.root, "villageois");
        k.scene.attach(node, outer);
        k.scene[node].scale = GRIM;
        k.stand(outer, at);
        k.scene.turn(outer, 0.0, yaw, 0.0);
        node
    } else {
        k.stand(node, at);
        k.scene.turn(node, 0.0, yaw, 0.0);
        node
    };
    let mut b = Builder::new();
    b.ball("flat", SKIN, 0.19, [0.0, 0.17, 0.0], o());
    b.ball("flat", hair, 0.205, [0.0, 0.2, -0.045], o());
    if k.dead() {
        truth::hollow_face(&mut b);
    }
    for s in SIDES {
        b.cuboid("flat", "#2c1f35", [0.045, 0.07, 0.03], [s * 0.075, 0.18, 0.175], o());
    }
    match tool {
        Tool::Spear => {
            b.cyl("flat", hat, [0.24, 0.19, 0.16], [0.0, 0.33, 0.0], seg(8));
            b.add(&Geo::cone(0.19, 0.16, 8), "flat", hat, Opts { p: [0.0, 0.48, 0.0], ..o() });
            b.cuboid("flat", "#c8453f", [0.05, 0.2, 0.22], [0.0, 0.6, -0.03], o());
        }
        Tool::Hammer => {
            b.cuboid("flat", hair, [0.26, 0.2, 0.1], [0.0, 0.04, 0.14], o());
            b.cyl("flat", hat, [0.215, 0.2, 0.08], [0.0, 0.3, -0.01], seg(9));
        }
        _ => {
            b.cyl("flat", hat, [0.36, 0.35, 0.035], [0.0, 0.31, 0.0], seg(11));
            b.cyl("flat", hat, [0.2, 0.15, 0.17], [0.0, 0.4, 0.0], seg(9));
            b.cyl("flat", "#c8453f", [0.205, 0.195, 0.05], [0.0, 0.345, 0.0], seg(9));
        }
    }
    let head = k.part(node, "tête", [0.0, 0.88, 0.0], b);
    if k.dead() {
        k.scene[head].scale = GRIM_HEAD;
    }
    let mut b = Builder::new();
    b.limb("flat", cloth, [0.0; 3], [0.03, -0.28, 0.0], [0.085, 0.07], seg(6));
    b.ball("flat", SKIN, 0.06, [0.035, -0.33, 0.0], o());
    match tool {
        Tool::Hammer => {
            b.cuboid("wood", WOOD_L, [0.05, 0.05, 0.42], [0.035, -0.33, 0.14], o());
            b.cuboid("flat", "#7d7890", [0.14, 0.2, 0.14], [0.035, -0.33, 0.36], o());
        }
        Tool::Fork => {
            b.limb("wood", WOOD_L, [0.04, 0.4, 0.12], [0.04, -0.86, 0.02], [0.028, 0.028], seg(5));
            for i in 0..3 {
                b.cuboid("flat", IRON, [0.03, 0.03, 0.26], [-0.04 + i as f64 * 0.08, 0.44, 0.24], rot([-0.9, 0.0, 0.0]));
            }
        }
        _ => {}
    }
    let arm = k.part(node, "bras", [0.2, 0.84, 0.0], b);
    k.round(at[0], at[1], 0.28);
    Villager { arm, head, works: tool == Tool::Hammer, phase: at[0] * 1.7 }
}
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    None,
    Hammer,
    Fork,
    Spear,
}

// ------------------------------------------------------------------ le maître de l'arène

/// Un golem assoupi. Ses yeux s'allument quand on approche.
struct Golem {
    body: NodeId,
    head: NodeId,
    eyes: NodeId,
    arms: [NodeId; 2],
    awake: f64,
}
const LAIR: [f64; 2] = [ARENA.x - 1.0, ARENA.z - 1.0];
impl Golem {
    fn new(k: &mut Kit) -> Self {
        let node = k.scene.group(k.root, "golem");
        k.stand(node, LAIR);
        k.scene.turn(node, 0.0, PI / 4.0, 0.0);
        let moss = "#7c8a48";
        let mut b = Builder::new();
        // assis, jambes devant lui
        for s in SIDES {
            b.cuboid("stone", STONE[1], [0.72, 0.6, 1.2], [s * 0.62, 0.32, 0.7], rot([0.0, s * 0.18, 0.0]));
            b.cuboid("stone", STONE[0], [0.8, 0.86, 0.5], [s * 0.76, 0.4, 1.4], rot([0.0, s * 0.18, 0.0]));
            b.cuboid("flat", moss, [0.6, 0.08, 0.7], [s * 0.62, 0.64, 0.6], rot([0.0, s * 0.18, 0.0]));
        }
        b.cuboid("stone", STONE[1], [1.5, 0.7, 1.1], [0.0, 0.36, 0.0], o());
        k.part(node, "assise", [0.0; 3], b);
        let mut b = Builder::new();
        b.cuboid("stone", STONE[0], [1.7, 1.1, 1.2], [0.0, 0.5, 0.0], o());
        b.rock("stone", STONE[2], 0.95, [0.0, 1.15, -0.1], sized([1.25, 0.78, 0.85]));
        b.rock("flat", moss, 0.8, [0.0, 1.36, -0.3], sized([1.2, 0.7, 0.75]));
        for i in 0..5 {
            let turn = k.r.turn3();
            b.rock("stone", STONE[i % 4], 0.24, [-0.8 + i as f64 * 0.4, 1.78 - (i as f64 - 2.0).abs() * 0.14, -0.55], rot(turn));
        }
        // le cœur, une rune incandescente
        for (x, y, w, h) in [(0.0, 0.95, 0.12, 0.7), (0.17, 1.1, 0.34, 0.1), (-0.15, 0.82, 0.3, 0.1)] {
            b.cuboid("glow", glow_color("#ff8a4a", 1.6), [w, h, 0.05], [x, y - 0.2, 0.68], o());
        }
        if k.dead() {
            // la pierre a pris avec elle ceux qui dormaient dessous
            for (x, y, z, a, q) in [(-0.62, 0.8, 0.62, -0.2, 1.7), (0.6, 0.55, 0.64, 0.3, 1.8), (-0.45, 0.25, 0.66, 0.1, 1.5), (0.7, 1.2, 0.5, 0.4, 1.6), (-0.75, 1.35, 0.45, -0.4, 1.7), (0.25, 0.15, 0.66, -0.1, 1.4)] {
                skull(&mut b, [x, y, z], a, q);
            }
            for (x, y, a) in [(-0.3, 1.25, 0.2), (0.42, 0.95, -0.3), (-0.75, 0.35, -0.5)] {
                truth::hand(&mut b, [x, y, 0.72], a, [0.9, 0.35, 1.5], truth::BONE);
            }
            truth::heart(&mut b, [0.0, 0.75, 0.68], 1.0);
        }
        let body = k.part(node, "torse", [0.0, 0.62, -0.1], b);
        let mut b = Builder::new();
        b.rock("stone", STONE[1], 0.52, [0.0, 0.3, 0.0], sized([1.0, 0.9, 0.95]));
        b.cuboid("stone", STONE[2], [0.86, 0.16, 0.3], [0.0, 0.54, 0.36], rot([0.25, 0.0, 0.0]));
        b.cuboid("stone", STONE[0], [0.66, 0.26, 0.36], [0.0, 0.0, 0.34], o());
        b.cuboid("flat", "#2c1f35", [0.7, 0.24, 0.06], [0.0, 0.32, 0.45], o());
        for s in SIDES {
            b.limb("stone", STONE[2], [s * 0.36, 0.55, 0.0], [s * 0.72, 1.02, 0.1], [0.14, 0.04], seg(6));
        }
        let head = k.part(body, "tête", [0.0, 1.5, 0.78], b);
        k.scene[head].scale = DVec3::splat(1.25);
        let mut b = Builder::new();
        for s in SIDES {
            b.cuboid("glow", glow_color("#ffb04a", 2.4), [0.2, 0.15, 0.05], [s * 0.18, 0.0, 0.49], o());
        }
        let eyes = k.part(head, "yeux", [0.0, 0.32, 0.0], b);
        let arms = SIDES.map(|s| {
            let mut b = Builder::new();
            b.rock("stone", STONE[1], 0.52, [s * 0.1, 0.05, 0.0], rot([0.2, 0.3, 0.1]));
            b.rock("flat", moss, 0.36, [s * 0.12, 0.27, -0.08], sized([1.1, 0.8, 1.1]));
            b.cuboid("stone", STONE[0], [0.42, 0.8, 0.46], [s * 0.18, -0.6, 0.1], rot([0.0, 0.0, s * 0.12]));
            b.rock("stone", STONE[2], 0.48, [s * 0.24, -1.22, 0.3], rot([0.3, 0.2, 0.0]));
            k.part(body, "bras", [s * 1.3, 1.25, 0.0], b)
        });
        k.round(LAIR[0] + 0.3, LAIR[1] + 0.3, 1.6);
        k.lamp("#ff8a4a", 4.5, 4.0, [LAIR[0] + 1.6, 1.5, LAIR[1] + 1.6]);
        Self { body, head, eyes, arms, awake: 0.0 }
    }
    fn update(&mut self, s: &mut Scene, hero: [f64; 2], time: f64, dt: f64) {
        let near = (hero[0] - LAIR[0]).hypot(hero[1] - LAIR[1]) < 7.0;
        self.awake += (if near { 1.0 } else { 0.0 } - self.awake) * (1.0 - (-2.2 * dt).exp());
        let k = self.awake;
        let breath = (time * 0.9).sin();
        s.turn(self.body, lerp(0.17, 0.0, k) + breath * 0.012, 0.0, 0.0);
        s[self.body].scale.y = 1.0 + breath * 0.012;
        let look = clamp((hero[0] - LAIR[0]).atan2(hero[1] - LAIR[1]) - PI / 4.0, -0.8, 0.8) * k;
        s.turn(self.head, lerp(0.16, -0.12, k), look, 0.0);
        // assoupi, il garde les yeux mi-clos
        s[self.eyes].scale.y = lerp(0.36, 1.0, k);
        for (arm, side) in self.arms.iter().zip(SIDES) {
            s.turn(*arm, lerp(-0.2, -0.45, k), 0.0, side * (0.06 + breath * 0.01));
        }
    }
}

// ------------------------------------------------------------------ tout le monde

struct Bird {
    node: NodeId,
    wings: [NodeId; 2],
    phase: f64,
}
pub struct Folk {
    roamers: Vec<Roamer>,
    villagers: Vec<Villager>,
    golem: Golem,
    birds: Vec<Bird>,
    r: Rng,
}
const GREEN: [&str; 3] = ["#3f9a4a", "#6fd05a", "#d8ff9a"];
const BLUE: [&str; 3] = ["#2f7fb8", "#58bdf0", "#c8f4ff"];
const PINK: [&str; 3] = ["#b8508a", "#f088b8", "#ffd8ea"];

impl Folk {
    pub fn new(k: &mut Kit) -> Self {
        let mut roamers = vec![];
        for (home, reach, size, tone, king) in [
            // la grande prairie, entre la rivière et la route
            ([8.4, -1.6], 1.5, 1.0, GREEN, false),
            ([11.8, -5.2], 1.6, 0.85, GREEN, false),
            ([6.6, -0.6], 1.3, 0.95, BLUE, false),
            ([12.6, -3.2], 1.4, 0.9, PINK, false),
            ([10.0, -3.2], 1.1, 1.9, GREEN, true),
            // l'ouest, et la chapelle en ruine
            ([-8.6, 14.8], 1.8, 1.0, BLUE, false),
            ([-11.4, 16.6], 1.6, 0.9, PINK, false),
            ([5.0, 25.2], 1.4, 0.9, PINK, false),
            ([7.8, 23.6], 1.5, 1.0, BLUE, false),
            ([1.4, 25.0], 1.2, 0.8, GREEN, false),
            // l'est
            ([23.8, -6.6], 1.6, 1.0, GREEN, false),
            ([22.8, 2.0], 1.4, 0.85, BLUE, false),
        ] {
            roamers.push(slime(k, home, reach, size, tone, king));
        }
        let Site { x, z, .. } = GOBLINS;
        for (home, reach, cloth) in [
            ([x + 2.4, z + 0.6], 1.2, "#a8443c"),
            ([x - 0.6, z + 1.8], 1.4, "#8a5c8c"),
            ([x + 0.8, z + 2.4], 1.3, "#a8443c"),
            ([x - 4.8, z + 5.2], 1.5, "#4f7f8c"),
            ([x + 3.6, z - 6.0], 1.0, "#8a5c8c"),
            ([9.0, -17.4], 1.4, "#4f7f8c"),
        ] {
            roamers.push(goblin(k, home, reach, cloth));
        }
        for (i, home) in [[-5.4, 4.0], [-6.6, 5.2], [-4.0, 5.0], [-6.0, 3.0], [-3.8, 3.6], [-7.0, 4.0]].into_iter().enumerate() {
            roamers.push(sheep(k, home, 1.1, if i > 3 { 0.68 } else { 1.0 }, i == 2));
        }
        let villagers = vec![
            villager(k, [16.9, 12.05], 0.1, ["#4f8f8c", "#f6e6c8", "#a8643f", "#e0b040"], Tool::None),
            villager(k, [23.0, 14.75], PI / 2.0, ["#a8564a", "#6e4c40", "#e8d8c8", "#46364a"], Tool::Hammer),
            villager(k, [-14.3, 3.9], -1.0, ["#6a8ac8", "#e8d3a8", "#e0b060", "#dba93c"], Tool::Fork),
            villager(k, [24.2, 20.7], 0.7, ["#4a5a9c", "#dfe4f2", "#7a4a36", "#a8b0c8"], Tool::Spear),
            villager(k, [1.6, 1.0], 0.9, ["#4a5a9c", "#dfe4f2", "#e8743a", "#a8b0c8"], Tool::Spear),
        ];
        let golem = Golem::new(k);
        // sur la plaine morte, ce sont des corbeaux
        let feather = if k.dead() { ["#15121c", "#1c1826", "#15121c"] } else { ["#fff6e8", "#ffffff", "#a8a0b8"] };
        let birds = (0..7)
            .map(|i| {
                let mut b = Builder::new();
                b.cuboid("flat", feather[0], [0.13, 0.11, 0.36], [0.0; 3], o());
                b.cuboid("flat", "#ffb04a", [0.05, 0.04, 0.12], [0.0, 0.0, 0.22], o());
                let node = b.build(k.look, k.scene, k.root, "oiseau");
                let wings = SIDES.map(|s| {
                    let mut b = Builder::new();
                    b.cuboid("flat", feather[1], [0.34, 0.03, 0.2], [s * 0.18, 0.0, 0.0], o());
                    b.cuboid("flat", feather[2], [0.2, 0.03, 0.14], [s * 0.42, 0.0, -0.03], o());
                    k.part(node, "aile", [s * 0.05, 0.03, 0.0], b)
                });
                Bird { node, wings, phase: i as f64 }
            })
            .collect();
        Self { roamers, villagers, golem, birds, r: Rng::new(90) }
    }
    /// Pendant l'intro, chacun attend que le sol soit là.
    pub fn show(&self, s: &mut Scene, on: bool) {
        for node in self.roamers.iter().map(|r| r.node).chain(self.birds.iter().map(|b| b.node)) {
            s[node].visible = on;
        }
    }
    pub fn update(&mut self, s: &mut Scene, ground: &Ground, hero: [f64; 2], time: f64, dt: f64) {
        let dt = dt.min(0.1);
        for p in &mut self.roamers {
            p.update(s, ground, &mut self.r, time, dt);
        }
        for v in &self.villagers {
            let t = time + v.phase;
            s.turn(v.head, (t * 0.8).sin() * 0.05, (t * 0.5).sin().powi(3) * 0.5, 0.0);
            if v.works {
                // il lève le marteau lentement, le rabat d'un coup
                let k = (t * 0.9).rem_euclid(1.0);
                let up = smooth(0.0, 0.6, k) - smooth(0.68, 0.8, k);
                s.turn(v.arm, -0.75 - up * 1.3, 0.0, 0.0);
            } else {
                s.turn(v.arm, -0.35 + (t * 1.3).sin() * 0.06, 0.0, 0.08);
            }
        }
        self.golem.update(s, hero, time, dt);
        for b in &self.birds {
            // un vol en V qui fait le tour de la vallée
            let row = (b.phase / 2.0).ceil();
            let side = if b.phase as i32 % 2 == 0 { 1.0 } else { -1.0 };
            let a = time * 0.11 - row * 0.05;
            let rad = 14.0 + side * row * 0.7;
            let (sin, cos) = a.sin_cos();
            s.at(b.node, cos * rad * 1.15, 6.6 + (time * 0.5 + b.phase).sin() * 0.25, sin * rad).turn(b.node, 0.0, -a, 0.0);
            let beat = (time * 7.0 + b.phase * 1.9).sin() * 0.55 * smooth(-0.5, 0.3, (time * 0.6 + b.phase * 0.3).sin()) + 0.12;
            s.turn(b.wings[1], 0.0, 0.0, beat).turn(b.wings[0], 0.0, 0.0, -beat);
        }
    }
}
