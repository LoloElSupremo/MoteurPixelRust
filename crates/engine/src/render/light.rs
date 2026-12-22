//! Le soleil et les données communes à une image.

use super::{Cut, FrameData, LampData, Shot};
use crate::color::Color;
use crate::math::clamp;
use crate::view::{ortho, Camera};
use crate::world::{Lamp, Light, Look, Stage, MAX_LAMPS};
use glam::{DMat4, DVec3};

/// Un objet à ombre portée : direction, vue et taille de la carte.
pub struct Sun {
    pub dir: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    pub map: u32,
    view: DMat4,
    proj: DMat4,
    bias: f64,
    normal_bias: f64,
    /// Demi-largeur couverte par la carte d'ombre.
    pub half: f64,
}

/// Le soleil appartient au bloc, pas au regard : les ombres restent en place quand le modèle tourne.
fn block_sun() -> DVec3 {
    let (s, c) = std::f64::consts::FRAC_PI_4.sin_cos();
    (DVec3::new(0.0, 0.9, 0.0) + DVec3::new(c, 0.0, -s) * -0.8 + DVec3::new(s, 0.0, c) * 0.16).normalize()
}
fn look(from: DVec3, to: DVec3) -> DMat4 {
    let z = (from - to).normalize();
    let x = DVec3::Y.cross(z).normalize();
    DMat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), from.extend(1.0)).inverse()
}

impl Sun {
    /// Vue du soleil.
    pub fn eye(&self) -> DMat4 {
        self.view
    }
    pub fn new(stage: Option<&Stage>, camera: &Camera) -> Self {
        let (dir, view, proj, map, bias, normal_bias, half) = match stage.and_then(|s| s.drawn().map(|st| (s, st))) {
            Some((stage, st)) if stage.zone.is_none() => {
                // il flotte avec le bloc, sinon les marches de la carte d'ombre rampent dessus
                let dir = st.sun_dir();
                let root = &stage.scene[stage.root];
                let place = DMat4::from_rotation_translation(root.rotation, root.position);
                let to = DVec3::new(1.2, -2.2, -1.2);
                let from = place.transform_point3(to + dir * 30.0 * st.wide);
                let half = 13.0 * st.wide;
                (dir, look(from, place.transform_point3(to)), ortho(half, half, 1.0, 70.0), 3072, -0.0012, 0.035, half)
            }
            drawn if stage.is_some_and(|s| s.zone.is_some()) => {
                // la carte suit le regard, par texels entiers : le bord des ombres ne grouille pas
                const MAP: u32 = 4096;
                // la perspective montre plus de sol au loin
                let (dir, more) = drawn.map_or((block_sun(), 1.0), |(_, st)| (st.sun_dir(), 1.15));
                let ground = camera.half[0].hypot(camera.half[1] / camera.dir.y.max(0.2)) * more;
                let whole = stage.and_then(|s| s.zone).unwrap_or(0.0) * 1.42 + 3.0;
                let half = [12.0, 17.0, 24.0, 34.0].into_iter().find(|h| *h > ground + 1.5).unwrap_or(whole).min(whole);
                let texel = half * 2.0 / MAP as f64;
                let right = DVec3::Y.cross(dir).normalize();
                let up = dir.cross(right).normalize();
                let snap = |axis: DVec3| axis * ((camera.focus.dot(axis) / texel).round() * texel);
                let to = snap(right) + snap(up);
                let soft = (half / 17.0).max(1.0);
                (dir, look(to + dir * 100.0, to), ortho(half, half, 1.0, 200.0), MAP, -0.03 * soft / 199.0, 0.03 * soft, half)
            }
            _ => {
                let dir = block_sun();
                let to = DVec3::new(0.0, -0.5, 0.0);
                (dir, look(to + dir * 25.0, to), ortho(10.0, 10.0, 1.0, 50.0), 2048, -0.0006, 0.03, 10.0)
            }
        };
        let right = DVec3::Y.cross(dir).normalize();
        Self { dir, right, up: dir.cross(right).normalize(), map, view, proj, bias, normal_bias, half }
    }
}

fn v4(v: DVec3, w: f64) -> [f32; 4] {
    [v.x as f32, v.y as f32, v.z as f32, w as f32]
}
fn c4(c: &str, k: f64, w: f64) -> [f32; 4] {
    let [r, g, b] = Color::from(c).times(k).f32();
    [r, g, b, w as f32]
}

/// Les six lampes à allumer : numéro, lampe, force. Dans une grande zone, ce sont les plus proches
/// du regard ; celle qui va céder sa place s'éteint en douceur.
fn nearest<'a>(stage: Option<&'a Stage>, c: &Camera) -> Vec<(usize, &'a Lamp, f64)> {
    let Some(stage) = stage else { return vec![] };
    let mut all: Vec<_> = stage.lamps.iter().enumerate().map(|(i, l)| (i, l, 1.0)).collect();
    if all.len() > MAX_LAMPS {
        let far = |l: &Lamp| DVec3::from(l.at).distance(c.focus);
        all.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        let next = far(all[MAX_LAMPS].1);
        for l in &mut all {
            l.2 = clamp((next - far(l.1)) / 3.0, 0.0, 1.0);
        }
    }
    all.truncate(MAX_LAMPS);
    all
}

/// Données de l'image, puis celles de la passe d'ombre.
pub fn frame(stage: Option<&Stage>, shot: &Shot, sun: &Sun, w: u32, h: u32) -> (FrameData, FrameData) {
    let c = &shot.camera;
    let to_map = DMat4::from_translation(DVec3::new(0.5, 0.5, 0.0)) * DMat4::from_scale(DVec3::new(0.5, 0.5, 1.0)) * sun.proj * sun.view;
    let dark = Light::default();
    let light = match stage.map(|s| &s.look) {
        Some(Look::Pixel(l)) => l,
        _ => &dark,
    };
    let drawn = stage.and_then(Stage::drawn);
    // plus de lumière du regard quand on voit les côtés à l'ombre
    let fill = light.fill.1 * (0.95 - 0.45 * (c.dir.x * sun.dir.x + c.dir.z * sun.dir.z));
    let cut = match shot.cut {
        Cut::No => 0.0,
        Cut::Block => 1.0,
        Cut::Shade => 2.0,
    };
    let mut lamps = [LampData { at: [0.0, -99.0, 0.0, 1.0], color: [0.0; 4] }; 6];
    for (i, (n, l, near)) in nearest(stage, c).into_iter().enumerate() {
        let at = v4(l.at.into(), l.reach);
        let k = n as f64;
        let flicker = 1.0 + (shot.time * 7.0 + k * 2.0).sin() * 0.035 + (shot.time * 2.3 + k).sin() * 0.06;
        lamps[i] = match drawn {
            Some(_) => LampData { at, color: c4(l.color, 1.0, l.power * shot.lamps * near) },
            None => LampData { at, color: c4(l.color, l.power * clamp((shot.age - 2.2) / 0.8, 0.0, 1.0) * shot.lamps * flicker * near, 0.0) },
        };
    }
    // l'encre s'affine quand on approche
    // dans une grande zone, il épaissit aussi de loin
    let least = if stage.is_some_and(|s| s.zone.is_some()) { 0.4 } else { 0.8 };
    let px = drawn.map_or(c.px, |st| st.ink / c.zoom.max(least).powf(0.6));
    let half_x = if drawn.is_some() { c.yaw } else { c.half[0] };
    let f = FrameData {
        view: c.view.as_mat4(),
        proj: c.proj.as_mat4(),
        camera: DMat4::from_cols(c.right.extend(0.0), c.up.extend(0.0), c.dir.extend(0.0), c.position.extend(1.0)).as_mat4(),
        shadow: to_map.as_mat4(),
        // les mouvements commencent à 40 s : au départ, tout est déjà en train de bouger
        sun: v4(sun.dir, shot.time + 40.0),
        sun_right: v4(sun.right, px),
        sun_up: v4(sun.up, shot.age),
        key: c4(light.key.0, light.key.1, sun.bias),
        rim_dir: v4(DVec3::new(-sun.dir.x, 0.25, -sun.dir.z).normalize(), sun.normal_bias),
        rim: c4(light.rim.0, light.rim.1, sun.half * 2.0),
        fill_dir: v4((c.dir + c.right * 0.5).normalize(), 0.0),
        fill: c4(light.fill.0, fill, 0.0),
        sky: c4(light.sky, light.sky_power, 0.0),
        earth: c4(light.earth, light.sky_power, 0.0),
        ray_dim: c4(light.rays[0], 1.0, c.floor),
        ray_lit: c4(light.rays[1], 1.0, shot.show),
        pool: v4(light.pool.into(), 0.0),
        half: [half_x as f32, c.half[1] as f32, w as f32, h as f32],
        lens: [c.near as f32, c.far as f32, cut, shot.show as f32],
        lamps,
    };
    let from = sun.view.inverse();
    let s = FrameData { view: sun.view.as_mat4(), proj: sun.proj.as_mat4(), camera: from.as_mat4(), ..f };
    (f, s)
}
