// Cône de lumière du phare.
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) uv: vec2f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V {
  let w = to_world(pos);
  return V(clip(w), (O.normal * vec4f(nrm, 0.0)).xyz, w, uv);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let facing = abs(dot(normalize(v.normal), normalize(eye() - v.world)));
  return vec4f(1.0, 0.82, 0.5, pow(max(v.uv.y, 0.0), 1.8) * pow(facing, 1.5) * 0.42);
}
