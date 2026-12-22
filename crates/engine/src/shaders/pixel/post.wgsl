// Tout ce qui suit le dessin de la scène : contours, sol du studio, rayons, halo et étalonnage.
// Les constantes STUDIO_* sont écrites par pixel/mod.rs à partir de `Studio`.
@group(1) @binding(0) var t_color: texture_2d<f32>;
@group(1) @binding(1) var t_normal: texture_2d<f32>;
@group(1) @binding(2) var t_depth: texture_depth_2d;
@group(1) @binding(3) var t_glow: texture_2d<f32>;
@group(1) @binding(4) var glow_smp: sampler;

const STEPS = 20;     // relevés le long de chaque rayon de vue
const REACH = 9.5;    // rayon de la lumière
const GOLDEN = 2.39996;

fn texel(uv: vec2f) -> vec2u {
  let size = vec2f(textureDimensions(t_color));
  return vec2u(clamp(floor(clamp(uv, vec2f(0.0), vec2f(1.0)) * size), vec2f(0.0), size - 1.0));
}
fn depth_at(uv: vec2f) -> f32 { return textureLoad(t_depth, texel(uv), 0); }

// 1 là où la lumière arrive jusqu'à ce point.
fn lit(p: vec3f) -> f32 {
  let q = F.shadow * vec4f(p, 1.0);
  let c = vec3f(q.x, 1.0 - q.y, q.z - 0.002);
  let within = step(abs(c.x - 0.5), 0.499) * step(abs(c.y - 0.5), 0.499) * step(c.z, 1.0);
  return mix(1.0, textureSampleCompareLevel(shadow_map, shadow_cmp, c.xy, c.z), within);
}
fn rule(v: f32, w: f32) -> f32 {
  let g = (v + S) / STUDIO_TILE;
  return step(abs(g - floor(g + 0.5)), w * 0.5) * inside(0.16, 0.4, w);
}
const SIDES = array<vec2f, 4>(vec2f(1.0, 0.0), vec2f(-1.0, 0.0), vec2f(0.0, 1.0), vec2f(0.0, -1.0));

@fragment fn post(v: Screen) -> @location(0) vec4f {
  let at = v.uv;
  let px = vec2f(1.0) / F.half.zw;
  let right = cam_right();
  let up = cam_up();
  let fwd = -F.camera[2].xyz;
  let range = F.lens.y - F.lens.x;
  let base = textureLoad(t_color, texel(at), 0);
  let nrm = textureLoad(t_normal, texel(at), 0);
  let depth = depth_at(at);
  let veil = F.pool.w;
  let show = F.ray_lit.w;
  let cut = F.lens.z;
  let bg = max(step(0.9999, depth), veil);
  var alpha = 1.0;
  var near = 1.0; // autour d'une grande zone, la lumière s'éteint avec la distance

  // La caméra est orthographique : une seule direction, une origine par pixel.
  let ndc = vec2f(at.x * 2.0 - 1.0, at.y * -2.0 + 1.0);
  let origin = F.camera[3].xyz + right * (ndc.x * F.half.x) + up * (ndc.y * F.half.y);
  var c = vec3f(0.0);
  var reach = depth * range + F.lens.x;

  if (bg < 0.5) {
    // --- contours : sombres où la silhouette se rompt, clairs le long des arêtes saillantes
    let slope = art_px() * 2.2 / max(nrm.z, 0.12);
    var dark = 0.0;
    var light = 0.0;
    var around = vec3f(0.0);
    for (var i = 0; i < 4; i++) {
      let o = texel(at + SIDES[i] * px);
      let od = textureLoad(t_depth, o, 0);
      let dd = (od - depth) * range;
      let n2 = textureLoad(t_normal, o, 0);
      around += mix(min(textureLoad(t_color, o, 0).rgb, vec3f(1.2)), min(base.rgb, vec3f(1.2)), step(0.9999, od)) * 0.25;
      dark = max(dark, step(slope + 0.2, dd));
      let turn = 1.0 - dot(nrm.xyz, n2.xyz);
      let bias = step(0.01, dot(nrm.xyz - n2.xyz, vec3f(-0.4, 1.0, 0.55)));
      light = max(light, step(0.22, turn) * bias * step(abs(dd), slope + 0.12) * step(0.9, n2.w));
    }
    // --- occlusion ambiante : un anneau fixe de relevés, donc rien ne grouille
    var occ = 0.0;
    for (var i = 0; i < 12; i++) {
      let r = select(0.24, 0.62, i % 2 == 1);
      let a = f32(i) * 0.5236 + 0.2;
      let d = vec2f(cos(a), sin(a)) * r;
      let dz = (depth - depth_at(at + vec2f(d.x, -d.y) / (F.half.xy * 2.0))) * range;
      let w = vec3f(d, dz);
      occ += max(dot(nrm.xyz, w) / length(w) - 0.16, 0.0) * (1.0 - smoothstep(r * 1.2, r * 3.2, abs(dz)));
    }
    let ao = clamp(occ * 0.32, 0.0, 0.66) * mix(0.4, 1.0, step(0.05, nrm.w)) * (1.0 - smoothstep(0.9, 1.5, max(base.r, base.g)));
    c = base.rgb;
    c = max(c + (min(c, vec3f(1.2)) - around) * 0.38, c * 0.55); // netteté
    c *= mix(vec3f(1.0), vec3f(0.2, 0.16, 0.36), ao);
    c = mix(c, c * vec3f(0.26, 0.2, 0.36), dark * nrm.w);
    c *= light * (1.0 - dark) * step(0.9, nrm.w) * 0.42 + 1.0;
  } else {
    // --- studio : un sol gris sans fin, dont le quadrillage suit les bords du bloc
    let tilt = -fwd.y;
    reach = (origin.y - F.ray_dim.w) / tilt;
    let p = origin + fwd * reach;
    let slide = up.y / tilt;
    let sx = max(abs(right.x), abs(up.x + fwd.x * slide)) * art_px() / STUDIO_TILE;
    let sz = max(abs(right.z), abs(up.z + fwd.z * slide)) * art_px() / STUDIO_TILE;
    let line = max(rule(p.x, sx), rule(p.z, sz));
    var hit = 0.0;
    for (var i = 0; i < 20; i++) {
      let k = f32(i) * GOLDEN;
      let r = sqrt((f32(i) + 0.5) / 20.0) * 0.95;
      hit += lit(p + vec3f(cos(k) * r, 0.0, sin(k) * r)) * 0.05;
    }
    let q = open(across(p), along(p));
    let away = dot(p.xz, p.xz);
    let beside = abs(p.xz) - (S - 0.5);
    let edge = length(max(beside, vec2f(0.0))) + min(max(beside.x, beside.y), 0.0);
    if (ZONE) { near = pow(inside(0.0, S * 0.75, edge), 2.0); }
    let key = hit * show * spot(q) * (gaps(q) * 0.85 + 0.15) * near;
    let contact = 1.0 - (1.0 - smoothstep(-0.7, 2.4, edge)) * 0.68 * show; // sous le bloc qui flotte
    c = mix(STUDIO_FAR, STUDIO_FLOOR, exp(away / (-190.0 * STUDIO_SPREAD)));
    c = mix(c, STUDIO_LINE, line * exp(away / (-420.0 * STUDIO_SPREAD)) * STUDIO_LINES);
    c *= (F.pool.rgb * key + 1.0) * contact;
    c += base.rgb * (1.0 - veil);
    alpha = (1.0 - contact) * inside(0.72, 1.0, abs(ndc.x)) * inside(0.8, 1.0, abs(ndc.y));
  }

  // --- rayons : parcourir la lumière et additionner ce que laissent passer les trouées et le jardin
  let o2 = across(origin);
  let f2 = vec2f(dot(fwd, F.sun_right.xyz), dot(fwd, F.sun_up.xyz));
  let ff = max(dot(f2, f2), 0.02);
  let mid = -(dot(o2, f2) / ff);
  let off = length(o2 + f2 * mid);
  var air = 0.0;
  if ((ZONE || off < REACH) && show > 0.001) {
    var start = 0.0;
    var leg = 0.0;
    if (ZONE) { // l'air compris entre le sol et la cime des arbres
      start = (origin.y - 9.0) / -fwd.y;
      leg = clamp(reach - start, 0.0, 26.0) / f32(STEPS);
    } else {
      let half = min(sqrt(REACH * REACH - off * off) / sqrt(ff), 13.0);
      start = mid - half;
      leg = max(min(mid + half, reach) - start, 0.0) / f32(STEPS);
    }
    for (var i = 0; i < STEPS; i++) {
      let p = origin + fwd * (start + leg * (f32(i) + 0.5));
      let h = along(p);
      let q = open(across(p), h);
      let turn = f32(i) * GOLDEN;
      let thick = inside(6.0, 32.0, h) * (smoothstep(F.ray_dim.w - 0.5, F.ray_dim.w + 2.5, p.y) * 0.65 + 0.35);
      air += gaps(q) * spot(q) * thick * haze(p) * lit(p + vec3f(cos(turn), 0.0, sin(turn)) * 0.22);
    }
    air *= leg;
  }
  let ray = 1.0 - exp(air * -0.24);
  c += mix(F.ray_dim.rgb, F.ray_lit.rgb, ray) * ray * mix(0.2, 0.3, bg) * select(1.0, 0.6 * near, ZONE) * show * step(cut, 0.5);
  c += textureSampleLevel(t_glow, glow_smp, at, 0.0).rgb * (1.0 - veil);

  // --- étalonnage : épaule douce, un peu de saturation, vignette, trame fine
  c = c * 1.13 / (c * 0.13 + 1.0) * 1.06;
  c = max(mix(vec3f(dot(c, vec3f(0.2126, 0.7152, 0.0722))), c, 1.1), vec3f(0.0));
  c *= mix(1.0, STUDIO_VIGNETTE, smoothstep(0.7, 1.5, length(ndc * vec2f(0.82, 0.9))) * step(cut, 0.5));
  if (cut > 0.5) { // vignettes du menu : 1 le bloc seul, 2 son ombre seule
    let only = step(1.5, cut);
    alpha = mix(1.0 - bg, alpha * bg, only);
    c *= alpha * (1.0 - only);
  } else { alpha = 1.0; }
  c = (c + (bayer(v.clip) - 0.5) * 0.0012) * step(0.001, alpha);
  if (alpha == 0.0) { return vec4f(0.0); }
  return vec4f(to_srgb(c / alpha) * alpha, alpha);
}
