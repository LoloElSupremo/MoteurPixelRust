//! Ce que la plaine cachait : elle se nourrit de ses morts. Le moulin les broie, l'étal les vend, la chaumière
//! en est faite. La plaine morte montre tout ; la plaine claire n'en laisse échapper que cinq indices.
//!
//! D'abord les morceaux (os, mains, yeux, peaux cousues), puis ce que chaque lieu en a fait.

use super::kit::{sized, skull, spin, SIDES};
use super::layout::*;
use crate::garden::layout::HOUSE as PLAN;
use pixel_engine::color::glow_color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::builder::{lantern, o, rot, Builder, Opts};

/// Matière dont la couleur est déjà celle de la plaine morte.
const RAW: &str = "raw";
pub const BONE: &str = "#aaa292";
pub const BONE_D: &str = "#726a5d";
pub const SKIN: [&str; 4] = ["#7f6257", "#937568", "#6a5048", "#866a5a"];
pub const FLESH: &str = "#7a1c18";
pub const GORE: &str = "#4a0d0e";
pub const PIT: &str = "#07050a";
const THREAD: &str = "#17100f";
const CLOTH: [&str; 2] = ["#8d877a", "#66605a"];
const EYE: &str = "#c6c1b4";
const TO_EYE: f64 = PI / 4.0;

// ------------------------------------------------------------------ les morceaux

/// Exécute `draw` dans un repère posé en `m`.
fn within(b: &mut Builder, m: DMat4, draw: impl FnOnce(&mut Builder)) {
    let was = b.m;
    b.m *= m;
    draw(b);
    b.m = was;
}
/// Os long, renflé aux deux bouts.
pub fn bone(b: &mut Builder, from: [f64; 3], to: [f64; 3], w: f64) {
    bone_of(b, BONE, from, to, w);
}
pub fn bone_of(b: &mut Builder, c: &'static str, from: [f64; 3], to: [f64; 3], w: f64) {
    let (a, z) = (DVec3::from(from), DVec3::from(to));
    let d = (z - a).normalize();
    let side = d.cross(if d.y.abs() > 0.9 { DVec3::X } else { DVec3::Y }).normalize() * w * 0.62;
    b.limb(RAW, c, from, to, [w * 0.62, w * 0.55], o());
    for (p, k) in [(a, 1.0), (z, 0.9)] {
        for s in SIDES {
            b.ball(RAW, c, w * 0.78 * k, (p + side * s).into(), o());
        }
    }
}
/// Échine : des vertèbres enfilées, leurs épines vers `up`.
pub fn spine(b: &mut Builder, from: [f64; 3], to: [f64; 3], n: usize, w: f64, up: [f64; 3]) {
    let (a, z, up) = (DVec3::from(from), DVec3::from(to), DVec3::from(up));
    for i in 0..n {
        let p = a.lerp(z, (i as f64 + 0.5) / n as f64);
        let half = (z - a) / n as f64 * 0.36;
        b.limb(RAW, if i % 2 == 0 { BONE } else { BONE_D }, (p - half).into(), (p + half).into(), [w, w * 0.92], o());
        b.limb(RAW, BONE, p.into(), (p + up * w * 2.3).into(), [w * 0.5, w * 0.22], o());
    }
}
/// Côte : un arc qui part de `from`, s'écarte de `out` et retombe en `to`.
pub fn rib(b: &mut Builder, from: [f64; 3], out: [f64; 3], to: [f64; 3], w: f64) {
    let (a, m, z) = (DVec3::from(from), DVec3::from(out), DVec3::from(to));
    let at = |t: f64| a * (1.0 - t) * (1.0 - t) + m * 2.0 * t * (1.0 - t) + z * t * t;
    for i in 0..5 {
        let (t, u) = (i as f64 / 5.0, (i + 1) as f64 / 5.0);
        b.limb(RAW, BONE, at(t).into(), at(u).into(), [w * (1.0 - t * 0.5), w * (1.0 - u * 0.5)], o());
    }
}
/// Main dressée depuis le poignet. `lean` la penche vers l'avant, `curl` referme les doigts.
pub fn hand(b: &mut Builder, [x, y, z]: [f64; 3], yaw: f64, [lean, curl, k]: [f64; 3], c: &'static str) {
    let w = if c == BONE { 0.021 } else { 0.03 };
    within(b, spin(x, y, z, yaw) * DMat4::from_rotation_x(lean) * DMat4::from_scale(DVec3::splat(k)), |b| {
        b.limb(RAW, c, [0.0, -0.42, 0.0], [0.0, 0.02, 0.0], [w * 2.0, w * 1.7], o());
        b.ball(RAW, c, 0.12, [0.0, 0.11, 0.0], sized([0.95, 1.05, 0.42]));
        for i in 0..4 {
            let q = (i as f64 - 1.5) * 0.062;
            let long = [0.13, 0.17, 0.16, 0.12][i];
            let mid = [q * 1.35, 0.21 + long, 0.03 + curl * 0.06];
            b.limb(RAW, c, [q, 0.19, 0.0], mid, [w * 1.15, w], o());
            b.limb(RAW, c, mid, [q * 1.5, mid[1] + long * 0.75 * (1.0 - curl), mid[2] + 0.03 + curl * 0.12], [w, w * 0.6], o());
        }
        b.limb(RAW, c, [0.09, 0.08, 0.0], [0.19, 0.17, 0.04], [w * 1.2, w], o());
        b.limb(RAW, c, [0.19, 0.17, 0.04], [0.2, 0.28, 0.07 + curl * 0.05], [w, w * 0.6], o());
    });
}
/// Œil qui regarde vers `yaw`, un peu vers le haut.
pub fn eye(b: &mut Builder, [x, y, z]: [f64; 3], yaw: f64, r: f64) {
    within(b, spin(x, y, z, yaw) * DMat4::from_rotation_x(-0.45), |b| {
        b.ball(RAW, EYE, r, [0.0; 3], o());
        b.ball(RAW, "#3f7a7c", r * 0.56, [0.0, 0.0, r * 0.58], sized([1.0, 1.0, 0.85]));
        b.ball(RAW, PIT, r * 0.32, [0.0, 0.0, r * 0.88], o());
    });
}
/// Dent pointue ; `tip` donne sa direction et sa longueur.
fn tooth(b: &mut Builder, p: [f64; 3], tip: [f64; 3], w: f64) {
    let to = DVec3::from(p) + DVec3::from(tip);
    b.limb(RAW, BONE, p, to.into(), [w, w * 0.18], o());
}
/// Couture : un fil et ses points croisés, à plat dans le plan de normale `n`.
pub fn seam(b: &mut Builder, from: [f64; 3], to: [f64; 3], n: [f64; 3]) {
    let (a, z) = (DVec3::from(from), DVec3::from(to));
    b.limb(RAW, THREAD, from, to, [0.012, 0.012], o());
    let d = (z - a).normalize();
    let side = d.cross(n.into()) * 0.065;
    let k = ((z - a).length() / 0.13).round().max(2.0) as usize;
    for i in 0..k {
        let p = a.lerp(z, (i as f64 + 0.5) / k as f64);
        b.limb(RAW, THREAD, (p - side + d * 0.02).into(), (p + side - d * 0.02).into(), [0.013, 0.013], o());
    }
}
/// Corps cousu dans son linceul, de la tête `from` aux pieds `to`.
pub fn shroud(b: &mut Builder, from: [f64; 3], to: [f64; 3], k: f64) {
    let (a, z) = (DVec3::from(from), DVec3::from(to));
    let at = |t: f64| -> [f64; 3] { a.lerp(z, t).into() };
    b.limb(RAW, CLOTH[0], at(0.0), at(0.1), [0.13 * k, 0.12 * k], o());
    b.limb(RAW, CLOTH[0], at(0.24), at(0.55), [0.21 * k, 0.17 * k], o());
    b.limb(RAW, CLOTH[0], at(0.5), at(0.93), [0.17 * k, 0.1 * k], o());
    b.ball(RAW, CLOTH[0], 0.12 * k, at(0.97), o());
    for (t, w) in [(0.16, 0.115), (0.44, 0.195), (0.66, 0.155), (0.86, 0.118)] {
        b.limb(RAW, THREAD, at(t), at(t + 0.012), [w * k, w * k], o());
    }
    // le sang a traversé
    b.ball(RAW, GORE, 0.1 * k, (a.lerp(z, 0.33) + DVec3::Y * 0.14 * k).into(), sized([1.0, 0.6, 1.0]));
}
/// Visage tanné, vidé de celui qui le portait ; dans le plan xy, tourné vers +z.
fn face(b: &mut Builder, p: [f64; 3], k: f64, c: &'static str) {
    within(b, DMat4::from_translation(p.into()) * DMat4::from_scale(DVec3::splat(k)), |b| {
        b.ball(RAW, c, 0.2, [0.0; 3], sized([0.8, 1.12, 0.22]));
        for s in SIDES {
            b.ball(RAW, PIT, 0.045, [s * 0.07, 0.05, 0.03], sized([1.2, 0.75, 0.6]));
        }
        b.ball(RAW, PIT, 0.06, [0.0, -0.1, 0.03], sized([0.85, 1.25, 0.5]));
        b.limb(RAW, c, [0.0, 0.04, 0.04], [0.0, -0.02, 0.055], [0.014, 0.022], o());
    });
}
/// Lanterne logée dans un crâne.
pub fn skull_lantern(b: &mut Builder, [x, y, z]: [f64; 3], yaw: f64, k: f64) {
    b.halo("#ffb04a", 1.1 * k, [x, y, z]);
    within(b, spin(x, y, z, yaw) * DMat4::from_scale(DVec3::splat(k)), |b| {
        b.ball(RAW, BONE, 0.15, [0.0, 0.03, 0.0], sized([0.92, 0.9, 1.05]));
        b.cuboid(RAW, BONE_D, [0.14, 0.09, 0.11], [0.0, -0.1, 0.07], o());
        for s in SIDES {
            b.ball("glow", glow_color("#ffb04a", 2.6), 0.052, [s * 0.06, 0.02, 0.125], o());
        }
        b.cuboid("glow", glow_color("#ffb04a", 2.2), [0.09, 0.025, 0.02], [0.0, -0.09, 0.13], o());
    });
}
/// Mur de peaux tendues, dans le plan xy tourné vers +z : `w` de large, `h` de haut.
fn hide(b: &mut Builder, r: &mut Rng, m: DMat4, w: f64, h: f64) {
    within(b, m, |b| {
        let n = (w / 0.72).round() as usize;
        let mut x = -w / 2.0;
        for i in 0..n {
            let next = if i + 1 == n { w / 2.0 } else { -w / 2.0 + w * ((i as f64 + 1.0 + (r.next() - 0.5) * 0.4) / n as f64) };
            let cut = h * (0.3 + r.next() * 0.4);
            for (y0, y1) in [(0.0, cut), (cut, h)] {
                // la peau se bombe entre les coutures
                b.cuboid(RAW, SKIN[r.index(4)], [next - x - 0.015, y1 - y0 - 0.015, 0.07], [(x + next) / 2.0, (y0 + y1) / 2.0, 0.0], rot([0.0, 0.0, (r.next() - 0.5) * 0.04]));
            }
            let n = [0.0, 0.0, 1.0];
            seam(b, [x + 0.04, cut, 0.042], [next - 0.04, cut + (r.next() - 0.5) * 0.08, 0.042], n);
            if i > 0 {
                seam(b, [x, 0.05, 0.042], [x + (r.next() - 0.5) * 0.06, h - 0.05, 0.042], n);
            }
            x = next;
        }
    });
}

// ------------------------------------------------------------------ la chaumière d'os et de peau

/// Mêmes murs, même toit, mêmes fenêtres que la maison de Cottage Garden. Seule la matière a changé.
pub fn cottage() -> Builder {
    let mut b = Builder::new();
    let b = &mut b;
    let mut r = Rng::new(3);
    let (w, d) = (PLAN.w, PLAN.d);
    let (x1, z1) = (w / 2.0, d / 2.0);
    let (h0, h1, rise) = (0.32, 2.25, 1.75);

    // fondations de crânes
    b.cuboid("stone", "#8d8494", [w + 0.1, h0 + 0.5, d + 0.1], [0.0, h0 / 2.0 - 0.27, 0.0], o());
    for i in 0..13 {
        let x = -x1 + 0.12 + i as f64 * (w - 0.24) / 12.0;
        if (x + 0.78).abs() > 0.6 {
            skull(b, [x, 0.17, z1 + 0.06], (r.next() - 0.5) * 0.7, 1.05);
        }
        skull(b, [x, 0.17, -z1 - 0.06], PI, 1.05);
    }
    for i in 0..10 {
        let z = -z1 + 0.16 + i as f64 * (d - 0.32) / 9.0;
        skull(b, [x1 + 0.06, 0.17, z], PI / 2.0 + (r.next() - 0.5) * 0.7, 1.05);
        skull(b, [-x1 - 0.06, 0.17, z], -PI / 2.0, 1.05);
    }

    // les murs : des peaux cousues, tendues entre les os
    b.cuboid(RAW, SKIN[2], [w - 0.06, h1 - h0, d - 0.06], [0.0, (h0 + h1) / 2.0, 0.0], o());
    for (at, yaw, long) in [([0.0, z1], 0.0, w), ([x1, 0.0], PI / 2.0, d), ([0.0, -z1], PI, w), ([-x1, 0.0], -PI / 2.0, d)] {
        hide(b, &mut r, spin(at[0], h0, at[1], yaw), long, h1 - h0);
    }
    for s in SIDES {
        let (a, c, t) = (DVec3::new(s * x1, h1, -z1), DVec3::new(s * x1, h1, z1), DVec3::new(s * x1, h1 + rise, 0.0));
        b.add(&Geo::triangles(&if s > 0.0 { [c, a, t] } else { [a, c, t] }), RAW, SKIN[3], o());
        for (u, v) in [([h1 + 0.1, 0.55], [h1 + 1.2, 0.3]), ([h1 + 0.1, -0.7], [h1 + 1.0, -0.42])] {
            seam(b, [s * (x1 + 0.012), u[0], u[1]], [s * (x1 + 0.012), v[0], v[1]], [s, 0.0, 0.0]);
        }
    }
    // quelqu'un qu'on reconnaît encore, dans le mur
    face(b, [1.52, 1.5, z1 + 0.05], 1.25, SKIN[1]);
    within(b, spin(x1 + 0.05, 1.42, -0.62, PI / 2.0), |b| face(b, [0.0; 3], 1.25, SKIN[1]));

    // la charpente
    for x in SIDES {
        for z in SIDES {
            bone(b, [x * x1, h0 - 0.1, z * z1], [x * x1, h1 + 0.02, z * z1], 0.16);
        }
        for z in SIDES {
            bone(b, [x * (x1 + 0.03), h0 + 0.1, z * (z1 - 0.25)], [x * (x1 + 0.03), h0 + 1.05, z * (z1 - 0.75)], 0.075);
        }
        bone(b, [x * (x1 + 0.02), h1 - 0.02, -z1 + 0.15], [x * (x1 + 0.02), h1 - 0.02, z1 - 0.15], 0.1);
        spine(b, [x * (x1 + 0.03), h1 + 0.1, 0.0], [x * (x1 + 0.03), h1 + rise - 0.2, 0.0], 9, 0.07, [x * 0.7, 0.0, 0.0]);
        // les côtes du pignon
        for i in 0..3 {
            let y = h1 + 0.25 + i as f64 * 0.42;
            let q = (1.35 - i as f64 * 0.42) * 0.8;
            for z in SIDES {
                rib(b, [x * (x1 + 0.05), y + 0.12, z * 0.06], [x * (x1 + 0.09), y + 0.16, z * q * 0.75], [x * (x1 + 0.04), y - 0.2, z * q], 0.045);
            }
        }
    }
    for z in SIDES {
        bone(b, [-x1 + 0.1, h1 - 0.06, z * (z1 + 0.02)], [-0.05, h1 - 0.08, z * (z1 + 0.02)], 0.1);
        bone(b, [0.05, h1 - 0.08, z * (z1 + 0.02)], [x1 - 0.1, h1 - 0.06, z * (z1 + 0.02)], 0.1);
    }

    // le toit : des peaux écorchées, posées comme des tuiles
    let run = z1 + 0.42;
    let len = run.hypot(rise * (run / z1));
    let ang = rise.atan2(z1);
    let over = 0.36;
    let ridge = h1 + rise + 0.1;
    let (sa, ca) = ang.sin_cos();
    let raw = ["#6e1b17", "#7f2720", "#591311", "#8a3a2c"];
    for s in SIDES {
        b.cuboid(RAW, GORE, [w + over * 2.0 - 0.12, 0.1, len - 0.04], [0.0, ridge - (sa * len) / 2.0 - 0.05, (s * ca * len) / 2.0], rot([s * ang, 0.0, 0.0]));
        let (rows, n) = (6, 9);
        for i in 0..rows {
            let step = len / rows as f64;
            for j in 0..n {
                let tw = (w + over * 2.0) / n as f64;
                let x = -x1 - over + (j as f64 + 0.5 + if i % 2 == 1 { 0.22 } else { -0.22 }) * tw;
                let along = (i as f64 + 0.52) * step;
                let lift = 0.06 + r.next() * 0.03;
                let p = [x, ridge - sa * along + ca * lift, s * (ca * along + sa * lift)];
                let pale = r.next() > 0.8;
                let c = if pale { SKIN[r.index(4)] } else { raw[r.index(4)] };
                let turn = [s * (ang - 0.1), (r.next() - 0.5) * 0.12, (r.next() - 0.5) * 0.05];
                let size = [tw * (0.98 + r.next() * 0.14), 0.05, step * (1.15 + r.next() * 0.25)];
                b.cuboid(RAW, c, size, p, rot(turn));
                if pale || r.next() > 0.6 {
                    // recousue par-dessus sa voisine
                    let n = [0.0, ca, s * sa];
                    let up = DVec3::from(p) + DVec3::from(n) * 0.032;
                    seam(b, (up - DVec3::X * tw * 0.4).into(), (up + DVec3::X * tw * 0.4).into(), n);
                }
            }
        }
        // la rive : deux défenses qui se croisent au faîte
        for x in SIDES {
            let q = x * (x1 + over - 0.02);
            let low = [q, ridge - sa * len - 0.05, s * ca * len];
            rib(b, low, [q + x * 0.03, ridge - sa * len * 0.42 + 0.24, s * (ca * len * 0.5 + 0.2)], [q, ridge + 0.42, s * -0.3], 0.1);
        }
    }
    spine(b, [-x1 - over + 0.1, ridge + 0.05, 0.0], [x1 + over - 0.1, ridge + 0.05, 0.0], 17, 0.12, [0.0, 1.0, 0.0]);

    // la cheminée : des têtes empilées
    b.cuboid(RAW, PIT, [0.46, 2.0, 0.46], [1.05, h1 + 1.35, -0.72], o());
    for i in 0..7 {
        for j in 0..4 {
            let a = j as f64 * PI / 2.0 + i as f64 * 0.42 + 0.3;
            skull(b, [1.05 + a.sin() * 0.22, h1 + 0.55 + i as f64 * 0.3, -0.72 + a.cos() * 0.22], a, 1.35);
        }
    }

    // les fenêtres regardent
    let sill = 1.35;
    let q = PI / 2.0;
    for (at, face, w, h) in [
        ([0.62, sill, z1], 0.0, 0.95, 0.74),
        ([x1, sill, 0.35], q, 0.8, 0.74),
        ([x1, h1 + 0.4, 0.0], q, 0.5, 0.42),
        ([-x1, sill, -0.3], -q, 0.7, 0.74),
        ([-x1, h1 + 0.4, 0.0], -q, 0.5, 0.42),
        ([-0.95, sill, -z1], PI, 0.68, 0.74),
        ([0.75, sill, -z1], PI, 0.68, 0.74),
    ] {
        within(b, spin(at[0], at[1], at[2], face), |b| {
            b.ball(RAW, GORE, 0.5, [0.0, 0.0, 0.04], sized([w * 1.22, h * 1.08, 0.16]));
            b.ball("glow", glow_color("#ffc766", 1.55), 0.5, [0.0, 0.0, 0.07], sized([w, h * 0.8, 0.18]));
            // la prunelle fendue
            b.ball(RAW, PIT, 0.5, [0.0, 0.0, 0.14], sized([w * 0.15, h * 0.7, 0.12]));
            // les paupières, et des phalanges en guise de cils
            for s in SIDES {
                rib(b, [-w * 0.62, 0.0, 0.06], [0.0, s * h * 0.98, 0.2], [w * 0.62, 0.0, 0.06], 0.02);
                for i in 0..5 {
                    let t = (i as f64 - 2.0) / 2.6;
                    let y = s * h * 0.46 * (1.0 - t * t);
                    b.limb(RAW, SKIN[1], [t * w * 0.62 - w * 0.12, y, 0.1], [t * w * 0.62 + w * 0.12, y, 0.1], [0.055, 0.055], o());
                    b.limb(RAW, BONE, [t * w * 0.62, y + s * 0.04, 0.12], [t * w * 0.8, y + s * 0.18, 0.2], [0.022, 0.009], o());
                }
            }
        });
    }

    // la porte est une bouche
    let dx = -0.78;
    within(b, spin(dx, 0.0, z1, 0.0), |b| {
        b.ball(RAW, GORE, 0.5, [0.0, h0 + 0.78, 0.02], sized([1.22, 1.9, 0.24]));
        b.ball(RAW, PIT, 0.5, [0.0, h0 + 0.76, 0.06], sized([0.96, 1.6, 0.24]));
        b.ball("glow", glow_color("#ff7a30", 1.2), 0.5, [0.0, h0 + 0.42, 0.13], sized([0.34, 0.5, 0.12]));
        for i in 0..7 {
            let t = (i as f64 - 3.0) / 3.0;
            let y = (1.0 - t * t * 0.8).sqrt();
            let long = 0.2 + (i * 5 % 3) as f64 * 0.06;
            tooth(b, [t * 0.42, h0 + 0.76 + y * 0.76, 0.16], [-t * 0.05, -long, 0.02], 0.055);
            tooth(b, [t * 0.42, h0 + 0.76 - y * 0.74, 0.17], [-t * 0.05, long * 0.8, 0.02], 0.055);
        }
        // le perron : une langue
        b.ball(RAW, FLESH, 0.5, [0.0, 0.18, 0.34], Opts { r: [0.3, 0.0, 0.0], ..sized([0.7, 0.2, 1.1]) });
        b.limb(RAW, GORE, [0.0, 0.28, 0.2], [0.0, 0.15, 0.75], [0.03, 0.02], o());
    });
    // le porche, sur deux fémurs
    let ph = h0 + 2.08;
    for s in SIDES {
        bone(b, [dx + s * 0.62, 0.12, z1 + 0.72], [dx + s * 0.62, 2.08, z1 + 0.72], 0.1);
        for i in 0..3 {
            for j in 0..3 {
                let (i, j) = (i as f64, j as f64);
                let p = [dx + s * (0.14 + i * 0.27), ph + 0.35 - i * 0.195, z1 + 0.12 + j * 0.31];
                b.cuboid(RAW, raw[r.index(4)], [0.36, 0.05, 0.35], p, rot([(r.next() - 0.5) * 0.1, (r.next() - 0.5) * 0.14, -s * 0.6]));
            }
        }
        bone(b, [dx + s * 0.04, ph + 0.42, z1 + 0.95], [dx + s * 0.8, ph - 0.12, z1 + 0.95], 0.06);
        // des mains pendent à l'auvent
        hand(b, [dx + s * 0.38, ph + 0.02, z1 + 0.9], s * 0.4, [PI, 0.3, 0.75], SKIN[1]);
    }
    bone(b, [dx - 0.6, ph - 0.03, z1 + 0.72], [dx + 0.6, ph - 0.03, z1 + 0.72], 0.07);
    skull(b, [dx, ph + 0.4, z1 + 0.98], 0.0, 1.5);
    skull_lantern(b, [dx + 0.84, 1.55, z1 + 0.24], 0.3, 1.15);
    b.limb(RAW, BONE_D, [dx + 0.84, 1.72, z1], [dx + 0.84, 1.75, z1 + 0.26], [0.025, 0.025], o());

    // le tonneau n'a jamais contenu de pluie ; le bois de chauffage n'est pas du bois
    let gx = x1 + 0.36;
    b.cyl("wood", "#a86f48", [0.23, 0.23, 0.62], [gx, 0.28, 1.1], o());
    for y in [0.42, 0.14] {
        b.cyl("flat", "#5a5468", [0.25, 0.25, 0.06], [gx, y, 1.1], o());
    }
    b.cyl(RAW, GORE, [0.2, 0.2, 0.03], [gx, 0.6, 1.1], o());
    hand(b, [gx, 0.78, 1.1], 1.0, [0.2, 0.7, 0.9], SKIN[1]);
    for i in 0..4 {
        for j in 0..7 - i {
            let p = [x1 + 0.38, 0.1 + i as f64 * 0.17, -1.35 + j as f64 * 0.2 + i as f64 * 0.1];
            let tilt = (r.next() - 0.5) * 0.06;
            bone_of(b, if r.next() > 0.4 { BONE } else { BONE_D }, [p[0] - 0.22, p[1] - tilt, p[2]], [p[0] + 0.24, p[1] + tilt, p[2]], 0.075);
        }
    }
    std::mem::take(b)
}

// ------------------------------------------------------------------ le campement

/// L'étal : la toile est cousue de peaux, et la marchandise regarde passer le client.
pub fn stall(b: &mut Builder) {
    for i in 0..7 {
        let x = (i as f64 - 3.0) * 0.33;
        let n = [0.0, 0.96, 0.27];
        seam(b, [x, 2.16, -0.6], [x, 1.8, 0.88], n);
    }
    // des yeux, au détail
    for i in 0..15 {
        let (u, v) = ((i % 5) as f64, (i / 5) as f64);
        eye(b, [-0.86 + v * 0.3 + (u % 2.0) * 0.12, 0.88, 0.22 + u * 0.095], TO_EYE + (i as f64 * 2.3).sin() * 0.9, 0.078);
    }
    // des bocaux : un œil, un doigt, un cœur, une dent
    for (i, c) in ["#e0405a", "#4f9ff0", "#8ff07a", "#c77bff"].into_iter().enumerate() {
        let (x, z) = (0.12 + i as f64 * 0.26, 0.42 + (i % 2) as f64 * 0.12);
        b.cyl("glow", glow_color(c, 0.6), [0.1, 0.1, 0.05], [x, 0.84, z], o());
        for a in 0..5 {
            let (s, c) = (a as f64 * PI * 0.4).sin_cos();
            b.limb(RAW, "#8fa7a8", [x + c * 0.105, 0.83, z + s * 0.105], [x + c * 0.105, 1.08, z + s * 0.105], [0.008, 0.008], o());
        }
        b.cyl(RAW, "#5b4a40", [0.11, 0.11, 0.05], [x, 1.11, z], o());
        match i {
            0 => eye(b, [x, 0.96, z], TO_EYE, 0.075),
            1 => drop(b.limb(RAW, SKIN[1], [x - 0.02, 0.88, z], [x + 0.03, 1.05, z], [0.034, 0.028], o())),
            2 => heart(b, [x, 0.96, z], 0.42),
            _ => skull(b, [x, 0.96, z], TO_EYE, 0.55),
        }
    }
    // pendus à la barre : deux mains, un visage, un jambon qu'il vaut mieux ne pas regarder
    bone(b, [-1.05, 1.62, 0.6], [1.05, 1.62, 0.6], 0.045);
    for (x, k) in [(-0.92, 0.95), (-0.6, 0.85), (0.92, 0.9)] {
        b.limb("flat", "#5a5468", [x, 1.62, 0.6], [x, 1.5, 0.64], [0.014, 0.014], o());
        hand(b, [x, 1.44, 0.64], TO_EYE * 0.6, [PI, 0.35, k], SKIN[1]);
    }
    face(b, [0.42, 1.36, 0.68], 1.05, SKIN[3]);
    b.limb("flat", "#5a5468", [0.42, 1.62, 0.6], [0.42, 1.54, 0.68], [0.014, 0.014], o());
    // la balance : une dent contre une pièce
    b.limb("flat", "#ffcf5a", [0.98, 0.8, 0.3], [0.98, 1.16, 0.3], [0.018, 0.018], o());
    b.limb("flat", "#ffcf5a", [0.82, 1.12, 0.3], [1.12, 1.18, 0.3], [0.014, 0.014], o());
    // ce qui goutte du comptoir
    for i in 0..6 {
        let x = -0.9 + i as f64 * 0.33;
        b.limb(RAW, GORE, [x, 0.78, 0.71], [x + 0.01, 0.72 - (i * 7 % 5) as f64 * 0.09, 0.71], [0.025, 0.012], o());
    }
    b.ball(RAW, GORE, 0.34, [-0.3, 0.02, 0.98], sized([1.5, 0.08, 0.6]));
}
/// Un cœur, ses veines coupées.
pub fn heart(b: &mut Builder, [x, y, z]: [f64; 3], k: f64) {
    within(b, spin(x, y, z, TO_EYE) * DMat4::from_scale(DVec3::splat(k)), |b| {
        b.ball(RAW, FLESH, 0.2, [-0.06, 0.05, 0.0], sized([0.9, 1.0, 0.85]));
        b.ball(RAW, FLESH, 0.18, [0.1, 0.06, 0.0], sized([0.85, 1.0, 0.85]));
        b.limb(RAW, FLESH, [0.0, 0.0, 0.0], [0.05, -0.24, 0.03], [0.19, 0.05], o());
        b.limb(RAW, GORE, [-0.02, 0.18, 0.0], [-0.08, 0.38, 0.0], [0.06, 0.05], o());
        b.limb(RAW, "#2f4a55", [0.1, 0.2, 0.0], [0.17, 0.36, 0.03], [0.05, 0.04], o());
        b.limb(RAW, GORE, [-0.16, 0.05, 0.13], [0.05, -0.12, 0.17], [0.014, 0.01], o());
    });
}
/// La forge fond ce qu'on lui donne : la gueule du four a des dents, le râtelier porte scies et crocs.
pub fn forge(b: &mut Builder) {
    for i in 0..7 {
        let t = (i as f64 - 3.0) / 3.0;
        tooth(b, [t * 0.3, 1.23 - t * t * 0.03, 0.36], [0.0, -0.15 - (i % 2) as f64 * 0.05, 0.03], 0.05);
        tooth(b, [t * 0.3, 0.74, 0.37], [0.0, 0.12 + (i % 2) as f64 * 0.04, 0.02], 0.05);
    }
    for s in SIDES {
        // la hotte a des orbites
        b.ball(RAW, PIT, 0.13, [s * 0.27, 1.44, 0.3], sized([1.1, 0.8, 0.5]));
        b.ball("glow", glow_color("#ff8a2e", 1.6), 0.04, [s * 0.27, 1.43, 0.37], o());
        rib(b, [s * 0.1, 2.05, 0.1], [s * 0.6, 2.1, 0.2], [s * 0.34, 1.6, 0.36], 0.05);
        rib(b, [s * 0.1, 2.4, 0.1], [s * 0.5, 2.45, 0.2], [s * 0.3, 1.98, 0.3], 0.045);
    }
    // le tas de combustible
    for (x, y, z, a) in [(-0.95, 0.12, 0.45, 0.6), (-1.12, 0.12, 0.12, 1.2), (-0.9, 0.12, 0.05, 0.2), (-1.0, 0.36, 0.25, 0.8)] {
        skull(b, [x, y, z], a, 1.1);
    }
    bone(b, [-1.3, 0.1, 0.5], [-0.8, 0.14, 0.75], 0.055);
    // sur l'enclume, une main ferrée
    hand(b, [-0.34, 0.69, 1.15], -0.9, [1.35, 0.5, 0.6], SKIN[1]);
    for i in 0..3 {
        let z = -0.2 + i as f64 * 0.3;
        if i == 1 {
            // croc de boucher
            b.limb("flat", "#dfe4f2", [1.0, 0.95, z], [1.05, 0.35, z], [0.03, 0.03], o());
            rib(b, [1.05, 0.35, z], [1.1, 0.12, z + 0.16], [1.05, 0.38, z + 0.2], 0.03);
        } else {
            b.cuboid("flat", "#dfe4f2", [0.03, 0.62, 0.18], [1.05, 0.56, z], rot([0.0, 0.0, 0.2]));
            for j in 0..6 {
                b.add(&Geo::cone(0.035, 0.07, 4), "flat", "#dfe4f2", Opts { p: [1.0 + j as f64 * 0.02, 0.8 - j as f64 * 0.1, z + 0.11], ..rot([PI / 2.0, 0.0, 0.0]) });
            }
            b.limb(RAW, BONE, [0.94, 0.86, z], [0.9, 1.06, z], [0.035, 0.035], o());
            b.ball(RAW, GORE, 0.08, [1.09, 0.42, z + 0.02], sized([0.4, 1.4, 1.1]));
        }
    }
}
/// Le puits rend ceux qu'on y a jetés.
pub fn well(b: &mut Builder) {
    b.cyl(RAW, GORE, [0.5, 0.5, 0.05], [0.0, 0.44, 0.0], o());
    for (a, y, lean, curl) in [(0.2, 0.68, 0.5, 0.8), (0.95, 0.7, 0.55, 0.9), (1.55, 0.66, 0.4, 0.7), (3.4, 0.68, 0.5, 0.8), (4.6, 0.7, 0.5, 0.9)] {
        let (s, c) = f64::sin_cos(a);
        // agrippées à la margelle, de l'intérieur vers le dehors
        hand(b, [s * 0.46, y, c * 0.46], a, [lean + 0.5, curl, 0.92], if a < 1.0 { SKIN[1] } else { BONE });
    }
    hand(b, [-0.05, 0.86, -0.1], TO_EYE, [-0.1, 0.1, 1.15], SKIN[3]);
    // le seau remonte
    skull(b, [0.05, 1.12, 0.0], TO_EYE, 0.85);
    b.cyl(RAW, GORE, [0.1, 0.1, 0.02], [0.05, 1.07, 0.0], o());
}
/// La tente : une peau d'un seul tenant, et ceux qui n'en sont pas sortis.
pub fn tent(b: &mut Builder, w: f64, h: f64, d: f64) {
    for i in 0..4 {
        let z = (i as f64 - 1.5) * d / 5.0;
        for s in SIDES {
            seam(b, [s * w * 0.95, 0.12, z], [s * 0.08, h * 0.96, z], [s * 0.85, 0.52, 0.0]);
        }
    }
    for z in [-0.48, 0.48] {
        for s in SIDES {
            rib(b, [s * w * 1.12, 0.0, z * d], [s * w * 0.9, h * 0.75, z * d * 1.05], [s * -0.14, h + 0.3, z * d], 0.06);
        }
    }
    within(b, spin(w * 0.56, h * 0.5, 0.15, PI / 2.0) * DMat4::from_rotation_x(-0.55), |b| face(b, [0.0; 3], 1.5, SKIN[1]));
    // deux pieds dépassent
    for s in SIDES {
        b.limb(RAW, SKIN[1], [s * 0.14, 0.08, d * 0.3], [s * 0.17, 0.08, d * 0.56], [0.075, 0.06], o());
        b.limb(RAW, SKIN[1], [s * 0.17, 0.08, d * 0.58], [s * 0.22, 0.25, d * 0.6], [0.06, 0.045], o());
    }
}
/// Le panneau : on n'y cherche pas des héros, on y épingle les disparus.
pub fn board(b: &mut Builder) {
    for (i, [px, py]) in [[-0.4, 1.2], [-0.02, 1.02], [0.4, 1.2], [0.36, 0.8], [-0.38, 0.8]].into_iter().enumerate() {
        if i % 2 == 0 {
            face(b, [px, py, 0.06], 0.78, SKIN[i % 4]);
        } else {
            b.cuboid(RAW, SKIN[1], [0.26, 0.28, 0.03], [px, py, 0.05], rot([0.0, 0.0, 0.1]));
            for j in 0..3 {
                b.cuboid(RAW, GORE, [0.18 - j as f64 * 0.03, 0.022, 0.02], [px, py + 0.06 - j as f64 * 0.07, 0.07], o());
            }
        }
        b.cuboid("flat", "#5a5468", [0.04, 0.04, 0.05], [px, py + 0.17, 0.1], o());
    }
    for s in SIDES {
        hand(b, [s * 0.66, 1.62, 0.06], 0.0, [0.0, 0.2, 0.7], BONE);
    }
}
/// L'arche d'entrée est une mâchoire.
pub fn arch(b: &mut Builder) {
    for s in SIDES {
        spine(b, [s * 1.35, 0.3, 0.13], [s * 1.35, 2.9, 0.13], 11, 0.1, [0.0, 0.0, 0.9]);
        for i in 0..5 {
            let x = s * (0.16 + i as f64 * 0.27);
            let y = 3.24 - i as f64 * 0.07;
            tooth(b, [x, y - 0.26, 0.26], [0.0, -0.34 - (i % 2) as f64 * 0.12, 0.03], 0.075);
        }
        for i in 0..6 {
            let x = s * (0.2 + i as f64 * 0.29);
            seam(b, [x, 3.35 - i as f64 * 0.076, -0.3], [x, 3.35 - i as f64 * 0.076, 0.32], [0.0, 1.0, 0.0]);
        }
    }
    // l'enseigne souhaite la bienvenue à sa façon
    face(b, [-0.36, 2.3, 0.12], 0.95, SKIN[1]);
    face(b, [0.36, 2.3, 0.12], 0.95, SKIN[3]);
    hand(b, [0.0, 2.16, 0.12], 0.0, [0.0, 0.1, 0.8], BONE);
}
/// Le banc : un paquet de grands os, liés.
pub fn bench(b: &mut Builder, len: f64) {
    for (x, y) in [(-0.1, 0.1), (0.1, 0.1), (0.0, 0.27)] {
        bone(b, [x, y, -len / 2.0], [x, y, len / 2.0], 0.13);
    }
    for z in SIDES {
        b.cyl(RAW, THREAD, [0.235, 0.235, 0.07], [0.0, 0.16, z * len * 0.25], rot([PI / 2.0, 0.0, 0.0]));
    }
}
/// Autour du feu, des têtes ; dedans, ce qui brûle.
pub fn hearth(b: &mut Builder, k: f64) {
    for i in 0..9 {
        let a = i as f64 / 9.0 * PI * 2.0;
        skull(b, [a.cos() * 0.44 * k, 0.1, a.sin() * 0.44 * k], PI / 2.0 - a, 0.95 * k);
    }
    for i in 0..5 {
        let a = i as f64 / 5.0 * PI * 2.0 + 0.3;
        bone_of(b, BONE_D, [a.cos() * 0.36 * k, 0.05, a.sin() * 0.36 * k], [a.cos() * 0.04, 0.34 * k, a.sin() * 0.04], 0.055 * k);
    }
}
/// Coupe de brasero : des doigts qui portent la flamme.
pub fn brazier(b: &mut Builder, h: f64) {
    for i in 0..6 {
        let (s, c) = (i as f64 / 6.0 * PI * 2.0).sin_cos();
        let mid = [s * 0.32, h + 0.08, c * 0.32];
        b.limb(RAW, BONE, [s * 0.1, h - 0.1, c * 0.1], mid, [0.05, 0.042], o());
        b.limb(RAW, BONE, mid, [s * 0.27, h + 0.32, c * 0.27], [0.042, 0.015], o());
    }
    spine(b, [0.0, 0.16, 0.1], [0.0, h - 0.1, 0.1], ((h / 0.13) as usize).max(3), 0.06, [0.0, 0.0, 0.8]);
}
/// Le réverbère : un avant-bras planté en terre, qui tend un crâne éclairé.
pub fn lamp_post(b: &mut Builder) {
    for s in SIDES {
        bone(b, [s * 0.06, -0.05, 0.0], [s * 0.035, 1.42, 0.02], 0.06);
    }
    within(b, spin(0.0, 1.5, 0.04, 0.0) * DMat4::from_rotation_x(0.75), |b| hand(b, [0.0; 3], 0.0, [0.0, 0.75, 1.15], BONE));
    b.limb(RAW, THREAD, [0.0, 1.74, 0.42], [0.0, 1.5, 0.45], [0.012, 0.012], o());
    skull_lantern(b, [0.0, 1.36, 0.45], 0.0, 1.2);
    b.ball("bark", "#6e4636", 0.22, [0.0, -0.02, 0.0], sized([1.1, 0.5, 1.1]));
}
/// Piquet de clôture : un fémur, parfois coiffé.
pub fn picket(b: &mut Builder, [x, y, z]: [f64; 3], h: f64, lean: f64, i: usize) {
    bone_of(b, if i % 3 == 1 { BONE_D } else { BONE }, [x, y - h * 0.5, z], [x + lean, y + h * 0.5, z + lean], 0.085);
    if i % 4 == 2 {
        skull(b, [x + lean, y + h * 0.5 + 0.16, z + lean], TO_EYE + lean * 5.0, 1.0);
    }
}
/// Caisses et tonneau : la marchandise n'a pas fini de bouger.
pub fn crates(b: &mut Builder) {
    b.cyl(RAW, PIT, [0.19, 0.19, 0.03], [-0.36, 0.57, 0.42], o());
    skull(b, [-0.42, 0.62, 0.46], 0.9, 0.95);
    skull(b, [-0.28, 0.6, 0.36], 0.3, 0.85);
    bone(b, [-0.5, 0.5, 0.3], [-0.24, 0.92, 0.44], 0.045);
    // une main a trouvé le jour entre deux planches
    hand(b, [0.2, 0.3, 0.3], 0.35, [1.25, 0.5, 0.85], SKIN[1]);
    hand(b, [0.72, 0.26, 0.38], 0.5, [1.1, 0.2, 0.7], BONE);
    b.ball(RAW, GORE, 0.3, [0.2, -0.0, 0.5], sized([1.4, 0.07, 0.8]));
}
/// L'étendard est une peau entière.
pub fn flag(b: &mut Builder) {
    for i in 0..5 {
        let x = 0.12 + i as f64 * 0.19;
        let tall = [0.66, 0.6, 0.62, 0.5, 0.34][i];
        b.cuboid(RAW, SKIN[(i * 3) % 4], [0.21, tall, 0.035], [x, (i as f64 * 2.1).sin() * 0.05, (i as f64 * 1.3).sin() * 0.05], rot([0.0, 0.0, (i as f64 * 1.7).sin() * 0.1]));
        if i > 0 {
            seam(b, [x - 0.095, -0.2, 0.045], [x - 0.095, 0.2, 0.045], [0.0, 0.0, 1.0]);
        }
    }
    face(b, [0.36, 0.02, 0.07], 1.35, SKIN[1]);
    for y in [-0.26, 0.26] {
        // les bras flottent encore
        b.limb(RAW, SKIN[2], [0.75, y * 0.7, 0.0], [1.12, y * 1.4, 0.05], [0.05, 0.025], o());
    }
}
/// La borne : une main de géant tient la pierre.
pub fn waypoint(b: &mut Builder) {
    for i in 0..5 {
        let a = i as f64 / 5.0 * PI * 2.0 + 0.5;
        let (s, c) = a.sin_cos();
        let p = |q: f64, y: f64| [s * q, y, c * q];
        for (from, to, w) in [(p(0.86, 0.05), p(1.02, 0.45), 0.115), (p(1.02, 0.45), p(0.9, 0.82), 0.1), (p(0.9, 0.82), p(0.66, 1.02), 0.08)] {
            bone(b, from, to, w);
        }
    }
}
/// Un coffre qui a faim : des dents au bord de la caisse…
pub fn maw(b: &mut Builder) {
    for i in 0..8 {
        tooth(b, [-0.33 + i as f64 * 0.094, 0.34, 0.25], [0.0, 0.1 + (i * 3 % 4) as f64 * 0.018, 0.02], 0.034);
    }
    for s in SIDES {
        // des doigts lui servent de pieds
        for z in [-0.16, 0.16] {
            b.limb(RAW, BONE, [s * 0.34, 0.12, z], [s * 0.5, 0.16, z * 1.2], [0.04, 0.034], o());
            b.limb(RAW, BONE, [s * 0.5, 0.16, z * 1.2], [s * 0.54, 0.0, z * 1.3], [0.034, 0.014], o());
        }
    }
}
/// … d'autres sous le couvercle, et un œil à la place de la serrure.
pub fn maw_lid(b: &mut Builder) {
    for i in 0..7 {
        tooth(b, [-0.28 + i as f64 * 0.094, 0.0, 0.5], [0.0, -0.11 - (i * 5 % 3) as f64 * 0.02, 0.0], 0.034);
    }
    eye(b, [0.0, 0.1, 0.49], 0.0, 0.085);
}
/// Ce qu'il garde : une langue et des dents d'or.
pub fn maw_gold(b: &mut Builder) {
    b.ball(RAW, FLESH, 0.24, [0.0, 0.02, 0.06], sized([0.9, 0.3, 1.1]));
    for i in 0..7 {
        b.limb("glow", glow_color("#ffd45a", 1.6), [(i as f64 - 3.0) * 0.085, 0.05, (i as f64 * 2.4).sin() * 0.12], [(i as f64 - 3.0) * 0.085, 0.13, (i as f64 * 2.4).sin() * 0.12], [0.035, 0.012], o());
    }
}

// ------------------------------------------------------------------ passages

/// Panneau indicateur : un bras montre la route.
pub fn pointer(b: &mut Builder, i: usize) {
    let c = if i.is_multiple_of(2) { BONE } else { SKIN[1] };
    b.limb(RAW, c, [0.0, 0.0, 0.08], [0.5, 0.0, 0.08], [0.07, 0.05], o());
    b.ball(RAW, c, 0.09, [0.6, 0.0, 0.08], sized([1.1, 0.95, 0.6]));
    b.limb(RAW, c, [0.66, 0.05, 0.08], [0.82, 0.055, 0.08], [0.03, 0.028], o());
    b.limb(RAW, c, [0.82, 0.055, 0.08], [0.98, 0.04, 0.08], [0.028, 0.014], o());
    for j in 0..3 {
        // les autres doigts sont repliés
        let y = 0.0 - j as f64 * 0.045;
        b.limb(RAW, c, [0.67, y, 0.1], [0.72, y - 0.01, 0.14], [0.028, 0.024], o());
        b.limb(RAW, c, [0.72, y - 0.01, 0.14], [0.62, y - 0.02, 0.17], [0.024, 0.016], o());
    }
    b.cyl("flat", "#5a5468", [0.035, 0.035, 0.1], [0.02, 0.0, 0.15], rot([PI / 2.0, 0.0, 0.0]));
    if c != BONE {
        b.limb(RAW, GORE, [-0.02, 0.0, 0.08], [0.06, 0.0, 0.08], [0.078, 0.076], o());
    }
}
/// La barque du passeur : une cage thoracique, et son dernier client.
pub fn boat(b: &mut Builder) {
    for i in 0..7 {
        let t = i as f64 / 6.0 * 2.0 - 1.0;
        let w = 0.42 * (1.0 - t * t * 0.75).sqrt();
        for s in SIDES {
            rib(b, [0.0, -0.06, t * 0.76], [s * w * 1.5, -0.08, t * 0.78], [s * w * 1.02, 0.46, t * 0.8], 0.045);
        }
    }
    spine(b, [0.0, 0.3, 0.86], [0.0, 0.62, 1.12], 4, 0.055, [0.0, 0.2, 0.7]);
    skull(b, [0.0, 0.76, 1.12], 0.0, 1.35);
    shroud(b, [0.0, 0.2, -0.62], [0.0, 0.2, 0.62], 0.95);
}
/// Un noyé tend la main hors de l'eau.
pub fn drowned(b: &mut Builder, p: [f64; 3], yaw: f64, i: usize) {
    hand(b, p, yaw, [[0.15, -0.3, 0.45][i % 3], [0.15, 0.6, 0.4][i % 3], 1.1], if i.is_multiple_of(2) { SKIN[1] } else { BONE });
}

// ------------------------------------------------------------------ la ferme

/// Le moulin broie des os : ses pieds en sont faits, sa porte les avale, la farine en sort.
pub fn mill(b: &mut Builder) {
    // le pied : une rangée de têtes, comme des moellons
    for i in 0..18 {
        let a = (i as f64 + 0.5) / 18.0 * PI * 2.0;
        let (s, c) = a.sin_cos();
        if (a - 0.62).abs() > 0.4 {
            skull(b, [s * 1.5, 0.3, c * 1.5], a, 1.45);
            if i % 2 == 0 {
                skull(b, [s * 1.46, 0.74, c * 1.46], a + 0.1, 1.35);
            }
        }
        // les nervures du fût
        if i % 2 == 0 {
            bone(b, [s * 1.27, 1.3, c * 1.27], [s * 1.0, 4.1, c * 1.0], 0.085);
        }
    }
    // coutures de l'enduit : c'était de la peau
    for i in 0..5 {
        let a = 0.1 + i as f64 * 0.42;
        let (s, c) = a.sin_cos();
        seam(b, [s * 1.2, 1.7, c * 1.2], [s * 1.06, 3.4, c * 1.06], [s, 0.1, c]);
    }
    // la porte est une gueule, la trémie déborde
    within(b, spin(0.62f64.sin() * 1.5, 0.0, 0.62f64.cos() * 1.5, 0.62), |b| {
        b.ball(RAW, GORE, 0.5, [0.0, 0.74, 0.1], sized([1.12, 1.6, 0.4]));
        b.ball(RAW, PIT, 0.5, [0.0, 0.72, 0.17], sized([0.86, 1.32, 0.4]));
        b.ball("glow", glow_color("#ff7a30", 1.3), 0.5, [0.0, 0.62, 0.32], sized([0.28, 0.5, 0.14]));
        for i in 0..6 {
            let t = (i as f64 - 2.5) / 2.5;
            let y = (1.0 - t * t * 0.8).sqrt() * 0.62;
            tooth(b, [t * 0.36, 0.72 + y, 0.36], [0.0, -0.24, 0.02], 0.06);
            tooth(b, [t * 0.36, 0.72 - y, 0.36], [0.0, 0.2, 0.02], 0.06);
        }
    });
    // une fenêtre laisse passer un bras
    within(b, spin(1.3f64.sin() * 1.1, 3.2, 1.3f64.cos() * 1.1, 1.3), |b| hand(b, [0.05, -0.05, 0.3], 0.0, [1.9, 0.25, 0.95], SKIN[1]));
}
/// Ce qui attend devant le moulin : la meule tachée, le grain, la farine, et ce qu'on en jette.
pub fn grist(b: &mut Builder) {
    // la meule, à plat, encore rouge
    b.cyl("stone", "#b5adb4", [0.62, 0.62, 0.2], [0.0, 0.12, 0.0], o());
    b.cyl(RAW, GORE, [0.5, 0.48, 0.03], [0.0, 0.235, 0.0], o());
    b.cyl(RAW, PIT, [0.12, 0.12, 0.04], [0.0, 0.25, 0.0], o());
    for i in 0..7 {
        let (s, c) = (i as f64 * 0.9).sin_cos();
        b.limb(RAW, FLESH, [c * 0.14, 0.255, s * 0.14], [c * 0.48, 0.255, s * 0.48], [0.018, 0.014], o());
    }
    hand(b, [0.34, 0.32, 0.16], 2.0, [1.3, 0.3, 0.8], SKIN[1]);
    b.limb(RAW, GORE, [0.5, 0.05, 0.3], [0.95, 0.0, 0.75], [0.07, 0.02], sized([1.0, 1.0, 1.0]));
    // deux sacs de farine : l'un a crevé
    for (x, z, k) in [(0.95, -0.35, 1.0), (1.3, 0.05, 0.85)] {
        b.ball(RAW, CLOTH[0], 0.3 * k, [x, 0.26 * k, z], sized([0.9, 1.1, 0.8]));
        b.limb(RAW, CLOTH[1], [x, 0.54 * k, z], [x + 0.03, 0.68 * k, z], [0.09, 0.12], o());
        b.cyl(RAW, THREAD, [0.1, 0.1, 0.03], [x, 0.56 * k, z], o());
        skull(b, [x + 0.12, 0.3 * k, z + 0.2 * k], TO_EYE, 0.5);
    }
    b.add(&Geo::cone(0.36, 0.2, 12), RAW, "#b7b0a2", Opts { p: [1.5, 0.08, 0.42], ..o() });
    bone(b, [1.34, 0.14, 0.42], [1.62, 0.3, 0.5], 0.035);
    tooth(b, [1.6, 0.12, 0.6], [0.02, 0.09, 0.0], 0.03);
}
/// Aile du moulin : un long os pour hampe, une peau pour toile.
pub fn sail(b: &mut Builder, i: usize) {
    bone(b, [0.0, 0.2, 0.06], [0.0, 1.5, 0.06], 0.075);
    bone(b, [0.0, 1.55, 0.06], [0.0, 2.75, 0.06], 0.065);
    for j in 0..5 {
        let y = 0.72 + j as f64 * 0.46;
        rib(b, [0.0, y - 0.2, 0.05], [0.4, y - 0.05, 0.1], [0.72, y - 0.28, 0.05], 0.04);
        if (i * 3 + j * 2) % 5 >= 2 {
            // tannée par le vent, la peau des ailes a pâli
            let c = ["#e6d3c4", "#d4bfb0", "#efdfd0"][(i + j) % 3];
            b.cuboid(RAW, c, [0.58, 0.47, 0.035], [0.36, y, -0.02], rot([0.0, 0.0, ((i + j) as f64 * 2.1).sin() * 0.09]));
            seam(b, [0.1, y - 0.2, 0.01], [0.62, y - 0.22, 0.01], [0.0, 0.0, 1.0]);
        }
    }
    if i.is_multiple_of(2) {
        face(b, [0.36, 1.66, 0.02], 1.1, SKIN[1]);
    }
}
/// La charrette livre le grain du jour.
pub fn cart(b: &mut Builder) {
    for (x, y, z, k) in [(-0.24, 0.72, 0.0, 1.0), (0.22, 0.72, 0.06, 1.0), (0.0, 1.0, -0.06, 1.05)] {
        shroud(b, [x, y, -0.66 + z], [x * 0.9, y - 0.02, 0.72 + z], k);
    }
    // un bras a glissé du drap
    b.limb(RAW, SKIN[1], [0.3, 1.0, -0.2], [0.56, 0.74, -0.12], [0.06, 0.05], o());
    hand(b, [0.62, 0.62, -0.1], PI / 2.0, [2.7, 0.3, 0.9], SKIN[1]);
    for s in SIDES {
        b.limb(RAW, SKIN[1], [s * 0.1, 1.0, 0.62], [s * 0.12, 1.0, 0.8], [0.06, 0.05], o());
        b.limb(RAW, SKIN[1], [s * 0.12, 1.0, 0.8], [s * 0.15, 1.16, 0.83], [0.05, 0.038], o());
    }
}
/// Meule : le grain en tas. Les grandes sont d'os, les petites sont des gerbes de corps.
pub fn heap(b: &mut Builder, r: &mut Rng, s: f64) {
    if s < 0.7 {
        for i in 0..4 {
            let (q, c) = (i as f64 * PI / 2.0 + 0.4).sin_cos();
            shroud(b, [q * 0.09, 1.12, c * 0.09], [q * 0.4, 0.1, c * 0.4], 0.78);
        }
        b.cyl(RAW, THREAD, [0.25, 0.25, 0.07], [0.0, 0.78, 0.0], o());
        return;
    }
    b.add(&Geo::cone(0.72 * s, 1.15 * s, 12), RAW, BONE_D, Opts { p: [0.0, 0.5 * s, 0.0], ..o() });
    for i in 0..34 {
        let t = (i as f64 / 34.0).powf(1.3);
        let (y, q) = ((0.06 + t * 1.02) * s, 0.7 * (1.0 - t * 0.86) * s);
        let a = i as f64 * 2.399;
        let (sn, c) = a.sin_cos();
        if i % 5 == 0 {
            skull(b, [sn * q, y + 0.08, c * q], a, 1.2);
        } else {
            let lean = (r.next() - 0.5) * 1.2;
            let l = 0.24 * s;
            bone_of(b, if i % 3 == 0 { BONE_D } else { BONE }, [sn * q - c * l, y - lean * 0.12, c * q + sn * l], [sn * q + c * l, y + lean * 0.12 + 0.05, c * q - sn * l], 0.052);
        }
    }
    skull(b, [0.0, 1.2 * s, 0.0], TO_EYE, 1.3);
}
/// L'épouvantail n'a jamais été de paille.
pub fn scarecrow(b: &mut Builder) {
    spine(b, [0.0, 0.95, 0.06], [0.0, 1.62, 0.06], 7, 0.055, [0.0, 0.0, -0.5]);
    for i in 0..4 {
        let y = 1.5 - i as f64 * 0.13;
        for s in SIDES {
            rib(b, [s * 0.03, y, 0.0], [s * (0.36 - i as f64 * 0.03), y + 0.02, 0.06], [s * 0.05, y - 0.13, 0.22], 0.028);
        }
    }
    for s in SIDES {
        bone(b, [s * 0.18, 1.5, 0.05], [s * 0.42, 1.47, 0.07], 0.045);
        bone(b, [s * 0.44, 1.47, 0.07], [s * 0.66, 1.46, 0.07], 0.038);
        within(b, spin(s * 0.7, 1.45, 0.07, 0.0) * DMat4::from_rotation_z(-s * 1.9), |b| hand(b, [0.0; 3], 0.0, [0.0, 0.4, 0.85], BONE));
        b.cyl(RAW, THREAD, [0.075, 0.075, 0.09], [s * 0.56, 1.46, 0.04], rot([0.0, 0.0, PI / 2.0]));
        bone(b, [s * 0.09, 0.92, 0.05], [s * 0.12, 0.5, 0.1], 0.05);
        bone(b, [s * 0.12, 0.48, 0.1], [s * 0.07, 0.1, 0.05], 0.042);
    }
    // ce qui reste du manteau
    b.cuboid(RAW, FLESH, [0.34, 0.42, 0.05], [-0.1, 1.2, -0.05], rot([0.05, 0.0, 0.1]));
    b.cuboid(RAW, GORE, [0.2, 0.5, 0.05], [0.14, 1.12, -0.05], rot([0.05, 0.0, -0.08]));
    skull(b, [0.0, 1.84, 0.08], 0.1, 1.3);
}

// ------------------------------------------------------------------ à l'ouest

/// Le cercle : ce ne sont pas des pierres dressées, ce sont des dents. Haute de `h`.
pub fn molar(b: &mut Builder, h: f64) {
    b.cuboid(RAW, BONE, [0.82, h * 0.9, 0.58], [0.0, h * 0.53, 0.0], o());
    b.ball(RAW, BONE, 0.45, [0.0, h * 0.42, 0.0], sized([0.98, 0.8, 0.74]));
    for (x, z) in [(-0.21, -0.13), (0.21, -0.13), (-0.21, 0.13), (0.21, 0.13)] {
        b.ball(RAW, BONE, 0.22, [x, h * 0.97, z], sized([1.0, 0.8, 0.8]));
    }
    b.ball(RAW, BONE_D, 0.12, [0.0, h * 1.0 + 0.02, 0.0], sized([1.6, 0.6, 1.0]));
    // la gencive
    b.ball(RAW, FLESH, 0.55, [0.0, 0.05, 0.0], sized([1.05, 0.5, 0.88]));
    b.ball(RAW, GORE, 0.5, [0.05, 0.0, 0.1], sized([1.3, 0.2, 1.1]));
    // une carie, où luit la rune
    b.ball(RAW, PIT, 0.13, [0.24, h * 0.8, 0.27], sized([1.0, 1.3, 0.5]));
}
/// L'autel : la rigole est pleine, l'offrande bat encore.
pub fn altar(b: &mut Builder) {
    b.cyl(RAW, GORE, [0.42, 0.42, 0.03], [0.0, 0.84, 0.0], o());
    for i in 0..7 {
        let (s, c) = (i as f64 * 0.9 + 0.2).sin_cos();
        let long = 0.25 + (i * 5 % 4) as f64 * 0.12;
        b.limb(RAW, GORE, [s * 0.6, 0.8, c * 0.6], [s * 0.55, 0.8 - long, c * 0.55], [0.045, 0.02], o());
    }
    for i in 0..6 {
        let a = i as f64 / 6.0 * PI * 2.0 + 0.3;
        // des suppliants, bras levés
        hand(b, [a.sin() * 0.82, 0.32, a.cos() * 0.82], a + PI, [0.25, 0.25, 0.95], if i % 2 == 0 { BONE } else { SKIN[1] });
    }
}
pub fn relic(b: &mut Builder) {
    heart(b, [0.0, 0.0, 0.0], 1.25);
    for i in 0..5 {
        let a = i as f64 / 5.0 * PI * 2.0;
        let (s, c) = a.sin_cos();
        rib(b, [0.0, 0.48, 0.0], [s * 0.62, 0.3, c * 0.62], [s * 0.1, -0.5, c * 0.1], 0.028);
    }
}
/// Les tombes sont vides : le meunier est passé.
pub fn grave(b: &mut Builder, i: usize) {
    b.cuboid(RAW, PIT, [0.62, 0.05, 1.05], [0.0, 0.05, 0.68], o());
    for s in SIDES {
        b.limb("flat", "#8a6248", [s * 0.4, 0.0, 0.2], [s * 0.42, 0.0, 1.2], [0.13, 0.11], o());
    }
    match i % 3 {
        0 => {
            // le couvercle, jeté de côté
            b.cuboid("wood", "#9a6446", [0.5, 0.05, 1.0], [0.62, 0.2, 0.7], rot([0.0, 0.15, -0.5]));
            b.cuboid("wood", "#704636", [0.08, 0.07, 0.5], [0.63, 0.23, 0.72], rot([0.0, 0.15, -0.5]));
        }
        1 => {
            // celui-ci a voulu rester
            hand(b, [-0.12, 0.2, 0.5], TO_EYE, [0.1, 0.35, 1.1], BONE);
            hand(b, [0.18, 0.12, 0.9], 0.3, [1.0, 0.8, 1.0], BONE);
        }
        _ => {
            // la pelle
            b.limb("wood", "#b98156", [0.36, 0.0, 0.5], [0.5, 1.0, 0.42], [0.026, 0.026], o());
            b.cuboid("flat", "#7d7890", [0.2, 0.26, 0.03], [0.35, 0.03, 0.51], rot([0.0, 0.2, -0.13]));
            skull(b, [-0.3, 0.16, 1.25], 0.5, 1.05);
        }
    }
}
/// Le caveau : on frappe de l'intérieur.
pub fn vault(b: &mut Builder) {
    for (x, y) in [(-0.2, 0.6), (0.08, 0.95), (0.24, 0.45)] {
        hand(b, [x, y, 0.82], 0.0, [0.75, 0.75, 0.85], BONE);
    }
    for i in 0..3 {
        eye(b, [-0.12 + i as f64 * 0.13, 1.18 - (i % 2) as f64 * 0.12, 0.73], 0.2, 0.045);
    }
    skull(b, [0.0, 1.8, 0.86], 0.0, 1.25);
    for s in SIDES {
        spine(b, [s * 0.7, 0.2, 0.9], [s * 0.7, 1.6, 0.9], 8, 0.075, [0.0, 0.0, 0.7]);
    }
}
/// Une cage à l'arbre, et son locataire.
pub fn gibbet(b: &mut Builder, [x, y, z]: [f64; 3]) {
    b.limb("flat", "#5a5468", [x, y, z], [x, y - 0.4, z], [0.018, 0.018], o());
    within(b, spin(x, y - 1.0, z, TO_EYE), |b| {
        for y in [-0.42, 0.1, 0.5] {
            b.add(&Geo::torus(if y > 0.4 { 0.14 } else { 0.25 }, 0.022, 5, 14, PI * 2.0), "flat", "#5a5468", Opts { p: [0.0, y, 0.0], ..rot([PI / 2.0, 0.0, 0.0]) });
        }
        for i in 0..7 {
            let (s, c) = (i as f64 / 7.0 * PI * 2.0).sin_cos();
            b.limb("flat", "#5a5468", [s * 0.25, -0.42, c * 0.25], [s * 0.25, 0.1, c * 0.25], [0.016, 0.016], o());
            b.limb("flat", "#5a5468", [s * 0.25, 0.1, c * 0.25], [s * 0.05, 0.6, c * 0.05], [0.016, 0.016], o());
        }
        skull(b, [0.0, 0.16, 0.05], 0.2, 1.05);
        spine(b, [0.0, -0.32, 0.0], [0.0, 0.04, 0.0], 4, 0.045, [0.0, 0.0, -0.5]);
        for i in 0..3 {
            for s in SIDES {
                rib(b, [0.0, -0.02 - i as f64 * 0.09, 0.0], [s * 0.2, -0.02 - i as f64 * 0.09, 0.06], [s * 0.03, -0.1 - i as f64 * 0.09, 0.14], 0.02);
            }
        }
        b.limb(RAW, BONE, [0.12, -0.3, 0.1], [0.2, -0.75, 0.22], [0.035, 0.02], o());
    });
}

// ------------------------------------------------------------------ la chapelle et l'est

/// La nef était une poitrine, et les fidèles prient encore.
pub fn chapel(b: &mut Builder) {
    for i in 0..5 {
        let z = -1.5 + i as f64 * 0.62;
        let k = 1.0 - (i as f64 - 1.6).abs() * 0.12;
        for s in SIDES {
            // les côtes du fond se dressent encore, celles de devant sont rompues
            if i < 3 || s < 0.0 {
                rib(b, [0.3 + s * 1.2 * k, 0.0, z], [0.3 + s * 1.75 * k, 2.4 * k, z], [0.3 + s * 0.16, 2.95 * k, z], 0.13);
            } else {
                b.limb(RAW, BONE, [0.3 + s * 1.2 * k, 0.0, z], [0.3 + s * 1.42 * k, 0.8, z], [0.13, 0.06], o());
            }
        }
    }
    spine(b, [0.3, 2.95, -1.7], [0.3, 2.85, 0.1], 7, 0.13, [0.0, 0.9, 0.0]);
    for (x, z) in [(0.9, 0.95), (0.1, 1.15), (1.5, 0.1)] {
        kneeling(b, [x, 0.08, z], PI + 0.7);
    }
}
/// Squelette à genoux, mains jointes.
fn kneeling(b: &mut Builder, [x, y, z]: [f64; 3], yaw: f64) {
    within(b, spin(x, y, z, yaw), |b| {
        for s in SIDES {
            bone(b, [s * 0.1, 0.36, -0.06], [s * 0.13, 0.05, 0.14], 0.05);
            bone(b, [s * 0.13, 0.05, 0.1], [s * 0.12, 0.05, -0.28], 0.042);
            bone(b, [s * 0.17, 0.78, 0.0], [s * 0.2, 0.52, 0.12], 0.038);
            bone(b, [s * 0.2, 0.52, 0.12], [s * 0.03, 0.66, 0.3], 0.034);
            for i in 0..4 {
                let y = 0.76 - i as f64 * 0.085;
                rib(b, [0.0, y, -0.05], [s * 0.24, y, 0.0], [s * 0.03, y - 0.07, 0.14], 0.022);
            }
        }
        spine(b, [0.0, 0.34, -0.06], [0.0, 0.86, -0.02], 6, 0.045, [0.0, 0.0, -0.6]);
        skull(b, [0.0, 0.98, 0.07], 0.0, 1.05);
        // la bure
        b.cuboid(RAW, CLOTH[1], [0.36, 0.5, 0.05], [0.0, 0.58, -0.16], rot([0.18, 0.0, 0.0]));
        b.cuboid(RAW, CLOTH[1], [0.4, 0.3, 0.05], [0.02, 0.24, -0.26], rot([0.5, 0.0, 0.06]));
    });
}
/// Pointe de pieu : un os taillé.
pub fn stake(b: &mut Builder, p: [f64; 3], lean: [f64; 3]) {
    tooth(b, p, lean, 0.12);
}
/// Hutte gobeline : on reconnaît les peaux.
pub fn hut(b: &mut Builder, s: f64) {
    for i in 0..7 {
        let a = i as f64 / 7.0 * PI * 2.0 + 0.45;
        let (q, c) = a.sin_cos();
        seam(b, [q * 0.93 * s, 0.12 * s, c * 0.93 * s], [q * 0.32 * s, 1.55 * s, c * 0.32 * s], [q, 0.5, c]);
    }
    for (a, y, q) in [(0.75, 0.86, 0.68), (-0.7, 0.62, 0.8), (1.6, 0.6, 0.8)] {
        within(b, spin(f64::sin(a) * q * s, y * s, f64::cos(a) * q * s, a) * DMat4::from_rotation_x(-0.4), |b| face(b, [0.0; 3], 1.5 * s, SKIN[1]));
    }
    skull(b, [0.0, 1.22 * s, 0.68 * s], 0.0, 1.4 * s);
}
/// La soupe des gobelins.
pub fn stew(b: &mut Builder) {
    hand(b, [0.12, 1.24, 0.1], TO_EYE, [0.2, 0.6, 0.85], SKIN[1]);
    skull(b, [-0.13, 1.2, 0.12], TO_EYE + 0.3, 0.9);
    eye(b, [0.05, 1.18, 0.22], TO_EYE, 0.05);
    bone(b, [0.0, 1.1, -0.1], [-0.12, 1.5, -0.2], 0.04);
}
/// Le totem : des têtes de géants, l'une sur l'autre.
pub fn totem(b: &mut Builder) {
    for (y, yaw) in [(0.72, 0.1), (1.5, -0.1)] {
        skull(b, [0.0, y, 0.0], yaw, 2.6);
        for s in SIDES {
            b.ball("glow", glow_color("#c8f05a", 1.8), 0.06, [s * 0.155, y + 0.05, 0.37], o());
        }
    }
    for s in SIDES {
        rib(b, [s * 0.2, 1.75, 0.0], [s * 0.95, 1.8, 0.0], [s * 0.8, 2.75, 0.0], 0.09);
        hand(b, [s * 0.34, 1.12, 0.1], s * 1.2, [0.5, 0.2, 1.3], BONE);
    }
}
/// Le convoi livrait le moulin. Le cocher est resté à sa place.
pub fn convoy(b: &mut Builder) {
    shroud(b, [0.6, 0.2, 1.1], [1.7, 0.16, 1.9], 1.0);
    shroud(b, [1.5, 0.18, 0.1], [2.2, 0.16, 1.2], 0.95);
    shroud(b, [0.1, 0.4, 0.4], [0.75, 0.2, 1.7], 0.95);
    b.ball(RAW, GORE, 0.5, [1.2, 0.03, 1.2], sized([1.7, 0.06, 1.1]));
    kneeling(b, [1.15, 0.1, -0.55], 0.9);
    // la flèche est encore là
    b.limb("wood", "#b98156", [1.2, 0.6, -0.5], [1.55, 1.05, -0.35], [0.022, 0.022], o());
    b.cuboid("flat", "#c8453f", [0.09, 0.12, 0.03], [1.55, 1.05, -0.35], rot([0.0, 0.4, -0.45]));
}
/// Le dragon n'est pas mort : on le garde ouvert.
pub fn dragon(b: &mut Builder) {
    heart(b, [0.05, 0.62, -0.95], 1.9);
    b.halo("#ff5a2a", 0.7, [0.05, 0.65, -0.95]);
    for (x, y, z) in [(-0.55, 0.9, -1.2), (0.7, 0.95, -0.7), (0.1, 1.2, -1.0)] {
        // ses veines tiennent encore aux os
        rib(b, [0.05, 0.75, -0.95], [x * 0.6, y + 0.1, z + 0.12], [x, y + 0.25, z], 0.035);
    }
    for i in 0..3 {
        let x = -0.6 + i as f64 * 0.7;
        // des lambeaux de chair, et des chaînes jusqu'au sol
        b.cuboid(RAW, FLESH, [0.4, 0.34, 0.04], [x, 0.95 - i as f64 * 0.08, -0.62 + i as f64 * 0.18], rot([0.5, 0.35, 0.15]));
        for j in 0..8 {
            let t = j as f64 / 7.0;
            b.add(&Geo::torus(0.07, 0.02, 4, 8, PI * 2.0), "flat", "#5a5468", Opts { p: [x + 0.2 + t * 0.5, 1.2 * (1.0 - t).powi(2) + 0.04, -0.7 + t * 1.35], ..rot([0.0, j as f64 * PI / 2.0, 0.5]) });
        }
    }
}
/// Dans son orbite, l'œil est resté.
pub fn dragon_eye(b: &mut Builder) {
    for s in SIDES {
        b.ball("glow", glow_color("#ff7a30", 1.8), 0.1, [s * 0.36, 0.1, 0.14], sized([0.5, 0.9, 1.0]));
        b.ball(RAW, PIT, 0.06, [s * 0.405, 0.1, 0.14], sized([0.35, 1.4, 0.4]));
    }
}

// ------------------------------------------------------------------ au nord

/// L'entrée du donjon est une gorge.
pub fn throat(b: &mut Builder) {
    for i in 0..9 {
        let t = (i as f64 - 4.0) / 4.0;
        let long = 0.36 + (i * 5 % 3) as f64 * 0.14;
        tooth(b, [t * 0.8, 2.24 - t * t * 0.08, 0.34], [-t * 0.04, -long, 0.08], 0.1);
        if i % 2 == 1 {
            tooth(b, [t * 0.8, 0.12, 0.4], [-t * 0.04, long * 0.8, 0.06], 0.09);
        }
    }
    for s in SIDES {
        for i in 0..3 {
            tooth(b, [s * 0.86, 0.75 + i as f64 * 0.42, 0.36], [-s * 0.24, 0.0, 0.08], 0.075);
        }
        // les gardiens ont été des hommes
        skull(b, [s * 1.75, 1.13, 0.92], 0.0, 1.7);
        for i in 0..4 {
            for q in SIDES {
                rib(b, [s * 1.75, 0.86 - i as f64 * 0.12, 0.93], [s * 1.75 + q * 0.26, 0.88 - i as f64 * 0.12, 0.95], [s * 1.75 + q * 0.2, 0.76 - i as f64 * 0.12, 0.9], 0.025);
            }
        }
    }
    // la langue descend jusqu'au seuil
    let slope = [[0.38, 0.1], [0.33, 0.55], [0.22, 0.95], [0.1, 1.35], [0.04, 1.75], [0.03, 2.1]];
    for (i, w) in slope.windows(2).enumerate() {
        let k = [0.42, 0.44, 0.42, 0.37, 0.27][i];
        for x in [-0.4, 0.0, 0.4] {
            b.limb(RAW, FLESH, [x * k * 1.6, w[0][0] - x.abs() * 0.06, w[0][1]], [x * k * 1.5, w[1][0] - x.abs() * 0.06, w[1][1]], [k * 0.45, k * 0.42], o());
        }
        b.limb(RAW, GORE, [0.0, w[0][0] + k * 0.42, w[0][1]], [0.0, w[1][0] + k * 0.4, w[1][1]], [0.03, 0.03], o());
    }
}
/// Colonne de l'arène : une échine de géant.
pub fn column(b: &mut Builder, h: f64) {
    let n = (h / 0.3).round().max(2.0) as usize;
    for i in 0..n {
        let y = 0.24 + (i as f64 + 0.5) * h / n as f64;
        b.cyl(RAW, if i % 2 == 0 { BONE } else { BONE_D }, [0.3, 0.27, h / n as f64 * 0.8], [0.0, y, 0.0], o());
        for j in 0..3 {
            let (s, c) = (j as f64 * PI * 2.0 / 3.0 + 0.3).sin_cos();
            b.limb(RAW, BONE, [s * 0.2, y, c * 0.2], [s * 0.5, y - 0.1, c * 0.5], [0.075, 0.03], o());
        }
    }
}
/// La statue tient sa propre tête, et pleure.
pub fn statue(b: &mut Builder) {
    skull(b, [0.0, 1.98, 0.06], 0.0, 1.5);
    for s in SIDES {
        b.limb(RAW, GORE, [s * 0.09, 2.0, 0.26], [s * 0.1, 1.72, 0.24], [0.022, 0.012], o());
        for i in 0..4 {
            rib(b, [0.0, 1.5 - i as f64 * 0.13, 0.26], [s * 0.36, 1.52 - i as f64 * 0.13, 0.24], [s * 0.26, 1.4 - i as f64 * 0.13, 0.16], 0.03);
        }
        hand(b, [s * 0.36, 0.52, 0.42], 0.0, [0.7, 0.7, 0.9], BONE);
    }
}
/// Le portail : une orbite. Des doigts en tiennent les paupières ouvertes.
pub fn socket(b: &mut Builder) {
    for i in 0..15 {
        let a = -0.5 + i as f64 / 14.0 * (PI + 1.0);
        let (s, c) = a.sin_cos();
        let p = |q: f64, z: f64| [c * q, 1.6 + s * q, z];
        if i % 2 == 0 {
            b.limb(RAW, BONE, p(1.62, 0.2), p(1.42, 0.42), [0.08, 0.07], o());
            b.limb(RAW, BONE, p(1.42, 0.42), p(1.14, 0.3), [0.07, 0.03], o());
        } else {
            tooth(b, p(1.2, 0.2), [c * -0.22, s * -0.22, 0.05], 0.06);
        }
    }
    for s in SIDES {
        skull(b, [s * 1.12, 0.42, 0.5], s * 0.3, 1.5);
    }
}

// ------------------------------------------------------------------ les vivants

/// Le visage d'un villageois : deux trous, une bouche cousue.
pub fn hollow_face(b: &mut Builder) {
    for s in SIDES {
        b.ball(RAW, PIT, 0.055, [s * 0.075, 0.19, 0.155], sized([0.95, 1.1, 0.6]));
        b.limb(RAW, GORE, [s * 0.078, 0.15, 0.185], [s * 0.085, 0.06, 0.178], [0.012, 0.007], o());
        b.ball("glow", glow_color("#ff7a30", 1.4), 0.016, [s * 0.075, 0.19, 0.195], o());
    }
    seam(b, [-0.085, 0.085, 0.178], [0.085, 0.085, 0.178], [0.0, 0.0, 1.0]);
    // la couture qui tient le visage en place
    seam(b, [-0.17, 0.02, 0.09], [-0.165, 0.27, 0.095], [-0.8, 0.0, 0.6]);
    seam(b, [0.17, 0.02, 0.09], [0.165, 0.27, 0.095], [0.8, 0.0, 0.6]);
}
/// Gobelin : il porte le visage d'un autre.
pub fn stolen_face(b: &mut Builder) {
    within(b, DMat4::from_translation(DVec3::new(0.0, 0.79, 0.21)), |b| {
        b.ball(RAW, SKIN[1], 0.2, [0.0, 0.0, 0.0], sized([0.98, 1.08, 0.5]));
        for s in SIDES {
            b.ball(RAW, PIT, 0.05, [s * 0.075, 0.04, 0.085], sized([1.15, 0.8, 0.5]));
            b.ball("glow", glow_color("#ffe25a", 1.4), 0.022, [s * 0.075, 0.04, 0.115], o());
        }
        b.ball(RAW, PIT, 0.055, [0.0, -0.1, 0.075], sized([1.1, 0.8, 0.5]));
    });
    for s in SIDES {
        seam(b, [s * 0.19, 0.66, 0.15], [s * 0.2, 0.92, 0.13], [s * 0.7, 0.0, 0.7]);
    }
}
/// Bête du troupeau : la laine est tombée, les côtes sont à nu.
pub fn carcass(b: &mut Builder) {
    spine(b, [0.0, 0.82, -0.36], [0.0, 0.86, 0.34], 8, 0.05, [0.0, 1.0, 0.0]);
    for i in 0..5 {
        let z = -0.26 + i as f64 * 0.13;
        for s in SIDES {
            rib(b, [s * 0.03, 0.82, z], [s * 0.52, 0.8, z], [s * 0.2, 0.34, z + 0.03], 0.03);
        }
    }
    b.ball(RAW, FLESH, 0.24, [0.0, 0.55, 0.0], sized([0.9, 0.8, 1.35]));
}
/// Son museau : un visage d'homme.
pub fn human_muzzle(b: &mut Builder) {
    within(b, DMat4::from_translation(DVec3::new(0.0, 0.0, 0.255)), |b| face(b, [0.0; 3], 0.75, SKIN[1]));
}
/// Ce que la sorcière traîne sans le voir : des mains accrochées à sa cape.
pub fn clinging(b: &mut Builder) {
    for (a, y, k) in [(2.5, -0.42, 0.62), (3.3, -0.3, 0.6), (4.0, -0.46, 0.62), (1.9, -0.5, 0.55)] {
        let (s, c) = f64::sin_cos(a);
        hand(b, [s * 0.29, y, c * 0.29 - 0.08], a + PI, [0.25, 0.75, k], BONE);
    }
}
/// Et le visage qu'elle porte n'est pas le sien.
pub fn mask(b: &mut Builder) {
    for s in SIDES {
        b.ball(RAW, PIT, 0.048, [s * 0.075, 0.17, 0.15], sized([0.95, 1.15, 0.6]));
        b.ball("glow", glow_color("#ff7a30", 1.5), 0.017, [s * 0.075, 0.17, 0.182], o());
        seam(b, [s * 0.16, 0.03, 0.1], [s * 0.165, 0.27, 0.1], [s * 0.8, 0.0, 0.6]);
    }
    seam(b, [-0.06, 0.075, 0.172], [0.06, 0.075, 0.172], [0.0, 0.0, 1.0]);
}

// ------------------------------------------------------------------ les cinq indices de la plaine claire

/// Ce que la plaine claire laisse voir à qui s'approche. Les couleurs sont celles de Whale Bay.
pub mod hints {
    use super::*;

    /// 1. À l'étal, un fruit rend son regard au client.
    pub fn fruit(b: &mut Builder, [x, y, z]: [f64; 3]) {
        within(b, spin(x, y, z, 0.35) * DMat4::from_rotation_x(-0.5), |b| {
            b.ball("flat", "#fff4e2", 0.085, [0.0; 3], o());
            b.ball("flat", "#4f8f5c", 0.045, [0.0, 0.0, 0.05], sized([1.0, 1.0, 0.8]));
            b.ball("flat", "#2c1f35", 0.026, [0.0, 0.0, 0.074], o());
        });
    }
    /// 2. Sur la chaumière, une tuile est cousue, et couleur de peau.
    pub fn tile(b: &mut Builder) {
        let (d, rise) = (PLAN.d / 2.0, 1.75f64);
        let ang = rise.atan2(d);
        // sur le pan qui nous regarde, au rang où l'œil passe sans s'arrêter
        within(b, DMat4::from_translation(DVec3::new(1.0, 2.25 + rise + 0.1, 0.0)) * DMat4::from_rotation_x(ang), |b| {
            b.cuboid(RAW, "#e2ab88", [0.33, 0.05, 0.33], [0.0, 0.115, 1.2], rot([-0.1, 0.05, 0.0]));
            within(b, DMat4::from_translation(DVec3::new(0.0, 0.15, 1.27)) * DMat4::from_scale(DVec3::splat(0.55)), |b| {
                seam(b, [-0.24, 0.0, 0.0], [0.24, -0.02, 0.0], [0.0, 1.0, 0.0]);
            });
        });
    }
    /// 3. Dans le puits, des doigts tiennent la margelle.
    pub fn fingers(b: &mut Builder) {
        for i in 0..4 {
            let a = 0.72 + i as f64 * 0.11;
            let (s, c) = a.sin_cos();
            let long = [0.68, 0.72, 0.71, 0.67][i];
            b.limb(RAW, "#d9a98c", [s * 0.48, 0.6, c * 0.48], [s * 0.52, 0.655, c * 0.52], [0.027, 0.027], o());
            b.limb(RAW, "#d9a98c", [s * 0.52, 0.655, c * 0.52], [s * long, 0.65, c * long], [0.027, 0.022], o());
        }
    }
    /// 4. À la ferme, un pied dépasse de la grande meule.
    pub fn foot(b: &mut Builder) {
        let (s, c) = 0.6f64.sin_cos();
        let p = |q: f64, y: f64| [s * q, y, c * q];
        b.limb(RAW, "#e8c9a4", p(0.5, 0.2), p(0.92, 0.13), [0.075, 0.06], o());
        b.limb(RAW, "#e8c9a4", p(0.94, 0.13), p(1.0, 0.36), [0.066, 0.056], o());
        for i in 0..4 {
            let w = (i as f64 - 1.5) * 0.042;
            b.ball(RAW, "#e8c9a4", 0.03 - i as f64 * 0.003, [s * 1.01 + c * w, 0.43 - i as f64 * 0.012, c * 1.01 - s * w], o());
        }
    }
    /// 5. Au cercle, l'une des pierres levées a des racines : c'est une dent.
    pub fn tooth(b: &mut Builder, h: f64) {
        // la même couleur que ses voisines, la même rune, la même mousse : seule la forme la trahit
        b.cuboid("stone", "#b5adb4", [0.74, h * 0.8, 0.48], [0.0, h * 0.58, 0.0], o());
        for (x, z) in [(-0.19, -0.1), (0.19, -0.1), (-0.19, 0.1), (0.19, 0.1)] {
            b.ball("stone", "#b5adb4", 0.2, [x, h * 0.98, z], sized([1.0, 0.8, 0.85]));
        }
        for s in SIDES {
            b.limb("stone", "#a59ca6", [s * 0.19, h * 0.36, 0.0], [s * 0.3, -0.05, 0.03], [0.2, 0.11], o());
        }
        b.ball("flat", "#7c8a48", 0.2, [-0.16, h * 1.06, -0.06], sized([1.0, 0.5, 0.9]));
        b.ball("flat", "#b98a80", 0.34, [0.0, 0.0, 0.0], sized([1.4, 0.2, 1.0]));
    }
}

/// Lanterne ordinaire, ou crâne éclairé quand la plaine est morte.
pub fn light(b: &mut Builder, dead: bool, p: [f64; 3], yaw: f64, k: f64) {
    if dead { skull_lantern(b, p, yaw, k) } else { lantern(b, p, k) }
}
