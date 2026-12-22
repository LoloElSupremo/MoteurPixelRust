//! Forêts, rochers, buissons, fleurs et blés, semés selon le plan.

use super::layout::*;
use super::textures::{ramp as new, sprite as P};
use super::walk::Block;
use crate::garden::textures::{ramp, sprite as G};
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::builder::{o, seg, Builder, Opts};
use pixel_engine::pixel::foliage::{Leaf, Leaves, Sprite, Sprites};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};
use std::collections::BTreeMap;

/// Côté des carreaux de végétation.
pub const TILE: f64 = 7.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Oak,
    Birch,
    Pine,
    Maple,
    Cherry,
}
pub struct Tree {
    pub kind: Kind,
    pub x: f64,
    pub z: f64,
    pub s: f64,
}
pub struct Rock {
    pub x: f64,
    pub z: f64,
    pub s: f64,
}
/// Ce qui pousse et ce qui barre la route.
pub struct Wild {
    pub trees: Vec<Tree>,
    pub rocks: Vec<Rock>,
}

/// Rien de haut ici : un arbre planté devant une route la cacherait au regard.
fn hides(x: f64, z: f64) -> bool {
    [(0.0, 0.7), (1.3, 0.5), (2.5, 0.2)].iter().any(|(back, room)| road_d(x - back, z - back) < *room || site_d(x - back, z - back) < room * 0.6)
}
/// Devant la bouche du donjon et au pied de la rampe, la vue reste dégagée.
fn approach(x: f64, z: f64) -> bool {
    let [dx, dz] = cliff(DUNGEON, 2.4);
    (x - dx).hypot(z - dz) < 3.4 || (x - z).abs() < 5.4 && (-10.5..-5.5).contains(&((x + z) / 2.0))
}
fn open_field(x: f64, z: f64) -> bool {
    field_d(x, z) < 0.7 || field_d(x - 1.5, z - 1.5) < 0.2
}

pub fn scatter() -> Wild {
    let mut r = Rng::new(71);
    let mut trees = vec![];
    let mut rocks = vec![];
    let step = 1.55;
    let n = (R * 2.0 / step) as usize;
    for j in 0..n {
        for i in 0..n {
            let (x, z) = ((i as f64 + 0.15 + r.next() * 0.7) * step - R, (j as f64 + 0.15 + r.next() * 0.7) * step - R);
            let (dice, k, size) = (r.next(), r.next(), r.next());
            let edge = edge_d(x, z);
            // au fond, une vraie lisière ; devant, on garde la vue dégagée
            let back = (x + R).min(z + R);
            let front = (R - x).min(R - z);
            let wall = smooth(4.2, 1.5, back) * step_in(front, 1.2);
            let grove = smooth(0.52, 0.6, fbm(x * 0.17 + 12.0, z * 0.17 + 80.0)) * smooth(1.5, 5.0, front) * 0.85;
            let p = plateau_d(x, z);
            if edge < 0.6 || water_d(x, z) < 0.9 || p.abs() < 1.0 || hides(x, z) || approach(x, z) || open_field(x, z) || dice > wall.max(grove) {
                continue;
            }
            // chaque région a ses essences
            let north = x + z < 4.0;
            let kind = if p < 0.0 {
                if k < 0.85 { Kind::Pine } else { Kind::Maple }
            } else if north {
                if k < 0.34 { Kind::Birch } else if k < 0.6 { Kind::Oak } else if k < 0.78 { Kind::Maple } else { Kind::Pine }
            } else if k < 0.62 {
                Kind::Oak
            } else if k < 0.93 {
                Kind::Birch
            } else {
                Kind::Cherry
            };
            trees.push(Tree { kind, x, z, s: (0.85 + size * 0.4) * if wall > 0.6 { 1.12 } else { 1.0 } });
        }
    }
    for (x, z, kind, s) in [(8.6, 12.0, Kind::Cherry, 1.0), (17.4, 10.6, Kind::Oak, 1.35), (-8.6, -1.8, Kind::Oak, 1.3), (24.8, 11.6, Kind::Birch, 1.1), (10.4, 21.6, Kind::Birch, 0.9)] {
        trees.retain(|t| (t.x - x).hypot(t.z - z) > 1.7);
        trees.push(Tree { kind, x, z, s });
    }
    for _ in 0..620 {
        let (x, z) = ((r.next() * 2.0 - 1.0) * (R - 0.6), (r.next() * 2.0 - 1.0) * (R - 0.6));
        let (dice, big) = (r.next(), r.next());
        let foot = smooth(1.2, 0.5, (plateau_d(x, z) - 0.6).abs());
        let bank = smooth(0.9, 0.2, (water_d(x, z) - 0.3).abs());
        if dice > 0.05 + foot * 0.9 + bank * 0.35 || road_d(x, z) < 0.35 || deck(x, z).is_some() || site_d(x, z) < 0.3 || field_d(x, z) < 0.3 {
            continue;
        }
        let [dx, dz] = cliff(DUNGEON, 1.0);
        if (x - dx).hypot(z - dz) < 2.6 || trees.iter().any(|t: &Tree| (t.x - x).hypot(t.z - z) < 0.9) {
            continue;
        }
        rocks.push(Rock { x, z, s: 0.16 + big * big * if foot > 0.3 { 0.62 } else { 0.4 } });
    }
    Wild { trees, rocks }
}
fn step_in(v: f64, a: f64) -> f64 {
    if v > a { 1.0 } else { 0.0 }
}

impl Wild {
    pub fn blocks(&self) -> impl Iterator<Item = Block> + '_ {
        let trees = self.trees.iter().map(|t| Block::Round([t.x, t.z], 0.24 * t.s));
        trees.chain(self.rocks.iter().filter(|r| r.s > 0.3).map(|r| Block::Round([r.x, r.z], r.s * 0.85)))
    }
    /// Ombre peinte au sol sous les arbres.
    pub fn shade(&self, f: &mut Field) {
        for t in &self.trees {
            f.splat(t.x, t.z, 1.5 * t.s, 0.62);
        }
        for r in &self.rocks {
            f.splat(r.x, r.z, r.s * 2.0, 0.5);
        }
    }

    /// Un nœud par carreau, et son rang dans l'intro.
    /// `dead` : ne restent debout que les troncs des sapins, les autres arbres sont bâtis à part.
    pub fn build(&self, look: &mut Look, scene: &mut Scene, parent: NodeId, leaves: &mut Leaves, dead: bool) -> Vec<(NodeId, f64)> {
        let mut tiles: BTreeMap<(i32, i32), Builder> = BTreeMap::new();
        let key = |x: f64, z: f64| ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        let home = |(i, j): (i32, i32)| [(i as f64 + 0.5) * TILE, (j as f64 + 0.5) * TILE];
        let mut r = Rng::new(19);
        for t in self.trees.iter().filter(|t| !dead || t.kind == Kind::Pine) {
            let k = key(t.x, t.z);
            let b = tiles.entry(k).or_default();
            let at = [t.x, height(t.x, t.z), t.z];
            b.m = DMat4::from_translation(DVec3::new(at[0] - home(k)[0], at[1], at[2] - home(k)[1]));
            grow(b, leaves, t.kind, at, t.s, &mut r);
        }
        for s in &self.rocks {
            let k = key(s.x, s.z);
            let b = tiles.entry(k).or_default();
            b.m = DMat4::from_translation(DVec3::new(s.x - home(k)[0], height(s.x, s.z), s.z - home(k)[1]));
            let c = ["#a79fae", "#8f879c", "#b8aca8", "#a19599"][r.index(4)];
            if dead && s.s > 0.32 {
                // ces pierres-là ont des orbites : des têtes de géants, enfouies jusqu'aux joues
                b.m *= DMat4::from_rotation_y(PI / 4.0 + (s.x * 3.1).sin() * 0.5) * DMat4::from_rotation_x(-0.45);
                super::kit::skull(b, [0.0, s.s * 0.45, 0.0], 0.0, s.s * 6.2);
                continue;
            }
            b.rock("stone", c, s.s, [0.0, s.s * 0.35, 0.0], Opts { r: r.turn3(), s: [1.15, 0.9, 1.0], ..o() });
            if s.s > 0.4 {
                b.rock("stone", c, s.s * 0.55, [s.s * 0.9, s.s * 0.15, s.s * 0.4], Opts { r: r.turn3(), k: 0.92, ..o() });
            }
        }
        tiles
            .into_iter()
            .map(|(k, b)| {
                let g = b.build(look, scene, parent, "bois");
                let [x, z] = home(k);
                scene.at(g, x, 0.0, z);
                (g, 1.2 + (x.hypot(z) * 0.12).min(2.5))
            })
            .collect()
    }
}

/// Boules de feuillage d'un arbre large, puis d'un bouleau : place et rayon.
pub const ROUND_CROWN: [[f64; 4]; 5] = [[0.0, 2.85, 0.0, 0.92], [-0.75, 2.2, 0.2, 0.72], [0.7, 2.25, 0.35, 0.7], [0.15, 2.2, -0.75, 0.68], [-0.1, 2.0, 0.75, 0.6]];
pub const TALL_CROWN: [[f64; 4]; 4] = [[0.0, 3.3, 0.0, 0.56], [0.2, 2.65, 0.1, 0.62], [-0.25, 2.2, -0.05, 0.58], [0.2, 1.75, 0.2, 0.42]];

/// Un arbre, au repère `b.m` pour le bois et à `at` pour les feuilles.
fn grow(b: &mut Builder, leaves: &mut Leaves, kind: Kind, at: [f64; 3], s: f64, r: &mut Rng) {
    let delay = 1.4 + (at[0].hypot(at[2]) * 0.12).min(2.5);
    let (sin, cos) = (r.next() * 6.28).sin_cos();
    let mut blob = |b: &mut Builder, [x, y, z]: [f64; 3], rad: [f64; 3], ramp: usize, core: &str, density: f64, size: f64, tone: f64| {
        let p = [(x * cos - z * sin) * s, y * s, (x * sin + z * cos) * s];
        let rad = rad.map(|v| v * s);
        // à l'encre, une boule de feuillage est pleine
        if !leaves.noted {
            b.ball("flat", core, 1.0, p, Opts { s: rad.map(|v| v * 0.72), ..o() });
        }
        leaves.blob([at[0] + p[0], at[1] + p[1], at[2] + p[2]], rad, density / (s * s), None, Leaf { ramp, size: size * s.sqrt(), delay, tone, sway: 1.0 });
    };
    let trunk = |b: &mut Builder, c: &str, h: f64, r0: f64, r1: f64| {
        b.limb("bark", c, [0.0, -0.2, 0.0], [0.05 * s, h * s, 0.03 * s], [r0 * s, r1 * s], seg(7));
        for i in 0..4 {
            let (s1, c1) = (i as f64 * 1.6 + s * 9.0).sin_cos();
            b.limb("bark", c, [c1 * 0.05, 0.22 * s, s1 * 0.05], [c1 * 0.42 * s, -0.08, s1 * 0.42 * s], [r0 * 0.5 * s, 0.03], seg(4));
        }
    };
    match kind {
        Kind::Oak | Kind::Maple | Kind::Cherry => {
            let (ramp, core, bark) = match kind {
                Kind::Oak => (ramp::oak, "#2f6b45", "#8f6248"),
                Kind::Cherry => (ramp::cherry, "#d07a9f", "#7d5060"),
                _ => (new::RUST, "#a9502a", "#7a5648"),
            };
            trunk(b, bark, 1.7, 0.25, 0.14);
            for [x, y, z, q] in ROUND_CROWN {
                blob(b, [x, y, z], [q, q * 0.84, q], ramp, core, 88.0, 0.5, (y - 2.4) * 0.12);
            }
        }
        Kind::Birch => {
            trunk(b, "#efe6da", 2.7, 0.14, 0.07);
            for i in 0..5 {
                let y = (0.35 + i as f64 * 0.42) * s;
                b.cuboid("flat", "#4a3f48", [0.16 * s, 0.05, 0.1 * s], [0.03 * (i % 2) as f64, y, 0.09 * s], o());
            }
            let gold = r.next() > 0.6;
            let (ramp, core) = if gold { (new::GOLD, "#b88a2e") } else { (ramp::lime, "#5c9440") };
            for [x, y, z, q] in TALL_CROWN {
                blob(b, [x, y, z], [q, q * 1.0, q], ramp, core, 110.0, 0.42, (y - 2.5) * 0.12);
            }
        }
        Kind::Pine => {
            trunk(b, "#6e4c40", 1.4, 0.2, 0.12);
            for i in 0..5 {
                let k = i as f64 / 4.0;
                let q = lerp(1.02, 0.28, k);
                blob(b, [0.0, 0.95 + i as f64 * 0.68, 0.0], [q, 0.42, q], new::PINE, "#1f4d47", 118.0, 0.44, k * 0.2 - 0.12);
            }
        }
    }
}

/// Rien ne pousse là.
pub fn bare(x: f64, z: f64) -> bool {
    water_d(x, z) < 0.3
        || road_d(x, z) < 0.05
        || field_d(x, z) < 0.05
        || (x - ARENA.x).hypot(z - ARENA.z) < ARENA.r - 0.2
        || (x - HOUSE[0]).abs() < 2.15 && (z - HOUSE[1]).abs() < 1.7
        || [(&CAMP, 3.5), (&CROSS, 2.0), (&CIRCLE, 2.7), (&TOWER, 2.7)].iter().any(|(s, r)| (x - s.x).hypot(z - s.z) < *r)
        || WAYPOINTS.iter().any(|[a, b]| (x - a).hypot(z - b) < 1.25)
        || slope(x, z) > 1.1
}

/// Buissons, nappes de fleurs, hautes herbes, blés et roseaux.
pub fn sow(leaves: &mut Leaves, garden: &mut Sprites, plains: &mut Sprites, wheat: &mut Sprites) {
    let mut rng = Rng::new(31);
    let r = &mut rng;
    // buissons : en lisière et le long des routes
    for _ in 0..900 {
        let (x, z) = ((r.next() * 2.0 - 1.0) * (R - 0.5), (r.next() * 2.0 - 1.0) * (R - 0.5));
        let (rd, dice, tint) = (road_d(x, z), r.next(), r.next());
        let near = smooth(2.6, 0.9, rd) * 0.12 + smooth(1.8, 0.5, edge_d(x, z)) * 0.8 + 0.05;
        if dice > near || rd < 0.5 || water_d(x, z) < 0.5 || site_d(x, z) < 0.4 || field_d(x, z) < 0.5 || plateau_d(x, z).abs() < 0.6 {
            continue;
        }
        let s = 0.28 + r.next() * 0.24;
        let (y, delay) = (height(x, z), 1.3 + (x.hypot(z) * 0.1).min(2.4));
        let heath = plateau_d(x, z) < 0.0;
        let ramp = if heath && tint < 0.6 { new::HEATHER } else if tint < 0.4 { ramp::bush } else if tint < 0.7 { ramp::lime } else { ramp::hedge };
        leaves.blob([x, y + s * 0.55, z], [s, s * 0.82, s], 85.0, Some(y + 0.04), Leaf { ramp, size: 0.36, sway: 0.5, delay, tone: 0.0 });
        leaves.blob([x, y + s * 0.5, z], [s * 0.7, s * 0.55, s * 0.7], 50.0, Some(y), Leaf { ramp, size: 0.4, sway: 0.3, delay, tone: -0.35 });
    }

    let grounded = |x: f64, z: f64| [x, height(x, z) - 0.02, z];
    // une nappe par espèce : elles se lisent mieux qu'un semis régulier
    for _ in 0..430 {
        let (cx, cz) = ((r.next() * 2.0 - 1.0) * (R - 1.0), (r.next() * 2.0 - 1.0) * (R - 1.0));
        let high = plateau_d(cx, cz) < 0.0;
        let wood = fbm(cx * 0.17 + 12.0, cz * 0.17 + 80.0) > 0.55;
        let mine = r.next();
        let (own, id, size) = if wood {
            [(false, G::fern, 0.6), (false, G::mushroom, 0.36), (false, G::bluebell, 0.46)][r.index(3)]
        } else if high {
            [(true, P::THISTLE, 0.6), (false, G::lavender, 0.58), (true, P::CLOVER, 0.4)][r.index(3)]
        } else if mine < 0.55 {
            [(true, P::POPPY, 0.52), (true, P::CORNFLOWER, 0.5), (true, P::CLOVER, 0.42)][r.index(3)]
        } else {
            [(false, G::daisy, 0.46), (false, G::buttercup, 0.44), (false, G::tulip, 0.5), (false, G::lavender, 0.6)][r.index(4)]
        };
        let (rad, n) = (0.5 + r.next() * 1.1, 6 + r.index(16));
        for _ in 0..n {
            let (a, q) = (r.next() * 6.28, r.next().sqrt() * rad);
            let (x, z) = (cx + a.cos() * q, cz + a.sin() * q);
            if edge_d(x, z) < 0.15 || bare(x, z) || road_d(x, z) < 0.2 {
                continue;
            }
            let size = size * (0.85 + r.next() * 0.3);
            if own { &mut *plains } else { &mut *garden }.add(grounded(x, z), id, size, Sprite { sway: if id == G::mushroom && !own { 0.0 } else { 1.0 }, ..Default::default() });
        }
    }
    // hautes herbes blondes, là où le sol est sec
    for _ in 0..9000 {
        let (x, z) = ((r.next() * 2.0 - 1.0) * (R - 0.2), (r.next() * 2.0 - 1.0) * (R - 0.2));
        let dry = fbm(x * 0.16 + 60.0, z * 0.16 + 40.0) + smooth(5.0, 0.0, water_d(x, z)) * -0.25;
        let tuft = noise(x * 0.8 + 3.0, z * 0.8 + 90.0);
        if dry * 0.7 + tuft * 0.4 < 0.54 || bare(x, z) || road_d(x, z) < 0.35 || site_d(x, z) < 0.0 {
            continue;
        }
        let id = if r.next() > 0.5 { P::TALL } else { P::TALL2 };
        plains.add(grounded(x, z), id, 0.62 + tuft * 0.35 + r.next() * 0.12, Sprite { sway: 1.3, ..Default::default() });
    }
    // blés : l'un mûr, l'autre à moitié moissonné
    for (k, [cx, cz, w, d]) in FIELDS.into_iter().enumerate() {
        let mut z = cz - d + 0.12;
        while z < cz + d - 0.08 {
            let mut x = cx - w + 0.12;
            while x < cx + w - 0.08 {
                let (px, pz) = (x + (r.next() - 0.5) * 0.16, z + (r.next() - 0.5) * 0.12);
                let lane = (px - cx).abs() < 0.3 && k == 0;
                if !lane && road_d(px, pz) > 0.1 {
                    let cut = k == 1 && px > cx - 0.2 + (z * 1.7).sin() * 0.3;
                    let id = if cut { P::STUBBLE } else if r.next() > 0.5 { P::WHEAT } else { P::WHEAT2 };
                    wheat.add(grounded(px, pz), id, if cut { 0.42 } else { 0.86 + r.next() * 0.22 }, Sprite { sway: if cut { 0.0 } else { 1.4 }, ..Default::default() });
                }
                x += 0.26;
            }
            z += 0.34;
        }
    }
    // roseaux et nénuphars
    for _ in 0..7000 {
        let (x, z) = ((r.next() * 2.0 - 1.0) * (R - 0.4), (r.next() * 2.0 - 1.0) * (R - 0.4));
        let w = water_d(x, z);
        if !(-0.3..=0.16).contains(&w) || deck(x, z).is_some() || road_d(x, z) < 0.5 || noise(x * 0.6 + 7.0, z * 0.6) < 0.5 {
            continue;
        }
        garden.add([x, height(x, z).max(WATER_Y - 0.04), z], G::reed, 0.74 + r.next() * 0.34, Sprite::default());
    }
}

/// Feuilles de nénuphar sur le lac.
pub fn lilies(b: &mut Builder, sprites: &mut Sprites) {
    let mut r = Rng::new(12);
    for _ in 0..90 {
        let (x, z) = (-25.2 + r.next() * 11.0, 11.0 + r.next() * 9.0);
        let w = water_d(x, z);
        if !(-1.5..-0.4).contains(&w) || deck(x, z).is_some() || noise(x * 0.5, z * 0.5) < 0.45 {
            continue;
        }
        let s = 0.15 + r.next() * 0.12;
        b.add(&pixel_engine::geometry::Geo::cylinder_with(s, s, 0.03, 10, 1, false, r.next() * 6.0, 5.6), "flat", "#6cb55a", Opts { p: [x, WATER_Y + 0.02, z], ..o() });
        if r.next() > 0.7 {
            sprites.add([x, WATER_Y + 0.03, z], G::lily, 0.42, Sprite { sway: 0.1, ..Default::default() });
        }
    }
}
