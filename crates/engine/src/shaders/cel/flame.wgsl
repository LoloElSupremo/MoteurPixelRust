// Flamme. hull : hauteur dans la flamme, graine, taille.
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) tone: vec3f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) h: vec3f, @location(3) tone: vec4f) -> V {
  let f = now() * 7.0 + h.y * 40.0;
  let k = h.x * h.z;
  let w = to_world(pos + vec3f(sin(f + h.x * 3.0) * k * 0.34, sin(f * 1.3) * k * 0.3, cos(f * 0.8 + h.x * 2.5) * k * 0.3));
  return V(clip(w), (O.normal * vec4f(nrm, 0.0)).xyz, w, tone.rgb);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let b = v.tone * v.tone;
  return vec4f(mix(b, mix(b, vec3f(1.0), 0.78), smoothstep(0.6, 0.68, dot(normalize(v.normal), normalize(eye() - v.world)))) * EMIT, 1.0);
}
