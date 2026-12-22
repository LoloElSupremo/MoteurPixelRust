// Pétales et feuilles qui tombent, puis reposent sur la pelouse ou sur le sol du studio.
struct V { @builtin(position) clip: vec4f, @location(0) color: vec3f }
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) a: vec4f, @location(9) s: vec3f, @location(10) color: vec3f) -> V {
  let t = now();
  let age = fract(t / (a.y * 6.0 + 11.0) + a.x);
  let sway = sin(t * (a.z * 1.2 + 1.4) + a.x * 30.0);
  let drop = age * 12.5;
  let vx = a.w * 0.45 + 0.35;
  let vz = (a.z - 0.35) * 0.5;
  let land = s.y / 0.62;
  let q0 = vec2f(s.x + drop * vx + sway * 0.22, s.z + drop * vz + cos(t * 1.3 + a.w * 30.0) * 0.18);
  let q1 = vec2f(s.x + land * vx, s.z + land * vz);
  let rests = step(abs(q1.x), S) * step(abs(q1.y), S) * step(land, drop);
  let p = mix(vec3f(q0.x, max(s.y - drop * 0.62, F.ray_dim.w + 0.05), q0.y), vec3f(q1.x, 0.09, q1.y), rests);
  let seen = step(0.3, smoothstep(0.0, 0.03, age) * (1.0 - smoothstep(0.94, 1.0, age)) * step(2.9, grown()));
  let flip = mix(abs(sin(t * (a.z * 3.0 + 3.0) + a.x * 20.0)) * 1.4 + 0.9, 1.6, rests);
  return V(clip(place(p, q, art_px() * 2.0 * seen, art_px() * flip * seen)), color * (sway * 0.1 + 0.92));
}
@fragment fn fs(v: V) -> Out { return Out(vec4f(v.color, 1.0), vec4f(0.0)); }
