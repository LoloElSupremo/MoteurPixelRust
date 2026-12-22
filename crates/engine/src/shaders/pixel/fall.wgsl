// Un liquide qui passe le bord et tombe. params[0..3] : quatre teintes, du sombre à l'écume ; params[0].w : éclat
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;

struct V {
  @builtin(position) clip: vec4f,
  @location(0) normal: vec3f,
  @location(1) world: vec3f,
  @location(2) uv: vec2f,
}
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V {
  let w = to_world(pos);
  return V(clip(w), view_normal(nrm), w, uv);
}
fn torn(uv: vec2f) -> bool { return abs(uv.x - 0.5) * 2.0 < sin((1.0 - uv.y) * 23.0 - now() * 7.0) * 0.05 + 0.93; }

@fragment fn fs(v: V, @builtin(front_facing) front: bool) -> Out {
  if (!torn(v.uv)) { discard; }
  let t = now();
  let cu = floor(v.uv.x * 12.0);
  let down = 1.0 - v.uv.y;
  let speed = fract(sin(cu * 12.98) * 43758.5);
  let fray = fract(sin(floor(v.uv.x * 60.0) * 78.2) * 4375.8) * 0.1;
  let s1 = fract(down * 1.7 + down * down * -0.6 - t * (speed * 0.35 + 0.85) + speed * 7.3 + fray);
  let s2 = fract(down * 3.2 - t * 1.7 + speed * 3.1 + fray);
  var w = mix(P[0].rgb, P[1].rgb, step(0.38, s1));
  w = mix(w, P[2].rgb, step(0.66, s1));
  w = mix(w, P[3].rgb, min(step(0.86, s1) + step(0.9, s2), 1.0));
  w = mix(w, P[3].rgb, step(0.93, down + sin(cu * 2.3 + t * 6.0) * 0.02));
  let n = normalize(v.normal) * select(-1.0, 1.0, front);
  return Out(vec4f(lambert(w, n, v.world, v.world) + w * P[0].w, 1.0), vec4f(0.0, 0.0, 1.0, 0.0));
}

struct Vs { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs_shadow(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> Vs { return Vs(clip(to_world(pos)), uv); }
@fragment fn fs_shadow(v: Vs) { if (!torn(v.uv)) { discard; } }
