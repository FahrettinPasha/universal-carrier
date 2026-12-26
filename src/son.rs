//! Son işlem: hava, temas gölgesi, mürekkep (alt kare başına); parlama, renk, boya dokusu, nokta tramı (film karesi başına).
//! Gölgelendirici metni ve ayarları köprüden, onaylı `son.js` dosyasından aynen gelir; burada yalnız Vulkan bağları takılır. Çizim dili böylece iki motorda tek kaynaktan okunur.
use crate::cevir;
use crate::cizim::{tam_kaynak, HEDEF};
use crate::vk::{Gpu, Resim};
use anyhow::{ensure, Context, Result};
use ash::vk::{self, Format as F, ImageLayout as L};
use bytemuck::{Pod, Zeroable};
use serde_json::Value;
use std::collections::HashMap;

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct ItS { pub f: u64, pub d: [u32; 4] }
pub struct Gecis { pub boru: vk::Pipeline, uni: HashMap<String, (usize, usize)>, pub deger: Vec<f32> }
impl Gecis { pub fn ver(&mut self, ad: &str, v: &[f32]) { if let Some(&(y, n)) = self.uni.get(ad) { let k = n.min(v.len()); self.deger[y..y + k].copy_from_slice(&v[..k]); } } }
pub struct Son { pub g: HashMap<String, Gecis>, /// birleşmiş alt kare katmanları (biriktirmeden önce bekler)
    pub s: Vec<Resim>, pub yigin: vk::Pipeline, pub l: Resim, pub k: Resim, pub b: Vec<[Resim; 2]>, pub esik: f32, /// birleştirmenin hileli ve gerçek boruları
    pub birles: Option<[vk::Pipeline; 2]> }
// doku yuvaları
pub const S: u32 = HEDEF + 32; pub const KAT: usize = 12; pub const LL: u32 = HEDEF + 9; pub const K: u32 = HEDEF + 10; pub const B: u32 = HEDEF + 16;

/// temas gölgesi hilesi: 12 yön alt kareler arasında paylaşılır (alt kare başına 6), 12 alt karede yine 72 yön eder
const AO_YARI: [(&str, &str); 2] = [("for (int i = 0; i < 12; i++) { float k = (float(i) + hs(gl_FragCoord.xy + 7.)) / 12.,", "for (int i = 0; i < 6; i++) { float k = (float(i) + hs(gl_FragCoord.xy + 7.)) / 6.,"), ("a += 2.39996;", "a += 2.39996;")];
/// hacimli ışık: `son.js`'in sis satırlarının arkasına eklenir (kalite kipi). guc: gölgedeki havanın kararma payı, toz: güneşli havaya fazladan ışık
const HUZME: [(&str, &str); 2] = [("col = col * T + sr * (1. - T); }", "col = col * T + sr * (1. - T); rs_isi(col, R, gy, d, -normalize(pc).z); }"), ("col = mix(col, mix(sisR, sisG, pow(gy, 6.) * .75), ufk); }", "col = mix(col, mix(sisR, sisG, pow(gy, 6.) * .75), ufk); rs_isi(col, R, gy, 4200., -normalize(pc).z); }")];
fn huzme_ek(k: &str, h: [f32; 2]) -> Result<String> { let mut k = k.to_string(); for (a, b) in HUZME { ensure!(k.contains(a), "sis kalıbı bulunamadı, son.js değişmiş"); k = k.replacen(a, b, 1); } let i = k.find("void main(){").context("main")?; k.insert_str(i, &format!("void rs_isi(inout vec3 col, vec3 R, float gy, float d, float zo) {{ RsBakis V = RsBakis(uvec2(rs_pc.d[2], rs_pc.d[3])); if (termal > .5 || V.sabit.x < 0) return; vec4 h = rs_huzme(V, kam, R, d, zo, sis, fract(hs(gl_FragCoord.xy + 31.) + tohum * .618)); float k6 = pow(gy, 6.) * .75; vec3 sr = mix(sisR, sisG, k6), gp = sisG * k6 + sisR * (1. - k6) * .45; /* havanın güneşten gelen payı */ col = max(col - gp * h.rgb * {:.4}, vec3(0.)) + sisG * h.w * (.06 + pow(gy, 8.)) * {:.4}; }}\n", h[0], h[1])); Ok(k) }
struct Ceviri { kaynak: String, uni: HashMap<String, (usize, usize)>, deger: Vec<f32> }
/// `uniform` satırlarını bellek adresinden okunan genel değişkenlere, dokuları yuva numarasına çevirir
fn cevir_son(fs: &str, u: &Value) -> Result<Ceviri> {
    let mut g = fs.replacen("precision highp float; in vec2 vU; layout(location=0) out highp vec4 o;", "", 1); let (mut bas, mut uni, mut deger, mut dok) = (String::new(), HashMap::new(), vec![], 0);
    while let Some(i) = g.find("uniform ") { let j = i + g[i..].find(';').context("yarım uniform")?; let tan = g[i + 8..j].to_string(); g.replace_range(i..=j, ""); let (tip, adlar) = tan.trim().split_once(' ').context("uniform tipi")?;
        for ad in adlar.split(',').map(str::trim) { if tip.contains("sampler") { g = g.replace(&format!("texture({ad},"), &format!("texture(rs_T2[rs_pc.d[{dok}]],")); dok += 1; continue; }
            let n = match tip { "float" => 1, "vec2" => 2, "vec3" => 3, "vec4" => 4, "mat3" => 9, _ => anyhow::bail!("son işlemde bilinmeyen tip {tip}") }; let y = deger.len(); let v = u[ad].as_array().with_context(|| format!("değer yok: {ad}"))?; deger.extend((0..n).map(|k| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.) as f32)); uni.insert(ad.to_string(), (y, n));
            bas += &format!("{tip} {ad} = {tip}({});\n", (0..n).map(|k| format!("rs_pc.f.d[{}]", y + k)).collect::<Vec<_>>().join(",")); } }
    Ok(Ceviri { kaynak: format!("layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;\nlayout(push_constant, scalar) uniform RsSon {{ RsF f; uint d[4]; }} rs_pc;\n{bas}{g}\n"), uni, deger })
}

impl Son {
    pub fn kur(g: &Gpu, bas: &Value, w: u32, h: u32, hile: bool, huzme: Option<[f32; 2]>) -> Result<Self> {
        use vk::ImageUsageFlags as U; let ru = U::COLOR_ATTACHMENT | U::SAMPLED; let hf = F::R16G16B16A16_SFLOAT; let vs = cevir::derle("son", "vert", &tam_kaynak(include_str!("../golge/tam.vert")))?;
        let ekle = vk::PipelineColorBlendAttachmentState::default().blend_enable(true).src_color_blend_factor(vk::BlendFactor::ONE).dst_color_blend_factor(vk::BlendFactor::ONE).src_alpha_blend_factor(vk::BlendFactor::ONE).dst_alpha_blend_factor(vk::BlendFactor::ONE).color_write_mask(vk::ColorComponentFlags::RGBA);
        let mut tam = None; let mut gm = HashMap::new(); for (ad, m) in bas["son"].as_object().context("son işlem yok")? { let mut kay = m["fs"].as_str().context("fs")?.to_string(); let mut on = ""; if let (Some(h), "birles") = (huzme, ad.as_str()) { kay = huzme_ek(&kay, h)?; on = include_str!("../golge/huzme.glsl"); } if hile && ad == "birles" { // gerçek hâli de derlenir: önizleme ve kıyas çalışırken hile kapatılabilsin
            let c = cevir_son(&kay, &m["u"])?; let fs = cevir::derle("son_birles_tam", "frag", &tam_kaynak(&format!("{on}{}", c.kaynak)))?; tam = Some(g.boru(&vs, Some(&fs), &[hf], F::UNDEFINED, None, false)?);
            for (a, b) in AO_YARI { ensure!(kay.contains(a), "temas gölgesi kalıbı bulunamadı, son.js değişmiş"); kay = kay.replacen(a, b, 1); } } let c = cevir_son(&kay, &m["u"]).with_context(|| ad.clone())?; let fs = cevir::derle(&format!("son_{ad}"), "frag", &tam_kaynak(&format!("{on}{}", c.kaynak)))?; let (f, k) = match ad.as_str() { "topla" => (F::R32G32B32A32_SFLOAT, Some(ekle)), "cizgi" => (F::R8G8B8A8_UNORM, None), _ => (hf, None) }; gm.insert(ad.clone(), Gecis { boru: g.boru(&vs, Some(&fs), &[f], F::UNDEFINED, k, false)?, uni: c.uni, deger: c.deger }); }
        let ke = [vk::SamplerAddressMode::CLAMP_TO_EDGE; 2]; let dg = g.ornekleyici(true, ke, false, 1., false, 0.)?; let yeni = |w: u32, h: u32, no: u32| -> Result<Resim> { let r = g.resim(w, h, 1, 0, 1, hf, ru)?; g.bagla(0, no, r.g, dg, L::SHADER_READ_ONLY_OPTIMAL); Ok(r) };
        let b = (0..6u32).map(|i| Ok([yeni(w >> (i + 1), h >> (i + 1), B + i * 2)?, yeni(w >> (i + 1), h >> (i + 1), B + i * 2 + 1)?])).collect::<Result<Vec<_>>>()?;
        let yigin = g.boru(&vs, Some(&cevir::derle("yigin", "frag", &tam_kaynak(include_str!("../golge/yigin.frag")))?), &[F::R32G32B32A32_SFLOAT], F::UNDEFINED, Some(ekle), false)?; let birles = tam.map(|t| [gm["birles"].boru, t]); Ok(Son { birles, g: gm, yigin, s: (0..KAT as u32).map(|i| yeni(w, h, S + i)).collect::<Result<Vec<_>>>()?, l: yeni(w, h, LL)?, k: yeni(w, h, K)?, b, esik: bas["esik"].as_f64().unwrap_or(1.1) as f32 }) }
    /// film karesi boyunca değişmeyen ama plan içinde oynayabilen değerler (köprünün paket sonuna eklediği sıra)
    pub fn ek(&mut self, e: &[f32]) { if e.len() < 19 { return; } let b = self.g.get_mut("birles").unwrap(); b.ver("sis", &e[..4]); b.ver("sisR", &e[4..7]); b.ver("sisG", &e[7..10]); b.ver("murek", &e[10..11]); b.ver("kal", &e[11..12]); b.ver("aoG", &e[12..13]); let t = self.g.get_mut("ton").unwrap(); t.ver("dk", &e[13..15]); t.ver("kap", &e[15..16]); t.ver("poz", &e[16..17]); t.ver("termal", &e[17..18]); t.ver("durbun", &e[18..19]); }
}

#[cfg(test)]
mod sina { use super::*;
    #[test] fn uniform_ve_doku_cevrilir() { let c = cevir_son("precision highp float; in vec2 vU; layout(location=0) out highp vec4 o;\n#define uv vU\nuniform sampler2D t, g; uniform vec2 px; uniform float m, r;\nfloat a(){ return m * r; } void main(){ vec3 t2 = texture(t, uv + px).rgb; o = vec4(t2 * a(), texture(g, uv).w); }", &serde_json::json!({ "px": [0.5, 0.25], "m": [2.0], "r": [3.0] })).unwrap(); assert_eq!(c.deger, vec![0.5, 0.25, 2., 3.]); assert!(c.kaynak.contains("rs_T2[rs_pc.d[1]], uv).w")); cevir::derle("sina_son", "frag", &tam_kaynak(&c.kaynak)).unwrap(); } }
