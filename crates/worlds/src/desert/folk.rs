//! Ceux qui vivent dans le désert : l'héroïne, les gens de la caravane, les bêtes, le scorpion et le ver.

use super::kit::{Kit, O, SIDES};
use super::layout::*;
use super::walk::floor;
use crate::garden::witch::{Figure, Pose, HIP, SHOULDER};
use crate::zone::{turn, Ground, Walker};
use pixel_engine::cel::shapes::{ink, o, size, Builder, Opts};
use pixel_engine::cel::sparks::{Burst, Shape, Sparks};
use pixel_engine::geometry::Geo;
use pixel_engine::glam::DVec3;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::{Stage, Tick};

const DUST: [&str; 3] = ["#e8bb7c", "#d9a266", "#f2cf96"];
fn puff() -> Burst<'static> {
    Burst { shape: Shape::Puff, colors: &DUST, out: 0.4, up: 0.3, life: 0.8, size: 0.13, grow: 0.12, power: 0.7, ..Default::default() }
}
fn away(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

// ------------------------------------------------------------------ héroïne

/// La sorcière du jardin, redessinée à l'encre pour ce monde. Ses gestes sont les mêmes.
fn witch(k: &mut Kit) -> Figure {
    const DRESS: &str = "#8a5cc8";
    const DRESS_L: &str = "#b48cf0";
    const HAT: &str = "#6a4bb0";
    const TRIM: &str = "#ffa03c";
    const HAIR: &str = "#e8743a";
    const SKIN: &str = "#ffd3ae";
    let root = k.group(k.root, "sorcière", O);
    let body = k.group(root, "corps", O);
    k.part(body, "robe", O, |b| {
        b.lathe("cloth", DRESS, &[[0.001, 0.25], [0.31, 0.25], [0.27, 0.42], [0.17, 0.66], [0.17, 0.78], [0.11, 0.88], [0.001, 0.9]], o());
        b.cyl("cloth", DRESS_L, [0.325, 0.315, 0.05], [0.0, 0.275, 0.0], ink(0.5));
        b.cyl("cloth", TRIM, [0.187, 0.182, 0.06], [0.0, 0.67, 0.0], ink(0.5));
        b.cuboid("gold", c::GOLD, [0.09, 0.09, 0.04], [0.0, 0.67, 0.18], ink(0.5));
    });
    let cloak = k.part(body, "cape", [0.0, 0.84, 0.0], |b| {
        b.lathe("cloth", "#40508c", &[[0.001, -0.54], [0.3, -0.56], [0.25, -0.3], [0.17, 0.0], [0.13, 0.07], [0.001, 0.08]], Opts { p: [0.0, 0.0, -0.08], ..o() });
        b.ball("gold", c::GOLD, 0.04, [0.0, 0.01, 0.15], ink(0.5));
    });
    let legs = SIDES.map(|s| {
        k.part(root, "jambe", [s * 0.09, HIP, 0.0], |b| {
            for i in 0..4 {
                b.cyl("cloth", if i % 2 == 1 { c::WHITE } else { TRIM }, [0.047, 0.047, 0.062], [0.0, -0.06 - i as f64 * 0.06, 0.0], ink(0.5));
            }
            b.cuboid("dark", "#4a3550", [0.12, 0.1, 0.22], [0.0, -0.29, 0.04], Opts { round: 0.45, ..o() });
        })
    });
    let arms = [1.0, -1.0].map(|s: f64| {
        k.part(body, "bras", [s * SHOULDER[0], SHOULDER[1], SHOULDER[2]], |b| {
            b.limb("cloth", DRESS, O, [0.0, -0.22, 0.0], [0.055, 0.08], o());
            b.ball("skin", SKIN, 0.058, [0.0, -0.31, 0.0], ink(0.6));
        })
    });
    let head = k.part(body, "tête", [0.0, 0.88, 0.0], |b| {
        b.ball("skin", SKIN, 0.2, [0.0, 0.17, 0.02], size([1.0, 0.95, 0.95]));
        b.ball("hair", HAIR, 0.22, [0.0, 0.2, -0.055], o());
        b.ball("hair", HAIR, 0.17, [0.0, 0.03, -0.12], size([1.15, 1.2, 0.7]));
        for s in SIDES {
            b.ball("hair", "#ff9a52", 0.085, [s * 0.085, 0.28, 0.14], Opts { s: [1.1, 0.6, 0.5], r: [-0.2, s * 0.35, -s * 0.35], ..ink(0.4) });
            for (i, r) in [0.062, 0.058, 0.05].into_iter().enumerate() {
                let i = i as f64;
                b.ball("hair", if i == 1.0 { "#ff9a52" } else { HAIR }, r, [s * (0.19 + i * 0.008), 0.08 - i * 0.085, 0.07 + i * 0.02], ink(0.6));
            }
            b.ball("gold", c::GOLD, 0.034, [s * 0.205, -0.13, 0.115], ink(0.4));
            b.ball("blush", "#ff9d94", 0.036, [s * 0.12, 0.1, 0.17], Opts { s: [1.0, 0.6, 0.4], ..ink(0.0) });
        }
        b.ball("skin", "#f0b08c", 0.028, [0.0, 0.135, 0.212], ink(0.0));
        b.lathe("cloth", HAT, &[[0.001, 0.0], [0.4, 0.0], [0.42, 0.03], [0.22, 0.05], [0.19, 0.16], [0.13, 0.3], [0.001, 0.32]], Opts { p: [0.0, 0.31, -0.03], r: [-0.12, 0.0, 0.0], seg: 28, ..o() });
        b.cyl("cloth", TRIM, [0.226, 0.205, 0.08], [0.0, 0.39, -0.035], Opts { r: [-0.12, 0.0, 0.0], ..ink(0.5) });
        b.cuboid("gold", c::GOLD, [0.1, 0.095, 0.04], [0.0, 0.4, 0.185], Opts { r: [-0.2, 0.0, 0.0], ..ink(0.5) });
    });
    let lids = k.part(head, "yeux", [0.0, 0.175, 0.205], |b| {
        for s in SIDES {
            b.ball("dark", c::DARK, 0.03, [s * 0.078, 0.0, -0.012], Opts { s: [1.0, 1.45, 0.6], ..ink(0.0) });
        }
    });
    let tip = k.part(head, "pointe", [0.0, 0.585, -0.06], |b| {
        b.tube("cloth", HAT, &[[0.0, -0.02, 0.0], [0.02, 0.13, -0.02], [0.1, 0.23, -0.05], [0.21, 0.25, -0.07]], [0.13, 0.025], o());
        b.ball("gold", c::GOLD, 0.045, [0.22, 0.24, -0.07], ink(0.5));
    });
    let broom = k.part(body, "balai", O, |b| {
        b.limb("wood", c::WOOD3, [0.0, 0.42, 0.0], [0.0, -0.4, 0.0], [0.028; 2], o());
        b.cyl("cloth", c::RED, [0.06, 0.05, 0.06], [0.0, -0.33, 0.0], ink(0.5));
        b.lathe("straw", c::GOLD2, &[[0.001, 0.0], [0.13, 0.0], [0.14, 0.05], [0.05, 0.22], [0.001, 0.22]], Opts { p: [0.0, -0.57, 0.0], s: [1.0, 1.0, 0.65], ..o() });
    });
    Figure { root, body, head, lids, tip, cloak, broom, legs, arms }
}

pub struct Hero {
    fig: Figure,
    marker: NodeId,
    pub walker: Walker,
}
impl Hero {
    pub fn new(k: &mut Kit) -> Self {
        let fig = witch(k);
        let marker = k.part(k.root, "repère", O, |b| {
            for i in 0..4 {
                let a = i as f64 * PI / 2.0;
                b.cuboid("glow", "#fff6c8", [0.24, 0.04, 0.08], [a.cos() * 0.32, 0.0, a.sin() * 0.32], Opts { r: [0.0, -a, 0.0], ..ink(0.5) });
            }
        });
        k.scene[marker].visible = false;
        Self { fig, marker, walker: Walker::new(START, floor(START[0], START[1]), -2.0) }
    }
    fn update(&mut self, stage: &mut Stage, ground: &Ground, t: &Tick, beat: bool) {
        self.walker.update(ground, t.dt);
        let s = &mut stage.scene;
        let w = &self.walker;
        let (node, p) = (self.fig.root, w.feet());
        s[node].visible = t.age > 2.6;
        s.at(node, p.x, p.y + 0.03, p.z).turn(node, 0.0, w.yaw, 0.0);
        s[node].scale = DVec3::splat(clamp((t.age - 2.6) / 0.5, 0.001, 1.0));
        self.fig.pose(s, &Pose { time: t.time, step: w.step, walk: w.walk, ..Default::default() });
        // le sable se soulève sous ses pas
        if let (true, Some(sparks)) = (beat && w.walk > 0.5, &mut stage.sparks) {
            sparks.emit(Burst { at: [p.x, p.y + 0.1 + t.bob, p.z], out: 0.25, size: 0.09, life: 0.55, ..puff() });
        }
        // le repère se referme là où l'on a cliqué
        let (at, q) = w.aim;
        s[self.marker].visible = q < 0.55;
        s.at(self.marker, at[0], floor(at[0], at[1]) + 0.1, at[1]).turn(self.marker, 0.0, q * 2.0, 0.0);
        s[self.marker].scale = DVec3::splat(1.35 - q * 1.6);
    }
}

// ------------------------------------------------------------------ gens

#[derive(Clone, Copy, PartialEq)]
enum Hat {
    Turban,
    Veil,
    Fez,
    Helmet,
}
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    None,
    Spear,
    Broom,
    Cup,
}
struct Person {
    head: NodeId,
    eyes: NodeId,
    arm: NodeId,
    tool: Tool,
    phase: f64,
    yaw: f64,
    at: [f64; 2],
}
/// Quelqu'un à sa place. La tenue : robe, écharpe, coiffe.
#[allow(clippy::too_many_arguments)]
fn person(k: &mut Kit, at: [f64; 2], yaw: f64, tall: f64, skin: &'static str, [robe, sash, cap]: [&'static str; 3], hat: Hat, tool: Tool) -> Person {
    let node = k.group(k.root, "habitant", O);
    k.stand(node, at);
    k.scene.turn(node, 0.0, yaw, 0.0);
    // assis, il s'enfonce dans ses jambes repliées
    let sat = tool == Tool::Cup;
    let up = if sat { -0.24 } else { 0.0 };
    k.part(node, "robe", [0.0, up, 0.0], |b| {
        let foot = if sat { 0.24 } else { 0.0 };
        b.lathe("cloth", robe, &[[0.001, foot], [0.29, foot], [0.27, foot + 0.2], [0.18, 0.62], [0.16, 0.76], [0.001, 0.84]], o());
        b.cyl("cloth", sash, [0.215, 0.205, 0.1], [0.0, 0.52, 0.0], ink(0.5));
        b.tube("cloth", sash, &[[-0.17, 0.72, 0.06], [0.0, 0.62, 0.2], [0.15, 0.48, 0.16]], [0.045; 2], ink(0.4));
        b.limb("cloth", robe, [-0.17, 0.72, 0.0], [-0.26, 0.48, 0.1], [0.07, 0.08], o());
        b.ball("skin", skin, 0.055, [-0.27, 0.42, 0.13], ink(0.6));
        if sat {
            b.ball("cloth", robe, 0.17, [0.2, 0.34, 0.2], size([1.5, 0.7, 1.0]));
            b.ball("cloth", robe, 0.17, [-0.2, 0.34, 0.2], size([1.5, 0.7, 1.0]));
        } else {
            for s in SIDES {
                b.ball("dark", c::WOOD2, 0.08, [s * 0.11, 0.04, 0.17], size([0.8, 0.6, 1.4]));
            }
        }
    });
    let head = k.part(node, "tête", [0.0, 0.8 + up, 0.0], |b| {
        b.ball("skin", skin, 0.215, [0.0, 0.16, 0.0], o());
        b.ball("skin", skin, 0.04, [0.0, 0.14, 0.215], ink(0.4));
        match hat {
            Hat::Turban => {
                b.ball("cloth", cap, 0.23, [0.0, 0.3, -0.02], size([1.08, 0.66, 1.05]));
                b.add(&Geo::torus(0.18, 0.07, 10, 24, PI * 2.0), "cloth", cap, Opts { r: [PI / 2.0 - 0.2, 0.0, 0.0], ..Opts { p: [0.0, 0.27, 0.0], ..ink(0.6) } });
                b.ball("gem", c::MAGIC, 0.045, [0.0, 0.32, 0.23], ink(0.5));
                b.ball("hair", c::DARK, 0.12, [0.0, 0.03, 0.12], Opts { s: [1.2, 0.6, 0.7], ..ink(0.5) });
            }
            Hat::Veil => {
                b.ball("cloth", cap, 0.25, [0.0, 0.19, -0.06], size([1.0, 1.0, 0.95]));
                b.lathe("cloth", cap, &[[0.001, -0.14], [0.25, -0.16], [0.21, 0.1], [0.001, 0.2]], Opts { p: [0.0, 0.0, -0.07], ..o() });
                b.cyl("gold", c::GOLD, [0.225, 0.225, 0.035], [0.0, 0.3, -0.01], ink(0.4));
            }
            Hat::Fez => {
                b.ball("hair", "#4a3040", 0.222, [0.0, 0.19, -0.04], o());
                b.cyl("cloth", cap, [0.17, 0.13, 0.2], [0.0, 0.43, -0.03], o());
                b.limb("gold", c::GOLD, [0.0, 0.53, -0.03], [0.15, 0.4, 0.02], [0.015, 0.025], ink(0.4));
            }
            Hat::Helmet => {
                b.lathe("iron", cap, &[[0.001, 0.0], [0.235, 0.0], [0.24, 0.05], [0.18, 0.18], [0.05, 0.3], [0.001, 0.38]], Opts { p: [0.0, 0.23, 0.0], ..o() });
                b.lathe("cloth", c::WHITE, &[[0.001, -0.1], [0.24, -0.1], [0.23, 0.12], [0.001, 0.14]], Opts { p: [0.0, 0.02, -0.07], ..o() });
                b.ball("cloth", c::RED, 0.06, [0.0, 0.62, 0.0], size([0.8, 1.4, 0.8]));
            }
        }
    });
    let eyes = k.part(head, "yeux", [0.0, 0.18, 0.2], |b| {
        for s in SIDES {
            b.ball("dark", c::DARK, 0.03, [s * 0.08, 0.0, 0.0], Opts { s: [1.0, 1.45, 0.6], ..ink(0.0) });
        }
    });
    let arm = k.part(node, "bras", [0.17, 0.72 + up, 0.0], |b| {
        b.limb("cloth", robe, O, [0.05, -0.26, 0.0], [0.065, 0.08], o());
        b.ball("skin", skin, 0.055, [0.055, -0.33, 0.0], ink(0.6));
        match tool {
            Tool::Broom => {
                b.limb("wood", c::WOOD3, [0.05, -0.02, -0.12], [0.05, -0.66, 0.24], [0.025; 2], o());
                b.ball("straw", c::GOLD2, 0.12, [0.05, -0.7, 0.27], size([0.8, 1.0, 0.8]));
            }
            Tool::Cup => {
                b.cyl("clay", c::TEAL, [0.045, 0.065, 0.09], [0.055, -0.37, 0.05], ink(0.6));
            }
            Tool::Spear | Tool::None => {}
        }
    });
    if tool == Tool::Spear {
        // la lance reste droite, près de lui
        k.part(node, "lance", [0.34, 0.0, 0.16], |b| {
            b.limb("wood", c::WOOD, O, [0.0, 1.75, 0.0], [0.032; 2], o());
            b.add(&Geo::cone(0.08, 0.32, 8), "iron", "#dfe6f2", Opts { p: [0.0, 1.9, 0.0], ..o() });
            b.ball("cloth", c::RED, 0.07, [0.0, 1.7, 0.0], size([1.0, 0.7, 1.0]));
        });
    }
    k.scene[node].scale = DVec3::splat(tall);
    k.round(at[0], at[1], 0.26);
    Person { head, eyes, arm, tool, phase: at[0] * 1.7 + at[1], yaw, at }
}
impl Person {
    fn update(&self, s: &mut Scene, hero: [f64; 2], time: f64) {
        let t = time + self.phase;
        // on suit des yeux qui passe tout près
        let to = turn(0.0, (hero[0] - self.at[0]).atan2(hero[1] - self.at[1]) - self.yaw, 1.0);
        let near = smooth(4.0, 2.4, away(hero, self.at)) * if to.abs() < 1.7 { 1.0 } else { 0.0 };
        s.turn(self.head, (t * 0.8).sin() * 0.05, lerp((t * 0.5).sin().powi(3) * 0.5, clamp(to, -1.0, 1.0), near), 0.0);
        s[self.eyes].scale.y = if (t + 0.6).rem_euclid(3.4) < 0.13 { 0.15 } else { 1.0 };
        match self.tool {
            Tool::Spear => s.turn(self.arm, -0.75, 0.0, 0.35),
            Tool::Broom => s.turn(self.arm, -0.5 + (t * 3.2).sin() * 0.25, 0.0, 0.1),
            Tool::Cup => s.turn(self.arm, -0.9 - smooth(0.75, 1.0, (t * 0.6).sin()) * 1.0, 0.0, -0.25),
            // il salue qui s'approche
            Tool::None => s.turn(self.arm, lerp(-0.25 + (t * 1.3).sin() * 0.08, 0.0, near), 0.0, lerp(0.12, 2.5 + (t * 7.0).sin() * 0.3, near)),
        };
    }
}

// ------------------------------------------------------------------ promeneurs

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Camel,
    Scarab,
    Scorpion,
    Bandit,
    Fennec,
}
/// Une bête, ou un pillard, qui flâne autour d'un point.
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
    /// Pattes, puis tête, bras ou boule, selon la bête.
    parts: Vec<NodeId>,
}
impl Roamer {
    fn new(k: &mut Kit, kind: Kind, home: [f64; 2], reach: f64, size: f64, node: NodeId, parts: Vec<NodeId>) -> Self {
        let r = &mut k.r;
        let (a, q) = (r.next() * PI * 2.0, r.next().sqrt() * reach * 0.6);
        let at = [home[0] + a.cos() * q, home[1] + a.sin() * q];
        Self { node, kind, home, reach, at, to: at, yaw: r.next() * 6.0, wait: r.next() * 2.0, phase: r.next() * 6.0, size, parts }
    }
    fn update(&mut self, s: &mut Scene, ground: &Ground, r: &mut Rng, hero: [f64; 2], time: f64, dt: f64) {
        let (dx, dz) = (self.to[0] - self.at[0], self.to[1] - self.at[1]);
        let d = dx.hypot(dz);
        // le fennec détale quand on approche
        let shy = self.kind == Kind::Fennec && away(hero, self.at) < 2.6;
        let (pace, rest) = match self.kind {
            Kind::Camel => (0.5, 6.0),
            Kind::Scarab => (0.55, 1.6),
            Kind::Scorpion => (1.0, 3.0),
            Kind::Bandit => (0.85, 4.5),
            Kind::Fennec => (if shy { 3.6 } else { 1.7 }, if shy { 0.0 } else { 4.0 }),
        };
        let mut moving = 0.0;
        if d < 0.06 {
            self.wait -= dt;
            if self.wait < 0.0 || shy {
                self.wait = 0.6 + r.next() * rest;
                let (a, q) = (r.next() * PI * 2.0, r.next().sqrt() * self.reach);
                let to = [self.home[0] + a.cos() * q, self.home[1] + a.sin() * q];
                if ground.clear(self.at, to) {
                    self.to = to;
                }
            }
        } else {
            self.yaw = turn(self.yaw, dx.atan2(dz), 1.0 - (-7.0 * dt).exp());
            moving = 1.0;
            let k = (pace * dt / d).min(1.0);
            self.at = [self.at[0] + dx * k, self.at[1] + dz * k];
        }
        let [x, z] = self.at;
        let t = time + self.phase;
        let hop = if self.kind == Kind::Fennec { (t * 11.0).sin().abs() * 0.12 * moving } else { 0.0 };
        s.at(self.node, x, floor(x, z) + hop * self.size, z).turn(self.node, 0.0, self.yaw, 0.0);
        s[self.node].scale = DVec3::splat(self.size);
        let stride = |k: f64| (t * k).sin() * moving;
        let p = &self.parts;
        match self.kind {
            Kind::Camel => {
                for (i, leg) in p[..4].iter().enumerate() {
                    s.turn(*leg, stride(4.4) * [1.0, -1.0, -1.0, 1.0][i] * 0.32, 0.0, 0.0);
                }
                s.turn(p[4], (t * 0.7).sin() * 0.06 + stride(8.8) * 0.03, (t * 0.4).sin().powi(3) * 0.4, 0.0);
            }
            Kind::Fennec => {
                for (i, leg) in p[..4].iter().enumerate() {
                    s.turn(*leg, stride(11.0) * [1.0, 1.0, -1.0, -1.0][i] * 0.7, 0.0, 0.0);
                }
                s.turn(p[4], 0.0, (t * 0.9).sin().powi(3) * 0.6 * (1.0 - moving), 0.0);
                s.turn(p[5], 0.25 + stride(11.0) * 0.2, (t * 2.4).sin() * 0.3, 0.0);
            }
            Kind::Scarab => {
                // il roule sa boule devant lui
                for (i, leg) in p[..2].iter().enumerate() {
                    s.turn(*leg, 0.0, stride(13.0) * SIDES[i] * 0.22, 0.0);
                }
                if let Some(&ball) = p.get(2) {
                    s.turn(ball, if moving > 0.0 { t * 1.6 } else { s[ball].rotation.to_euler(pixel_engine::glam::EulerRot::XYZ).0 }, 0.0, 0.0);
                }
            }
            Kind::Scorpion => {
                for (i, leg) in p[..2].iter().enumerate() {
                    s.turn(*leg, 0.0, stride(15.0) * SIDES[i] * 0.2, 0.0);
                }
                s.turn(p[2], (t * 1.7).sin() * 0.12, (t * 1.1).sin() * 0.15, 0.0);
                for (i, claw) in p[3..5].iter().enumerate() {
                    s.turn(*claw, 0.0, SIDES[i] * (0.1 + (t * 2.0).sin() * 0.14), 0.0);
                }
            }
            Kind::Bandit => {
                for (i, leg) in p[..2].iter().enumerate() {
                    s.turn(*leg, stride(8.0) * SIDES[i] * 0.6, 0.0, 0.0);
                }
                s.turn(p[2], stride(8.0) * 0.3 - 0.5 + (t * 1.6).sin() * 0.06, 0.0, 0.15);
                s.turn(p[3], (t * 1.1).sin() * 0.05, (t * 0.6).sin().powi(3) * 0.7, 0.0);
            }
        }
    }
}

fn camel(k: &mut Kit, home: [f64; 2], reach: f64, size: f64, pack: Option<[&'static str; 2]>) -> Roamer {
    let (fur, dark) = ("#dda768", "#b98350");
    let node = k.group(k.root, "dromadaire", O);
    k.part(node, "corps", O, |b| {
        b.ball("fur", fur, 0.42, [0.0, 1.12, 0.0], self::size([0.82, 0.8, 1.55]));
        b.ball("fur", dark, 0.32, [0.0, 1.5, -0.05], self::size([0.8, 0.95, 0.95]));
        b.tube("fur", dark, &[[0.0, 1.2, -0.62], [0.0, 1.0, -0.74], [0.0, 0.72, -0.72]], [0.045, 0.03], o());
        b.ball("fur", dark, 0.06, [0.0, 0.68, -0.72], o());
        if let Some([a, c2]) = pack {
            b.ball("cloth", a, 0.36, [0.0, 1.5, -0.04], Opts { s: [1.0, 0.9, 1.1], ..o() });
            b.ball("cloth", c2, 0.35, [0.0, 1.45, -0.04], Opts { s: [1.08, 0.75, 0.8], ..ink(0.4) });
            for s in SIDES {
                b.cuboid("cloth", a, [0.16, 0.42, 0.52], [s * 0.4, 1.16, -0.04], Opts { round: 0.7, ..o() });
                b.cuboid("cloth", c::GOLD, [0.18, 0.08, 0.54], [s * 0.4, 1.2, -0.04], ink(0.4));
            }
            b.limb("cloth", c::RED, [-0.34, 1.86, -0.04], [0.34, 1.86, -0.04], [0.12; 2], o());
        }
    });
    let mut parts: Vec<_> = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
        .map(|[x, z]| {
            k.part(node, "patte", [x * 0.2, 0.98, z * 0.42], |b| {
                b.limb("fur", fur, O, [0.0, -0.45, 0.0], [0.12, 0.075], o());
                b.limb("fur", dark, [0.0, -0.45, 0.0], [0.0, -0.9, 0.0], [0.08, 0.055], o());
                b.ball("fur", dark, 0.1, [0.0, -0.93, 0.03], self::size([1.0, 0.55, 1.25]));
            })
        })
        .into();
    parts.push(k.part(node, "cou", [0.0, 1.16, 0.56], |b| {
        b.tube("fur", fur, &[[0.0, 0.0, -0.06], [0.0, -0.08, 0.3], [0.0, 0.25, 0.5], [0.0, 0.66, 0.5]], [0.19, 0.115], o());
        b.ball("fur", fur, 0.17, [0.0, 0.76, 0.56], self::size([0.9, 0.9, 1.15]));
        b.ball("fur", "#f0cc98", 0.125, [0.0, 0.69, 0.75], self::size([0.95, 0.8, 1.15]));
        for s in SIDES {
            b.ball("fur", dark, 0.06, [s * 0.14, 0.9, 0.46], self::size([0.7, 1.3, 0.6]));
            b.ball("dark", c::DARK, 0.03, [s * 0.128, 0.79, 0.68], ink(0.0));
        }
        b.add(&Geo::torus(0.15, 0.03, 8, 22, PI * 2.0), "cloth", c::RED, Opts { p: [0.0, 0.42, 0.52], r: [PI / 2.0, 0.0, 0.0], ..ink(0.5) });
        b.ball("gold", c::GOLD, 0.06, [0.0, 0.34, 0.67], ink(0.5));
    }));
    Roamer::new(k, Kind::Camel, home, reach, size, node, parts)
}

fn fennec(k: &mut Kit, home: [f64; 2], reach: f64) -> Roamer {
    let (fur, pale) = ("#f2c078", "#fff0d8");
    let node = k.group(k.root, "fennec", O);
    k.part(node, "corps", O, |b| {
        b.ball("fur", fur, 0.17, [0.0, 0.3, 0.0], size([0.85, 0.85, 1.45]));
        b.ball("fur", pale, 0.12, [0.0, 0.27, 0.15], Opts { s: [0.9, 0.9, 0.9], ..ink(0.0) });
    });
    let mut parts: Vec<_> = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
        .map(|[x, z]| k.part(node, "patte", [x * 0.08, 0.22, z * 0.15], |b| {
            b.limb("fur", "#d99a58", O, [0.0, -0.18, 0.0], [0.045, 0.035], o());
        }))
        .into();
    parts.push(k.part(node, "tête", [0.0, 0.44, 0.2], |b| {
        b.ball("fur", fur, 0.15, [0.0, 0.05, 0.04], size([1.05, 0.9, 0.95]));
        b.add(&Geo::cone(0.075, 0.18, 10), "fur", pale, Opts { p: [0.0, 0.01, 0.2], r: [PI / 2.0, 0.0, 0.0], ..o() });
        b.ball("dark", c::DARK, 0.028, [0.0, 0.02, 0.29], ink(0.0));
        for s in SIDES {
            b.add(&Geo::cone(0.085, 0.32, 10), "fur", fur, Opts { p: [s * 0.13, 0.27, 0.0], r: [0.0, 0.0, -s * 0.42], s: [1.0, 1.0, 0.5], ..o() });
            b.add(&Geo::cone(0.05, 0.22, 8), "fur", "#ffb8a0", Opts { p: [s * 0.13, 0.25, 0.035], r: [0.0, 0.0, -s * 0.42], s: [1.0, 1.0, 0.4], ..ink(0.0) });
            b.ball("dark", c::DARK, 0.025, [s * 0.07, 0.08, 0.17], ink(0.0));
        }
    }));
    parts.push(k.part(node, "queue", [0.0, 0.32, -0.22], |b| {
        b.ball("fur", fur, 0.1, [0.0, 0.02, -0.15], size([0.9, 0.9, 1.9]));
        b.ball("fur", "#8d5a48", 0.065, [0.0, 0.03, -0.34], o());
    }));
    Roamer::new(k, Kind::Fennec, home, reach, 1.05, node, parts)
}

/// Pattes d'un côté, en éventail.
fn legs(b: &mut Builder, s: f64, n: usize, [reach, up, thick]: [f64; 3], long: f64, tone: &str) {
    for i in 0..n {
        let q = (i as f64 / (n - 1) as f64 - 0.5) * long;
        b.tube("shell", tone, &[[0.0, 0.0, q], [s * reach * 0.5, up, q * 1.35], [s * reach, -up * 0.4, q * 1.7]], [thick, thick * 0.45], o());
    }
}
fn scarab(k: &mut Kit, home: [f64; 2], reach: f64, size: f64, [shell, light]: [&'static str; 2], ball: bool) -> Roamer {
    let node = k.group(k.root, "scarabée", O);
    k.part(node, "corps", O, |b| {
        b.ball("shell", shell, 0.3, [0.0, 0.26, -0.04], self::size([1.0, 0.72, 1.2]));
        b.ball("shell", light, 0.1, [-0.1, 0.42, -0.05], Opts { s: [0.7, 0.4, 1.5], ..ink(0.0) });
        b.ball("shell", shell, 0.19, [0.0, 0.25, 0.32], self::size([1.15, 0.75, 0.8]));
        b.limb("dark", c::DARK, [0.0, 0.44, 0.18], [0.0, 0.4, -0.32], [0.014; 2], ink(0.0));
        for s in SIDES {
            b.ball("glow", "#fff3a8", 0.045, [s * 0.11, 0.32, 0.43], ink(0.5));
            b.tube("shell", c::GOLD2, &[[s * 0.07, 0.24, 0.45], [s * 0.15, 0.27, 0.58], [s * 0.05, 0.3, 0.66]], [0.035, 0.015], o());
        }
    });
    let mut parts: Vec<_> = SIDES.map(|s| k.part(node, "pattes", [s * 0.2, 0.2, 0.0], |b| legs(b, s, 3, [0.36, 0.12, 0.035], 0.4, c::DARK))).into();
    if ball {
        parts.push(k.part(node, "boule", [0.0, 0.36, 0.98], |b| {
            b.rock("sand", "#c98f58", 0.36, O, o());
            b.rock("sand", "#e0ad70", 0.15, [0.2, 0.2, 0.05], ink(0.4));
            b.rock("sand", "#a87448", 0.13, [-0.18, -0.2, 0.1], ink(0.4));
        }));
    }
    Roamer::new(k, Kind::Scarab, home, reach, size, node, parts)
}
fn small_scorpion(k: &mut Kit, home: [f64; 2], reach: f64, size: f64, [shell, light]: [&'static str; 2]) -> Roamer {
    let node = k.group(k.root, "scorpion", O);
    k.part(node, "corps", O, |b| {
        b.ball("shell", shell, 0.24, [0.0, 0.22, 0.0], self::size([1.0, 0.6, 1.4]));
        for i in 0..3 {
            b.cyl("shell", light, [0.2, 0.2, 0.04], [0.0, 0.25, -0.14 + i as f64 * 0.13], Opts { r: [PI / 2.0, 0.0, 0.0], s: [1.0, 1.0, 0.66], ..ink(0.0) });
        }
        for s in SIDES {
            b.ball("glow", "#fff3a8", 0.035, [s * 0.07, 0.32, 0.27], ink(0.5));
        }
    });
    let mut parts: Vec<_> = SIDES.map(|s| k.part(node, "pattes", [s * 0.15, 0.18, 0.0], |b| legs(b, s, 4, [0.36, 0.15, 0.032], 0.4, shell))).into();
    parts.push(k.part(node, "queue", [0.0, 0.24, -0.3], |b| {
        for (i, [y, z]) in [[0.02, -0.08], [0.16, -0.22], [0.34, -0.26], [0.51, -0.18], [0.61, -0.03]].into_iter().enumerate() {
            b.ball("shell", if i % 2 == 0 { shell } else { light }, 0.105 - i as f64 * 0.008, [0.0, y, z], o());
        }
        b.add(&Geo::cone(0.055, 0.2, 9), "bone", c::GOLD, Opts { p: [0.0, 0.58, 0.13], r: [2.0, 0.0, 0.0], ..o() });
    }));
    parts.extend(SIDES.map(|s| {
        k.part(node, "pince", [s * 0.15, 0.2, 0.24], |b| {
            b.tube("shell", shell, &[O, [s * 0.2, 0.05, 0.1], [s * 0.19, 0.06, 0.26]], [0.05, 0.045], o());
            b.ball("shell", light, 0.1, [s * 0.18, 0.07, 0.34], self::size([0.85, 0.7, 1.2]));
            for q in SIDES {
                b.add(&Geo::cone(0.04, 0.17, 8), "shell", light, Opts { p: [s * 0.18 + q * 0.055, 0.07, 0.47], r: [PI / 2.0, 0.0, 0.0], ..o() });
            }
        })
    }));
    Roamer::new(k, Kind::Scorpion, home, reach, size, node, parts)
}
fn bandit(k: &mut Kit, home: [f64; 2], reach: f64, [cloth, scarf]: [&'static str; 2]) -> Roamer {
    let node = k.group(k.root, "pillard", O);
    k.part(node, "corps", O, |b| {
        b.lathe("cloth", cloth, &[[0.001, 0.26], [0.26, 0.26], [0.23, 0.45], [0.17, 0.72], [0.001, 0.82]], o());
        b.cyl("cloth", c::WOOD2, [0.215, 0.205, 0.08], [0.0, 0.5, 0.0], ink(0.5));
        b.limb("wood", c::WOOD2, [-0.15, 0.66, 0.1], [0.16, 0.42, 0.16], [0.03; 2], ink(0.4));
        b.limb("cloth", cloth, [-0.17, 0.7, 0.0], [-0.27, 0.46, 0.08], [0.065, 0.07], o());
        b.ball("skin", c::SKIN, 0.055, [-0.28, 0.41, 0.11], ink(0.6));
    });
    let mut parts: Vec<_> = SIDES
        .map(|s| {
            k.part(node, "jambe", [s * 0.1, 0.3, 0.0], |b| {
                b.limb("cloth", "#5a4a5e", O, [0.0, -0.2, 0.0], [0.085, 0.06], o());
                b.ball("dark", c::WOOD2, 0.08, [0.0, -0.26, 0.05], size([0.85, 0.6, 1.4]));
            })
        })
        .into();
    parts.push(k.part(node, "bras", [0.17, 0.7, 0.0], |b| {
        b.limb("cloth", cloth, O, [0.05, -0.26, 0.0], [0.065, 0.07], o());
        b.ball("skin", c::SKIN, 0.055, [0.055, -0.32, 0.0], ink(0.6));
        // le cimeterre
        b.tube("iron", "#dfe6f2", &[[0.055, -0.32, 0.08], [0.055, -0.3, 0.34], [0.055, -0.14, 0.6]], [0.045, 0.03], o());
        b.cuboid("gold", c::GOLD, [0.06, 0.18, 0.05], [0.055, -0.32, 0.08], ink(0.5));
    }));
    parts.push(k.part(node, "tête", [0.0, 0.78, 0.0], |b| {
        b.ball("skin", c::SKIN, 0.2, [0.0, 0.16, 0.0], o());
        b.ball("cloth", scarf, 0.225, [0.0, 0.22, -0.03], size([1.0, 0.85, 1.0]));
        b.ball("cloth", scarf, 0.2, [0.0, 0.05, 0.03], size([1.06, 0.62, 1.06]));
        b.cuboid("skin", c::SKIN, [0.3, 0.1, 0.08], [0.0, 0.17, 0.175], Opts { round: 0.5, ..ink(0.4) });
        b.tube("cloth", scarf, &[[0.05, 0.24, -0.22], [0.12, 0.12, -0.36], [0.2, 0.02, -0.4]], [0.05, 0.02], o());
        for s in SIDES {
            b.ball("dark", c::DARK, 0.026, [s * 0.07, 0.17, 0.215], ink(0.0));
        }
    }));
    Roamer::new(k, Kind::Bandit, home, reach, 1.0, node, parts)
}

// ------------------------------------------------------------------ la reine de l'arène

/// Un scorpion géant, endormi sur le soleil d'or. Il se dresse quand on approche.
struct Queen {
    node: NodeId,
    body: NodeId,
    legs: [NodeId; 2],
    claws: [NodeId; 2],
    /// Pinces du haut, qui s'ouvrent.
    jaws: [NodeId; 2],
    tail: Vec<NodeId>,
    eyes: NodeId,
    awake: f64,
    yaw: f64,
    roared: bool,
}
const LAIR: [f64; 2] = [ARENA.x - 0.5, ARENA.z - 0.5];
impl Queen {
    fn new(k: &mut Kit) -> Self {
        let (shell, dark, light) = ("#7d4a9e", "#573072", "#b27ad0");
        let node = k.group(k.root, "scorpion géant", O);
        k.stand(node, LAIR);
        let body = k.part(node, "corps", [0.0, 0.85, 0.0], |b| {
            b.ball("shell", shell, 0.95, [0.0, 0.0, 0.25], size([1.05, 0.56, 1.1]));
            for i in 0..4 {
                let q = i as f64;
                b.ball("shell", if i % 2 == 0 { dark } else { shell }, 0.92 - q * 0.1, [0.0, 0.04 + q * 0.02, -0.35 - q * 0.42], size([1.0, 0.58, 0.55]));
                b.add(&Geo::cone(0.12, 0.36, 10), "gold", c::GOLD, Opts { p: [0.0, 0.62 - q * 0.05, -0.35 - q * 0.42], r: [-0.35, 0.0, 0.0], ..o() });
            }
            // la carapace de tête, ses motifs d'or et ses mandibules
            b.ball("shell", light, 0.5, [0.0, 0.32, 0.55], Opts { s: [1.15, 0.45, 1.0], ..o() });
            b.ball("gem", "#ff5a7a", 0.17, [0.0, 0.52, 0.72], Opts { shine: Some(0.8), s: [1.0, 0.8, 1.0], ..o() });
            for s in SIDES {
                b.tube("gold", c::GOLD, &[[s * 0.2, 0.52, 0.72], [s * 0.5, 0.45, 0.5], [s * 0.72, 0.32, 0.1]], [0.05, 0.025], ink(0.4));
                b.tube("bone", c::BONE, &[[s * 0.22, -0.16, 1.18], [s * 0.36, -0.22, 1.42], [s * 0.1, -0.26, 1.56]], [0.11, 0.03], o());
            }
        });
        let eyes = k.part(body, "yeux", [0.0, 0.16, 1.15], |b| {
            for s in SIDES {
                for (x, y, r) in [(0.24, 0.02, 0.13), (0.45, 0.1, 0.09), (0.6, 0.12, 0.065)] {
                    b.ball("glow", "#fff08a", r, [s * x, y, -(x - 0.2) * 0.45], ink(0.6));
                }
                b.ball("dark", c::DARK, 0.055, [s * 0.24, 0.02, 0.11], ink(0.0));
            }
        });
        let legs = SIDES.map(|s| k.part(body, "pattes", [s * 0.72, -0.08, -0.1], |b| {
            for i in 0..4 {
                let q = 0.62 - i as f64 * 0.44;
                b.tube("shell", dark, &[[0.0, 0.0, q], [s * 0.6, 0.55, q * 1.5], [s * 1.05, 0.2, q * 2.0]], [0.16, 0.12], o());
                b.tube("shell", shell, &[[s * 1.05, 0.2, q * 2.0], [s * 1.3, -0.3, q * 2.2], [s * 1.4, -0.76, q * 2.35]], [0.12, 0.04], o());
                b.ball("gold", c::GOLD2, 0.13, [s * 1.05, 0.2, q * 2.0], o());
            }
        }));
        let claws = SIDES.map(|s| k.part(body, "bras", [s * 0.72, 0.0, 0.85], |b| {
            b.tube("shell", dark, &[O, [s * 0.55, 0.12, 0.25], [s * 0.75, 0.1, 0.75]], [0.2, 0.17], o());
            b.ball("gold", c::GOLD2, 0.2, [s * 0.75, 0.1, 0.78], o());
            b.ball("shell", shell, 0.5, [s * 0.68, 0.12, 1.25], size([0.8, 0.66, 1.15]));
            b.ball("shell", light, 0.24, [s * 0.76, 0.38, 1.2], Opts { s: [0.8, 0.3, 1.4], ..ink(0.0) });
            // la pince fixe
            b.tube("shell", shell, &[[s * 0.9, 0.1, 1.55], [s * 1.0, 0.1, 1.95], [s * 0.76, 0.1, 2.35]], [0.21, 0.05], o());
        }));
        let jaws = [0, 1].map(|i| {
            let s = SIDES[i];
            k.part(claws[i], "pince", [s * 0.48, 0.12, 1.55], |b| {
                b.tube("shell", light, &[O, [-s * 0.08, 0.02, 0.4], [s * 0.16, 0.0, 0.78]], [0.18, 0.045], o());
            })
        });
        // la queue : chaque anneau porte le suivant
        let mut tail = vec![];
        let mut on = body;
        for i in 0..7 {
            let q = i as f64;
            let r = 0.42 - q * 0.03;
            let at = if i == 0 { [0.0, 0.14, -1.75] } else { [0.0, 0.0, -0.58 + q * 0.02] };
            on = k.part(on, "queue", at, |b| {
                b.ball("shell", if i % 2 == 0 { shell } else { dark }, r, [0.0, 0.0, -0.26], size([0.95, 0.9, 1.0]));
                b.add(&Geo::torus(r * 0.8, 0.06, 8, 22, PI * 2.0), "gold", c::GOLD2, Opts { p: [0.0, 0.0, -0.52], ..ink(0.5) });
                if i == 6 {
                    b.ball("shell", "#ff7a8a", 0.4, [0.0, 0.0, -0.75], size([0.9, 0.9, 1.05]));
                    b.tube("bone", c::BONE, &[[0.0, 0.0, -1.05], [0.0, 0.1, -1.4], [0.0, 0.38, -1.62]], [0.16, 0.025], o());
                    b.halo("#ff6a8a", 1.8, [0.0, 0.0, -0.8]);
                }
            });
            tail.push(on);
        }
        k.round(LAIR[0], LAIR[1], 1.5);
        k.lamp("#c86aff", 0.6, 4.2, [LAIR[0], 1.6, LAIR[1]]);
        Self { node, body, legs, claws, jaws, tail, eyes, awake: 0.0, yaw: PI / 4.0, roared: false }
    }
    fn update(&mut self, s: &mut Scene, sparks: &mut Sparks, hero: [f64; 2], t: &Tick) {
        let (time, dt) = (t.time, t.dt.min(0.1));
        let d = away(hero, LAIR);
        let near = d < 7.4;
        self.awake += (if near { 1.0 } else { 0.0 } - self.awake) * (1.0 - (-2.6 * dt).exp());
        let k = self.awake;
        let want = if near { (hero[0] - LAIR[0]).atan2(hero[1] - LAIR[1]) } else { PI / 4.0 };
        let was = self.yaw;
        self.yaw = turn(self.yaw, want, 1.0 - (-1.8 * dt).exp());
        let spin = clamp((self.yaw - was) / dt.max(1e-4), -1.0, 1.0);
        let y = floor(LAIR[0], LAIR[1]);
        // au réveil, l'arène tremble et la poussière vole
        if near && !self.roared && t.age > 3.0 {
            self.roared = true;
            let at = [LAIR[0], y + 0.3 + t.bob, LAIR[1]];
            sparks.emit(Burst { at, n: 46, ring: 1.6, out: 2.6, up: 0.9, life: 1.5, size: 0.24, grow: 0.2, ..puff() });
            sparks.emit(Burst { at: [at[0], at[1] + 1.2, at[2]], n: 22, colors: &[c::GOLD, "#ff8aa8", "#d9a0ff"], out: 3.4, up: 2.4, fall: 3.0, life: 1.3, size: 0.17, ..Default::default() });
            sparks.ping([at[0], at[1] + 0.8, at[2]], "#ffd9a0", 4.0, 0.7);
        } else if d > 11.0 {
            self.roared = false;
        }
        let breath = (time * lerp(1.0, 2.4, k)).sin();
        let shake = smooth(0.02, 0.35, k) * (1.0 - smooth(0.55, 0.95, k)) * (time * 46.0).sin() * 0.035;
        s.turn(self.node, 0.0, self.yaw + shake, 0.0);
        s.at(self.body, 0.0, lerp(0.56, 0.98, k) + breath * 0.025, 0.0).turn(self.body, lerp(0.04, -0.13, k), 0.0, 0.0);
        s[self.eyes].scale.y = lerp(0.14, 1.0, smooth(0.1, 0.5, k)) * if k > 0.6 && time.rem_euclid(4.3) < 0.14 { 0.2 } else { 1.0 };
        for (i, side) in SIDES.into_iter().enumerate() {
            s.turn(self.legs[i], 0.0, (time * 9.0).sin() * 0.09 * spin * side, side * lerp(0.2, -0.04, k));
            // endormi, il replie les pinces devant lui
            let wave = (time * 1.9 + i as f64 * 2.0).sin();
            s.turn(self.claws[i], lerp(0.12, -0.45 + wave * 0.1, k), side * lerp(-0.35, 0.22 + wave * 0.06, k), 0.0);
            let snap = smooth(0.4, 0.9, (time * 2.3 + i as f64 * 2.0).sin());
            s.turn(self.jaws[i], 0.0, -side * lerp(0.05, 0.15 + 0.5 * snap, k), 0.0);
        }
        for (i, ring) in self.tail.iter().enumerate() {
            let q = i as f64;
            // lovée sur le côté, puis dressée au-dessus de la tête
            let sway = (time * 1.7 - q * 0.45).sin();
            let (low, high) = (0.06, if i == 0 { 0.72 } else { 0.47 });
            s.turn(*ring, lerp(low, high, k) + sway * 0.035 * k, lerp(0.52 + breath * 0.01, sway * 0.09, k), 0.0);
        }
    }
}

// ------------------------------------------------------------------ le ver des sables

const RINGS: usize = 20;
/// Durée du bond, en secondes.
const LEAP: f64 = 7.6;
/// Il jaillit d'un côté de la mer de dunes et replonge de l'autre, de profil pour qui regarde.
struct Worm {
    all: NodeId,
    rings: Vec<NodeId>,
    maw: [NodeId; 2],
    e: Option<f64>,
    clock: f64,
    next: f64,
    burst: [bool; 2],
}
impl Worm {
    fn new(k: &mut Kit) -> Self {
        let (hide, dark, pale) = ("#b8586c", "#7d3a5c", "#f6cf9e");
        let all = k.group(k.root, "ver des sables", O);
        let rings: Vec<_> = (0..RINGS)
            .map(|i| {
                let q = i as f64 / (RINGS - 1) as f64;
                let r = if i == 0 { 0.95 } else { 0.98 * (1.0 - q.powi(3) * 0.8) };
                k.part(all, "anneau", O, |b| {
                    b.lathe("hide", if i % 2 == 0 { hide } else { "#d47a7c" }, &[[0.001, -0.46], [r * 0.84, -0.44], [r, -0.12], [r, 0.12], [r * 0.84, 0.44], [0.001, 0.46]], Opts { r: [PI / 2.0, 0.0, 0.0], seg: 28, ..o() });
                    b.ball("hide", pale, r * 0.86, [0.0, -r * 0.27, 0.0], Opts { s: [0.86, 0.9, 0.42], ..ink(0.0) });
                    if i > 0 {
                        for x in [-0.5, 0.0, 0.5] {
                            let (s, co) = f64::sin_cos(x);
                            b.add(&Geo::cone(0.13 * r, 0.42 * r, 9), "bone", c::BONE, Opts { p: [s * r, co * r, -0.05], r: [-0.5, 0.0, -x], ..o() });
                        }
                    } else {
                        // la gueule, ronde, à trois couronnes de dents
                        b.ball("dark", "#6a2740", 0.82, [0.0, 0.0, 0.32], size([1.0, 1.0, 0.36]));
                        b.ball("dark", c::DARK, 0.5, [0.0, 0.0, 0.52], Opts { s: [1.0, 1.0, 0.3], ..ink(0.0) });
                        b.add(&Geo::torus(0.86, 0.15, 12, 32, PI * 2.0), "hide", dark, Opts { p: [0.0, 0.0, 0.42], ..o() });
                        for (q, n, l) in [(0.78, 14, 0.44), (0.54, 9, 0.3)] {
                            for j in 0..n {
                                let a = j as f64 / n as f64 * PI * 2.0;
                                b.add(&Geo::cone(0.085, l, 8), "bone", c::WHITE, Opts { p: [a.cos() * q, a.sin() * q, 0.68], r: [PI / 2.0, 0.0, 0.0], ..ink(0.6) });
                            }
                        }
                    }
                })
            })
            .collect();
        // deux mandibules battent de part et d'autre
        let maw = SIDES.map(|s| {
            k.part(rings[0], "mandibule", [s * 0.86, 0.0, 0.4], |b| {
                b.tube("hide", dark, &[O, [s * 0.4, 0.0, 0.5], [s * 0.05, 0.0, 1.1]], [0.24, 0.05], o());
            })
        });
        k.scene[all].visible = false;
        Self { all, rings, maw, e: None, clock: 0.0, next: 9.0, burst: [false; 2] }
    }
    fn begin(&mut self) {
        if self.e.is_none() {
            (self.e, self.burst) = (Some(0.0), [false; 2]);
        }
    }
    /// L'arche du bond : lieu et direction après la part `u`, hors de laquelle il est sous terre.
    fn arc(u: f64) -> (DVec3, DVec3) {
        const HALF: f64 = 3.3;
        const TALL: f64 = 4.3;
        let a = clamp01(u) * PI;
        let (p, mut d) = ([-a.cos() * HALF, a.sin() * TALL], [a.sin() * HALF, a.cos() * TALL]);
        let past = (u - clamp01(u)) * 11.5;
        if past != 0.0 {
            d = [0.0, if u < 0.5 { 1.0 } else { -1.0 }];
        }
        let q = 0.5f64.sqrt();
        let y = p[1] - past.abs() - 0.3;
        (DVec3::new(PIT.x + p[0] * q, floor(PIT.x, PIT.z) + y, PIT.z - p[0] * q), DVec3::new(d[0] * q, d[1], -d[0] * q).normalize())
    }
    fn update(&mut self, s: &mut Scene, sparks: &mut Sparks, hero: [f64; 2], t: &Tick, beat: bool) {
        self.clock += t.dt;
        // il ne sort de lui-même que si quelqu'un est là pour le voir
        if self.clock > self.next && t.age > 6.0 && away(hero, [PIT.x, PIT.z]) < 13.0 {
            self.begin();
        }
        self.e = self.e.map(|e| e + t.dt);
        if self.e.is_some_and(|e| e > LEAP) {
            self.e = None;
            self.next = self.clock + 16.0;
        }
        let e = self.e.unwrap_or(-1.0);
        s[self.all].visible = e >= 0.0;
        if e < 0.0 {
            return;
        }
        let head = (e - 1.5) / 2.6;
        for (i, ring) in self.rings.iter().enumerate() {
            let u = head - i as f64 * 0.062;
            let (p, d) = Self::arc(u);
            s[*ring].visible = (-0.14..1.14).contains(&u);
            s.at(*ring, p.x, p.y, p.z);
            s[*ring].rotation = pixel_engine::glam::DQuat::from_rotation_y(d.x.atan2(d.z)) * pixel_engine::glam::DQuat::from_rotation_x(-d.y.clamp(-1.0, 1.0).asin());
            // les anneaux se contractent tour à tour
            let w = 1.0 + (e * 7.0 - i as f64 * 0.8).sin() * 0.04;
            s[*ring].scale = DVec3::new(w, w, 2.0 - w);
        }
        for (m, side) in self.maw.iter().zip(SIDES) {
            s.turn(*m, 0.0, side * (0.3 + (e * 9.0).sin() * 0.3), 0.0);
        }
        // le sable gronde, jaillit, puis retombe là où il replonge
        let last = head - (RINGS - 1) as f64 * 0.062;
        for (i, end) in [0.0, 1.0].into_iter().enumerate() {
            let (p, _) = Self::arc(end);
            let at = [p.x, p.y + 0.4 + t.bob, p.z];
            let through = head > end - 0.02 && last < end;
            if through && !self.burst[i] {
                self.burst[i] = true;
                sparks.emit(Burst { at, n: 54, ring: 0.8, out: 2.6, up: 5.0, fall: 6.5, life: 1.6, size: 0.3, grow: 0.1, power: 0.9, ..puff() });
                sparks.emit(Burst { at, n: 24, shape: Shape::Dot, colors: &["#a8683f", c::SAND2], out: 3.0, up: 6.0, fall: 9.0, life: 1.4, size: 0.13, ..Default::default() });
                sparks.ping(at, "#fff0c8", 2.6, 0.45);
            }
            if beat && (through || (i == 0 && e < 1.5)) {
                sparks.emit(Burst { at, n: if through { 6 } else { 3 }, ring: 1.0, out: 1.2, up: if through { 1.6 } else { 0.6 }, fall: 1.6, life: 1.1, size: 0.26, grow: 0.2, ..puff() });
            }
        }
    }
}

// ------------------------------------------------------------------ tout le monde

struct Bird {
    node: NodeId,
    wings: [NodeId; 2],
    /// Centre, rayon et hauteur de sa ronde.
    round: ([f64; 2], f64, f64),
    phase: f64,
}
/// Une boule d'épines que le vent pousse d'un bout à l'autre du désert.
struct Weed {
    node: NodeId,
    lane: f64,
    phase: f64,
}
/// Échassiers de l'oasis.
struct Flamingo {
    neck: NodeId,
    phase: f64,
}
pub struct Folk {
    roamers: Vec<Roamer>,
    people: Vec<Person>,
    queen: Queen,
    worm: Worm,
    birds: Vec<Bird>,
    weeds: Vec<Weed>,
    flamingos: Vec<Flamingo>,
    /// La bourrasque qui annonce le ver, sentie partout.
    gust: f64,
    tick: f64,
    r: Rng,
}
const BLUE: [&str; 2] = ["#3f7fc0", "#a8dcff"];
const GREEN: [&str; 2] = ["#3a9a72", "#b0f0c0"];
const RUST: [&str; 2] = ["#a8483c", "#e88a5a"];
const NIGHT: [&str; 2] = ["#6a4488", "#b58ad8"];

impl Folk {
    pub fn new(k: &mut Kit) -> Self {
        use {Hat::*, Tool::*};
        let (tan, brown, pale) = (c::SKIN, "#9c6444", "#f0c49c");
        let people = vec![
            // le camp : la marchande d'épices, deux conteurs au coin du feu, un garde à l'entrée
            person(k, [24.4, 13.4], 0.75, 1.0, brown, [c::TEAL, c::GOLD, c::WHITE], Turban, None),
            person(k, [20.5, 13.75], -1.15, 1.0, tan, [c::BLUE, c::WHITE, c::RED], Turban, Cup),
            person(k, [17.55, 15.75], 2.3, 1.0, brown, ["#c8503f", c::GOLD, "#f0b45a"], Veil, Cup),
            person(k, [23.9, 21.2], 0.9, 1.08, tan, ["#3f5f9c", c::WHITE, c::GOLD2], Helmet, Spear),
            // la ville
            person(k, [-8.7, 19.0], PI / 2.0, 1.08, brown, ["#3f5f9c", c::WHITE, c::GOLD2], Helmet, Spear),
            person(k, [-8.7, 16.2], PI / 2.0, 1.08, tan, ["#3f5f9c", c::WHITE, c::GOLD2], Helmet, Spear),
            person(k, [-18.4, 20.5], 0.2, 1.0, tan, [c::WHITE, c::RED, "#c8443c"], Fez, None),
            person(k, [-15.4, 19.6], -2.5, 0.72, pale, ["#f0a848", c::TEAL, "#c8443c"], Fez, None),
            person(k, [-20.3, 16.9], 0.9, 1.0, brown, [c::PLUM, c::GOLD, "#d8a0e0"], Veil, Broom),
            person(k, [-16.0, 15.0], -0.3, 1.0, tan, ["#5a9c8c", c::WHITE, c::WHITE], Turban, None),
            // le gardien du phare du désert, et celui du ponton
            person(k, [18.9, -19.0], 0.6, 1.0, pale, ["#e8b83c", c::WHITE, "#e8b83c"], Turban, None),
            person(k, [-0.7, 12.05], -1.4, 1.0, brown, ["#d8765a", c::BLUE, c::WHITE], Veil, Cup),
        ];
        let Site { x, z, .. } = NEST;
        let mut roamers = vec![
            camel(k, [23.0, 24.0], 1.6, 1.0, Some([c::RED, "#f0c878"])),
            camel(k, [17.4, 24.2], 1.6, 0.95, Some([c::BLUE, c::WHITE])),
            camel(k, [24.8, 9.2], 1.0, 0.68, Option::None),
            camel(k, [4.4, 15.4], 1.0, 0.95, Some([c::TEAL, c::GOLD])),
            scarab(k, [x - 1.6, z - 1.2], 1.6, 1.0, BLUE, true),
            scarab(k, [x + 1.6, z + 0.2], 1.6, 0.9, GREEN, false),
            scarab(k, [x - 1.4, z + 2.4], 1.4, 0.85, GREEN, false),
            scarab(k, [x + 0.6, z - 2.4], 1.6, 1.25, ["#d89a2c", "#fff0a8"], true),
            small_scorpion(k, [20.8, -0.6], 1.6, 1.2, RUST),
            small_scorpion(k, [17.2, -9.2], 1.4, 1.0, RUST),
            small_scorpion(k, [21.0, -13.4], 1.6, 1.1, NIGHT),
            small_scorpion(k, [-5.4, -1.4], 1.6, 1.1, RUST),
            small_scorpion(k, [-9.2, -18.8], 1.4, 1.35, NIGHT),
            small_scorpion(k, [-18.6, -9.6], 1.4, 1.35, NIGHT),
            small_scorpion(k, [4.0, -9.6], 1.6, 1.0, RUST),
            fennec(k, [8.6, 7.4], 2.2),
            fennec(k, [-20.4, 7.4], 1.6),
            fennec(k, [5.4, -12.8], 2.2),
        ];
        let Site { x, z, .. } = BANDITS;
        for (home, reach, tones) in [([x + 1.4, z + 1.8], 1.1, ["#9a4c5c", "#5a4a7a"]), ([x - 1.0, z + 1.6], 1.1, ["#6f669c", c::RED]), ([x + 4.6, z + 3.2], 1.2, ["#a8804f", "#5a4a7a"]), ([5.4, -18.2], 1.3, ["#6f669c", "#4f4478"])] {
            roamers.push(bandit(k, home, reach, tones));
        }
        let queen = Queen::new(k);
        let worm = Worm::new(k);

        // des vautours au-dessus des os, des hirondelles sur l'oasis
        let birds = (0..9)
            .map(|i| {
                let vulture = i < 6;
                let (tone, tip, q) = if vulture { ("#6d5468", "#3f3048", 1.5) } else { ("#4a6cb0", "#33407a", 0.8) };
                let node = k.group(k.root, "oiseau", O);
                k.part(node, "corps", O, |b| {
                    b.ball("bird", tone, 0.15 * q, O, size([0.8, 0.75, 1.6]));
                    b.ball("bird", if vulture { "#f0a890" } else { c::WHITE }, 0.085 * q, [0.0, 0.03 * q, 0.24 * q], o());
                    b.add(&Geo::cone(0.035 * q, 0.12 * q, 7), "bird", c::GOLD, Opts { p: [0.0, 0.02 * q, 0.36 * q], r: [PI / 2.0 + 0.3, 0.0, 0.0], ..o() });
                    b.ball("bird", tip, 0.1 * q, [0.0, 0.0, -0.26 * q], size([1.0, 0.25, 1.2]));
                });
                let wings = SIDES.map(|s| {
                    k.part(node, "aile", [s * 0.07 * q, 0.04 * q, 0.0], |b| {
                        b.ball("bird", tone, 0.22 * q, [s * 0.22 * q, 0.0, 0.0], size([1.25, 0.14, 0.66]));
                        for j in 0..3 {
                            b.ball("bird", tip, 0.1 * q, [s * 0.5 * q, 0.0, (0.07 - j as f64 * 0.08) * q], Opts { s: [1.4, 0.2, 0.36], r: [0.0, s * (0.3 - j as f64 * 0.3), 0.0], ..ink(0.5) });
                        }
                    })
                });
                let round = match i {
                    0..=3 => ([BONES.x + 1.0, BONES.z - 1.0], 3.0 + (i % 2) as f64 * 1.3, 5.0 + (i % 3) as f64 * 0.7),
                    4 | 5 => ([12.6, 5.0], 2.4 + (i % 2) as f64, 4.4),
                    _ => (LAKE_MID, 3.4 + (i % 3) as f64, 2.8 + (i % 3) as f64 * 0.4),
                };
                Bird { node, wings, round, phase: i as f64 * 1.63 }
            })
            .collect();
        let weeds = (0..4)
            .map(|i| {
                let node = k.part(k.root, "virevoltant", O, |b| {
                    let mut r = Rng::new(60 + i);
                    for _ in 0..11 {
                        let g = Geo::torus(0.3 * (0.75 + r.next() * 0.35), 0.022, 5, 20, PI * (1.3 + r.next() * 0.7));
                        b.add(&g, "straw", if r.next() < 0.5 { "#b8854a" } else { "#d9aa62" }, Opts { r: r.turn3(), ..ink(0.35) });
                    }
                });
                Weed { node, lane: [-13.5, 2.0, 9.0, -4.0][i as usize], phase: i as f64 * 0.27 }
            })
            .collect();
        let flamingos = [[-6.6, 12.6, 0.8], [-6.1, 11.4, 2.2], [-5.3, 13.7, -0.6], [0.6, 14.2, 3.9]]
            .into_iter()
            .map(|[x, z, yaw]| {
                let pink = "#ff9aa8";
                let node = k.group(k.root, "flamant", O);
                k.scene.at(node, x, height(x, z), z).turn(node, 0.0, yaw, 0.0);
                k.grown.push((node, 2.8));
                k.part(node, "corps", O, |b| {
                    b.limb("bird", "#e8707f", [0.0, 0.0, 0.0], [0.0, 1.15, 0.0], [0.028, 0.03], o());
                    b.tube("bird", "#e8707f", &[[0.05, 1.15, 0.0], [0.07, 0.9, 0.12], [0.05, 0.98, -0.12]], [0.03, 0.026], o());
                    b.ball("bird", pink, 0.21, [0.0, 1.28, -0.02], size([0.85, 0.85, 1.4]));
                    b.ball("bird", "#ff7f94", 0.15, [0.0, 1.32, -0.17], size([1.15, 0.7, 1.3]));
                });
                let neck = k.part(node, "cou", [0.0, 1.32, 0.2], |b| {
                    b.tube("bird", pink, &[O, [0.0, 0.16, 0.22], [0.0, 0.42, 0.1], [0.0, 0.62, 0.2]], [0.07, 0.05], o());
                    b.ball("bird", pink, 0.085, [0.0, 0.64, 0.23], o());
                    b.tube("bird", c::WHITE, &[[0.0, 0.63, 0.29], [0.0, 0.61, 0.38], [0.0, 0.54, 0.42]], [0.045, 0.03], o());
                    b.ball("bird", c::DARK, 0.034, [0.0, 0.52, 0.425], ink(0.4));
                    for s in SIDES {
                        b.ball("dark", c::DARK, 0.017, [s * 0.07, 0.67, 0.27], ink(0.0));
                    }
                });
                Flamingo { neck, phase: x * 2.0 + z }
            })
            .collect();
        Self { roamers, people, queen, worm, birds, weeds, flamingos, gust: 9.0, tick: 0.0, r: Rng::new(90) }
    }
    /// Pendant l'intro, chacun attend que le sol soit là.
    pub fn show(&self, s: &mut Scene, on: bool) {
        for node in self.roamers.iter().map(|r| r.node).chain(self.birds.iter().map(|b| b.node)).chain(self.weeds.iter().map(|w| w.node)) {
            s[node].visible = on;
        }
    }
    /// Une bourrasque passe, et le ver bondit.
    pub fn begin(&mut self) {
        self.worm.begin();
        self.gust = 0.0;
    }

    pub fn update(&mut self, stage: &mut Stage, ground: &Ground, hero: &mut Hero, smokes: &[[f64; 3]], t: &Tick) {
        let (time, dt) = (t.time, t.dt.min(0.1));
        self.tick += dt;
        let beat = self.tick > 0.09;
        if beat {
            self.tick = 0.0;
        }
        hero.update(stage, ground, t, beat);
        let at = hero.walker.at;
        let s = &mut stage.scene;
        let sparks = stage.sparks.as_mut().expect("monde dessiné");
        let r = &mut self.r;
        for p in &mut self.roamers {
            p.update(s, ground, r, at, time, dt);
        }
        for p in &self.people {
            p.update(s, at, time);
        }
        self.queen.update(s, sparks, at, t);
        self.worm.update(s, sparks, at, t, beat);
        for b in &self.birds {
            let (mid, rad, high) = b.round;
            let a = time * 1.5 / rad + b.phase * 2.1;
            let (sin, cos) = a.sin_cos();
            s.at(b.node, mid[0] + cos * rad, high + (time * 0.6 + b.phase).sin() * 0.3, mid[1] + sin * rad).turn(b.node, 0.0, -a, 0.0);
            // ils planent, et ne battent des ailes que par moments
            let flap = (time * 7.0 + b.phase * 1.9).sin() * 0.55 * smooth(0.1, 0.5, (time * 0.6 + b.phase).sin()) + 0.14;
            s.turn(b.wings[1], 0.0, 0.0, flap).turn(b.wings[0], 0.0, 0.0, -flap);
        }
        for w in &self.weeds {
            // d'un bord à l'autre, dans le sens du vent
            let k = (time * 0.031 + w.phase).rem_euclid(1.0);
            let run = lerp(-34.0, 34.0, k);
            let p = [run * WIND[0] - w.lane * WIND[1], run * WIND[1] + w.lane * WIND[0]];
            let wet = water_d(p[0], p[1]) < 0.5;
            let grow = smooth(0.4, 1.6, edge_d(p[0], p[1])) * if wet { 0.0 } else { 1.0 };
            let hop = (time * 2.6 + w.phase * 20.0).sin().abs() * 0.42;
            s.at(w.node, p[0], height(p[0], p[1]) + 0.3 + hop, p[1]).turn(w.node, run * WIND[1] * 2.6, 0.0, -run * WIND[0] * 2.6);
            s[w.node].scale = DVec3::splat(grow.max(0.001));
        }
        for f in &self.flamingos {
            let q = time * 0.6 + f.phase;
            let drink = smooth(0.55, 0.9, q.sin());
            s.turn(f.neck, drink * 2.1 + (q * 2.0).sin() * 0.05, (q * 0.7).sin() * 0.4 * (1.0 - drink), 0.0);
        }

        if !beat || t.age < 3.0 {
            return;
        }
        // --- fumées, sable au vent : seulement là où l'on regarde
        for p in smokes {
            if away(at, [p[0], p[2]]) < 13.0 && r.next() < 0.4 {
                sparks.emit(Burst { at: [p[0], p[1] + t.bob, p[2]], shape: Shape::Puff, colors: &["#ffffff", "#e6e0ee"], out: 0.08, up: 0.6, wind: 0.3, life: 2.2, size: 0.12, grow: 0.12, power: 0.45, ..Default::default() });
            }
        }
        self.gust += 0.09;
        let blow = smooth(0.0, 0.5, self.gust) * (1.0 - smooth(3.0, 4.5, self.gust));
        for _ in 0..1 + (blow * 7.0) as usize {
            let (x, z) = (at[0] + (r.next() - 0.7) * 15.0, at[1] + (r.next() - 0.6) * 15.0);
            if edge_d(x, z) > 0.5 && water_d(x, z) > 1.0 && (blow > 0.0 || r.next() < 0.5) {
                let p = [x, height(x, z) + 0.12 + r.next() * blow * 1.4 + t.bob, z];
                sparks.emit(Burst { at: p, shape: Shape::Dot, colors: &["#fff0cc", c::SAND], out: 0.15, up: 0.1, wind: 2.2 + blow * 5.0, drag: 0.15, life: 1.3, size: 0.05 + blow * 0.03, ..Default::default() });
            }
        }
    }
}
