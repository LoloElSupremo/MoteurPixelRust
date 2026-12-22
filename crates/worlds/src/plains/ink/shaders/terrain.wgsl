// Le sol de la plaine en aplats : herbes, route, champ, rives, dalles, et des strates là où la falaise se dresse.
// params[0] : demi-zone, 1 pour la plaine morte ; params[1] : l'arène. Le plan donne des distances de −2 à 6 unités.
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var plan: texture_2d<f32>;
@group(2) @binding(2) var plan_smp: sampler;
@group(2) @binding(3) var more: texture_2d<f32>;
@group(2) @binding(4) var more_smp: sampler;
@group(2) @binding(5) var pal: texture_2d<f32>;
@group(2) @binding(6) var pal_smp: sampler;

struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f) -> V {
  let w = to_world(pos);
  return V(clip(w), nrm, w);
}
fn tone(i: i32) -> vec3f { return textureLoad(pal, vec2i(i, 0), 0).rgb; }
fn flat_noise(p: vec2f, k: f32) -> f32 { return noise(vec3f(p.x * k, 3.7, p.y * k)); }
// bord net, adouci sur un pixel : 1 quand d est négatif
fn cut(d: f32) -> f32 { let w = max(fwidth(d), 0.0001); return 1.0 - smoothstep(-w, w, d); }
fn chance(i: vec2f) -> f32 { return fract(sin(dot(i, vec2f(12.99, 78.23))) * 43758.5); }

fn stone(h: f32) -> vec3f { return mix(mix(tone(14), tone(15), step(0.42, h)), tone(16), step(0.82, h)); }
// Des rangées de dalles décalées, chacune de sa teinte. a : 1 sur un joint
fn slabs(p: vec2f) -> vec4f {
  let q = vec2f(dot(p, vec2f(0.8, 0.6)), dot(p, vec2f(-0.6, 0.8))) / vec2f(0.95, 0.62);
  let row = floor(q.y);
  let g = vec2f(q.x + fract(row * 0.37), q.y);
  let f = abs(fract(g) - 0.5);
  return vec4f(stone(chance(floor(g))), max(cut(0.455 - f.x), cut(0.44 - f.y)) * (1.0 - smoothstep(0.12, 0.4, fwidth(g.y))));
}
// Des anneaux de dalles autour de l'étoile gravée.
fn rings(q: vec2f) -> vec4f {
  let d = length(q);
  let ring = floor(d / 0.8);
  let n = max(ring * 6.0 + 4.0, 6.0);
  let u = (atan2(q.y, q.x) / 6.2831853 + 0.5) * n + ring * 0.37;
  let side = abs(fract(u) - 0.5) * max(d, 0.6) * 6.2831853 / n;
  let wide = 0.5 * max(d, 0.6) * 6.2831853 / n;
  let joint = max(cut(0.36 - abs(d / 0.8 - ring - 0.5) * 0.8), 1.0 - smoothstep(0.03, 0.05, wide - side));
  return vec4f(stone(chance(vec2f(floor(u) - n * floor(u / n), ring + 40.0))), joint);
}

@fragment fn fs(v: V) -> @location(0) vec4f {
  let p = v.world;
  let uv = (p.xz + P[0].x) / (P[0].x * 2.0);
  let m = textureSample(plan, plan_smp, uv) * 8.0 - 2.0;    // route, eau, champ, dallage
  let k = textureSample(more, more_smp, uv);                 // falaise, ombre, sécheresse
  let cliff = k.r * 8.0 - 2.0;
  let dead = P[0].y;
  let n = normalize(v.normal);
  let wob = flat_noise(p.xz, 1.6);
  let fine = flat_noise(p.xz, 5.0);

  // --- l'herbe, en larges taches, avec des coups de pinceau
  let dry = cut(0.5 - k.b - wob * 0.08);
  let broad = flat_noise(p.xz, 0.45);
  var c = mix(tone(1), tone(0), cut(broad + wob * 0.25 + 0.1));
  c = mix(c, tone(2), cut(0.2 - broad - wob * 0.2));
  c = mix(c, mix(tone(3), tone(4), cut(0.05 - broad)), dry);
  let brush = noise(vec3f(p.x * 3.2 + p.z * 1.4, 1.0, p.z * 7.5 - p.x * 3.4));
  c = mix(c, mix(tone(2), tone(4), dry), cut(0.33 - brush) * 0.6);
  c = mix(c, mix(tone(0), tone(3), dry), cut(0.33 + brush) * 0.6);
  // petites fleurs, au loin dans l'herbe
  let g = floor(p.xz * 2.2);
  let h = chance(g + 7.0);
  let bloom = length(fract(p.xz * 2.2) - 0.3 - 0.4 * vec2f(chance(g + 3.0), chance(g + 11.0)));
  c = mix(c, mix(tone(26), tone(27), step(0.985, h)), cut(bloom - 0.085) * step(0.94 + dead * 0.03, h) * (1.0 - smoothstep(0.1, 0.4, fwidth(p.x) * 2.2)));
  // sous les arbres
  c = mix(c, tone(24), cut(0.3 - k.g - wob * 0.18) * 0.85);

  // --- champ labouré
  let field = m.b + wob * 0.16;
  let furrow = fract(p.z / 0.34 + wob * 0.12);
  c = mix(c, mix(tone(9), tone(10), cut(0.24 - abs(furrow - 0.5))), cut(field));

  // --- la route, tassée, avec ses ornières et ses cailloux
  let road = m.r + wob * 0.4;
  c = mix(c, tone(6), cut(road - 0.13));
  c = mix(c, tone(5), cut(road));
  c = mix(c, tone(7), cut(abs(m.r + 0.36 + fine * 0.06) - 0.045) * cut(-flat_noise(p.xz, 0.8) - 0.14) * 0.8);
  c = mix(c, tone(8), cut(0.5 - flat_noise(p.xz + 9.0, 3.1)) * cut(road + 0.08) * 0.8);
  c = mix(c, tone(1), cut(0.44 - flat_noise(p.xz + 30.0, 1.7)) * cut(road + 0.05));

  // --- places dallées
  let paved = slabs(p.xz);
  let worn = flat_noise(p.xz + 50.0, 0.8) + fine * 0.2;
  let there = cut(m.a + wob * 0.6) * cut(-worn - 0.2);
  c = mix(c, mix(paved.rgb, tone(17), paved.a * 0.85), there);

  // --- l'arène
  let q = p.xz - P[1].xy;
  let d = length(q);
  let r = rings(q);
  var floor_ = mix(r.rgb, tone(17), r.a * 0.85);
  floor_ = mix(floor_, tone(25), cut(0.3 - flat_noise(p.xz + 5.0, 1.1) - fine * 0.15) * 0.8);
  let star = pow(abs(cos(atan2(q.y, q.x) * 4.0)), 0.6) * 2.6 + 1.2;
  let engraved = max(cut(abs(d - star) - 0.085), cut(abs(d - 4.3) - 0.07));
  let within = cut(d - P[1].z + 0.4 + wob * 0.4);
  c = mix(c, mix(floor_, tone(18), engraved), within);

  // --- les rives
  let bank = m.g + wob * 0.14;
  c = mix(c, tone(11), cut(bank - 0.3));
  c = mix(c, tone(12), cut(bank - 0.1));
  c = mix(c, tone(13), cut(bank + 0.12));

  // --- la falaise, en strates
  let y = p.y + noise(p * vec3f(0.5, 0.0, 0.5)) * 0.5 + noise(p * vec3f(1.9, 1.2, 1.9)) * 0.12;
  let layer = fract(sin(floor(y * 2.4) * 91.7) * 437.5);
  var wall = mix(tone(19), tone(20), step(0.35, layer));
  wall = mix(wall, tone(21), step(0.62, layer));
  wall = mix(wall, tone(22), step(0.84, layer));
  wall = mix(wall, tone(23), cut(abs(fract(y * 2.4) - 0.04) - 0.035) * 0.7);
  let crack = abs(noise(vec3f(p.x * 1.1 + p.z * 0.7, p.y * 0.3, p.z * 1.1 - p.x * 0.7) + noise(p * 0.9) * 1.6)) + max(0.0, 0.1 - noise(p * 0.8 + 30.0)) * 0.5;
  wall = mix(wall, tone(23), cut(crack - 0.018) * 0.7);
  c = mix(c, wall, cut(n.y - 0.76) * cut(abs(cliff) - 1.6) * step(0.1, p.y));

  var lit = cel(c, n, p, v.clip);
  // sur la plaine morte, la gravure couve encore
  let pulse = 0.75 + 0.25 * sin(now() * 0.9 + d * 1.4);
  lit += tone(18) * engraved * within * dead * pulse * 2.4;
  return vec4f(haze(lit, p), 1.0);
}
