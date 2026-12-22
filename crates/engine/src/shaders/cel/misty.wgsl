// Fin de l'image dessinée quand l'air se voit : brume et rayons, halo, étalonnage, vignette et fondu.
@group(1) @binding(0) var t_color: texture_2d<f32>;
@group(1) @binding(1) var t_air: texture_2d<f32>;
@group(1) @binding(2) var t_depth: texture_depth_multisampled_2d;
@group(1) @binding(3) var t_glow: texture_2d<f32>;
@group(1) @binding(4) var smp: sampler;

fn away(d: f32) -> f32 { return F.lens.x * F.lens.y / (F.lens.y - d * (F.lens.y - F.lens.x)); }

// Seize relevés effacent la grille de l'air ; ceux d'une autre distance comptent peu, la brume ne bave pas sur les contours.
fn air_at(at: vec2u) -> vec4f {
  let size = vec2i(textureDimensions(t_air));
  let full = textureDimensions(t_depth);
  let here = away(textureLoad(t_depth, at, 0));
  let base = (vec2i(at) - 1) / 2 - 1;
  var sum = vec4f(0.0);
  var all = 0.0;
  for (var i = 0; i < 16; i++) {
    let q = clamp(base + vec2i(i % 4, i / 4), vec2i(0), size - 1);
    let d = away(textureLoad(t_depth, min(vec2u(q) * 2u, full - 1u), 0));
    let w = 1.0 / (0.15 + abs(d - here));
    sum += textureLoad(t_air, q, 0) * w;
    all += w;
  }
  return sum / all;
}
fn grade(x: vec3f) -> vec3f {
  var c = max(x - BLACK, vec3f(0.0)) / (1.0 - BLACK);
  c = c * 1.1 / (c * 0.1 + 1.0);   // épaule douce pour ce qui brille
  c = mix(vec3f(dot(c, vec3f(0.2126, 0.7152, 0.0722))), c, COLOUR);
  return pow(max(c, vec3f(0.0)), vec3f(CONTRAST));
}
@fragment fn post(v: Screen) -> @location(0) vec4f {
  let at = vec2u(v.clip.xy);
  let c = textureLoad(t_color, at, 0);
  if (F.lens.z > 0.5) {
    // la vignette du menu n'a pas d'air pour éclaircir ses ombres : un monde très noir y serait illisible
    let lift = 1.0 + max(BLACK - 0.006, 0.0) * 150.0;
    return vec4f(to_srgb(grade(c.rgb / max(c.a, 0.001) * lift)) * c.a, c.a);
  }
  let air = air_at(at);
  let glow = textureSampleLevel(t_glow, smp, v.uv, 0.0).rgb;
  let lit = grade(c.rgb * air.a + air.rgb + glow * HALO);
  let k = mix(1.0, CORNERS, smoothstep(0.65, 1.45, length((v.uv - 0.5) * vec2f(1.7, 1.75))));
  let grain = (fract(sin(dot(v.clip.xy, vec2f(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0; // cache les paliers de la brume
  return vec4f(to_srgb(mix(STUDIO_FAR, lit * k, F.lens.w)) + grain, 1.0);
}
