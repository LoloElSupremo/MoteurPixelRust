// Fleurs, légumes et touffes du plateau de sprites. params[0].x : éclat propre des texels les plus clairs
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var tex: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;

struct V {
  @builtin(position) clip: vec4f,
  @location(0) uv: vec2f,
  @location(1) id: f32,
  @location(2) flip: f32,
  @location(3) shade: vec3f,
  @location(4) world: vec3f,
}
fn cell(uv: vec2f, id_: f32, flip: f32) -> vec2f {
  let x = mix(uv.x, 1.0 - uv.x, flip) * 0.998 + 0.001;
  let id = id_ + 0.01;
  let row = floor(id / 8.0);
  let col = floor(id - row * 8.0);
  return vec2f((x + col) / 8.0, 1.0 - (row + 1.0) / 2.0 + uv.y / 2.0);
}
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) at: vec3f, @location(9) d: vec4f, @location(10) e: vec4f) -> V {
  let size = d.y * pop(e.x);
  let y = q.y + 0.5;
  let bend = wind(at) * mix(y, 1.0 - y, d.w) * d.z * 0.09;
  // les touffes du bord suivent l'arête, tout le reste fait face au regard
  let side = mix(cam_right(), vec3f(e.z, 0.0, e.w), d.w);
  let p = mix(snap(at), at, d.w) + side * (q.x * size + bend) + vec3f(0.0, (y - d.w) * size, 0.0);
  let shade = at + vec3f(0.0, (d.w * -0.6 + 0.3) * d.y, 0.0) + F.sun.xyz * 0.12;
  return V(clip(p), uv, d.x, e.y, shade, p);
}
@fragment fn fs(v: V) -> Out {
  let t = textureSampleBias(tex, smp, cell(v.uv, v.id, v.flip), -1.0);
  if (!(t.a > 0.5)) { discard; }
  let n = view_normal(normalize(F.sun.xyz + vec3f(0.0, 0.6, 0.0)));
  let glow = t.rgb * smoothstep(0.62, 0.8, t.g) * P[0].x;
  return Out(vec4f(lambert(t.rgb, n, v.world, v.shade) + glow, 1.0), vec4f(0.0, 0.0, 1.0, 0.3));
}

struct Vs { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) id: f32, @location(2) flip: f32 }
@vertex fn vs_shadow(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) at: vec3f, @location(9) d: vec4f, @location(10) e: vec4f) -> Vs {
  let size = d.y * pop(e.x);
  let side = mix(cam_right(), vec3f(e.z, 0.0, e.w), d.w);
  return Vs(clip(at + side * (q.x * size) + vec3f(0.0, (q.y + 0.5 - d.w) * size, 0.0)), uv, d.x, e.y);
}
@fragment fn fs_shadow(v: Vs) {
  if (!(textureSampleBias(tex, smp, cell(v.uv, v.id, v.flip), -1.0).a > 0.5)) { discard; }
}
