layout(local_size_x = 4, local_size_y = 4, local_size_z = 4) in;
layout(set = 0, binding = 5, rgba16f) uniform writeonly image3D rs_Y4[];
layout(set = 0, binding = 5, rg16f) uniform writeonly image3D rs_Y2[];
void main() { rs_yukle(); RsD D = rs_D; ivec3 c = ivec3(gl_GlobalInvocationID); if (any(greaterThanEqual(uvec3(c), D.n))) return; vec3 p = uMn + (vec3(c) + .5) * (uMx - uMn) / vec3(D.n);
  if (D.kip == 0u) { imageStore(rs_Y4[D.t0], c, rs_kure(p)); return; }
  bool v = false; for (int k = 0; k < 27 && !v; k++) { ivec3 q = c + ivec3(k % 3, k / 3 % 3, k / 9) - 1; if (any(lessThan(q, ivec3(0))) || any(greaterThanEqual(uvec3(q), D.n))) continue; v = texelFetch(rs_T3[D.t0], q, 0).x > 0.; }
  if (!v) { imageStore(rs_Y2[D.t1], c, vec4(1., 0., 0., 0.)); return; }
  float ls = uL * .34, ta = 0., l = ls * .5; vec3 q = p; for (int j = 0; j < 5; j++) { q += uGun * l; ta += rs_kaba(q) * l; l *= 1.55; }
  imageStore(rs_Y2[D.t1], c, vec4(exp(-ta * uYg * 1.5) * .80 + exp(-ta * uYg * .28) * .20, rs_kaba(p + vec3(0., ls * 1.6, 0.)), 0., 0.)); }
