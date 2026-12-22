fn to_srgb(c: vec3f) -> vec3f {
  return select(pow(c, vec3f(0.41666)) * 1.055 - 0.055, c * 12.92, c <= vec3f(0.0031308));
}
