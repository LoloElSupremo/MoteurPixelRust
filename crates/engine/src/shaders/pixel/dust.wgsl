// Poussières qui s'allument dans les rayons. params[0] : teinte
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) glow: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) a: vec4f) -> V {
  let t = now();
  let y = fract(a.y + t * (a.w * 0.12 + 0.05) * 0.2);
  let p = vec3f((a.x - 0.5) * 16.0 + sin(t * 0.31 + a.w * 40.0) * 0.6, y * 11.0 - 3.0, (a.z - 0.5) * 16.0 + cos(t * 0.27 + a.x * 40.0) * 0.6);
  let glow = beams(p) * smoothstep(0.0, 0.12, y) * (1.0 - smoothstep(0.8, 1.0, y)) * (sin(t * 1.1 + a.x * 60.0) * 0.3 + 0.7);
  let w = art_px() * (step(0.8, a.w) + 1.0) * step(0.05, glow);
  return V(clip(place(p, q, w, w)), glow);
}
@fragment fn fs(v: V) -> Out { return Out(vec4f(P[0].rgb * (v.glow * 0.85), 1.0), vec4f(0.0)); }
