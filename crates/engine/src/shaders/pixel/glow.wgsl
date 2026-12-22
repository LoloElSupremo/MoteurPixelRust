// Matière qui brille d'elle-même : fenêtres, lanternes, cristaux.
struct V {
  @builtin(position) clip: vec4f,
  @location(0) normal: vec3f,
  @location(1) color: vec3f,
}
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(3) color: vec3f) -> V {
  return V(clip(to_world(pos)), view_normal(nrm), color);
}
@fragment fn fs(v: V, @builtin(front_facing) front: bool) -> Out {
  return Out(vec4f(v.color, 1.0), vec4f(normalize(v.normal) * select(-1.0, 1.0, front), 1.0));
}
