//! Les arbres, le potager, la clôture, le bord de l'étang, les buissons et les fleurs.

use super::layout::*;
use super::textures::{ramp, sprite as P};
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::builder::{lantern, o, rot, rounded, seg, Builder, Opts};
use pixel_engine::pixel::foliage::{round_blob, Leaf, Leaves, Sprite, Sprites};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};

const TIMBER: &str = "#7a4a36";
const TIMBER_L: &str = "#a26a45";
const SIDES: [f64; 2] = [-1.0, 1.0];

fn upright() -> Opts {
    Opts { turn: true, ..o() }
}

// =================================================================== arbres

pub fn oak(look: &mut Look, scene: &mut Scene, parent: NodeId, leaves: &mut Leaves) -> NodeId {
    let mut b = Builder::new();
    let mut r = Rng::new(12);
    let bark = "#8f6248";
    b.limb("bark", bark, [0.0, -0.15, 0.0], [0.06, 0.9, -0.02], [0.42, 0.29], seg(9));
    b.limb("bark", bark, [0.06, 0.85, -0.02], [-0.06, 2.1, 0.06], [0.3, 0.23], seg(9));
    b.limb("bark", bark, [-0.06, 2.0, 0.06], [0.1, 3.4, 0.0], [0.23, 0.12], o());
    for i in 0..6 {
        let (s, c) = (i as f64 * 1.05 + 0.3).sin_cos();
        b.limb("bark", bark, [c * 0.2, 0.35, s * 0.2], [c * 0.78, -0.08, s * 0.78], [0.16, 0.05], seg(5));
    }
    for [x, y, z, s] in [
        [0.05, 4.35, 0.0, 1.12], [-0.95, 3.55, 0.35, 0.98], [0.85, 3.6, 0.55, 0.95], [0.55, 3.5, -0.85, 0.95], [-0.65, 3.65, -0.85, 0.9],
        [-0.1, 3.3, 1.1, 0.82], [-1.55, 2.95, -0.25, 0.62], [1.45, 2.95, -0.1, 0.62], [0.3, 5.0, 0.1, 0.72],
    ] {
        b.limb("bark", bark, [0.0, 2.0 + r.next() * 0.5, 0.0], [x * 0.8, y - 0.35, z * 0.8], [0.13, 0.06], seg(5));
        b.ball("flat", "#2f6b45", s * 0.68, [x, y, z], Opts { s: [1.0, 0.84, 1.0], ..o() });
        let at = [OAK.x + x, y, OAK.z + z];
        let leaf = Leaf { ramp: ramp::oak, size: 0.5, delay: 1.7 + (y - 3.0) * 0.22, tone: (y - 3.7) * 0.07, ..Default::default() };
        leaves.blob(at, round_blob(s), 74.0, None, leaf);
        leaves.blob(at, round_blob(s * 0.78), 60.0, None, Leaf { sway: 0.7, tone: -0.2, ..leaf });
    }
    // branche basse qui porte la balançoire
    b.limb("bark", bark, [-0.02, 1.85, 0.1], [-0.55, 2.45, 1.15], [0.14, 0.09], seg(6));
    b.limb("bark", bark, [-0.55, 2.42, 1.1], [-0.75, 2.55, 1.95], [0.09, 0.06], seg(6));
    leaves.blob([OAK.x - 0.8, 2.72, OAK.z + 2.05], round_blob(0.42), 46.0, None, Leaf { ramp: ramp::oak, size: 0.42, delay: 2.2, ..Default::default() });
    // nichoir
    b.cuboid("wood", "#e0a050", [0.26, 0.3, 0.24], [0.02, 1.5, 0.4], o());
    b.cuboid("flat", "#3a2a34", [0.09, 0.09, 0.03], [0.02, 1.53, 0.53], o());
    for s in SIDES {
        b.cuboid("flat", "#c4553f", [0.24, 0.05, 0.34], [0.02 + s * 0.08, 1.71, 0.41], rot([0.0, 0.0, -s * 0.7]));
    }
    let g = b.build(look, scene, parent, "chêne");
    scene.at(g, OAK.x, 0.0, OAK.z);
    g
}

pub fn swing(look: &mut Look, scene: &mut Scene, oak: NodeId) -> NodeId {
    let mut b = Builder::new();
    for s in SIDES {
        b.limb("flat", "#e0c08a", [0.0, 0.0, s * 0.27], [0.0, -1.92, s * 0.27], [0.022, 0.022], seg(4));
    }
    b.cuboid("wood", "#c4804e", [0.28, 0.07, 0.72], [0.0, -1.93, 0.0], o());
    let g = b.build(look, scene, oak, "balançoire");
    scene.at(g, -0.6, 2.46, 1.42);
    g
}

pub fn cherry(look: &mut Look, scene: &mut Scene, parent: NodeId, leaves: &mut Leaves) -> NodeId {
    let mut b = Builder::new();
    for (a, c, r) in [
        ([0.0, -0.1, 0.0], [0.14, 0.75, 0.05], [0.22, 0.15]),
        ([0.14, 0.72, 0.05], [-0.05, 1.45, 0.0], [0.15, 0.11]),
        ([-0.05, 1.4, 0.0], [-0.4, 2.2, 0.2], [0.1, 0.05]),
        ([-0.05, 1.4, 0.0], [0.45, 2.2, -0.1], [0.1, 0.05]),
        ([0.1, 0.95, 0.05], [0.6, 1.6, 0.5], [0.08, 0.04]),
    ] {
        b.limb("bark", "#7d5060", a, c, r, seg(7));
    }
    for [x, y, z, s] in [[0.0, 2.75, 0.0, 0.82], [-0.6, 2.25, 0.25, 0.62], [0.6, 2.3, -0.2, 0.62], [0.55, 1.85, 0.6, 0.45], [-0.15, 2.2, -0.6, 0.55], [0.1, 2.25, 0.65, 0.5]] {
        b.ball("flat", "#d07a9f", s * 0.6, [x, y, z], Opts { s: [1.0, 0.84, 1.0], ..o() });
        let at = [CHERRY.x + x, y, CHERRY.z + z];
        let leaf = Leaf { ramp: ramp::cherry, size: 0.42, delay: 1.9 + (y - 2.0) * 0.2, tone: (y - 2.3) * 0.08, ..Default::default() };
        leaves.blob(at, round_blob(s), 135.0, None, leaf);
        leaves.blob(at, round_blob(s * 0.76), 110.0, None, Leaf { sway: 0.7, tone: -0.2, ..leaf });
    }
    let g = b.build(look, scene, parent, "cerisier");
    scene.at(g, CHERRY.x, 0.0, CHERRY.z);
    g
}

// =================================================================== potager, clôture, chemin, étang

fn fence(b: &mut Builder, [x0, z0]: [f64; 2], [x1, z1]: [f64; 2]) {
    let len = (x1 - x0).hypot(z1 - z0);
    let n = rounded(len / 0.235);
    let a = (x1 - x0).atan2(z1 - z0);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let (x, z) = (lerp(x0, x1, t), lerp(z0, z1, t));
        let y = height(x, z);
        let hh = 0.5 + (i % 2) as f64 * 0.05;
        b.cuboid("flat", "#fbf2e2", [0.05, hh, 0.13], [x, y + hh / 2.0 - 0.03, z], rot([0.0, a, 0.0]));
        b.add(&Geo::cone(0.092, 0.11, 4), "flat", "#ffffff", Opts { p: [x, y + hh + 0.02, z], r: [0.0, a + PI / 4.0, 0.0], ..o() });
    }
    for y in [0.17, 0.37] {
        b.cuboid("flat", "#e2d3c4", [0.045, 0.07, len], [(x0 + x1) / 2.0, y, (z0 + z1) / 2.0], rot([0.0, a, 0.0]));
    }
}

pub fn garden(look: &mut Look, scene: &mut Scene, parent: NodeId, leaves: &mut Leaves, sprites: &mut Sprites) -> NodeId {
    let mut builder = Builder::new();
    let b = &mut builder;
    let mut r = Rng::new(8);

    // carrés surélevés
    for bed in &BEDS {
        for s in SIDES {
            b.cuboid("wood", "#a87048", [bed.w + 0.12, 0.2, 0.08], [bed.x, 0.07, bed.z + (s * bed.d) / 2.0], o());
            b.cuboid("wood", "#96613f", [0.08, 0.2, bed.d + 0.04], [bed.x + (s * bed.w) / 2.0, 0.07, bed.z], o());
        }
        b.cuboid("flat", "#54392f", [bed.w, 0.1, bed.d], [bed.x, 0.07, bed.z], o());
        for i in -1..=1 {
            b.cuboid("flat", "#6a4838", [0.15, 0.05, bed.d - 0.12], [bed.x + i as f64 * 0.29, 0.13, bed.z], o());
        }
    }
    for (bed, id, size, nx, nz, sway) in [(0, P::tomato, 0.78, 2, 3, 0.4), (1, P::carrot, 0.44, 3, 4, 1.0), (2, P::cabbage, 0.46, 2, 3, 0.0)] {
        for i in 0..nx {
            for j in 0..nz {
                let x = BEDS[bed].x + (i as f64 - (nx as f64 - 1.0) / 2.0) * if nx > 2 { 0.29 } else { 0.44 };
                let z = BEDS[bed].z + (j as f64 - (nz as f64 - 1.0) / 2.0) * (1.32 / nz as f64);
                sprites.add([x, 0.13, z], id, size * (0.9 + r.next() * 0.2), Sprite { sway, ..Default::default() });
            }
        }
    }

    // clôture ouverte sur le chemin
    let gate = path_x(E);
    fence(b, [-E, E], [gate - 0.62, E]);
    fence(b, [-E, 2.3], [-E, E]);
    fence(b, [gate + 0.62, E], [2.3, E]);
    fence(b, [-E, -E], [-1.4, -E]);
    fence(b, [-E, -E], [-E, -0.6]);
    for s in SIDES {
        let x = gate + s * 0.62;
        b.cuboid("wood", "#e8d8c4", [0.16, 1.0, 0.16], [x, 0.46, E], upright());
        b.cuboid("flat", "#c4553f", [0.23, 0.08, 0.23], [x, 0.99, E], o());
        b.limb("wood", "#e8d8c4", [x, 0.95, E], [x, 1.75, E], [0.05, 0.05], seg(5));
    }
    // arche de roses
    let arch = |t: f64| [gate + t.cos() * 0.62, 1.7 + t.sin() * 0.42, E];
    for i in 0..8 {
        let i = i as f64;
        b.limb("wood", "#e8d8c4", arch((i / 8.0) * PI), arch(((i + 1.0) / 8.0) * PI), [0.05, 0.05], seg(5));
    }
    for i in 0..130 {
        let t = r.next();
        let q = if r.next() < 0.6 { arch(t * PI) } else { [gate + if r.next() > 0.5 { 0.62 } else { -0.62 }, 0.5 + t * 1.25, E] };
        let v = DVec3::new(q[0] + (r.next() - 0.5) * 0.22, q[1] + (r.next() - 0.5) * 0.2, q[2] + (r.next() - 0.5) * 0.26);
        let n = DVec3::new(q[0] - gate, q[1] - 1.2, (v.z - E) * 5.0).normalize();
        let (ramp, size) = if i % 5 == 0 { (ramp::cherry, 0.24) } else { (ramp::bush, 0.34) };
        leaves.add(v, n, Leaf { ramp, size, sway: 0.4, delay: 2.2 + q[1] * 0.3, tone: 0.0 });
    }

    // pas japonais
    let mut z = 0.25;
    while z < S - 0.1 {
        let x = path_x(z) + (r.next() - 0.5) * 0.22;
        let c = if r.next() > 0.5 { "#c2b8b8" } else { "#aea4ae" };
        let r0 = 0.24 + r.next() * 0.05;
        b.cyl("stone", c, [r0, 0.22, 0.09], [x, height(x, z) + 0.03, z], Opts { r: [0.0, r.next() * 3.0, 0.0], s: [1.1, 1.0, 0.8], ..seg(7) });
        z += 0.44;
    }

    // pierres de la rive
    for _ in 0..300 {
        let x = lerp(0.4, S - 0.15, r.next());
        let z = lerp(0.6, 4.4, r.next());
        let d = pond_d(x, z);
        if !(0.0..=0.17).contains(&d) {
            continue;
        }
        let s = 0.08 + r.next() * 0.13;
        let c = ["#a79fae", "#8f879c", "#bdb4b8"][r.index(3)];
        b.rock("stone", c, s, [x, height(x, z) + s * 0.2, z], Opts { r: r.turn3(), s: [1.15, 0.75, 1.0], ..o() });
    }
    for [x, z, s] in [[S - 0.28, 3.18, 0.32], [S - 0.3, 1.82, 0.36], [S - 0.6, 1.5, 0.24], [0.95, 1.35, 0.3]] {
        b.rock("stone", "#9b93a6", s, [x, 0.08, z], Opts { r: [s * 9.0, s * 4.0, 1.0], s: [1.1, 0.95, 1.0], ..o() });
    }

    // passerelle
    for i in 0..6 {
        let t = i as f64 / 5.0 - 0.5;
        b.cuboid("wood", if i % 2 == 1 { "#b57c50" } else { "#c48a5a" }, [0.62, 0.07, 0.24], [4.7, 0.2 - t * t * 0.42, 2.5 + t * 1.42], rot([t * 0.75, 0.0, 0.0]));
    }
    for s in SIDES {
        let x = 4.7 + s * 0.3;
        for t in [-0.5, 0.0, 0.5] {
            b.cuboid("wood", TIMBER, [0.08, 0.5, 0.08], [x, 0.38 - t * t * 0.5, 2.5 + t * 1.42], upright());
        }
        b.limb("wood", TIMBER_L, [x, 0.48, 1.79], [x, 0.62, 2.5], [0.04, 0.04], seg(4));
        b.limb("wood", TIMBER_L, [x, 0.62, 2.5], [x, 0.48, 3.21], [0.04, 0.04], seg(4));
    }

    // nénuphars
    for [x, z, s] in [[1.75, 1.9, 0.24], [2.05, 1.72, 0.17], [3.05, 3.2, 0.24], [2.7, 3.42, 0.17], [1.5, 2.5, 0.16]] {
        b.add(&Geo::cylinder_with(s, s, 0.03, 10, 1, false, r.next() * 6.0, 5.6), "flat", "#6cb55a", Opts { p: [x, WATER_Y + 0.02, z], ..o() });
    }
    for [x, z] in [[1.75, 1.9], [3.05, 3.2]] {
        sprites.add([x, WATER_Y + 0.03, z], P::lily, 0.42, Sprite { sway: 0.1, ..Default::default() });
    }

    // banc face à l'eau
    b.m = DMat4::from_translation(DVec3::new(1.9, 0.0, 0.42)) * DMat4::from_rotation_y(0.25);
    b.cuboid("wood", "#c4804e", [1.0, 0.07, 0.34], [0.0, 0.34, 0.0], o());
    b.cuboid("wood", "#b87448", [1.0, 0.26, 0.06], [0.0, 0.6, -0.17], rot([-0.15, 0.0, 0.0]));
    for s in SIDES {
        b.cuboid("wood", TIMBER, [0.08, 0.36, 0.3], [s * 0.42, 0.16, 0.0], o());
    }
    b.m = DMat4::IDENTITY;

    // réverbère
    let (lx, lz) = (0.75, 1.75);
    b.limb("wood", "#5c4654", [lx, -0.05, lz], [lx, 1.5, lz], [0.055, 0.045], seg(6));
    b.cuboid("wood", "#5c4654", [0.38, 0.06, 0.06], [lx + 0.14, 1.48, lz], o());
    lantern(b, [lx + 0.27, 1.29, lz], 1.15);

    // boîte aux lettres
    b.cuboid("wood", TIMBER_L, [0.08, 0.7, 0.08], [1.25, 0.3, E - 0.3], upright());
    b.cuboid("flat", "#d8483f", [0.24, 0.24, 0.38], [1.25, 0.74, E - 0.3], o());
    b.cyl("flat", "#e85a4a", [0.12, 0.12, 0.38], [1.25, 0.86, E - 0.3], Opts { r: [PI / 2.0, 0.0, 0.0], ..seg(10) });
    b.cuboid("flat", "#ffd34d", [0.03, 0.2, 0.06], [1.39, 0.95, E - 0.37], o());

    // citrouilles
    for [x, z, s] in [[-0.5, 3.75, 0.26], [-0.6, 4.25, 0.18], [-0.45, 4.7, 0.22]] {
        for i in 0..6 {
            let a = (i as f64 * PI) / 3.0;
            let p = [x + a.cos() * s * 0.42, s * 0.6, z + a.sin() * s * 0.42];
            b.ball("flat", if i % 2 == 1 { "#ee8434" } else { "#f89a42" }, s * 0.62, p, Opts { s: [1.0, 1.15, 1.0], ..o() });
        }
        b.cyl("flat", "#5f8a42", [0.04, 0.025, 0.14], [x, s * 1.32, z], seg(5));
    }
    // arrosoir
    b.cyl("flat", "#7fb0bc", [0.13, 0.11, 0.24], [-1.75, 0.14, 3.05], seg(9));
    b.limb("flat", "#98c4cc", [-1.66, 0.12, 3.05], [-1.42, 0.32, 3.05], [0.035, 0.03], seg(5));

    // ruches derrière la maison
    for x in [0.0, 0.75] {
        b.cuboid("wood", "#f0d28a", [0.44, 0.34, 0.4], [x, 0.42, -4.95], o());
        b.cuboid("wood", "#fbe6ac", [0.44, 0.26, 0.4], [x, 0.72, -4.95], o());
        b.cuboid("flat", "#8a96a8", [0.52, 0.07, 0.48], [x, 0.88, -4.95], o());
        b.cuboid("flat", "#4a3438", [0.18, 0.05, 0.03], [x, 0.31, -5.16], o());
        for s in SIDES {
            b.cuboid("wood", TIMBER, [0.06, 0.3, 0.34], [x + s * 0.17, 0.12, -4.95], o());
        }
    }

    // rochers, billot et hache
    for [x, z, s] in [[4.95, -0.75, 0.36], [5.25, -0.3, 0.22], [1.1, -3.75, 0.28]] {
        b.rock("stone", "#a199ac", s, [x, s * 0.4, z], Opts { r: [s * 7.0, s * 13.0, 0.4], s: [1.15, 0.85, 1.0], ..o() });
    }
    b.cyl("bark", "#96694c", [0.27, 0.22, 0.32], [1.35, 0.12, -2.0], seg(9));
    b.cyl("flat", "#ecc792", [0.2, 0.2, 0.02], [1.35, 0.29, -2.0], seg(9));
    b.cyl("flat", "#c89a68", [0.1, 0.1, 0.025], [1.35, 0.292, -2.0], seg(8));
    b.limb("wood", "#b87a4c", [1.4, 0.3, -2.0], [1.72, 0.72, -1.95], [0.025, 0.025], seg(4));
    b.cuboid("flat", "#c4c8d8", [0.2, 0.15, 0.05], [1.4, 0.36, -2.0], rot([0.0, 0.0, 0.6]));
    builder.build(look, scene, parent, "jardin")
}

// =================================================================== buissons et fleurs

/// Les plantations du bord suivent l'arête.
fn spread(v: f64) -> f64 {
    if v.abs() > 3.9 { v + sign(v) * 0.68 } else { v }
}

pub fn planting(leaves: &mut Leaves, sprites: &mut Sprites) {
    let mut rng = Rng::new(31);
    let r = &mut rng;
    for (x, z, s, ramp, bloom) in [
        (-3.95, 0.05, 0.42, ramp::bush, None), (1.15, -0.55, 0.36, ramp::lime, None), (-0.05, 0.1, 0.32, ramp::bush, Some(P::rose)),
        (-4.25, -0.3, 0.34, ramp::lime, None), (4.5, 0.75, 0.36, ramp::bush, Some(P::rose)), (4.45, 4.35, 0.42, ramp::lime, None),
        (3.75, 4.5, 0.32, ramp::bush, Some(P::daisy)), (4.35, -4.4, 0.46, ramp::hedge, None), (1.7, -4.4, 0.5, ramp::hedge, None),
        (2.5, -4.55, 0.38, ramp::bush, None), (-0.75, -4.4, 0.42, ramp::lime, None), (-4.35, 2.15, 0.3, ramp::bush, None),
        (4.6, -1.55, 0.36, ramp::bush, Some(P::bluebell)),
    ] {
        let (x, z) = (spread(x), spread(z));
        let y = height(x, z);
        let near = f64::hypot(x, z);
        leaves.blob([x, y + s * 0.55, z], [s, s * 0.82, s], 95.0, Some(y + 0.04), Leaf { ramp, size: 0.36, sway: 0.5, delay: 1.3 + near * 0.1, tone: 0.0 });
        leaves.blob([x, y + s * 0.5, z], [s * 0.7, s * 0.55, s * 0.7], 60.0, Some(y), Leaf { ramp, size: 0.4, sway: 0.3, delay: 1.3, tone: -0.35 });
        for _ in 0..if bloom.is_some() { 7 } else { 0 } {
            let a = r.next() * 6.28;
            let q = r.next() * 0.8;
            let p = [x + a.cos() * q * s, y + s * (1.25 - q * 0.7) - 0.12, z + a.sin() * q * s];
            sprites.add(p, bloom.unwrap(), 0.32, Sprite { sway: 0.4, delay: Some(2.2 + r.next() * 0.4), ..Default::default() });
        }
    }

    // des nappes d'une seule espèce se lisent mieux qu'un semis régulier
    let mut drift = |x: f64, z: f64, rad: f64, n: usize, ids: &[usize], size: f64, sway: f64| {
        let (x, z, rad) = (spread(x), spread(z), rad * 1.12);
        for _ in 0..round(n as f64 * 1.25) as usize {
            let a = r.next() * 6.28;
            let q = r.next().sqrt() * rad;
            let (px, pz) = (x + a.cos() * q, z + a.sin() * q);
            if px.abs() > S - 0.12 || pz.abs() > S - 0.12 || pond_d(px, pz) < 0.2 || path_d(px, pz) < 0.08 || house_d(px, pz) < 0.12 || bed_d(px, pz) < 0.12 {
                continue;
            }
            let id = ids[r.index(ids.len())];
            sprites.add([px, height(px, pz) - 0.02, pz], id, size * (0.85 + r.next() * 0.3), Sprite { sway, ..Default::default() });
        }
    };
    drift(-3.0, 0.35, 0.65, 15, &[P::lavender], 0.62, 1.0);
    drift(-0.75, 1.0, 0.5, 9, &[P::daisy], 0.46, 1.0);
    drift(0.9, 3.4, 0.55, 15, &[P::tulip], 0.52, 1.0);
    drift(1.3, 4.35, 0.4, 5, &[P::daisy], 0.44, 1.0);
    drift(2.6, 4.55, 0.8, 15, &[P::bluebell, P::daisy], 0.46, 1.0);
    drift(1.0, 0.75, 0.55, 8, &[P::buttercup], 0.42, 1.0);
    drift(3.1, 0.35, 0.7, 14, &[P::buttercup, P::daisy], 0.44, 1.0);
    drift(3.3, -1.5, 0.9, 15, &[P::bluebell], 0.46, 1.0);
    drift(-4.3, -2.3, 0.5, 14, &[P::lavender], 0.6, 1.0);
    drift(-4.3, -3.7, 0.5, 9, &[P::tulip], 0.5, 1.0);
    drift(-2.9, -4.3, 0.8, 14, &[P::daisy, P::buttercup], 0.46, 1.0);
    drift(4.5, -2.7, 0.5, 7, &[P::daisy], 0.44, 1.0);
    drift(-2.0, 1.6, 0.6, 10, &[P::buttercup, P::daisy], 0.44, 1.0);
    drift(0.9, 2.55, 0.4, 7, &[P::lavender], 0.54, 1.0);
    drift(OAK.x, OAK.z, 0.95, 9, &[P::fern], 0.62, 1.0);
    drift(OAK.x + 0.4, OAK.z + 0.5, 0.7, 5, &[P::mushroom], 0.36, 0.0);
    drift(1.0, -3.2, 0.5, 6, &[P::fern], 0.55, 1.0);
    drift(4.6, 1.2, 0.35, 5, &[P::fern], 0.5, 1.0);
    for i in 0..4 {
        sprites.add([-4.95 + i as f64 * 0.52, 0.02, E - 0.25], P::sunflower, 1.08 + r.next() * 0.22, Sprite { sway: 0.8, ..Default::default() });
    }

    // roseaux dans l'eau peu profonde
    for _ in 0..170 {
        let a = r.next() * 6.28;
        let (x, z) = (2.45 + a.cos() * 1.7, 2.45 + a.sin() * 1.5);
        let d = pond_d(x, z);
        if d > 0.12 || d < -0.22 || x > 3.7 || (x < 2.3 && z < 2.6 && z > 1.3) || r.next() > 0.24 {
            continue;
        }
        sprites.add([x, height(x, z).max(WATER_Y - 0.04), z], P::reed, 0.72 + r.next() * 0.3, Sprite::default());
    }
    // champignons sur les flancs du bloc
    for p in [[3.1, -1.0, S + 0.08], [S + 0.08, -1.3, -2.2], [-S - 0.08, -1.1, 3.4]] {
        sprites.add(p, P::mushroom, 0.36, Sprite { sway: 0.0, ..Default::default() });
    }
}
