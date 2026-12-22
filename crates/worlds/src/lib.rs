//! Les mondes. Pour en ajouter un : copier `template`, puis l'inscrire dans [`WORLDS`].

pub mod garden;
pub mod lighthouse;

use pixel_engine::world::Meta;

/// Dans l'ordre du menu.
pub const WORLDS: &[Meta] = &[lighthouse::META, garden::META];
