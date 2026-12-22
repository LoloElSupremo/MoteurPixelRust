//! Ce qui pousse et ce qui traîne : palmiers, cactus, herbes sèches et cailloux.

use super::kit::*;
use super::layout::*;
use super::walk::Block;
use pixel_engine::cel::shapes::{ink, rot, Builder, Opts};
use pixel_engine::geometry::{between, Geo};
use pixel_engine::glam::{DMat4, DVec3};

/// Côté des carreaux qui partagent la végétation : seuls ceux qui se voient sont dessinés.
const TILE: f64 = 9.0;

/// Palmiers de l'oasis et d'ailleurs : place et hauteur.
const PALMS: [([f64; 2], f64); 21] = [
    ([-8.9, 10.2], 3.6), ([-9.5, 12.6], 3.0), ([-8.2, 14.6], 3.9), ([-6.2, 16.6], 3.2), ([-3.0, 7.4], 3.7), ([-5.8, 7.9], 3.1),
    ([-0.2, 7.7], 3.0), ([-7.6, 9.0], 2.6), ([2.0, 15.9], 2.5), ([-0.6, 16.6], 2.9), ([3.3, 8.7], 2.6),
    ([-23.6, 21.6], 3.3), ([-9.4, 21.6], 3.1), ([-10.6, 11.4], 2.5), ([-21.4, 10.6], 2.9),
    ([25.6, 11.8], 3.0), ([13.6, 10.4], 2.7), ([24.6, 21.6], 2.4), ([-25.6, 15.6], 3.0), ([13.6, 23.4], 2.6), ([26.0, 17.0], 2.6),
];

struct Tiles(std::collections::BTreeMap<(i32, i32), Builder>);
impl Tiles {
    /// Le carreau qui contient ce point, prêt à dessiner autour de lui.
    fn at(&mut self, x: f64, z: f64, yaw: f64) -> &mut Builder {
        let cell = |v: f64| (v / TILE).floor() as i32;
        let b = self.0.entry((cell(x), cell(z))).or_default();
        b.m = DMat4::from_translation(DVec3::new(x, height(x, z), z)) * facing(yaw);
        b
    }
}

/// Un brin : un cône à cinq pans, car il y en a des milliers.
fn blade(b: &mut Builder, tone: &str, from: [f64; 3], to: [f64; 3]) {
    let (from, to) = (DVec3::from(from), DVec3::from(to));
    let l = from.distance(to);
    let g = Geo::cylinder_with(0.008, 0.036, l, 5, 1, true, 0.0, PI * 2.0);
    b.add(&g, "leaf", tone, Opts { p: ((from + to) * 0.5).into(), q: Some(between(DVec3::Y, (to - from) / l)), ..ink(0.5) });
}
pub fn sow(k: &mut Kit) {
    let mut r = Rng::new(23);
    let mut t = Tiles(Default::default());
    for ([x, z], h) in PALMS {
        let out = [x - LAKE_MID[0], z - LAKE_MID[1]];
        // ceux de la rive se penchent vers l'eau
        let near = water_d(x, z) < 3.0;
        let d = out[0].hypot(out[1]);
        let lean = if near { [-out[0] / d * 0.7, -out[1] / d * 0.7] } else { [r.next() - 0.5, r.next() - 0.5] };
        palm(t.at(x, z, 0.0), h, lean, &mut r);
        k.round(x, z, 0.24);
    }
    let clear = |k: &Kit, x: f64, z: f64, m: f64| {
        k.blocks.iter().all(|b| match *b {
            Block::Round([a, c], q) => (x - a).hypot(z - c) > q + m,
            Block::Square([a, c], [w, d]) => ((x - a).abs() - w).max((z - c).abs() - d) > m,
        })
    };
    let spot = |r: &mut Rng, m: f64| [(r.next() * 2.0 - 1.0) * (R - m), (r.next() * 2.0 - 1.0) * (R - m)];

    // --- cactus, loin des pistes et de l'eau
    let mut n = 0;
    for _ in 0..4000 {
        let [x, z] = spot(&mut r, 0.9);
        let lonely = noise(x * 0.16 + 5.0, z * 0.16 + 50.0) > 0.45;
        if n >= 64 || !lonely || road_d(x, z) < 0.8 || water_d(x, z) < 3.4 || site_d(x, z) < 0.3 || rock_d(x, z) < 0.6 || slope(x, z) > 0.6 || !clear(k, x, z, 0.9) {
            continue;
        }
        let yaw = r.next() * 6.0;
        let b = t.at(x, z, yaw);
        match n % 4 {
            0 => {
                saguaro(b, 1.1 + r.next() * 1.3, &mut r);
                k.round(x, z, 0.32);
            }
            1 | 2 => {
                barrel(b, [0.0, 0.0, 0.0], 1.0 + r.next() * 0.3);
                barrel(b, [0.5, 0.0, 0.25], 0.65);
                k.round(x, z, 0.36);
            }
            _ => {
                pear(b, &mut r);
                k.round(x, z, 0.36);
            }
        }
        n += 1;
    }
    // --- pierres, surtout au pied des falaises
    let mut n = 0;
    for _ in 0..6000 {
        let [x, z] = spot(&mut r, 0.6);
        let rock = rock_d(x, z);
        let foot = rock > 0.15 && rock < 1.5;
        if n >= 150 || !(foot || r.next() < 0.1) || rock < 0.15 || road_d(x, z) < 0.5 || water_d(x, z) < 0.3 || site_d(x, z) < 0.0 || !clear(k, x, z, 0.6) {
            continue;
        }
        let size = 0.14 + r.next().powi(2) * if foot { 0.55 } else { 0.4 };
        let turn = r.turn3();
        let b = t.at(x, z, 0.0);
        b.rock("stone", if foot { [c::ROCK, c::ROCK2, "#d99a6c"][n % 3] } else { ["#b9a4a0", "#d0b092", "#8d7f92"][n % 3] }, size, [0.0, size * 0.3, 0.0], rot(turn));
        if size > 0.3 {
            b.rock("stone", "#d9a67c", size * 0.45, [size * 1.1, size * 0.12, size * 0.4], rot(turn));
            k.round(x, z, size * 0.8);
        }
        n += 1;
    }
    // --- touffes : vertes et hautes près de l'eau, sèches ailleurs
    for _ in 0..2600 {
        let [x, z] = spot(&mut r, 0.4);
        let w = water_d(x, z);
        let lush = w > 0.15 && w < 2.6;
        if w < 0.15 || road_d(x, z) < 0.25 || paved_d(x, z) < 0.2 || rock_d(x, z) < 0.4 || slope(x, z) > 0.8 || !(lush || r.next() < 0.16) || !clear(k, x, z, 0.1) {
            continue;
        }
        let reed = lush && w < 0.8 && r.next() < 0.5;
        let b = t.at(x, z, r.next() * 3.0);
        let tall = if reed { 0.75 } else if lush { 0.32 } else { 0.24 };
        for i in -2..3 {
            let to = [i as f64 * 0.09, tall * (0.7 + r.next() * 0.6), (r.next() - 0.5) * 0.14];
            let tone = if lush { [c::LEAF, c::LEAF2][(i & 1) as usize] } else { ["#cfa65a", "#b58a4c"][(i & 1) as usize] };
            blade(b, tone, [i as f64 * 0.03, -0.03, 0.0], to);
            if reed && i == 0 {
                b.limb("wood", c::WOOD, to, [to[0], to[1] + 0.2, to[2]], [0.05; 2], ink(0.6));
            }
        }
    }
    // --- nénuphars
    for i in 0..13 {
        let a = i as f64 * 2.4;
        let q = 0.55 + 0.28 * (i as f64 * 1.7).sin().abs();
        let (x, z) = (LAKE_MID[0] + a.cos() * LAKE_R[0] * q, LAKE_MID[1] + a.sin() * LAKE_R[1] * q);
        if water_d(x, z) > -0.5 || deck(x, z).is_some() {
            continue;
        }
        let b = t.at(x, z, a);
        b.m = DMat4::from_translation(DVec3::new(x, WATER_Y + 0.03, z)) * facing(a);
        b.cyl("leaf", if i % 2 == 0 { c::LEAF } else { c::LEAF2 }, [0.3, 0.28, 0.04], O, ink(0.5));
        if i % 3 == 0 {
            for j in 0..6 {
                let (s, c) = (j as f64 * PI / 3.0).sin_cos();
                b.limb("flower", "#ffc4dc", [c * 0.03, 0.05, s * 0.03], [c * 0.13, 0.16, s * 0.13], [0.045, 0.02], ink(0.4));
            }
            b.ball("flower", c::GOLD, 0.05, [0.0, 0.1, 0.0], ink(0.0));
        }
    }
    for (_, b) in t.0 {
        let node = b.build(k.look, k.scene, k.root, "végétation", true);
        k.grown.push((node, 1.6));
    }
}
