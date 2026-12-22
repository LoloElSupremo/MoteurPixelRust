// Bouquets de feuilles tournés vers le regard. params[0].x : nombre de rampes de couleur
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var tex: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;
@group(2) @binding(3) var ramp: texture_2d<f32>;
@group(2) @binding(4) var ramp_smp: sampler;

struct V {
  @builtin(position) clip: vec4f,
  @location(0) uv: vec2f,
  @location(1) lit: f32,
  @location(2) ramp: f32,
  @location(3) shade: vec3f,
  @location(4) normal: vec3f,
  @location(5) world: vec3f,
}
fn cell(uv: vec2f, id: f32) -> vec2f { return vec2f((uv.x + id) / 4.0, uv.y); }

@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f,
  @location(8) at: vec3f, @location(9) nrm: vec3f, @location(10) d: vec4f, @location(11) e: vec4f) -> V {
  let w = wind(at) * e.x;
  let a = d.w * (PI / 2.0) + w * 0.12; // des quarts de tour gardent les pixels alignés sur l'écran
  let c = cos(a);
  let s = sin(a);
  let rot = vec2f(q.x * c - q.y * s, q.x * s + q.y * c) * d.y * pop(e.y);
  let p = snap(at + vec3f(w * 0.09, w * 0.03, w * 0.05)) + cam_right() * rot.x + cam_up() * rot.y;
  let lit = dot(nrm, F.sun.xyz) * 0.42 + nrm.y * 0.16 + 0.4 + e.z;
  return V(clip(p), cell(uv, d.z), lit, d.x, at + nrm * 0.3 + F.sun.xyz * 0.5, nrm, p);
}
@fragment fn fs(v: V) -> Out {
  let t = textureSampleBias(tex, smp, v.uv, -1.0);
  // le dessous des feuilles est cerné, de près seulement
  let below = textureSampleBias(tex, smp, v.uv - dpdy(v.uv), -1.0).a;
  if (!(t.a > 0.5)) { discard; }
  let rim = step(below, 0.5) * step(art_px(), 0.024);
  let i = clamp(floor((v.lit + (t.r - 0.5) * 0.3) * 5.0) - rim, 0.0, 4.0);
  let c = textureSampleLevel(ramp, ramp_smp, vec2f((i + 0.5) / 5.0, 1.0 - (v.ramp + 0.5) / P[0].x), 0.0).rgb;
  return Out(vec4f(lambert(c, view_normal(F.sun.xyz), v.world, v.shade), 1.0), vec4f(view_normal(v.normal), 0.5));
}

struct Vs { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
// L'ombre vient de la plante au repos : une ombre qui se balance scintille à cette résolution.
@vertex fn vs_shadow(@location(0) q: vec3f, @location(1) uv: vec2f,
  @location(8) at: vec3f, @location(9) nrm: vec3f, @location(10) d: vec4f, @location(11) e: vec4f) -> Vs {
  return Vs(clip(at + (cam_right() * q.x + cam_up() * q.y) * d.y * pop(e.y)), cell(uv, d.z));
}
@fragment fn fs_shadow(v: Vs) {
  if (!(textureSampleBias(tex, smp, v.uv, -1.0).a > 0.5)) { discard; }
}
