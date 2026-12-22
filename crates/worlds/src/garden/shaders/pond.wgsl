// L'étang et le bassin de la grotte. Les formes sont découpées à la résolution de l'écran :
// chaque pixel d'art décide pour lui-même. params[0].x : 0 étang, 1 bassin
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var data: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;

struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f) -> V { let w = to_world(pos); return V(clip(w), w); }

fn at(q: vec2f) -> vec2f { return textureSampleLevel(data, smp, vec2f((q.x + S) / (S * 2.0), 1.0 - (q.y + S) / (S * 2.0)), 0.0).rg; }
fn ring(p: vec2f, c: vec2f, period: f32, phase: f32) -> f32 {
  let t = fract(now() / period + phase);
  return step(abs(length(p - c) - t * 0.95), max(0.04, art_px() * 0.7)) * step(t, 0.8) * step(0.06, t);
}
fn pond(p: vec2f, rip: f32) -> vec3f {
  let t = now();
  let d = at(p).r;
  let deep = d + (rip - 0.5) * 0.34;
  var c = mix(SHALLOW, MID, step(0.12, deep));
  c = mix(c, DEEP, step(0.3, deep));
  c = mix(c, ABYSS, step(0.52, deep));
  c = mix(c, GLINT, step(0.6, rip) * step(rip, 0.632) * 0.85);
  let rings = min(1.0, ring(p, vec2f(1.9, 3.0), 4.2, 0.0) + ring(p, vec2f(3.1, 1.75), 5.3, 0.4) + ring(p, vec2f(2.4, 2.1), 6.1, 0.75));
  c = mix(c, RING, rings * 0.8);
  c = mix(c, LAP, step(d, sin(t * 1.3 + p.x * 3.0 + p.y * 2.0) * 0.018 + 0.045));
  // le ruisseau accélère vers le bord
  let rush = step(3.95, p.x) * step(0.66, fract(p.x * 0.9 - t * 1.1 + floor(p.y * 14.0) * 0.37));
  return mix(c, RUSH, rush * 0.75);
}
fn basin(p: vec2f, rip: f32) -> vec3f {
  let t = now();
  let far = length(p - vec2f(S + 0.33, 2.5));
  let waves = step(0.72, fract(far * 2.2 - t * 0.9 + rip * 0.5));
  var c = mix(DEEP, MID, step(0.5, rip));
  c = mix(c, WAVE, waves * step(far, 1.15) * 0.8);
  return mix(c, FOAM, step(far, sin(t * 5.0 + p.y * 9.0) * 0.05 + 0.42));
}
@fragment fn fs(v: V) -> Out {
  let p = v.world.xz;
  let flow = vec2f(now() * -0.16, now() * 0.03);
  let rip = (at(p * 0.45 + flow).g + at(p * 0.45 - flow * 0.7 + 1.7).g) * 0.5;
  let n = view_normal(vec3f(0.0, 1.0, 0.0));
  if (P[0].x > 0.5) {
    let c = basin(p, rip);
    return Out(vec4f(lambert(c, n, v.world, v.world) + c * 0.2, 1.0), vec4f(n, 0.0));
  }
  return Out(vec4f(lambert(pond(p, rip), n, v.world, v.world), 1.0), vec4f(n, 0.0));
}
const SHALLOW = vec3f(0.1144353738, 0.6307571363, 0.5520114015); // #5fd0c4
const MID = vec3f(0.0368894504, 0.3967552307, 0.4564110232); // #36a9b4
const DEEP = vec3f(0.0176419545, 0.2383975738, 0.3613067798); // #2486a2
const ABYSS = vec3f(0.0116122452, 0.1441284708, 0.2704977910); // #1c6a8e
const GLINT = vec3f(0.3762621230, 0.8631572135, 0.7605245047); // #a5efe2
const RING = vec3f(0.5840784179, 0.9301108584, 0.8549926081); // #c9f7ee
const LAP = vec3f(0.8227857544, 1.0000000000, 0.9215818563); // #eafff6
const RUSH = vec3f(0.6866853124, 0.9646862479, 0.8962693534); // #d8fbf3
const WAVE = vec3f(0.5088813208, 0.9130986518, 0.8387990117); // #bdf5ec
const FOAM = vec3f(0.8879231179, 1.0000000000, 0.9646862479); // #f2fffb
