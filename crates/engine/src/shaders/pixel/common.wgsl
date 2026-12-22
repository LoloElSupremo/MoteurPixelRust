// Boîte à outils du rendu pixel art : vent, apparition, nuages, lumière, ombres.

// S (demi-largeur du monde) et ZONE (vrai dans une grande zone) viennent de render/mod.rs
const PI = 3.141592653589793;
const SPOT = 8.7;
const FAR = 46.0;
const AIM = vec3f(0.0, -0.5, 0.0);

fn now() -> f32 { return F.sun.w; }
fn art_px() -> f32 { return F.sun_right.w; }
fn grown() -> f32 { return F.sun_up.w; }
fn cam_right() -> vec3f { return F.camera[0].xyz; }
fn cam_up() -> vec3f { return F.camera[1].xyz; }

// Trame ordonnée 4×4, de 0 à 1.
fn bayer2(a: vec2f) -> f32 {
  let f = floor(a);
  return fract(f.x / 2.0 + f.y * f.y * 0.75);
}
fn bayer(at: vec4f) -> f32 {
  let p = floor(at.xy);
  return bayer2(p * 0.5) * 0.25 + bayer2(p) + 0.03125;
}

fn wind(p: vec3f) -> f32 {
  let t = now();
  let gust = sin(t * 0.45 + p.x * 0.25) * 0.35 + 0.75;
  return (sin(t * 1.5 + p.x * 0.7 + p.z * 0.5) * 0.62 + sin(t * 2.7 + p.x * 1.9 - p.z * 1.3) * 0.28) * gust;
}

// Jaillissement qui dépasse un peu sa taille, pour tout ce qui pousse pendant l'intro.
fn pop(delay: f32) -> f32 {
  let t = clamp((grown() - delay) / 0.8, 0.0, 1.0) - 1.0;
  return t * t * (t * 2.4 + 1.4) + 1.0;
}

// Amène un point sur la grille des pixels : un sprite garde sa forme exacte en se déplaçant.
fn snap(p: vec3f) -> vec3f {
  let d = p - F.camera[3].xyz;
  let u = dot(d, cam_right()) / art_px();
  let v = dot(d, cam_up()) / art_px();
  return p + cam_right() * ((floor(u + 0.5) - u) * art_px()) + cam_up() * ((floor(v + 0.5) - v) * art_px());
}

fn clip(world: vec3f) -> vec4f {
  return F.proj * vec4f((F.view * vec4f(world, 1.0)).xyz, 1.0);
}
fn to_world(p: vec3f) -> vec3f { return (O.model * vec4f(p, 1.0)).xyz; }
fn view_normal(world: vec3f) -> vec3f {
  return normalize((F.view * vec4f((O.normal * vec4f(world, 0.0)).xyz, 0.0)).xyz);
}

// ---------------------------------------------------------------- la lumière qui tombe à travers le feuillage

fn cloud(q: vec2f) -> vec2f { return textureSampleLevel(cloud_tex, cloud_smp, q, 0.0).rg; }
fn inside(a: f32, b: f32, x: f32) -> f32 { return 1.0 - smoothstep(a, b, x); }
fn across(p: vec3f) -> vec2f { let d = p - AIM; return vec2f(dot(d, F.sun_right.xyz), dot(d, F.sun_up.xyz)); }
fn along(p: vec3f) -> f32 { return dot(p - AIM, F.sun.xyz); }
// une grande zone est en plein jour : rayons parallèles, sans cercle de lumière
fn open(q: vec2f, h: f32) -> vec2f { return q * select(FAR / (FAR - h), 1.0, ZONE); }
fn spot(q: vec2f) -> f32 { return select(spot_at(q), 1.0, ZONE); }
fn spot_at(q: vec2f) -> f32 { return inside(SPOT * 0.55, SPOT * 1.1, length(q * vec2f(0.94, 1.12))); }
fn gaps(q: vec2f) -> f32 {
  let t = now();
  let big = cloud(q * 0.043 + vec2f(t * 0.0045, t * -0.003)).r;
  let small = cloud(q * 0.125 + vec2f(t * -0.017, t * 0.011)).g;
  return smoothstep(0.56, 0.8, big * 0.62 + small * 0.38) * smoothstep(1.8, 3.6, grown());
}
fn haze(p: vec3f) -> f32 {
  let t = now();
  let a = cloud(vec2f(p.x + p.y * 0.6, p.z - p.y * 0.5) * 0.06 + vec2f(t * 0.012, t * 0.006)).g;
  let b = cloud(vec2f(p.x - p.z * 0.7, p.y + p.z * 0.3) * 0.15 + vec2f(t * 0.021, t * -0.028)).r;
  return a * 0.6 + b * 0.4 + 0.35;
}
fn beams(p: vec3f) -> f32 { return gaps(open(across(p), along(p))); }

// Ombre douce à motif fixe : un motif tournant se verrait comme du bruit à cette résolution.
const TAPS = array<vec2f, 9>(
  vec2f(0.0009899494936611664, 0.0), vec2f(-0.0012643205116925522, 0.0011582286664184591),
  vec2f(0.00019351084746404394, -0.00220511984978453), vec2f(0.0015936189705593484, 0.0020785520384809615),
  vec2f(-0.0029244565312009758, -0.000517256219987695), vec2f(0.0027702657344998534, -0.001762279138007367),
  vec2f(-0.0009265423952943756, 0.0034469579616992953), vec2f(-0.0017672211446953183, -0.0034024887105972546),
  vec2f(0.003834032280922387, 0.001400070165686375));

fn sunlight(p: vec3f, n: vec3f) -> f32 {
  let s = F.shadow * vec4f(p + n * F.rim_dir.w, 1.0);
  let c = vec3f(s.x, 1.0 - s.y, s.z + F.key.w);
  if (any(c.xy < vec2f(0.0)) || any(c.xy > vec2f(1.0)) || c.z > 1.0) { return 1.0; }
  var sum = 0.0;
  for (var i = 0; i < 9; i++) { sum += textureSampleCompareLevel(shadow_map, shadow_cmp, c.xy + TAPS[i] * (20.0 / F.rim.w), c.z); }
  if (ZONE) { return sum / 9.0 * (gaps(across(p)) + 0.8); }
  let q = vec2f(c.x - 0.5, 0.5 - c.y) * 20.0;
  let h = 24.0 - c.z * 49.0;
  return sum / 9.0 * (gaps(open(q, h)) + 0.8) * mix(0.45, 1.0, spot(q));
}

// ---------------------------------------------------------------- éclairage mat

struct Out {
  @location(0) color: vec4f,
  @location(1) normal: vec4f,   // xyz : normale dans la vue ; w : force du contour
}

fn lamp_light(i: i32, p: vec3f, n: vec3f) -> vec3f {
  let to = F.lamps[i].at.xyz - p;
  let d = length(to);
  let k = d / F.lamps[i].at.w;
  let fade = clamp(1.0 - k * k * k * k, 0.0, 1.0);
  return F.lamps[i].color.rgb * (clamp(dot(n, normalize(to)), 0.0, 1.0) * fade * fade / max(pow(d, 1.6), 0.01));
}
// `n` : normale dans la vue ; `p` : position ; `shade` : où lire l'ombre.
fn lambert(albedo: vec3f, n: vec3f, p: vec3f, shade: vec3f) -> vec3f {
  let w = normalize((vec4f(n, 0.0) * F.view).xyz);
  return lambert_with(albedo, w, p, sunlight(shade, w));
}
fn lambert_with(albedo: vec3f, w: vec3f, p: vec3f, sun: f32) -> vec3f {
  var light = clamp(dot(w, F.sun.xyz), 0.0, 1.0) * F.key.rgb * sun;
  light += clamp(dot(w, F.rim_dir.xyz), 0.0, 1.0) * F.rim.rgb;
  light += clamp(dot(w, F.fill_dir.xyz), 0.0, 1.0) * F.fill.rgb;
  light += mix(F.earth.rgb, F.sky.rgb, w.y * 0.5 + 0.5);
  for (var i = 0; i < 6; i++) { light += lamp_light(i, p, w); }
  return light * albedo / PI;
}
