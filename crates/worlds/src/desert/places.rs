//! Les lieux de la zone, dans l'ordre où l'on y passe.

use super::kit::*;
use super::layout::*;
use super::walk::floor;
use pixel_engine::cel::shapes::{at, crystals, ink, o, rot, size, Builder, Opts};
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::DMat4;
use pixel_engine::pixel::liquid::surface;
use pixel_engine::scene::{Material, NodeId};

const FIRE: &str = "#ff8a3a";
/// Vers le regard de départ.
const TO_EYE: f64 = PI / 4.0;

/// Pièces que la vie du monde anime.
pub struct Moving {
    pub beam: NodeId,
    pub scarab: NodeId,
    pub cap: NodeId,
}

pub fn build(k: &mut Kit) -> Moving {
    camp(k);
    oasis(k);
    crossroads(k);
    town(k);
    ship(k);
    let scarab = nest(k);
    bones(k);
    arch(k);
    lost_wagon(k);
    tomb(k);
    let beam = beacon(k);
    bandits(k);
    colossus(k);
    avenue(k);
    let cap = temple(k);
    Moving { beam, scarab, cap }
}

// ------------------------------------------------------------------ camp de la caravane

/// Tente bédouine : une toile rayée tendue sur trois mâts, ouverte devant (+z).
fn tent(k: &mut Kit, p: [f64; 2], yaw: f64, [w, h, d]: [f64; 3], tones: [&'static str; 2]) {
    k.put("tente", p, yaw, |b| {
        const N: usize = 9;
        for i in 0..N {
            let t = |i: usize| i as f64 / N as f64 * 2.0 - 1.0;
            let (x0, x1) = (t(i) * w, t(i + 1) * w);
            // la toile pend entre les mâts et descend sur les côtés
            let ridge = |x: f64| h * (1.0 - 0.16 * (1.0 - (x / w * PI).cos().abs()) - 0.2 * (x / w).powi(4));
            let v = |x: f64, k: usize| {
                let y = ridge(x);
                [[x * 0.92, y * 0.62, d * 1.12], [x, y, 0.0], [x, y * 0.6, -d * 0.7], [x * 1.04, 0.0, -d]][k]
            };
            let mut tri = vec![];
            for q in 0..3 {
                let (a, b, c, e) = (v(x0, q), v(x1, q), v(x0, q + 1), v(x1, q + 1));
                let lift = |p: [f64; 3], up: f64| pixel_engine::glam::DVec3::new(p[0], p[1] + up, p[2] - up * 0.4);
                let (t, u) = (0.03, -0.03);
                tri.extend([lift(a, t), lift(b, t), lift(c, t), lift(b, t), lift(e, t), lift(c, t)]);
                tri.extend([lift(a, u), lift(c, u), lift(b, u), lift(b, u), lift(c, u), lift(e, u)]);
                if q == 0 {
                    tri.extend([lift(a, u), lift(b, u), lift(a, t), lift(a, t), lift(b, u), lift(b, t)]);
                }
            }
            b.add(&Geo::triangles(&tri), "cloth", tones[i % 2], Opts { sharp: true, ..ink(if i % 2 == 0 { 0.8 } else { 0.7 }) });
            // la frange du devant
            let m = v((x0 + x1) / 2.0, 0);
            b.ball("cloth", tones[(i + 1) % 2], w / N as f64 * 0.86, [m[0], m[1] - 0.02, m[2]], Opts { s: [0.95, 0.9, 0.18], ..ink(0.6) });
        }
        for s in [-1.0, 0.0, 1.0] {
            b.limb("wood", c::WOOD2, [s * w * 0.9, 0.0, 0.05], [s * w * 0.96, h * if s == 0.0 { 1.1 } else { 0.86 }, 0.0], [0.055, 0.045], o());
            b.limb("wood", c::WOOD, [s * w * 0.88, 0.0, d * 1.08], [s * w * 0.88, h * 0.62, d * 1.08], [0.045, 0.04], o());
            b.limb("rope", c::ROPE, [s * w * 0.9, h * 0.58, d * 1.1], [s * w * 1.05, 0.0, d * 1.75], [0.018; 2], ink(0.5));
        }
        // la paroi du fond, à l'ombre, et les coussins
        b.cuboid("cloth", "#a8705c", [w * 1.9, h * 0.62, 0.08], [0.0, h * 0.3, -d * 0.62], ink(0.5));
        b.cuboid("cloth", "#b3443f", [w * 1.6, 0.06, d * 1.3], [0.0, 0.06, 0.05], ink(0.5));
        for (i, tone) in [c::TEAL, c::GOLD2, c::PLUM, c::BLUE].into_iter().enumerate() {
            let x = (i as f64 / 3.0 - 0.5) * w * 1.3;
            b.cuboid("cloth", tone, [0.42, 0.3, 0.2], [x, 0.26, -d * 0.36], Opts { round: 0.9, ..rot([-0.3, 0.1 * i as f64, 0.0]) });
        }
    });
    let (sin, cos) = yaw.sin_cos();
    k.bar([p[0] - sin * d * 0.35, p[1] - cos * d * 0.35], yaw, w, d * 0.75);
}
/// Étal couvert d'une toile rayée, tourné vers +z.
fn stall(k: &mut Kit, p: [f64; 2], yaw: f64, tones: [&'static str; 2], ware: usize) {
    k.put("étal", p, yaw, |b| {
        for (x, z, h) in [(-0.95, -0.5, 1.95), (0.95, -0.5, 1.95), (-0.95, 0.55, 1.55), (0.95, 0.55, 1.55)] {
            b.limb("wood", c::WOOD2, [x, 0.0, z], [x, h, z], [0.05, 0.045], o());
        }
        for i in 0..7 {
            let x = -0.99 + i as f64 * 0.33;
            b.cuboid("cloth", tones[i % 2], [0.335, 0.06, 1.42], [x, 1.8, 0.08], Opts { r: [0.32, 0.0, 0.0], ..ink(0.7) });
            b.ball("cloth", tones[i % 2], 0.165, [x, 1.56, 0.76], Opts { s: [1.0, 0.9, 0.22], ..ink(0.6) });
        }
        b.cuboid("wood", c::WOOD, [1.9, 0.62, 0.7], [0.0, 0.32, 0.2], Opts { round: 0.08, ..o() });
        b.cuboid("wood", c::WOOD3, [2.05, 0.1, 0.86], [0.0, 0.68, 0.22], o());
        b.cuboid("cloth", tones[0], [1.5, 0.42, 0.05], [0.0, 0.42, 0.62], ink(0.5));
        for i in 0..3 {
            let x = (i as f64 - 1.0) * 0.62;
            match ware {
                // épices, en cônes
                0 => {
                    b.cyl("wood", c::WOOD3, [0.27, 0.2, 0.14], [x, 0.8, 0.26], o());
                    let tone = ["#e0662e", "#f0b83c", "#b8433c"][i];
                    b.lathe("spice", tone, &[[0.001, 0.0], [0.24, 0.0], [0.12, 0.17], [0.001, 0.3]], Opts { p: [x, 0.85, 0.26], steps: Some(6), ..o() });
                }
                // fruits
                1 => {
                    b.cuboid("wood", c::WOOD3, [0.54, 0.12, 0.5], [x, 0.78, 0.26], o());
                    for j in 0..7 {
                        let (dx, dz) = ((j % 3) as f64 * 0.15 - 0.15, (j / 3) as f64 * 0.15 - 0.14);
                        b.ball("fruit", ["#ff8f3a", "#d8473f", "#a9c84c"][i], 0.095, [x + dx, 0.88 + if j == 6 { 0.08 } else { 0.0 }, 0.26 + dz], ink(0.5));
                    }
                }
                // jarres et lampes
                _ => {
                    jar(b, [x, 0.73, 0.26], 0.6, [c::BLUE, c::CLAY2, c::TEAL][i]);
                }
            }
        }
        hung(b, [-0.55, 1.72, 0.3], c::GOLD);
        hung(b, [0.55, 1.72, 0.3], "#ff9a6a");
    });
    k.bar(p, yaw, 1.05, 0.6);
}
/// Chariot bâché, l'avant vers +z. `lost` : penché, une roue en moins.
fn wagon(k: &mut Kit, p: [f64; 2], yaw: f64, tone: &'static str, lost: bool) {
    k.put("chariot", p, yaw, |b| {
        let lean = if lost { DMat4::from_rotation_z(0.24) * DMat4::from_rotation_x(0.1) } else { DMat4::IDENTITY };
        b.within(at(0.0, if lost { -0.18 } else { 0.0 }, 0.0, 0.0) * lean, |b| {
            b.cuboid("wood", c::WOOD, [1.15, 0.2, 2.2], [0.0, 0.62, 0.0], o());
            for s in SIDES {
                b.cuboid("wood", c::WOOD3, [0.1, 0.4, 2.2], [s * 0.57, 0.88, 0.0], o());
                b.limb("wood", c::WOOD2, [s * 0.4, 0.55, 1.1], [s * 0.4, 0.42, 2.3], [0.045, 0.04], o());
                for z in [-0.72, 0.72] {
                    if lost && s > 0.0 && z > 0.0 {
                        continue;
                    }
                    b.add(&Geo::torus(0.46, 0.07, 9, 28, PI * 2.0), "wood", c::WOOD2, Opts { p: [s * 0.72, 0.5, z], r: [0.0, PI / 2.0, 0.0], ..o() });
                    b.ball("iron", c::GOLD2, 0.1, [s * 0.74, 0.5, z], o());
                    for i in 0..6 {
                        let (y, q) = (i as f64 * PI / 3.0).sin_cos();
                        b.limb("wood", c::WOOD3, [s * 0.72, 0.5, z], [s * 0.72, 0.5 + y * 0.44, z + q * 0.44], [0.035; 2], ink(0.5));
                    }
                }
            }
            // la bâche, en arceaux gonflés
            for i in 0..5 {
                let z = -0.88 + i as f64 * 0.44;
                if lost && i > 2 {
                    continue;
                }
                let hoop = Geo::sphere_with(0.62, 20, 10, 0.0, PI * 2.0, 0.0, PI / 2.0);
                b.add(&hoop, "cloth", if i % 2 == 0 { tone } else { c::WHITE }, Opts { p: [0.0, 1.05, z], s: [1.0, 1.15, 0.52], ..o() });
            }
        });
        if lost {
            b.add(&Geo::torus(0.46, 0.07, 9, 28, PI * 2.0), "wood", c::WOOD2, Opts { p: [1.7, 0.1, 1.1], r: [PI / 2.0 - 0.2, 0.0, 0.0], ..o() });
        }
    });
    k.bar(p, yaw, 0.75, 1.15);
}
/// Poteau indicateur ou panneau de quêtes.
fn board(k: &mut Kit, p: [f64; 2], yaw: f64) {
    k.put("panneau", p, yaw, |b| {
        for s in SIDES {
            b.limb("wood", c::WOOD2, [s * 0.72, 0.0, 0.0], [s * 0.72, 1.6, 0.0], [0.07, 0.055], o());
        }
        b.cuboid("wood", c::WOOD3, [1.42, 0.92, 0.09], [0.0, 1.06, 0.0], o());
        b.cuboid("cloth", c::RED, [1.75, 0.1, 0.5], [0.0, 1.66, 0.06], rot([0.35, 0.0, 0.0]));
        for (x, y, w, h, a, tone) in [(-0.42, 1.18, 0.34, 0.42, 0.06, c::WHITE), (0.02, 1.02, 0.32, 0.46, -0.05, "#f3dcae"), (0.43, 1.2, 0.3, 0.34, 0.09, c::WHITE), (0.42, 0.82, 0.3, 0.24, -0.08, "#ffd9c0")] {
            b.cuboid("paper", tone, [w, h, 0.03], [x, y, 0.06], Opts { r: [0.0, 0.0, a], ..ink(0.4) });
            b.ball("wax", c::RED, 0.035, [x, y + h * 0.38, 0.09], ink(0.0));
        }
        // la quête du moment : un scorpion d'encre
        b.ball("ink", c::DARK, 0.07, [0.02, 1.0, 0.08], Opts { s: [1.0, 1.4, 0.3], ..ink(0.0) });
        b.tube("ink", c::DARK, &[[0.02, 0.94, 0.08], [0.1, 0.88, 0.08], [0.12, 1.0, 0.08]], [0.014, 0.01], ink(0.0));
    });
    k.bar(p, yaw, 0.8, 0.12);
}

fn camp(k: &mut Kit) {
    tent(k, [17.3, 11.0], TO_EYE, [2.3, 2.3, 1.7], ["#d8574a", "#fbe8c8"]);
    tent(k, [25.2, 15.2], 0.5, [1.5, 1.8, 1.2], ["#3f8fa8", "#f3dcae"]);
    k.campfire([18.9, 14.5], 1.15);
    k.rug([20.2, 13.7], 0.6, [1.5, 0.9], [c::RED, "#f0c878", c::BLUE]);
    k.rug([17.7, 15.9], -0.4, [1.4, 0.8], [c::TEAL, "#fbe8c8", c::RED]);
    stall(k, [23.6, 12.4], 0.75, ["#e0a030", "#fff0d2"], 0);
    wagon(k, [20.9, 21.8], 1.9, "#e8b04a", false);
    board(k, [15.7, 17.6], TO_EYE);
    k.goods([22.3, 10.7], 0.4);
    k.goods([18.6, 22.0], 1.0);
    k.goods([26.2, 12.9], 0.0);
    k.waypoint(WAYPOINTS[0]);
    for (p, yaw) in [([22.6, 16.4], 2.6), ([13.6, 15.9], 0.4), ([22.4, 9.4], -1.0)] {
        k.lantern(p, yaw);
    }
    k.banner([14.6, 12.3], 3.4, [c::RED, c::GOLD]);
    k.banner([26.8, 17.9], 2.9, [c::BLUE, c::WHITE]);

    // l'entrée : deux totems et une guirlande au-dessus de la piste
    let (g, yaw) = ([25.4, 19.8], 1.12);
    k.put("entrée", g, yaw, |b| {
        for s in SIDES {
            b.limb("wood", c::WOOD, [s * 1.45, -0.1, 0.0], [s * 1.45, 2.5, 0.0], [0.15, 0.11], o());
            for (y, tone) in [(0.7, c::RED), (1.2, c::GOLD), (1.7, c::TEAL)] {
                b.cyl("paint", tone, [0.165, 0.165, 0.16], [s * 1.45, y, 0.0], ink(0.6));
            }
            b.ball("bone", c::BONE, 0.24, [s * 1.45, 2.62, 0.02], size([0.85, 1.0, 1.0]));
            for q in SIDES {
                b.tube("bone", c::BONE2, &[[s * 1.45 + q * 0.14, 2.7, 0.0], [s * 1.45 + q * 0.4, 2.85, 0.0], [s * 1.45 + q * 0.42, 3.1, 0.05]], [0.06, 0.015], o());
                b.ball("dark", c::DARK, 0.06, [s * 1.45 + q * 0.09, 2.62, 0.2], ink(0.0));
            }
        }
        let line = |t: f64| [(t * 2.0 - 1.0) * 1.42, 2.3 - 0.45 * (1.0 - (t * 2.0 - 1.0).powi(2)), 0.0];
        b.tube("rope", c::ROPE, &[line(0.0), line(0.25), line(0.5), line(0.75), line(1.0)], [0.025; 2], ink(0.5));
        for i in 1..8 {
            let p = line(i as f64 / 8.0);
            let q = 0.13;
            let v = [[-q, 0.0], [q, 0.0], [0.0, -0.36]];
            let mut g = Geo::extrude(&v.map(|[x, y]| [x, y]), 0.04);
            g.translate(0.0, 0.0, -0.02);
            b.add(&g, "cloth", [c::RED, c::GOLD, c::TEAL][i % 3], Opts { p, sharp: true, ..ink(0.6) });
        }
    });
    for s in SIDES {
        k.round(g[0] + s * 1.45 * yaw.cos(), g[1] - s * 1.45 * yaw.sin(), 0.2);
    }
}

// ------------------------------------------------------------------ oasis et carrefour

fn oasis(k: &mut Kit) {
    let ([ax, az], [bx, bz], half, y) = PIER;
    let yaw = (bx - ax).atan2(bz - az);
    let len = (bx - ax).hypot(bz - az);
    let node = k.put("ponton", [ax, az], yaw, |b| {
        let n = (len / 0.4) as usize;
        for i in 0..=n {
            let z = i as f64 / n as f64 * len;
            b.cuboid("wood", if i % 2 == 1 { c::WOOD3 } else { c::WOOD }, [half * 2.0, 0.1, 0.37], [0.0, -0.05, z], ink(0.7));
            if i % 3 == 2 {
                for s in SIDES {
                    b.limb("wood", c::WOOD2, [s * half, -1.1, z], [s * half, 0.22, z], [0.07; 2], o());
                }
            }
        }
        hung(b, [half, 0.75, len], c::GOLD);
        b.limb("wood", c::WOOD2, [half, 0.2, len], [half, 0.8, len], [0.05, 0.04], o());
    });
    k.scene.at(node, ax, y, az);
    k.lamp(c::EMBER, 0.6, 3.0, [bx, 0.8, bz]);
    k.chest([-5.4, 6.5], TO_EYE);
    // un kiosque où souffler, sur la rive du nord
    let p = [-9.9, 7.6];
    k.put("kiosque", p, TO_EYE, |b| {
        b.cyl("stone", c::STONE2, [1.35, 1.25, 0.24], [0.0, 0.1, 0.0], o());
        for i in 0..6 {
            let (s, co) = (i as f64 * PI / 3.0 + PI / 6.0).sin_cos();
            b.cyl("stone", c::WHITE, [0.1, 0.085, 1.5], [co * 1.02, 0.95, s * 1.02], o());
        }
        b.cyl("stone", c::STONE3, [1.25, 1.25, 0.16], [0.0, 1.74, 0.0], o());
        b.lathe("tile", c::TEAL, &[[0.001, 0.0], [1.05, 0.0], [1.12, 0.3], [0.85, 0.75], [0.3, 1.1], [0.001, 1.3]], Opts { p: [0.0, 1.8, 0.0], seg: 28, ..o() });
        b.ball("gold", c::GOLD, 0.12, [0.0, 3.16, 0.0], o());
        b.limb("gold", c::GOLD, [0.0, 3.2, 0.0], [0.0, 3.5, 0.0], [0.035, 0.012], o());
        b.cuboid("cloth", c::RED, [0.9, 0.16, 0.9], [0.0, 0.3, 0.0], Opts { round: 0.9, ..o() });
        hung(b, [0.0, 1.62, 0.0], c::GOLD);
    });
    k.round(p[0], p[1], 1.25);
}

fn crossroads(k: &mut Kit) {
    k.put("poteau", [0.9, 3.0], 0.0, |b| {
        b.rock("stone", c::STONE2, 0.3, [0.0, 0.08, 0.0], o());
        b.limb("wood", c::WOOD2, O, [0.0, 2.1, 0.0], [0.09, 0.06], o());
        for (y, a, tone) in [(1.85, 2.4, c::WOOD3), (1.5, -0.8, c::ROPE), (1.18, 0.7, c::WOOD3), (0.88, -2.5, c::ROPE)] {
            b.within(at(0.0, y, 0.0, a), |b| {
                let mut g = Geo::extrude(&[[-0.1, -0.13], [0.72, -0.13], [0.92, 0.0], [0.72, 0.13], [-0.1, 0.13]], 0.07);
                g.translate(0.0, 0.0, 0.05);
                b.add(&g, "wood", tone, Opts { sharp: true, ..ink(0.7) });
                b.cuboid("paint", c::WOOD2, [0.46, 0.035, 0.02], [0.32, 0.02, 0.13], ink(0.0));
            });
        }
    });
    k.round(0.9, 3.0, 0.25);
    k.waypoint(WAYPOINTS[1]);
    // la chatte de pierre, gardienne des voyageurs
    let p = [5.3, 2.5];
    k.put("statue", p, TO_EYE, |b| {
        b.cuboid("stone", c::STONE2, [0.95, 0.5, 0.95], [0.0, 0.22, 0.0], Opts { round: 0.14, ..o() });
        let fur = "#4a4468";
        b.lathe("stone", fur, &[[0.001, 0.0], [0.3, 0.0], [0.32, 0.2], [0.22, 0.6], [0.15, 0.85], [0.001, 0.92]], Opts { p: [0.0, 0.46, -0.05], ..o() });
        b.ball("stone", fur, 0.21, [0.0, 1.42, 0.03], size([1.0, 0.92, 1.0]));
        b.ball("stone", fur, 0.09, [0.0, 1.36, 0.2], o());
        for s in SIDES {
            b.add(&Geo::cone(0.085, 0.27, 8), "stone", fur, Opts { p: [s * 0.12, 1.66, 0.0], r: [0.0, 0.0, -s * 0.12], ..o() });
            b.limb("stone", fur, [s * 0.12, 0.95, 0.16], [s * 0.12, 0.52, 0.25], [0.07, 0.065], o());
            b.ball("glow", c::GOLD, 0.035, [s * 0.085, 1.45, 0.215], ink(0.0));
        }
        b.add(&Geo::torus(0.15, 0.04, 8, 24, PI * 2.0), "gold", c::GOLD, Opts { p: [0.0, 1.2, 0.0], r: [PI / 2.0, 0.0, 0.0], ..o() });
        b.tube("stone", fur, &[[0.2, 0.5, -0.25], [0.42, 0.52, 0.0], [0.36, 0.53, 0.3]], [0.06, 0.045], o());
    });
    k.round(p[0], p[1], 0.6);
}

// ------------------------------------------------------------------ la ville

#[derive(Clone, Copy, PartialEq)]
enum Top {
    Flat,
    Dome(&'static str),
    Upper,
}
/// Maison de terre crue, porte vers +z.
fn house(k: &mut Kit, p: [f64; 2], yaw: f64, [w, h, d]: [f64; 3], clay: &'static str, top: Top, awning: Option<[&'static str; 2]>) {
    k.put("maison", p, yaw, |b| {
        let wall = |b: &mut Builder, [w, h, d]: [f64; 3], y: f64, z: f64, tone: &str| {
            b.cuboid("clay", tone, [w, h, d], [0.0, y + h / 2.0, z], Opts { taper: 0.93, round: 0.12, ..o() });
            // le parapet et ses merlons
            let (tw, td) = (w * 0.93, d * 0.93);
            for s in SIDES {
                b.cuboid("clay", c::CLAY3, [tw + 0.06, 0.2, 0.16], [0.0, y + h + 0.04, z + s * (td / 2.0 - 0.06)], ink(0.8));
                b.cuboid("clay", c::CLAY3, [0.16, 0.2, td + 0.06], [s * (tw / 2.0 - 0.06), y + h + 0.04, z], ink(0.8));
                for q in SIDES {
                    b.cuboid("clay", c::CLAY3, [0.26, 0.36, 0.26], [s * (tw / 2.0 - 0.07), y + h + 0.18, z + q * (td / 2.0 - 0.07)], Opts { taper: 0.75, ..o() });
                }
            }
        };
        wall(b, [w, h, d], -0.1, 0.0, clay);
        let front = |y: f64| d / 2.0 * lerp(1.0, 0.93, y / h);
        // les poutres qui dépassent
        let n = (w / 0.55) as usize;
        for i in 0..n {
            let x = ((i as f64 + 0.5) / n as f64 - 0.5) * w * 0.86;
            b.limb("wood", c::WOOD2, [x, h * 0.86, front(h) - 0.1], [x, h * 0.86, front(h) + 0.16], [0.05; 2], o());
        }
        let door = |b: &mut Builder, x: f64, z: f64, q: f64, y: f64| {
            b.cuboid("clay", c::CLAY3, [0.78 * q, 1.0 * q, 0.14], [x, y + 0.5 * q, z], o());
            b.ball("clay", c::CLAY3, 0.39 * q, [x, y + 1.0 * q, z], Opts { s: [1.0, 1.0, 0.18], ..o() });
            b.cuboid("wood", c::WOOD2, [0.54 * q, 0.96 * q, 0.1], [x, y + 0.48 * q, z + 0.05], ink(0.4));
            b.ball("wood", c::WOOD2, 0.27 * q, [x, y + 0.96 * q, z + 0.05], Opts { s: [1.0, 1.0, 0.18], ..ink(0.4) });
        };
        let window = |b: &mut Builder, x: f64, y: f64, z: f64| {
            b.cuboid("clay", c::CLAY3, [0.44, 0.52, 0.1], [x, y, z], ink(0.8));
            b.cuboid("glow", "#ffd98a", [0.28, 0.36, 0.08], [x, y, z + 0.03], Opts { round: 0.45, ..ink(0.4) });
            b.cuboid("wood", c::WOOD2, [0.03, 0.36, 0.04], [x, y, z + 0.08], ink(0.0));
            b.cuboid("wood", c::WOOD2, [0.28, 0.03, 0.04], [x, y, z + 0.08], ink(0.0));
        };
        let dx = if w > 2.6 { -w * 0.18 } else { 0.0 };
        door(b, dx, front(0.5), 1.0, 0.0);
        if w > 2.0 {
            window(b, w * 0.26, h * 0.52, front(h * 0.52));
        }
        // un côté se voit aussi
        b.within(at(0.0, 0.0, 0.0, PI / 2.0), |b| {
            window(b, -d * 0.18, h * 0.55, w / 2.0 * 0.965);
            window(b, d * 0.2, h * 0.55, w / 2.0 * 0.965);
        });
        if let Some(t) = awning {
            for i in 0..5 {
                let x = dx - 0.56 + i as f64 * 0.28;
                b.cuboid("cloth", t[i % 2], [0.29, 0.05, 0.85], [x, 1.5, front(1.4) + 0.36], Opts { r: [0.45, 0.0, 0.0], ..ink(0.6) });
            }
            for s in SIDES {
                b.limb("wood", c::WOOD2, [dx + s * 0.66, 0.0, front(0.0) + 0.68], [dx + s * 0.66, 1.34, front(0.0) + 0.68], [0.04; 2], o());
            }
        }
        match top {
            Top::Flat => {
                jar(b, [-w * 0.28, h - 0.1, 0.1], 0.7, c::CLAY2);
                b.cuboid("cloth", c::PLUM, [0.9, 0.1, 0.6], [w * 0.16, h, 0.0], ink(0.5));
            }
            Top::Dome(tone) => {
                let q = w.min(d) * 0.36;
                b.cyl("clay", c::CLAY3, [q * 1.12, q * 1.08, 0.4], [0.0, h + 0.1, 0.0], o());
                let pts = [[0.001, 0.0], [q, 0.0], [q * 1.08, q * 0.4], [q * 0.8, q], [q * 0.24, q * 1.45], [0.001, q * 1.7]];
                b.lathe("tile", tone, &pts, Opts { p: [0.0, h + 0.26, 0.0], seg: 28, ..o() });
                b.ball("gold", c::GOLD, 0.1, [0.0, h + 0.3 + q * 1.68, 0.0], o());
                b.limb("gold", c::GOLD, [0.0, h + 0.3 + q * 1.7, 0.0], [0.0, h + 0.68 + q * 1.7, 0.0], [0.035, 0.012], o());
            }
            Top::Upper => {
                let z = -d * 0.16;
                wall(b, [w * 0.62, h * 0.62, d * 0.6], h - 0.1, z, c::CLAY);
                let f = z + d * 0.3 * 0.97;
                door(b, -w * 0.1, f, 0.72, h - 0.05);
                window(b, w * 0.16, h + h * 0.32, f);
                // l'échelle
                for s in SIDES {
                    b.limb("wood", c::WOOD, [w * 0.36 + s * 0.13, 0.0, d * 0.76], [w * 0.36 + s * 0.13, h + 0.35, d * 0.44], [0.032; 2], ink(0.6));
                }
                for i in 1..8 {
                    let t = i as f64 / 8.0;
                    let (y, zz) = (t * (h + 0.35), lerp(d * 0.76, d * 0.44, t));
                    b.limb("wood", c::WOOD3, [w * 0.36 - 0.13, y, zz], [w * 0.36 + 0.13, y, zz], [0.025; 2], ink(0.5));
                }
            }
        }
    });
    k.bar(p, yaw, w / 2.0 + 0.05, d / 2.0 + 0.05);
}
/// Muret crénelé le long d'une ligne.
fn wall(k: &mut Kit, line: &[[f64; 2]], h: f64) {
    for w in line.windows(2) {
        let ([ax, az], [bx, bz]) = (w[0], w[1]);
        let len = (bx - ax).hypot(bz - az);
        let yaw = -(bz - az).atan2(bx - ax);
        let mid = [(ax + bx) / 2.0, (az + bz) / 2.0];
        k.put("rempart", mid, yaw, |b| {
            b.cuboid("clay", c::CLAY, [len + 0.3, h + 0.5, 0.42], [0.0, h / 2.0 - 0.25, 0.0], Opts { round: 0.2, ..o() });
            let n = (len / 0.62) as usize;
            for i in 0..=n {
                let x = (i as f64 / n as f64 - 0.5) * len;
                b.cuboid("clay", c::CLAY3, [0.34, 0.34, 0.46], [x, h + 0.12, 0.0], Opts { taper: 0.85, ..o() });
            }
        });
        k.bar(mid, yaw, len / 2.0 + 0.1, 0.22);
    }
}

fn town(k: &mut Kit) {
    let [w, r] = [c::CLAY, c::CLAY2];
    house(k, [-22.8, 16.8], PI / 2.0, [3.4, 2.5, 2.9], c::CLAY3, Top::Dome(c::BLUE), None);
    house(k, [-20.0, 12.2], 0.1, [2.9, 1.9, 2.3], w, Top::Upper, Some([c::RED, c::WHITE]));
    house(k, [-23.0, 20.8], PI / 2.0 - 0.1, [2.7, 1.8, 2.5], r, Top::Upper, Some([c::TEAL, c::WHITE]));
    house(k, [-12.6, 10.9], -0.1, [2.2, 1.7, 2.0], r, Top::Dome("#e8a03c"), None);
    house(k, [-24.6, 12.7], PI / 2.0, [1.9, 1.7, 1.9], w, Top::Flat, None);
    house(k, [-13.4, 23.4], 0.2, [2.3, 1.5, 1.9], w, Top::Flat, Some([c::GOLD2, c::WHITE]));
    // le minaret
    let p = [-26.0, 18.8];
    k.put("minaret", p, TO_EYE, |b| {
        b.cuboid("clay", c::CLAY2, [1.3, 1.0, 1.3], [0.0, 0.4, 0.0], Opts { round: 0.12, ..o() });
        for i in 0..5 {
            b.cyl("clay", if i % 2 == 0 { c::CLAY3 } else { c::CLAY2 }, [0.52 - i as f64 * 0.03, 0.49 - i as f64 * 0.03, 0.9], [0.0, 1.3 + i as f64 * 0.88, 0.0], o());
        }
        b.cyl("clay", c::CLAY3, [0.44, 0.62, 0.26], [0.0, 5.4, 0.0], o());
        for i in 0..6 {
            let (s, co) = (i as f64 * PI / 3.0).sin_cos();
            b.limb("clay", c::WHITE, [co * 0.36, 5.5, s * 0.36], [co * 0.36, 6.2, s * 0.36], [0.055; 2], o());
        }
        b.ball("glow", "#ffe6a0", 0.2, [0.0, 5.85, 0.0], o());
        b.halo(c::GOLD, 1.8, [0.0, 5.85, 0.0]);
        b.lathe("tile", c::BLUE, &[[0.001, 0.0], [0.5, 0.0], [0.54, 0.2], [0.36, 0.55], [0.1, 0.8], [0.001, 0.95]], Opts { p: [0.0, 6.2, 0.0], seg: 24, ..o() });
        b.limb("gold", c::GOLD, [0.0, 7.1, 0.0], [0.0, 7.5, 0.0], [0.04, 0.012], o());
    });
    k.round(p[0], p[1], 0.8);

    // la fontaine de la place
    let p = [-17.6, 17.0];
    k.put("fontaine", p, 0.0, |b| {
        b.lathe("stone", c::STONE3, &[[0.001, 0.0], [1.15, 0.0], [1.2, 0.42], [1.0, 0.44], [0.96, 0.2], [0.001, 0.18]], Opts { steps: Some(0), seg: 32, ..o() });
        b.cyl("glow", "#45b8d8", [0.98, 0.98, 0.05], [0.0, 0.32, 0.0], ink(0.0));
        b.add(&Geo::torus(0.62, 0.025, 6, 32, PI * 2.0), "glow", "#e6fbff", Opts { p: [0.0, 0.35, 0.0], r: [PI / 2.0, 0.0, 0.0], ..ink(0.0) });
        b.cyl("stone", c::STONE, [0.18, 0.13, 0.75], [0.0, 0.6, 0.0], o());
        b.lathe("tile", c::TEAL, &[[0.001, 0.0], [0.2, 0.02], [0.52, 0.2], [0.5, 0.26], [0.001, 0.2]], Opts { p: [0.0, 0.92, 0.0], ..o() });
        b.ball("glow", "#d9fbff", 0.14, [0.0, 1.24, 0.0], Opts { s: [1.0, 1.3, 1.0], ..ink(0.5) });
        for i in 0..6 {
            let (s, co) = (i as f64 * PI / 3.0).sin_cos();
            b.tube("glow", "#9be6f5", &[[co * 0.48, 1.12, s * 0.48], [co * 0.66, 1.0, s * 0.66], [co * 0.76, 0.34, s * 0.76]], [0.035, 0.025], ink(0.3));
        }
    });
    k.round(p[0], p[1], 1.25);
    k.lamp(c::MAGIC, 0.35, 3.0, [p[0], 1.2, p[1]]);

    stall(k, [-16.2, 21.9], 0.0, [c::BLUE, c::WHITE], 2);
    stall(k, [-19.6, 22.4], 0.15, [c::RED, c::WHITE], 1);
    k.goods([-14.6, 13.0], 0.8);
    k.goods([-20.7, 14.6], 0.3);
    k.goods([-21.0, 24.2], 0.0);
    k.rug([-20.4, 18.9], 0.1, [1.5, 0.9], [c::BLUE, "#f0c878", c::RED]);
    k.waypoint(WAYPOINTS[2]);
    for (p, yaw) in [([-14.0, 18.6], 2.4), ([-20.6, 19.9], 1.0), ([-16.7, 13.4], -0.6)] {
        k.lantern(p, yaw);
    }
    k.lamp(c::EMBER, 0.6, 3.6, [-21.0, 1.6, 16.2]);

    // la porte de l'est et le rempart, plus bas du côté du regard
    let (gx, gz) = (-9.9, 17.6);
    for s in SIDES {
        let q = [gx, gz + s * 1.7];
        k.put("porte", q, 0.0, |b| {
            b.cuboid("clay", c::CLAY2, [1.15, 2.7, 1.15], [0.0, 1.2, 0.0], Opts { taper: 0.88, round: 0.12, ..o() });
            b.cuboid("clay", c::CLAY3, [1.2, 0.22, 1.2], [0.0, 2.6, 0.0], o());
            for (x, z) in [(-0.44, -0.44), (0.44, -0.44), (-0.44, 0.44), (0.44, 0.44)] {
                b.cuboid("clay", c::CLAY3, [0.32, 0.36, 0.32], [x, 2.84, z], Opts { taper: 0.8, ..o() });
            }
            for i in 0..3 {
                b.cuboid("tile", c::BLUE, [0.05, 0.2, 0.2], [0.52, 1.0 + i as f64 * 0.42, 0.0], Opts { r: [PI / 4.0, 0.0, 0.0], ..ink(0.4) });
            }
        });
        k.bar(q, 0.0, 0.58, 0.58);
    }
    k.put("linteau", [gx, gz], 0.0, |b| {
        b.cuboid("clay", c::CLAY3, [0.7, 0.36, 2.6], [0.0, 2.2, 0.0], o());
        b.ball("gold", c::GOLD, 0.24, [0.38, 2.24, 0.0], size([0.4, 1.0, 1.0]));
    });
    wall(k, &[[-10.0, 20.0], [-10.8, 23.6], [-12.2, 25.8], [-17.0, 26.4], [-22.4, 26.2], [-26.4, 24.4]], 0.7);
    wall(k, &[[-10.0, 15.2], [-10.2, 12.4]], 0.9);
    k.banner([-10.6, 20.9], 3.3, [c::BLUE, c::GOLD]);
    k.banner([-11.0, 14.6], 3.3, [c::BLUE, c::GOLD]);
}

// ------------------------------------------------------------------ détours

/// Un navire, là où il n'y a plus de mer.
fn ship(k: &mut Kit) {
    let yaw = -0.95;
    k.put("navire", WRECK, yaw, |b| {
        b.within(at(0.0, -0.25, 0.0, 0.0) * DMat4::from_rotation_z(-0.26) * DMat4::from_rotation_x(-0.1), |b| {
            // la coque : des virures qui suivent la ligne du navire
            let wide = |t: f64, y: f64| (1.0 - (t * 2.0 - 1.0).abs().powf(2.6)) * lerp(0.55, 1.3, y) + 0.04;
            let line = |s: f64, y: f64| -> Vec<[f64; 3]> {
                (0..=6)
                    .map(|i| {
                        let t = i as f64 / 6.0;
                        [s * wide(t, y), y * 1.55 + (t * 2.0 - 1.0).powi(2) * 0.55 * y, (t - 0.5) * 6.2]
                    })
                    .collect()
            };
            for s in SIDES {
                for j in 0..7 {
                    let y = j as f64 / 6.0;
                    let pts = line(s, y);
                    // du côté du regard, des planches manquent et laissent voir les membrures
                    let pts = if s > 0.0 && (2..6).contains(&j) { if j % 2 == 0 { pts[..3].to_vec() } else { pts[..4].to_vec() } } else { pts };
                    let tone = [c::WOOD2, c::WOOD, c::WOOD3, c::WOOD, "#a87850", c::WOOD, c::WOOD2][j];
                    b.tube("wood", tone, &pts, [0.15, 0.14], Opts { steps: Some(14), ..ink(0.7) });
                }
                for i in 1..9 {
                    let t = i as f64 / 9.0;
                    let p = |y: f64| [s * (wide(t, y) - 0.08), y * 1.55 + (t * 2.0 - 1.0).powi(2) * 0.55 * y, (t - 0.5) * 6.2];
                    b.tube("wood", c::WOOD2, &[p(0.0), p(0.5), p(1.0), [p(1.0)[0], p(1.0)[1] + 0.22, p(1.0)[2]]], [0.075, 0.06], o());
                }
            }
            for i in 0..8 {
                let t = 0.12 + i as f64 * 0.055;
                b.cuboid("wood", if i % 2 == 0 { c::WOOD3 } else { "#a87850" }, [wide(t, 0.9) * 1.8, 0.08, 0.32], [0.0, 1.42 + (t * 2.0 - 1.0).powi(2) * 0.45, (t - 0.5) * 6.2], ink(0.6));
            }
            // la figure de proue, une baleine : souvenir d'une autre baie
            b.ball("paint", "#4f7fc0", 0.4, [0.0, 2.2, 3.35], size([0.85, 0.8, 1.2]));
            b.ball("paint", "#e6eef5", 0.37, [0.0, 2.12, 3.42], Opts { s: [0.85, 0.68, 1.15], ..ink(0.0) });
            for s in SIDES {
                b.ball("dark", c::DARK, 0.05, [s * 0.32, 2.26, 3.55], ink(0.0));
            }
            // le mât brisé et ce qui reste de la voile
            b.limb("wood", c::WOOD, [0.0, 0.2, 0.3], [0.0, 4.5, 0.1], [0.14, 0.09], o());
            // la vergue a tourné : la toile déchirée fait face à qui arrive
            b.within(at(0.0, 0.0, 0.0, PI / 2.0), |b| {
                b.limb("wood", c::WOOD2, [-1.5, 3.6, 0.2], [1.35, 3.85, 0.2], [0.07, 0.06], o());
                for (i, (x, l)) in [(-1.25, 1.5), (-0.8, 2.0), (-0.35, 1.2), (0.12, 1.75), (0.58, 0.8), (1.0, 1.1)].into_iter().enumerate() {
                    let y = 3.62 + x * 0.09;
                    b.cuboid("cloth", if i % 2 == 0 { c::WHITE } else { "#eedcc0" }, [0.44, l, 0.06], [x, y - l / 2.0, 0.24], Opts { r: [0.06 * (i as f64 - 2.0), 0.0, 0.05], ..ink(0.6) });
                }
            });
            b.limb("rope", c::ROPE, [0.0, 4.4, 0.1], [0.0, 2.0, 3.0], [0.02; 2], ink(0.4));
            b.limb("rope", c::ROPE, [0.0, 4.4, 0.1], [0.0, 1.95, -2.9], [0.02; 2], ink(0.4));
        });
        // l'ancre
        b.limb("iron", c::IRON, [2.3, -0.1, 1.2], [2.6, 0.75, 1.5], [0.06; 2], o());
        b.tube("iron", c::IRON, &[[1.95, 0.3, 1.05], [2.3, 0.0, 1.25], [2.75, 0.25, 1.3]], [0.06, 0.05], o());
        b.add(&Geo::torus(0.12, 0.035, 8, 20, PI * 2.0), "iron", c::IRON, Opts { p: [2.64, 0.86, 1.54], ..o() });
    });
    k.bar(WRECK, yaw, 1.3, 3.1);
    k.chest([0.6, 21.4], 0.9);
    k.goods([-0.4, 25.6], 0.6);
}

/// Des ruines que les scarabées ont faites leurs, autour d'une idole. Renvoie l'idole, qui flotte.
fn nest(k: &mut Kit) -> NodeId {
    let Site { x, z, .. } = NEST;
    let p = [x - 0.4, z + 1.0];
    let base = k.put("autel", p, TO_EYE, |b| {
        b.cyl("stone", c::STONE2, [1.15, 1.05, 0.26], [0.0, 0.1, 0.0], o());
        b.cyl("stone", c::STONE3, [0.75, 0.62, 0.42], [0.0, 0.42, 0.0], o());
        for i in 0..8 {
            let (s, co) = (i as f64 * PI / 4.0).sin_cos();
            b.cuboid("glow", c::MAGIC, [0.08, 0.2, 0.05], [s * 0.69, 0.42, co * 0.69], Opts { r: [0.0, i as f64 * PI / 4.0, 0.0], ..ink(0.0) });
        }
    });
    let idol = k.part(base, "scarabée d'or", [0.0, 1.35, 0.0], |b| {
        b.ball("gold", c::GOLD, 0.34, O, size([0.95, 0.6, 1.2]));
        b.ball("gold", c::GOLD2, 0.2, [0.0, 0.02, 0.42], o());
        b.limb("gold", c::GOLD2, [0.0, 0.2, 0.3], [0.0, 0.2, -0.36], [0.018; 2], ink(0.0));
        for s in SIDES {
            b.ball("gem", c::MAGIC, 0.08, [s * 0.1, 0.12, 0.5], Opts { shine: Some(0.8), ..ink(0.5) });
            for i in 0..3 {
                let q = i as f64 * 0.24 - 0.22;
                b.tube("gold", c::GOLD2, &[[s * 0.26, -0.05, q], [s * 0.48, 0.02, q * 1.3], [s * 0.56, -0.2, q * 1.5]], [0.035, 0.02], o());
            }
            b.add(&leaf(&[[s * 0.2, 0.1, 0.1], [s * 0.7, 0.42, 0.0], [s * 1.15, 0.36, -0.15]], 0.24, 0.0, 10), "gold", "#ffe08a", ink(0.6));
        }
        b.halo(c::GOLD, 2.0, O);
    });
    k.round(p[0], p[1], 1.1);
    k.lamp(c::GOLD, 0.8, 4.0, [p[0], 1.5, p[1]]);
    for (i, (dx, dz, h, broken)) in [(-2.6, -1.6, 2.5, false), (-0.6, -2.9, 1.5, true), (2.6, -1.4, 0.9, true), (-3.0, 1.0, 1.9, true), (3.0, 1.2, 2.5, false)].into_iter().enumerate() {
        let q = [x + dx, z + dz];
        k.put("colonne", q, i as f64, |b| column(b, O, h, 1.0, broken));
        k.round(q[0], q[1], 0.42);
    }
    // un fût couché, et les boules que roulent les scarabées
    let q = [x + 1.4, z + 3.4];
    k.put("fût", q, 0.5, |b| {
        for i in 0..3 {
            b.cyl("stone", if i % 2 == 0 { c::STONE } else { c::STONE3 }, [0.32, 0.3, 0.55], [(i as f64 - 1.0) * 0.6, 0.22, i as f64 * 0.06], rot([0.0, 0.1 * i as f64, PI / 2.0]));
        }
    });
    k.bar(q, 0.5, 0.9, 0.3);
    k.chest([x + 1.6, z - 2.6], 0.6);
    idol
}

/// Ce qui reste d'une bête immense : on passe entre ses côtes.
fn bones(k: &mut Kit) {
    let p = [-22.6, 3.9];
    k.put("squelette", p, 0.12, |b| {
        let line: Vec<[f64; 3]> = (0..=6).map(|i| [0.0, 2.35 - (i as f64 - 3.4).powi(2) * 0.13, -3.4 + i as f64 * 1.05]).collect();
        b.tube("bone", c::BONE2, &line, [0.16, 0.24], Opts { steps: Some(20), ..o() });
        for i in 0..8 {
            let t = i as f64 / 7.0;
            let z = lerp(-2.3, 2.4, t);
            let y = 2.3 - ((z + 3.4) / 1.05 - 3.4).powi(2) * 0.13;
            let w = 1.0 + (t * PI).sin() * 0.75;
            b.cuboid("bone", c::BONE, [0.34, 0.5, 0.3], [0.0, y + 0.18, z], Opts { taper: 0.55, ..o() });
            for s in SIDES {
                // du côté du regard, deux côtes sont brisées
                let cut = s > 0.0 && (i == 3 || i == 4);
                let mut path = vec![[s * 0.1, y, z], [s * w * 0.85, y - 0.1, z + 0.05], [s * w * 1.12, y * 0.5, z + 0.12]];
                if !cut {
                    path.push([s * w * 0.82, -0.12, z + 0.2]);
                }
                b.tube("bone", if i % 2 == 0 { c::BONE } else { c::BONE2 }, &path, [0.13, 0.075], Opts { steps: Some(16), ..o() });
            }
        }
        // le crâne, posé sur le sable
        b.within(at(0.15, 0.55, 4.3, 0.3) * DMat4::from_rotation_x(0.12), |b| {
            b.ball("bone", c::BONE, 0.85, [0.0, 0.1, 0.0], size([0.95, 0.8, 1.05]));
            b.cuboid("bone", c::BONE, [0.95, 0.55, 1.25], [0.0, -0.1, 0.95], Opts { taper: 0.8, round: 0.5, ..o() });
            b.cuboid("bone", c::BONE2, [0.8, 0.16, 1.2], [0.0, -0.46, 0.9], o());
            for s in SIDES {
                b.ball("dark", c::DARK, 0.25, [s * 0.5, 0.2, 0.5], Opts { s: [0.7, 0.9, 0.9], ..ink(0.0) });
                b.ball("dark", c::DARK, 0.08, [s * 0.17, 0.12, 1.5], ink(0.0));
                b.tube("bone", c::BONE2, &[[s * 0.5, 0.55, -0.2], [s * 1.1, 0.95, -0.3], [s * 1.35, 1.6, 0.1]], [0.17, 0.03], o());
                for i in 0..4 {
                    b.add(&Geo::cone(0.075, 0.26, 7), "bone", c::WHITE, Opts { p: [s * 0.38, -0.38, 0.55 + i as f64 * 0.28], r: [PI, 0.0, 0.0], ..o() });
                }
            }
        });
    });
    let (sin, cos) = 0.12f64.sin_cos();
    for s in SIDES {
        for i in 0..8 {
            let t = i as f64 / 7.0;
            let (x, z) = (s * (1.0 + (t * PI).sin() * 0.75) * 0.9, lerp(-2.3, 2.4, t) + 0.15);
            if !(s > 0.0 && (i == 3 || i == 4)) {
                k.round(p[0] + x * cos + z * sin, p[1] - x * sin + z * cos, 0.1);
            }
        }
    }
    k.round(p[0] + 0.9, p[1] + 4.6, 1.0);
    k.chest([-22.9, 2.9], 1.1);
}

/// Une arche que le vent a creusée.
fn arch(k: &mut Kit) {
    k.put("arche", ARCH, TO_EYE, |b| {
        let path = [[-1.9, -0.4, 0.0], [-1.75, 1.6, 0.05], [-0.7, 3.0, 0.0], [0.8, 2.9, -0.05], [1.7, 1.5, 0.0], [1.95, -0.4, 0.05]];
        b.tube("rock", c::ROCK, &path, [0.85, 0.72], Opts { steps: Some(34), ..o() });
        // les strates, en bourrelets
        for (i, y) in [0.35, 0.8, 1.25].into_iter().enumerate() {
            for s in SIDES {
                b.cyl("rock", [c::ROCK2, "#e0a878", c::ROCK2][i], [0.9 - y * 0.05, 0.88 - y * 0.05, 0.16], [s * (1.87 - y * 0.08), y, 0.03], ink(0.5));
            }
        }
        for (i, [x, y]) in [[-0.9, 3.55], [0.1, 3.75], [1.0, 3.4]].into_iter().enumerate() {
            b.rock("rock", ["#d99a6c", c::ROCK, "#d99a6c"][i], 0.42, [x, y, 0.0], Opts { s: [1.3, 0.6, 1.0], ..rot([0.0, i as f64, 0.1]) });
        }
    });
    let q = 1.9 / 2f64.sqrt();
    k.round(ARCH[0] - q, ARCH[1] + q, 0.85);
    k.round(ARCH[0] + q, ARCH[1] - q, 0.85);
    k.chest([-24.95, -3.35], TO_EYE);
}

fn lost_wagon(k: &mut Kit) {
    wagon(k, [11.8, 5.2], 2.5, c::TEAL, true);
    k.goods([13.4, 6.6], 0.4);
    k.chest([10.2, 6.7], 0.5);
    k.put("ossements", [13.6, 4.2], 0.6, |b| {
        b.ball("bone", c::BONE, 0.2, [0.0, 0.14, 0.4], size([0.8, 0.8, 1.4]));
        for i in 0..4 {
            let z = -0.1 - i as f64 * 0.22;
            for s in SIDES {
                b.tube("bone", c::BONE2, &[[0.0, 0.34, z], [s * 0.26, 0.3, z], [s * 0.3, 0.0, z]], [0.035, 0.02], ink(0.6));
            }
        }
        for s in SIDES {
            b.tube("bone", c::BONE2, &[[s * 0.1, 0.24, 0.3], [s * 0.32, 0.36, 0.25], [s * 0.36, 0.55, 0.32]], [0.04, 0.012], o());
        }
    });
}

// ------------------------------------------------------------------ le défilé et le phare

/// Un temple taillé dans la mesa : frontons, colonnes, et une porte d'où sourd une lueur.
fn tomb(k: &mut Kit) {
    let node = k.put("tombeau", TOMB, PI / 2.0, |b| {
        let (rose, pale, dark) = ("#d98a68", "#eeb48c", "#b8695a");
        b.cuboid("rock", dark, [5.2, 4.5, 1.6], [0.0, 2.1, -0.95], Opts { round: 0.06, ..o() });
        b.cuboid("rock", pale, [5.5, 0.3, 1.5], [0.0, 0.1, 0.25], o());
        b.cuboid("rock", rose, [5.0, 0.2, 1.0], [0.0, 0.3, 0.2], o());
        // rez-de-chaussée : quatre colonnes et un fronton
        for x in [-2.05, -1.0, 1.0, 2.05] {
            b.cuboid("rock", pale, [0.48, 0.16, 0.48], [x, 0.46, 0.25], o());
            b.cyl("rock", rose, [0.2, 0.17, 1.65], [x, 1.32, 0.25], o());
            b.cyl("rock", pale, [0.17, 0.28, 0.2], [x, 2.2, 0.25], o());
        }
        b.cuboid("rock", pale, [4.9, 0.28, 0.85], [0.0, 2.44, 0.1], o());
        let gable = |b: &mut Builder, w: f64, h: f64, y: f64, z: f64, x: f64, tone: &str| {
            let mut g = Geo::extrude(&[[-w, 0.0], [w, 0.0], [0.0, h]], 0.5);
            g.translate(x, y, z - 0.25);
            b.add(&g, "rock", tone, Opts { sharp: true, ..o() });
        };
        gable(b, 1.55, 0.62, 2.58, 0.2, 0.0, rose);
        b.ball("gold", c::GOLD, 0.17, [0.0, 2.8, 0.47], size([1.0, 1.0, 0.4]));
        // étage : une rotonde entre deux demi-frontons
        b.cyl("rock", rose, [0.62, 0.6, 1.0], [0.0, 3.6, 0.0], o());
        for i in -1..2 {
            let (s, co) = (i as f64 * 0.75).sin_cos();
            b.cyl("rock", pale, [0.1, 0.09, 0.95], [s * 0.66, 3.6, co * 0.66], o());
        }
        b.cyl("rock", pale, [0.8, 0.82, 0.16], [0.0, 4.14, 0.0], o());
        b.lathe("rock", rose, &[[0.001, 0.0], [0.74, 0.0], [0.5, 0.4], [0.16, 0.66], [0.001, 0.7]], Opts { p: [0.0, 4.2, 0.0], ..o() });
        jar(b, [0.0, 4.84, 0.0], 0.75, c::GOLD);
        for s in SIDES {
            b.cuboid("rock", rose, [1.05, 1.15, 0.6], [s * 1.8, 3.15, -0.05], Opts { round: 0.1, ..o() });
            for x in [1.42, 2.18] {
                b.cyl("rock", pale, [0.11, 0.1, 1.05], [s * x, 3.15, 0.32], o());
            }
            b.cuboid("rock", pale, [1.25, 0.18, 0.75], [s * 1.8, 3.78, 0.0], o());
            gable(b, 0.62, 0.42, 3.86, 0.05, s * 1.8, rose);
            b.cuboid("dark", c::DARK, [0.36, 0.55, 0.06], [s * 1.8, 3.1, 0.27], Opts { round: 0.45, ..ink(0.4) });
        }
        // la porte et sa lueur
        b.cuboid("rock", pale, [1.25, 1.75, 0.2], [0.0, 1.25, -0.12], o());
        b.cuboid("dark", "#2c1f3f", [0.88, 1.5, 0.16], [0.0, 1.14, -0.03], ink(0.4));
        b.cuboid("glow", "#8a5cf0", [0.5, 1.1, 0.06], [0.0, 0.98, 0.05], Opts { round: 0.45, ..ink(0.0) });
        b.cuboid("glow", "#d9c0ff", [0.2, 0.75, 0.05], [0.0, 0.84, 0.08], Opts { round: 0.45, ..ink(0.0) });
        b.halo("#a87bff", 2.4, [0.0, 1.1, 0.35]);
        let r = &mut Rng::new(3);
        let tones = ["#7a55c0", "#b58af0", "#f0dcff"];
        crystals(b, [-2.7, 0.0, 0.7], [-0.2, 1.0, 0.4], tones, 6, 0.95, r, 0.5);
        crystals(b, [2.75, 0.0, 0.6], [0.2, 1.0, 0.4], tones, 5, 0.8, r, 0.5);
    });
    let _ = node;
    k.bar([TOMB[0] - 0.2, TOMB[1]], PI / 2.0, 2.7, 1.1);
    k.lamp("#a87bff", 0.9, 4.2, [TOMB[0] + 1.3, 1.2, TOMB[1]]);
    for s in SIDES {
        k.brazier([TOMB[0] + 1.7, TOMB[1] + s * 2.4], 1.1, "#a87bff");
    }
    k.chest([18.9, -12.6], -0.6);
}

/// Le phare du désert : ses feux guident les caravanes comme d'autres les barques.
fn beacon(k: &mut Kit) -> NodeId {
    let [x, z] = [BEACON.x + 0.5, BEACON.z - 0.6];
    const H: f64 = 0.92;
    let wide = |t: f64| lerp(1.0, 0.62, t);
    let top = H * 5.0 + 0.35;
    let node = k.put("phare", [x, z], 0.0, |b| {
        b.cyl("stone", c::STONE2, [1.4, 1.2, 0.45], [0.0, 0.12, 0.0], o());
        for i in 0..5 {
            let q = i as f64;
            b.cyl("clay", if i % 2 == 1 { c::WHITE } else { "#d8563f" }, [wide(q / 5.0), wide((q + 1.0) / 5.0), H], [0.0, 0.3 + H * (q + 0.5), 0.0], o());
        }
        b.within(at(0.0, 0.3, 0.0, TO_EYE), |b| {
            b.cuboid("clay", c::CLAY3, [0.74, 1.0, 0.14], [0.0, 0.45, 0.94], Opts { round: 0.4, ..o() });
            b.cuboid("wood", c::WOOD2, [0.5, 0.82, 0.12], [0.0, 0.4, 1.0], Opts { round: 0.4, ..o() });
            b.cuboid("stone", c::STONE, [0.9, 0.14, 0.45], [0.0, 0.02, 1.15], o());
            for (i, a) in [(1.6, 0.35), (2.7, -0.3), (3.8, 0.25)] {
                b.within(at(0.0, i * H, 0.0, a), |b| {
                    b.cuboid("glow", "#ffe6a0", [0.22, 0.4, 0.08], [0.0, 0.0, wide(i / 5.0) - 0.01], Opts { round: 0.5, ..o() });
                });
            }
        });
        b.cyl("stone", c::STONE3, [0.72, 1.0, 0.24], [0.0, top, 0.0], o());
        for i in 0..10 {
            let (s, co) = (i as f64 / 10.0 * PI * 2.0).sin_cos();
            b.cuboid("clay", c::CLAY3, [0.26, 0.3, 0.2], [s * 0.88, top + 0.22, co * 0.88], rot([0.0, i as f64 / 10.0 * PI * 2.0, 0.0]));
        }
        b.lathe("gold", c::GOLD2, &[[0.001, 0.0], [0.2, 0.0], [0.5, 0.28], [0.52, 0.36], [0.001, 0.3]], Opts { p: [0.0, top + 0.12, 0.0], ..o() });
        b.fire("#ff7a2e", 0.95, [0.0, top + 0.4, 0.0], 1.3);
        b.fire("#ffc65a", 0.6, [0.12, top + 0.4, 0.12], 0.0);
        for i in 0..5 {
            let (s, co) = (i as f64 / 5.0 * PI * 2.0).sin_cos();
            b.limb("iron", c::DARK, [s * 0.62, top + 0.1, co * 0.62], [s * 0.56, top + 1.5, co * 0.56], [0.045; 2], o());
        }
        b.lathe("tile", "#d8563f", &[[0.001, 0.0], [0.74, 0.0], [0.78, 0.1], [0.55, 0.5], [0.18, 0.78], [0.001, 0.86]], Opts { p: [0.0, top + 1.5, 0.0], seg: 28, ..o() });
        b.ball("gold", c::GOLD, 0.11, [0.0, top + 2.42, 0.0], o());
        b.limb("gold", c::GOLD, [0.0, top + 2.45, 0.0], [0.0, top + 2.85, 0.0], [0.04, 0.012], o());
    });
    k.round(x, z, 1.35);
    k.lamp(c::GOLD, 0.9, 6.0, [x, top + 0.9, z]);
    k.smokes.push([x, floor(x, z) + top + 2.0, z]);
    // la cahute du gardien
    house(k, [BEACON.x - 1.2, BEACON.z - 2.5], TO_EYE, [1.7, 1.3, 1.5], c::CLAY, Top::Flat, None);
    k.banner([BEACON.x - 2.3, BEACON.z + 0.4], 2.4, [c::RED, c::WHITE]);

    // le faisceau de Whale Bay, qui ne s'arrête pas
    let beam = k.group(node, "faisceau", [0.0, top + 0.85, 0.0]);
    for s in SIDES {
        let mut g = Geo::cylinder_with(0.0, 1.4, 8.5, 40, 12, true, 0.0, PI * 2.0);
        g.translate(0.0, -4.25, 0.0);
        g.transform(&DMat4::from_rotation_z(s * PI / 2.0));
        let m = Material::new("lighthouse/beam", include_str!("../lighthouse/shaders/beam.wgsl")).double_sided().additive();
        let mut mesh = surface(&g, m, false);
        mesh.order = 8;
        k.scene.mesh(beam, mesh);
    }
    beam
}

// ------------------------------------------------------------------ pillards et colosse

fn bandits(k: &mut Kit) {
    let Site { x, z, .. } = BANDITS;
    for (i, (dx, dz, yaw, tone)) in [(-1.9, -2.2, 0.5, "#5a4a78"), (2.0, -2.6, 0.2, "#7a3f4c")].into_iter().enumerate() {
        let p = [x + dx, z + dz];
        k.put("tente pointue", p, yaw, |b| {
            let q: f64 = 1.15;
            for j in 0..8 {
                let a = |j: usize| (j as f64 / 8.0 * PI * 2.0).sin_cos();
                let ((s0, c0), (s1, c1)) = (a(j), a(j + 1));
                let p = |s: f64, co: f64, k: f64, y: f64| pixel_engine::glam::DVec3::new(s * q * k, y, co * q * k);
                let v = [p(s0, c0, 1.0, 0.0), p(s1, c1, 1.0, 0.0), p(s0, c0, 0.5, 1.25), p(s1, c1, 1.0, 0.0), p(s1, c1, 0.5, 1.25), p(s0, c0, 0.5, 1.25), p(s0, c0, 0.5, 1.25), p(s1, c1, 0.5, 1.25), p(0.0, 0.0, 0.0, 2.4)];
                b.add(&Geo::triangles(&v), "cloth", if j % 2 == 0 { tone } else { "#c9a27a" }, Opts { sharp: true, ..ink(0.8) });
            }
            b.limb("wood", c::WOOD2, [0.0, 2.2, 0.0], [0.06, 2.8, 0.0], [0.05, 0.03], o());
            b.within(at(0.0, 0.0, 0.0, PI / 8.0), |b| {
                b.cuboid("dark", c::DARK, [0.5, 1.0, 0.1], [0.0, 0.45, q * 0.86], Opts { r: [-0.34, 0.0, 0.0], round: 0.45, ..ink(0.5) });
            });
        });
        k.round(p[0], p[1], 1.15);
        k.banner([p[0] + 1.5 - i as f64 * 3.0, p[1] - 0.2], 2.7, ["#33283f", c::RED]);
    }
    k.campfire([x + 0.3, z - 0.3], 1.0);
    // une palissade de pieux, ouverte sur les deux pistes
    for a in 0..26 {
        let t = a as f64 / 26.0 * PI * 2.0;
        let (s, co) = t.sin_cos();
        let q = [x + s * 3.9, z + co * 3.9];
        if road_d(q[0], q[1]) < 0.7 || edge_d(q[0], q[1]) < 0.5 || rock_d(q[0], q[1]) < 0.1 || co > 0.55 {
            continue;
        }
        let h = 1.1 + (a as f64 * 2.7).sin() * 0.18;
        k.put("pieu", q, t, |b| {
            b.limb("wood", if a % 2 == 0 { c::WOOD } else { c::WOOD3 }, [0.0, -0.1, 0.0], [0.0, h, 0.14], [0.13, 0.11], o());
            b.add(&Geo::cone(0.115, 0.32, 8), "wood", c::ROPE, Opts { p: [0.0, h + 0.2, 0.16], ..o() });
        });
        k.round(q[0], q[1], 0.2);
    }
    // la cage
    let p = [x - 2.7, z + 0.9];
    k.put("cage", p, 0.5, |b| {
        for y in [0.08, 1.35] {
            b.cuboid("wood", c::WOOD2, [1.1, 0.12, 1.1], [0.0, y, 0.0], o());
        }
        for i in 0..5 {
            let t = i as f64 / 4.0 - 0.5;
            for s in SIDES {
                b.limb("iron", c::IRON, [t, 0.1, s * 0.5], [t, 1.3, s * 0.5], [0.032; 2], ink(0.6));
                b.limb("iron", c::IRON, [s * 0.5, 0.1, t], [s * 0.5, 1.3, t], [0.032; 2], ink(0.6));
            }
        }
        b.ball("cloth", "#d9b98a", 0.26, [0.0, 0.32, 0.0], size([1.1, 0.8, 1.0]));
    });
    k.bar(p, 0.5, 0.6, 0.6);
    k.chest([x + 1.5, z + 0.7], -0.2);
    k.goods([x + 2.9, z - 0.6], 0.8);
}

/// Un roi oublié, dont le sable a tout pris sauf le visage et la main.
fn colossus(k: &mut Kit) {
    let (stone, pale, dark) = ("#cfa77c", "#e6c599", "#a87a60");
    let p = [COLOSSUS.x - 1.5, COLOSSUS.z - 1.9];
    k.put("colosse", p, 0.62, |b| {
        b.within(at(0.0, -0.35, 0.0, 0.0) * DMat4::from_rotation_z(0.2) * DMat4::from_rotation_x(-0.16), |b| {
            // la coiffe rayée
            for i in 0..8 {
                let y = i as f64 * 0.42;
                let t = i as f64 / 7.0;
                let w = lerp(3.5, 1.9, t.powf(1.6));
                b.cuboid("stone", if i % 2 == 0 { "#3f86a8" } else { c::GOLD2 }, [w, 0.44, lerp(1.7, 1.4, t)], [0.0, y + 0.25, -0.35], Opts { round: 0.3, ..ink(0.8) });
            }
            b.dome("stone", "#3f86a8", 0.98, [0.0, 3.36, -0.32], size([1.0, 0.62, 0.8]));
            // le visage
            b.ball("stone", stone, 1.0, [0.0, 1.95, 0.42], size([0.94, 1.28, 0.8]));
            b.cuboid("stone", c::GOLD2, [1.95, 0.3, 0.5], [0.0, 3.0, 0.72], Opts { round: 0.4, ..o() });
            b.cuboid("stone", pale, [0.3, 0.72, 0.36], [0.0, 1.95, 1.2], Opts { taper: 0.55, round: 0.4, ..o() });
            b.cuboid("stone", dark, [0.62, 0.12, 0.2], [0.0, 1.34, 1.14], Opts { round: 0.5, ..ink(0.4) });
            b.cuboid("stone", pale, [0.54, 0.12, 0.22], [0.0, 1.22, 1.13], Opts { round: 0.5, ..ink(0.5) });
            for s in SIDES {
                b.ball("stone", c::WHITE, 0.2, [s * 0.42, 2.26, 1.04], Opts { s: [1.25, 0.6, 0.5], r: [0.0, s * 0.35, 0.0], ..ink(0.5) });
                b.ball("dark", c::DARK, 0.09, [s * 0.41, 2.26, 1.13], Opts { s: [1.0, 1.1, 0.5], ..ink(0.0) });
                b.tube("dark", c::DARK, &[[s * 0.2, 2.5, 1.12], [s * 0.45, 2.58, 1.04], [s * 0.76, 2.46, 0.84]], [0.045, 0.03], ink(0.0));
                b.tube("dark", c::DARK, &[[s * 0.6, 2.24, 0.99], [s * 0.78, 2.18, 0.85], [s * 0.88, 2.06, 0.7]], [0.035, 0.02], ink(0.0));
                b.ball("stone", stone, 0.24, [s * 0.98, 2.1, 0.3], size([0.5, 1.2, 0.8]));
            }
            // la barbe et le cobra
            b.cyl("stone", "#3f86a8", [0.17, 0.24, 1.0], [0.0, 0.42, 1.02], o());
            b.tube("gold", c::GOLD, &[[0.0, 2.95, 0.98], [0.0, 3.3, 1.2], [0.0, 3.6, 1.0]], [0.1, 0.12], o());
            b.ball("gold", c::GOLD, 0.2, [0.0, 3.6, 1.08], size([1.1, 1.0, 0.6]));
            // une fissure
            b.tube("dark", dark, &[[-0.35, 3.0, 0.98], [-0.5, 2.7, 1.05], [-0.66, 2.62, 0.96]], [0.03, 0.014], ink(0.0));
        });
        for (i, [x, z]) in [[-2.0, 1.2], [1.9, 1.3], [2.4, 0.1], [-2.5, 0.0]].into_iter().enumerate() {
            b.rock("stone", [stone, dark][i % 2], 0.42, [x, 0.1, z], rot([i as f64, 0.4, 0.2]));
        }
    });
    k.bar(p, 0.62, 1.9, 1.5);

    // la main, tendue vers le ciel
    let p = [COLOSSUS.x - 2.9, COLOSSUS.z + 2.4];
    k.put("main", p, 0.9, |b| {
        b.within(at(0.0, -0.1, 0.0, 0.0) * DMat4::from_rotation_z(-0.18), |b| {
            b.cyl("stone", stone, [0.5, 0.42, 0.7], [0.0, 0.2, 0.0], o());
            b.cyl("gold", c::GOLD2, [0.5, 0.5, 0.22], [0.0, 0.42, 0.0], o());
            b.cuboid("stone", stone, [1.05, 0.9, 0.5], [0.0, 1.0, 0.0], Opts { round: 0.45, ..o() });
            for (i, (x, l)) in [(-0.39, 0.55), (-0.13, 0.75), (0.13, 0.7), (0.39, 0.5)].into_iter().enumerate() {
                let q = [x * 1.1, 1.42 + l * 0.62, 0.02];
                b.limb("stone", stone, [x, 1.4, 0.0], q, [0.135, 0.125], o());
                // un doigt manque
                if i != 2 {
                    b.limb("stone", pale, q, [x * 1.2, 1.42 + l * 1.1, 0.24], [0.125, 0.1], o());
                }
            }
            b.limb("stone", stone, [0.45, 0.8, 0.06], [0.86, 1.3, 0.22], [0.16, 0.12], o());
        });
    });
    k.round(p[0], p[1], 0.75);
    k.chest([COLOSSUS.x + 2.3, COLOSSUS.z - 2.4], 0.3);
    for q in [[3.4, -15.0], [-3.6, -21.6]] {
        k.put("obélisque", q, 0.3, |b| obelisk(b, O, 3.2));
        k.round(q[0], q[1], 0.55);
    }
}

// ------------------------------------------------------------------ l'allée, l'arène et la pyramide

fn sphinx(k: &mut Kit, p: [f64; 2]) {
    let (stone, pale) = (c::STONE, c::STONE3);
    k.put("sphinx", p, TO_EYE, |b| {
        b.cuboid("stone", c::STONE2, [1.0, 0.42, 2.0], [0.0, 0.16, 0.0], Opts { round: 0.14, ..o() });
        b.cuboid("stone", stone, [0.66, 0.56, 1.35], [0.0, 0.64, -0.2], Opts { round: 0.5, ..o() });
        for s in SIDES {
            b.cuboid("stone", stone, [0.22, 0.2, 0.75], [s * 0.24, 0.47, 0.58], Opts { round: 0.45, ..o() });
            b.ball("stone", stone, 0.28, [s * 0.32, 0.6, -0.6], size([0.6, 0.9, 1.1]));
        }
        b.ball("stone", stone, 0.34, [0.0, 0.92, 0.3], size([0.95, 1.1, 0.85]));
        // la tête et sa coiffe
        for i in 0..4 {
            let y = 1.0 + i as f64 * 0.14;
            b.cuboid("paint", if i % 2 == 0 { c::BLUE } else { c::GOLD2 }, [0.72 - i as f64 * 0.06, 0.15, 0.36], [0.0, y, 0.24], ink(0.6));
        }
        b.ball("stone", pale, 0.23, [0.0, 1.32, 0.42], size([0.95, 1.1, 0.9]));
        b.cuboid("gold", c::GOLD, [0.5, 0.09, 0.36], [0.0, 1.53, 0.36], ink(0.7));
        for s in SIDES {
            b.ball("dark", c::DARK, 0.03, [s * 0.085, 1.36, 0.62], ink(0.0));
        }
    });
    k.bar(p, TO_EYE, 0.52, 1.0);
}

fn avenue(k: &mut Kit) {
    for d in [-4.6, -6.9, -9.2] {
        for s in SIDES {
            sphinx(k, [d + s * 1.55, d - 0.3 - s * 1.55]);
        }
    }
    // l'escalier, posé sur la rampe
    k.put("escalier", [-10.83, -10.83], 0.0, |b| {
        let base = floor(-10.83, -10.83);
        let n = 13;
        for i in 0..n {
            let s = (i as f64 / (n - 1) as f64 - 0.5) * 6.4;
            let q = s / 2f64.sqrt();
            let y = height(-10.83 + q, -10.83 + q) - base;
            b.within(at(q, y, q, TO_EYE), |b| {
                b.cuboid("stone", if i % 2 == 0 { c::STONE3 } else { c::STONE }, [2.7, 0.5, 0.56], [0.0, -0.17, 0.0], Opts { round: 0.1, ..o() });
                for s in SIDES {
                    b.cuboid("stone", c::STONE2, [0.36, 0.75, 0.57], [s * 1.52, -0.05, 0.0], Opts { round: 0.12, ..o() });
                }
            });
        }
    });
    let q = 1.52 / 2f64.sqrt();
    for i in 0..15 {
        let t = -13.1 + i as f64 * 0.325;
        for s in SIDES {
            k.round(t + s * q, t - s * q, 0.15);
        }
    }
    for s in SIDES {
        k.brazier([-7.9 + s * 1.5, -7.9 - s * 1.5], 1.3, FIRE);
    }
}

/// L'arène dallée, la pyramide derrière, et le portail à son seuil. Renvoie la pointe, qui luit.
fn temple(k: &mut Kit) -> NodeId {
    let Site { x, z, r, .. } = ARENA;
    k.put("arène", [x, z], 0.0, |b| {
        b.cyl("stone", c::STONE2, [r - 0.1, r - 0.2, 0.3], [0.0, -0.09, 0.0], Opts { seg: 64, ..ink(0.8) });
        // des couronnes de dalles
        for (ring, (q, n)) in [(1.45, 9), (2.45, 15), (3.45, 21), (4.45, 27)].into_iter().enumerate() {
            for i in 0..n {
                let a = (i as f64 + ring as f64 * 0.5) / n as f64 * PI * 2.0;
                let (s, co) = a.sin_cos();
                let w = q * PI * 2.0 / n as f64 * 0.93;
                let tone = [c::STONE3, c::STONE, "#e8c998"][(i * 7 + ring * 3) % 3];
                b.cuboid("stone", tone, [w, 0.12, 0.92], [s * q, 0.03, co * q], Opts { r: [0.0, a, 0.0], round: 0.2, ..ink(0.35) });
            }
        }
        // le soleil d'or
        b.cyl("gold", c::GOLD, [0.8, 0.8, 0.1], [0.0, 0.07, 0.0], ink(0.6));
        b.cyl("gold", c::GOLD2, [0.55, 0.55, 0.1], [0.0, 0.085, 0.0], ink(0.0));
        for i in 0..16 {
            let a = i as f64 / 16.0 * PI * 2.0;
            let l = if i % 2 == 0 { 0.95 } else { 0.55 };
            b.cuboid("gold", c::GOLD, [0.1, 0.1, l], [a.sin() * (1.0 + l / 2.0), 0.06, a.cos() * (1.0 + l / 2.0)], Opts { r: [0.0, a, 0.0], ..ink(0.3) });
        }
        b.add(&Geo::torus(4.98, 0.05, 6, 80, PI * 2.0), "gold", c::GOLD2, Opts { p: [0.0, 0.08, 0.0], r: [PI / 2.0, 0.0, 0.0], ..ink(0.0) });
    });
    for i in 0..10 {
        // rien ni devant l'escalier, ni devant la pyramide
        let a = TO_EYE + (i as f64 + 0.5) / 10.0 * PI * 2.0;
        let q = [x + a.sin() * (r - 0.15), z + a.cos() * (r - 0.15)];
        if i == 4 || i == 5 {
            continue;
        }
        let broken = matches!(i, 0 | 2 | 7 | 9);
        k.put("colonne", q, a, |b| column(b, O, if broken { [1.0, 1.0, 1.7][i % 3] } else { 3.1 }, 1.15, broken));
        k.round(q[0], q[1], 0.48);
    }
    for a in [0.95, -0.95, 2.2, -2.2] {
        let a: f64 = TO_EYE + a;
        k.brazier([x + a.sin() * 4.5, z + a.cos() * 4.5], 0.9, FIRE);
    }

    // --- la pyramide
    const TIERS: usize = 9;
    const UP: f64 = 0.66;
    let half = |i: usize| lerp(4.0, 0.62, i as f64 / (TIERS - 1) as f64);
    let node = k.put("pyramide", PYRAMID, TO_EYE, |b| {
        for i in 0..TIERS {
            let h = half(i);
            let y = UP * (i as f64 + 0.5) - 0.1;
            b.cuboid("stone", [c::STONE, c::STONE3, "#d8b07e"][i % 3], [h * 2.0, UP + 0.06, h * 2.0], [0.0, y, 0.0], Opts { round: 0.09, taper: 0.93, ..o() });
            // les joints des blocs, sur les deux faces qui se voient
            let n = (h * 2.0 / 0.95).round() as usize;
            for j in 1..n {
                let t = ((j as f64 + if i % 2 == 0 { 0.0 } else { 0.35 }) / n as f64 - 0.5) * h * 2.0;
                if t.abs() > h - 0.2 {
                    continue;
                }
                for a in [0.0, PI / 2.0, -PI / 2.0, PI] {
                    b.within(at(0.0, y, 0.0, a), |b| {
                        let r = [-0.035 * h / UP * 2.0, 0.0, 0.0];
                        b.cuboid("stone", "#a97f62", [0.035, UP * 0.8, 0.02], [t, 0.0, h * 0.965 + 0.005], Opts { r, ..ink(0.0) });
                    });
                }
            }
        }
        // l'entrée : pylônes, linteau et disque ailé
        let z = 4.0;
        for s in SIDES {
            b.cuboid("stone", c::STONE3, [0.85, 2.7, 1.15], [s * 1.2, 1.25, z + 0.2], Opts { taper: 0.84, round: 0.1, ..o() });
            b.cuboid("stone", c::STONE2, [0.9, 0.2, 1.15], [s * 1.12, 2.66, z + 0.2], o());
            for i in 0..3 {
                b.cuboid("paint", [c::RED, c::BLUE, c::GOLD2][i], [0.42, 0.3, 0.05], [s * 1.18, 0.7 + i as f64 * 0.52, z + 0.75 - i as f64 * 0.035], ink(0.4));
            }
        }
        b.cuboid("stone", c::STONE, [2.2, 0.5, 1.1], [0.0, 2.45, z + 0.15], o());
        b.cuboid("dark", c::DARK, [1.7, 2.3, 0.2], [0.0, 1.15, z + 0.02], ink(0.0));
        b.ball("gold", c::GOLD, 0.24, [0.0, 2.48, z + 0.72], size([1.0, 1.0, 0.5]));
        for s in SIDES {
            for i in 0..3 {
                let q = i as f64;
                b.ball("gold", [c::GOLD, c::TEAL, c::RED][i], 0.3, [s * (0.42 + q * 0.2), 2.5 - q * 0.02, z + 0.71], Opts { s: [0.9, 0.34, 0.2], r: [0.0, 0.0, s * 0.12], ..ink(0.4) });
            }
        }
        b.halo(c::GOLD, 3.0, [0.0, 1.2, z + 0.5]);
    });
    let mut m = Material::new("desert/portal", include_str!("shaders/portal.wgsl"));
    for (i, k) in ["#d8791e", "#ffb93c", "#fff0b0"].into_iter().enumerate() {
        let [r, g, b] = Color::from(k).f32();
        m = m.param(i, [r, g, b, 0.0]);
    }
    let veil = k.group(node, "voile", O);
    let mut g = Geo::plane(1.5, 2.15, 1, 1);
    g.translate(0.0, 1.1, 4.16);
    g.transform(&DMat4::from_rotation_y(TO_EYE));
    k.scene.mesh(veil, surface(&g, m, false));
    let [px, pz] = PYRAMID;
    k.bar(PYRAMID, TO_EYE, 4.0, 4.0);
    for s in SIDES {
        k.round(px + (4.2 + s * 1.2) / 2f64.sqrt(), pz + (4.2 - s * 1.2) / 2f64.sqrt(), 0.62);
    }
    k.lamp(c::GOLD, 1.0, 5.0, [px + 3.8, 1.4, pz + 3.8]);
    let cap = k.part(node, "pointe", [0.0, UP * TIERS as f64 - 0.05, 0.0], |b| {
        b.m = facing(TO_EYE);
        pyramidion(b, 0.62, 1.05, c::GOLD);
        b.halo(c::GOLD, 3.2, [0.0, 0.5, 0.0]);
    });
    for q in [[-14.0, -24.6], [-24.6, -14.0]] {
        k.put("obélisque", q, 0.15, |b| obelisk(b, O, 4.2));
        k.round(q[0], q[1], 0.6);
    }
    cap
}
