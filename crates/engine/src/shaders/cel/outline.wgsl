// Trait d'encre : la même forme gonflée, vue de dos.
struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) hull: vec3f) -> V {
  let w = to_world(pos + hull * ink_width());
  return V(clip(w), w);
}
@fragment fn fs(v: V) -> @location(0) vec4f { return vec4f(haze(INK, v.world), 1.0); }
