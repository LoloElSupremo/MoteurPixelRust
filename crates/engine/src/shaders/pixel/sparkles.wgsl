// Étoiles qui scintillent : croix de 1, 3 ou 5 pixels.
struct V { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) size: f32, @location(2) color: vec3f }
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) a: vec4f, @location(9) at: vec3f, @location(10) color: vec3f) -> V {
  let k = fract(now() * (a.x * 0.18 + 0.22) + a.y);
  let s = smoothstep(0.0, 0.05, k) * (1.0 - smoothstep(0.07, 0.14, k)) * step(2.6, grown());
  let size = (floor(s * 2.99) * 2.0 + 1.0) * step(0.02, s);
  let w = art_px() * size;
  return V(clip(place(at, q, w, w)), uv, size, color);
}
@fragment fn fs(v: V) -> Out {
  let c = abs(floor(v.uv * v.size) - (v.size - 1.0) / 2.0);
  if (!(c.x < 0.5 || c.y < 0.5)) { discard; }
  return Out(vec4f(v.color * 1.5, 1.0), vec4f(0.0));
}
