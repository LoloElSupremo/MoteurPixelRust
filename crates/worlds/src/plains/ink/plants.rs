//! La végétation à l'encre. Elle pousse exactement là où la plaine en pixel art avait semé la sienne :
//! chaque boule de feuilles devient un nuage de feuillage cerné, chaque sprite une vraie plante.

use super::{palette, Mood};
use crate::garden::textures::{sprite as G, RAMPS};
use crate::plains::flora::{bare, Kind, Tree, TILE};
use crate::plains::layout::*;
use crate::plains::textures::{ramp, ramps, sprite as P};
use crate::plains::truth;
use pixel_engine::cel::crop::{sow, Crop, Item};
use pixel_engine::cel::shapes::{ink, o, Builder, Mould, Opts};
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::foliage::{Leaves, Planted, Sprites};
use pixel_engine::scene::{NodeId, Scene};
use std::collections::BTreeMap;

const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0 };
const LEAFY: Crop = Crop { leafy: 1.0, shadow: true, thin: false, tile: TILE, reach: 1.6 };
const HERB: Crop = Crop { leafy: 0.0, shadow: false, thin: true, tile: TILE, reach: 1.4 };
const TREE: Crop = Crop { leafy: 0.0, shadow: true, thin: false, tile: TILE, reach: 5.5 };

fn mould(draw: impl FnOnce(&mut Builder)) -> Mould {
    let mut b = Builder::new();
    draw(&mut b);
    b.mould()
}
/// Quand un lieu pousse : du milieu vers les bords.
fn delay(x: f64, z: f64) -> f64 {
    1.4 + (x.hypot(z) * 0.12).min(2.5)
}

// ------------------------------------------------------------------ feuillages

/// Boule de feuillage : des bosses rondes serrées les unes contre les autres.
fn puff(seed: u32) -> Mould {
    let mut r = Rng::new(seed);
    let bumps: Vec<(DVec3, f64)> = (0..17)
        .map(|i| {
            // une spirale répartit les bosses sans trou ni rangée
            let y = 1.0 - (i as f64 + 0.5) / 17.0 * 2.0;
            let a = i as f64 * 2.399963 + r.next() * 0.5;
            let q = (1.0 - y * y).sqrt();
            (DVec3::new(a.cos() * q, y, a.sin() * q), 0.5 + r.next() * 0.16)
        })
        .collect();
    let mut g = Geo::sphere(1.0, 26, 18);
    for p in &mut g.pos {
        let v = DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64).normalize();
        // la bosse la plus haute dans cette direction
        let up = bumps.iter().map(|(c, w)| 1.0 - (v.distance(*c) / w).powi(2)).fold(0.0, f64::max);
        let k = 0.84 + up.max(0.0).sqrt() * 0.22;
        *p = (v * k).as_vec3().into();
    }
    g.compute_normals();
    mould(|b| {
        b.add(&g, "leaf", WHITE, Opts { sharp: true, ink: Some(1.0), ..o() });
    })
}
/// Étage de sapin : une jupe festonnée. Haillon et trous sur la plaine morte.
fn skirt(dead: bool, seed: u32) -> Mould {
    let mut r = Rng::new(seed);
    let teeth = 11;
    let cut: Vec<f64> = (0..teeth).map(|_| if dead { 0.5 + r.next() * 0.6 } else { 0.92 + r.next() * 0.16 }).collect();
    let mut g = Geo::lathe(&[[0.001, -0.35], [0.5, -0.5], [1.0, -0.95], [0.97, -0.72], [0.62, 0.1], [0.3, 0.85], [0.001, 1.35]], teeth * 4);
    for p in &mut g.pos {
        let [x, y, z] = p.map(|v| v as f64);
        let a = (z.atan2(x) / (PI * 2.0) + 1.0) * teeth as f64;
        let tooth = (a.fract() - 0.5).abs() * 2.0;
        let far = smooth(0.35, 1.0, x.hypot(z));
        let k = 1.0 - (1.0 - cut[a as usize % teeth] * (1.0 - tooth.powi(2) * if dead { 0.6 } else { 0.24 })) * far;
        *p = [(x * k) as f32, (y - (1.0 - tooth) * far * 0.28) as f32, (z * k) as f32];
    }
    g.compute_normals();
    mould(|b| {
        b.add(&g, "leaf", WHITE, Opts { sharp: true, ink: Some(1.0), ..o() });
    })
}
/// Ronces : des arceaux noirs et leurs épines.
fn bramble(seed: u32) -> Mould {
    let mut r = Rng::new(seed);
    mould(|b| {
        for i in 0..7 {
            let a = i as f64 * 0.9 + r.next() * 0.6;
            let (s, c) = a.sin_cos();
            let (l, h) = (0.8 + r.next() * 0.7, 0.7 + r.next() * 0.9);
            let pts = [[-c * 0.15, -0.6, -s * 0.15], [c * l * 0.3, h * 0.6, s * l * 0.3], [c * l * 0.8, h * 0.75, s * l * 0.8], [c * l * 1.25, -0.1 - r.next() * 0.4, s * l * 1.25]];
            b.tube("wood", "#2a2329", &pts, [0.075, 0.03], Opts { steps: Some(7), ..ink(0.4) });
            for k in 0..3 {
                let t = 0.3 + k as f64 * 0.22;
                let p = [c * l * t * 1.1, h * (0.62 + 0.12 * (t * 3.0).sin()), s * l * t * 1.1];
                b.limb("wood", "#3a3138", p, [p[0] + (r.next() - 0.5) * 0.3, p[1] + 0.22, p[2] + (r.next() - 0.5) * 0.3], [0.035, 0.006], ink(0.3));
            }
        }
    })
}
/// Arbre mort : un tronc tordu, des doigts qui griffent le ciel. `tall` : un bouleau, blême et mince.
fn bones(seed: u32, tall: bool) -> Mould {
    #[allow(clippy::too_many_arguments)]
    fn grow(b: &mut Builder, r: &mut Rng, c: &'static str, from: DVec3, dir: DVec3, l: f64, w: f64, deep: usize) {
        // la branche se tord en chemin
        let side = DVec3::new(r.next() - 0.5, r.next() * 0.3, r.next() - 0.5) * l * 0.55;
        let mid = from + dir * l * 0.5 + side;
        let to = from + dir * l + side * 0.3;
        let steps = [5, 6, 8, 10][deep.min(3)];
        b.tube("wood", c, &[from.into(), mid.into(), to.into()], [w, w * 0.55], Opts { steps: Some(steps), ..ink((w * 7.0).clamp(0.3, 1.0)) });
        if deep == 0 {
            return;
        }
        let n = 2 + r.index(2);
        for i in 0..n {
            let a = i as f64 / n as f64 * PI * 2.0 + r.next() * 1.6;
            let out = DVec3::new(a.cos(), 0.25 + r.next() * 0.5, a.sin());
            let next = (dir * 0.75 + out * (0.65 + r.next() * 0.35)).normalize();
            let at = if i == 0 { to } else { mid.lerp(to, 0.3 + r.next() * 0.6) };
            let l = l * (0.6 + r.next() * 0.16);
            grow(b, r, c, at, next, l, w * 0.55, deep - 1);
        }
    }
    let mut r = Rng::new(seed);
    mould(|b| {
        let c = if tall { "#6d6a70" } else { "#2b242b" };
        let (h, w) = if tall { (1.7, 0.12) } else { (1.35, 0.24) };
        let lean = DVec3::new((r.next() - 0.5) * 0.35, 1.0, (r.next() - 0.5) * 0.35).normalize();
        grow(b, &mut r, c, DVec3::new(0.0, -0.25, 0.0), lean, h, w, 3);
        for i in 0..5 {
            let (s, c1) = (i as f64 * 1.26 + r.next() * 0.5).sin_cos();
            let l = if tall { 0.3 } else { 0.55 } + r.next() * 0.2;
            b.tube("wood", c, &[[c1 * 0.04, 0.35, s * 0.04], [c1 * l * 0.5, 0.05, s * l * 0.5], [c1 * l, -0.12, s * l]], [w * 0.5, 0.03], Opts { steps: Some(5), ..ink(0.6) });
        }
        if !tall {
            // un creux, comme une bouche
            b.ball("flat", "#050407", 0.13, [0.1, 0.72, 0.17], Opts { s: [0.8, 1.6, 0.6], ..ink(0.4) });
        }
    })
}

/// Teinte d'une boule : le milieu de sa gamme, un peu différente d'une boule à l'autre.
fn tint(all: &[[&'static str; 5]], i: usize, tone: f64, mood: Mood, p: DVec3) -> Color {
    let [_, _, mid, light, _] = all[i];
    let odd = hash2(p.x * 7.0, p.z * 7.0) - 0.5;
    let c = Color::from(mid).lerp(Color::from(light), clamp01(0.35 + tone * 1.6 + odd * 0.5));
    palette::grade(mood)(c, false).times(1.0 + odd * 0.12)
}

/// Bois, buissons et lierre.
pub fn woods(scene: &mut Scene, parent: NodeId, trees: &[Tree], leaves: &Leaves, mood: Mood) {
    let dead = mood == Mood::Dark;
    let all: Vec<_> = ramps();
    debug_assert!(all.len() > RAMPS.len());
    let mut puffs: [Vec<Item>; 3] = Default::default();
    let mut skirts: [Vec<Item>; 3] = Default::default();
    let mut briars: [Vec<Item>; 2] = Default::default();
    for (i, (c, rad, leaf)) in leaves.masses.iter().enumerate() {
        let yaw = hash2(i as f64, 3.0) * 6.28;
        let item = Item { at: (*c).into(), yaw, size: *rad, tint: tint(&all, leaf.ramp, leaf.tone, mood, *c), sway: leaf.sway * 0.8, delay: leaf.delay };
        if leaf.ramp == ramp::PINE {
            // chaque étage déborde sur celui du dessous
            let size = [rad[0] * 1.12, rad[1] * 1.15, rad[2] * 1.12];
            skirts[i % 3].push(Item { size, tint: item.tint.times(if dead { 0.55 } else { 1.0 }), ..item });
        } else if !dead {
            puffs[i % 3].push(Item { size: rad.map(|v| v * 1.06), ..item });
        } else if i % 2 == 0 {
            // les buissons ont séché : il en reste les ronces
            let k = rad[0] * 1.5;
            let at = [c.x, c.y - rad[1] * 0.4, c.z];
            briars[i / 2 % 2].push(Item { at, size: [k; 3], tint: WHITE, sway: 0.0, ..item });
        }
    }
    if dead {
        let mut woods: [Vec<Item>; 6] = Default::default();
        let mut rags = vec![];
        for (i, t) in trees.iter().enumerate().filter(|(_, t)| t.kind != Kind::Pine) {
            let tall = t.kind == Kind::Birch;
            let (at, late) = ([t.x, height(t.x, t.z), t.z], delay(t.x, t.z));
            let k = t.s * if tall { 1.0 } else { 0.98 };
            let yaw = hash2(t.x, t.z) * 6.28;
            woods[if tall { 4 + i % 2 } else { i % 4 }].push(Item { at, yaw, size: [k, k * (0.95 + hash2(t.z, t.x) * 0.25), k], tint: WHITE, sway: 0.12, delay: late });
            // quelques érables gardent des lambeaux couleur de sang séché
            if t.kind == Kind::Maple && i % 3 != 0 {
                for j in 0..8 {
                    let (s, c) = (yaw + j as f64 * 2.4).sin_cos();
                    let (q, out) = ((0.13 + hash2(t.x + j as f64, t.z) * 0.14) * t.s, (0.45 + hash2(t.z, t.x + j as f64) * 0.6) * t.s);
                    let p = [t.x + c * out, at[1] + (1.75 + j as f64 * 0.17) * t.s, t.z + s * out];
                    rags.push(Item { at: p, yaw: yaw + j as f64, size: [q * 3.2, q * -3.2, q * 3.2], tint: WHITE.times(0.8 + q), sway: 0.6, delay: late });
                }
            }
        }
        for (i, list) in woods.iter().enumerate() {
            sow(scene, parent, &bones(60 + i as u32 * 7, i >= 4), list, TREE);
        }
        // des feuilles qui pendent, la tête en bas
        sow(scene, parent, &tuft(140, 9, ["#3a0b0e", "#5e1216", "#7c1a1a"].map(Color::from), 0.13), &rags, HERB);
        for (i, list) in briars.iter().enumerate() {
            sow(scene, parent, &bramble(80 + i as u32), list, Crop { reach: 1.4, ..TREE });
        }
    }
    for i in 0..3 {
        sow(scene, parent, &puff(20 + i as u32), &puffs[i], LEAFY);
        sow(scene, parent, &skirt(dead, 30 + i as u32), &skirts[i], LEAFY);
    }
    // le lierre, feuille à feuille
    let leaf = mould(|b| {
        b.ball("leaf", WHITE, 0.5, [0.0; 3], Opts { s: [0.72, 0.9, 0.24], ..ink(0.5) });
    });
    let singles: Vec<Item> = leaves
        .singles
        .iter()
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(_, (p, n, l))| Item { at: (*p).into(), yaw: n.x.atan2(n.z), size: [l.size * 0.62; 3], tint: tint(&all, l.ramp, l.tone, mood, *p), sway: 0.0, delay: l.delay })
        .collect();
    sow(scene, parent, &leaf, &singles, HERB);
}

// ------------------------------------------------------------------ herbes et fleurs

/// Lame : un triangle courbe, large de `w` au pied, qui penche vers `lean`.
fn blade(b: &mut Builder, c: Color, at: [f64; 2], lean: [f64; 2], h: f64, w: f64) {
    let a = lean[1].atan2(lean[0]) + PI / 2.0;
    let (sx, sz) = (a.cos() * w, a.sin() * w);
    let p = |t: f64, side: f64| {
        let k = (1.0 - t * t) * side;
        DVec3::new(at[0] + lean[0] * t * t + sx * k, h * t * (1.0 - 0.12 * t), at[1] + lean[1] * t * t + sz * k)
    };
    let mut v = vec![];
    for i in 0..3 {
        let (t, u) = (i as f64 / 3.0, (i + 1) as f64 / 3.0);
        v.extend([p(t, -1.0), p(t, 1.0), p(u, 1.0)]);
        if i < 2 {
            v.extend([p(t, -1.0), p(u, 1.0), p(u, -1.0)]);
        }
    }
    let mut g = Geo::triangles(&v);
    g.compute_normals();
    // l'herbe prend la lumière du sol, pas celle de sa tranche
    for n in &mut g.nrm {
        *n = [n[0] * 0.25, 0.95, n[2] * 0.25];
    }
    b.add(&g, "leaf", c, Opts { ink: Some(0.0), ..o() });
}
/// Touffe de lames, du sombre au clair.
fn tuft(seed: u32, n: usize, tones: [Color; 3], w: f64) -> Mould {
    let mut r = Rng::new(seed);
    mould(|b| {
        for i in 0..n {
            let (s, c) = (i as f64 * 2.4 + r.next()).sin_cos();
            let q = 0.35 + r.next() * 0.3;
            blade(b, tones[i % 3], [c * 0.1, s * 0.1], [c * q * 0.6, s * q * 0.6], 0.6 + r.next() * 0.4, w);
        }
    })
}

/// Ce qui pousse quand la terre est pleine : des mains pour le blé, des têtes pour les choux, des yeux pour les
/// fleurs. Rend `false` si la plante est restée une plante.
fn grisly(b: &mut Builder, garden: bool, id: usize, stem: Color) -> bool {
    let [bone, old, skin, pit, flesh] = [truth::BONE, truth::BONE_D, truth::SKIN[1], truth::PIT, truth::FLESH].map(Color::from);
    let eye = |b: &mut Builder, p: [f64; 3], r: f64| {
        // tous regardent du même côté : le nôtre
        let d = DVec3::new(0.5, 0.62, 0.5).normalize();
        let at = |k: f64| -> [f64; 3] { (DVec3::from(p) + d * r * k).into() };
        b.ball("flower", "#c6c1b4", r, p, ink(0.5));
        b.ball("flower", "#3f7a7c", r * 0.58, at(0.56), ink(0.0));
        b.ball("flower", pit, r * 0.34, at(0.86), ink(0.0));
    };
    let skull = |b: &mut Builder, [x, y, z]: [f64; 3], k: f64| {
        b.ball("flower", bone, 0.3 * k, [x, y, z], Opts { s: [0.94, 0.94, 1.0], ..ink(0.7) });
        b.ball("flower", old, 0.17 * k, [x + 0.12 * k, y - 0.2 * k, z + 0.12 * k], Opts { s: [1.0, 0.8, 1.0], ..ink(0.5) });
        for (dx, dz) in [(0.27, 0.12), (0.12, 0.27)] {
            b.ball("flower", pit, 0.085 * k, [x + dx * k, y, z + dz * k], ink(0.0));
        }
    };
    match (garden, id) {
        (false, P::WHEAT | P::WHEAT2) => {
            // un avant-bras sort du sillon ; ce qui reste de peau dépend du champ
            let c = if id == P::WHEAT { Color::from("#d6cdbb") } else { Color::from("#b08d7c") };
            let w = if id == P::WHEAT { 0.03 } else { 0.036 };
            b.limb("flower", c, [0.0, -0.05, 0.0], [0.05, 0.42, 0.02], [w * 1.7, w * 1.4], ink(0.5));
            b.ball("flower", c, 0.095, [0.055, 0.5, 0.02], Opts { s: [1.0, 1.05, 0.5], ..ink(0.5) });
            for i in 0..5 {
                let q = (i as f64 - 2.0) * 0.045;
                let long = [0.1, 0.17, 0.2, 0.18, 0.13][i];
                let mid = [0.055 + q * 1.7, 0.56 + long * 0.7, 0.05];
                b.limb("flower", c, [0.055 + q, 0.55, 0.02], mid, [w * 0.8, w * 0.7], ink(0.35));
                b.limb("flower", c, mid, [mid[0] + q * 0.4 + 0.02, mid[1] + long * 0.45, 0.13], [w * 0.7, w * 0.4], ink(0.35));
            }
        }
        (false, P::STUBBLE) => {
            // le chaume : ce que la faux a laissé
            for i in 0..3 {
                let (s, c) = (i as f64 * 2.4).sin_cos();
                b.limb("flower", old, [c * 0.14, -0.03, s * 0.14], [c * 0.17, 0.34 + (i % 2) as f64 * 0.12, s * 0.17], [0.045, 0.04], ink(0.4));
                b.ball("flower", flesh, 0.036, [c * 0.17, 0.37 + (i % 2) as f64 * 0.12, s * 0.17], ink(0.0));
            }
        }
        (true, G::cabbage) => skull(b, [0.0, 0.3, 0.0], 1.15),
        (true, G::carrot) => {
            for i in 0..4 {
                let q = (i as f64 - 1.5) * 0.11;
                b.limb("flower", skin, [q, -0.05, -q], [q * 1.2, 0.32 + (i % 2) as f64 * 0.08, -q * 1.2], [0.05, 0.036], ink(0.4));
            }
        }
        (true, G::tomato | G::sunflower | G::lily) => {
            let (n, h) = if id == G::sunflower { (1, 0.86) } else if id == G::lily { (1, 0.12) } else { (3, 0.6) };
            for i in 0..n {
                let (s, c) = (i as f64 * 2.1 + 0.4).sin_cos();
                let q = if n > 1 { 0.2 } else { 0.0 };
                let p = [c * q, h - i as f64 * 0.12, s * q];
                if h > 0.2 {
                    b.limb("leaf", stem, [0.0, -0.03, 0.0], p, [0.03, 0.022], ink(0.3));
                }
                eye(b, p, if n > 1 { 0.13 } else { 0.2 });
            }
        }
        (true, G::daisy | G::buttercup) => {
            // des dents pour pétales, un œil pour cœur
            for (x, z, h, k) in [(0.02, 0.0, 0.8, 1.0), (0.24, 0.12, 0.56, 0.78)] {
                b.limb("leaf", stem, [x * 0.2, -0.03, z * 0.2], [x, h, z], [0.024, 0.018], ink(0.0));
                for i in 0..7 {
                    let (s, c) = (i as f64 / 7.0 * PI * 2.0).sin_cos();
                    b.limb("flower", bone, [x + c * 0.07 * k, h, z + s * 0.07 * k], [x + c * 0.2 * k, h + 0.05, z + s * 0.2 * k], [0.05 * k, 0.012], ink(0.35));
                }
                eye(b, [x, h + 0.03, z], 0.09 * k);
            }
        }
        (true, G::mushroom) => {
            // une oreille écoute
            b.limb("flower", skin, [0.0, -0.05, 0.0], [0.0, 0.3, 0.0], [0.07, 0.06], ink(0.4));
            b.ball("flower", skin, 0.24, [0.0, 0.42, 0.0], Opts { s: [0.7, 1.1, 0.7], ..ink(0.6) });
            b.ball("flower", flesh, 0.15, [0.09, 0.43, 0.09], Opts { s: [0.7, 1.15, 0.7], ..ink(0.0) });
            b.ball("flower", pit, 0.06, [0.17, 0.4, 0.17], ink(0.0));
        }
        (true, G::reed) => {
            b.limb("flower", bone, [0.0, -0.05, 0.0], [0.03, 0.55, 0.02], [0.03, 0.026], ink(0.4));
            b.limb("flower", bone, [0.03, 0.58, 0.02], [0.08, 0.96, 0.06], [0.026, 0.012], ink(0.4));
            b.ball("flower", old, 0.05, [0.03, 0.57, 0.02], ink(0.4));
        }
        _ => return false,
    }
    true
}

/// Une plante, haute d'une unité. `grade` : couleurs de l'humeur.
fn plant(b: &mut Builder, garden: bool, id: usize, dead: bool, grade: &dyn Fn(&str) -> Color) {
    let stem = grade("#6d9a58");
    let leaf = |b: &mut Builder, a: f64, h: f64, l: f64| blade(b, stem, [0.0; 2], [a.cos() * l, a.sin() * l], h, 0.055);
    let stalk = |b: &mut Builder, to: [f64; 3]| {
        b.limb("leaf", stem, [0.0, -0.03, 0.0], to, [0.026, 0.018], ink(0.0));
    };
    // une corolle : pétales couchés autour d'un cœur ; fanée, elle pend
    let flower = |b: &mut Builder, p: [f64; 3], n: usize, r: f64, c: &str, heart: &str, open: f64| {
        let open = if dead { -0.5 } else { open };
        for i in 0..n {
            let (s, c1) = (i as f64 / n as f64 * PI * 2.0).sin_cos();
            let tip = [p[0] + c1 * r, p[1] + open * r, p[2] + s * r];
            b.limb("flower", grade(c), p, tip, [r * 0.28, r * 0.42], Opts { ..ink(0.4) });
        }
        b.ball("flower", grade(heart), r * 0.4, [p[0], p[1] + r * 0.16, p[2]], ink(0.0));
    };
    match (garden, id) {
        (true, G::mushroom) => {
            for (x, z, h) in [(0.0, 0.0, 0.6), (0.3, 0.12, 0.36)] {
                b.limb("flower", grade("#fff4e2"), [x, -0.05, z], [x * 1.1, h, z], [0.09, 0.06], ink(0.4));
                b.dome("flower", if dead { Color::from("#4f9a96").times(0.6) } else { grade("#d8473f") }, 0.42 * h + 0.06, [x * 1.1, h - 0.06, z], Opts { shine: dead.then_some(0.5), ..ink(0.6) });
                b.ball("flower", grade("#fff4e2"), 0.05, [x * 1.1 + 0.08, h + 0.2 * h + 0.06, z + 0.08], ink(0.0));
            }
        }
        (true, G::fern) => {
            for i in 0..6 {
                let (s, c) = (i as f64 * 1.05).sin_cos();
                blade(b, if i % 2 == 0 { stem } else { grade("#8db56a") }, [0.0; 2], [c * 0.72, s * 0.72], 0.5, 0.13);
            }
        }
        (true, G::reed) => {
            for i in 0..5 {
                let (s, c) = (i as f64 * 2.2).sin_cos();
                blade(b, if i % 2 == 0 { stem } else { grade("#a9c87a") }, [c * 0.07, s * 0.07], [c * 0.25, s * 0.25], 0.7 + (i % 3) as f64 * 0.15, 0.035);
            }
            stalk(b, [0.04, 1.0, 0.02]);
            b.limb("flower", grade("#6d4433"), [0.035, 0.74, 0.02], [0.04, 0.96, 0.02], [0.05, 0.05], ink(0.5));
        }
        (true, G::lily) => {
            flower(b, [0.0, 0.1, 0.0], 7, 0.34, "#ffd3e0", "#ffcf55", 0.75);
        }
        (true, G::cabbage) => {
            b.ball("leaf", grade("#a9c87a"), 0.36, [0.0, 0.26, 0.0], ink(0.6));
            for i in 0..6 {
                let (s, c) = (i as f64 * 1.05).sin_cos();
                b.ball("leaf", grade(if i % 2 == 0 { "#8db56a" } else { "#6d9a58" }), 0.27, [c * 0.3, 0.2, s * 0.3], Opts { s: [1.0, 0.8, 1.0], ..ink(0.5) });
            }
        }
        (true, G::carrot | G::tomato) => {
            for i in 0..6 {
                leaf(b, i as f64 * 1.05, 0.7, 0.32);
            }
            if id == G::tomato {
                for i in 0..3 {
                    let (s, c) = (i as f64 * 2.1).sin_cos();
                    b.ball("flower", grade("#d8473f"), 0.12, [c * 0.2, 0.3 + i as f64 * 0.12, s * 0.2], ink(0.5));
                }
            } else {
                b.ball("flower", grade("#ff9a3c"), 0.12, [0.0, 0.03, 0.0], ink(0.5));
            }
        }
        (true, G::sunflower) => {
            stalk(b, [0.03, 0.82, 0.0]);
            leaf(b, 0.6, 0.45, 0.3);
            leaf(b, 3.6, 0.4, 0.3);
            flower(b, [0.03, 0.82, 0.04], 10, 0.24, "#ffc23d", "#6d4433", 0.35);
        }
        (true, G::lavender | G::bluebell) | (false, P::THISTLE) => {
            let (a, c) = if id == G::lavender && garden { ("#a88ad0", "#8a6ab8") } else if garden { ("#6f8fe0", "#5570c0") } else { ("#d06a9c", "#a8507e") };
            for (i, (x, z)) in [(0.0, 0.0), (0.16, 0.08), (-0.13, 0.12)].into_iter().enumerate() {
                let h = 0.92 - i as f64 * 0.17;
                b.limb("leaf", stem, [x * 0.3, -0.03, z * 0.3], [x, h * 0.55, z], [0.024, 0.02], ink(0.0));
                for j in 0..4 {
                    b.ball("flower", grade(if j % 2 == 0 { a } else { c }), 0.075 - j as f64 * 0.01, [x, h * 0.5 + j as f64 * 0.1, z], ink(0.35));
                }
            }
            leaf(b, 2.0, 0.35, 0.3);
            leaf(b, 5.0, 0.35, 0.3);
        }
        (false, P::WHEAT | P::WHEAT2) => {
            let gold = grade("#e8b450");
            for i in 0..5 {
                let (s, c) = (i as f64 * 2.4 + id as f64).sin_cos();
                let (q, h) = (0.1 + i as f64 * 0.025, 0.68 + (i * 3 % 5) as f64 * 0.05);
                let bend = if dead { 0.13 } else { 0.08 };
                let top = [c * (q + bend * 0.4), h, s * (q + bend * 0.4)];
                b.limb("leaf", grade("#cf9f48"), [c * q * 0.5, -0.03, s * q * 0.5], top, [0.018, 0.014], ink(0.0));
                b.limb("flower", if i % 2 == 0 { gold } else { grade("#ffcf55") }, top, [top[0] + c * bend, h + if dead { 0.1 } else { 0.22 }, top[2] + s * bend], [0.045, 0.024], ink(0.4));
            }
        }
        (false, P::STUBBLE) => {
            for i in 0..5 {
                let (s, c) = (i as f64 * 2.4).sin_cos();
                b.limb("leaf", grade("#d9b266"), [c * 0.14, -0.03, s * 0.14], [c * 0.17, 0.4 + (i % 2) as f64 * 0.12, s * 0.17], [0.028, 0.028], ink(0.3));
            }
        }
        (false, P::TALL | P::TALL2) => {
            for i in 0..5 {
                let (s, c) = (i as f64 * 2.4 + id as f64).sin_cos();
                let grade = |c: &str| grade(c).times(if dead { GLOOM } else { 1.0 });
                blade(b, grade(["#c9bd76", "#dfcf8c", "#b0a860"][i % 3]), [c * 0.05, s * 0.05], [c * 0.34, s * 0.34], 0.72 + (i % 3) as f64 * 0.13, 0.036);
            }
        }
        (false, P::CLOVER) => {
            for i in 0..4 {
                let (s, c) = (i as f64 * 1.6).sin_cos();
                b.ball("leaf", grade(if i % 2 == 0 { "#8db56a" } else { "#6d9a58" }), 0.17, [c * 0.2, 0.14, s * 0.2], Opts { s: [1.0, 0.45, 1.0], ..ink(0.35) });
            }
            b.ball("flower", grade("#fff4e2"), 0.13, [0.0, 0.42, 0.0], ink(0.4));
        }
        _ => {
            // toutes les fleurs simples
            let (petal, heart, n, open) = match (garden, id) {
                (true, G::daisy) => ("#fff4e2", "#ffcf55", 7, 0.2),
                (true, G::buttercup) => ("#ffcf55", "#ffa84a", 5, 0.5),
                (true, G::rose) => ("#d8473f", "#ee6a48", 6, 0.7),
                (true, _) => ("#e88f9c", "#d8473f", 5, 1.2),
                (_, P::CORNFLOWER) => ("#5f86d8", "#33407a", 7, 0.4),
                _ => ("#ee5a40", "#33283f", 5, 0.45),
            };
            for (x, z, h, k) in [(0.02, 0.0, 0.8, 1.0), (0.24, 0.12, 0.56, 0.78)] {
                b.limb("leaf", stem, [x * 0.2, -0.03, z * 0.2], [x, h, z], [0.024, 0.018], ink(0.0));
                flower(b, [x, h, z], n, 0.2 * k, petal, heart, open);
            }
            leaf(b, 1.0, 0.4, 0.26);
            leaf(b, 4.0, 0.36, 0.26);
        }
    }
}

/// Ce que la plaine morte ôte de lumière à ses herbes.
const GLOOM: f64 = 0.3;
fn green(c: &str) -> bool {
    let c = Color::from(c);
    c.g > c.r * 1.15 && c.g > c.b * 1.15
}

/// Fleurs, blés et roseaux, là où étaient les sprites.
pub fn flowers(scene: &mut Scene, parent: NodeId, garden: &Sprites, plains: [&Sprites; 2], mood: Mood) {
    let mut all: BTreeMap<(bool, usize), Vec<Item>> = BTreeMap::new();
    let mut put = |mine: bool, s: Planted| {
        let odd = hash2(s.at[0] * 11.0, s.at[2] * 11.0);
        let k = s.size * (0.94 + odd * 0.12);
        all.entry((mine, s.id)).or_default().push(Item { at: s.at, yaw: odd * 6.28, size: [k; 3], tint: WHITE.times(0.88 + odd * 0.24), sway: s.sway, delay: if s.delay > 0.0 { s.delay } else { delay(s.at[0], s.at[2]) } });
    };
    garden.planted().for_each(|s| put(true, s));
    plains.into_iter().flat_map(Sprites::planted).for_each(|s| put(false, s));
    let grade = palette::grade(mood);
    let dead = mood == Mood::Dark;
    for ((mine, id), items) in all {
        let model = mould(|b| {
            if dead {
                // ce qui reste debout penche
                b.m = DMat4::from_rotation_z(-0.16);
            }
            // sur la plaine morte, tiges et feuilles se fondent dans la nuit du pré
            let grade = |c: &str| grade(Color::from(c), false).times(if dead && green(c) { GLOOM } else { 1.0 });
            if !dead || !grisly(b, mine, id, grade("#6d9a58")) {
                plant(b, mine, id, dead, &grade);
            }
        });
        sow(scene, parent, &model, &items, HERB);
    }
}

/// L'herbe : des touffes en nappes, le reste du sol reste un aplat.
pub fn grass(scene: &mut Scene, parent: NodeId, mood: Mood) {
    let grade = palette::grade(mood);
    let gloom = if mood == Mood::Dark { GLOOM } else { 1.0 };
    let tones = |c: [&str; 3]| c.map(|c| grade(Color::from(c), false).times(gloom));
    let [lush, dry] = [tones(["#5c8a50", "#7dab5e", "#a4c878"]), tones(["#a89c58", "#c9bd76", "#e2d490"])];
    let mut r = Rng::new(63);
    let mut lists: [Vec<Item>; 4] = Default::default();
    for _ in 0..52000 {
        let (x, z) = ((r.next() * 2.0 - 1.0) * (R - 0.15), (r.next() * 2.0 - 1.0) * (R - 0.15));
        let (dice, k, yaw) = (r.next(), r.next(), r.next() * 6.28);
        let thick = smooth(0.42, 0.66, noise(x * 0.75 + 20.0, z * 0.75 + 20.0)) * 0.85 + 0.09;
        // le long des routes, l'herbe se resserre
        let hem = smooth(0.7, 0.15, road_d(x, z)) * 0.35;
        if dice > (thick + hem) * if mood == Mood::Dark { 0.75 } else { 1.0 } || bare(x, z) {
            continue;
        }
        let gold = fbm(x * 0.16 + 60.0, z * 0.16 + 40.0) + smooth(5.0, 0.0, water_d(x, z)) * -0.25 > 0.52;
        let s = 0.24 + k * 0.2;
        let i = gold as usize * 2 + (k * 97.0) as usize % 2;
        lists[i].push(Item { at: [x, height(x, z) - 0.02, z], yaw, size: [s * 1.15, s, s * 1.15], tint: WHITE.times(0.92 + dice * 0.2), sway: 1.2, delay: delay(x, z) - 0.2 });
    }
    for (i, list) in lists.iter().enumerate() {
        let model = tuft(100 + i as u32, 6, if i < 2 { lush } else { dry }, 0.07);
        sow(scene, parent, &model, list, HERB);
    }
}
