// La pelouse et les quatre faces du bloc.
// params[0] : force du contour, 1 si le bord est vallonné, épaisseur du bloc
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var tex: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;
@group(2) @binding(3) var line: texture_2d<f32>;
@group(2) @binding(4) var line_smp: sampler;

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
@fragment fn fs(v: V, @builtin(front_facing) front: bool) -> Out {
  var uv = v.uv;
  if (P[0].y > 0.5) { // les couches de terre montent et descendent avec le relief
    uv.y = uv.y * P[0].z / (textureSampleLevel(line, line_smp, vec2f(uv.x, 0.5), 0.0).r + P[0].z);
  }
  let c = textureSampleBias(tex, smp, uv, -0.5).rgb;
  let n = normalize(v.normal) * select(-1.0, 1.0, front);
  return Out(vec4f(lambert(c, n, v.world, v.world), 1.0), vec4f(n, P[0].x));
}
