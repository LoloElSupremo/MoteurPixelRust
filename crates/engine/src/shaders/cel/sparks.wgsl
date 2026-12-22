// Étincelles : étoile, point, anneau, papier, pétale, bouffée.
struct V { @builtin(position) clip: vec4f, @location(0) p: vec2f, @location(1) tint: vec3f, @location(2) kind: f32, @location(3) power: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(8) a: vec4f, @location(9) b: vec4f, @location(10) d: vec4f) -> V {
  let s = sin(d.x);
  let c = cos(d.x);
  let k = vec2f(q.x * d.y, q.y);
  return V(F.proj * (F.view * vec4f(a.xyz, 1.0) + vec4f(vec2f(k.x * c - k.y * s, k.x * s + k.y * c) * a.w, 0.0, 0.0)), q.xy, b.rgb, b.w, d.z);
}
fn is(v: V, i: f32) -> f32 { return step(abs(v.kind - i), 0.5); }
fn fall(a: f32, b: f32, x: f32) -> f32 { return 1.0 - smoothstep(a, b, x); }
@fragment fn fs(v: V) -> @location(0) vec4f {
  let p = v.p;
  let l = length(p);
  let star = fall(0.86, 1.0, pow(abs(p.x) + 0.0001, 0.55) + pow(abs(p.y) + 0.0001, 0.55));
  let dots = fall(0.32, 0.4, l) + pow(max(1.0 - l, 0.0), 2.4) * 0.6;
  let ring = fall(0.05, 0.1, abs(l - 0.86));
  let paper = step(abs(p.x), 0.62) * step(abs(p.y), 0.8);
  let petal = fall(0.9, 1.0, length(p * vec2f(1.0, 1.9)));
  let puff = fall(0.92, 0.98, l);
  let a = clamp(star * is(v, 0.0) + dots * is(v, 1.0) + ring * is(v, 2.0) + paper * is(v, 3.0) + petal * is(v, 4.0) + puff * is(v, 5.0), 0.0, 1.0) * v.power;
  let core = max(is(v, 0.0) * fall(0.2, 0.42, l), is(v, 1.0) * fall(0.18, 0.26, l));
  let lines = is(v, 3.0) * step(abs(p.x), 0.42) * step(0.55, sin(p.y * 17.0));
  let shade = is(v, 5.0) * step(dot(p, vec2f(-0.5, 0.8)), -0.12);
  return vec4f(mix(mix(v.tint, vec3f(1.0), core * 0.85), v.tint * vec3f(0.62, 0.66, 0.78), max(lines, shade)), a);
}
