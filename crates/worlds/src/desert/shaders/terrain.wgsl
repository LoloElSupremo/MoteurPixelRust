// Le sable du désert : aplats, rides du vent, pistes, dalles, rives vertes, et des strates là où la roche se dresse.
// plan : distances à la piste, à l'eau, au dallage et à la roche, de −2 à 6 unités
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var plan: texture_2d<f32>;
@group(2) @binding(2) var plan_smp: sampler;

struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f) -> V {
  let w = to_world(pos);
  return V(clip(w), nrm, w);
}
fn hex(c: u32) -> vec3f { return pow(vec3f(f32(c >> 16u), f32((c >> 8u) & 255u), f32(c & 255u)) / 255.0, vec3f(2.2)); }
fn flat_noise(p: vec2f, k: f32) -> f32 { return noise(vec3f(p.x * k, 3.7, p.y * k)); }
// bord net, adouci sur un pixel : 1 quand d est négatif
fn cut(d: f32) -> f32 { let w = max(fwidth(d), 0.0001); return 1.0 - smoothstep(-w, w, d); }

fn slabs(p: vec2f) -> vec3f {
  // des rangées de dalles décalées, chacune de sa teinte
  let q = vec2f(dot(p, vec2f(0.8, 0.6)), dot(p, vec2f(-0.6, 0.8))) / vec2f(0.95, 0.62);
  let row = floor(q.y);
  let g = vec2f(q.x + fract(row * 0.37) , q.y);
  let i = floor(g);
  let f = abs(fract(g) - 0.5);
  let h = fract(sin(dot(i, vec2f(12.99, 78.23))) * 43758.5);
  let joint = max(cut(0.455 - f.x), cut(0.44 - f.y)) * (1.0 - smoothstep(0.12, 0.4, fwidth(g.y)));
  let tone = mix(hex(0xe2bf90u), hex(0xd0a678u), step(0.45, h));
  return mix(mix(tone, hex(0xf0d6acu), step(0.82, h)), hex(0xa27659u), joint * 0.85);
}

@fragment fn fs(v: V) -> @location(0) vec4f {
  let p = v.world;
  let m = textureSample(plan, plan_smp, (p.xz + P[0].x) / (P[0].x * 2.0)) * 8.0 - 2.0;
  let n = normalize(v.normal);
  let wob = flat_noise(p.xz, 1.6);
  let fine = flat_noise(p.xz, 5.0);

  // --- le sable, en deux tons, ridé par le vent
  var c = mix(hex(0xf2cf96u), hex(0xecc286u), cut(0.12 - flat_noise(p.xz, 0.32)));
  let r = dot(p.xz, vec2f(0.86, 0.51)) * 2.3 + flat_noise(p.xz, 0.7) * 2.6;
  let w = fwidth(r);
  let ridge = 1.0 - smoothstep(0.035, 0.05 + w, abs(fract(r) - 0.5));
  let blown = smoothstep(0.02, 0.1, flat_noise(p.xz + 40.0, 0.45)) * smoothstep(0.35, 0.8, m.r) * (1.0 - smoothstep(0.15, 0.5, w));
  c = mix(c, hex(0xd9a266u), ridge * blown * 0.55);
  // le flanc des dunes à l'abri du vent
  let lee = dot(n.xz, vec2f(0.86, 0.51)) + wob * 0.05;
  c = mix(c, hex(0xe0a86eu), cut(0.2 - lee) * 0.75);
  c = mix(c, hex(0xfbdfaau), cut(lee + 0.13) * 0.6);
  // au-dessus du ver, le sable se ride en cercles
  let pit = length(p.xz - P[1].xy);
  let ring = pit * 1.9 + wob * 0.35;
  c = mix(c, hex(0xd9995fu), cut(abs(fract(ring) - 0.5) - 0.12) * cut(pit - P[1].z) * 0.75);
  c = mix(c, hex(0xbd7a4eu), cut(pit - 0.9 + wob * 0.3) * 0.8);
  // cailloux et éclats clairs
  c = mix(c, hex(0xd6a06cu), cut(0.53 - flat_noise(p.xz + 9.0, 3.1)) * 0.6);
  c = mix(c, hex(0xfbe3b6u), cut(0.53 - flat_noise(p.xz + 70.0, 2.3)) * 0.6);

  // --- la piste, tassée, avec ses ornières
  let road = m.r + wob * 0.35;
  c = mix(c, hex(0xe7bb82u), cut(road - 0.22));
  c = mix(c, hex(0xdba774u), cut(road));
  c = mix(c, hex(0xcb935fu), cut(abs(m.r + 0.32 + fine * 0.05) - 0.035) * cut(-flat_noise(p.xz, 0.8) - 0.12) * 0.8);

  // --- autour de l'eau : herbe rase, puis sable mouillé
  let green = m.g + wob * 1.5 - 1.9;
  c = mix(c, hex(0xc9bd76u), cut(green - 0.25));
  c = mix(c, mix(hex(0xa5bd68u), hex(0x8aad5cu), cut(fine)), cut(green));
  c = mix(c, hex(0xd9ab78u), cut(m.g + wob * 0.3 - 0.45));
  c = mix(c, hex(0xc08f64u), cut(m.g + wob * 0.15 - 0.12));

  // --- les dalles, que le sable grignote
  c = mix(c, hex(0xd3a06cu), cut(m.b - 0.1));
  c = mix(c, slabs(p.xz), cut(m.b) * cut(0.02 - abs(m.b + 0.9) - 0.4 * step(fine, 0.22)));

  // --- la roche : dessus roux, parois en strates
  let top = cut(m.a + 0.25 + wob * 0.5) * step(0.9, p.y);
  c = mix(c, mix(hex(0xe3a872u), hex(0xd8965fu), cut(flat_noise(p.xz, 0.9) - 0.12)), top * cut(0.0 - m.r));
  let y = p.y + noise(p * vec3f(0.5, 0.0, 0.5)) * 0.5 + noise(p * vec3f(1.9, 1.2, 1.9)) * 0.12;
  let band = floor(y * 2.4);
  let k = fract(sin(band * 91.7) * 437.5);
  var wall = mix(hex(0xd98d5cu), hex(0xc06f50u), step(0.35, k));
  wall = mix(wall, hex(0xeab586u), step(0.62, k));
  wall = mix(wall, hex(0xa65a50u), step(0.84, k));
  wall = mix(wall, hex(0x7f4448u), cut(abs(fract(y * 2.4) - 0.04) - 0.035) * 0.7);
  // fissures
  let crack = abs(noise(vec3f(p.x * 1.1 + p.z * 0.7, p.y * 0.3, p.z * 1.1 - p.x * 0.7) + noise(p * 0.9) * 1.6)) + max(0.0, 0.1 - noise(p * 0.8 + 30.0)) * 0.5;
  wall = mix(wall, hex(0x7f4448u), cut(crack - 0.018) * 0.7);
  c = mix(c, wall, cut(n.y - 0.74) * cut(m.a - 0.7) * step(0.1, p.y));

  return vec4f(haze(cel(c, n, p, v.clip), p), 1.0);
}
