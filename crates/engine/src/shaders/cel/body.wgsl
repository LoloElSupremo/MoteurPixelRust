// Surface dessinée. tone : racine de la couleur, et dans w sa part de lumière propre.
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) tone: vec4f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) hull: vec3f, @location(3) tone: vec4f) -> V {
  let w = to_world(pos);
  return V(clip(w), (O.normal * vec4f(nrm, 0.0)).xyz, w, tone);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let b = v.tone.rgb * v.tone.rgb;
  return vec4f(haze(mix(cel(b, normalize(v.normal), v.world, v.clip), b * 1.1 * EMIT, v.tone.w), v.world), 1.0);
}
