// Nappes de lumière le long du soleil, toujours face au regard. params[0] : hauteur du sol, longueur
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) q: vec2f, @location(1) r: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(8) a: vec4f) -> V {
  let base = vec3f(a.x, P[0].x, a.y);
  let side = normalize(cross(F.sun.xyz, normalize(eye() - base)));
  return V(clip(to_world(base + F.sun.xyz * (q.y * P[0].y) + side * (q.x * a.z * (q.y * 0.25 + 0.85)))), q.xy, a.w);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let k = 1.0 - abs(v.q.x);
  let y = v.q.y;
  let n = clamp(noise(vec3f(v.q.x * 1.6 + v.r * 30.0, y * 1.1 - now() * 0.03, now() * 0.11 + v.r * 9.0)) * 0.8 + 0.55, 0.0, 1.0);
  return vec4f(RIM, k * k * n * smoothstep(0.0, 0.18, y) * (1.0 - smoothstep(0.45, 1.0, y)) * 0.17 * BEAMS * smoothstep(0.0, 2.0, grown() - 1.5));
}
