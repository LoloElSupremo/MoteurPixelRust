// Pollen porté par le vent : un nuage sans fin qui accompagne le regard. params[0] : teinte
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) glow: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) a: vec4f) -> V {
  let t = now();
  let box = vec2f(34.0);
  // point du sol au milieu de l'écran
  let eye = F.camera[3].xyz;
  let back = F.camera[2].xyz;
  let aim = (eye - back * (eye.y / back.y)).xz;
  let drift = vec2f(t * (a.w * 0.5 + 0.25) + sin(t * 0.4 + a.x * 40.0) * 0.6, t * 0.12 + cos(t * 0.33 + a.y * 40.0) * 0.6);
  let xz = aim + (fract((a.xz * box + drift - aim) / box) - 0.5) * box;
  let p = vec3f(xz.x, a.y * 4.5 + 0.3 + sin(t * 0.7 + a.w * 30.0) * 0.3, xz.y);
  let glow = (beams(p) * 0.8 + 0.2) * (sin(t * 1.1 + a.x * 60.0) * 0.4 + 0.6);
  let w = art_px() * (step(0.8, a.w) + 1.0) * step(0.14, glow) * step(2.4, grown()) * step(art_px(), 0.09);
  return V(clip(place(p, q, w, w)), glow);
}
@fragment fn fs(v: V) -> Out { return Out(vec4f(P[0].rgb * (v.glow * 0.8), 1.0), vec4f(0.0)); }
