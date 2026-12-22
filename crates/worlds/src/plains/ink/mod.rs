//! La plaine redessinée à l'encre, avec l'air de Cottage Garden : rayons entre les nuages, brume et halos.
//!
//! Le plan, les lieux et les habitants sont ceux de Windmill Plains ; seuls changent la main qui les dessine
//! et l'humeur : [`Mood::Bright`] a les couleurs de Whale Bay, [`Mood::Dark`] est la même plaine, des années
//! après que tout y est mort.

pub mod air;
pub mod ground;
pub mod palette;
pub mod plants;

use super::{build_as, VIEWS};
use pixel_engine::world::Meta;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Bright,
    Dark,
}

pub const META: Meta = Meta { id: "plains-ink", name: "Inked Plains", tint: "#f2cf96", drawn: true, views: VIEWS, build: || build_as(Some(Mood::Bright)) };
pub const META_DARK: Meta = Meta { id: "plains-dark", name: "Withered Plains", tint: "#b8433a", drawn: true, views: VIEWS, build: || build_as(Some(Mood::Dark)) };
