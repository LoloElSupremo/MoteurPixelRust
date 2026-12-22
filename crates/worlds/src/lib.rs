//! Les mondes. Pour en ajouter un : copier `template`, puis l'inscrire dans [`WORLDS`].

pub mod garden;

use pixel_engine::world::Meta;

/// Dans l'ordre du menu.
pub const WORLDS: &[Meta] = &[garden::META];
