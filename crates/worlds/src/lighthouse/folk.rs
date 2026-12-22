//! Tout ce qui bouge : le gardien dans sa barque, les mouettes, un crabe et la baleine.

use super::layout::*;
use super::shore::lamp;
use pixel_engine::cel::shapes::{ink, o, size, Builder, Opts};
use pixel_engine::cel::sparks::{Burst, Shape};
use pixel_engine::cel::Look;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::DVec3;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::{Lamp, Stage, Tick};

const SIDES: [f64; 2] = [-1.0, 1.0];

fn blink(t: f64, gap: f64, off: f64) -> f64 {
    if (t + off) % gap < 0.13 { 0.12 } else { 1.0 }
}

/// Fabrique les pièces : chacune de celles qui bougent seules est accrochée à celle dont elle dépend.
struct Maker<'a> {
    look: &'a Look,
    scene: &'a mut Scene,
}
impl Maker<'_> {
    fn group(&mut self, parent: NodeId, name: &str, [x, y, z]: [f64; 3]) -> NodeId {
        let g = self.scene.group(parent, name);
        self.scene.at(g, x, y, z);
        g
    }
    fn part(&mut self, parent: NodeId, name: &str, [x, y, z]: [f64; 3], shadow: bool, draw: impl FnOnce(&mut Builder)) -> NodeId {
        let mut b = Builder::new();
        draw(&mut b);
        let g = b.build(self.look, self.scene, parent, name, shadow);
        self.scene.at(g, x, y, z);
        g
    }
}

/// Le grand événement est une seule horloge, qui va de 0 à sa fin sans jamais revenir en arrière.
struct Event {
    e: Option<f64>,
    clock: f64,
    next: f64,
    blew: bool,
    dived: bool,
}
pub struct Folk {
    all: NodeId,
    boat: NodeId,
    keeper: NodeId,
    head: NodeId,
    eyes: NodeId,
    oars: [NodeId; 2],
    whale: NodeId,
    tail: NodeId,
    lids: NodeId,
    gulls: Vec<(NodeId, [NodeId; 2])>,
    crab: NodeId,
    claws: [NodeId; 2],
    event: Event,
    tick: f64,
    r: Rng,
}

const O: [f64; 3] = [0.0; 3];

impl Folk {
    pub fn new(look: &Look, scene: &mut Scene, parent: NodeId) -> Self {
        let mut m = Maker { look, scene };
        let all = m.group(parent, "habitants", O);

        let boat = m.group(all, "barque", O);
        let keeper = m.group(boat, "gardien", [0.0, 0.2, -0.1]);
        m.part(boat, "coque", O, true, |b| {
            let hull = [[0.001, -0.1], [0.3, -0.06], [0.5, 0.2], [0.52, 0.3], [0.44, 0.3], [0.34, 0.08], [0.001, 0.04]];
            b.lathe("wood", c::WOOD3, &hull, Opts { s: [0.95, 1.0, 1.75], steps: Some(0), seg: 32, ..o() });
            b.add(&Geo::torus(0.49, 0.045, 8, 36, PI * 2.0), "wood", c::RED, Opts { p: [0.0, 0.3, 0.0], r: [PI / 2.0, 0.0, 0.0], s: [0.95, 1.75, 1.0], ..o() });
            b.cuboid("wood", c::WOOD, [0.84, 0.07, 0.24], [0.0, 0.18, -0.12], o());
            b.limb("wood", c::WOOD2, [0.0, 0.2, 0.74], [0.0, 0.75, 0.8], [0.03; 2], o());
            b.ball("glow", "#ffe6a0", 0.09, [0.0, 0.74, 0.88], o());
            b.halo(c::GOLD, 0.8, [0.0, 0.74, 0.88]);
        });
        m.part(keeper, "manteau", O, true, |b| {
            b.lathe("cloth", c::COAT, &[[0.001, 0.0], [0.27, 0.0], [0.25, 0.2], [0.17, 0.42], [0.001, 0.46]], Opts { seg: 24, ..o() });
            for y in [0.14, 0.27] {
                b.ball("wood", c::WOOD2, 0.025, [0.0, y, 0.25 - y * 0.12], ink(0.0));
            }
        });
        let head = m.part(keeper, "tête", [0.0, 0.42, 0.0], true, |b| {
            b.ball("skin", c::SKIN, 0.23, [0.0, 0.15, 0.0], o());
            b.ball("hair", "#f5efe8", 0.19, [0.0, 0.05, 0.07], size([1.15, 0.85, 0.9]));
            b.ball("skin", "#e8967a", 0.045, [0.0, 0.15, 0.24], ink(0.4));
            b.lathe("cloth", c::COAT, &[[0.001, 0.2], [0.36, 0.2], [0.37, 0.23], [0.24, 0.27], [0.22, 0.4], [0.001, 0.46]], Opts { seg: 24, ..o() });
        });
        let eyes = m.part(head, "yeux", [0.0, 0.18, 0.212], false, |b| {
            for s in SIDES {
                b.ball("dark", c::DARK, 0.034, [s * 0.085, 0.0, 0.0], Opts { s: [1.0, 1.4, 0.6], ..ink(0.0) });
            }
        });
        let oars = SIDES.map(|s| {
            m.part(boat, "rame", [s * 0.46, 0.36, 0.02], true, |b| {
                b.limb("cloth", c::COAT, [-s * 0.3, 0.1, -0.05], [-s * 0.12, 0.04, 0.1], [0.07, 0.06], o());
                b.limb("wood", c::WOOD3, [-s * 0.1, 0.04, 0.1], [s * 0.85, -0.2, 0.1], [0.028; 2], o());
                b.cuboid("wood", c::RED, [0.32, 0.04, 0.16], [s * 0.95, -0.23, 0.1], Opts { r: [0.0, 0.0, -s * 0.25], ..o() });
            })
        });

        let whale = m.group(all, "baleine", [BAY.x, -3.0, BAY.z]);
        m.part(whale, "corps", O, true, |b| {
            b.ball("whale", c::WHALE, 0.95, [0.0, 0.0, 0.1], size([1.0, 0.82, 1.35]));
            b.ball("whale", c::BELLY, 0.9, [0.0, -0.17, 0.22], Opts { s: [0.96, 0.72, 1.34], ..ink(0.0) });
            b.limb("whale", c::WHALE, [0.0, 0.05, -0.9], [0.0, 0.25, -1.55], [0.5, 0.2], o());
            b.ball("dark", c::DARK, 0.1, [0.0, 0.77, 0.25], Opts { s: [1.2, 0.3, 1.0], ..ink(0.0) });
            for s in SIDES {
                b.ball("whale", c::WHALE, 0.4, [s * 0.95, -0.2, 0.2], Opts { s: [1.0, 0.22, 0.6], r: [0.0, s * 0.3, -s * 0.4], ..o() });
                b.ball("blush", "#ff9a90", 0.12, [s * 0.68, -0.02, 1.0], Opts { s: [0.5, 0.6, 1.0], ..ink(0.0) });
            }
        });
        let tail = m.part(whale, "queue", [0.0, 0.25, -1.5], true, |b| {
            for s in SIDES {
                b.ball("whale", c::WHALE, 0.42, [s * 0.36, 0.12, -0.2], Opts { s: [1.05, 0.2, 0.62], r: [0.0, s * 0.5, s * 0.25], ..o() });
            }
        });
        let lids = m.part(whale, "yeux", [0.0, 0.12, 0.92], false, |b| {
            for s in SIDES {
                b.ball("dark", c::DARK, 0.095, [s * 0.74, 0.0, 0.0], Opts { s: [0.6, 1.2, 1.0], ..ink(0.0) });
                b.ball("glow", "#ffffff", 0.032, [s * 0.79, 0.04, 0.03], o());
            }
        });

        let gulls = (0..6)
            .map(|_| {
                let g = m.group(all, "mouette", O);
                m.part(g, "corps", O, true, |b| {
                    b.ball("bird", "#ffffff", 0.15, O, size([0.8, 0.8, 1.5]));
                    b.ball("bird", "#ffffff", 0.095, [0.0, 0.07, 0.2], o());
                    b.add(&Geo::cone(0.03, 0.09, 6), "bird", c::EMBER, Opts { p: [0.0, 0.06, 0.32], r: [PI / 2.0, 0.0, 0.0], ..o() });
                });
                let wings = SIDES.map(|s| {
                    m.part(g, "aile", [s * 0.06, 0.04, 0.0], true, |b| {
                        b.ball("bird", "#f4f6fb", 0.2, [s * 0.2, 0.0, 0.0], size([1.2, 0.14, 0.62]));
                        b.ball("bird", c::IRON, 0.09, [s * 0.42, 0.0, -0.03], Opts { s: [1.1, 0.2, 0.7], ..ink(0.5) });
                    })
                });
                (g, wings)
            })
            .collect();

        let crab = m.group(all, "crabe", O);
        m.part(crab, "corps", O, true, |b| {
            b.ball("crab", c::CRAB, 0.2, [0.0, 0.16, 0.0], size([1.25, 0.75, 0.9]));
            for s in SIDES {
                b.limb("crab", c::CRAB, [s * 0.07, 0.26, 0.1], [s * 0.08, 0.38, 0.12], [0.018; 2], o());
                b.ball("dark", c::DARK, 0.04, [s * 0.08, 0.4, 0.13], ink(0.0));
                for i in 0..3 {
                    let i = i as f64;
                    b.limb("crab", c::CRAB, [s * 0.2, 0.14, -0.08 + i * 0.08], [s * 0.36, 0.0, -0.14 + i * 0.13], [0.024, 0.014], o());
                }
            }
        });
        let claws = SIDES.map(|s| {
            m.part(crab, "pince", [s * 0.2, 0.18, 0.08], true, |b| {
                b.limb("crab", c::CRAB, O, [s * 0.1, 0.1, 0.1], [0.03; 2], o());
                b.ball("crab", "#ff8562", 0.09, [s * 0.12, 0.17, 0.12], size([0.9, 1.1, 0.7]));
            })
        });
        let event = Event { e: None, clock: 0.0, next: 8.0, blew: false, dived: false };
        Self { all, boat, keeper, head, eyes, oars, whale, tail, lids, gulls, crab, claws, event, tick: 0.0, r: Rng::new(77) }
    }

    /// La baleine remonte, si elle n'est pas déjà là.
    pub fn begin(&mut self) {
        let v = &mut self.event;
        if v.e.is_none() {
            (v.e, v.blew, v.dived) = (Some(0.0), false, false);
        }
    }

    pub fn update(&mut self, stage: &mut Stage, t: &Tick) {
        let (time, dt, age, bob) = (t.time, t.dt, t.age, t.bob);
        self.event.clock += dt;
        self.tick += dt;
        let beat = self.tick > 0.09;
        if beat {
            self.tick = 0.0;
        }
        if self.event.clock > self.event.next && age > 6.0 {
            self.begin();
        }
        let v = &mut self.event;
        v.e = v.e.map(|e| e + dt);
        if v.e.is_some_and(|e| e > 9.0) {
            v.e = None;
            v.next = v.clock + 20.0;
        }
        // au repos, chaque courbe vaut zéro
        let e = v.e.unwrap_or(-1.0);
        let up = smooth(0.9, 2.3, e) * (1.0 - smooth(6.0, 7.4, e));
        let dive = smooth(5.4, 6.6, e);
        let wave = smooth(0.6, 2.0, e) * (1.0 - smooth(6.5, 9.0, e));
        let blow = e > 2.5 && e < 4.7;

        let s = &mut stage.scene;
        let sparks = stage.sparks.as_mut().expect("monde dessiné");
        let dot = Burst { shape: Shape::Dot, ..Default::default() };
        s[self.all].visible = age > 1.4;

        // la barque fait le tour, la baleine la secoue
        let a = time * 0.16;
        let (x, z) = (BAY.x + a.cos() * 2.35, BAY.z + a.sin() * 2.35 * 0.92);
        let row = time * 1.7;
        s.at(self.boat, x, SEA + 0.04 + (time * 1.6).sin() * 0.03 + wave * (time * 4.2).sin() * 0.12, z).turn(
            self.boat,
            (time * 1.3).sin() * 0.04 + wave * (time * 4.2 + 1.0).sin() * 0.16,
            -a,
            (time * 1.9).sin() * 0.05 + wave * (time * 3.7).sin() * 0.2,
        );
        for (o, k) in self.oars.into_iter().zip(SIDES) {
            s.turn(o, 0.0, k * row.sin() * 0.42 * (1.0 - up), k * (row.cos().max(0.0) * 0.3 * (1.0 - up) + up * 0.5));
        }
        s.turn(self.keeper, row.sin() * 0.13 * (1.0 - up), 0.0, 0.0);
        s.turn(self.head, -up * 0.25, up * (1.4 + (time * 3.0).sin() * 0.1), (time * 1.1).sin() * 0.06);
        s[self.eyes].scale.y = blink(time, 3.6, 0.0) * (1.0 + up * 0.35);
        if beat && age > 3.0 && self.r.next() < 0.3 {
            sparks.emit(Burst { at: [x, SEA + 0.05 + bob, z], colors: &[c::FOAM], ring: 0.5, out: 0.3, up: 0.3, fall: 1.0, life: 0.7, size: 0.08, ..dot.clone() });
        }

        // la baleine
        s[self.whale].visible = e >= 0.0;
        s[self.whale].position.y = lerp(-2.0, 0.28, up) + (time * 1.7).sin() * 0.05 * up;
        s.turn(self.whale, -0.12 * up + dive * 0.7, 0.9 + (time * 0.5).sin() * 0.1, (time * 1.3).sin() * 0.05);
        s.turn(self.tail, (time * 2.6).sin() * 0.3 - dive * 0.7, 0.0, 0.0);
        s[self.lids].scale.y = if blow { 0.18 } else { blink(time, 2.9, 1.0) };
        if e > 0.1 && e < 1.6 && beat {
            let at = [BAY.x, SEA + 0.05 + bob, BAY.z];
            sparks.emit(Burst { at, n: 4, colors: &[c::FOAM, c::WATER2], ring: 1.0, out: 0.2, up: 0.9, fall: 2.2, life: 0.8, size: 0.1, ..dot.clone() });
        }
        if let (true, Some(m)) = (blow, s.world()[self.whale.0]) {
            let p = m.transform_point3(DVec3::new(0.0, 0.85, 0.25));
            if !v.blew {
                v.blew = true;
                sparks.ping(p.into(), "#ffffff", 1.6, 0.4);
            }
            if beat {
                sparks.emit(Burst { at: p.into(), n: 9, colors: &[c::FOAM, c::WATER2, c::PEARL], out: 0.9, up: 4.4, fall: 5.2, drag: 0.3, life: 1.6, size: 0.15, ..dot.clone() });
                sparks.emit(Burst { at: [p.x, p.y + 1.3, p.z], n: 2, shape: Shape::Puff, colors: &[c::FOAM, "#d9f6ff"], out: 1.0, up: 0.8, fall: 1.4, life: 1.2, size: 0.2, ..Default::default() });
            }
        }
        if e > 6.5 && !v.dived {
            v.dived = true;
            let at = [BAY.x, SEA + 0.1 + bob, BAY.z];
            sparks.emit(Burst { at, n: 40, colors: &[c::FOAM, c::WATER2], ring: 0.9, out: 2.4, up: 3.4, fall: 5.5, life: 1.3, size: 0.17, ..dot.clone() });
        }

        let [lx, ly, lz] = lamp();
        for (i, (g, wings)) in self.gulls.iter().enumerate() {
            let k = i as f64;
            let third = (i % 3) as f64;
            let a = time * (0.3 + third * 0.04) + k * 1.05;
            let r = 2.4 + third * 0.75;
            let flap = (time * 8.0 + k * 2.0).sin() * if (time * 0.7 + k).sin() > -0.2 { 0.55 } else { 0.1 };
            let y = ly - 0.6 + (i % 4) as f64 * 0.45 + (time * 0.9 + k).sin() * 0.3 + up * 1.2;
            s.at(*g, lx * 0.55 + a.cos() * r, y, lz * 0.55 + a.sin() * r).turn(*g, 0.0, -a, -0.22);
            s.turn(wings[0], 0.0, 0.0, -flap).turn(wings[1], 0.0, 0.0, flap);
        }

        let (x, z) = (-4.2 + (time * 0.42).sin() * 1.3, 3.6);
        s.at(self.crab, x, height(x, z) + (time * 9.0).sin().abs() * 0.03, z).turn(self.crab, 0.0, 0.5, (time * 9.0).sin() * 0.05);
        for (i, c) in self.claws.into_iter().enumerate() {
            let side = if i == 1 { -1.0 } else { 1.0 };
            s.turn(c, 0.0, 0.0, side * (0.2 + up * 0.7 + (time * (2.2 + up * 0.01) + i as f64).sin() * 0.25));
        }
        if beat && age > 3.0 && self.r.next() < 0.35 {
            let at = [HUT.x + 0.5, height(HUT.x, HUT.z) + 2.4 + bob, HUT.z - 0.4];
            sparks.emit(Burst { at, shape: Shape::Puff, colors: &["#ffffff", "#e6e0ee"], out: 0.08, up: 0.5, wind: 0.4, life: 2.4, size: 0.12, grow: 0.12, power: 0.5, ..Default::default() });
        }

        // six lampes au plus, en anneaux de lumière
        let on = smooth(2.0, 3.2, age);
        let l = |at, color, reach, power: f64| Lamp { color, power: power * on, reach, at };
        stage.lamps = vec![
            l([lx, ly, lz], c::GOLD, 5.5, 0.8),
            l([0.4, -2.4, S - 0.2], "#8fd8ff", 4.4, 0.8),
            l([S - 0.3, -2.2, 1.2], c::EMBER, 3.6, 0.9),
            l([-1.0, -2.6, -S + 0.3], "#a8b8ff", 4.0, 0.9),
            l([-S + 0.2, -2.1, 0.0], c::PEARL, 3.4, 0.9),
            l([HUT.x + 0.6, 1.2, HUT.z + 1.4], c::EMBER, 2.8, 0.6),
        ];
    }
}
