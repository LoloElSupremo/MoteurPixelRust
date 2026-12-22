//! Windmill Plains : une plaine à parcourir, bâtie comme une zone d'ARPG.
//!
//! Un campement où tout commence, une route qui mène au boss, et des détours qui valent le coup :
//! ferme, lac, cercle de pierres, cimetière, camp gobelin, tour en ruine, dragon, donjon.
//! Le plan est dans [`layout`] ; tout le reste le lit.

mod air;
mod flora;
mod folk;
pub mod ink;
mod kit;
mod layout;
mod places;
mod terrain;
mod textures;
mod truth;
mod walk;

use crate::garden::textures as garden;
use crate::zone::Ground;
use folk::{Folk, Hero};
use kit::{Chest, Kit, Waypoint};
use layout::*;
use pixel_engine::glam::DVec3;
use pixel_engine::pixel::builder::Builder;
use pixel_engine::pixel::foliage::{grass, Grass, Leaves, Sprites, GRASS_TONE};
use pixel_engine::pixel::Look as Materials;
use pixel_engine::scene::NodeId;
use ink::Mood;
use pixel_engine::world::{Growth, Lamp, Life, Light, Look, Meta, Solid, Stage, Tick, World};

const YAW: f64 = PI / 4.0;
pub const META: Meta = Meta {
    id: "plains",
    name: "Windmill Plains",
    tint: "#c8e07a",
    drawn: false,
    views: VIEWS,
    build: || build_as(None),
};
/// Ce qu'on vient voir : les mêmes lieux dans les trois versions.
const VIEWS: &[(&str, [f64; 6])] = &[
        ("camp", [YAW, 0.56, 0.95, 18.2, 0.8, 16.6]),
        ("bridge", [YAW, 0.56, 1.1, 1.6, 0.6, 5.0]),
        ("crossroads", [YAW, 0.56, 1.1, 0.0, 0.6, 0.0]),
        ("farm", [YAW, 0.56, 0.9, -14.0, 1.4, 1.6]),
        ("lake", [YAW, 0.56, 1.0, -18.6, 0.0, 14.4]),
        ("circle", [YAW, 0.56, 1.2, -4.5, 1.4, 20.6]),
        ("graves", [YAW, 0.56, 1.2, -18.4, 0.8, 22.6]),
        ("slimes", [YAW, 0.56, 1.2, 9.4, 0.4, -2.4]),
        ("ruins", [YAW, 0.56, 1.2, 4.6, 0.8, 22.8]),
        ("ford", [YAW, 0.56, 1.0, 20.6, 0.0, -2.6]),
        ("goblins", [YAW, 0.56, 1.0, 14.6, 0.8, -13.6]),
        ("tower", [YAW, 0.56, 1.1, 21.4, 2.6, -22.0]),
        ("bones", [YAW, 0.56, 1.2, 6.4, 0.9, -20.8]),
        ("dungeon", [YAW, 0.56, 1.1, -6.0, 1.0, -19.6]),
        ("arena", [YAW, 0.56, 0.85, -17.8, 3.4, -17.8]),
        ("portal", [YAW, 0.56, 1.3, -23.6, 4.4, -23.6]),
        ("map", [YAW, 0.62, 0.26, 0.0, 0.0, 0.0]),
];

struct Plains {
    ground: Ground,
    hero: Hero,
    folk: Folk,
    slab: [NodeId; 2],
    water: NodeId,
    grown: Vec<(NodeId, f64)>,
    flames: Vec<NodeId>,
    flags: Vec<(NodeId, f64)>,
    /// Coffres et bornes, et ce qu'il en est de chacun, de 0 (fermé, éteint) à 1.
    chests: Vec<(Chest, f64)>,
    waypoints: Vec<(Waypoint, f64)>,
    moving: places::Moving,
    /// Lampes de la version dessinée, qui les fait trembler elle-même.
    lamps: Vec<Lamp>,
}

fn pixel_look() -> Look {
    Look::Pixel(Light {
        key: ("#ffd9a0", 4.1),
        rim: ("#ff8fa8", 0.55),
        fill: ("#aab4ff", 1.0),
        sky: "#9fb4ff",
        earth: "#8f6a78",
        sky_power: 1.4,
        rays: ["#ffc47c", "#ffefc8"],
        pool: [3.4, 2.7, 1.9],
    })
}
/// Bâtit la plaine : en pixel art, ou à l'encre selon l'humeur.
fn build_as(mood: Option<Mood>) -> World {
    let style = mood.map(ink::palette::style);
    let mut stage = Stage::new(style.clone().map_or_else(pixel_look, Look::Drawn));
    stage.zone = Some(R);
    let (s, root) = (&mut stage.scene, stage.root);
    let m = &mut Materials::new();
    m.redraw = mood.map(ink::palette::redraw);
    let dead = mood == Some(Mood::Dark);
    let mut leaves = Leaves::new(&textures::ramps());
    let mut small = Sprites::new(garden::sprite_texture(), 0.0);
    let mut own = Sprites::new(textures::sprite_texture(), 0.0);
    let mut wheat = Sprites::new(textures::sprite_texture(), 0.12);
    leaves.noted = mood.is_some();
    (wheat.tile, wheat.shadow) = (Some(flora::TILE), false);
    (leaves.tile, small.tile, own.tile) = (Some(flora::TILE), Some(flora::TILE), Some(flora::TILE));

    // --- la nature
    let wild = flora::scatter();
    let mut shade = Field::new(|_, _| 0.0);
    wild.shade(&mut shade);
    let painted = mood.is_none().then(|| textures::ground_texture(&shade));
    let (slab, water) = match (mood, &painted) {
        (Some(mood), _) => {
            let plans = ink::ground::plans(&shade);
            ([ink::ground::slab(m, s, root, mood), ink::ground::ground(m, s, root, &plans, mood)], ink::ground::water(m, s, root, &plans[0], mood))
        }
        (None, painted) => {
            let painted = painted.as_ref().expect("sol peint");
            ([terrain::slab(m, s, root, &mut leaves, &mut small), terrain::ground(s, root, painted)], terrain::water(s, root))
        }
    };
    let mut woods = wild.build(m, s, root, &mut leaves, dead);
    flora::sow(&mut leaves, &mut small, &mut own, &mut wheat);
    let mut b = Builder::new();
    flora::lilies(&mut b, &mut small);
    woods.push((b.build(m, s, root, "nénuphars"), 2.4));

    // --- les lieux et leurs habitants
    let mut kit = Kit::new(m, s, root);
    kit.mood = mood;
    kit.blocks.extend(wild.blocks());
    let moving = places::build(&mut kit, &mut leaves, &mut small);
    kit.lined(true);
    let folk = Folk::new(&mut kit);
    // la sorcière en a un aussi
    let Kit { blocks, lamps, plumes, mut glints, mut grown, flames, flags, chests, waypoints, .. } = kit;
    grown.append(&mut woods);
    let hero = Hero::new(m, s, root, dead);
    // reflets sur l'eau et cristaux de la tranche
    glints.extend([
        air::Glints(26, "#fffbe0", [LAKE_MID[0], WATER_Y + 0.05, LAKE_MID[1]], [4.4, 0.0, 3.6]),
        air::Glints(14, "#fffbe0", [9.5, WATER_Y + 0.05, 1.6], [3.0, 0.0, 0.6]),
        air::Glints(12, "#c8fbff", [R - 0.2, POOL_Y + 0.8, FALL_Z], [0.2, 0.7, 1.9]),
        air::Glints(12, "#e6c8ff", [-6.5, -2.4, R - 0.3], [2.2, 0.7, 0.3]),
    ]);

    let air = if let (Some(mood), Some(st)) = (mood, &style) {
        ink::plants::woods(s, root, &wild.trees, &leaves, mood);
        ink::plants::flowers(s, root, &small, [&own, &wheat], mood);
        ink::plants::grass(s, root, mood);
        ink::air::build(s, root, st, mood, &plumes, &glints)
    } else {
        let ground = painted.expect("sol peint");
        grass(m, s, root, Grass { ground, height: &height, bare: &flora::bare, tone: GRASS_TONE, size: 1.0, half: R, tile: Some(flora::TILE) });
        leaves.build(m, s, root);
        small.build(s, root);
        own.build(s, root);
        wheat.build(s, root);
        air::build(s, root, &plumes, &glints)
    };
    stage.air = vec![air];
    let mut lamps = lamps;
    lamps.extend(terrain::lamps());
    if let Some(mood) = mood {
        lamps = lamps.into_iter().map(|l| ink::palette::lamp(l, mood)).collect();
    } else {
        stage.lamps = std::mem::take(&mut lamps);
    }
    stage.solids = vec![Solid::Cuboid([-R, -H, -R], [R, 0.12, R]), Solid::Ball([-22.0, -10.0, -22.0], 18.0)];

    let fresh = |v: Vec<Chest>| v.into_iter().map(|c| (c, 0.0)).collect();
    let life = Plains {
        ground: walk::ground(&blocks),
        hero,
        folk,
        slab,
        water,
        grown,
        flames,
        flags,
        chests: fresh(chests),
        waypoints: waypoints.into_iter().map(|w| (w, 0.0)).collect(),
        moving,
        lamps,
    };
    World { stage, life: Box::new(life) }
}

impl Life for Plains {
    fn grow(&mut self, stage: &mut Stage, g: &Growth) {
        let s = &mut stage.scene;
        for n in self.slab {
            g.block(s, n);
        }
        g.after(s, self.water, 1.15);
        for &(node, delay) in &self.grown {
            g.sprout(s, node, delay);
        }
        self.folk.show(s, g.0 > 3.0);
    }

    fn update(&mut self, stage: &mut Stage, t: &Tick) {
        let s = &mut stage.scene;
        let time = t.time;
        if !self.lamps.is_empty() {
            // le rendu dessiné ne fait pas trembler les lampes : c'est ici
            let on = smooth(2.0, 3.2, t.age);
            stage.lamps.clear();
            stage.lamps.extend(self.lamps.iter().enumerate().map(|(i, l)| {
                let k = i as f64 * 1.7;
                let fire = (time * 9.0 + k).sin() * 0.04 + (time * 14.3 + k * 2.0).sin() * 0.03;
                Lamp { power: l.power * on * (1.0 + fire), ..*l }
            }));
        }
        self.hero.update(s, &self.ground, time, t.dt, t.age);
        let at = self.hero.walker.at;
        self.folk.update(s, &self.ground, at, time, t.dt);

        // le héros ouvre les coffres et éveille les bornes en s'approchant
        let ease = |v: &mut f64, on: bool, k: f64| *v += (if on { 1.0 } else { 0.0 } - *v) * (1.0 - (-k * t.dt).exp());
        let near = |p: [f64; 2], r: f64| (p[0] - at[0]).hypot(p[1] - at[1]) < r;
        for (c, open) in &mut self.chests {
            ease(open, near(c.at, 1.5) || *open > 0.5, 6.0);
            s.turn(c.lid, -1.9 * *open, 0.0, 0.0);
            s[c.gold].visible = *open > 0.1;
        }
        for (w, lit) in &mut self.waypoints {
            ease(lit, near(w.at, 1.7) || *lit > 0.5, 3.0);
            let k = *lit;
            s.at(w.gem, 0.0, lerp(0.75, 1.25, k) + (time * 1.7).sin() * 0.07, 0.0).turn(w.gem, 0.0, time * lerp(0.4, 1.5, k), 0.0);
            s[w.gem].scale = DVec3::splat(lerp(0.75, 1.1, k));
            s.turn(w.ring, 0.0, -time * lerp(0.15, 0.8, k), 0.0);
        }

        s.turn(self.moving.sails, 0.0, 0.0, -time * 0.55);
        s.at(self.moving.altar, 0.0, 1.62 + (time * 1.2).sin() * 0.09, 0.0).turn(self.moving.altar, 0.0, time * 0.7, 0.0);
        s.turn(self.moving.portal, 0.0, 0.0, (time * 0.6).sin() * 0.05);
        for (i, &f) in self.flames.iter().enumerate() {
            let k = i as f64 * 1.7;
            // trois sinus sans rapport entre eux : la flamme ne se répète pas
            let h = 1.0 + (time * 11.0 + k).sin() * 0.12 + (time * 17.3 + k * 2.0).sin() * 0.09 + (time * 5.1 + k).sin() * 0.06;
            s.turn(f, 0.0, (time * 3.0 + k).sin() * 0.5, (time * 7.0 + k).sin() * 0.07);
            s[f].scale = DVec3::new(2.0 - h, h, 2.0 - h);
        }
        for (i, &(f, yaw)) in self.flags.iter().enumerate() {
            let k = time * 2.4 + i as f64 * 1.9;
            s.turn(f, k.cos() * 0.06, yaw + k.sin() * 0.22 + (k * 2.3).sin() * 0.08, (k * 1.3).sin() * 0.05);
        }
    }

    fn hero(&self) -> Option<DVec3> {
        Some(self.hero.walker.feet())
    }
    fn go(&mut self, origin: DVec3, dir: DVec3) {
        if let Some(to) = self.ground.hit(origin, dir) {
            self.hero.walker.go(&self.ground, to);
        }
    }
    fn walk(&mut self, dir: [f64; 2]) {
        self.hero.walker.keys = dir;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout ce qu'on voit de la carte se rejoint à pied depuis le départ.
    #[test]
    fn every_place_can_be_reached() {
        let mut stage = build_as(None);
        let life = &mut *stage.life;
        stage.stage.scene.at(stage.stage.root, 0.0, 0.0, 0.0);
        let places = SITES.iter().map(|s| [s.x, s.z]).chain(WAYPOINTS).chain([PORTAL, [-20.6, 16.0], cliff(DUNGEON, 2.0)]);
        for [x, z] in places {
            // un clic vu de haut, puis le temps d'y aller
            life.go(DVec3::new(x, 40.0, z), DVec3::NEG_Y);
            for i in 0..1400 {
                life.update(&mut stage.stage, &Tick { time: i as f64 * 0.05, dt: 0.05, age: 20.0, bob: 0.0, yaw: 0.0, held: false });
            }
            let at = life.hero().unwrap();
            let d = (at.x - x).hypot(at.z - z);
            assert!(d < 2.6, "arrêtée à {d:.1} de {x:.1} {z:.1}, en {:.1} {:.1}", at.x, at.z);
        }
    }
}
