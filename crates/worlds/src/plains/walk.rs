//! Où l'on peut marcher dans la plaine.

use super::layout::*;
pub use crate::zone::Block;
use crate::zone::{Ground, Land};

/// Hauteur sous les pieds.
pub fn floor(x: f64, z: f64) -> f64 {
    let h = height(x, z);
    deck(x, z).map_or(h, |d| d.max(h))
}
/// Du sommet du plateau jusqu'au fond de l'eau.
const LAND: Land = Land { floor, firm: |x, z| water_d(x, z) > 0.0 && slope(x, z) < 1.0, deck: |x, z| deck(x, z).is_some(), top: RISE + 1.5, low: -1.5, water: WATER_Y };

pub fn ground(blocks: &[Block]) -> Ground {
    Ground::new(LAND, blocks)
}
