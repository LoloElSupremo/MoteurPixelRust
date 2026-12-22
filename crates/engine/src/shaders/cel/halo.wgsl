// Lumière douce autour des flammes et des lampes.
struct V { @builtin(position) clip: vec4f, @location(0) q: vec2f, @location(1) color: vec3f }
@vertex fn vs(@location(0) q: vec3f, @location(8) a: vec4f, @location(9) color: vec3f) -> V {
  let v = F.view * vec4f(to_world(a.xyz), 1.0);
  let s = a.w * min(length(O.model[0].xyz), length(O.model[1].xyz)) * (sin(now() * 6.0 + a.x * 31.0) * 0.05 + 1.0);
  return V(F.proj * (v + vec4f(q.xy * s, s * 0.4, 0.0)), q.xy, color);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let k = max(1.0 - length(v.q), 0.0);
  return vec4f(v.color, k * k * k * 0.62);
}
