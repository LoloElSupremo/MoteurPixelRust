// Le sol gris du studio. params[0] : demi-largeur du bloc
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f) -> V { let w = to_world(pos); return V(clip(w), w); }
@fragment fn fs(v: V) -> @location(0) vec4f {
  let size = P[0].x;
  let k = (size / 5.75) * (size / 5.75);
  let p = v.world.xz;
  let away = dot(p, p);
  let g = (p + size) / (size * 2.0 / STUDIO_TILES);
  let w = max(fwidth(g), vec2f(0.00001));
  let q = abs(fract(g - 0.5) - 0.5) / w;
  let l = (1.0 - smoothstep(vec2f(0.35), vec2f(1.15), q)) * (1.0 - smoothstep(vec2f(0.12), vec2f(0.4), w));
  let c = mix(mix(STUDIO_FAR, STUDIO_FLOOR, exp(away / (-190.0 * k))), STUDIO_LINE, max(l.x, l.y) * exp(away / (-420.0 * k)) * STUDIO_LINES);
  let beside = abs(p) - (size - 0.5);
  let edge = length(max(beside, vec2f(0.0))) + min(max(beside.x, beside.y), 0.0);
  let contact = smoothstep(-0.7, 2.6, edge) * 0.62 + 0.38;
  let at = p - vec2f(-2.0, 2.0);
  let pool = exp(dot(at, at) / (-95.0 * k));
  let grain = (fract(sin(dot(v.clip.xy, vec2f(12.9898, 78.233))) * 43758.5453) - 0.5) * 0.0016; // cache les paliers d'un dégradé si sombre
  return vec4f(c * (KEY * pool * POOL * sunlight(v.world, vec3f(0.0, 1.0, 0.0), v.clip) + 1.0) * contact + grain, 1.0);
}
