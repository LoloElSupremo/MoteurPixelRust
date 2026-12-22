// Tout ce que produit le `Builder` : murs, bois, pierres, tuiles.
// params[0] : force du contour, 1 pour les tuiles
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var tex: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;

struct V {
  @builtin(position) clip: vec4f,
  @location(0) normal: vec3f,
  @location(1) world: vec3f,
  @location(2) uv: vec2f,
  @location(3) color: vec3f,
  @location(4) edge: vec2f,
}
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f, @location(3) color: vec3f, @location(4) edge: vec2f) -> V {
  let w = to_world(pos);
  return V(clip(w), view_normal(nrm), w, uv, color, edge);
}
@fragment fn fs(v: V) -> Out {
  var c = textureSampleBias(tex, smp, v.uv, -0.5).rgb;
  let px = max(max(abs(dpdx(v.edge.x)), abs(dpdy(v.edge.x))), 1e-5);
  if (P[0].y > 0.5) { // un joint le long d'un côté, toujours large d'un pixel d'art
    c *= mix(1.0, 0.5, step(v.edge.x, px) * (1.0 - smoothstep(0.12, 0.24, px / v.edge.y)));
  }
  let n = normalize(v.normal);
  return Out(vec4f(lambert(c * v.color, n, v.world, v.world), 1.0), vec4f(n, P[0].x));
}
