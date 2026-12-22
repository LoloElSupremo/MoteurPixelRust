// Particules : chacune est une fonction du temps, calculée par la carte graphique.
// Un monde peut écrire les siennes en ajoutant son propre fichier après `common.wgsl`.
fn place(p: vec3f, q: vec3f, w: f32, h: f32) -> vec3f { return p + cam_right() * (q.x * w) + cam_up() * (q.y * h); }
