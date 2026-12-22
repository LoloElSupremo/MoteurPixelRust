//! Scorpion Sands : un désert à parcourir, bâti comme une zone d'ARPG et dessiné comme Whale Bay.
//!
//! Le camp de la caravane, une piste qui mène à la pyramide et à sa gardienne, et des détours qui
//! valent le coup : ville fortifiée, oasis, navire échoué, ossements, défilé, phare, pillards, colosse.
//! Le plan est dans [`layout`] ; tout le reste le lit.

mod flora;
mod folk;
mod kit;
mod layout;
mod places;
mod terrain;
mod walk;

use crate::zone::Ground;
use folk::{Folk, Hero};
use kit::{Chest, Kit, Waypoint};
use layout::*;
use pixel_engine::cel::Look as Materials;
use pixel_engine::cel::{flies, Flies};
use pixel_engine::glam::DVec3;
use pixel_engine::scene::{NodeId, Scene};
use pixel_engine::world::{Growth, Lamp, Life, Look, Meta, Solid, Stage, Tick, World};

const YAW: f64 = PI / 4.0;
pub const META: Meta = Meta {
    id: "desert",
    name: "Scorpion Sands",
    tint: "#ffc46b",
    drawn: true,
    views: &[
        ("camp", [YAW, 0.56, 1.0, 20.2, 0.8, 16.0]),
        ("crossroads", [YAW, 0.56, 1.1, 2.6, 0.8, 1.4]),
        ("oasis", [YAW, 0.56, 1.05, -2.6, 0.4, 12.0]),
        ("town", [YAW, 0.56, 0.95, -17.6, 1.0, 17.2]),
        ("ship", [YAW, 0.56, 1.2, -2.4, 0.8, 23.0]),
        ("nest", [YAW, 0.56, 1.2, 7.4, 0.6, 22.6]),
        ("bones", [YAW, 0.56, 1.1, -21.6, 0.9, 3.6]),
        ("dunes", [YAW, 0.56, 1.0, -11.6, 1.4, 1.0]),
        ("gorge", [YAW, 0.56, 1.0, 16.4, 1.2, -5.6]),
        ("lighthouse", [YAW, 0.56, 0.95, 19.6, 4.2, -20.6]),
        ("bandits", [YAW, 0.56, 1.1, 9.4, 0.8, -20.8]),
        ("colossus", [YAW, 0.56, 1.1, 0.0, 1.2, -18.8]),
        ("avenue", [YAW, 0.56, 1.0, -8.0, 0.8, -8.0]),
        ("arena", [YAW, 0.56, 0.9, -15.8, 3.8, -15.8]),
        ("pyramid", [YAW, 0.56, 0.85, -20.4, 5.4, -20.4]),
        ("map", [YAW, 0.62, 0.29, 0.0, 0.0, 0.0]),
    ],
    build,
};

struct Desert {
    ground: Ground,
    hero: Hero,
    folk: Folk,
    slab: [NodeId; 2],
    water: NodeId,
    grown: Vec<(NodeId, f64)>,
    flags: Vec<(NodeId, f64)>,
    lamps: Vec<Lamp>,
    smokes: Vec<[f64; 3]>,
    /// Coffres et bornes, et ce qu'il en est de chacun, de 0 (fermé, éteint) à 1.
    chests: Vec<(Chest, f64)>,
    waypoints: Vec<(Waypoint, f64)>,
    moving: places::Moving,
}

fn build() -> World {
    let st = style();
    let mut stage = Stage::new(Look::Drawn(st.clone()));
    stage.zone = Some(R);
    let (s, root) = (&mut stage.scene, stage.root);
    let m = &Materials::default();
    let plan = terrain::plan();
    let slab = [terrain::slab(m, s, root), terrain::ground(m, s, root, &plan)];
    let water = terrain::water(s, root, &plan);

    // les plantes viennent après les lieux, et poussent là où il reste de la place
    let mut kit = Kit::new(m, s, root);
    let moving = places::build(&mut kit);
    let folk = Folk::new(&mut kit);
    flora::sow(&mut kit);
    let hero = Hero::new(&mut kit);
    let Kit { blocks, lamps, smokes, grown, flags, chests, waypoints, .. } = kit;
    flies(s, Scene::ROOT, &st, Flies { n: 90, near: 1.0, far: R * 0.95, low: 0.4, tall: 5.0, size: 0.05 });
    stage.solids = vec![Solid::Cuboid([-R, -H, -R], [R, 0.12, R]), Solid::Ball([-22.0, -10.0, -22.0], 18.0)];

    let life = Desert {
        ground: walk::ground(&blocks),
        hero,
        folk,
        slab,
        water,
        grown,
        flags,
        lamps,
        smokes,
        chests: chests.into_iter().map(|c| (c, 0.0)).collect(),
        waypoints: waypoints.into_iter().map(|w| (w, 0.0)).collect(),
        moving,
    };
    World { stage, life: Box::new(life) }
}

impl Life for Desert {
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
        let time = t.time;
        self.folk.update(stage, &self.ground, &mut self.hero, &self.smokes, t);
        let at = self.hero.walker.at;

        // les feux tremblent un peu ; les lampes s'allument à la fin de l'intro
        let on = smooth(2.0, 3.2, t.age);
        stage.lamps.clear();
        stage.lamps.extend(self.lamps.iter().enumerate().map(|(i, l)| {
            let k = i as f64 * 1.7;
            let fire = (time * 9.0 + k).sin() * 0.04 + (time * 14.3 + k * 2.0).sin() * 0.03;
            Lamp { power: l.power * on * (1.0 + fire), ..*l }
        }));

        let s = &mut stage.scene;
        // l'héroïne ouvre les coffres et éveille les bornes en s'approchant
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
            s.at(w.gem, 0.0, lerp(0.85, 1.35, k) + (time * 1.7).sin() * 0.07, 0.0).turn(w.gem, 0.0, time * lerp(0.4, 1.5, k), 0.0);
            s[w.gem].scale = DVec3::splat(lerp(0.75, 1.1, k));
            s.turn(w.ring, 0.0, -time * lerp(0.15, 0.8, k), 0.0);
        }
        s.turn(self.moving.beam, 0.0, time * 0.45, 0.0);
        s.at(self.moving.scarab, 0.0, 1.4 + (time * 1.2).sin() * 0.09, 0.0).turn(self.moving.scarab, 0.0, time * 0.6, 0.0);
        s[self.moving.cap].scale = DVec3::splat(1.0 + (time * 1.6).sin() * 0.02);
        for (i, &(f, yaw)) in self.flags.iter().enumerate() {
            let k = time * 2.4 + i as f64 * 1.9;
            s.turn(f, k.cos() * 0.06, yaw + k.sin() * 0.22 + (k * 2.3).sin() * 0.08, (k * 1.3).sin() * 0.05);
        }
    }

    fn event(&mut self) {
        self.folk.begin();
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
        let World { mut stage, mut life } = build();
        stage.scene.at(stage.root, 0.0, 0.0, 0.0);
        let chests: Vec<_> = [[0.6, 21.4], [-5.4, 6.5], [-24.95, -3.35], [18.9, -12.6], [10.2, 6.7], [-22.9, 2.9]].into();
        let places = SITES.iter().map(|s| [s.x, s.z]).chain(WAYPOINTS).chain([layout::PORTAL, ARCH, [TOMB[0] + 2.0, TOMB[1]], [-0.2, 12.0]]).chain(chests);
        for [x, z] in places {
            // un clic vu de haut, puis le temps d'y aller
            life.go(DVec3::new(x, 40.0, z), DVec3::NEG_Y);
            for i in 0..1400 {
                life.update(&mut stage, &Tick { time: i as f64 * 0.05, dt: 0.05, age: 20.0, bob: 0.0, yaw: 0.0, held: false });
            }
            let at = life.hero().unwrap();
            let d = (at.x - x).hypot(at.z - z);
            assert!(d < 2.6, "arrêtée à {d:.1} de {x:.1} {z:.1}, en {:.1} {:.1}", at.x, at.z);
        }
    }
}
