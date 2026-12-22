// Trait d'encre d'un modèle planté des milliers de fois. params : comme crop.wgsl
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct I {
  @location(8) at: vec4f,     // lieu, lacet
  @location(9) size: vec4f,   // taille, balancement
  @location(10) tint: vec4f,  // teinte, seconde où il pousse
}
struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }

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
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) hull: vec3f, i: I) -> V {
  let k = length(hull);
  let out = normalize(turned(hull / i.size.xyz, i.at.w) + vec3f(0.0, 0.00001, 0.0)) * k;
  let w = planted(pos, i) + out * ink_width() * step(i.tint.w, grown());
  return V(clip(w), w);
}
@fragment fn fs(v: V) -> @location(0) vec4f { return vec4f(haze(INK, v.world), 1.0); }
