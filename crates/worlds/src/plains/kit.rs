//! L'atelier des lieux : pose un objet sur le sol et retient ce qui l'accompagne.

use super::air::{Glints, Plume};
use super::ink::Mood;
use super::layout::*;
use super::truth;
use super::walk::{floor, Block};
use pixel_engine::color::glow_color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::builder::{lantern, o, rot, seg, Builder, Opts};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::Lamp;

pub const SIDES: [f64; 2] = [-1.0, 1.0];
pub const STONE: [&str; 4] = ["#a59ca6", "#8d8494", "#b5adb4", "#9a90a0"];
pub const WOOD: &str = "#9a6446";
pub const WOOD_L: &str = "#b98156";
pub const WOOD_D: &str = "#704636";
pub const IRON: &str = "#46364a";
pub const GOLD: &str = "#ffcf5a";

/// Un coffre s'ouvre à l'approche du héros.
pub struct Chest {
    pub at: [f64; 2],
    pub lid: NodeId,
    pub gold: NodeId,
}
/// Une borne de voyage : éteinte tant que le héros ne l'a pas touchée.
pub struct Waypoint {
    pub at: [f64; 2],
    pub gem: NodeId,
    pub ring: NodeId,
}

pub struct Kit<'a> {
    pub look: &'a mut Look,
    pub scene: &'a mut Scene,
    pub root: NodeId,
    pub r: Rng,
    pub blocks: Vec<Block>,
    pub lamps: Vec<Lamp>,
    pub plumes: Vec<Plume>,
    pub glints: Vec<Glints>,
    /// Objets qui poussent pendant l'intro.
    pub grown: Vec<(NodeId, f64)>,
    pub flames: Vec<NodeId>,
    /// Étoffes qui claquent au vent, avec leur lacet.
    pub flags: Vec<(NodeId, f64)>,
    pub chests: Vec<Chest>,
    pub waypoints: Vec<Waypoint>,
    /// Humeur de la version dessinée ; `None` en pixel art.
    pub mood: Option<Mood>,
}

/// Tourne vers +x quand `yaw` vaut un quart de tour, vers +z quand il est nul.
pub fn spin(x: f64, y: f64, z: f64, yaw: f64) -> DMat4 {
    DMat4::from_translation(DVec3::new(x, y, z)) * DMat4::from_rotation_y(yaw)
}
pub fn upright() -> Opts {
    Opts { turn: true, ..o() }
}
pub fn lying(n: usize) -> Opts {
    Opts { r: [PI / 2.0, 0.0, 0.0], ..seg(n) }
}
pub fn sized(s: [f64; 3]) -> Opts {
    Opts { s, ..o() }
}

impl<'a> Kit<'a> {
    pub fn new(look: &'a mut Look, scene: &'a mut Scene, root: NodeId) -> Self {
        Self { look, scene, root, r: Rng::new(8), blocks: vec![], lamps: vec![], plumes: vec![], glints: vec![], grown: vec![], flames: vec![], flags: vec![], chests: vec![], waypoints: vec![], mood: None }
    }
    /// La plaine morte : ce qui vivait est usé, déchiré ou parti.
    pub fn dead(&self) -> bool {
        self.mood == Some(Mood::Dark)
    }
    /// La plaine claire, qui cache cinq indices de ce que l'autre avoue.
    pub fn hints(&self) -> bool {
        self.mood == Some(Mood::Bright)
    }
    /// Sur la plaine morte, un liseré clair détache de la nuit ce qui compte pour le joueur.
    pub fn lined(&mut self, on: bool) {
        let on = on && self.dead();
        if let Some(r) = &mut self.look.redraw {
            r.lined = on;
        }
    }
    /// Pose au sol ce qui a été bâti autour de l'origine.
    pub fn put(&mut self, name: &str, [x, z]: [f64; 2], b: Builder) -> NodeId {
        let node = b.build(self.look, self.scene, self.root, name);
        self.stand(node, [x, z]);
        node
    }
    pub fn stand(&mut self, node: NodeId, [x, z]: [f64; 2]) {
        self.scene.at(node, x, floor(x, z), z);
        self.grown.push((node, 1.5 + (x.hypot(z) * 0.1).min(2.6)));
    }
    /// Pièce mobile d'un objet déjà posé.
    pub fn part(&mut self, parent: NodeId, name: &str, [x, y, z]: [f64; 3], b: Builder) -> NodeId {
        let node = b.build(self.look, self.scene, parent, name);
        self.scene.at(node, x, y, z);
        node
    }
    pub fn round(&mut self, x: f64, z: f64, r: f64) {
        self.blocks.push(Block::Round([x, z], r));
    }
    pub fn square(&mut self, x: f64, z: f64, w: f64, d: f64) {
        self.blocks.push(Block::Square([x, z], [w, d]));
    }
    pub fn lamp(&mut self, color: &'static str, power: f64, reach: f64, [x, y, z]: [f64; 3]) {
        self.lamps.push(Lamp { color, power, reach, at: [x, floor(x, z) + y, z] });
    }
    pub fn glint(&mut self, n: usize, color: &'static str, [x, y, z]: [f64; 3], spread: [f64; 3]) {
        self.glints.push(Glints(n, color, [x, floor(x, z) + y, z], spread));
    }

    /// Flammes à la hauteur `y` d'un objet, avec leur lumière.
    pub fn flame(&mut self, node: NodeId, [x, y, z]: [f64; 3], k: f64, tones: [&'static str; 3]) {
        let mut b = Builder::new();
        if self.mood.is_some() {
            b.fire(tones[0], 0.8 * k, [0.0, -0.05, 0.0]).fire(tones[1], 0.5 * k, [0.12 * k, -0.03, 0.12 * k]);
            let f = self.part(node, "flammes", [x, y, z], b);
            return self.flames.push(f);
        }
        for (i, (c, power)) in tones.into_iter().zip([1.7, 2.2, 2.8]).enumerate() {
            let q = k * (1.0 - i as f64 * 0.27);
            b.add(&Geo::cone(0.24 * q, 0.7 * q, 6), "glow", glow_color(c, power), Opts { p: [0.0, 0.3 * q, 0.02 * i as f64], ..o() });
            if i < 2 {
                b.add(&Geo::cone(0.14 * q, 0.42 * q, 5), "glow", glow_color(c, power), Opts { p: [0.17 * q, 0.17 * q, 0.08 * q], ..rot([0.2, 0.0, -0.25]) });
                b.add(&Geo::cone(0.13 * q, 0.36 * q, 5), "glow", glow_color(c, power), Opts { p: [-0.15 * q, 0.15 * q, 0.11 * q], ..rot([0.2, 0.0, 0.3]) });
            }
        }
        let f = self.part(node, "flammes", [x, y, z], b);
        self.flames.push(f);
    }
    /// Feu de camp cerclé de pierres.
    pub fn campfire(&mut self, [x, z]: [f64; 2], k: f64) -> NodeId {
        let mut b = Builder::new();
        for i in 0..9 {
            let a = i as f64 / 9.0 * PI * 2.0;
            let turn = self.r.turn3();
            b.rock("stone", STONE[i % 4], 0.13 * k, [a.cos() * 0.42 * k, 0.05, a.sin() * 0.42 * k], rot(turn));
        }
        if self.dead() {
            b = Builder::new();
            truth::hearth(&mut b, k);
        }
        for i in 0..if self.dead() { 0 } else { 5 } {
            let a = i as f64 / 5.0 * PI * 2.0 + 0.3;
            b.limb("bark", "#6e4636", [a.cos() * 0.36 * k, 0.03, a.sin() * 0.36 * k], [0.0, 0.34 * k, 0.0], [0.055 * k, 0.05 * k], seg(6));
        }
        b.cyl("glow", glow_color("#ff6a2a", 1.4), [0.26 * k, 0.2 * k, 0.05], [0.0, 0.03, 0.0], seg(9));
        let node = self.put("feu", [x, z], b);
        self.flame(node, [0.0, 0.1, 0.0], k, ["#ff6a26", "#ffa63c", "#fff0a8"]);
        self.lamp("#ff9d45", 9.0 * k, 5.5 * k, [x, 0.9, z]);
        let base = floor(x, z);
        self.plumes.push(Plume([x, base + 0.7 * k, z], 0.62 * k as f32, ["#8d8494", "#d9ccd0"]));
        self.glint((7.0 * k) as usize, "#ffc86a", [x, 1.0 * k, z], [0.4, 0.6, 0.4]);
        self.round(x, z, 0.5 * k);
        node
    }
    /// Brasero sur pied.
    pub fn brazier(&mut self, [x, z]: [f64; 2], h: f64, tones: [&'static str; 3], light: &'static str) {
        let mut b = Builder::new();
        b.cyl("stone", STONE[1], [0.24, 0.17, 0.2], [0.0, 0.08, 0.0], seg(8));
        b.cyl("stone", STONE[0], [0.12, 0.1, h], [0.0, h / 2.0, 0.0], seg(8));
        b.cyl("flat", IRON, [0.12, 0.3, 0.24], [0.0, h + 0.06, 0.0], seg(8));
        b.cyl("glow", glow_color(tones[0], 1.4), [0.22, 0.24, 0.04], [0.0, h + 0.17, 0.0], seg(8));
        if self.dead() {
            truth::brazier(&mut b, h);
        }
        let node = self.put("brasero", [x, z], b);
        self.flame(node, [0.0, h + 0.14, 0.0], 0.85, tones);
        self.lamp(light, 5.0, 4.6, [x, h + 0.7, z]);
        self.round(x, z, 0.26);
    }
    /// Lanterne pendue à un poteau, tournée de `yaw`.
    pub fn lantern(&mut self, [x, z]: [f64; 2], yaw: f64) {
        let mut b = Builder::new();
        b.m = spin(0.0, 0.0, 0.0, yaw);
        b.cuboid("wood", WOOD, [0.11, 1.8, 0.11], [0.0, 0.85, 0.0], upright());
        b.cuboid("wood", WOOD_L, [0.09, 0.09, 0.62], [0.0, 1.66, 0.22], o());
        b.limb("wood", WOOD_D, [0.0, 1.32, 0.03], [0.0, 1.62, 0.32], [0.035, 0.035], seg(4));
        b.rock("stone", STONE[1], 0.17, [0.0, 0.02, 0.0], o());
        lantern(&mut b, [0.0, 1.36, 0.45], 1.2);
        if self.dead() {
            b = Builder::new();
            b.m = spin(0.0, 0.0, 0.0, yaw);
            truth::lamp_post(&mut b);
        }
        self.put("lanterne", [x, z], b);
        self.lamp("#ffb45a", 3.6, 3.8, [x + yaw.sin() * 0.45, 1.35, z + yaw.cos() * 0.45]);
        self.round(x, z, 0.1);
    }

    /// Clôture de planches le long d'une ligne.
    pub fn fence(&mut self, line: &[[f64; 2]], c: [&'static str; 2]) {
        for w in line.windows(2) {
            let ([ax, az], [bx, bz]) = (w[0], w[1]);
            let len = (bx - ax).hypot(bz - az);
            let n = (len / 0.95).round().max(1.0);
            let at = |i: f64| [lerp(ax, bx, i / n), lerp(az, bz, i / n)];
            let mid = at(n / 2.0);
            let base = floor(mid[0], mid[1]);
            let p = |i: f64, y: f64| {
                let [x, z] = at(i);
                [x - mid[0], height(x, z) - base + y, z - mid[1]]
            };
            let mut b = Builder::new();
            for i in 0..=n as usize {
                let i = i as f64;
                let h = 0.72 + self.r.next() * 0.1;
                let lean = (self.r.next() - 0.5) * 0.12;
                if self.dead() {
                    truth::picket(&mut b, p(i, h / 2.0 - 0.06), h, lean, i as usize + (ax * 3.0).abs() as usize);
                } else {
                    b.cuboid("wood", c[0], [0.12, h, 0.12], p(i, h / 2.0 - 0.06), Opts { r: [lean, (bx - ax).atan2(bz - az), lean], ..upright() });
                }
                if i < n {
                    for y in [0.24, 0.5] {
                        b.limb("wood", c[1], p(i, y + (self.r.next() - 0.5) * 0.05), p(i + 1.0, y), [0.045, 0.04], seg(4));
                    }
                }
            }
            self.put("clôture", mid, b);
            for i in 0..=(len / 0.4) as usize {
                let t = i as f64 * 0.4 / len;
                self.round(lerp(ax, bx, t), lerp(az, bz, t), 0.06);
            }
        }
    }

    pub fn chest(&mut self, at: [f64; 2], yaw: f64) {
        self.lined(true);
        let mut b = Builder::new();
        b.m = spin(0.0, 0.0, 0.0, yaw);
        b.cuboid("wood", "#a4553a", [0.74, 0.36, 0.48], [0.0, 0.18, 0.0], o());
        for x in [-0.3, 0.3] {
            b.cuboid("flat", GOLD, [0.09, 0.38, 0.51], [x, 0.18, 0.0], o());
        }
        b.cuboid("flat", "#e0a53c", [0.78, 0.07, 0.52], [0.0, 0.03, 0.0], o());
        if self.dead() {
            truth::maw(&mut b);
        }
        let node = self.put("coffre", at, b);
        // l'or brille quand le couvercle se lève
        let mut b = Builder::new();
        b.m = spin(0.0, 0.0, 0.0, yaw);
        b.cuboid("glow", glow_color("#ffd45a", 1.7), [0.62, 0.06, 0.36], [0.0, 0.0, 0.0], o());
        for i in 0..7 {
            b.ball("glow", glow_color(["#ffd45a", "#fff0a8"][i % 2], 1.9), 0.07, [(i as f64 - 3.0) * 0.085, 0.05, (i as f64 * 2.4).sin() * 0.1], o());
        }
        if self.dead() {
            b = Builder::new();
            b.m = spin(0.0, 0.0, 0.0, yaw);
            truth::maw_gold(&mut b);
        }
        let gold = self.part(node, "or", [0.0, 0.36, 0.0], b);
        let mut b = Builder::new();
        let half = Geo::cylinder_with(0.25, 0.25, 0.74, 8, 1, false, 0.0, PI);
        let turn = Opts { r: [0.0, 0.0, PI / 2.0], ..o() };
        b.add(&half, "wood", "#b5623f", Opts { p: [0.0, 0.0, 0.24], ..turn.clone() });
        for x in [-0.3, 0.3] {
            b.add(&Geo::cylinder_with(0.27, 0.27, 0.09, 8, 1, false, 0.0, PI), "flat", GOLD, Opts { p: [x, 0.0, 0.24], ..turn.clone() });
        }
        if self.dead() {
            truth::maw_lid(&mut b);
        } else {
            b.cuboid("flat", "#fff0a8", [0.13, 0.17, 0.06], [0.0, -0.02, 0.51], o());
        }
        let hinge = self.scene.group(node, "charnière");
        self.scene.at(hinge, -0.24 * yaw.sin(), 0.36, -0.24 * yaw.cos()).turn(hinge, 0.0, yaw, 0.0);
        let lid = self.part(hinge, "couvercle", [0.0; 3], b);
        self.glint(4, "#ffe79a", [at[0], 0.6, at[1]], [0.4, 0.3, 0.3]);
        self.round(at[0], at[1], 0.38);
        self.chests.push(Chest { at, lid, gold });
        self.lined(false);
    }

    pub fn waypoint(&mut self, at: [f64; 2]) {
        let mut b = Builder::new();
        b.cyl("stone", STONE[1], [1.02, 0.95, 0.16], [0.0, 0.04, 0.0], seg(12));
        b.cyl("stone", STONE[2], [0.78, 0.72, 0.14], [0.0, 0.17, 0.0], seg(12));
        for i in 0..4 {
            let a = i as f64 * PI / 2.0;
            let (x, z) = (a.cos() * 0.86, a.sin() * 0.86);
            b.cyl("stone", STONE[0], [0.13, 0.09, 0.62], [x, 0.36, z], seg(5));
            b.cuboid("glow", glow_color("#4fe0f0", 1.6), [0.07, 0.16, 0.07], [x * 0.93, 0.48, z * 0.93], rot([0.0, -a, 0.0]));
        }
        if self.dead() {
            truth::waypoint(&mut b);
        }
        let node = self.put("borne", at, b);
        let mut b = Builder::new();
        b.add(&Geo::torus(0.52, 0.035, 5, 20, PI * 2.0), "glow", glow_color("#5ff0ff", 1.9), rot([PI / 2.0, 0.0, 0.0]));
        for i in 0..6 {
            let a = i as f64 / 6.0 * PI * 2.0;
            b.cuboid("glow", glow_color("#b5fbff", 1.9), [0.05, 0.03, 0.16], [a.cos() * 0.34, 0.0, a.sin() * 0.34], rot([0.0, a, 0.0]));
        }
        let ring = self.part(node, "anneau", [0.0, 0.27, 0.0], b);
        let mut b = Builder::new();
        for (y, turn, c, k) in [(0.17, 0.0, "#b5fbff", 1.9), (-0.17, PI, "#2fb6d8", 1.5)] {
            b.add(&Geo::cone(0.2, 0.36, 4), "glow", glow_color(c, k), Opts { p: [0.0, y, 0.0], ..rot([turn, 0.0, 0.0]) });
        }
        let gem = self.part(node, "gemme", [0.0, 1.2, 0.0], b);
        self.lamp("#4fe6ff", 5.5, 4.6, [at[0], 1.1, at[1]]);
        self.glint(8, "#b5fbff", [at[0], 0.9, at[1]], [0.7, 0.7, 0.7]);
        self.waypoints.push(Waypoint { at, gem, ring });
    }

    /// Bannière au bout d'un mât.
    pub fn banner(&mut self, at: [f64; 2], h: f64, c: [&'static str; 2]) {
        let mut b = Builder::new();
        b.cuboid("wood", WOOD_D, [0.09, h, 0.09], [0.0, h / 2.0, 0.0], upright());
        b.ball("flat", GOLD, 0.09, [0.0, h + 0.05, 0.0], o());
        let node = self.put("mât", at, b);
        let mut b = Builder::new();
        for i in 0..5 {
            let x = 0.12 + i as f64 * 0.19;
            let tall = 0.62 - i as f64 * 0.09;
            b.cuboid("flat", c[(i / 2) % 2], [0.2, tall, 0.035], [x, 0.0, (i as f64 * 1.3).sin() * 0.05], o());
        }
        if self.dead() {
            b = Builder::new();
            truth::flag(&mut b);
        }
        let flag = self.part(node, "étoffe", [0.0, h - 0.4, 0.0], b);
        self.flags.push((flag, 0.72));
        self.round(at[0], at[1], 0.1);
    }

    /// Caisses et tonneaux en vrac.
    pub fn crates(&mut self, [x, z]: [f64; 2]) {
        let mut b = Builder::new();
        for (p, s, a) in [([0.0, 0.26, 0.0], 0.52, 0.2), ([0.56, 0.2, 0.16], 0.4, -0.3), ([0.06, 0.7, 0.02], 0.36, 0.6)] {
            b.cuboid("wood", "#c08a58", [s; 3], p, rot([0.0, a, 0.0]));
            for y in SIDES {
                b.cuboid("wood", WOOD, [s + 0.04, 0.07, s + 0.04], [p[0], p[1] + y * s * 0.42, p[2]], rot([0.0, a, 0.0]));
            }
        }
        b.cyl("wood", "#a86f48", [0.22, 0.22, 0.56], [-0.36, 0.28, 0.42], Opts { turn: true, ..seg(10) });
        for y in [0.14, 0.42] {
            b.cyl("flat", "#5a5468", [0.24, 0.24, 0.05], [-0.36, y, 0.42], seg(10));
        }
        if self.dead() {
            truth::crates(&mut b);
        }
        self.put("caisses", [x, z], b);
        self.round(x + 0.1, z + 0.12, 0.58);
    }
}

/// Un crâne, tourné de `yaw`.
pub fn skull(b: &mut Builder, [x, y, z]: [f64; 3], yaw: f64, k: f64) {
    let was = b.m;
    b.m *= spin(x, y, z, yaw) * DMat4::from_scale(DVec3::splat(k));
    b.ball("flat", "#f0e4cc", 0.15, [0.0, 0.03, 0.0], sized([0.92, 0.9, 1.05]));
    b.cuboid("flat", "#d9c9b0", [0.15, 0.1, 0.12], [0.0, -0.1, 0.07], o());
    for s in SIDES {
        b.ball("flat", "#2c1f35", 0.045, [s * 0.06, 0.02, 0.125], o());
    }
    b.m = was;
}
/// Un corbeau perché.
pub fn crow(b: &mut Builder, [x, y, z]: [f64; 3], yaw: f64) {
    let was = b.m;
    b.m *= spin(x, y, z, yaw);
    b.ball("flat", "#15121c", 0.12, [0.0, 0.12, 0.0], Opts { r: [-0.5, 0.0, 0.0], ..sized([0.75, 0.8, 1.5]) });
    b.ball("flat", "#15121c", 0.08, [0.0, 0.25, 0.12], o());
    b.add(&Geo::cone(0.03, 0.13, 5), "flat", IRON, Opts { p: [0.0, 0.24, 0.23], ..rot([PI / 2.0, 0.0, 0.0]) });
    b.cuboid("flat", "#15121c", [0.08, 0.03, 0.2], [0.0, 0.03, -0.2], rot([-0.5, 0.0, 0.0]));
    for s in SIDES {
        b.cuboid("glow", glow_color("#ff3a2a", 1.5), [0.02, 0.025, 0.025], [s * 0.065, 0.27, 0.15], o());
    }
    b.m = was;
}
