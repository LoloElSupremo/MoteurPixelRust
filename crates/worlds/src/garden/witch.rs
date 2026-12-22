//! La sorcière : elle balaie devant sa porte, descend le chemin, salue près du portillon et remonte.

use super::layout::*;
use pixel_engine::geometry::{between, Geo};
use pixel_engine::glam::DVec3;
use pixel_engine::pixel::builder::{o, rot, seg, Builder, Opts};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::Tick;

const DRESS: &str = "#7a4fb8";
const DRESS_L: &str = "#a47ae0";
const CLOAK: &str = "#33406f";
const HAT: &str = "#553c94";
const TRIM: &str = "#ffa03c";
const GOLD: &str = "#ffd75e";
const HAIR: &str = "#e8743a";
const HAIR_L: &str = "#ff9a52";
const SKIN: &str = "#ffd3ae";
const DARK: &str = "#2c1f35";
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Taille : 1 donne environ 1,6 unité avec le chapeau.
const SIZE: f64 = 1.0;
/// Bouts de la promenade, le long du chemin.
const DOOR: f64 = 1.0;
const GATE: f64 = 3.3;
// déroulé de la promenade, en secondes
const SWEEP: f64 = 6.0;
const DOWN: f64 = SWEEP + 7.0;
const WAVE: f64 = DOWN + 5.0;
const TURN: f64 = WAVE + 1.0;
const UP: f64 = TURN + 6.0;
const ROUND: f64 = UP + 1.0;

const HIP: f64 = 0.34;
const SHOULDER: [f64; 3] = [0.15, 0.8, 0.0];

pub struct Witch {
    root: NodeId,
    body: NodeId,
    head: NodeId,
    lids: NodeId,
    tip: NodeId,
    cloak: NodeId,
    broom: NodeId,
    legs: [NodeId; 2],
    /// Gauche (qui salue), puis droite.
    arms: [NodeId; 2],
}

fn put(o: Opts, s: [f64; 3]) -> Opts {
    Opts { s, ..o }
}

impl Witch {
    pub fn new(look: &mut Look, scene: &mut Scene, parent: NodeId) -> Self {
        let root = scene.group(parent, "sorcière");
        let body = scene.group(root, "corps");

        let mut b = Builder::new();
        b.cyl("flat", DRESS, [0.3, 0.17, 0.42], [0.0, 0.47, 0.0], seg(10));
        b.cyl("flat", DRESS_L, [0.315, 0.3, 0.05], [0.0, 0.27, 0.0], seg(10));
        b.cyl("flat", DRESS, [0.17, 0.12, 0.2], [0.0, 0.78, 0.0], seg(8));
        b.cyl("flat", TRIM, [0.185, 0.18, 0.055], [0.0, 0.67, 0.0], seg(10));
        b.cuboid("flat", GOLD, [0.09, 0.085, 0.03], [0.0, 0.67, 0.18], o());
        b.build(look, scene, body, "robe");

        // la cape s'attache aux épaules et dépasse dans le dos
        let mut b = Builder::new();
        b.cyl("flat", CLOAK, [0.31, 0.16, 0.58], [0.0, -0.27, -0.08], seg(9));
        b.cyl("flat", CLOAK, [0.19, 0.14, 0.09], [0.0, 0.02, -0.01], seg(9));
        b.ball("flat", GOLD, 0.04, [0.0, 0.01, 0.17], o());
        let cloak = b.build(look, scene, body, "cape");
        scene.at(cloak, 0.0, 0.84, 0.0);

        let legs = SIDES.map(|s| {
            let mut b = Builder::new();
            for i in 0..4 {
                b.cyl("flat", if i % 2 == 1 { "#fff0e0" } else { TRIM }, [0.045, 0.045, 0.06], [0.0, -0.06 - i as f64 * 0.06, 0.0], seg(6));
            }
            b.cuboid("flat", DARK, [0.11, 0.09, 0.12], [0.0, -0.29, 0.0], o());
            b.cuboid("flat", DARK, [0.1, 0.065, 0.12], [0.0, -0.305, 0.1], o());
            let leg = b.build(look, scene, root, "jambe");
            scene.at(leg, s * 0.09, HIP, 0.0);
            leg
        });

        let arms = [1.0, -1.0].map(|s: f64| {
            let mut b = Builder::new();
            b.limb("flat", DRESS, [0.0, 0.0, 0.0], [0.0, -0.24, 0.0], [0.055, 0.085], seg(7));
            b.cyl("flat", DRESS_L, [0.092, 0.088, 0.04], [0.0, -0.24, 0.0], seg(7));
            b.ball("flat", SKIN, 0.055, [0.0, -0.3, 0.0], o());
            let arm = b.build(look, scene, body, "bras");
            scene.at(arm, s * SHOULDER[0], SHOULDER[1], SHOULDER[2]);
            arm
        });

        // --- tête
        let mut b = Builder::new();
        b.ball("flat", SKIN, 0.19, [0.0, 0.17, 0.0], put(o(), [1.0, 0.95, 0.95]));
        b.ball("flat", HAIR, 0.215, [0.0, 0.2, -0.055], o());
        b.ball("flat", HAIR, 0.16, [0.0, 0.03, -0.11], put(o(), [1.15, 1.2, 0.7]));
        for s in SIDES {
            b.cuboid("flat", HAIR_L, [0.13, 0.07, 0.05], [s * 0.075, 0.28, 0.155], rot([-0.2, s * 0.35, -s * 0.35]));
            // nattes
            for (i, r) in [0.062, 0.058, 0.05].into_iter().enumerate() {
                let i = i as f64;
                b.ball("flat", if i == 1.0 { HAIR_L } else { HAIR }, r, [s * (0.185 + i * 0.008), 0.08 - i * 0.085, 0.07 + i * 0.02], o());
            }
            b.cuboid("flat", GOLD, [0.06, 0.03, 0.06], [s * 0.2, -0.13, 0.115], o());
            b.ball("flat", HAIR_L, 0.042, [s * 0.2, -0.17, 0.12], o());
            b.cuboid("flat", "#ff9d94", [0.05, 0.03, 0.02], [s * 0.115, 0.1, 0.15], rot([0.0, s * 0.6, 0.0]));
        }
        b.cuboid("flat", SKIN, [0.04, 0.045, 0.05], [0.0, 0.13, 0.19], o());
        b.cuboid("flat", "#b04a4a", [0.055, 0.022, 0.02], [0.0, 0.07, 0.17], o());
        // chapeau, un peu en arrière pour dégager le visage
        let lean = rot([-0.12, 0.0, 0.0]);
        b.cyl("flat", HAT, [0.4, 0.38, 0.035], [0.0, 0.325, -0.03], Opts { seg: 12, ..lean.clone() });
        b.cyl("flat", TRIM, [0.225, 0.215, 0.075], [0.0, 0.375, -0.035], Opts { seg: 10, ..lean.clone() });
        b.cyl("flat", HAT, [0.215, 0.13, 0.2], [0.0, 0.5, -0.05], Opts { seg: 10, ..lean });
        b.cuboid("flat", GOLD, [0.1, 0.095, 0.03], [0.0, 0.4, 0.185], rot([-0.2, 0.0, 0.0]));
        let head = b.build(look, scene, body, "tête");
        scene.at(head, 0.0, 0.88, 0.0);

        let mut b = Builder::new();
        for s in SIDES {
            b.cuboid("flat", DARK, [0.045, 0.075, 0.03], [s * 0.075, 0.0, 0.0], rot([0.0, s * 0.35, 0.0]));
        }
        let lids = b.build(look, scene, head, "yeux");
        scene.at(lids, 0.0, 0.175, 0.172);

        // la pointe, pliée, se balance
        let mut b = Builder::new();
        b.cyl("flat", HAT, [0.13, 0.08, 0.17], [0.015, 0.07, -0.015], Opts { seg: 8, ..rot([-0.15, 0.0, -0.2]) });
        b.add(&Geo::cone(0.082, 0.24, 7), "flat", HAT, Opts { p: [0.1, 0.2, -0.05], ..rot([-0.2, 0.0, -0.85]) });
        b.ball("flat", GOLD, 0.042, [0.19, 0.275, -0.07], o());
        let tip = b.build(look, scene, head, "pointe");
        scene.at(tip, 0.0, 0.585, -0.06);

        // le balai tourne autour de la main droite
        let mut b = Builder::new();
        b.limb("wood", "#a26a45", [0.0, 0.42, 0.0], [0.0, -0.4, 0.0], [0.026, 0.026], seg(5));
        b.cyl("flat", "#c8453f", [0.055, 0.045, 0.06], [0.0, -0.33, 0.0], seg(7));
        b.cyl("flat", "#e0a848", [0.13, 0.055, 0.17], [0.0, -0.44, 0.0], put(seg(8), [1.0, 1.0, 0.65]));
        b.cyl("flat", "#b87f34", [0.14, 0.13, 0.05], [0.0, -0.545, 0.0], put(seg(8), [1.0, 1.0, 0.65]));
        let broom = b.build(look, scene, body, "balai");

        Self { root, body, head, lids, tip, cloak, broom, legs, arms }
    }

    pub fn update(&self, s: &mut Scene, t: &Tick) {
        let time = t.time;
        s[self.root].visible = t.age > 2.2;
        // la promenade ne dépend que de l'heure ; elle commence avec la visite
        let p = (time - 40.0).rem_euclid(ROUND);
        let way = smooth(SWEEP, DOWN, p) - smooth(TURN, UP, p);
        let z = lerp(DOOR, GATE, way);
        let x = path_x(z);
        let pace = 6.0 * if p < DOWN { ease_speed(SWEEP, DOWN, p) } else { ease_speed(TURN, UP, p) };
        let walk = clamp01(pace);
        let sweep = smooth(0.0, 0.8, p) * (1.0 - smooth(SWEEP - 1.0, SWEEP - 0.2, p));
        let wave = smooth(DOWN - 0.3, DOWN + 0.5, p) * (1.0 - smooth(WAVE - 1.0, WAVE - 0.2, p));

        // le regard suit le chemin, se tourne vers nous pour saluer, puis fait demi-tour
        let along = ((path_x(z + 0.05) - path_x(z - 0.05)) / 0.1).atan() * walk.max(sweep);
        let back = smooth(WAVE, TURN, p) + smooth(UP, ROUND, p);
        let yaw = along + back * PI + wave * 0.65;
        let step = way * (GATE - DOOR) * 11.0;
        let pop = clamp01((t.age - 2.2) / 0.5) * SIZE;
        s.at(self.root, x, height(x, z) + 0.03, z).turn(self.root, 0.0, yaw, 0.0);
        s[self.root].scale = DVec3::splat(pop);

        for (leg, side) in self.legs.into_iter().zip(SIDES) {
            s.turn(leg, side * step.sin() * 0.6 * walk, 0.0, 0.0);
        }
        let breath = (time * 1.9).sin();
        let brush = (time * 4.2).sin() * sweep;
        s.at(self.body, 0.0, step.cos().abs() * 0.035 * walk + breath * 0.006, 0.0).turn(
            self.body,
            0.05 * walk + sweep * 0.14,
            brush * 0.16,
            step.sin() * 0.05 * walk,
        );
        s.turn(self.cloak, 0.06 + walk * 0.12 + (time * 2.3).sin() * 0.025, 0.0, step.sin() * -0.05 * walk);
        let glance = (time * 0.7).sin().powi(3) * 0.35 * (1.0 - wave);
        s.turn(self.head, sweep * 0.12 - wave * 0.08 + breath * 0.012, glance, wave * (time * 2.6).sin() * 0.09);
        s[self.lids].scale.y = if (time + 0.6).rem_euclid(3.7) < 0.14 { 0.15 } else { 1.0 };
        s.turn(self.tip, (time * 1.7).sin() * 0.05 - walk * 0.08, 0.0, (time * 2.1).sin() * 0.06 + step.sin() * 0.08 * walk);

        // le balai : bâton de marche, ou à deux mains pour balayer
        let grip = DVec3::new(lerp(-0.33, -0.14 + brush * 0.05, sweep), lerp(0.6, 0.62, sweep), lerp(0.18, 0.27, sweep));
        s.at(self.broom, grip.x, grip.y, grip.z).turn(self.broom, lerp(0.05 + step.sin() * 0.12 * walk, -0.45, sweep), 0.0, lerp(0.06, brush * 0.4, sweep));
        let high = grip + s[self.broom].rotation * DVec3::new(0.0, 0.2, 0.0);
        let [left, right] = self.arms;
        aim(s, right, grip);
        // l'autre bras pend et se balance, tient le haut du manche, ou salue
        let hang = DVec3::new(0.27, 0.53, -step.sin() * 0.16 * walk + 0.03);
        let hello = DVec3::new(0.4, 0.97 + (time * 7.5).sin() * 0.1, 0.1);
        aim(s, left, hang.lerp(high, sweep).lerp(hello, wave));
    }
}

/// Vitesse de `smooth(a, b, p)`, 1,5 au plus fort une fois rapportée à la durée.
fn ease_speed(a: f64, b: f64, p: f64) -> f64 {
    let k = clamp01((p - a) / (b - a));
    6.0 * k * (1.0 - k) / 1.5
}
/// Tourne un bras, qui pend au repos, vers un point du corps.
fn aim(s: &mut Scene, arm: NodeId, to: DVec3) {
    let d = to - s[arm].position;
    s[arm].rotation = between(DVec3::NEG_Y, d.normalize());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D'une image à l'autre, rien ne saute, même quand la promenade recommence.
    #[test]
    fn moves_smoothly() {
        let mut s = Scene::new();
        let w = Witch::new(&mut Look::new(), &mut s, Scene::ROOT);
        let parts = [w.root, w.body, w.head, w.cloak, w.broom, w.legs[0], w.arms[0], w.arms[1]];
        let mut was: Option<Vec<(DVec3, pixel_engine::glam::DQuat)>> = None;
        for i in 0..(ROUND * 1.2 * 60.0) as usize {
            let time = 45.0 + i as f64 / 60.0;
            w.update(&mut s, &Tick { time, dt: 1.0 / 60.0, age: 20.0, bob: 0.0, yaw: 0.0, held: false });
            let now: Vec<_> = parts.iter().map(|&n| (s[n].position, s[n].rotation)).collect();
            for (k, (a, b)) in was.iter().flatten().zip(&now).enumerate() {
                assert!(a.0.distance(b.0) < 0.03 && a.1.angle_between(b.1) < 0.12, "pièce {k} à {time:.2} s : {} {}", a.0.distance(b.0), a.1.angle_between(b.1));
            }
            was = Some(now);
        }
    }
}
