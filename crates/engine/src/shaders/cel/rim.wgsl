// Liseré clair : la forme gonflée au-delà du trait d'encre, et reculée pour ne border que la silhouette.
struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) hull: vec3f) -> V {
  let k = length(hull);
  let w = to_world(pos + hull / max(k, 0.001) * (k * ink_width() + LINE_WIDE));
  var c = clip(w);
  let far = clip(w - normalize(eye() - w) * 0.3);
  c.z = far.z / far.w * c.w;
  return V(c, w);
}
@fragment fn fs(v: V) -> @location(0) vec4f { return vec4f(haze(LINE, v.world), 1.0); }
