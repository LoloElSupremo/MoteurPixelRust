// Données communes à toutes les passes d'une image. Même ordre que `FrameData` dans render/mod.rs.

struct Lamp {
  at: vec4f,      // position, portée
  color: vec4f,   // couleur × puissance
}
struct Frame {
  view: mat4x4f,
  proj: mat4x4f,
  camera: mat4x4f,        // monde de la caméra : colonnes droite, haut, arrière, position
  shadow: mat4x4f,        // monde vers carte d'ombre (0..1)
  sun: vec4f,             // direction du soleil ; w : temps
  sun_right: vec4f,       // w : taille d'un pixel d'art dans le monde
  sun_up: vec4f,          // w : secondes depuis le début de l'intro
  key: vec4f,             // couleur × puissance du soleil ; w : décalage de profondeur des ombres
  rim_dir: vec4f,         // w : décalage des ombres le long de la normale
  rim: vec4f,             // w : largeur de la carte d'ombre dans le monde
  fill_dir: vec4f,
  fill: vec4f,
  sky: vec4f,
  earth: vec4f,
  ray_dim: vec4f,         // w : hauteur du sol du studio
  ray_lit: vec4f,         // w : 1 quand un monde est éclairé
  pool: vec4f,            // w : 1 cache le monde
  half: vec4f,            // demi-largeur et demi-hauteur de la vue ; zw : taille de l'image
  lens: vec4f,            // près, loin, découpe des vignettes, fondu
  lamps: array<Lamp, 6>,
}
struct Object {
  model: mat4x4f,
  normal: mat4x4f,
}

@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_cmp: sampler_comparison;
@group(0) @binding(3) var cloud_tex: texture_2d<f32>;
@group(0) @binding(4) var cloud_smp: sampler;
@group(1) @binding(0) var<uniform> O: Object;
