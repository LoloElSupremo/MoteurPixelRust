//! Les mondes. Pour en ajouter un : copier [`template`], puis l'inscrire dans [`WORLDS`].

pub mod desert;
pub mod garden;
pub mod lighthouse;
pub mod plains;
pub mod template;
pub mod zone;

use pixel_engine::world::Meta;

/// Dans l'ordre du menu.
pub const WORLDS: &[Meta] = &[lighthouse::META, garden::META, plains::META, plains::ink::META, plains::ink::META_DARK, desert::META];

/// Retrouve un monde, le modèle compris.
pub fn find(id: &str) -> Option<&'static Meta> {
    const HIDDEN: &[Meta] = &[template::META];
    WORLDS.iter().chain(HIDDEN).find(|w| w.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixel_engine::world::{Tick, INTRO, MAX_LAMPS};

    /// Construit un monde, joue l'intro et une minute de vie.
    fn live(id: &str) {
        let mut w = (find(id).expect("monde connu").build)();
        for i in 0..1200 {
            let age = i as f64 * 0.05;
            if age < INTRO {
                w.grow(age);
            } else if i == 121 {
                w.grow(20.0);
                w.life.event();
            }
            w.stage.scene.at(w.stage.root, 0.0, 0.0, 0.0);
            w.update(Tick { time: 40.0 + age, dt: 0.05, age, bob: 0.0, yaw: 0.0, held: false });
        }
        // une grande zone allume les lampes proches du regard ; un bloc les montre toutes
        assert!(w.stage.zone.is_some() || w.stage.lamps.len() <= MAX_LAMPS);
        assert!(!w.stage.solids.is_empty());
        assert!(w.stage.scene.world().iter().flatten().all(|m| m.is_finite()), "un objet s'est perdu");
    }
    #[test]
    fn garden_lives() {
        live("garden");
    }
    #[test]
    fn lighthouse_lives() {
        live("lighthouse");
    }
    #[test]
    fn plains_lives() {
        live("plains");
    }
    #[test]
    fn inked_plains_live() {
        live("plains-ink");
    }
    #[test]
    fn withered_plains_live() {
        live("plains-dark");
    }
    #[test]
    fn desert_lives() {
        live("desert");
    }
    #[test]
    fn template_lives() {
        live("template");
    }
    #[test]
    fn ids_are_unique() {
        for (i, w) in WORLDS.iter().enumerate() {
            assert!(WORLDS[..i].iter().all(|o| o.id != w.id), "{} existe deux fois", w.id);
        }
    }
}
