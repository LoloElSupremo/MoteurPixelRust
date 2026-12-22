//! Style et couleurs des deux humeurs.

use super::Mood;
use crate::plains::layout::*;
use pixel_engine::cel::redraw::Redraw;
use pixel_engine::cel::{Air, Look, Style};
use pixel_engine::color::{hex, Color};
use pixel_engine::texture::{Format, Level, Texture, TextureRef};
use pixel_engine::world::Lamp;
use std::sync::Arc;

pub fn style(mood: Mood) -> Style {
    let base = Style { size: R, wide: R / S, below: 6.5, hover: 0.0, middle: 0.0, pitch: 0.56, pool: 1.4, ..Style::default() };
    match mood {
        Mood::Bright => Style {
            key: "#fff0d6",
            sun: [-0.36, 0.64, 0.66],
            beams: 0.3,
            soul: ["#ffd98a", "#fff6da"],
            air: Some(Air { ray: ("#ffdea6", 1.75), open: 0.46, mist: ("#d9cfe6", 0.026, 0.7), veil: 0.011, lamps: 1.3, halo: 0.75, emit: 1.5, grade: [0.006, 1.06, 1.1, 0.8] }),
            ..base
        },
        Mood::Dark => Style {
            ink: 0.038,
            ink_color: "#020204",
            ramp: [0.2, 0.05, 0.86],
            tint: "#2b3046",
            key: "#dbe6fb",
            fill: "#1b2036",
            light: 0.1,
            paint: 0.34,
            rim: ("#9db4e0", 0.5),
            glow: 1.5,
            sun: [-0.7, 0.6, -0.08],
            beams: 0.16,
            pool: 0.8,
            hatch: [190.0, 0.36],
            line: ("#cfd3dc", 0.032),
            soul: ["#ff7a3a", "#ffd0a0"],
            air: Some(Air { ray: ("#a9bfe6", 1.2), open: 0.4, mist: ("#4c5870", 0.1, 0.6), veil: 0.015, lamps: 1.6, halo: 1.0, emit: 1.7, grade: [0.013, 1.08, 1.02, 0.4] }),
            ..base
        },
    }
}

/// Les couleurs de Whale Bay : tout s'en rapproche.
const BAY: [&str; 27] = [
    "#f2cf96", "#c99a6a", "#8db56a", "#6d9a58", "#b9a4a0", "#8d7f92", "#fff4e2", "#d8473f", "#33283f", "#575a72", "#94603f", "#6d4433", "#c08a57", "#4f7fb0",
    "#ffc23d", "#f0b48a", "#2596c4", "#5fcbe0", "#ee6a48", "#ffcf55", "#5d5984", "#94748a", "#cf9270", "#e6be88", "#a86a86", "#7d77a4", "#e88f9c",
];
/// À quel point une couleur rejoint la palette.
const PULL: f64 = 0.62;

fn luma(c: Color) -> f64 {
    c.r * 0.2126 + c.g * 0.7152 + c.b * 0.0722
}
/// Couleur telle que l'œil la compare.
fn seen(c: Color) -> [f64; 3] {
    [c.r, c.g, c.b].map(|v| v.max(0.0).sqrt())
}
pub fn bright(c: Color, glow: bool) -> Color {
    if glow {
        return c;
    }
    let a = seen(c);
    let far = |k: Color| {
        let b = seen(k);
        let (la, lb) = ((a[0] + a[1] + a[2]) / 3.0, (b[0] + b[1] + b[2]) / 3.0);
        // la teinte compte plus que la clarté
        (la - lb).powi(2) + [0, 1, 2].map(|i| ((a[i] - la) - (b[i] - lb)).powi(2)).iter().sum::<f64>() * 2.5
    };
    let near = BAY.map(Color::from).into_iter().min_by(|x, y| far(*x).total_cmp(&far(*y))).unwrap();
    c.lerp(near, PULL)
}
/// Cendre, os et fer : il ne reste de couleur que dans le sang et le feu.
pub fn dark(c: Color, glow: bool) -> Color {
    let l = luma(c);
    if glow {
        // les feux restent chauds ; toute autre magie devient un froid pâle
        let warm = c.r > c.b * 1.3;
        return if warm { c.lerp(Color::from("#ff6a24"), 0.35) } else { c.lerp(Color::from("#7fd6d0"), 0.55).times(0.8) };
    }
    let grey = Color::from("#a7adbd").times(l / luma(Color::from("#a7adbd")));
    let blood = c.r > c.g * 3.2 && c.r > c.b * 2.4;
    if blood {
        return c.lerp(Color::from("#8f1414"), 0.6).times(0.62);
    }
    // les clairs gardent leur éclat d'os, les moyens tombent dans le noir
    let k = 0.13 + 0.55 * l.powf(0.8);
    c.lerp(grey, 0.62).times(k)
}
pub fn grade(mood: Mood) -> fn(Color, bool) -> Color {
    match mood {
        Mood::Bright => bright,
        Mood::Dark => dark,
    }
}
pub fn redraw(mood: Mood) -> Redraw {
    Redraw { look: Look::default(), grade: Box::new(grade(mood)), lined: false }
}

/// Une couleur par matière du sol, dans l'ordre que lit `shaders/terrain.wgsl`.
#[rustfmt::skip]
const GROUND: [[&str; 2]; 28] = [
    // herbe : tache sombre, ton, clair, puis les deux tons secs
    ["#6d9a58", "#0e100f"], ["#8db56a", "#181b18"], ["#a9c87a", "#232620"], ["#c9bd76", "#282520"], ["#dfcf8c", "#332e27"],
    // route : tassée, bord, ornière, caillou
    ["#eac48c", "#5a4f49"], ["#d3a671", "#3a3231"], ["#c08f60", "#1a1717"], ["#fbe3b6", "#5a5350"],
    // champ
    ["#a87450", "#231c1b"], ["#8f5e44", "#151112"],
    // rive : sable, sable mouillé, vase
    ["#f2cf96", "#35333a"], ["#c99a6a", "#1e1e26"], ["#4b8f9e", "#0a0c12"],
    // dalles : trois tons, joint
    ["#d9c3ae", "#4a4a55"], ["#c4aaa0", "#3a3a46"], ["#ecdcc4", "#5e5e69"], ["#7d6a80", "#0b0b10"],
    // étoile de l'arène
    ["#ffcf55", "#c0281c"],
    // falaise : quatre strates et la fissure
    ["#cf9270", "#2c2b36"], ["#b57c78", "#201f29"], ["#e6be88", "#3d3c48"], ["#94748a", "#15141c"], ["#5d5984", "#050508"],
    // ombre sous les arbres, et mousse des dalles
    ["#5c8656", "#0f1012"], ["#9dba74", "#1d201d"],
    // fleurs semées au loin
    ["#fff4e2", "#6b6a70"], ["#ee6a48", "#5c1414"],
];
pub fn ground(mood: Mood) -> TextureRef {
    let bytes = GROUND.iter().flat_map(|c| hex(c[mood as usize]).map(|v| v.round() as u8).into_iter().chain([255])).collect();
    Arc::new(Texture { levels: vec![Level { w: GROUND.len() as u32, h: 1, bytes }], format: Format::Srgb, repeat: false, smooth: false })
}

/// Une lampe du pixel art, réglée pour les anneaux du rendu dessiné.
pub fn lamp(l: Lamp, mood: Mood) -> Lamp {
    let warm = Color::from(l.color);
    let color = match mood {
        Mood::Bright => l.color,
        Mood::Dark if warm.r > warm.b * 1.3 => "#ff8a3c",
        Mood::Dark => "#6fc4c4",
    };
    Lamp { color, power: clamp(l.power / 8.0, 0.55, 0.95), reach: l.reach * 0.95, ..l }
}
