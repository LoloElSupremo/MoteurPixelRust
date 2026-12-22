// Boîte à outils du rendu dessiné. Les constantes du style (KEY, TINT, FOG, EDGE…) sont écrites par cel/mod.rs.

fn now() -> f32 { return F.sun.w; }
fn ink_width() -> f32 { return F.sun_right.w; }
fn grown() -> f32 { return F.sun_up.w; }
fn yaw() -> f32 { return F.half.x; }
fn eye() -> vec3f { return F.camera[3].xyz; }
fn to_world(p: vec3f) -> vec3f { return (O.model * vec4f(p, 1.0)).xyz; }
fn clip(world: vec3f) -> vec4f { return F.proj * vec4f((F.view * vec4f(world, 1.0)).xyz, 1.0); }

// ---------------------------------------------------------------- bruit de Perlin (celui de MaterialX)
fn rotl(x: u32, k: u32) -> u32 { return (x << k) | (x >> (32u - k)); }
fn hash3(x: i32, y: i32, z: i32) -> u32 {
  const seed = 0xdeadbeefu + 12u + 13u;
  var a = seed + u32(x);
  var b = seed + u32(y);
  var c = seed + u32(z);
  c ^= b; c -= rotl(b, 14u);
  a ^= c; a -= rotl(c, 11u);
  b ^= a; b -= rotl(a, 25u);
  c ^= b; c -= rotl(b, 16u);
  a ^= c; a -= rotl(c, 4u);
  b ^= a; b -= rotl(a, 14u);
  c ^= b; c -= rotl(b, 24u);
  return c;
}
fn slope(hash: u32, p: vec3f) -> f32 {
  let h = hash & 15u;
  let u = select(p.y, p.x, h < 8u);
  let v = select(select(p.z, p.x, h == 12u || h == 14u), p.y, h < 4u);
  return select(u, -u, (h & 1u) != 0u) + select(v, -v, (h & 2u) != 0u);
}
fn noise(p: vec3f) -> f32 {
  let i = floor(p);
  let f = p - i;
  let n = vec3i(i);
  let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var v: array<f32, 8>;
  for (var k = 0; k < 8; k++) {
    let o = vec3i(k & 1, (k >> 1u) & 1, k >> 2u);
    v[k] = slope(hash3(n.x + o.x, n.y + o.y, n.z + o.z), f - vec3f(o));
  }
  return 0.982 * mix(mix(mix(v[0], v[1], w.x), mix(v[2], v[3], w.x), w.y), mix(mix(v[4], v[5], w.x), mix(v[6], v[7], w.x), w.y), w.z);
}

// ---------------------------------------------------------------- lumière
fn sunlight(p: vec3f, n: vec3f, at: vec4f) -> f32 {
  let s = F.shadow * vec4f(p + n * F.rim_dir.w, 1.0);
  let c = vec3f(s.x, 1.0 - s.y, s.z + F.key.w);
  if (any(c.xy < vec2f(0.0)) || any(c.xy > vec2f(1.0)) || c.z > 1.0) { return 1.0; }
  let phi = fract(52.9829189 * fract(dot(at.xy, vec2f(0.06711056, 0.00583715)))) * 6.28318530718;
  let size = 1.0 / f32(textureDimensions(shadow_map).x);
  var sum = 0.0;
  for (var i = 0; i < 5; i++) {
    let a = f32(i) * 2.399963229728653 + phi;
    sum += textureSampleCompareLevel(shadow_map, shadow_cmp, c.xy + vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / 5.0) * size, c.z);
  }
  return sum * 0.2;
}
fn haze(c: vec3f, p: vec3f) -> vec3f { return mix(c, FOG, smoothstep(NEAR, FAR, length(p.xz))); }
fn bands(x: f32, n: f32, s: f32) -> f32 {
  let v = x * n;
  let f = floor(v);
  return (f + smoothstep(0.5 - s, 0.5 + s, v - f)) / n;
}
// Chaque lampe éclaire par anneaux, comme un peintre les poserait.
fn lamplight(p: vec3f, n: vec3f, s: f32) -> vec3f {
  var sum = vec3f(0.0);
  for (var i = 0; i < 6; i++) {
    let l = F.lamps[i];
    let d = l.at.xyz - p;
    let q = length(d) + 0.001;
    let k = clamp(max(1.0 - q / l.at.w, 0.0) * (dot(n, d / q) * 0.5 + 0.5) * l.color.w, 0.0, 1.0);
    sum += l.color.rgb * bands(k, 4.0, s);
  }
  return sum * GLOW;
}
fn aplat(base: vec3f, n: vec3f, p: vec3f, at: vec4f) -> vec3f {
  let d = dot(n, F.sun.xyz) + noise(p * vec3f(2.2, 3.8, 2.2)) * PAINT; // le bord de l'ombre tel qu'un pinceau le laisse
  let sh = smoothstep(0.18, 0.82, sunlight(p, n, at));
  let t = smoothstep(EDGE - SOFT, EDGE + SOFT, d) * sh;
  let h = smoothstep(HIGH - SOFT, HIGH + SOFT, d) * sh;
  // en gravure, ce qui est trop fin pour les hachures garde un peu de leur papier
  var c = mix(base * mix(TINT, KEY, HATCH_PAPER * 0.4), base * KEY, t) + base * h * LIGHT + (base * 0.75 + 0.05) * lamplight(p, n, 0.07);
  let v = normalize(eye() - p);
  let f = 1.0 - max(dot(n, v), 0.0);
  c += base * FILL * (1.0 - t) * (smoothstep(0.42, 0.5, dot(n, v) + n.y * 0.25) * 0.6 + 0.4);
  c += RIM * smoothstep(0.62, 0.62 + SOFT + 0.04, f) * (n.y * 0.5 + 0.5) * RIM_POWER * (base + 0.12);
  return c;
}

// ---------------------------------------------------------------- gravure
// Tailles parallèles, tenues au monde : l'écart, en pixels, reste le même quand on s'approche, car une
// taille sur deux naît ou s'éteint. dark : part du blanc que l'encre mange.
fn tailles(p: vec3f, dir: vec3f, wob: f32, dark: f32) -> f32 {
  let u = dot(p, dir);
  let w = max(length(vec2f(dpdx(u), dpdy(u))), 0.00001);
  let gap = max(F.half.w / HATCH, 3.0);
  let o = log2(w * gap);
  let s = exp2(floor(o) + 1.0);
  let v = (u + wob) / s;
  let one = abs(fract(v + 0.5) - 0.5) * s / w;
  let two = abs(fract(v) - 0.5) * s / w;
  let k = dark * gap * 0.5;
  let j = k * (1.0 - fract(o));
  let a = (1.0 - smoothstep(k - 0.6, k + 0.6, one)) * smoothstep(0.1, 0.7, k);
  let b = (1.0 - smoothstep(j - 0.6, j + 0.6, two)) * smoothstep(0.1, 0.7, j);
  return max(a, b);
}
// L'ombre n'est plus une couleur : c'est la même matière, sous des tailles qui s'épaississent puis se croisent.
fn engraved(base: vec3f, n: vec3f, p: vec3f, at: vec4f) -> vec3f {
  let rough = noise(p * vec3f(2.2, 3.8, 2.2));
  let d = dot(n, F.sun.xyz) + rough * PAINT;
  let sh = smoothstep(0.18, 0.82, sunlight(p, n, at));
  let t = smoothstep(EDGE - SOFT, EDGE + SOFT, d) * sh;
  let h = smoothstep(HIGH - SOFT, HIGH + SOFT, d) * sh;
  let lamps = lamplight(p, n, 0.07);
  let form = smoothstep(-0.9, EDGE + 0.1, d);
  let v = normalize(eye() - p);
  let edge = 1.0 - max(dot(n, v), 0.0);
  let light = mix(form * (0.3 + 0.25 * sh), 1.0, t * (0.72 + 0.28 * smoothstep(EDGE, HIGH, d))) + dot(lamps, vec3f(0.5)) - smoothstep(0.45, 0.9, edge) * 0.12;
  let dark = 1.0 - clamp(light, 0.0, 1.0);
  let wob = (rough * 0.5 + noise(p * 0.9)) * 0.05;
  let one = tailles(p, vec3f(0.3, 0.73, 0.62), wob, smoothstep(0.12, 0.95, dark) * 0.62);
  let two = tailles(p, vec3f(-0.71, 0.58, -0.4), wob, smoothstep(0.58, 1.0, dark) * 0.55);
  var c = mix(base * mix(TINT, KEY, HATCH_PAPER), base * KEY, t) + base * h * LIGHT + (base * 0.75 + 0.05) * lamps;
  c += RIM * smoothstep(0.62, 0.62 + SOFT + 0.04, edge) * (n.y * 0.5 + 0.5) * RIM_POWER * (base + 0.12);
  return mix(c, INK, max(one, two));
}
fn cel(base: vec3f, n: vec3f, p: vec3f, at: vec4f) -> vec3f {
  if (HATCH > 0.0) { return engraved(base, n, p, at); }
  return aplat(base, n, p, at);
}
