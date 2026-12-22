// Rivière, lac, et bassin sous la cascade. Les formes sont découpées à la résolution de l'écran.
// params[0] : 1 pour le bassin, puis son centre x, z
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var data: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;

struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f) -> V { let w = to_world(pos); return V(clip(w), w); }

fn at(q: vec2f) -> vec3f { return textureSampleLevel(data, smp, vec2f((q.x + S) / (S * 2.0), 1.0 - (q.y + S) / (S * 2.0)), 0.0).rgb; }

fn open_water(p: vec2f, here: vec3f) -> vec3f {
  let t = now();
  let way = vec2f(0.93, -0.37);        // sens du courant
  let speed = mix(0.1, 0.62, here.b);
  // un bruit étiré le long du courant
  let q = vec2f(dot(p, way), dot(p, vec2f(-way.y, way.x)));
  let s = vec2f(mix(0.45, 0.26, here.b), mix(0.45, 0.8, here.b));
  let rip = (at((q - vec2f(t * speed, 0.0)) * s).g + at((q - vec2f(t * speed * 0.6, 0.0)) * s * 1.3 + 7.7).g) * 0.5;
  let deep = here.r + (rip - 0.5) * 0.34;
  var c = mix(SHALLOW, MID, step(0.14, deep));
  c = mix(c, DEEP, step(0.34, deep));
  c = mix(c, ABYSS, step(0.62, deep));
  c = mix(c, GLINT, step(0.6, rip) * step(rip, 0.632) * 0.85);
  // écume : filets dans le courant, frange sur la rive
  c = mix(c, FOAM, step(0.71, rip) * here.b * 0.7);
  c = mix(c, LAP, step(here.r, sin(t * 1.3 + p.x * 3.0 + p.y * 2.0) * 0.018 + 0.05));
  // elle accélère avant de tomber
  let rush = step(S - 1.8, p.x) * step(0.62, fract(p.x * 0.8 - t * 1.2 + floor(p.y * 14.0) * 0.37));
  return mix(c, FOAM, rush * 0.7);
}
fn basin(p: vec2f) -> vec3f {
  let t = now();
  let rip = at(p * 0.45 + vec2f(t * -0.16, t * 0.03)).g;
  let far = length(p - P[0].yz);
  var c = mix(DEEP, MID, step(0.5, rip));
  c = mix(c, GLINT, step(0.72, fract(far * 2.2 - t * 0.9 + rip * 0.5)) * step(far, 1.7) * 0.8);
  return mix(c, FOAM, step(far, sin(t * 5.0 + p.y * 9.0) * 0.05 + 0.62));
}
@fragment fn fs(v: V) -> Out {
  let p = v.world.xz;
  let n = view_normal(vec3f(0.0, 1.0, 0.0));
  let here = at(p);
  if (P[0].x > 0.5) {
    let c = basin(p);
    return Out(vec4f(lambert(c, n, v.world, v.world) + c * 0.2, 1.0), vec4f(n, 0.0));
  }
  if (here.r <= 0.0) { discard; }
  return Out(vec4f(lambert(open_water(p, here), n, v.world, v.world), 1.0), vec4f(n, 0.0));
}
const SHALLOW = vec3f(0.1144353738, 0.6307571363, 0.5520114015); // #5fd0c4
const MID = vec3f(0.0368894504, 0.3967552307, 0.4564110232); // #36a9b4
const DEEP = vec3f(0.0176419545, 0.2383975738, 0.3613067798); // #2486a2
const ABYSS = vec3f(0.0116122452, 0.1441284708, 0.2704977910); // #1c6a8e
const GLINT = vec3f(0.3762621230, 0.8631572135, 0.7605245047); // #a5efe2
const LAP = vec3f(0.8227857544, 1.0000000000, 0.9215818563); // #eafff6
const FOAM = vec3f(0.6866853124, 0.9646862479, 0.8962693534); // #d8fbf3
