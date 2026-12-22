//! L'atelier du désert : pose un objet sur le sable et retient ce qui l'accompagne.

use super::layout::*;
use super::walk::{floor, Block};
use pixel_engine::cel::shapes::{at, ink, o, rot, size, Builder, Opts};
use pixel_engine::cel::Look;
use pixel_engine::geometry::{CatmullRom, Geo};
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::Lamp;

pub const SIDES: [f64; 2] = [-1.0, 1.0];
pub const O: [f64; 3] = [0.0; 3];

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
    pub look: &'a Look,
    pub scene: &'a mut Scene,
    pub root: NodeId,
    pub r: Rng,
    pub blocks: Vec<Block>,
    pub lamps: Vec<Lamp>,
    /// D'où sort de la fumée.
    pub smokes: Vec<[f64; 3]>,
    /// Objets qui poussent pendant l'intro.
    pub grown: Vec<(NodeId, f64)>,
    /// Étoffes qui claquent au vent, avec leur lacet.
    pub flags: Vec<(NodeId, f64)>,
    pub chests: Vec<Chest>,
    pub waypoints: Vec<Waypoint>,
}

/// Repère à l'origine, tourné de `yaw` : l'avant est vers +z quand il est nul, vers +x à un quart de tour.
pub fn facing(yaw: f64) -> DMat4 {
    DMat4::from_rotation_y(yaw)
}

impl<'a> Kit<'a> {
    pub fn new(look: &'a Look, scene: &'a mut Scene, root: NodeId) -> Self {
        Self { look, scene, root, r: Rng::new(8), blocks: vec![], lamps: vec![], smokes: vec![], grown: vec![], flags: vec![], chests: vec![], waypoints: vec![] }
    }
    /// Pose au sol ce que `draw` bâtit autour de l'origine.
    pub fn put(&mut self, name: &str, [x, z]: [f64; 2], yaw: f64, draw: impl FnOnce(&mut Builder)) -> NodeId {
        let mut b = Builder::new();
        b.m = facing(yaw);
        draw(&mut b);
        let node = b.build(self.look, self.scene, self.root, name, true);
        self.stand(node, [x, z]);
        node
    }
    pub fn stand(&mut self, node: NodeId, [x, z]: [f64; 2]) {
        self.scene.at(node, x, floor(x, z), z);
        self.grown.push((node, 1.5 + (x.hypot(z) * 0.1).min(2.6)));
    }
    pub fn group(&mut self, parent: NodeId, name: &str, [x, y, z]: [f64; 3]) -> NodeId {
        let g = self.scene.group(parent, name);
        self.scene.at(g, x, y, z);
        g
    }
    /// Pièce mobile accrochée à une autre.
    pub fn part(&mut self, parent: NodeId, name: &str, [x, y, z]: [f64; 3], draw: impl FnOnce(&mut Builder)) -> NodeId {
        let mut b = Builder::new();
        draw(&mut b);
        let node = b.build(self.look, self.scene, parent, name, true);
        self.scene.at(node, x, y, z);
        node
    }
    pub fn round(&mut self, x: f64, z: f64, r: f64) {
        self.blocks.push(Block::Round([x, z], r));
    }
    /// Rectangle tourné de `yaw`, couvert de disques.
    pub fn bar(&mut self, [x, z]: [f64; 2], yaw: f64, w: f64, d: f64) {
        let q = w.min(d).max(0.12);
        let n = |half: f64| ((half - q).max(0.0) * 2.0 / (q * 1.2)).ceil() as i32;
        let (nw, nd) = (n(w), n(d));
        let (sin, cos) = yaw.sin_cos();
        let on = |i: i32, n: i32, half: f64| if n == 0 { 0.0 } else { (i as f64 / n as f64 * 2.0 - 1.0) * (half - q).max(0.0) };
        for i in 0..=nw {
            for j in 0..=nd {
                let (a, b) = (on(i, nw, w), on(j, nd, d));
                self.round(x + a * cos + b * sin, z - a * sin + b * cos, q);
            }
        }
    }
    pub fn lamp(&mut self, color: &'static str, power: f64, reach: f64, [x, y, z]: [f64; 3]) {
        self.lamps.push(Lamp { color, power, reach, at: [x, floor(x, z) + y, z] });
    }

    /// Feu de camp cerclé de pierres.
    pub fn campfire(&mut self, [x, z]: [f64; 2], k: f64) {
        let turns: Vec<_> = (0..9).map(|_| self.r.turn3()).collect();
        self.put("feu", [x, z], 0.0, |b| {
            for (i, t) in turns.into_iter().enumerate() {
                let (s, c) = (i as f64 / 9.0 * PI * 2.0).sin_cos();
                b.rock("stone", if i % 2 == 1 { c::ROCK2 } else { "#8d7f92" }, 0.15 * k, [c * 0.48 * k, 0.06, s * 0.48 * k], rot(t));
            }
            for i in 0..5 {
                let (s, c) = (i as f64 / 5.0 * PI * 2.0 + 0.3).sin_cos();
                b.limb("wood", c::WOOD2, [c * 0.36 * k, 0.05, s * 0.36 * k], [0.0, 0.34 * k, 0.0], [0.06 * k, 0.05 * k], o());
            }
            b.fire("#ff7a2e", 0.95 * k, [0.0, 0.1, 0.0], 1.0);
            b.fire("#ffb648", 0.6 * k, [0.14 * k, 0.1, 0.1 * k], 0.0);
        });
        self.lamp(c::EMBER, 0.9, 5.0 * k, [x, 0.9, z]);
        self.smokes.push([x, floor(x, z) + 1.0 * k, z]);
        self.round(x, z, 0.55 * k);
    }
    /// Vasque de feu sur pied.
    pub fn brazier(&mut self, [x, z]: [f64; 2], h: f64, flame: &'static str) {
        self.put("vasque", [x, z], 0.0, |b| {
            b.cyl("stone", c::STONE2, [0.26, 0.2, 0.2], [0.0, 0.1, 0.0], o());
            b.cyl("stone", c::STONE, [0.12, 0.1, h], [0.0, h / 2.0, 0.0], o());
            b.lathe("gold", c::GOLD2, &[[0.001, 0.0], [0.16, 0.02], [0.32, 0.2], [0.34, 0.26], [0.26, 0.24], [0.001, 0.18]], Opts { p: [0.0, h - 0.04, 0.0], steps: Some(0), ..o() });
            b.fire(flame, 0.75, [0.0, h + 0.14, 0.0], 1.0);
        });
        self.lamp(flame, 0.7, 3.8, [x, h + 0.6, z]);
        self.round(x, z, 0.26);
    }
    /// Lanterne de verre pendue à un poteau.
    pub fn lantern(&mut self, [x, z]: [f64; 2], yaw: f64) {
        self.put("lanterne", [x, z], yaw, |b| {
            b.limb("wood", c::WOOD, [0.0, 0.0, 0.0], [0.0, 1.75, 0.0], [0.065, 0.05], o());
            b.tube("wood", c::WOOD2, &[[0.0, 1.5, 0.0], [0.0, 1.78, 0.2], [0.0, 1.72, 0.46]], [0.04, 0.03], o());
            b.rock("stone", c::STONE2, 0.18, [0.0, 0.04, 0.0], o());
            hung(b, [0.0, 1.62, 0.46], c::GOLD);
        });
        self.lamp(c::EMBER, 0.6, 3.2, [x + yaw.sin() * 0.45, 1.35, z + yaw.cos() * 0.45]);
        self.round(x, z, 0.1);
    }

    pub fn chest(&mut self, at: [f64; 2], yaw: f64) {
        let node = self.put("coffre", at, yaw, |b| {
            b.cuboid("wood", c::WOOD, [0.82, 0.42, 0.52], [0.0, 0.22, 0.0], Opts { round: 0.18, ..o() });
            for x in [-0.27, 0.27] {
                b.cuboid("gold", c::GOLD, [0.1, 0.45, 0.56], [x, 0.22, 0.0], ink(0.5));
            }
        });
        let f = facing(yaw);
        // l'or brille quand le couvercle se lève
        let gold = self.part(node, "or", [0.0, 0.42, 0.0], |b| {
            b.m = f;
            for i in 0..11 {
                let k = i as f64;
                let tone = if i % 3 > 0 { c::GOLD } else { "#fff0a8" };
                b.ball("glow", tone, 0.085, [(k - 5.0) * 0.062, 0.02 + (k * 1.9).sin().abs() * 0.05, (k * 2.4).sin() * 0.14], ink(0.4));
            }
            b.halo(c::GOLD, 1.1, [0.0, 0.15, 0.0]);
        });
        let (sin, cos) = yaw.sin_cos();
        let hinge = self.group(node, "charnière", [-0.26 * sin, 0.43, -0.26 * cos]);
        self.scene.turn(hinge, 0.0, yaw, 0.0);
        let lid = self.part(hinge, "couvercle", O, |b| {
            let half = Geo::sphere_with(0.27, 18, 8, 0.0, PI * 2.0, 0.0, PI / 2.0);
            b.add(&half, "wood", c::WOOD3, Opts { p: [0.0, 0.0, 0.26], s: [1.55, 0.85, 1.0], ..o() });
            b.cuboid("wood", c::WOOD3, [0.82, 0.12, 0.52], [0.0, 0.04, 0.26], o());
            for x in [-0.27, 0.27] {
                b.cuboid("gold", c::GOLD, [0.1, 0.22, 0.56], [x, 0.08, 0.26], ink(0.5));
            }
            b.cuboid("gold", "#fff0a8", [0.15, 0.18, 0.07], [0.0, -0.01, 0.53], ink(0.6));
        });
        self.round(at[0], at[1], 0.4);
        self.chests.push(Chest { at, lid, gold });
    }

    pub fn waypoint(&mut self, at: [f64; 2]) {
        let node = self.put("borne", at, 0.4, |b| {
            b.cyl("stone", c::STONE2, [1.1, 1.02, 0.18], [0.0, 0.06, 0.0], o());
            b.cyl("stone", c::STONE3, [0.84, 0.78, 0.16], [0.0, 0.2, 0.0], o());
            for i in 0..4 {
                let a = i as f64 * PI / 2.0;
                b.within(self::at(a.sin() * 0.92, 0.1, a.cos() * 0.92, a), |b| {
                    b.cuboid("stone", c::STONE, [0.24, 0.8, 0.2], [0.0, 0.4, 0.0], Opts { taper: 0.7, ..o() });
                    b.cuboid("glow", c::MAGIC, [0.07, 0.3, 0.05], [0.0, 0.42, 0.09], ink(0.0));
                });
            }
        });
        let ring = self.part(node, "anneau", [0.0, 0.31, 0.0], |b| {
            b.add(&Geo::torus(0.56, 0.035, 8, 40, PI * 2.0), "glow", c::MAGIC, rot([PI / 2.0, 0.0, 0.0]));
            for i in 0..8 {
                let a = i as f64 / 8.0 * PI * 2.0;
                b.cuboid("glow", "#d9fbff", [0.05, 0.03, if i % 2 == 0 { 0.2 } else { 0.1 }], [a.sin() * 0.36, 0.0, a.cos() * 0.36], rot([0.0, a, 0.0]));
            }
        });
        let gem = self.part(node, "gemme", [0.0, 1.2, 0.0], |b| {
            let tip = |y: f64| DVec3::new(0.0, y, 0.0);
            let side = |i: usize| DVec3::new((i as f64 * PI / 2.0).cos() * 0.2, 0.0, (i as f64 * PI / 2.0).sin() * 0.2);
            let v: Vec<_> = (0..4).flat_map(|i| [side(i), tip(0.42), side(i + 1), side(i + 1), tip(-0.42), side(i)]).collect();
            b.add(&Geo::triangles(&v), "crystal", c::MAGIC, Opts { sharp: true, shine: Some(0.75), ..ink(0.7) });
            b.halo(c::MAGIC, 1.3, O);
        });
        self.lamp(c::MAGIC, 0.8, 3.6, [at[0], 1.1, at[1]]);
        self.waypoints.push(Waypoint { at, gem, ring });
    }

    /// Bannière à deux pointes au bout d'un mât.
    pub fn banner(&mut self, at: [f64; 2], h: f64, tones: [&'static str; 2]) {
        let node = self.put("mât", at, 0.0, |b| {
            b.limb("wood", c::WOOD2, O, [0.0, h, 0.0], [0.055, 0.04], o());
            b.ball("gold", c::GOLD, 0.09, [0.0, h + 0.06, 0.0], o());
        });
        let flag = self.part(node, "étoffe", [0.0, h - 0.38, 0.0], |b| {
            b.add(&cloth(1.15, 0.66, 0.06), "cloth", tones[0], ink(0.8));
            b.add(&cloth(1.0, 0.2, 0.07), "cloth", tones[1], ink(0.0));
        });
        self.flags.push((flag, 0.72));
        self.round(at[0], at[1], 0.1);
    }
    /// Jarres, sacs et caisses en vrac.
    pub fn goods(&mut self, [x, z]: [f64; 2], yaw: f64) {
        self.put("marchandises", [x, z], yaw, |b| {
            for (p, s, a) in [([0.0, 0.28, 0.0], 0.56, 0.2), ([0.03, 0.74, 0.0], 0.38, 0.7)] {
                b.cuboid("wood", c::WOOD3, [s; 3], p, Opts { round: 0.1, ..rot([0.0, a, 0.0]) });
                for y in SIDES {
                    b.cuboid("wood", c::WOOD, [s + 0.05, 0.08, s + 0.05], [p[0], p[1] + y * s * 0.36, p[2]], Opts { r: [0.0, a, 0.0], ..ink(0.5) });
                }
            }
            jar(b, [0.62, 0.0, 0.1], 0.8, c::CLAY2);
            jar(b, [0.45, 0.0, 0.55], 0.6, c::TEAL);
            for (p, tone) in [([-0.5, 0.17, 0.34], "#e8d3a8"), ([-0.16, 0.16, 0.6], "#d9b98a")] {
                b.ball("cloth", tone, 0.24, p, size([1.0, 0.85, 1.0]));
                b.ball("cloth", tone, 0.08, [p[0], p[1] + 0.23, p[2]], o());
            }
        });
        self.round(x, z, 0.7);
    }
    /// Lézarde et tapis : un tapis à franges posé au sol.
    pub fn rug(&mut self, [x, z]: [f64; 2], yaw: f64, [w, d]: [f64; 2], tones: [&'static str; 3]) {
        self.put("tapis", [x, z], yaw, |b| {
            b.cuboid("cloth", tones[0], [w, 0.05, d], [0.0, 0.05, 0.0], ink(0.5));
            b.cuboid("cloth", tones[1], [w * 0.82, 0.05, d * 0.78], [0.0, 0.062, 0.0], ink(0.0));
            b.cuboid("cloth", tones[0], [w * 0.7, 0.05, d * 0.6], [0.0, 0.072, 0.0], ink(0.0));
            for i in 0..3 {
                let k = (i as f64 - 1.0) * w * 0.22;
                b.cuboid("cloth", tones[2], [w * 0.13, 0.05, w * 0.13], [k, 0.082, 0.0], Opts { r: [0.0, PI / 4.0, 0.0], ..ink(0.0) });
            }
            for s in SIDES {
                for i in 0..7 {
                    b.cuboid("cloth", tones[1], [0.14, 0.03, 0.04], [s * (w / 2.0 + 0.06), 0.04, (i as f64 / 6.0 - 0.5) * d * 0.88], ink(0.0));
                }
            }
        });
    }
}

// ------------------------------------------------------------------ formes

/// Jarre ventrue.
pub fn jar(b: &mut Builder, p: [f64; 3], k: f64, tone: &str) {
    let pts = [[0.001, 0.0], [0.15, 0.0], [0.27, 0.26], [0.22, 0.5], [0.11, 0.6], [0.15, 0.7], [0.1, 0.7], [0.001, 0.62]];
    b.lathe("clay", tone, &pts, Opts { p, s: [k; 3], seg: 20, ..o() });
    b.add(&Geo::torus(0.265, 0.018, 6, 24, PI * 2.0), "clay", c::STONE3, Opts { p: [p[0], p[1] + 0.3 * k, p[2]], r: [PI / 2.0, 0.0, 0.0], s: [k; 3], ..ink(0.0) });
}
/// Petite lanterne pendue par le haut.
pub fn hung(b: &mut Builder, [x, y, z]: [f64; 3], tone: &str) {
    b.cyl("iron", c::DARK, [0.05, 0.12, 0.08], [x, y - 0.08, z], o());
    b.ball("glow", tone, 0.12, [x, y - 0.22, z], Opts { s: [1.0, 1.15, 1.0], ..ink(0.7) });
    b.cyl("iron", c::DARK, [0.09, 0.05, 0.06], [x, y - 0.36, z], o());
    b.halo(tone, 0.9, [x, y - 0.22, z]);
}
/// Ferme une bande dont la section a quatre côtés : `rows` de quatre points.
fn sheath(rows: &[[DVec3; 4]]) -> Geo {
    let mut v = vec![];
    for w in rows.windows(2) {
        for k in 0..4 {
            let n = (k + 1) % 4;
            let (a, b, c, d) = (w[0][k], w[0][n], w[1][k], w[1][n]);
            v.extend([a, b, c, b, d, c]);
        }
    }
    let (f, l) = (rows[0], rows[rows.len() - 1]);
    v.extend([f[0], f[2], f[1], f[0], f[3], f[2], l[0], l[1], l[2], l[0], l[2], l[3]]);
    Geo::triangles(&v)
}
/// Pan d'étoffe accroché à son bord gauche, découpé en queue d'aronde.
pub fn cloth(w: f64, h: f64, t: f64) -> Geo {
    let rows: Vec<_> = (0..=8)
        .map(|i| {
            let k = i as f64 / 8.0;
            let (x, z) = (k * w, (k * 5.5).sin() * 0.07 * k.sqrt());
            let half = h / 2.0 * (1.0 - k * 0.25);
            let p = |y: f64, d: f64| DVec3::new(x, y, z + d);
            [p(-half, -t / 2.0), p(half, -t / 2.0), p(half, t / 2.0), p(-half, t / 2.0)]
        })
        .collect();
    sheath(&rows)
}
/// Longue feuille pliée le long de sa nervure ; `jag` la découpe comme une palme.
pub fn leaf(path: &[[f64; 3]], wide: f64, jag: f64, n: usize) -> Geo {
    let k = CatmullRom::new(path.iter().map(|p| DVec3::from(*p)).collect(), false);
    let rows: Vec<_> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let p = k.at(t);
            let side = k.tangent_at(t).cross(DVec3::Y).normalize_or_zero();
            let up = side.cross(k.tangent_at(t)).normalize_or_zero();
            let w = wide * (t * 1.15 + 0.12).min(1.0) * (1.0 - t.powi(3)).max(0.04) * if i % 2 == 1 { 1.0 } else { 1.0 - jag };
            let e = wide * 0.09 * (1.0 - t * 0.7);
            [p - side * w - up * w * 0.4, p + up * e, p + side * w - up * w * 0.4, p - up * e]
        })
        .collect();
    sheath(&rows)
}
/// Palmier dattier, le pied à l'origine.
pub fn palm(b: &mut Builder, h: f64, lean: [f64; 2], r: &mut Rng) {
    let top = [lean[0], h, lean[1]];
    let bend = [lean[0] * 0.28, h * 0.5, lean[1] * 0.28];
    b.tube("wood", c::WOOD, &[[0.0, -0.1, 0.0], bend, top], [0.19, 0.12], o());
    let k = CatmullRom::new([[0.0, -0.1, 0.0], bend, top].map(DVec3::from).to_vec(), false);
    let n = (h / 0.34) as usize;
    for i in 1..n {
        let t = i as f64 / n as f64;
        let p = k.at(t);
        let q = lerp(0.215, 0.145, t);
        b.cyl("wood", if i % 2 == 0 { c::WOOD3 } else { "#a87850" }, [q, q * 0.8, 0.11], p.into(), ink(0.5));
    }
    let turn = r.next() * 6.0;
    let count = 10;
    for i in 0..count {
        let a = turn + i as f64 / count as f64 * PI * 2.0 + (r.next() - 0.5) * 0.3;
        let (s, c) = a.sin_cos();
        let l = 1.45 + r.next() * 0.45;
        let up = if i % 2 == 0 { 0.5 } else { 0.22 };
        let p = |k: f64, y: f64| [top[0] + c * l * k, top[1] + y, top[2] + s * l * k];
        let tone = [c::LEAF, c::LEAF2, c::LEAF3][i % 3];
        b.add(&leaf(&[p(0.0, 0.0), p(0.38, up), p(0.78, up * 0.55 - 0.05), p(1.08, -0.55)], 0.27, 0.42, 14), "leaf", tone, ink(0.75));
    }
    for i in 0..5 {
        let (s, c) = (i as f64 * 1.3 + turn).sin_cos();
        b.ball("fruit", if i % 2 == 0 { "#c8603a" } else { "#e08a3c" }, 0.12, [top[0] + c * 0.2, top[1] - 0.16, top[2] + s * 0.2], o());
    }
}
/// Cactus candélabre.
pub fn saguaro(b: &mut Builder, h: f64, r: &mut Rng) {
    let w = 0.2 + h * 0.03;
    b.limb("leaf", c::CACTUS, [0.0, -0.1, 0.0], [0.0, h, 0.0], [w, w * 0.88], o());
    let turn = r.next() * 1.6 - 0.8;
    let mut tops = vec![[0.0, h + w * 0.85, 0.0]];
    for (i, s) in SIDES.into_iter().enumerate() {
        let (y, l) = (h * (0.36 + r.next() * 0.16 + i as f64 * 0.08), h * (0.28 + r.next() * 0.16));
        let p = |q: f64, y: f64| [s * q * turn.cos(), y, -s * q * turn.sin()];
        b.tube("leaf", c::CACTUS, &[p(0.1, y), p(w + 0.3, y + 0.05), p(w + 0.4, y + 0.3), p(w + 0.4, y + 0.2 + l)], [w * 0.66, w * 0.6], o());
        tops.push([p(w + 0.4, 0.0)[0], y + 0.2 + l + w * 0.55, p(w + 0.4, 0.0)[2]]);
    }
    // les côtes, en traits plus sombres
    for i in 0..7 {
        let (s, c) = (i as f64 / 7.0 * PI * 2.0).sin_cos();
        b.limb("leaf", c::CACTUS2, [c * w * 0.94, 0.05, s * w * 0.94], [c * w * 0.84, h * 0.98, s * w * 0.84], [0.028, 0.02], ink(0.0));
    }
    for (i, p) in tops.into_iter().enumerate() {
        if i != 1 {
            b.ball("flower", "#ff8fa8", 0.1, p, size([1.2, 0.7, 1.2]));
            b.ball("flower", c::GOLD, 0.045, [p[0], p[1] + 0.06, p[2]], ink(0.0));
        }
    }
}
/// Cactus en boule, fleuri.
pub fn barrel(b: &mut Builder, [x, y, z]: [f64; 3], k: f64) {
    b.ball("leaf", c::CACTUS2, 0.34 * k, [x, y + 0.24 * k, z], size([1.0, 0.95, 1.0]));
    for i in 0..9 {
        let (s, c) = (i as f64 / 9.0 * PI * 2.0).sin_cos();
        b.ball("leaf", c::CACTUS, 0.3 * k, [x + c * 0.075 * k, y + 0.24 * k, z + s * 0.075 * k], Opts { s: [c.abs() * 0.8 + 0.22, 1.02, s.abs() * 0.8 + 0.22], ..ink(0.0) });
    }
    b.ball("flower", "#ff9a6a", 0.1 * k, [x, y + 0.57 * k, z], size([1.3, 0.7, 1.3]));
}
/// Figuier de Barbarie : des raquettes empilées.
pub fn pear(b: &mut Builder, r: &mut Rng) {
    let mut paddles = vec![([0.0, 0.3, 0.0], 0.34, 0.0)];
    for i in 0..5 {
        let side = SIDES[i % 2];
        let k = 0.22 + r.next() * 0.07;
        paddles.push(([side * (0.2 + r.next() * 0.2), 0.66 + r.next() * 0.34, (r.next() - 0.5) * 0.2], k, -side * (0.3 + r.next() * 0.4)));
    }
    for (i, (p, k, a)) in paddles.into_iter().enumerate() {
        b.ball("leaf", if i % 2 == 0 { c::CACTUS } else { "#74b478" }, k, p, Opts { s: [0.78, 1.1, 0.3], r: [0.0, r.next() - 0.5, a], ..o() });
        if i > 1 {
            b.ball("fruit", "#e0506a", 0.07, [p[0] - a.sin() * k, p[1] + k * 1.05, p[2]], o());
        }
    }
}
/// Colonne : socle, fût et chapiteau en lotus. `broken` : seulement le bas.
pub fn column(b: &mut Builder, [x, y, z]: [f64; 3], h: f64, k: f64, broken: bool) {
    b.cyl("stone", c::STONE2, [0.42 * k, 0.4 * k, 0.2], [x, y + 0.1, z], o());
    let n = ((h - 0.2) / 0.55).round().max(1.0) as usize;
    let q = (h - 0.2) / n as f64;
    for i in 0..n {
        let tone = if i % 2 == 0 { c::STONE } else { c::STONE3 };
        let lean = if broken && i == n - 1 { [0.12, 0.0, 0.16] } else { O };
        b.cyl("stone", tone, [0.31 * k, 0.295 * k, q + 0.02], [x, y + 0.2 + q * (i as f64 + 0.5), z], rot(lean));
    }
    if !broken {
        b.lathe("stone", c::TEAL, &[[0.001, 0.0], [0.27, 0.0], [0.33, 0.14], [0.52, 0.34], [0.001, 0.36]], Opts { p: [x, y + h, z], s: [k, 1.0, k], ..o() });
        b.cuboid("stone", c::STONE3, [0.9 * k, 0.18, 0.9 * k], [x, y + h + 0.42, z], o());
    }
}
/// Obélisque à pointe d'or, avec ses signes.
pub fn obelisk(b: &mut Builder, [x, y, z]: [f64; 3], h: f64) {
    b.cuboid("stone", c::STONE2, [0.95, 0.26, 0.95], [x, y + 0.12, z], o());
    b.cuboid("stone", c::STONE, [0.62, h, 0.62], [x, y + 0.2 + h / 2.0, z], Opts { taper: 0.72, round: 0.08, ..o() });
    b.within(at(x, y + 0.2 + h, z, 0.0), |b| pyramidion(b, 0.225, 0.42, c::GOLD));
    for i in 0..5 {
        let t = 0.2 + i as f64 * 0.15;
        let q = 0.31 * lerp(1.0, 0.72, t) + 0.005;
        let (w, tall) = [(0.26, 0.05), (0.09, 0.2), (0.2, 0.14), (0.24, 0.05), (0.12, 0.14)][i];
        for (px, pz, a) in [(0.0, q, 0.0), (q, 0.0, PI / 2.0)] {
            b.cuboid("paint", "#8d5f58", [w, tall, 0.03], [x + px, y + 0.2 + h * t, z + pz], Opts { r: [0.0, a, 0.0], ..ink(0.0) });
        }
    }
}
/// Petite pyramide à quatre pans, posée à l'origine.
pub fn pyramidion(b: &mut Builder, half: f64, h: f64, tone: &str) {
    let k = [[-half, -half], [-half, half], [half, half], [half, -half]].map(|[x, z]| DVec3::new(x, 0.0, z));
    let tip = DVec3::new(0.0, h, 0.0);
    let mut v: Vec<_> = (0..4).flat_map(|i| [k[i], k[(i + 1) % 4], tip]).collect();
    v.extend([k[0], k[2], k[1], k[0], k[3], k[2]]);
    b.add(&Geo::triangles(&v), "gold", tone, Opts { sharp: true, ..o() });
}
