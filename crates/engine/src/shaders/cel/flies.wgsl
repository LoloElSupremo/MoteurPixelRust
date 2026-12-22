// Lucioles qui vagabondent et clignotent. params[0] : rayon proche, lointain, bas, hauteur ; params[1..2] : couleurs, w : taille
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) q: vec2f, @location(1) r: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(8) a: vec4f) -> V {
  let t = now();
  let an = a.x * 6.283;
  let r = sqrt(a.y) * (P[0].y - P[0].x) + P[0].x;
  let w = t * (a.w * 0.3 + 0.25);
  let side = vec3f(cos(yaw()), 0.0, -sin(yaw()));
  let p = vec3f(cos(an) * r + sin(w + a.z * 20.0) * 0.9, a.z * P[0].w + P[0].z + sin(w * 1.7 + a.x * 30.0) * 0.3, sin(an) * r + cos(w * 0.8 + a.x * 17.0) * 0.9);
  return V(clip(to_world(p + (side * q.x + vec3f(0.0, q.y, 0.0)) * P[1].w)), q.xy, a.w);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let l = length(v.q);
  let b = sin(now() * (v.r * 1.4 + 0.8) + v.r * 40.0) * 0.5 + 0.5;
  return vec4f(mix(P[1].rgb, P[2].rgb, 1.0 - smoothstep(0.1, 0.35, l)), pow(max(1.0 - l, 0.0), 2.6) * (b * 0.85 + 0.1) + (1.0 - smoothstep(0.12, 0.2, l)) * b);
}
