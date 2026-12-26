//! Arazi yüksekliği (`kanal/motor/src/arazi.js` h / taban / _bulanik ile aynı formül), toplu ve çok çekirdekli. Köprü ağ kurarken buraya sorar.
use crate::asm::{self, Harita};
use anyhow::{ensure, Context, Result};
use rayon::prelude::*;
use serde_json::Value;
use std::{path::Path, sync::{Arc, Mutex, OnceLock}};

struct Dem { n: usize, w: f64, un: [usize; 2], ux: [f64; 2], uy: [f64; 2], h: Vec<f32>, u: Vec<f32> }
type Depo<K, V> = OnceLock<Mutex<Vec<(K, Arc<V>)>>>;
static DEM: Depo<String, Dem> = OnceLock::new(); static YUM: Depo<(String, u64), Vec<f32>> = OnceLock::new();
fn bul<K: PartialEq + Clone, V>(d: &Depo<K, V>, k: &K, yap: impl FnOnce() -> Result<V>) -> Result<Arc<V>> { let mut d = d.get_or_init(Default::default).lock().unwrap(); if let Some(q) = d.iter().find(|q| q.0 == *k) { return Ok(q.1.clone()); } let v = Arc::new(yap()?); d.push((k.clone(), v.clone())); Ok(v) }
fn f32ler(y: &Path) -> Result<Vec<f32>> { let b = std::fs::read(y).with_context(|| y.display().to_string())?; ensure!(b.len() % 4 == 0, "bozuk dosya {}", y.display()); Ok(b.chunks_exact(4).map(|q| f32::from_le_bytes(q.try_into().unwrap())).collect()) }
fn dem(kok: &Path, ad: &str) -> Result<Arc<Dem>> { ensure!(ad.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'), "arazi adı"); bul(&DEM, &ad.to_string(), || { let k = kok.join(ad); let j: Value = serde_json::from_slice(&std::fs::read(k.with_extension("json"))?)?; let ik = |a: &str| -> Result<[f64; 2]> { Ok([j[a][0].as_f64().context("arazi json")?, j[a][1].as_f64().context("arazi json")?]) }; let un = ik("uN")?; let d = Dem { n: j["N"].as_u64().context("N")? as usize, w: j["W"].as_f64().context("W")?, un: un.map(|q| q as usize), ux: ik("ux")?, uy: ik("uy")?, h: f32ler(&k.with_extension("bin"))?, u: f32ler(&kok.join(format!("{ad}_uzak.bin")))? }; ensure!(d.n > 8 && d.h.len() >= d.n * d.n && d.un[0] > 1 && d.un[1] > 1 && d.u.len() >= d.un[0] * d.un[1], "arazi boyu {ad}"); Ok(d) }) }

/// `_bulanik`: metre cinsinden Gauss, önce satır sonra sütun; ara sonuç eskisi gibi f32
pub fn bulanik(kok: &Path, ad: &str, m: f64) -> Result<Arc<Vec<f32>>> { let d = dem(kok, ad)?; bul(&YUM, &(ad.to_string(), m.to_bits()), || { ensure!(m > 0. && m < 400., "yumuşatma {m}"); let n = d.n; let sg = m / (d.w / n as f64); let r = (sg * 2.6).ceil() as isize; let k: Vec<f64> = (-r..=r).map(|i| (-0.5 * (i as f64 / sg).powi(2)).exp()).collect(); let tp: f64 = k.iter().sum(); let kis = |i: isize| i.clamp(0, n as isize - 1) as usize;
    let mut b = vec![0f32; n * n]; b.par_chunks_mut(n).enumerate().for_each(|(j, o)| { let s = &d.h[j * n..j * n + n]; for (i, o) in o.iter_mut().enumerate() { let mut t = 0.; for (q, k) in k.iter().enumerate() { t += k * s[kis(i as isize + q as isize - r)] as f64; } *o = (t / tp) as f32; } });
    let mut c = vec![0f32; n * n]; c.par_chunks_mut(n).enumerate().for_each(|(j, o)| { let mut t = vec![0f64; n]; for (q, k) in k.iter().enumerate() { let s = kis(j as isize + q as isize - r) * n; for (t, h) in t.iter_mut().zip(&b[s..s + n]) { *t += k * *h as f64; } } for (o, t) in o.iter_mut().zip(&t) { *o = (t / tp) as f32; } }); Ok(c) }) }

pub fn kis(x: f64) -> f64 { x.clamp(0., 1.) }
pub fn yum(a: f64, b: f64, x: f64) -> f64 { let x = kis((x - a) / (b - a)); x * x * (3. - 2. * x) }
fn kar(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
const P: usize = 512;
pub struct Arazi { d: Arc<Dem>, hs: Option<Arc<Vec<f32>>>, ox: f64, oy: f64, y0: f64, detay: f64, tabaka: f64, pz: [f64; 2] }
impl Arazi {
    pub fn yeni(kok: &Path, v: &Value) -> Result<Self> { let s = |k: &str| v[k].as_f64().with_context(|| format!("arazi {k}")); let ad = v["ad"].as_str().context("arazi ad")?; let pm = s("puruzsuz")?; Ok(Self { d: dem(kok, ad)?, hs: if pm > 0. { Some(bulanik(kok, ad, pm)?) } else { None }, ox: s("ox")?, oy: s("oy")?, y0: s("y0")?, detay: s("detay")?, tabaka: s("tabaka")?, pz: [v["pzR"][0].as_f64().context("pzR")?, v["pzR"][1].as_f64().context("pzR")?] }) }
    fn uzak(&self, x: f64, y: f64) -> f64 { let d = &self.d; let [nx, ny] = d.un; let u = ((x - d.ux[0]) / (d.ux[1] - d.ux[0]) * (nx as f64 - 1.)).clamp(0., nx as f64 - 1.001); let v = ((y - d.uy[0]) / (d.uy[1] - d.uy[0]) * (ny as f64 - 1.)).clamp(0., ny as f64 - 1.001); let (i, j) = (u as usize, v as usize); let (u, v) = (u - i as f64, v - j as f64); let q = |k: usize| d.u[k] as f64; let k = j * nx + i; kar(kar(q(k), q(k + 1), u), kar(q(k + nx), q(k + nx + 1), u), v) }
    /// `taban`, en çok P nokta (x, z yerel)
    fn taban(&self, x: &[f64], z: &[f64], o: &mut [f64]) { let n = x.len(); let d = &self.d; let yr = d.w / 2.; let (mut gx, mut gy, mut uw, mut yer, mut m) = ([0f64; P], [0f64; P], [0f64; P], [0u16; P], 0);
        for i in 0..n { let (a, b) = (self.ox + x[i], self.oy - z[i]); let ic = a.abs().max(b.abs()); if ic >= yr - 10. { o[i] = self.uzak(a, b) - self.y0; continue; } gx[m] = a; gy[m] = b; if self.hs.is_some() { uw[m] = yum(self.pz[0], self.pz[1], (x[i] * x[i] + z[i] * z[i]).sqrt()); } yer[m] = i as u16; m += 1; }
        let k = Harita { h: &d.h, hs: self.hs.as_ref().map(|h| &h[..]), n: d.n, carp: d.n as f64 / d.w, kay: 0.5 * d.n as f64 - 0.5 }; let mut t = [0f64; P]; k.taban(&gx[..m], &gy[..m], &uw[..m], &mut t[..m]);
        for q in 0..m { let ic = gx[q].abs().max(gy[q].abs()); let h = if ic > yr - 260. { kar(t[q], self.uzak(gx[q], gy[q]), yum(yr - 260., yr - 10., ic)) } else { t[q] }; o[yer[q] as usize] = h - self.y0; } }
    /// `h` (ped ve iz hariç: onlar tarifte JavaScript işlevi olabilir, köprü ekler)
    fn blok(&self, x: &[f64], z: &[f64], o: &mut [f64]) { let n = x.len(); let sf = [0f64; P]; let (mut a, mut b, mut c, mut e, mut kx, mut kz) = (sf, sf, sf, sf, sf, sf);
        self.taban(x, z, o); let kaydir = |s: &[f64], d: f64, t: &mut [f64; P]| for i in 0..n { t[i] = s[i] + d; }; kaydir(x, 4., &mut kx); self.taban(&kx[..n], z, &mut a[..n]); kaydir(x, -4., &mut kx); self.taban(&kx[..n], z, &mut b[..n]); kaydir(z, 4., &mut kz); self.taban(x, &kz[..n], &mut c[..n]); kaydir(z, -4., &mut kz); self.taban(x, &kz[..n], &mut e[..n]);
        let mut eg = sf; for i in 0..n { let (p, q) = (a[i] - b[i], c[i] - e[i]); eg[i] = (p * p + q * q).sqrt() / 8.; }
        let (mut gx, mut gz) = (sf, sf); for i in 0..n { gx[i] = self.ox + x[i]; gz[i] = self.oy - z[i]; }
        let gur = |fx: &dyn Fn(f64) -> f64, fz: &dyn Fn(f64) -> f64, o: &mut [f64; P]| { let (mut p, mut q) = (sf, sf); for i in 0..n { p[i] = fx(gx[i]); q[i] = fz(gz[i]); } asm::gur(&p[..n], &q[..n], &mut o[..n]); };
        // sırt: katlanmış gürültü, her oktavda x*2.03+17.1, y*2.03-9.7
        let sirt = |fx: &dyn Fn(f64) -> f64, fz: &dyn Fn(f64) -> f64, kat: usize, o: &mut [f64; P]| { let (mut p, mut q, mut g, mut s) = (sf, sf, sf, sf); for i in 0..n { p[i] = fx(gx[i]); q[i] = fz(gz[i]); } let (mut w, mut t) = (0.5, 0.); for _ in 0..kat { asm::gur(&p[..n], &q[..n], &mut g[..n]); for i in 0..n { s[i] += w * (1. - (g[i] * 2. - 1.).abs()); p[i] = p[i] * 2.03 + 17.1; q[i] = q[i] * 2.03 - 9.7; } t += w; w *= 0.5; } for i in 0..n { o[i] = s[i] / t; } };
        let (d, tb) = (self.detay, self.tabaka); if d != 0. { let (mut s3, mut s2, mut g) = (sf, sf, sf); sirt(&|v| v / 7.3, &|v| v / 7.3, 3, &mut s3); sirt(&|v| v / 2.1 + 40., &|v| v / 2.1, 2, &mut s2); gur(&|v| v / 0.62, &|v| v / 0.62, &mut g);
            for i in 0..n { let kay = kis((eg[i] - 0.28) / 0.6); let ds = if tb != 0. { 1. - 0.30 * tb * yum(0.7, 1.5, eg[i]) } else { 1. }; let dk = 1. - 0.90 * yum(0.70, 1.35, eg[i]); o[i] += d * dk * ((s3[i] - 0.62) * (0.35 + 2.1 * kay) + ds * ((s2[i] - 0.6) * (0.07 + 0.55 * kay) + (g[i] - 0.5) * (0.045 + 0.10 * kay))); } }
        if tb != 0. && eg[..n].iter().any(|e| *e > 0.5) { let (mut f1, mut f2, mut g) = (sf, sf, sf); gur(&|v| v / 13., &|v| v / 13., &mut f1); let (mut p, mut q) = (sf, sf); for i in 0..n { let (u, v) = (gx[i] / 13., gz[i] / 13.); p[i] = u * 1.62 + v * 1.18; q[i] = v * 1.62 - u * 1.18; } asm::gur(&p[..n], &q[..n], &mut f2[..n]); gur(&|v| v / 4.1 + 9., &|v| v / 4.1, &mut g);
            for i in 0..n { if eg[i] <= 0.5 { continue; } const S: f64 = 1.45; let q = (o[i] + (0.5 * f1[i] + 0.25 * f2[i]) / 0.75 * 2.4) / S; let k0 = q.floor(); let f = q - k0; let k = ((k0 * 12.9898).sin() * 43758.5).abs() % 1.; o[i] += (yum(0.18 + 0.4 * k, 0.97, f) - f) * S * tb * yum(0.5, 1.3, eg[i]) * (0.45 + 0.9 * g[i]); } }
    }
    pub fn toplu(&self, x: &[f64], z: &[f64]) -> Vec<f64> { let mut o = vec![0f64; x.len()]; o.par_chunks_mut(P).zip(x.par_chunks(P)).zip(z.par_chunks(P)).for_each(|((o, x), z)| self.blok(x, z, o)); o }
}
/// istek: u32 json boyu + json + (4'e hizalı) f64 x[n] + f64 z[n]; yanıt f64 h[n]
pub fn istek(kok: &Path, b: &[u8]) -> Result<Vec<u8>> { ensure!(b.len() >= 8, "kısa istek"); let j = u32::from_le_bytes(b[..4].try_into()?) as usize; ensure!(b.len() >= 8 + j, "kısa istek"); let v: Value = serde_json::from_slice(&b[8..8 + j])?; let g = &b[8 + j..]; ensure!(g.len().is_multiple_of(16), "nokta boyu"); let f: Vec<f64> = g.chunks_exact(8).map(|q| f64::from_le_bytes(q.try_into().unwrap())).collect(); ensure!(f.iter().all(|q| q.is_finite() && q.abs() < 1e7), "nokta değeri"); let (x, z) = f.split_at(f.len() / 2); Ok(bytemuck::cast_slice(&Arazi::yeni(kok, &v)?.toplu(x, z)).to_vec()) }
