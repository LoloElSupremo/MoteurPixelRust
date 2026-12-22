//! Les quatre faces sous la baie, et ce qui dort dans leurs cavités.

use super::layout::*;
use pixel_engine::cel::block::face_turn;
use pixel_engine::cel::shapes::{crystals, ink, o, rot, Builder, Opts};
use pixel_engine::glam::DMat4;
use pixel_engine::pixel::block::Cave;

const fn cave(f: usize, s: f64, y: f64, [w, h, d]: [f64; 3], c: &'static str, round: bool) -> Cave {
    Cave { f, s, y, w, h, d, c, mat: "stone", round, frame: false }
}
pub const CAVES: [Cave; 4] = [
    cave(0, 0.4, -3.4, [3.2, 2.3, 1.9], "#4a4468", false),
    cave(1, -1.2, -3.3, [1.9, 2.2, 1.8], "#5a4450", false),
    cave(2, 1.0, -3.5, [2.6, 1.7, 1.8], "#3f4a6a", false),
    cave(3, 0.0, -3.2, [1.5, 2.4, 1.7], "#54405a", true),
];
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Tout est modelé devant la face 0, puis tourné vers sa propre face.
pub fn furnish(b: &mut Builder) {
    let r = &mut Rng::new(7);

    // les membrures d'un vieux navire, prises dans les cristaux
    b.m = face_turn(0);
    let z = S - 0.75;
    b.ball("earth", c::WET, 1.0, [0.4, -3.5, z], Opts { s: [2.8, 0.3, 0.8], ..ink(0.0) });
    b.limb("wood", c::WOOD2, [-1.1, -3.1, z], [1.7, -3.15, z], [0.16, 0.12], o());
    for (i, h) in [1.15, 1.35, 0.75, 1.3, 1.1, 0.6].into_iter().enumerate() {
        for s in SIDES {
            let x = -0.95 + i as f64 * 0.5;
            let path = [[x, -3.12, z], [x + 0.03, -3.0 + h * 0.3, z + s * 0.42], [x + 0.08, -3.0 + h, z + s * 0.48]];
            b.tube("wood", if i % 2 == 1 { c::WOOD } else { c::WOOD3 }, &path, [0.075, 0.045], o());
        }
    }
    crystals(b, [2.8, -3.35, S - 1.0], [-0.2, 1.0, 0.3], ["#3fa9c9", "#7fe0f0", "#e8ffff"], 6, 1.1, r, 0.6);
    crystals(b, [-2.1, -3.35, S - 0.9], [0.3, 1.0, 0.4], ["#7a55c0", "#b58af0", "#f0dcff"], 5, 0.9, r, 0.6);

    // le coffre
    b.m = face_turn(1);
    let (x, z) = (-1.2, S - 0.8);
    b.cuboid("wood", c::WOOD, [1.4, 0.6, 0.8], [x, -2.95, z], o());
    b.cuboid("wood", c::WOOD3, [1.44, 0.22, 0.84], [x, -2.35, z - 0.42], rot([-1.1, 0.0, 0.0]));
    for s in SIDES {
        b.cuboid("gold", c::GOLD, [0.12, 0.64, 0.84], [x + s * 0.5, -2.95, z], o());
    }
    for i in 0..46 {
        let inside = i < 24;
        let px = x + (r.next() - 0.5) * if inside { 1.1 } else { 2.6 };
        let py = if inside { -2.62 + r.next() * 0.14 } else { -3.22 };
        let pz = if inside { z + (r.next() - 0.5) * 0.5 } else { z + 0.35 + r.next() * 0.35 };
        let turn = [r.next() - 0.5, 0.0, r.next() - 0.5];
        b.cyl("gold", if i % 4 > 0 { c::GOLD } else { c::EMBER }, [0.11, 0.11, 0.04], [px, py, pz], Opts { r: turn, ..ink(0.5) });
    }
    b.halo(c::GOLD, 1.6, [x, -2.5, z]);

    // champignons lumineux
    b.m = face_turn(2);
    for i in 0..9 {
        let x = 1.0 + (i as f64 - 4.0) * 0.5;
        let h = 0.35 + ((i * 7) % 5) as f64 * 0.16;
        let z = S - 0.6 - (i % 3) as f64 * 0.3;
        let color = if i % 2 == 1 { c::PEARL } else { "#b9a0ff" };
        b.limb("stem", c::WHITE, [x, -3.4, z], [x + 0.05, -3.4 + h, z], [0.07, 0.05], o());
        b.ball("glow", color, 0.2, [x + 0.05, -3.4 + h, z], Opts { s: [1.2, 0.6, 1.2], ..ink(0.6) });
        b.halo(color, 0.6, [x, -3.4 + h, z]);
    }

    // une perle dans son coquillage
    b.m = face_turn(3);
    b.ball("shell", "#f3c6d8", 0.8, [0.0, -2.7, S - 0.9], Opts { s: [1.1, 0.25, 0.9], ..o() });
    b.ball("shell", "#e59fc0", 0.85, [0.0, -2.1, S - 1.2], Opts { s: [1.1, 0.95, 0.25], r: [-0.35, 0.0, 0.0], ..o() });
    b.ball("glow", c::PEARL, 0.3, [0.0, -2.35, S - 0.75], o());
    b.halo(c::PEARL, 1.7, [0.0, -2.35, S - 0.75]);
    b.m = DMat4::IDENTITY;
}
