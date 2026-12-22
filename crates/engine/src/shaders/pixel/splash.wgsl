// Gouttes projetées là où quelque chose tombe dans un bassin. params[0] : lieu ; params[1..2] : deux teintes
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) tone: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) a: vec4f) -> V {
  let k = fract(now() / (a.y * 0.35 + 0.55) + a.x);
  let th = a.z * 6.283;
  let v = a.w * 0.55 + 0.25;
  let p = P[0].xyz + vec3f(cos(th) * 0.16, 0.0, sin(th) * 0.34)
    + vec3f(cos(th) * v * k * 0.8, k * (a.y * 1.4 + 1.5) - k * k * 2.7, sin(th) * v * k);
  let w = art_px() * (step(0.55, a.y) + 1.0) * step(1.6, grown());
  return V(clip(place(p, q, w, w)), step(0.5, a.w));
}
@fragment fn fs(v: V) -> Out { return Out(vec4f(mix(P[1].rgb, P[2].rgb, v.tone), 1.0), vec4f(0.0)); }
