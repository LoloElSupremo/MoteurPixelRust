// Ombre d'un objet plein, sans découpe.
fn vs_plain(pos: vec3f) -> vec4f { return F.proj * vec4f((F.view * O.model * vec4f(pos, 1.0)).xyz, 1.0); }
@vertex fn vs_shadow(@location(0) pos: vec3f) -> @builtin(position) vec4f { return vs_plain(pos); }
