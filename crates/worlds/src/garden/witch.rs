//! La sorcière : elle balaie devant sa porte, descend le chemin, salue près du portillon,
//! fait deux tours de la maison sur son balai, puis remonte.

use super::layout::*;
use pixel_engine::color::glow_color;
use pixel_engine::geometry::{between, CatmullRom, Geo};
use pixel_engine::glam::{DQuat, DVec3};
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
/// Elle enfourche le balai, vole, puis en redescend.
const MOUNT: f64 = WAVE + 1.0;
const LAND: f64 = MOUNT + 19.0;
const FOOT: f64 = LAND + 1.0;
const TURN: f64 = FOOT + 1.0;
const UP: f64 = TURN + 6.0;
const ROUND: f64 = UP + 1.0;

/// Le vol, d'un point à l'autre, à hauteur des pieds. Il part du portillon et y revient.
/// Il passe entre le toit et le chêne, puis par-dessus le cerisier.
const FLIGHT: [[f64; 3]; 15] = [
    [1.5, 0.9, 3.7],
    [2.9, 2.5, 2.4],
    [2.3, 4.2, -0.2],
    [1.1, 5.0, -2.6],
    [-1.2, 4.7, -4.9],
    [-4.2, 3.9, -4.2],
    [-5.1, 3.7, -1.6],
    [-3.6, 4.3, 1.0],
    [-1.0, 3.6, 1.5],
    [1.1, 4.4, -0.2],
    [0.9, 5.2, -2.8],
    [-1.4, 4.9, -5.0],
    [-4.6, 4.2, -4.0],
    [-5.2, 4.3, -1.0],
    [-3.5, 4.2, 1.9],
];
/// Étincelles laissées derrière le balai.
const TRAIL: usize = 18;

pub const HIP: f64 = 0.34;
pub const SHOULDER: [f64; 3] = [0.15, 0.8, 0.0];

/// La figurine : elle sait se tenir, marcher, balayer, saluer et voler, mais pas où aller.
pub struct Figure {
    pub root: NodeId,
    pub body: NodeId,
    pub head: NodeId,
    pub lids: NodeId,
    pub tip: NodeId,
    pub cloak: NodeId,
    pub broom: NodeId,
    pub legs: [NodeId; 2],
    /// Gauche (qui salue), puis droite.
    pub arms: [NodeId; 2],
}
/// Ce que fait la figurine ; chaque geste va de 0 à 1.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub time: f64,
    /// Angle de la foulée.
    pub step: f64,
    pub walk: f64,
    pub sweep: f64,
    pub wave: f64,
    /// À cheval sur le balai, puis lancée en l'air.
    pub ride: f64,
    pub air: f64,
}
/// La sorcière du jardin et sa promenade.
pub struct Witch {
    fig: Figure,
    route: CatmullRom,
    trail: Vec<NodeId>,
}

fn put(o: Opts, s: [f64; 3]) -> Opts {
    Opts { s, ..o }
}

impl Figure {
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

    /// Met les membres en place ; le lieu et l'orientation de `root` restent à l'appelant.
    pub fn pose(&self, s: &mut Scene, p: &Pose) {
        let Pose { time, step, walk, sweep, wave, ride, air } = *p;
        for (leg, side) in self.legs.into_iter().zip(SIDES) {
            s.turn(leg, side * step.sin() * 0.6 * walk + ride * (0.75 + side * (time * 1.8).sin() * 0.12), 0.0, 0.0);
        }
        let breath = (time * 1.9).sin();
        let brush = (time * 4.2).sin() * sweep;
        s.at(self.body, 0.0, step.cos().abs() * 0.035 * walk + breath * 0.006, 0.0).turn(
            self.body,
            0.05 * walk + sweep * 0.14 + ride * 0.16,
            brush * 0.16,
            step.sin() * 0.05 * walk,
        );
        s.turn(self.cloak, 0.06 + walk * 0.12 + (time * 2.3).sin() * 0.025 + air * (0.42 + (time * 8.0).sin() * 0.09), 0.0, step.sin() * -0.05 * walk);
        let glance = (time * 0.7).sin().powi(3) * 0.35 * (1.0 - wave);
        s.turn(self.head, sweep * 0.12 - ride * 0.12 - wave * 0.08 + breath * 0.012, glance, wave * (time * 2.6).sin() * 0.09);
        s[self.lids].scale.y = if (time + 0.6).rem_euclid(3.7) < 0.14 { 0.15 } else { 1.0 };
        s.turn(self.tip, (time * 1.7).sin() * 0.05 - walk * 0.08 - air * (0.25 + (time * 9.0).sin() * 0.06), 0.0, (time * 2.1).sin() * 0.06 + step.sin() * 0.08 * walk);

        // le balai : bâton de marche, ou à deux mains pour balayer
        let grip = DVec3::new(lerp(-0.33, -0.14 + brush * 0.05, sweep), lerp(0.6, 0.62, sweep), lerp(0.18, 0.27, sweep));
        // en vol, il est couché sous elle, les poils derrière, et s'allonge pour qu'on le voie bien
        let grip = grip.lerp(DVec3::new(0.0, 0.29, 0.02), ride);
        let tilt = lerp(lerp(0.05 + step.sin() * 0.12 * walk, -0.45, sweep), PI / 2.0 - 0.2, ride);
        s.at(self.broom, grip.x, grip.y, grip.z).turn(self.broom, tilt, 0.0, lerp(0.06, brush * 0.4, sweep) * (1.0 - ride));
        s[self.broom].scale = DVec3::new(1.0 + ride * 0.35, 1.0 + ride * 0.75, 1.0 + ride * 0.35);
        let high = grip + s[self.broom].rotation * DVec3::new(0.0, 0.2, 0.0);
        let [left, right] = self.arms;
        let front = grip + s[self.broom].rotation * DVec3::new(0.0, 0.42, 0.0);
        aim(s, right, grip.lerp(front, ride));
        // l'autre bras pend et se balance, tient le haut du manche, ou salue
        let hang = DVec3::new(0.27, 0.53, -step.sin() * 0.16 * walk + 0.03);
        let hello = DVec3::new(0.4, 0.97 + (time * 7.5).sin() * 0.1, 0.1);
        aim(s, left, hang.lerp(high, sweep).lerp(hello, wave).lerp(front, ride));
    }
}

impl Witch {
    pub fn new(look: &mut Look, scene: &mut Scene, parent: NodeId) -> Self {
        let fig = Figure::new(look, scene, parent);
        // le vol commence et finit là où elle s'arrête sur le chemin
        let ground = DVec3::new(path_x(GATE), height(path_x(GATE), GATE) + 0.03, GATE);
        let mut route = vec![ground, ground + DVec3::new(0.45, 0.2, 0.1)];
        route.extend(FLIGHT.map(DVec3::from));
        route.extend([DVec3::new(-1.3, 1.4, 3.1), ground + DVec3::new(-0.45, 0.2, -0.05), ground]);
        let trail = (0..TRAIL)
            .map(|i| {
                let mut b = Builder::new();
                b.rock("glow", glow_color(["#ffd75e", "#c79bff", "#fff2c0"][i % 3], 1.8), 0.1, [0.0; 3], o());
                b.build(look, scene, parent, "étincelle")
            })
            .collect();

        Self { fig, route: CatmullRom::new(route, false), trail }
    }

    /// Lieu et orientation après la part `k` du vol.
    fn flight(&self, k: f64) -> (DVec3, DQuat) {
        let (a, b) = (self.route.at((k - 0.012).max(0.0)), self.route.at((k + 0.012).min(1.0)));
        let d = b - a;
        let yaw = d.x.atan2(d.z);
        let rise = clamp((d.y / d.x.hypot(d.z).max(1e-6)).atan(), -0.45, 0.45);
        // elle penche vers l'intérieur du virage
        let (e, f) = (self.route.at((k - 0.03).max(0.0)), self.route.at((k + 0.03).min(1.0)));
        let here = self.route.at(k);
        let (u, v) = (here - e, f - here);
        let bend = (u.z * v.x - u.x * v.z) / (u.length() * v.length()).max(1e-6);
        let edge = smooth(0.0, 0.06, k) * smooth(0.0, 0.06, 1.0 - k);
        (here, DQuat::from_rotation_y(yaw) * DQuat::from_rotation_x(-rise * edge) * DQuat::from_rotation_z(clamp(-bend * 0.8, -0.5, 0.5) * edge))
    }

    pub fn update(&self, s: &mut Scene, t: &Tick) {
        let time = t.time;
        s[self.fig.root].visible = t.age > 2.2;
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
        let back = smooth(FOOT, TURN, p) + smooth(UP, ROUND, p);
        let yaw = along + back * PI + wave * 0.65;
        let step = way * (GATE - DOOR) * 11.0;
        let pop = clamp01((t.age - 2.2) / 0.5) * SIZE;
        s.at(self.fig.root, x, height(x, z) + 0.03, z).turn(self.fig.root, 0.0, yaw, 0.0);
        s[self.fig.root].scale = DVec3::splat(pop);

        // --- vol : `ride` va de 0, à pied, à 1, sur le balai
        let ride = smooth(WAVE, MOUNT, p) * (1.0 - smooth(LAND, FOOT, p));
        let gone = |p: f64| cruise((p - MOUNT) / (LAND - MOUNT));
        let air = smooth(MOUNT, MOUNT + 2.0, p) * (1.0 - smooth(LAND - 2.0, LAND, p));
        if ride > 0.0 {
            let (at, facing) = self.flight(gone(p));
            let hop = (ride * PI).sin() * 0.18;
            let bob = (time * 2.7).sin() * 0.06 * air;
            let root = &mut s[self.fig.root];
            root.position = at + DVec3::Y * (hop + bob);
            root.rotation = root.rotation.slerp(facing, ride);
        }
        for (i, star) in self.trail.iter().enumerate() {
            // chacune marque un endroit où le balai est passé, et s'y éteint
            const LIFE: f64 = 1.5;
            let turn = (p / LIFE - i as f64 / TRAIL as f64).rem_euclid(1.0);
            let born = p - turn * LIFE;
            let lit = born > MOUNT + 0.6 && born < LAND - 0.8;
            s[*star].visible = lit && t.age > 2.2;
            if lit {
                let (at, facing) = self.flight(gone(born));
                let n = i as f64 * 2.4;
                let drift = DVec3::new(n.sin() * 0.16, 0.36 + (n * 1.7).cos() * 0.1 - turn * 0.5, -0.85);
                s[*star].position = at + facing * drift;
                s[*star].scale = DVec3::splat((1.0 - turn) * (0.7 + 0.3 * (time * 9.0 + n).sin()));
                s.turn(*star, time * 2.0 + n, time * 1.4, 0.0);
            }
        }

        self.fig.pose(s, &Pose { time, step, walk, sweep, wave, ride, air });
    }
}

/// Avance régulière, avec départ et arrivée en douceur.
fn cruise(k: f64) -> f64 {
    const RAMP: f64 = 0.16;
    let k = clamp01(k);
    let near = k.min(1.0 - k);
    let way = if near < RAMP { near * near / (2.0 * RAMP) } else { near - RAMP / 2.0 } / (1.0 - RAMP);
    if k < 0.5 { way } else { 1.0 - way }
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
        let parts = [w.fig.root, w.fig.body, w.fig.head, w.fig.cloak, w.fig.broom, w.fig.legs[0], w.fig.arms[0], w.fig.arms[1]];
        let mut was: Option<Vec<(DVec3, pixel_engine::glam::DQuat)>> = None;
        for i in 0..(ROUND * 1.2 * 60.0) as usize {
            let time = 45.0 + i as f64 / 60.0;
            w.update(&mut s, &Tick { time, dt: 1.0 / 60.0, age: 20.0, bob: 0.0, yaw: 0.0, held: false });
            let now: Vec<_> = parts.iter().map(|&n| (s[n].position, s[n].rotation)).collect();
            for (k, (a, b)) in was.iter().flatten().zip(&now).enumerate() {
                assert!(a.0.distance(b.0) < 0.08 && a.1.angle_between(b.1) < 0.12, "pièce {k} à {time:.2} s : {} {}", a.0.distance(b.0), a.1.angle_between(b.1));
            }
            was = Some(now);
        }
    }

    /// En vol, elle ne touche ni la maison, ni les arbres.
    #[test]
    fn flies_clear_of_everything() {
        let world = (super::super::META.build)();
        let scene = &world.stage.scene;
        let places = scene.world();
        let mut solid: Vec<DVec3> = vec![];
        for (i, n) in scene.nodes.iter().enumerate().filter(|(_, n)| n.name == "maison") {
            for m in &n.meshes {
                let stride = m.vertices.stride();
                solid.extend(m.vertices.data.chunks_exact(stride).map(|v| places[i].unwrap().transform_point3(DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64))));
            }
        }
        assert!(solid.len() > 1000);
        // boules de feuilles les plus en dehors
        let at = |s: Spot, [x, y, z]: [f64; 3], r| (DVec3::new(s.x + x, y, s.z + z), r);
        let mut trees = [([0.0, 5.0, 0.1], 0.75), ([0.0, 4.35, 0.0], 1.15), ([-0.95, 3.55, 0.35], 1.0), ([-0.65, 3.65, -0.85], 0.95), ([-1.55, 2.95, -0.25], 0.65), ([-0.1, 3.3, 1.1], 0.85)].map(|(p, r)| at(OAK, p, r)).to_vec();
        trees.extend([([0.0, 2.75, 0.0], 0.85), ([-0.6, 2.25, 0.25], 0.65), ([0.1, 2.25, 0.65], 0.55), ([0.6, 2.3, -0.2], 0.65)].map(|(p, r)| at(CHERRY, p, r)));
        let mut s = Scene::new();
        let w = Witch::new(&mut Look::new(), &mut s, Scene::ROOT);
        let mut worst: (f64, f64) = (9.0, 0.0);
        for i in 0..=400 {
            let k = i as f64 / 400.0;
            let (at, facing) = w.flight(k);
            // pieds, taille et chapeau
            for up in [0.15, 0.6, 1.2] {
                let p = at + facing * DVec3::new(0.0, up, 0.0);
                let d = solid.iter().map(|q| q.distance(p)).chain(trees.iter().map(|(c, r)| c.distance(p) - r)).fold(9.0, f64::min);
                if d < worst.0 {
                    worst = (d, k);
                }
            }
        }
        assert!(worst.0 > 0.45, "à {:.2} du décor, à {:.0} % du vol, en {}", worst.0, worst.1 * 100.0, w.flight(worst.1).0);
    }
}
