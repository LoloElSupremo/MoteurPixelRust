// Un modèle planté des milliers de fois. params[0] : 1 pour une boule de feuillage, 1 pour une lame
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct I {
  @location(8) at: vec4f,     // lieu, lacet
  @location(9) size: vec4f,   // taille, balancement
  @location(10) tint: vec4f,  // teinte, seconde où il pousse
}
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) tone: vec4f, @location(3) at: vec3f }

fn turned(p: vec3f, a: f32) -> vec3f { let s = sin(a); let c = cos(a); return vec3f(p.x * c + p.z * s, p.y, p.z * c - p.x * s); }
fn planted(pos: vec3f, i: I) -> vec3f {
  let g = clamp((grown() - i.tint.w) / 0.7, 0.0, 1.0);
  let k = 1.0 - pow(1.0 - g, 3.0) * cos(g * 6.0);
  var q = turned(pos * i.size.xyz * max(k, 0.0001), i.at.w);
  let t = now();
  let phase = dot(i.at.xyz, vec3f(0.42, 0.2, 0.3));
  let gust = sin(t * 1.25 - phase) * 0.55 + sin(t * 2.6 - phase * 1.9) * 0.3 + 0.2;
  let tall = max(mix(q.y, i.size.y * 0.55, P[0].x), 0.0);
  q += vec3f(0.92, -0.12, -0.38) * gust * tall * 0.075 * i.size.w;
  return to_world(i.at.xyz + q);
}
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) hull: vec3f, @location(3) tone: vec4f, i: I) -> V {
  let w = planted(pos, i);
  return V(clip(w), turned(nrm / i.size.xyz, i.at.w), w, vec4f(tone.rgb * tone.rgb * i.tint.rgb, tone.w), pos * i.size.xyz + i.at.xyz);
}
@fragment fn fs(v: V, @builtin(front_facing) front: bool) -> @location(0) vec4f {
  var n = normalize(v.normal) * select(-1.0, 1.0, front);
  var c = v.tone.rgb;
  if (P[0].x > 0.5) {
    // des bouquets de feuilles, posés par taches : ils cassent aussi le bord de l'ombre
    let a = noise(v.at * 5.2);
    let b = noise(v.at * 9.5 + 20.0);
    let e = fwidth(a) + 0.01;
    c *= 1.0 - 0.16 * smoothstep(0.1 - e, 0.1 + e, -a - b * 0.4);
    c *= 1.0 + 0.24 * smoothstep(0.12 - e, 0.12 + e, a + b * 0.5) * (n.y * 0.5 + 0.5);
    n = normalize(n + vec3f(a, b * 0.5, -a) * 0.55);
  }
  // une lame est trop fine pour porter des hachures
  var lit = aplat(c, n, v.world, v.clip);
  if (P[0].y < 0.5) { lit = cel(c, n, v.world, v.clip); }
  return vec4f(haze(mix(lit, c * 1.1 * EMIT, v.tone.w), v.world), 1.0);
}
@vertex fn vs_shadow(@location(0) pos: vec3f, i: I) -> @builtin(position) vec4f { return clip(planted(pos, i)); }
@fragment fn fs_shadow() {}
