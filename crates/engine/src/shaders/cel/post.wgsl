// Fin de l'image dessinée : vignette, fondu depuis la couleur de la page.
@group(1) @binding(0) var t_color: texture_2d<f32>;
@fragment fn post(v: Screen) -> @location(0) vec4f {
  let c = textureLoad(t_color, vec2u(v.clip.xy), 0);
  if (F.lens.z > 0.5) { return vec4f(to_srgb(c.rgb), c.a); }
  let k = mix(1.0, 0.72, smoothstep(0.75, 1.45, length((v.uv - 0.5) * vec2f(1.7, 1.75))));
  return vec4f(to_srgb(mix(STUDIO_FAR, c.rgb * k, F.lens.w)), 1.0);
}
