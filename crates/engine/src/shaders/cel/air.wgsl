// L'air d'un monde dessiné, à demi-résolution : on suit chaque regard à travers la brume et les rayons.
// rgb : lumière ajoutée ; a : part de l'image qui passe encore.
@group(1) @binding(0) var t_depth: texture_depth_multisampled_2d;

const STEPS = 26;
const TOP = 9.5;       // plus haut que les arbres et le moulin
const SPILL = 7.0;     // la brume déborde du bloc, et se perd

fn cloud(q: vec2f) -> vec2f { return textureSampleLevel(cloud_tex, cloud_smp, q, 0.0).rg; }
// Trouées du ciel : des nuages qui passent, lus en travers du soleil. Le long de la lumière, rien ne change : ce sont des rayons.
fn gaps(p: vec3f) -> f32 {
  let t = now();
  let q = vec2f(dot(p, F.sun_right.xyz), dot(p, F.sun_up.xyz));
  let v = cloud(q * 0.043 + vec2f(t * 0.0045, t * -0.003)).r * 0.6 + cloud(q * 0.13 + vec2f(t * -0.012, t * 0.009)).g * 0.4;
  return smoothstep(0.98 - OPEN, 1.2 - OPEN, v);
}
fn lit(p: vec3f) -> f32 {
  let q = F.shadow * vec4f(p, 1.0);
  let c = vec3f(q.x, 1.0 - q.y, q.z - 0.002);
  let within = step(abs(c.x - 0.5), 0.499) * step(abs(c.y - 0.5), 0.499) * step(c.z, 1.0);
  return mix(1.0, textureSampleCompareLevel(shadow_map, shadow_cmp, c.xy, c.z), within);
}
// Bancs de brume qui glissent au ras du sol.
fn banks(p: vec3f) -> f32 {
  let t = now();
  let a = cloud(p.xz * 0.028 + vec2f(t * 0.0038, t * 0.0016)).r;
  let b = cloud(vec2f(p.x + p.y * 0.5, p.z - p.y * 0.4) * 0.085 + vec2f(t * -0.006, t * 0.0085)).g;
  return smoothstep(0.3, 0.85, a * 0.62 + b * 0.38);
}

@fragment fn air(v: Screen) -> @location(0) vec4f {
  let at = min(vec2u(v.clip.xy) * 2u, textureDimensions(t_depth) - 1u);
  let deep = textureLoad(t_depth, at, 0);
  let ndc = vec2f(v.uv.x * 2.0 - 1.0, 1.0 - v.uv.y * 2.0);
  let look = vec3f(ndc.x / F.proj[0][0], ndc.y / F.proj[1][1], -1.0);
  let away = F.lens.x * F.lens.y / (F.lens.y - deep * (F.lens.y - F.lens.x)); // le long de l'axe du regard
  let start = eye();
  let dir = F.camera[0].xyz * look.x + F.camera[1].xyz * look.y - F.camera[2].xyz;
  let show = F.lens.w * smoothstep(1.2, 3.4, grown());

  // seul compte l'air entre la cime des arbres et le sol, au-dessus du bloc et un peu autour
  let size = SIZE + SPILL;
  var near = max((start.y - TOP) / -dir.y, F.lens.x);
  var far = away;
  let ta = (vec2f(-size) - start.xz) / dir.xz;
  let tb = (vec2f(size) - start.xz) / dir.xz;
  let lo = min(ta, tb);
  let hi = max(ta, tb);
  near = max(near, max(lo.x, lo.y));
  far = min(far, min(hi.x, hi.y));
  if (dir.y >= 0.0 || far <= near || show < 0.002) { return vec4f(0.0, 0.0, 0.0, 1.0); }

  let leg = (far - near) / f32(STEPS);
  let span = leg * length(dir);
  // un départ décalé par pixel, sur une grille de 4 × 4 que la finition efface
  let cell = vec2u(v.clip.xy) % 4u;
  let jitter = (f32((array<u32, 16>(0u, 8u, 2u, 10u, 12u, 4u, 14u, 6u, 3u, 11u, 1u, 9u, 15u, 7u, 13u, 5u))[cell.y * 4u + cell.x]) + 0.5) / 16.0;
  var light = vec3f(0.0);
  var through = 1.0;
  for (var i = 0; i < STEPS; i++) {
    let p = start + dir * (near + leg * (f32(i) + jitter));
    let beside = max(abs(p.x), abs(p.z)) - SIZE;
    let over = 1.0 - smoothstep(-0.5, SPILL, beside);
    let low = exp(-max(p.y + 0.35, 0.0) / MIST_TALL) * (1.0 - smoothstep(0.0, 7.0, -p.y));
    let mist = MIST_THICK * low * (banks(p) * 0.9 + 0.1) * over;
    let thin = VEIL * over * (1.0 - smoothstep(TOP * 0.6, TOP, p.y));
    let sun = gaps(p) * lit(p);
    let thick = (mist + thin) * show;
    // la brume est claire où le soleil la touche, sourde ailleurs ; le voile, lui, ne fait que porter les rayons
    var tint = MIST * (0.5 + 0.5 * sun) * mist + (RAY * RAY_POWER * sun + MIST * 0.1) * thin + RAY * RAY_POWER * 0.12 * sun * mist;
    for (var k = 0; k < 6; k++) {
      let l = F.lamps[k];
      let q = max(1.0 - length(l.at.xyz - p) / (l.at.w * 1.1), 0.0);
      tint += l.color.rgb * l.color.w * q * q * q * (mist + thin + 0.012) * LAMP_AIR;
    }
    let kept = exp(-thick * span);
    light += through * tint * show * (1.0 - kept) / max(thick, 0.00001);
    through *= kept;
  }
  return vec4f(light, through);
}
