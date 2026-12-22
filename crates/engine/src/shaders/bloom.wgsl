// Halo autour de ce qui brille. BLUR_* sont écrits par render/bloom.rs.
struct Bloom { params: vec4f }   // passe claire : seuil ; flou : direction × taille d'un texel ; mélange : force, rayon
@group(0) @binding(0) var<uniform> B: Bloom;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

@fragment fn bright(v: Screen) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(src));
  let t = textureLoad(src, vec2u(clamp(floor(clamp(v.uv, vec2f(0.0), vec2f(1.0)) * size), vec2f(0.0), size - 1.0)), 0);
  let c = select(vec4f(0.0), min(t, vec4f(65504.0)), t > vec4f(0.0));
  return c * smoothstep(B.params.x, B.params.x + 0.01, dot(c.rgb, vec3f(0.2126, 0.7152, 0.0722)));
}
