// Pişmiş duman: bulut film karesi içinde değişmez. İri şekil (kürelerin toplamı) ve iç ışık (güneşe doğru yürüyüş) film karesi başına bir kez 3B ızgaraya yazılır;
// alt kareler okur. İnce gürültü, alev ve ışın yürüyüşü her alt karede gerçek hesaplanır (hacim.js ile aynı formüller).
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsD { uvec3 n; uint t0; uvec3 m; uint t1; uint duz, kip; float adim; };
#define rs_D RsD(uvec2(rs_I))
/// kürelerin pürüzsüz toplamı: (ağırlık, saydamlık payı, ısı, renk payı)
vec4 rs_kure(vec3 p) { vec4 o = vec4(0.); for (int i = 0; i < uN; i++) { vec4 b = uB[i], e = uE[i]; vec3 d = p - b.xyz; float R = b.w; if (e.w > 0.) { vec3 ba = e.xyz - b.xyz; float h = clamp(dot(d, ba) / max(dot(ba, ba), 1e-4), 0., 1.); d -= ba * h; R = mix(R, e.w, h); } float r = dot(d, d) / (R * R); if (r >= 1.) continue; float k = 1. - r; k *= k; vec4 q = uD[i]; o += k * vec4(1., q.x, q.y, q.z); } return o; }
vec3 rs_uv(vec3 p) { RsD D = rs_D; vec3 g = (p - uMn) / (uMx - uMn) * vec3(D.n); return clamp(g, vec3(.5), vec3(D.n) - .5) / vec3(D.m); }
vec4 rs_iri(vec3 p) { if (any(lessThan(p, uMn)) || any(greaterThan(p, uMx))) return vec4(0.); return rs_D.duz != 0u ? textureLod(rs_T3[rs_D.t0], rs_uv(p), 0.) : rs_kure(p); }
/// yalnız iri gürültüyle yoğunluk (gölge yürüyüşü)
float rs_kaba(vec3 p) { vec4 k = rs_iri(p); if (k.x < .004) return 0.; vec4 n1 = textureLod(uG3, (p - uP0) / uL + uNo, 0.); float n = n1.r * .62 + n1.g * .38, sk = 1. - exp(-k.x * 1.9); return smoothstep(0., .26, sk - uAs * (1. - n) * 1.62 - .015) * k.y / k.x; }
