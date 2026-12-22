// Éclats : de petites étoiles qui s'allument tour à tour.
struct V { @builtin(position) clip: vec4f, @location(0) q: vec2f, @location(1) c: vec3f, @location(2) k: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(8) a: vec4f, @location(9) c: vec3f) -> V {
  let t = now() * 0.55 + a.w * 17.0;
  let k = pow(max(sin(t * 3.1415927 * 2.0) * 0.5 + 0.5, 0.0), 5.0) * smoothstep(2.8, 3.6, grown());
  let p = to_world(a.xyz + vec3f(0.0, sin(t + a.w * 9.0) * 0.06, 0.0));
  return V(clip(p + (F.camera[0].xyz * q.x + F.camera[1].xyz * q.y) * 0.17 * k), q.xy, c, k);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let a = abs(v.q);
  let star = 1.0 - smoothstep(0.75, 0.95, sqrt(a.x) + sqrt(a.y));
  let glow = pow(max(1.0 - length(v.q), 0.0), 3.0) * 0.4;
  return vec4f(mix(v.c, vec3f(1.0), star * 0.5) * EMIT, (star + glow) * v.k);
}
