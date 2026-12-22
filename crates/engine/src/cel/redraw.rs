//! Refait à l'encre ce qui a été bâti pour le pixel art : mêmes pièces, mêmes places, mais des formes
//! arrondies, un trait qui les cerne et d'autres couleurs.

use super::shapes::{self, Builder};
use super::Look;
use crate::color::Color;
use crate::pixel::builder::{Builder as Pixels, Shape};

/// Arrondi des boîtes, en unités du monde : un mur garde ses angles.
const ROUND: f64 = 0.07;

pub struct Redraw {
    pub look: Look,
    /// Couleur donnée à une pièce ; `true` pour ce qui brille.
    pub grade: Box<dyn Fn(Color, bool) -> Color>,
    /// Donne un liseré clair à ce qui suit : personnages, ennemis, coffres.
    pub lined: bool,
}
impl Redraw {
    pub fn model(&self, from: Pixels) -> Builder {
        let mut b = Builder::new();
        b.lined = self.lined;
        for s in from.steps {
            let glow = matches!(s.mat, "glow" | "crystal");
            // l'éclat vient du style : ici, seule compte la teinte
            let most = s.color.r.max(s.color.g).max(s.color.b);
            let tone = if glow && most > 1.0 { s.color.times(1.0 / most) } else { s.color };
            // `raw` : la couleur est déjà celle de la version dessinée
            let color = if s.mat == "raw" { tone } else { (self.grade)(tone, glow) };
            let o = shapes::Opts { p: s.o.p, r: s.o.r, s: s.o.s, q: s.o.q, ..shapes::o() };
            // les tuiles se touchent : un trait fin suffit
            let o = shapes::Opts { ink: (s.mat == "tile").then_some(0.4), shine: (s.mat == "crystal").then_some(0.45), ..o };
            b.m = s.m;
            match s.shape {
                Shape::Any(g) => b.add(&g, s.mat, color, shapes::Opts { sharp: true, ..o }),
                Shape::Cuboid(size) => {
                    let low = size[0].min(size[1]).min(size[2]);
                    b.cuboid(s.mat, color, size, s.o.p, shapes::Opts { round: (ROUND / low).min(0.32), ..o })
                }
                Shape::Cyl(size) => b.cyl(s.mat, color, size, s.o.p, o),
                Shape::Ball(r) => b.ball(s.mat, color, r, s.o.p, o),
                Shape::Rock(r) => b.rock(s.mat, color, r, s.o.p, o),
                Shape::Limb([from, to], r) => b.limb(s.mat, color, from, to, r, o),
            };
        }
        for l in from.lights {
            let color = (self.grade)(l.color, true);
            b.m = l.m;
            if l.flame { b.fire(color, l.size, l.p, 1.0) } else { b.halo(color, l.size, l.p) };
        }
        b
    }
}
