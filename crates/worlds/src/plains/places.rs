//! Les lieux de la zone, dans l'ordre où l'on y passe.

use super::kit::*;
use super::layout::*;
use super::truth::{self, hints, light};
use crate::garden::{house, textures::sprite as G};
use pixel_engine::color::glow_color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::builder::{crystals, o, rot, seg, Builder, Opts};
use pixel_engine::pixel::foliage::{Leaves, Sprite, Sprites};
use pixel_engine::pixel::liquid::surface;
use pixel_engine::scene::{Material, NodeId};

const FIRE: [&str; 3] = ["#ff6a26", "#ffa63c", "#fff0a8"];
const COLD: [&str; 3] = ["#7a3fd0", "#b06bff", "#f0d4ff"];
const TO_EYE: f64 = PI / 4.0;
/// Dans la version claire, celle des pierres levées qui n'en est pas une.
const HINT_STONE: usize = 6;

/// Pièces que la vie du monde anime.
pub struct Moving {
    pub sails: NodeId,
    pub altar: NodeId,
    pub portal: NodeId,
}

pub fn build(k: &mut Kit, leaves: &mut Leaves, garden: &mut Sprites) -> Moving {
    camp(k, leaves, garden);
    river(k);
    crossroads(k);
    let sails = farm(k);
    let altar = circle(k);
    graves(k);
    ruins(k);
    goblins(k);
    wreck(k);
    tower(k);
    bones(k);
    dungeon(k);
    let portal = arena(k);
    Moving { sails, altar, portal }
}

// ------------------------------------------------------------------ campement

fn camp(k: &mut Kit, leaves: &mut Leaves, garden: &mut Sprites) {
    let [hx, hz] = HOUSE;
    let hy = height(hx, hz);
    let g = if k.dead() {
        let g = truth::cottage().build(k.look, k.scene, k.root, "chaumière");
        k.scene.at(g, hx, hy, hz);
        g
    } else {
        house::build(k.look, k.scene, k.root, leaves, garden, [hx, hy, hz])
    };
    if k.hints() {
        let mut b = Builder::new();
        hints::tile(&mut b);
        k.part(g, "tuile", [0.0; 3], b);
    }
    k.grown.push((g, 1.15));
    k.square(hx, hz, 2.12, 1.66);
    k.square(hx - 0.78, hz + 2.0, 0.7, 0.45);
    k.lamp("#ffb45a", 5.0, 4.5, [hx - 0.05, 1.35, hz + 2.0]);
    k.plumes.push(super::air::Plume([hx + 1.05, hy + 5.3, hz - 0.72], 1.0, ["#a69aa8", "#eadfe0"]));

    // la place : le feu et ses bancs
    let (fx, fz) = (17.9, 16.7);
    k.campfire([fx, fz], 1.15);
    for (a, len) in [(2.5, 1.3), (4.3, 1.1), (0.5, 1.2)] {
        let (s, c) = f64::sin_cos(a);
        let (x, z) = (fx + c * 1.5, fz + s * 1.5);
        let mut b = Builder::new();
        b.m = spin(0.0, 0.0, 0.0, -a);
        if k.dead() {
            truth::bench(&mut b, len);
        } else {
            b.cyl("bark", "#8a5f49", [0.2, 0.19, len], [0.0, 0.17, 0.0], lying(8));
            b.cyl("flat", "#e2b983", [0.15, 0.15, len + 0.02], [0.0, 0.17, 0.0], lying(8));
        }
        k.put("banc", [x, z], b);
        k.round(x, z, 0.5);
    }
    stall(k, [16.9, 12.3]);
    forge(k, [23.9, 13.4]);
    well(k, [14.2, 21.3]);
    tent(k, [19.5, 12.0], ["#d9c7a4", "#c65a46"], 1.0);
    board(k, [15.7, 17.3]);
    k.crates([19.0, 13.9]);
    k.crates([15.4, 11.9]);
    k.waypoint(WAYPOINTS[0]);

    // l'entrée : une arche, deux lanternes et une clôture basse de part et d'autre
    let (ax, az) = (25.6, 22.2);
    let yaw = 1.33;
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, yaw);
    for s in SIDES {
        b.cuboid("stone", STONE[1], [0.5, 0.4, 0.5], [s * 1.35, 0.14, 0.0], o());
        b.cuboid("wood", WOOD, [0.24, 2.9, 0.24], [s * 1.35, 1.5, 0.0], upright());
        b.limb("wood", WOOD_D, [s * 1.35, 2.0, 0.0], [s * 0.75, 2.62, 0.0], [0.06, 0.06], seg(4));
        light(&mut b, k.dead(), [s * 0.95, 2.18, 0.0], 0.0, 1.2);
        b.cuboid("tile", "#b8503f", [1.9, 0.09, 0.62], [s * 0.86, 3.16, 0.0], rot([0.0, 0.0, -s * 0.26]));
        b.cuboid("tile", "#93393c", [1.9, 0.09, 0.8], [s * 0.88, 3.08, 0.0], rot([0.0, 0.0, -s * 0.26]));
        k.round(ax + yaw.cos() * 1.35 * s, az - yaw.sin() * 1.35 * s, 0.24);
    }
    b.cuboid("wood", WOOD_L, [3.2, 0.2, 0.2], [0.0, 2.72, 0.0], o());
    b.cuboid("wood", "#d9a56c", [1.3, 0.46, 0.09], [0.0, 2.3, 0.05], o());
    if k.dead() {
        truth::arch(&mut b);
    } else {
        b.cuboid("flat", WOOD_D, [0.9, 0.07, 0.03], [0.0, 2.38, 0.1], o());
        b.cuboid("flat", WOOD_D, [0.62, 0.07, 0.03], [0.0, 2.22, 0.1], o());
    }
    k.put("arche", [ax, az], b);
    k.lamp("#ffb45a", 4.4, 4.4, [ax, 2.0, az]);
    let c = [WOOD, WOOD_L];
    k.fence(&[[25.3, 20.6], [25.6, 17.6], [25.9, 15.4]], c);
    k.fence(&[[25.3, 23.8], [23.4, 24.3], [20.0, 23.4], [16.9, 23.2], [13.2, 22.8]], c);
    k.fence(&[[10.7, 17.3], [10.4, 14.6], [10.8, 11.6], [13.0, 11.1]], c);
    k.lantern([20.6, 22.2], 2.6);
    k.lantern([11.9, 19.6], 2.7);
    k.lantern([22.4, 11.0], 4.6);
    k.banner([14.6, 17.8], 2.7, ["#4f8f8c", "#ffcf5a"]);

    // massifs devant la maison
    let mut r = Rng::new(3);
    for i in 0..46 {
        let x = hx - 0.05 + (i % 23) as f64 * 0.095;
        let z = hz + 1.75 + (i / 23) as f64 * 0.22;
        let id = [G::tulip, G::daisy, G::lavender, G::buttercup][r.index(4)];
        garden.add([x, height(x, z) - 0.02, z], id, 0.4 + r.next() * 0.16, Sprite::default());
    }
}

/// Étal du marchand, sous une toile rayée.
fn stall(k: &mut Kit, at: [f64; 2]) {
    let mut b = Builder::new();
    for x in SIDES {
        b.cuboid("wood", WOOD, [0.11, 2.1, 0.11], [x * 1.12, 1.0, -0.6], upright());
        b.cuboid("wood", WOOD, [0.11, 1.7, 0.11], [x * 1.12, 0.8, 0.62], upright());
    }
    b.cuboid("wood", WOOD_L, [2.2, 0.1, 0.62], [0.0, 0.76, 0.4], o());
    b.cuboid("wood", "#a86f48", [2.1, 0.62, 0.5], [0.0, 0.4, 0.38], upright());
    for i in 0..8 {
        let c = if i % 2 == 0 { "#d8584a" } else { "#fff0da" };
        let x = (i as f64 - 3.5) * 0.33;
        b.cuboid("flat", c, [0.33, 0.06, 1.72], [x, 1.98, 0.08], rot([0.27, 0.0, 0.0]));
        b.cuboid("flat", c, [0.33, 0.22, 0.05], [x, 1.64, 0.92], o());
    }
    // marchandises : fruits, fioles, lingots
    let dead = k.dead();
    for i in 0..if dead { 0 } else { 15 } {
        let (u, v) = ((i % 5) as f64, (i / 5) as f64);
        if i == 9 && k.hints() {
            hints::fruit(&mut b, [-0.86 + v * 0.36, 0.88, 0.26 + u * 0.07]);
            continue;
        }
        b.ball("flat", ["#e8553f", "#f2b53c", "#8cc250"][i / 5], 0.085, [-0.86 + v * 0.36 + (u % 2.0) * 0.14, 0.88, 0.26 + u * 0.07], o());
    }
    for (i, c) in ["#e0405a", "#4f9ff0", "#8ff07a", "#c77bff"].into_iter().enumerate().filter(|_| !dead) {
        let x = 0.28 + i as f64 * 0.2;
        b.cyl("glow", glow_color(c, 1.2), [0.075, 0.075, 0.13], [x, 0.88, 0.46], seg(7));
        b.cyl("flat", "#f6e6c8", [0.03, 0.03, 0.09], [x, 0.98, 0.46], seg(5));
    }
    if dead {
        truth::stall(&mut b);
    }
    light(&mut b, dead, [0.0, 1.5, 0.45], 0.4, 1.0);
    k.put("étal", at, b);
    k.lamp("#ffb45a", 3.4, 3.4, [at[0], 1.4, at[1] + 0.7]);
    k.square(at[0], at[1] + 0.35, 1.2, 0.42);
}

/// Forge en plein air : four, enclume et râtelier.
fn forge(k: &mut Kit, [x, z]: [f64; 2]) {
    let mut b = Builder::new();
    b.cuboid("stone", STONE[1], [1.3, 0.85, 1.0], [0.0, 0.4, 0.0], o());
    b.cuboid("stone", STONE[0], [1.1, 0.7, 0.8], [0.0, 1.1, -0.08], o());
    b.cuboid("stone", STONE[2], [0.55, 1.5, 0.5], [0.0, 2.0, -0.16], o());
    b.cuboid("stone", STONE[1], [0.7, 0.14, 0.65], [0.0, 2.75, -0.16], o());
    b.cuboid("glow", glow_color("#ff8a2e", 2.2), [0.62, 0.42, 0.1], [0.0, 0.98, 0.31], o());
    b.cuboid("glow", glow_color("#fff0a8", 2.4), [0.4, 0.16, 0.11], [0.0, 0.86, 0.32], o());
    // enclume
    b.cyl("bark", WOOD, [0.24, 0.24, 0.4], [-0.15, 0.2, 1.15], seg(9));
    b.cuboid("flat", "#5a5468", [0.26, 0.12, 0.2], [-0.15, 0.46, 1.15], o());
    b.cuboid("flat", "#7d7890", [0.56, 0.14, 0.24], [-0.1, 0.58, 1.15], o());
    b.cuboid("glow", glow_color("#ff9d45", 1.8), [0.3, 0.04, 0.05], [-0.05, 0.67, 1.15], rot([0.0, 0.3, 0.0]));
    // épées au râtelier
    if k.dead() {
        truth::forge(&mut b);
    }
    for i in 0..if k.dead() { 0 } else { 3 } {
        let z = -0.2 + i as f64 * 0.3;
        b.cuboid("flat", "#dfe4f2", [0.05, 0.78, 0.09], [1.02, 0.62, z], rot([0.0, 0.0, 0.2]));
        b.cuboid("flat", GOLD, [0.06, 0.05, 0.24], [0.94, 1.0, z], o());
    }
    b.cuboid("wood", WOOD, [0.12, 0.1, 1.1], [1.02, 0.8, 0.1], o());
    k.put("forge", [x, z], b);
    k.lamp("#ff8a3c", 7.0, 4.2, [x, 1.0, z + 0.9]);
    k.glint(6, "#ffc86a", [x, 1.2, z + 0.7], [0.4, 0.5, 0.3]);
    k.plumes.push(super::air::Plume([x, height(x, z) + 2.8, z - 0.16], 0.8, ["#6f6676", "#cfc3cc"]));
    k.square(x + 0.1, z, 0.95, 0.55);
    k.round(x - 0.15, z + 1.15, 0.3);
}

fn well(k: &mut Kit, [x, z]: [f64; 2]) {
    let mut b = Builder::new();
    for y in 0..3 {
        for i in 0..11 {
            let a = (i as f64 + y as f64 * 0.5) / 11.0 * PI * 2.0;
            b.cuboid("stone", STONE[(i + y) % 4], [0.36, 0.22, 0.2], [a.cos() * 0.6, 0.1 + y as f64 * 0.21, a.sin() * 0.6], rot([0.0, PI / 2.0 - a, 0.0]));
        }
    }
    b.cyl("flat", "#2f9ab4", [0.5, 0.5, 0.04], [0.0, 0.42, 0.0], seg(12));
    for s in SIDES {
        b.cuboid("wood", WOOD, [0.12, 1.5, 0.12], [s * 0.66, 1.2, 0.0], upright());
        for i in 0..4 {
            b.cuboid("tile", ["#b8503f", "#c66249"][i % 2], [0.42, 0.07, 0.62], [-0.63 + i as f64 * 0.42, 2.0, s * 0.27], rot([s * 0.66, 0.0, 0.0]));
        }
    }
    b.cyl("wood", WOOD_L, [0.07, 0.07, 1.3], [0.0, 1.55, 0.0], Opts { r: [0.0, 0.0, PI / 2.0], ..seg(7) });
    b.cuboid("flat", "#e8d3a8", [0.03, 0.5, 0.03], [0.05, 1.3, 0.0], o());
    b.cyl("wood", "#a86f48", [0.11, 0.14, 0.2], [0.05, 0.98, 0.0], seg(8));
    if k.dead() {
        truth::well(&mut b);
    } else if k.hints() {
        hints::fingers(&mut b);
    }
    k.put("puits", [x, z], b);
    k.round(x, z, 0.72);
}

/// Tente à deux pans, ouverte vers nous.
fn tent(k: &mut Kit, [x, z]: [f64; 2], c: [&'static str; 2], s: f64) {
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, 0.35);
    let (w, h, d) = (0.95 * s, 1.55 * s, 2.0 * s);
    let len = w.hypot(h) * 1.06;
    let ang = h.atan2(w);
    for side in SIDES {
        for i in 0..5 {
            let zz = (i as f64 - 2.0) * d / 5.0;
            b.cuboid("flat", if i % 2 == 0 { c[0] } else { c[1] }, [len, 0.05, d / 5.0], [side * w / 2.0, h / 2.0, zz], rot([0.0, 0.0, -side * ang]));
        }
    }
    b.add(&Geo::triangles(&[DVec3::new(-w * 0.9, 0.0, 0.0), DVec3::new(w * 0.9, 0.0, 0.0), DVec3::new(0.0, h * 0.94, 0.0)]), "flat", "#5a3f4a", Opts { p: [0.0, 0.0, d * 0.36], ..o() });
    for zz in SIDES {
        b.cuboid("wood", WOOD, [0.09, h + 0.25, 0.09], [0.0, h / 2.0 + 0.1, zz * d * 0.48], upright());
    }
    if k.dead() {
        truth::tent(&mut b, w, h, d);
    }
    k.put("tente", [x, z], b);
    k.round(x, z, 0.95 * s);
}

/// Panneau de quêtes.
fn board(k: &mut Kit, [x, z]: [f64; 2]) {
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, 0.5);
    for s in SIDES {
        b.cuboid("wood", WOOD, [0.12, 1.6, 0.12], [s * 0.66, 0.78, 0.0], upright());
        b.cuboid("tile", "#b8503f", [0.86, 0.07, 0.36], [s * 0.38, 1.72, 0.0], rot([0.0, 0.0, -s * 0.35]));
    }
    b.cuboid("wood", WOOD_L, [1.3, 0.8, 0.07], [0.0, 1.05, 0.0], o());
    for (i, [px, py]) in [[-0.4, 1.18], [-0.05, 1.0], [0.38, 1.16], [0.3, 0.82], [-0.36, 0.82]].into_iter().enumerate() {
        if k.dead() {
            continue;
        }
        b.cuboid("flat", ["#fff3dc", "#f6e6c8"][i % 2], [0.26, 0.28, 0.03], [px, py, 0.05], rot([0.0, 0.0, (i as f64 * 1.7).sin() * 0.14]));
        b.cuboid("flat", "#c65a46", [0.05, 0.05, 0.03], [px, py + 0.1, 0.07], o());
    }
    if k.dead() {
        truth::board(&mut b);
    }
    // le point d'exclamation que tout aventurier connaît
    b.cuboid("glow", glow_color("#ffd45a", 2.0), [0.12, 0.34, 0.12], [0.0, 2.38, 0.0], o());
    b.cuboid("glow", glow_color("#ffd45a", 2.0), [0.12, 0.12, 0.12], [0.0, 2.08, 0.0], o());
    k.put("panneau", [x, z], b);
    k.round(x, z, 0.5);
}

// ------------------------------------------------------------------ passages

/// Planches le long d'un passage ; renvoie son repère : avancée, travers, hauteur.
fn planks(b: &mut Builder, d: &Deck, mid: [f64; 2], base: f64, tones: [&'static str; 3]) -> impl Fn(f64, f64, f64) -> [f64; 3] {
    let (dx, dz) = (d.to[0] - d.from[0], d.to[1] - d.from[1]);
    let len = dx.hypot(dz);
    let (ux, uz) = (dx / len, dz / len);
    let (from, y, arch) = (d.from, d.y, d.arch);
    let p = move |t: f64, side: f64, up: f64| {
        let h = y + arch * (1.0 - (t * 2.0 - 1.0).powi(2));
        [from[0] + dx * t - uz * side - mid[0], h + up - base, from[1] + dz * t + ux * side - mid[1]]
    };
    let n = (len / 0.27).round() as usize;
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let rise = -4.0 * arch * (t * 2.0 - 1.0) / len;
        let mut at = p(t, 0.0, -0.05);
        at[1] += (i as f64 * 2.3).sin() * 0.012;
        b.m = DMat4::from_translation(at.into()) * DMat4::from_rotation_y(ux.atan2(uz)) * DMat4::from_rotation_x(-rise.atan());
        b.cuboid("wood", tones[(i * 7) % 3], [d.half * 2.0 + (i as f64 * 5.1).sin() * 0.06, 0.09, 0.25], [0.0; 3], o());
    }
    b.m = DMat4::IDENTITY;
    p
}

fn river(k: &mut Kit) {
    // --- le pont
    let mid = [(BRIDGE.from[0] + BRIDGE.to[0]) / 2.0, (BRIDGE.from[1] + BRIDGE.to[1]) / 2.0];
    let base = super::walk::floor(mid[0], mid[1]);
    let mut b = Builder::new();
    let p = planks(&mut b, &BRIDGE, mid, base, [WOOD_L, "#c69063", "#a97450"]);
    let side = BRIDGE.half - 0.04;
    for s in SIDES {
        for i in 0..=5 {
            let t = i as f64 / 5.0;
            if k.dead() {
                truth::bone(&mut b, p(t, s * side, -0.12), p(t, s * side, 0.82), 0.1);
                if (1..5).contains(&i) {
                    skull(&mut b, p(t, s * side, 1.0), if s > 0.0 { 1.2 } else { 0.4 }, 1.1);
                }
            } else {
                b.cuboid("wood", WOOD, [0.15, 1.0, 0.15], p(t, s * side, 0.34), upright());
                b.cuboid("wood", WOOD_L, [0.21, 0.08, 0.21], p(t, s * side, 0.86), o());
            }
            if i < 5 {
                let u = t + 0.2;
                if k.dead() {
                    truth::bone(&mut b, p(t + 0.02, s * side, 0.68), p(u - 0.02, s * side, 0.68), 0.075);
                    // les côtes de ce que l'on enjambe
                    truth::rib(&mut b, p(t + 0.1, s * side, 0.0), p(t + 0.1, s * (side + 0.75), -0.4), p(t + 0.1, s * 0.45, -1.2), 0.09);
                }
                b.limb("wood", WOOD_L, p(t, s * side, 0.72), p(u, s * side, 0.72), [0.06, 0.06], seg(5));
                b.limb("wood", WOOD, p(t, s * side, 0.1), p(u, s * side, 0.66), [0.04, 0.04], seg(4));
                b.limb("wood", WOOD_D, p(t, s * side * 0.9, -0.2), p(u, s * side * 0.9, -0.2), [0.1, 0.1], seg(5));
            }
        }
        // piles dans l'eau
        for t in [0.3, 0.7] {
            b.cyl("stone", STONE[1], [0.24, 0.2, 1.2], p(t, s * 0.6, -0.8), seg(7));
        }
        light(&mut b, k.dead(), p(0.0, s * side, 1.06), TO_EYE, 1.15);
        light(&mut b, k.dead(), p(1.0, s * side, 1.06), TO_EYE, 1.15);
    }
    k.put("pont", mid, b);
    for (t, z) in [(BRIDGE.from, 0.0), (BRIDGE.to, 0.0)] {
        k.lamp("#ffb45a", 4.0, 4.0, [t[0], 1.1, t[1] + z]);
    }

    // --- le ponton du lac et le coffre de l'île
    let mid = [(PIER.from[0] + PIER.to[0]) / 2.0, (PIER.from[1] + PIER.to[1]) / 2.0];
    let base = super::walk::floor(mid[0], mid[1]);
    let mut b = Builder::new();
    let p = planks(&mut b, &PIER, mid, base, ["#b0845e", "#a27550", "#bd926a"]);
    for i in 0..=4 {
        for s in SIDES {
            if k.dead() {
                truth::bone(&mut b, p(i as f64 / 4.0, s * 0.48, -0.85), p(i as f64 / 4.0, s * 0.48, 0.34), 0.09);
                continue;
            }
            b.cyl("wood", WOOD_D, [0.09, 0.08, 1.2], p(i as f64 / 4.0, s * 0.48, -0.25), Opts { turn: true, ..seg(6) });
        }
    }
    light(&mut b, k.dead(), p(0.0, 0.48, 0.5), TO_EYE, 1.1);
    k.put("ponton", mid, b);
    k.lamp("#ffb45a", 3.2, 3.6, [PIER.from[0], 0.7, PIER.from[1]]);
    boat(k, [-15.4, 13.0]);
    k.chest([-21.0, 15.7], TO_EYE);
    if k.dead() {
        // la rivière et le lac n'ont pas rendu tout le monde
        for (i, [x, z]) in [[-17.2, 12.2], [-19.0, 12.9], [-14.2, 15.4], [-2.6, 7.9], [3.6, 3.6], [8.6, 1.9], [12.8, 0.6]].into_iter().enumerate() {
            if water_d(x, z) > -0.25 {
                continue;
            }
            let mut b = Builder::new();
            truth::drowned(&mut b, [0.0; 3], TO_EYE + (i as f64 * 1.9).sin(), i);
            let node = b.build(k.look, k.scene, k.root, "noyé");
            k.scene.at(node, x, WATER_Y + 0.12, z);
            k.grown.push((node, 2.8));
        }
    }
}

fn boat(k: &mut Kit, [x, z]: [f64; 2]) {
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, 0.5);
    for i in 0..7 {
        let t = i as f64 / 6.0 * 2.0 - 1.0;
        let w = 0.42 * (1.0 - t * t * 0.75).sqrt();
        b.cuboid("wood", WOOD, [w * 1.7, 0.06, 0.27], [0.0, -0.02, t * 0.75], o());
        for s in SIDES {
            b.cuboid("wood", if i % 2 == 0 { WOOD_L } else { "#c69063" }, [0.07, 0.28, 0.28], [s * w, 0.12, t * 0.76], rot([0.0, -s * t * 0.45, s * -0.25]));
        }
    }
    b.cuboid("wood", "#c69063", [0.74, 0.05, 0.2], [0.0, 0.16, 0.1], o());
    b.limb("wood", WOOD_L, [-0.75, 0.3, 0.25], [0.8, 0.22, -0.1], [0.03, 0.03], seg(4));
    if k.dead() {
        truth::boat(&mut b);
    }
    let node = b.build(k.look, k.scene, k.root, "barque");
    k.scene.at(node, x, WATER_Y + 0.05, z);
    k.grown.push((node, 2.8));
}

// ------------------------------------------------------------------ carrefour et ferme

fn crossroads(k: &mut Kit) {
    k.waypoint(WAYPOINTS[1]);
    let mut b = Builder::new();
    b.cuboid("wood", WOOD, [0.15, 2.3, 0.15], [0.0, 1.1, 0.0], upright());
    b.ball("flat", GOLD, 0.1, [0.0, 2.3, 0.0], o());
    for (i, (y, yaw, c)) in [(1.95, 0.8, "#d9a56c"), (1.62, -0.6, "#c98f5a"), (1.3, 2.4, "#d9a56c"), (0.98, 0.1, "#c98f5a")].into_iter().enumerate() {
        b.m = spin(0.0, y, 0.0, yaw);
        if k.dead() {
            truth::pointer(&mut b, i);
            continue;
        }
        b.cuboid("wood", c, [0.86, 0.22, 0.07], [0.42, 0.0, 0.08], o());
        b.cuboid("wood", c, [0.17, 0.17, 0.07], [0.86, 0.0, 0.08], rot([0.0, 0.0, PI / 4.0]));
        b.cuboid("flat", WOOD_D, [0.5 - i as f64 * 0.05, 0.05, 0.02], [0.42, 0.0, 0.125], o());
    }
    b.m = DMat4::IDENTITY;
    if k.dead() {
        super::kit::crow(&mut b, [0.0, 2.38, 0.0], 0.9);
        skull(&mut b, [0.42, 0.24, 0.4], 0.8, 1.2);
    }
    for i in 0..5 {
        let a = i as f64 * 1.3;
        let turn = k.r.turn3();
        b.rock("stone", STONE[i % 4], 0.2, [a.cos() * 0.22, 0.04, a.sin() * 0.22], rot(turn));
    }
    k.put("poteau", [1.7, -1.5], b);
    k.round(1.7, -1.5, 0.3);
    k.lantern([2.4, 1.3], 4.2);
    k.lantern([-2.1, -3.8], 1.2);
}

fn farm(k: &mut Kit) -> NodeId {
    // --- le moulin : un fût de plâtre sur un pied de pierre, un toit de tuiles
    let (x, z) = (-13.0, -1.5);
    let mut b = Builder::new();
    let n = 10;
    for row in 0..5 {
        for i in 0..n {
            let a = (i as f64 + (row % 2) as f64 * 0.5) / n as f64 * PI * 2.0;
            let rad = 1.5 - row as f64 * 0.05;
            b.cuboid("stone", STONE[(i * 3 + row) % 4], [1.0, 0.27, 0.34], [a.sin() * (rad - 0.12), 0.1 + row as f64 * 0.26, a.cos() * (rad - 0.12)], rot([0.0, a, 0.0]));
        }
    }
    b.cyl("plaster", "#f6e6c8", [1.24, 0.92, 3.0], [0.0, 2.7, 0.0], seg(n));
    for y in [1.45, 2.9, 4.15] {
        let rad = lerp(1.27, 0.95, (y - 1.2) / 3.0);
        b.cyl("wood", WOOD_D, [rad, rad, 0.13], [0.0, y, 0.0], seg(n));
    }
    for i in 0..n {
        let a = (i as f64 + 0.5) / n as f64 * PI * 2.0;
        let (s, c) = a.sin_cos();
        b.limb("wood", WOOD_D, [s * 1.25, 1.2, c * 1.25], [s * 0.94, 4.2, c * 0.94], [0.06, 0.05], seg(4));
    }
    for row in 0..6 {
        let t = row as f64 / 6.0;
        let (y, rad) = (4.3 + t * 1.5, lerp(1.22, 0.16, t));
        let m = (12.0 - row as f64 * 1.4) as usize;
        for i in 0..m {
            let a = (i as f64 + (row % 2) as f64 * 0.5) / m as f64 * PI * 2.0;
            let c = ["#b8503f", "#c66249", "#a6453e", "#d07a56"][k.r.index(4)];
            if k.dead() && (row * 5 + i * 7) % 6 == 0 {
                continue;
            }
            b.cuboid("tile", c, [rad * 2.0 * PI / m as f64 * 1.04, 0.08, 0.44], [a.sin() * rad, y, a.cos() * rad], Opts { q: Some(pixel_engine::glam::DQuat::from_rotation_y(a) * pixel_engine::glam::DQuat::from_rotation_x(0.92)), ..o() });
        }
    }
    if k.dead() {
        // des tuiles sont tombées : on voit le noir du grenier
        b.add(&Geo::cone(1.16, 1.9, 12), "flat", "#1d1428", Opts { p: [0.0, 5.0, 0.0], ..o() });
    }
    b.add(&Geo::cone(0.22, 0.4, 7), "flat", GOLD, Opts { p: [0.0, 5.95, 0.0], ..o() });
    // porte et fenêtres, vers la cour
    for (a, y, w, h) in [(0.25f64, 2.2, 0.42, 0.5), (1.3, 3.3, 0.36, 0.42), (1.45, 2.1, 0.42, 0.5)] {
        let rad = lerp(1.27, 0.95, (y - 1.2) / 3.0);
        b.m = spin(a.sin() * rad, y, a.cos() * rad, a);
        b.cuboid("wood", "#fff3dc", [w + 0.14, h + 0.14, 0.12], [0.0; 3], o());
        b.cuboid("glow", glow_color("#ffc766", 1.55), [w, h, 0.06], [0.0, 0.0, 0.05], o());
        b.cuboid("wood", "#fff3dc", [0.05, h, 0.08], [0.0, 0.0, 0.06], o());
    }
    b.m = spin(0.62f64.sin() * 1.42, 0.0, 0.62f64.cos() * 1.42, 0.62);
    b.cuboid("stone", STONE[2], [0.98, 1.5, 0.22], [0.0, 0.7, 0.0], o());
    b.cuboid("wood", "#3f8178", [0.7, 1.28, 0.2], [0.0, 0.62, 0.05], upright());
    b.cuboid("flat", GOLD, [0.08, 0.08, 0.06], [0.22, 0.6, 0.17], o());
    b.cuboid("stone", STONE[0], [1.1, 0.14, 0.4], [0.0, 0.03, 0.3], o());
    b.m = DMat4::IDENTITY;
    if k.dead() {
        truth::mill(&mut b);
    }
    let mill = k.put("moulin", [x, z], b);
    k.round(x, z, 1.55);

    // les ailes tournent face au regard
    let hub = k.scene.group(mill, "moyeu");
    let (s, c) = 0.88f64.sin_cos();
    k.scene.at(hub, s * 1.3, 4.05, c * 1.3).turn(hub, 0.0, 0.88, 0.0);
    let mut b = Builder::new();
    b.cyl("wood", WOOD_D, [0.12, 0.12, 0.8], [0.0, 0.0, -0.3], lying(8));
    b.cyl("flat", GOLD, [0.17, 0.12, 0.16], [0.0, 0.0, 0.12], lying(8));
    for i in 0..4 {
        b.m = DMat4::from_rotation_z(i as f64 * PI / 2.0);
        if k.dead() {
            truth::sail(&mut b, i);
            continue;
        }
        b.cuboid("wood", WOOD, [0.1, 2.75, 0.09], [0.0, 1.42, 0.0], upright());
        for j in 0..5 {
            let y = 0.72 + j as f64 * 0.46;
            b.cuboid("flat", if j % 2 == 0 { "#fff3dc" } else { "#f3dfc0" }, [0.6, 0.44, 0.035], [0.36, y, -0.02], o());
            b.cuboid("wood", WOOD_L, [0.7, 0.05, 0.07], [0.33, y - 0.23, 0.01], o());
        }
        b.cuboid("wood", WOOD_L, [0.06, 2.35, 0.07], [0.67, 1.62, 0.01], upright());
    }
    let sails = k.part(hub, "ailes", [0.0; 3], b);

    // --- la cour : charrette, meules, sacs
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, 1.1);
    b.cuboid("wood", WOOD_L, [0.9, 0.1, 1.5], [0.0, 0.52, 0.0], o());
    for s in SIDES {
        b.cuboid("wood", WOOD, [0.07, 0.3, 1.5], [s * 0.45, 0.7, 0.0], o());
        b.add(&Geo::torus(0.36, 0.055, 5, 12, PI * 2.0), "wood", WOOD_D, Opts { p: [s * 0.58, 0.38, -0.2], ..rot([0.0, PI / 2.0, 0.0]) });
        for i in 0..3 {
            b.cuboid("wood", WOOD, [0.05, 0.7, 0.05], [s * 0.58, 0.38, -0.2], rot([i as f64 * PI / 3.0, 0.0, 0.0]));
        }
        b.limb("wood", WOOD, [s * 0.35, 0.5, 0.7], [s * 0.26, 0.12, 1.65], [0.04, 0.035], seg(4));
    }
    if k.dead() {
        truth::cart(&mut b);
        let mut b = Builder::new();
        b.m = spin(0.0, 0.0, 0.0, -0.35);
        truth::grist(&mut b);
        // sans prise au sol : on marche dessus sans s'arrêter, comme dans les autres versions
        k.put("mouture", [-14.0, 1.35], b);
    } else {
        b.ball("flat", "#e0b040", 0.62, [0.0, 0.75, -0.02], sized([0.66, 0.6, 1.1]));
    }
    k.put("charrette", [-9.4, -1.3], b);
    k.round(-9.4, -1.3, 0.85);
    for (hx, hz, s) in [(-15.9, 0.9, 1.0), (-16.6, -0.4, 0.8), (-8.9, 6.1, 0.55), (-10.0, 5.0, 0.55), (-8.8, 5.0, 0.5)] {
        let mut b = Builder::new();
        for (i, [r0, r1]) in [[0.62, 0.7], [0.7, 0.66], [0.66, 0.42], [0.42, 0.08]].into_iter().enumerate() {
            b.cyl("wood", ["#dba93c", "#edc255", "#e3b448", "#f2cc66"][i], [r0 * s, r1 * s, 0.34 * s], [0.0, (0.15 + i as f64 * 0.33) * s, 0.0], Opts { turn: true, ..seg(9) });
        }
        if k.dead() {
            b = Builder::new();
            truth::heap(&mut b, &mut Rng::new((hx * -10.0) as u32), s);
        } else if k.hints() && s == 1.0 {
            hints::foot(&mut b);
        }
        k.put("meule", [hx, hz], b);
        k.round(hx, hz, 0.62 * s);
    }
    // --- l'épouvantail
    let mut b = Builder::new();
    b.cuboid("wood", WOOD, [0.1, 2.0, 0.1], [0.0, 1.0, 0.0], upright());
    b.cuboid("wood", WOOD, [1.3, 0.09, 0.09], [0.0, 1.45, 0.0], o());
    if k.dead() {
        truth::scarecrow(&mut b);
    } else {
        b.cyl("flat", "#c8453f", [0.3, 0.2, 0.7], [0.0, 1.28, 0.0], seg(7));
        b.ball("flat", "#f0dcae", 0.21, [0.0, 1.84, 0.0], o());
    }
    for s in SIDES {
        if k.dead() {
            continue;
        }
        b.cyl("flat", "#d86a4c", [0.14, 0.11, 0.42], [s * 0.4, 1.45, 0.0], Opts { r: [0.0, 0.0, s * PI / 2.0], ..seg(6) });
        b.cyl("flat", "#edc255", [0.05, 0.12, 0.16], [s * 0.68, 1.45, 0.0], Opts { r: [0.0, 0.0, -s * PI / 2.0], ..seg(6) });
        b.cuboid("flat", IRON, [0.05, 0.05, 0.03], [s * 0.07, 1.87, 0.19], o());
    }
    b.cyl("flat", "#c99a3c", [0.42, 0.4, 0.04], [0.0, 2.0, 0.0], seg(10));
    b.add(&Geo::cone(0.24, 0.36, 8), "flat", "#dba93c", Opts { p: [0.0, 2.18, 0.0], ..rot([0.0, 0.0, 0.12]) });
    if k.dead() {
        super::kit::crow(&mut b, [0.62, 1.53, 0.0], 0.4);
        super::kit::crow(&mut b, [-0.5, 1.53, 0.02], -0.7);
    }
    let crow = k.put("épouvantail", [-19.2, 3.4], b);
    k.scene.turn(crow, 0.0, TO_EYE, 0.0);
    k.round(-19.2, 3.4, 0.2);

    let c = ["#a47556", "#c69063"];
    k.fence(&[[-16.2, 0.4], [-16.2, 0.6]], c);
    k.fence(&[[-23.1, 0.6], [-23.1, 6.6]], c);
    k.fence(&[[-23.1, 0.6], [-17.4, 0.6]], c);
    k.fence(&[[-13.3, 7.2], [-7.9, 7.2], [-7.9, 4.0]], c);
    k.crates([-10.9, -3.4]);
    k.lantern([-10.4, 2.4], 3.6);
    sails
}

// ------------------------------------------------------------------ à l'ouest de la rivière

fn circle(k: &mut Kit) -> NodeId {
    let Site { x: cx, z: cz, .. } = CIRCLE;
    let mut r = Rng::new(44);
    let n = 9;
    let at = |i: f64| {
        let a = i / n as f64 * PI * 2.0 + 0.25;
        (a, a.cos() * 2.85, a.sin() * 2.85)
    };
    for i in 0..n {
        let (a, x, z) = at(i as f64);
        // les routes entrent entre deux pierres
        if road_d(cx + x, cz + z) < 0.35 {
            continue;
        }
        let h = 1.5 + r.next() * 0.9;
        let front = z + x > 1.5;
        let h = if front { h * 0.62 } else { h };
        let mut b = Builder::new();
        let lean = (r.next() - 0.5) * 0.18;
        b.m = spin(0.0, 0.0, 0.0, PI / 2.0 - a) * DMat4::from_rotation_z(lean);
        if k.dead() {
            truth::molar(&mut b, h);
        } else if k.hints() && i == HINT_STONE {
            hints::tooth(&mut b, h);
        } else {
            b.cuboid("stone", STONE[i % 4], [0.74, h, 0.46], [0.0, h / 2.0 - 0.1, 0.0], upright());
            b.cuboid("stone", STONE[(i + 1) % 4], [0.6, 0.24, 0.4], [0.05, h + 0.0, 0.0], rot([0.0, 0.0, 0.12]));
            b.cuboid("flat", "#7c8a48", [0.7, 0.07, 0.42], [0.0, h + 0.13, 0.0], rot([0.0, 0.0, 0.12]));
        }
        // une rune sur chaque face
        for s in SIDES {
            for (px, py, w, hh) in [(0.0, 0.62, 0.06, 0.34), (0.09, 0.72, 0.2, 0.06), (-0.08, 0.54, 0.18, 0.06)] {
                b.cuboid("glow", glow_color("#7af0c8", 1.7), [w, hh, 0.03], [px, h * py, s * if k.dead() { 0.295 } else if k.hints() && i == HINT_STONE { 0.245 } else { 0.235 }], o());
            }
        }
        k.put("menhir", [cx + x, cz + z], b);
        k.round(cx + x, cz + z, 0.42);
    }
    let mut b = Builder::new();
    b.cyl("stone", STONE[1], [0.95, 0.9, 0.18], [0.0, 0.05, 0.0], seg(9));
    b.cyl("stone", STONE[0], [0.5, 0.4, 0.6], [0.0, 0.4, 0.0], seg(8));
    b.cyl("stone", STONE[2], [0.56, 0.62, 0.14], [0.0, 0.76, 0.0], seg(8));
    b.add(&Geo::torus(0.44, 0.03, 4, 16, PI * 2.0), "glow", glow_color("#7af0c8", 1.8), Opts { p: [0.0, 0.84, 0.0], ..rot([PI / 2.0, 0.0, 0.0]) });
    if k.dead() {
        truth::altar(&mut b);
    }
    let node = k.put("autel", [cx - 0.9, cz - 0.9], b);
    k.round(cx - 0.9, cz - 0.9, 0.7);
    let mut b = Builder::new();
    for (y, turn, c, p) in [(0.24, 0.0, "#d8fff0", 1.9), (-0.24, PI, "#4fd8a8", 1.5)] {
        b.add(&Geo::cone(0.23, 0.5, 5), "glow", glow_color(c, p), Opts { p: [0.0, y, 0.0], ..rot([turn, 0.0, 0.0]) });
    }
    for (i, c) in STONE.into_iter().take(3).enumerate() {
        let a = i as f64 / 3.0 * PI * 2.0;
        b.rock("stone", c, 0.12, [a.cos() * 0.55, (a * 2.0).sin() * 0.1, a.sin() * 0.55], o());
    }
    if k.dead() {
        b = Builder::new();
        truth::relic(&mut b);
    }
    let altar = k.part(node, "relique", [0.0, 1.55, 0.0], b);
    k.lamp("#6af0c0", 6.5, 5.5, [cx - 0.9, 1.6, cz - 0.9]);
    k.glint(16, "#c8fff0", [cx, 1.2, cz], [2.4, 1.0, 2.4]);
    altar
}

fn graves(k: &mut Kit) {
    let Site { x: cx, z: cz, .. } = GRAVES;
    let mut r = Rng::new(23);
    for (row, z) in [-1.9, 1.35].into_iter().enumerate() {
        for i in 0..5 {
            let x = -2.4 + i as f64 * 1.05 + row as f64 * 0.3;
            if row == 0 && i < 2 {
                continue;
            }
            let mut b = Builder::new();
            b.m = DMat4::from_rotation_z((r.next() - 0.5) * 0.28) * DMat4::from_rotation_x((r.next() - 0.6) * 0.25);
            let c = STONE[r.index(4)];
            if r.next() > 0.6 {
                b.cuboid("stone", c, [0.16, 0.86, 0.13], [0.0, 0.4, 0.0], o());
                b.cuboid("stone", c, [0.52, 0.16, 0.13], [0.0, 0.58, 0.0], o());
            } else {
                b.cuboid("stone", c, [0.46, 0.56, 0.15], [0.0, 0.24, 0.0], o());
                b.cyl("stone", c, [0.23, 0.23, 0.15], [0.0, 0.52, 0.0], lying(10));
                b.cuboid("flat", "#6e6678", [0.22, 0.05, 0.02], [0.0, 0.42, 0.08], o());
                b.cuboid("flat", "#6e6678", [0.16, 0.05, 0.02], [0.0, 0.3, 0.08], o());
            }
            b.m = DMat4::IDENTITY;
            if k.dead() {
                truth::grave(&mut b, i + row * 2);
            } else {
                b.ball("flat", "#8a6248", 0.4, [0.0, -0.04, 0.55], sized([0.7, 0.32, 1.1]));
            }
            if k.dead() && i % 2 == 0 {
                // un cierge veille encore
                b.cyl("flat", "#f0e4cc", [0.05, 0.045, 0.16], [0.24, 0.12, 0.3], seg(7));
                b.fire("#ffa63c", 0.14, [0.24, 0.19, 0.3]);
            }
            k.put("tombe", [cx + x, cz + z], b);
            k.round(cx + x, cz + z, 0.24);
        }
    }
    // --- le caveau
    let (x, z) = (cx - 2.2, cz - 2.2);
    let mut b = Builder::new();
    b.cuboid("stone", STONE[1], [2.0, 0.24, 1.8], [0.0, 0.06, 0.0], o());
    b.cuboid("stone", STONE[0], [1.6, 1.5, 1.4], [0.0, 0.9, 0.0], o());
    for s in SIDES {
        b.cyl("stone", STONE[2], [0.14, 0.12, 1.5], [s * 0.7, 0.9, 0.78], seg(8));
        b.cuboid("stone", STONE[1], [1.12, 0.14, 1.9], [s * 0.5, 1.94, 0.05], rot([0.0, 0.0, -s * 0.5]));
    }
    b.add(&Geo::triangles(&[DVec3::new(-0.9, 1.62, 0.8), DVec3::new(0.9, 1.62, 0.8), DVec3::new(0.0, 2.16, 0.8)]), "flat", "#9a90a0", o());
    b.cuboid("flat", "#2c1f35", [0.62, 1.15, 0.05], [0.0, 0.72, 0.7], o());
    b.cuboid("glow", glow_color("#8f5cff", 1.3), [0.4, 0.7, 0.05], [0.0, 0.52, 0.71], o());
    for i in 0..4 {
        b.cuboid("flat", IRON, [0.04, 1.15, 0.04], [-0.24 + i as f64 * 0.16, 0.72, 0.76], o());
    }
    if k.dead() {
        truth::vault(&mut b);
    }
    k.put("caveau", [x, z], b);
    k.square(x, z, 1.0, 0.95);
    k.lamp("#9a6bff", 4.5, 4.4, [x, 0.8, z + 1.5]);
    // --- grille de fer, basse, ouverte sur la route
    let mut b = Builder::new();
    let spike = |b: &mut Builder, x: f64, z: f64, h: f64| {
        let up = height(cx + x, cz + z) - height(cx, cz);
        b.cuboid("flat", IRON, [0.045, h, 0.045], [x, up + h / 2.0, z], o());
        b.add(&Geo::cone(0.05, 0.12, 4), "flat", "#5a5468", Opts { p: [x, up + h + 0.05, z], ..o() });
    };
    for i in 0..=28 {
        let x = -3.4 + i as f64 * 0.23;
        spike(&mut b, x, 2.7, 0.6);
        k.round(cx + x, cz + 2.7, 0.1);
        if i < 14 {
            spike(&mut b, -3.4, -3.4 + i as f64 * 0.45, 0.8);
        }
    }
    b.cuboid("flat", IRON, [6.5, 0.05, 0.05], [-0.2, 0.42, 2.7], o());
    k.put("grille", [cx, cz], b);
    // --- l'arbre mort
    let mut b = Builder::new();
    let c = "#7d6a72";
    b.limb("bark", c, [0.0, -0.1, 0.0], [0.15, 1.5, 0.0], [0.22, 0.14], seg(7));
    for (from, to, w) in [
        ([0.15, 1.45, 0.0], [-0.5, 2.5, 0.3], 0.1),
        ([0.15, 1.45, 0.0], [0.8, 2.6, -0.2], 0.1),
        ([0.1, 1.0, 0.0], [0.85, 1.6, 0.4], 0.07),
        ([-0.5, 2.5, 0.3], [-1.0, 2.7, 0.5], 0.05),
        ([-0.5, 2.5, 0.3], [-0.35, 3.2, 0.2], 0.05),
        ([0.8, 2.6, -0.2], [1.2, 3.2, 0.1], 0.05),
        ([0.8, 2.6, -0.2], [0.5, 3.3, -0.4], 0.05),
    ] {
        b.limb("bark", c, from, to, [w, w * 0.5], seg(5));
    }
    if k.dead() {
        super::kit::crow(&mut b, [0.84, 2.62, -0.2], 1.2);
        super::kit::crow(&mut b, [-0.62, 2.55, 0.32], 0.2);
        truth::gibbet(&mut b, [0.98, 2.86, 0.0]);
    }
    k.put("arbre mort", [cx + 2.4, cz - 2.4], b);
    k.round(cx + 2.4, cz - 2.4, 0.24);
    k.lantern([cx + 2.3, cz + 1.4], 4.4);
    k.glint(8, "#d8c8ff", [cx - 0.5, 0.7, cz], [2.4, 0.5, 2.0]);
}

// ------------------------------------------------------------------ à l'est

fn goblins(k: &mut Kit) {
    let Site { x: cx, z: cz, r, .. } = GOBLINS;
    // palissade : pieux taillés, ouverte là où passent les routes
    let n = 62;
    let mut parts = [(); 4].map(|_| Builder::new());
    for i in 0..n {
        let a = i as f64 / n as f64 * PI * 2.0;
        let rad = r + 0.35 + (i as f64 * 2.1).sin() * 0.06;
        let (x, z) = (a.cos() * rad, a.sin() * rad);
        if road_d(cx + x, cz + z) < 0.3 {
            continue;
        }
        // plus basse devant, pour voir dedans
        let front = smooth(-2.0, 3.5, x + z);
        let h = lerp(1.75, 0.62, front) + (i as f64 * 3.7).sin() * 0.1;
        let up = height(cx + x, cz + z) - height(cx, cz);
        let b = &mut parts[i * 4 / n];
        let lean = Opts { r: [a.sin() * 0.1, i as f64, -a.cos() * 0.1], ..seg(6) };
        b.cyl("bark", ["#9a6a4c", "#8a5c44", "#a87656"][i % 3], [0.19, 0.17, h], [x, up + h / 2.0 - 0.1, z], lean.clone());
        if k.dead() {
            truth::stake(b, [x, up + h - 0.1, z], [a.cos() * -0.03, 0.5, a.sin() * -0.03]);
        } else {
            b.add(&Geo::cone(0.17, 0.32, 6), "flat", "#e2b983", Opts { p: [x, up + h + 0.05, z], ..lean });
        }
        if k.dead() && i % 4 == 1 {
            skull(b, [x, up + h + 0.22, z], TO_EYE + (i as f64 * 1.9).sin() * 0.5, 1.15);
        }
        k.round(cx + x, cz + z, 0.2);
    }
    for b in parts {
        k.put("palissade", [cx, cz], b);
    }
    // huttes de peaux
    for (x, z, s) in [(-2.3, -1.7, 1.1), (0.4, -3.0, 0.95), (-3.0, 1.5, 0.85)] {
        let mut b = Builder::new();
        b.m = spin(0.0, 0.0, 0.0, TO_EYE);
        for i in 0..8 {
            let a = i as f64 / 8.0 * PI * 2.0;
            let (q, c) = a.sin_cos();
            b.limb("wood", WOOD, [q * 1.0 * s, 0.0, c * 1.0 * s], [-q * 0.16 * s, 2.05 * s, -c * 0.16 * s], [0.045, 0.035], seg(4));
        }
        for (i, (y, r0, r1)) in [(0.3, 0.98, 0.76), (0.86, 0.78, 0.5), (1.38, 0.52, 0.22)].into_iter().enumerate() {
            b.cyl("flat", ["#b5855c", "#a37350", "#c49668"][i], [r0 * s, r1 * s, 0.58 * s], [0.0, y * s, 0.0], seg(8));
        }
        b.cuboid("flat", "#3a2838", [0.5 * s, 0.86 * s, 0.1], [0.0, 0.42 * s, 0.83 * s], rot([-0.36, 0.0, 0.0]));
        b.cuboid("flat", "#c8453f", [0.24 * s, 0.24 * s, 0.05], [0.32 * s, 1.1 * s, 0.6 * s], rot([-0.4, 0.3, 0.8]));
        if k.dead() {
            truth::hut(&mut b, s);
        }
        k.put("hutte", [cx + x, cz + z], b);
        k.round(cx + x, cz + z, 1.0 * s);
    }
    // le chaudron sur le feu
    let (x, z) = (cx + 0.9, cz - 0.5);
    let fire = k.campfire([x, z], 1.2);
    let mut b = Builder::new();
    for i in 0..3 {
        let (s, c) = (i as f64 * PI * 2.0 / 3.0 + 0.5).sin_cos();
        b.limb("wood", WOOD, [c * 0.85, 0.0, s * 0.85], [-c * 0.08, 1.75, -s * 0.08], [0.05, 0.04], seg(4));
    }
    b.ball("flat", "#4a4358", 0.36, [0.0, 0.95, 0.0], sized([1.0, 0.8, 1.0]));
    b.cyl("glow", glow_color("#9cf05a", 1.6), [0.29, 0.29, 0.05], [0.0, 1.14, 0.0], seg(10));
    b.cuboid("flat", IRON, [0.03, 0.55, 0.03], [0.0, 1.45, 0.0], o());
    if k.dead() {
        truth::stew(&mut b);
    }
    k.part(fire, "chaudron", [0.0; 3], b);
    k.glint(6, "#b8f07a", [x, 1.6, z], [0.3, 0.4, 0.3]);
    // le totem
    let mut b = Builder::new();
    b.cyl("bark", "#8a5c44", [0.3, 0.26, 2.3], [0.0, 1.1, 0.0], seg(8));
    b.m = spin(0.0, 0.0, 0.0, TO_EYE);
    if k.dead() {
        truth::totem(&mut b);
    }
    for (y, c) in [(0.75, "#c8453f"), (1.55, "#e0a53c")].into_iter().filter(|_| !k.dead()) {
        b.cuboid("wood", c, [0.62, 0.5, 0.56], [0.0, y, 0.0], o());
        for s in SIDES {
            b.cuboid("glow", glow_color("#c8f05a", 1.8), [0.13, 0.1, 0.04], [s * 0.15, y + 0.07, 0.29], rot([0.0, 0.0, s * 0.3]));
            b.cuboid("flat", "#fff3dc", [0.07, 0.13, 0.05], [s * 0.12, y - 0.16, 0.29], o());
        }
        b.cuboid("flat", "#3a2838", [0.4, 0.09, 0.03], [0.0, y - 0.11, 0.285], o());
    }
    for s in SIDES.into_iter().filter(|_| !k.dead()) {
        b.limb("flat", "#f6e6c8", [s * 0.25, 2.15, 0.0], [s * 0.75, 2.75, 0.0], [0.09, 0.02], seg(6));
        b.cuboid("wood", "#4f8f8c", [0.7, 0.36, 0.07], [s * 0.6, 1.55, -0.05], rot([0.0, 0.0, s * 0.3]));
    }
    k.put("totem", [cx - 0.9, cz - 2.2], b);
    k.round(cx - 0.9, cz - 2.2, 0.4);
    k.chest([cx - 1.9, cz + 0.2], TO_EYE);
    k.crates([cx + 2.6, cz - 2.2]);
    k.banner([cx - 1.9, cz + 4.4], 2.6, ["#c8453f", "#3a2838"]);
    k.banner([cx + 2.2, cz + 4.2], 2.3, ["#c8453f", "#3a2838"]);
}

/// Ce qui reste d'une chapelle, dans le pré du sud : deux murs, une arche et un coffre.
fn ruins(k: &mut Kit) {
    let (cx, cz) = (4.4, 22.6);
    let mut r = Rng::new(61);
    let mut b = Builder::new();
    let base = height(cx, cz);
    let mut wall = |b: &mut Builder, k: &mut Kit, from: [f64; 2], to: [f64; 2], top: &dyn Fn(f64) -> f64| {
        let len = (to[0] - from[0]).hypot(to[1] - from[1]);
        let yaw = (from[1] - to[1]).atan2(to[0] - from[0]);
        let n = (len / 0.52).round();
        for row in 0..9 {
            for i in 0..n as usize {
                let t = (i as f64 + 0.5 + if row % 2 == 1 { 0.22 } else { -0.22 }) / n;
                if row as f64 * 0.3 > top(t) + (r.next() - 0.5) * 0.3 {
                    continue;
                }
                let (x, z) = (lerp(from[0], to[0], t), lerp(from[1], to[1], t));
                let y = height(cx + x, cz + z) - base + 0.08 + row as f64 * 0.3;
                b.cuboid("stone", STONE[r.index(4)], [0.55, 0.31, 0.42], [x, y, z], Opts { k: 0.94 + r.next() * 0.12, ..rot([0.0, yaw, 0.0]) });
            }
        }
        for i in 0..=(len / 0.4) as usize {
            let t = i as f64 * 0.4 / len;
            k.round(cx + lerp(from[0], to[0], t), cz + lerp(from[1], to[1], t), 0.25);
        }
    };
    wall(&mut b, k, [-2.6, -2.0], [2.0, -2.0], &|t| 2.4 - t * 1.9);
    wall(&mut b, k, [-2.6, -1.6], [-2.6, 1.9], &|t| 2.3 - t * 1.6);
    wall(&mut b, k, [2.3, -0.4], [2.3, 1.2], &|_| 0.4);
    if k.dead() {
        truth::chapel(&mut b);
    }
    // l'arche de la nef, encore debout
    for s in SIDES {
        b.cuboid("stone", STONE[2], [0.44, 1.9, 0.44], [0.3 + s * 0.95, 0.85, 0.2], o());
        k.round(cx + 0.3 + s * 0.95, cz + 0.2, 0.28);
    }
    for i in 0..9 {
        let (s, c) = ((i as f64 + 0.5) / 9.0 * PI).sin_cos();
        b.cuboid("stone", STONE[i % 4], [0.4, 0.4, 0.46], [0.3 + c * 0.97, 1.86 + s * 0.97, 0.2], rot([0.0, 0.0, s.atan2(c)]));
    }
    // des dalles descellées
    for i in 0..16 {
        let (x, z) = (-1.9 + (i % 4) as f64 * 0.95 + r.next() * 0.2, -1.4 + (i / 4) as f64 * 0.85 + r.next() * 0.2);
        b.cuboid("stone", STONE[r.index(4)], [0.8, 0.12, 0.7], [x, height(cx + x, cz + z) - base + 0.02, z], rot([(r.next() - 0.5) * 0.12, r.next() * 0.3, 0.0]));
    }
    k.put("chapelle", [cx, cz], b);
    k.chest([cx - 1.6, cz - 1.0], TO_EYE);
    k.glint(8, "#fff0c8", [cx, 1.2, cz - 0.6], [1.6, 0.8, 1.0]);
}

/// Un convoi attaqué sur la route, à portée de flèche du camp gobelin.
fn wreck(k: &mut Kit) {
    let (x, z) = (19.4, -7.6);
    let mut b = Builder::new();
    b.m = spin(0.0, 0.42, 0.0, 0.9) * DMat4::from_rotation_z(0.42);
    b.cuboid("wood", WOOD_L, [1.2, 0.1, 2.2], [0.0; 3], o());
    for s in SIDES {
        b.cuboid("wood", WOOD, [0.08, 0.42, 2.2], [s * 0.6, 0.22, 0.0], o());
    }
    for (i, zz) in [-0.95, 0.0, 0.95].into_iter().enumerate() {
        for j in 0..7 {
            let (a, c) = (j as f64 / 7.0 * PI, (j as f64 + 1.0) / 7.0 * PI);
            let p = |a: f64| [a.cos() * 0.62, 0.4 + a.sin() * 0.85, zz];
            b.limb("wood", WOOD, p(a), p(c), [0.035, 0.035], seg(4));
            // la bâche, en lambeaux
            if i < 2 && !(j == 2 && i == 1 || j == 5) {
                let m = (a + c) / 2.0;
                b.cuboid("flat", ["#f3e6cc", "#e4d2b2"][j % 2], [0.045, 0.4, 0.93], [m.cos() * 0.64, 0.4 + m.sin() * 0.87, zz + 0.47], rot([0.0, 0.0, m + (m.cos() * 0.25)]));
            }
        }
    }
    for (wx, wz) in [(-0.72, -0.6), (0.72, 0.7), (-0.72, 0.7)] {
        b.add(&Geo::torus(0.38, 0.06, 5, 12, PI * 2.0), "wood", WOOD_D, Opts { p: [wx, -0.08, wz], ..rot([0.0, PI / 2.0, 0.0]) });
        for i in 0..3 {
            b.cuboid("wood", WOOD, [0.05, 0.72, 0.05], [wx, -0.08, wz], rot([i as f64 * PI / 3.0, 0.0, 0.0]));
        }
    }
    // la roue perdue, à plat dans l'herbe, et les flèches
    b.m = DMat4::IDENTITY;
    b.add(&Geo::torus(0.38, 0.06, 5, 12, PI * 2.0), "wood", WOOD_D, Opts { p: [1.5, 0.14, 1.1], ..rot([PI / 2.0 - 0.2, 0.0, 0.0]) });
    for (ax, ay, az) in [(0.5, 1.0, 0.7), (-0.3, 1.25, 0.6), (1.2, 0.3, 0.2), (0.4, 0.35, 1.5)] {
        b.limb("wood", WOOD_L, [ax, ay, az], [ax + 0.22, ay + 0.42, az + 0.1], [0.022, 0.022], seg(4));
        b.cuboid("flat", "#c8453f", [0.09, 0.12, 0.03], [ax + 0.21, ay + 0.4, az + 0.1], rot([0.0, 0.4, -0.45]));
    }
    if k.dead() {
        truth::convoy(&mut b);
    }
    k.put("convoi", [x, z], b);
    k.round(x, z, 1.15);
    k.crates([x - 1.5, z + 1.5]);
}

fn tower(k: &mut Kit) {
    let Site { x: cx, z: cz, .. } = TOWER;
    let (x, z) = (cx - 0.7, cz - 0.9);
    let mut r = Rng::new(17);
    let mut b = Builder::new();
    let n = 14;
    for row in 0..15 {
        for i in 0..n {
            let a = (i as f64 + (row % 2) as f64 * 0.5) / n as f64 * PI * 2.0;
            // le côté tourné vers nous s'est effondré
            let facing = (a - TO_EYE).cos();
            let top = 14.0 - (facing + 1.0) * 4.6 - (i as f64 * 1.9).sin().abs() * 1.6;
            let door = (a - TO_EYE).abs() < 0.26 && row < 5;
            if row as f64 > top || door {
                continue;
            }
            let rad = 1.5 - row as f64 * 0.012;
            if k.dead() && (row * 5 + i * 3) % 7 == 0 {
                // une tête sur sept tient lieu de moellon
                skull(&mut b, [a.sin() * (rad + 0.12), 0.14 + row as f64 * 0.28, a.cos() * (rad + 0.12)], a, 1.45);
            }
            let k = 0.94 + r.next() * 0.12;
            b.cuboid("stone", STONE[r.index(4)], [0.68, 0.29, 0.36], [a.sin() * rad, 0.1 + row as f64 * 0.28, a.cos() * rad], Opts { k, ..rot([0.0, a, 0.0]) });
        }
    }
    b.cyl("wood", WOOD, [1.35, 1.35, 0.1], [0.0, 2.0, 0.0], Opts { p: [0.0; 3], ..seg(10) });
    for i in 0..5 {
        b.cuboid("wood", WOOD_D, [0.14, 0.14, 2.4], [-1.0 + i as f64 * 0.42, 1.92, -0.3], o());
    }
    for (a, y) in [(-0.3, 2.9), (1.9, 2.6)] {
        b.m = spin(f64::sin(a) * 1.52, y, f64::cos(a) * 1.52, a);
        b.cuboid("flat", "#2c1f35", [0.24, 0.6, 0.37], [0.0; 3], o());
        if k.dead() {
            truth::eye(&mut b, [0.0, 0.05, 0.2], 0.2, 0.15);
        }
    }
    if k.dead() {
        // la tour a grandi autour de quelque chose
        b.m = DMat4::IDENTITY;
        truth::spine(&mut b, [0.0, 0.0, 0.0], [0.1, 3.9, 0.1], 15, 0.2, [0.7, 0.0, 0.7]);
        for i in 0..6 {
            for s in SIDES {
                let y = 3.4 - i as f64 * 0.5;
                truth::rib(&mut b, [0.0, y, 0.0], [s * 1.5, y + 0.15, -s], [s * 0.5 + 0.7, y - 0.35, 0.8 - s * 0.4], 0.09);
            }
        }
    }
    b.m = DMat4::IDENTITY;
    k.put("tour", [x, z], b);
    k.round(x, z, 1.75);
    for i in 0..13 {
        let (a, q) = (TO_EYE + (r.next() - 0.5) * 2.6, 2.2 + r.next() * 1.3);
        let (px, pz) = (x + a.sin() * q, z + a.cos() * q);
        if road_d(px, pz) < 0.3 {
            continue;
        }
        let s = 0.2 + r.next() * 0.22;
        let mut b = Builder::new();
        b.cuboid("stone", STONE[i % 4], [s * 1.7, s, s * 1.1], [0.0, s * 0.35, 0.0], rot(r.turn3()));
        k.put("gravats", [px, pz], b);
        k.round(px, pz, s * 0.7);
    }
    k.chest([cx + 1.5, cz - 0.6], 0.3);
    k.banner([cx - 2.4, cz + 1.7], 2.6, ["#6a5cc8", "#ffcf5a"]);
    k.lantern([cx + 0.6, cz + 2.3], 2.5);
}

/// Un dragon s'est couché là, il y a longtemps.
fn bones(k: &mut Kit) {
    let Site { x: cx, z: cz, .. } = BONES;
    let (bone, pale) = ("#f0e4cc", "#d9c9b0");
    let mut b = Builder::new();
    // l'échine, de la queue au crâne, face au chemin
    let line: Vec<DVec3> = [[-3.9, 0.05, -2.2], [-2.9, 0.1, -2.4], [-1.8, 0.5, -2.0], [-0.7, 1.05, -1.4], [0.5, 1.25, -0.9], [1.6, 1.0, -0.6], [2.5, 0.55, 0.0], [3.0, 0.32, 0.9]].map(DVec3::from).to_vec();
    let path = pixel_engine::geometry::CatmullRom::new(line, false);
    let n = 26;
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let p = path.at(t);
        let d = path.tangent_at(t);
        let yaw = d.x.atan2(d.z);
        let w = 0.1 + 0.13 * (t * PI).sin();
        b.m = DMat4::from_translation(p) * DMat4::from_rotation_y(yaw);
        b.cuboid("flat", if i % 2 == 0 { bone } else { pale }, [w * 2.0, w * 1.6, 0.2], [0.0; 3], rot([-(d.y.asin()), 0.0, 0.0]));
        b.cuboid("flat", bone, [0.07, 0.2 + w, 0.1], [0.0, w + 0.08, 0.0], rot([-0.3, 0.0, 0.0]));
        // les côtes
        if (8..=17).contains(&i) {
            let k = 1.0 - ((i as f64 - 12.5) / 7.0).powi(2);
            for s in SIDES {
                let mut a = DVec3::new(s * 0.1, 0.0, 0.0);
                for j in 1..=5 {
                    let u = j as f64 / 5.0;
                    let q = DVec3::new(s * (u * PI * 0.72).sin() * 0.95 * k, -u * u * (p.y + 0.12) + 0.05 * (1.0 - u), 0.12 * u);
                    b.limb("flat", bone, a.into(), q.into(), [0.075 * (1.1 - u * 0.5), 0.07 * (1.0 - u * 0.5)], seg(5));
                    a = q;
                }
            }
        }
    }
    // le crâne
    b.m = spin(3.05, 0.32, 1.35, 0.35);
    b.cuboid("flat", bone, [0.72, 0.46, 0.6], [0.0, 0.05, 0.0], o());
    b.cuboid("flat", bone, [0.5, 0.26, 0.8], [0.0, -0.02, 0.62], rot([0.06, 0.0, 0.0]));
    b.cuboid("flat", pale, [0.46, 0.1, 0.9], [0.0, -0.26, 0.5], rot([0.12, 0.0, 0.0]));
    for s in SIDES {
        b.cuboid("flat", "#2c1f35", [0.05, 0.17, 0.22], [s * 0.35, 0.09, 0.14], rot([0.3, 0.0, 0.0]));
        b.cuboid("flat", "#2c1f35", [0.16, 0.12, 0.05], [s * 0.2, 0.15, 0.3], rot([0.0, 0.0, s * 0.3]));
        b.limb("flat", pale, [s * 0.28, 0.2, -0.2], [s * 0.55, 0.55, -1.0], [0.11, 0.03], seg(6));
        for j in 0..4 {
            b.add(&Geo::cone(0.05, 0.15, 4), "flat", "#fff8e8", Opts { p: [s * 0.21, -0.19, 0.4 + j as f64 * 0.17], ..rot([PI, 0.0, 0.0]) });
        }
    }
    b.m = DMat4::IDENTITY;
    if k.dead() {
        truth::dragon(&mut b);
        b.m = spin(3.05, 0.32, 1.35, 0.35);
        truth::dragon_eye(&mut b);
        b.m = DMat4::IDENTITY;
    }
    // une aile dressée vers le ciel
    for (from, to) in [([0.5, 1.2, -1.0], [0.2, 2.7, -1.9]), ([0.2, 2.7, -1.9], [-1.5, 3.3, -2.5]), ([0.2, 2.7, -1.9], [-1.6, 2.0, -2.9]), ([0.2, 2.7, -1.9], [-0.9, 1.0, -3.0])] {
        b.limb("flat", bone, from, to, [0.1, 0.04], seg(5));
    }
    // une épée plantée dans l'échine
    b.cuboid("flat", "#dfe4f2", [0.07, 1.0, 0.13], [1.0, 1.7, -0.75], rot([0.0, 0.0, -0.18]));
    b.cuboid("flat", GOLD, [0.09, 0.08, 0.46], [1.09, 2.22, -0.75], rot([0.0, 0.0, -0.18]));
    b.cuboid("flat", "#c8453f", [0.07, 0.3, 0.07], [1.13, 2.4, -0.75], rot([0.0, 0.0, -0.18]));
    k.put("dragon", [cx, cz], b);
    for i in 0..=14 {
        let p = path.at(i as f64 / 14.0);
        k.round(cx + p.x, cz + p.z, if (4..=10).contains(&i) { 0.8 } else { 0.3 });
    }
    k.round(cx + 3.15, cz + 1.7, 0.55);
    k.glint(6, "#fff0c8", [cx + 1.0, 2.0, cz - 0.7], [0.3, 0.5, 0.3]);
}

// ------------------------------------------------------------------ au nord

/// La bouche du donjon, taillée dans la falaise.
fn dungeon(k: &mut Kit) {
    let [x, z] = cliff(DUNGEON, 0.25);
    let yaw = PI / 2.0 - DUNGEON;
    let y0 = height(x + yaw.sin(), z + yaw.cos());
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, yaw);
    b.cuboid("flat", "#1d1428", [1.7, 2.1, 0.1], [0.0, 0.95, -0.1], o());
    b.cuboid("glow", glow_color("#5a2fa8", 1.1), [1.2, 1.5, 0.06], [0.0, 0.7, -0.04], o());
    b.cuboid("glow", glow_color("#8f5cff", 1.3), [0.7, 1.0, 0.06], [0.0, 0.5, -0.02], o());
    for s in SIDES {
        for i in 0..5 {
            b.cuboid("stone", STONE[(i + (s > 0.0) as usize) % 4], [0.56 + (i % 2) as f64 * 0.1, 0.5, 0.8], [s * 1.1, 0.2 + i as f64 * 0.47, 0.0], o());
        }
        // gardiens de pierre
        b.cuboid("stone", STONE[1], [0.62, 0.3, 0.62], [s * 1.75, 0.1, 0.75], o());
        b.cuboid("stone", STONE[0], [0.42, 0.7, 0.4], [s * 1.75, 0.6, 0.72], o());
        b.cuboid("stone", STONE[2], [0.4, 0.38, 0.42], [s * 1.75, 1.12, 0.78], o());
        for e in SIDES {
            b.cuboid("glow", glow_color("#b06bff", 1.9), [0.08, 0.06, 0.03], [s * 1.75 + e * 0.1, 1.15, 1.0], o());
            b.add(&Geo::cone(0.08, 0.26, 4), "stone", STONE[1], Opts { p: [s * 1.75 + e * 0.15, 1.4, 0.76], ..o() });
        }
    }
    b.cuboid("stone", STONE[2], [3.1, 0.5, 0.95], [0.0, 2.45, 0.0], o());
    b.cuboid("stone", STONE[1], [2.3, 0.4, 0.85], [0.0, 2.85, -0.05], o());
    b.ball("flat", "#f0e4cc", 0.3, [0.0, 2.5, 0.48], sized([1.0, 1.0, 0.6]));
    b.cuboid("flat", "#f0e4cc", [0.3, 0.16, 0.14], [0.0, 2.24, 0.56], o());
    for e in SIDES {
        b.cuboid("glow", glow_color("#b06bff", 1.9), [0.11, 0.1, 0.04], [e * 0.12, 2.5, 0.66], o());
    }
    for i in 0..3 {
        b.cuboid("stone", STONE[i % 4], [2.1 + i as f64 * 0.3, 0.16, 0.42], [0.0, 0.16 - i as f64 * 0.09, 0.5 + i as f64 * 0.34], o());
    }
    if k.dead() {
        truth::throat(&mut b);
    }
    let node = b.build(k.look, k.scene, k.root, "donjon");
    k.scene.at(node, x, y0, z);
    k.grown.push((node, 2.6));
    for s in SIDES {
        let (px, pz) = (x + yaw.sin() * 0.72 + yaw.cos() * 1.75 * s, z + yaw.cos() * 0.72 - yaw.sin() * 1.75 * s);
        k.round(px, pz, 0.42);
        k.brazier([px + yaw.sin() * 1.0 + yaw.cos() * 0.35 * s, pz + yaw.cos() * 1.0 - yaw.sin() * 0.35 * s], 0.8, COLD, "#b06bff");
    }
    k.lamp("#8f5cff", 7.0, 5.0, [x + yaw.sin() * 1.0, 1.0, z + yaw.cos() * 1.0]);
    k.glint(12, "#d8b8ff", [x + yaw.sin() * 0.6, 1.0, z + yaw.cos() * 0.6], [0.8, 0.9, 0.8]);
}

/// L'arène et le portail qui la suit.
fn arena(k: &mut Kit) -> NodeId {
    let Site { x: cx, z: cz, r, .. } = ARENA;
    let n = 12;
    for i in 0..n {
        let a = (i as f64 + 0.5) / n as f64 * PI * 2.0;
        let (x, z) = (cx + a.cos() * (r - 0.55), cz + a.sin() * (r - 0.55));
        if road_d(x, z) < 0.6 {
            continue;
        }
        // brisées du côté du regard, entières au fond
        let front = (a - TO_EYE).cos();
        let h = if front > 0.2 { 0.7 + (i % 3) as f64 * 0.35 } else { 2.9 + (i % 2) as f64 * 0.3 };
        let mut b = Builder::new();
        b.cuboid("stone", STONE[1], [0.84, 0.24, 0.84], [0.0, 0.08, 0.0], rot([0.0, -a, 0.0]));
        if k.dead() {
            truth::column(&mut b, h);
        } else {
            b.cyl("stone", STONE[2], [0.31, 0.27, h], [0.0, h / 2.0 + 0.1, 0.0], seg(9));
        }
        if front > 0.2 {
            b.cyl("stone", STONE[0], [0.27, 0.12, 0.26], [0.05, h + 0.16, 0.0], Opts { r: [0.2, 0.0, 0.25], ..seg(9) });
        } else {
            b.cuboid("stone", STONE[0], [0.76, 0.22, 0.76], [0.0, h + 0.18, 0.0], rot([0.0, -a, 0.0]));
            b.cuboid("flat", "#7c8a48", [0.6, 0.06, 0.66], [0.05, h + 0.31, 0.0], rot([0.0, -a, 0.0]));
        }
        k.put("colonne", [x, z], b);
        k.round(x, z, 0.44);
    }
    // architraves entre les colonnes du fond
    for i in [6, 7, 9, 10] {
        let at = |j: usize| {
            let a = (j as f64 + 0.5) / n as f64 * PI * 2.0;
            [cx + a.cos() * (r - 0.55), cz + a.sin() * (r - 0.55)]
        };
        let (p, q) = (at(i), at(i + 1));
        if [p, q].iter().any(|c| road_d(c[0], c[1]) < 0.6 || (c[0] + c[1] - cx - cz) > -1.0) {
            continue;
        }
        let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        let mut b = Builder::new();
        b.cuboid("stone", STONE[2], [0.5, 0.34, (q[0] - p[0]).hypot(q[1] - p[1]) + 0.3], [0.0, 3.55, 0.0], rot([0.0, (q[0] - p[0]).atan2(q[1] - p[1]), 0.0]));
        k.put("architrave", mid, b);
    }
    for a in [0.35, 1.22, 2.55, 5.3] {
        let a: f64 = a;
        k.brazier([cx + a.cos() * (r - 1.6), cz + a.sin() * (r - 1.6)], 0.62, FIRE, "#ff9d45");
    }
    // cercle de runes gravé au milieu
    let mut b = Builder::new();
    for (rad, c) in [(3.1, "#ff8a5a"), (2.55, "#ff6a4a")] {
        b.add(&Geo::torus(rad, 0.035, 3, 48, PI * 2.0), "glow", glow_color(c, 1.35), Opts { p: [0.0, 0.05, 0.0], ..rot([PI / 2.0, 0.0, 0.0]) });
    }
    for i in 0..16 {
        let a = i as f64 / 16.0 * PI * 2.0;
        let (s, c) = a.sin_cos();
        b.m = spin(c * 2.83, 0.05, s * 2.83, -a);
        b.cuboid("glow", glow_color("#ffb08a", 1.5), [0.26, 0.03, 0.05], [0.0; 3], o());
        b.cuboid("glow", glow_color("#ffb08a", 1.5), [0.05, 0.03, 0.2], [[-0.08, 0.0, 0.08][i % 3], 0.0, 0.04], o());
    }
    b.m = DMat4::IDENTITY;
    k.put("runes", [cx, cz], b);

    // les statues qui gardent la rampe
    let ramp = PLATEAU_FOOT;
    for s in SIDES {
        let at = [ramp[0] + s * 1.45, ramp[1] - s * 1.45];
        statue(k, at);
        let foot = [ramp[0] + 1.8 + s * 1.5, ramp[1] + 1.8 - s * 1.5];
        k.brazier(foot, 0.9, FIRE, "#ff9d45");
    }

    // --- le portail
    let [px, pz] = PORTAL;
    let mut b = Builder::new();
    b.cuboid("stone", STONE[1], [3.4, 0.2, 1.5], [0.0, 0.06, 0.1], o());
    b.cuboid("stone", STONE[2], [2.7, 0.18, 1.1], [0.0, 0.2, 0.05], o());
    let m = 17;
    for i in 0..m {
        let a = -0.62 + i as f64 / (m - 1) as f64 * (PI + 1.24);
        let (s, c) = a.sin_cos();
        b.m = DMat4::from_translation(DVec3::new(c * 1.35, 1.6 + s * 1.35, 0.0)) * DMat4::from_rotation_z(a);
        b.cuboid("stone", STONE[i % 4], [0.44 + (i % 2) as f64 * 0.09, 0.37, 0.52], [0.0; 3], o());
        if i % 3 == 1 {
            b.cuboid("glow", glow_color("#8fc8ff", 1.8), [0.16, 0.12, 0.05], [0.0, 0.0, 0.27], o());
        }
    }
    b.m = DMat4::IDENTITY;
    crystals(&mut b, [-1.7, 0.1, 0.3], [-0.4, 1.0, 0.3], ["#4a6bd8", "#7a9cf0", "#d8e8ff"], 6, 1.1, &mut k.r);
    crystals(&mut b, [1.7, 0.1, 0.3], [0.4, 1.0, 0.3], ["#4a6bd8", "#7a9cf0", "#d8e8ff"], 6, 1.0, &mut k.r);
    if k.dead() {
        truth::socket(&mut b);
    }
    let node = k.put("portail", [px, pz], b);
    k.scene.turn(node, 0.0, TO_EYE, 0.0);
    let veil = k.scene.group(node, "voile");
    k.scene.at(veil, 0.0, 1.6, 0.0);
    let m = match k.mood {
        Some(_) => Material::new("plains/ink-portal", include_str!("ink/shaders/portal.wgsl")),
        None => Material::new("plains/portal", include_str!("shaders/portal.wgsl")),
    };
    let veil_tones = if k.dead() { ["#06171b", "#23727a", "#c4fff2"] } else { ["#1f2f8a", "#4a7af0", "#c8f0ff"] };
    let m = m.double_sided().color(0, veil_tones[0]).color(1, veil_tones[1]).color(2, veil_tones[2]);
    let m = if k.dead() { m.param(3, [1.0, 0.0, 0.0, 0.0]) } else { m };
    let mut disc = Geo::circle(1.2, 28);
    for (uv, p) in disc.uv.iter_mut().zip(&disc.pos) {
        *uv = [p[0] / 2.4 + 0.5, p[1] / 2.4 + 0.5];
    }
    k.scene.mesh(veil, surface(&disc, m, false));
    k.lamp("#6aa0ff", 9.0, 6.0, [px + 0.9, 1.7, pz + 0.9]);
    k.glint(18, "#c8e0ff", [px + 0.3, 1.6, pz + 0.3], [1.3, 1.3, 1.3]);
    for s in SIDES {
        k.round(px + s * 1.05, pz - s * 1.05, 0.42);
    }
    veil
}

/// Haut de la rampe.
const PLATEAU_FOOT: [f64; 2] = [-9.7, -9.7];

fn statue(k: &mut Kit, at: [f64; 2]) {
    let mut b = Builder::new();
    b.m = spin(0.0, 0.0, 0.0, TO_EYE);
    b.cuboid("stone", STONE[1], [0.8, 0.7, 0.8], [0.0, 0.2, 0.0], o());
    b.cuboid("stone", STONE[2], [0.66, 0.12, 0.66], [0.0, 0.6, 0.0], o());
    b.cyl("stone", STONE[0], [0.3, 0.2, 0.9], [0.0, 1.1, 0.0], seg(8));
    b.cuboid("stone", STONE[0], [0.62, 0.3, 0.32], [0.0, 1.62, 0.0], o());
    b.cyl("stone", STONE[2], [0.19, 0.15, 0.32], [0.0, 1.94, 0.0], seg(8));
    b.add(&Geo::cone(0.17, 0.24, 8), "stone", STONE[1], Opts { p: [0.0, 2.2, 0.0], ..o() });
    b.cuboid("flat", "#4a4055", [0.22, 0.05, 0.05], [0.0, 1.95, 0.16], o());
    // les deux mains sur la garde de l'épée
    b.cuboid("stone", STONE[2], [0.12, 1.1, 0.06], [0.0, 1.12, 0.36], o());
    b.cuboid("stone", STONE[2], [0.42, 0.09, 0.1], [0.0, 1.6, 0.36], o());
    for s in SIDES {
        b.limb("stone", STONE[0], [s * 0.3, 1.62, 0.05], [s * 0.05, 1.68, 0.38], [0.1, 0.07], seg(6));
    }
    if k.dead() {
        truth::statue(&mut b);
    }
    k.put("statue", at, b);
    k.round(at[0], at[1], 0.5);
}
