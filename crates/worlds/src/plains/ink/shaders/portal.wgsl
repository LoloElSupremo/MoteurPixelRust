// Le voile du portail : une spirale peinte qui s'enroule. params[0..2] : trois teintes, du sombre au clair
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V { return V(clip(to_world(pos)), uv); }
@fragment fn fs(v: V) -> @location(0) vec4f {
  let q = v.uv * 2.0 - 1.0;
  let d = length(q);
  let t = now();
  let arm = fract(atan2(q.y, q.x) / 6.2831853 * 3.0 + d * 1.5 - t * 0.3 + noise(vec3f(q * 2.0, t * 0.3)) * 0.25);
  var c = mix(P[0].rgb, P[1].rgb, smoothstep(0.42, 0.45, arm));
  c = mix(c, P[2].rgb, smoothstep(0.76, 0.79, arm));
  c = mix(P[2].rgb, c, smoothstep(0.17, 0.2, d + sin(t * 2.0) * 0.03));
  // sur la plaine morte, le portail est un œil : la spirale est son iris, et il cherche quelqu'un
  if (P[3].x > 0.5) {
    let g = q - vec2f(sin(t * 0.37) + sin(t * 0.91) * 0.4, sin(t * 0.53) * 0.6) * 0.14;
    let r = length(g);
    let white = vec3f(0.36, 0.35, 0.31) * (1.0 - 0.5 * smoothstep(0.6, 1.0, d));
    let vein = abs(noise(vec3f(atan2(q.y, q.x) * 3.0, d * 2.0, 4.0))) + (1.0 - d) * 0.12;
    c = mix(mix(vec3f(0.3, 0.02, 0.02), white, smoothstep(0.03, 0.05, vein)), c, 1.0 - smoothstep(0.62, 0.64, r));
    c = mix(vec3f(0.0), c, smoothstep(0.6, 0.63, abs(r - 0.02)) + 1.0 - smoothstep(0.57, 0.6, r));
    // la fente s'ouvre et se resserre
    let slit = abs(g.x) / (0.11 + 0.04 * sin(t * 0.8)) + pow(abs(g.y) / 0.52, 2.0);
    c *= smoothstep(0.95, 1.05, slit);
  }
  return vec4f(c * 1.1 * EMIT, 1.0);
}
