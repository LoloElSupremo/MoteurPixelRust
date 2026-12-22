//! La maison : colombages, toit de tuiles posées une à une, porche, bois de chauffage et lierre.

use super::layout::*;
use super::textures::{ramp, sprite};
use pixel_engine::color::glow_color;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::builder::{lantern, o, rot, seg, Builder, Opts};
use pixel_engine::pixel::foliage::{Leaf, Leaves, Sprite, Sprites};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{NodeId, Scene};

const STONE: &str = "#a59ca6";
const TIMBER: &str = "#7a4a36";
const TIMBER_L: &str = "#a26a45";
const PLASTER: &str = "#f6e6c8";
const CREAM: &str = "#fff3dc";
const TILES: [&str; 5] = ["#b8503f", "#c66249", "#a6453e", "#d07a56", "#93393c"];
const SIDES: [f64; 2] = [-1.0, 1.0];

fn upright() -> Opts {
    Opts { turn: true, ..o() }
}

/// Une fenêtre tournée de `face` autour de la maison.
struct Window {
    at: [f64; 3],
    face: f64,
    w: f64,
    h: f64,
    shutters: bool,
    flowers: bool,
}
impl Window {
    fn new(at: [f64; 3], face: f64, w: f64) -> Self {
        Self { at, face, w, h: 0.74, shutters: true, flowers: true }
    }
    fn small(at: [f64; 3], face: f64) -> Self {
        Self { at, face, w: 0.42, h: 0.42, shutters: false, flowers: false }
    }
    fn build(&self, b: &mut Builder, sprites: &mut Sprites, [x0, y0, z0]: [f64; 3]) {
        let (w, h) = (self.w, self.h);
        b.m = DMat4::from_translation(self.at.into()) * DMat4::from_rotation_y(self.face);
        b.cuboid("wood", CREAM, [w + 0.16, h + 0.16, 0.1], [0.0, 0.0, 0.02], o());
        b.cuboid("glow", glow_color("#ffc766", 1.55), [w, h, 0.04], [0.0, 0.0, 0.065], o());
        b.cuboid("glow", glow_color("#fff0b0", 1.7), [w * 0.42, h * 0.38, 0.045], [-w * 0.25, h * 0.27, 0.066], o());
        b.cuboid("wood", CREAM, [0.055, h, 0.06], [0.0, 0.0, 0.08], o());
        b.cuboid("wood", CREAM, [w, 0.055, 0.06], [0.0, 0.04, 0.08], o());
        if self.shutters {
            for s in SIDES {
                let x = s * (w / 2.0 + 0.22);
                b.cuboid("wood", "#4f8f8c", [0.24, h + 0.12, 0.07], [x, 0.0, 0.05], o());
                for k in SIDES {
                    b.cuboid("flat", "#3a7072", [0.16, 0.05, 0.08], [x, k * h * 0.22, 0.055], o());
                }
            }
        }
        if self.flowers {
            b.cuboid("wood", "#a8643f", [w + 0.3, 0.17, 0.24], [0.0, -h / 2.0 - 0.16, 0.15], o());
            for i in 0..6 {
                let k = i as f64;
                let v = b.m.transform_point3(DVec3::new(-w / 2.0 - 0.02 + (k * (w + 0.04)) / 5.0, -h / 2.0 - 0.08, 0.17 + (i % 2) as f64 * 0.06));
                let id = [sprite::rose, sprite::buttercup, sprite::rose, sprite::daisy][i % 4];
                sprites.add([v.x + x0, v.y + y0, v.z + z0], id, 0.36, Sprite { delay: Some(2.3 + k * 0.05), sway: 0.5, ..Default::default() });
            }
        }
        b.m = DMat4::IDENTITY;
    }
}

/// La maison, son centre posé en `at`.
pub fn build(look: &mut Look, scene: &mut Scene, parent: NodeId, leaves: &mut Leaves, sprites: &mut Sprites, at: [f64; 3]) -> NodeId {
    let mut builder = Builder::new();
    let b = &mut builder;
    let mut r = Rng::new(3);
    let (w, d) = (HOUSE.w, HOUSE.d);
    let (x1, z1) = (w / 2.0, d / 2.0);
    let (h0, h1, rise) = (0.32, 2.25, 1.75);

    b.cuboid("stone", STONE, [w + 0.16, h0 + 0.5, d + 0.16], [0.0, h0 / 2.0 - 0.25, 0.0], o());
    b.cuboid("plaster", PLASTER, [w, h1 - h0, d], [0.0, (h0 + h1) / 2.0, 0.0], o());
    for s in SIDES {
        let (a, c) = (DVec3::new(s * x1, h1, -z1), DVec3::new(s * x1, h1, z1));
        let t = DVec3::new(s * x1, h1 + rise, 0.0);
        b.add(&Geo::triangles(&if s > 0.0 { [c, a, t] } else { [a, c, t] }), "plaster", PLASTER, o());
    }

    // colombages
    let mut beam = |size, p, o| {
        b.cuboid("wood", TIMBER, size, p, o);
    };
    for x in [-x1, x1] {
        for z in [-z1, z1] {
            beam([0.2, h1 - h0, 0.2], [x, (h0 + h1) / 2.0, z], upright());
        }
    }
    for z in [-z1, z1] {
        beam([w + 0.2, 0.17, 0.12], [0.0, h1 - 0.08, z], o());
        beam([w + 0.12, 0.13, 0.1], [0.0, h0 + 0.05, z], o());
    }
    for x in [-x1, x1] {
        beam([0.12, 0.18, d + 0.2], [x, h1 - 0.03, 0.0], o());
        beam([0.1, 0.13, d + 0.1], [x, h0 + 0.05, 0.0], o());
        beam([0.1, rise - 0.25, 0.15], [x, h1 + rise / 2.0 - 0.1, 0.0], upright());
        beam([0.1, 0.13, d * 0.52], [x, h1 + 0.78, 0.0], o());
        for s in SIDES {
            beam([0.1, 0.95, 0.12], [x, h0 + 0.5, s * (z1 - 0.42)], Opts { r: [s * -0.72, 0.0, 0.0], ..upright() });
        }
    }

    // toit : tuiles qui se chevauchent, rang par rang
    let run = z1 + 0.42;
    let len = run.hypot(rise * (run / z1));
    let ang = rise.atan2(z1);
    let (rows, over) = (9.0, 0.36);
    let ridge = h1 + rise + 0.1;
    let (sa, ca) = ang.sin_cos();
    for s in SIDES {
        b.cuboid("flat", "#5e2d33", [w + over * 2.0 - 0.08, 0.1, len], [0.0, ridge - (sa * len) / 2.0 - 0.05, (s * ca * len) / 2.0], rot([s * ang, 0.0, 0.0]));
        for i in 0..rows as usize {
            let row = i as f64;
            let along = (row + 0.52) * (len / rows);
            let n = 15;
            let tw = (w + over * 2.0) / n as f64;
            for j in 0..n {
                let x = -x1 - over + (j as f64 + 0.5 + if i % 2 == 1 { 0.25 } else { -0.25 }) * tw;
                let moss = noise(x * 1.1 + 5.0 + s * 9.0, row * 0.45) + (r.next() - 0.5) * 0.5 > 0.86;
                let c = if moss { ["#7c8a48", "#8f9c52"][r.index(2)] } else { TILES[(r.next() * r.next() * 5.0) as usize] };
                let lift = 0.055 + r.next() * 0.02;
                let p = [x, ridge - sa * along + ca * lift, s * (ca * along + sa * lift)];
                let turn = [s * (ang - 0.1), (r.next() - 0.5) * 0.05, 0.0];
                b.cuboid("tile", c, [tw * 1.01, 0.075, (len / rows) * 1.22], p, Opts { r: turn, k: 1.0 - (rows - row) * 0.008, ..o() });
            }
        }
    }
    for j in 0..11 {
        let p = [-x1 - over + 0.22 + j as f64 * 0.43, ridge + 0.03, 0.0];
        b.cyl("flat", if j % 2 == 1 { "#a8443c" } else { "#bb5040" }, [0.14, 0.14, 0.45], p, Opts { r: [0.0, 0.0, PI / 2.0], ..seg(6) });
    }
    for x in [-x1 - over + 0.03, x1 + over - 0.03] {
        for s in SIDES {
            b.cuboid("wood", TIMBER_L, [0.09, 0.2, len + 0.04], [x, ridge - (sa * len) / 2.0 - 0.03, (s * ca * len) / 2.0], rot([s * ang, 0.0, 0.0]));
        }
    }

    // cheminée
    b.cuboid("stone", STONE, [0.62, 2.1, 0.62], [1.05, h1 + 1.35, -0.72], o());
    b.cuboid("stone", "#8d8494", [0.78, 0.16, 0.78], [1.05, h1 + 2.42, -0.72], o());
    b.cyl("flat", "#c4694a", [0.17, 0.14, 0.28], [1.05, h1 + 2.62, -0.72], seg(8));

    let sill = 1.35;
    for win in [
        Window::new([0.62, sill, z1], 0.0, 0.95),
        Window::new([x1, sill, 0.35], PI / 2.0, 0.8),
        Window::small([x1, h1 + 0.4, 0.0], PI / 2.0),
        Window::new([-x1, sill, -0.3], -PI / 2.0, 0.7),
        Window::small([-x1, h1 + 0.4, 0.0], -PI / 2.0),
        Window::new([-0.95, sill, -z1], PI, 0.68),
        Window::new([0.75, sill, -z1], PI, 0.68),
    ] {
        win.build(b, sprites, at);
    }

    // porte, marches et porche
    let dx = -0.78;
    let lying = |n: usize| Opts { r: [PI / 2.0, 0.0, 0.0], ..seg(n) };
    b.cuboid("stone", "#8d8494", [0.98, 1.62, 0.12], [dx, h0 + 0.72, z1 + 0.01], o());
    b.cyl("stone", "#8d8494", [0.49, 0.49, 0.12], [dx, h0 + 1.45, z1 + 0.01], lying(14));
    b.cuboid("wood", "#3f8178", [0.74, 1.42, 0.12], [dx, h0 + 0.7, z1 + 0.05], upright());
    b.cyl("wood", "#3f8178", [0.37, 0.37, 0.12], [dx, h0 + 1.4, z1 + 0.05], lying(14));
    b.cyl("glow", glow_color("#ffd070", 1.5), [0.13, 0.13, 0.13], [dx, h0 + 1.3, z1 + 0.06], lying(10));
    b.cuboid("flat", "#ffcf5a", [0.08, 0.08, 0.08], [dx + 0.25, h0 + 0.68, z1 + 0.14], o());
    for y in [0.3, 1.05] {
        b.cuboid("flat", "#35595a", [0.5, 0.07, 0.05], [dx - 0.1, h0 + y, z1 + 0.12], o());
    }
    b.cuboid("stone", "#b5adb4", [1.25, 0.32, 0.5], [dx, 0.1, z1 + 0.3], o());
    b.cuboid("stone", "#a8a0aa", [1.5, 0.16, 0.42], [dx, 0.04, z1 + 0.66], o());
    let ph = h0 + 2.08;
    for s in SIDES {
        b.cuboid("wood", TIMBER_L, [0.1, 1.95, 0.1], [dx + s * 0.62, 1.12, z1 + 0.72], upright());
        for i in 0..4 {
            for j in 0..4 {
                let (i, j) = (i as f64, j as f64);
                let p = [dx + s * (0.12 + i * 0.2), ph + 0.36 - i * 0.145, z1 + 0.1 + j * 0.24];
                b.cuboid("tile", TILES[r.index(4)], [0.29, 0.07, 0.27], p, rot([0.0, 0.0, -s * 0.52]));
            }
        }
        b.cuboid("wood", TIMBER, [0.92, 0.1, 0.08], [dx + s * 0.38, ph + 0.13, z1 + 0.93], rot([0.0, 0.0, -s * 0.63]));
    }
    b.cuboid("wood", TIMBER, [1.34, 0.1, 0.1], [dx, ph - 0.03, z1 + 0.72], o());
    lantern(b, [dx + 0.84, 1.55, z1 + 0.24], 1.15);
    b.cuboid("flat", "#46364a", [0.05, 0.05, 0.22], [dx + 0.84, 1.78, z1 + 0.14], o());

    // tonneau de pluie et bois de chauffage
    let gx = x1 + 0.36;
    b.cyl("wood", "#a86f48", [0.23, 0.23, 0.62], [gx, 0.28, 1.1], Opts { turn: true, ..seg(10) });
    for y in [0.42, 0.14] {
        b.cyl("flat", "#5a5468", [0.25, 0.25, 0.06], [gx, y, 1.1], seg(10));
    }
    b.cyl("flat", "#3f9fb8", [0.19, 0.19, 0.02], [gx, 0.6, 1.1], seg(10));
    let log = Opts { r: [0.0, 0.0, PI / 2.0], ..seg(7) };
    for i in 0..4 {
        for j in 0..7 - i {
            let p = [x1 + 0.38, 0.1 + i as f64 * 0.17, -1.35 + j as f64 * 0.2 + i as f64 * 0.1];
            b.cyl("bark", "#9a6848", [0.1, 0.1, 0.5], p, log.clone());
            b.cyl("flat", if r.next() > 0.5 { "#ecc792" } else { "#dcb07c" }, [0.078, 0.078, 0.52], p, log.clone());
        }
    }

    let g = builder.build(look, scene, parent, "maison");
    scene.at(g, at[0], at[1], at[2]);

    // lierre sur deux coins et à l'arrière
    let mut ivy = |x: f64, y: f64, z: f64, nx: f64, nz: f64| {
        let leaf = Leaf { ramp: ramp::ivy, size: 0.36, sway: 0.25, delay: 2.0 + y * 0.35, ..Default::default() };
        leaves.add(DVec3::new(x + at[0], y + at[1], z + at[2]), DVec3::new(nx, 0.35, nz).normalize(), leaf);
    };
    for _ in 0..95 {
        let y = r.next() * 2.6;
        ivy(x1 + 0.09, y, -z1 + r.next().powf(1.4) * (1.35 - y * 0.35), 1.0, 0.1);
    }
    for _ in 0..45 {
        let y = r.next() * 2.2;
        ivy(-x1 + r.next().powf(1.5) * (0.7 - y * 0.15), y, z1 + 0.1, 0.1, 1.0);
    }
    for _ in 0..110 {
        let y = r.next() * 2.3;
        ivy(x1 - r.next() * (1.3 - (y - 1.0).abs() * 0.4), y, -z1 - 0.09, 0.0, -1.0);
    }
    g
}
