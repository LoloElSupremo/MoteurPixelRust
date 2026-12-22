//! Moteur de petits mondes 3D posés sur un bloc flottant.
//!
//! * [`scene`] : arbre de nœuds, maillages et matières, sans rien de graphique ;
//! * [`geometry`], [`texture`], [`math`], [`color`] : tout est fabriqué par le code ;
//! * [`pixel`] : le rendu pixel art ; [`cel`] : le rendu dessiné ;
//! * [`world`] : ce qu'un monde doit fournir ;
//! * [`view`] : la caméra et ses mouvements ; [`studio`] : le décor commun ;
//! * [`render`] : la carte graphique (wgpu).
//!
//! Porté du projet « pixel-worlds » d'aimrdy (licence MIT).

pub mod cel;
pub mod color;
pub mod geometry;
pub mod math;
pub mod pixel;
pub mod render;
pub mod scene;
pub mod studio;
pub mod texture;
pub mod view;
pub mod world;

pub use glam;
pub use wgpu;
