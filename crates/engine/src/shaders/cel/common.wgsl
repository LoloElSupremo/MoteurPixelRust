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
fn cel(base: vec3f, n: vec3f, p: vec3f, at: vec4f) -> vec3f {
  let d = dot(n, F.sun.xyz) + noise(p * vec3f(2.2, 3.8, 2.2)) * PAINT; // le bord de l'ombre tel qu'un pinceau le laisse
  let sh = smoothstep(0.18, 0.82, sunlight(p, n, at));
  let t = smoothstep(EDGE - SOFT, EDGE + SOFT, d) * sh;
  let h = smoothstep(HIGH - SOFT, HIGH + SOFT, d) * sh;
  var c = mix(base * TINT, base * KEY, t) + base * h * LIGHT + (base * 0.75 + 0.05) * lamplight(p, n, 0.07);
  let v = normalize(eye() - p);
  let f = 1.0 - max(dot(n, v), 0.0);
  c += base * FILL * (1.0 - t) * (smoothstep(0.42, 0.5, dot(n, v) + n.y * 0.25) * 0.6 + 0.4);
  c += RIM * smoothstep(0.62, 0.62 + SOFT + 0.04, f) * (n.y * 0.5 + 0.5) * RIM_POWER * (base + 0.12);
  return c;
}
