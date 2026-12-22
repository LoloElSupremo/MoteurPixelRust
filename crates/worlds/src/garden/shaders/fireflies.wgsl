// Lucioles : au-dessus de l'herbe, et dans la grotte.
struct V { @builtin(position) clip: vec4f, @location(0) blink: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) a: vec4f) -> V {
  let t = now();
  let k = t * 0.35;
  let lawn = vec3f((a.x - 0.5) * 10.5, a.y * 1.6 + 0.4, (a.z - 0.5) * 10.5);
  let grotto = vec3f(a.x * 1.1 + S - 0.3, a.y * 1.7 - 2.8, a.z * 2.2 + 1.4);
  let p = mix(lawn, grotto, step(0.62, a.w))
    + vec3f(sin(k * 1.7 + a.x * 50.0), sin(k * 2.3 + a.y * 50.0) * 0.6, cos(k * 1.3 + a.z * 50.0)) * 0.55;
  let blink = smoothstep(-0.1, 0.8, sin(t * (a.y + 0.8) + a.w * 80.0));
  let w = art_px() * 2.0 * step(0.05, blink) * step(2.4, grown());
  return V(clip(place(p, q, w, w)), blink);
}
@fragment fn fs(v: V) -> Out { return Out(vec4f(vec3f(0.7912979403, 1.0, 0.1946178304) * (v.blink * 2.1), 1.0), vec4f(0.0)); }
