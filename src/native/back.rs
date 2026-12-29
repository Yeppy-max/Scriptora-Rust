//! Fundalurile proiecției: culoare, gradient, stele, bokeh, gradient viu, aurora, imagini, GIF și video (prin ffmpeg), plus întunecarea automată.
use super::gfx::*;
use super::img;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub fn is_video(f: &str) -> bool {
    let e = f.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(e.as_str(), "mp4" | "webm" | "ogv" | "mkv" | "mov" | "avi")
}
/// Descrierea completă a unui fundal; două descrieri egale arată la fel.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Spec {
    pub kind: String,
    pub anim: String,
    pub speed: f32,
    pub c: [Color; 3],
    pub angle: f32,
    pub media: String,
    pub overlay: f32,
    pub contrast: Option<Color>, // culoarea textului, dacă întunecarea e automată
}

fn lin(v: f32) -> f32 {
    let v = v / 255.0;
    if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn lum(c: [f32; 3]) -> f32 {
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}
fn ratio(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
/// Stratul minim (negru sau alb) care lasă textul lizibil peste cel mai greu dintre fundaluri (al 85-lea procent).
pub fn needed(text: Color, px: &[[f32; 3]], min: f32) -> (f32, bool) {
    let l = lum(chan(text));
    let light = l > 0.35;
    let mut v: Vec<(f32, [f32; 3])> = px.iter().map(|p| (ratio(l, lum(*p)), *p)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let bg = match v.get((v.len() as f32 * 0.85) as usize) {
        Some(x) => x.1,
        None => return (min, light),
    };
    let mut a = min;
    while a <= 0.92 {
        let c = bg.map(|v| if light { v * (1.0 - a) } else { v + (255.0 - v) * a });
        if ratio(l, lum(c)) >= 5.5 {
            return (a, light);
        }
        a += 0.02;
    }
    (0.92, light)
}
fn sample(im: &Image) -> Vec<[f32; 3]> {
    im.scaled(32, 18).px.iter().map(|p| chan(*p)).collect()
}
/// Adaugă o fracțiune de treaptă, ca gradientele întunecate să nu se vadă în dungi pe proiector.
const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
#[inline]
fn dither(c: [u32; 3], x: usize, y: usize) -> u32 {
    let d = BAYER[y & 3][x & 3] * 16 + 8;
    let f = |v: u32| ((v + d) >> 8).min(255);
    0xff00_0000 | f(c[0]) << 16 | f(c[1]) << 8 | f(c[2])
}
/// Trei canale de câte 16 biți într-un singur număr: o adunare pentru toate.
fn packed(c: [u32; 3]) -> u64 {
    (c[0].min(65279) as u64) << 42 | (c[1].min(65279) as u64) << 21 | c[2].min(65279) as u64
}
#[inline(always)]
fn unpack(v: u64, d: u32) -> u32 {
    let v = v + d as u64 * (1 << 42 | 1 << 21 | 1);
    0xff00_0000 | (v >> 34) as u32 & 0xff0000 | (v >> 21) as u32 & 0xff00 | (v >> 8) as u32 & 0xff
}
/// Aplică stratul de întunecare și întoarce canalele cu 8 biți de fracție.
fn shade(c: [f32; 3], a: f32, light: bool) -> [u32; 3] {
    c.map(|v| ((if light { v * (1.0 - a) } else { v + (255.0 - v) * a }) * 256.0) as u32)
}
pub fn bands(f: &mut [u32], w: usize, each: impl Fn(usize, &mut [u32]) + Sync) {
    let n = if f.len() < 200_000 { 1 } else { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(8) };
    let h = f.len() / w.max(1);
    let rows = h.div_ceil(n).max(1);
    std::thread::scope(|s| {
        for (i, part) in f.chunks_mut(rows * w).enumerate() {
            let each = &each;
            let mut job = move || part.chunks_mut(w).enumerate().for_each(|(y, row)| each(i * rows + y, row));
            if (i + 1) * rows >= h { job() } else { s.spawn(job); }
        }
    });
}

struct P {
    x: f32,
    y: f32,
    r: f32,
    v: f32,
    p: f32,
}
pub struct Video {
    pub frame: Arc<Mutex<Option<Vec<u32>>>>,
    stop: Arc<AtomicBool>,
}
impl Drop for Video {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}
/// Rulează ffmpeg și păstrează mereu ultimul cadru.
pub fn video(path: &Path, w: usize, h: usize, still: bool) -> Option<Video> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-nostdin"]);
    if !still {
        c.args(["-stream_loop", "-1", "-re"]);
    }
    c.arg("-i").arg(path).args(["-an", "-sn", "-vf", &format!("scale={0}:{1}:force_original_aspect_ratio=increase:flags=fast_bilinear,crop={0}:{1}", w, h), "-pix_fmt", "bgr0", "-f", "rawvideo"]);
    if still {
        c.args(["-frames:v", "1"]);
    }
    super::hide_console(&mut c);
    let mut ch = c.arg("-").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = ch.stdout.take()?;
    let v = Video { frame: Arc::new(Mutex::new(None)), stop: Arc::new(AtomicBool::new(false)) };
    let (frame, stop) = (v.frame.clone(), v.stop.clone());
    std::thread::spawn(move || {
        let mut b = vec![0u8; w * h * 4];
        while !stop.load(Ordering::SeqCst) && out.read_exact(&mut b).is_ok() {
            let px = b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], 255])).collect();
            *frame.lock().unwrap_or_else(|e| e.into_inner()) = Some(px);
        }
        let _ = ch.kill();
        let _ = ch.wait();
    });
    Some(v)
}

enum Kind {
    Still,
    Parts(Vec<P>, bool, Color), // stele sau bokeh
    Shift(Vec<u64>),
    Aurora,
    Gif(Vec<(Vec<u32>, u32)>, u32),
    Video(Video, Option<Vec<u32>>),
}
pub struct Back {
    pub spec: Spec,
    w: usize,
    h: usize,
    pub base: Vec<u32>,
    pub over: (f32, bool),
    kind: Kind,
    t0: Instant,
    pub note: Option<String>,
}
fn gradient(w: usize, h: usize, deg: f32, stops: &[Color], o: (f32, bool)) -> Vec<u32> {
    let mut px = vec![0u32; w * h];
    let (a, b) = (chan(stops[0]), chan(stops[stops.len() - 1]));
    let lut: Vec<[u32; 3]> = (0..=1024).map(|i| { let t = i as f32 / 1024.0; shade([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t), o.0, o.1) }).collect();
    let r = deg.to_radians();
    let (sx, sy) = (r.sin(), -r.cos());
    let len = (w as f32 * sx.abs() + h as f32 * sy.abs()).max(1.0);
    bands(&mut px, w, |y, row| {
        let base = 0.5 + ((0.5 - w as f32 / 2.0) * sx + (y as f32 + 0.5 - h as f32 / 2.0) * sy) / len;
        for (x, p) in row.iter_mut().enumerate() {
            *p = dither(lut[((base + x as f32 * sx / len).clamp(0.0, 1.0) * 1024.0) as usize], x, y);
        }
    });
    px
}
fn shaded(im: Image, o: (f32, bool)) -> Vec<u32> {
    let lut: Vec<u32> = (0..256).map(|v| shade([v as f32; 3], o.0, o.1)[0] >> 8).collect();
    im.px.into_iter().map(|p| 0xff00_0000 | lut[(p >> 16 & 255) as usize] << 16 | lut[(p >> 8 & 255) as usize] << 8 | lut[(p & 255) as usize]).collect()
}
impl Back {
    /// Pregătește fundalul (poate dura: imagini mari), deci se cheamă dintr-un fir separat.
    pub fn build(spec: Spec, w: usize, h: usize, media: &Path, eco: bool) -> Back {
        let mut o = (spec.overlay, true);
        let set = |px: &[[f32; 3]]| spec.contrast.map(|t| needed(t, px, spec.overlay)).unwrap_or((spec.overlay, true));
        let solid = |c: Color, o: (f32, bool)| { let s = shade(chan(c), o.0, o.1).map(|v| (v + 128) >> 8); vec![0xff00_0000 | s[0] << 16 | s[1] << 8 | s[2]; w * h] };
        let [c1, c2, c3] = spec.c;
        let (mut kind, mut note) = (Kind::Still, None);
        let base = match (spec.kind.as_str(), spec.anim.as_str()) {
            ("gradient", _) => {
                o = set(&[chan(c1), chan(c2)]);
                gradient(w, h, spec.angle, &[c1, c2], o)
            }
            ("animated", a) => {
                o = set(&[chan(c1), chan(c2), chan(c3)]);
                match a {
                    "stars" | "bokeh" => {
                        let st = a == "stars";
                        let mut n = 0x2545_f491_4f6c_dd1du64;
                        let mut r = || { n ^= n << 13; n ^= n >> 7; n ^= n << 17; (n >> 40) as f32 / (1u64 << 24) as f32 };
                        let k = h as f32 / 720.0;
                        let ps = (0..if st { 140 } else { 26 }).map(|_| P { x: r(), y: r(), r: if st { r() * 1.6 + 0.4 } else { r() * 60.0 + 20.0 } * k, v: r() * 0.6 + 0.2, p: r() * 6.0 }).collect();
                        let c = shade(chan(if st { 0xffffffff } else { c3 }), o.0, true).map(|v| v >> 8);
                        kind = Kind::Parts(ps, st, rgb(c[0] as u8, c[1] as u8, c[2] as u8));
                        gradient(w, h, spec.angle, &[c1, c2], o)
                    }
                    "shift" => {
                        let s = [c1, c2, c3, c1];
                        kind = Kind::Shift((0..=2048).map(|i| { let t = i as f32 / 2048.0 * 3.0; let k = (t as usize).min(2); let (a, b) = (chan(s[k]), chan(s[k + 1])); packed(shade([0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * (t - k as f32)), o.0, o.1)) }).collect());
                        vec![0; w * h]
                    }
                    _ => {
                        kind = Kind::Aurora;
                        vec![0; w * h]
                    }
                }
            }
            ("media", _) if !spec.media.is_empty() => {
                let p = media.join(&spec.media);
                if is_video(&spec.media) {
                    match video(&p, w, h, eco) {
                        Some(v) => kind = Kind::Video(v, None),
                        None => note = Some("Fundalurile video au nevoie de programul ffmpeg, care nu este instalat.".into()),
                    }
                    solid(0xff000000, o)
                } else {
                    let data = std::fs::read(&p).unwrap_or_default();
                    let gif = if data.starts_with(b"GIF8") && !eco { img::gif(&data, 400).ok().filter(|g| g.frames.len() > 1) } else { None };
                    if let Some(g) = gif {
                        let fr: Vec<(Image, u32)> = g.frames.into_iter().map(|(i, d)| (i.cover(w, h), d)).collect();
                        o = set(&sample(&fr[0].0));
                        let v: Vec<(Vec<u32>, u32)> = fr.into_iter().map(|(i, d)| (shaded(i, o), d)).collect();
                        let total = v.iter().map(|f| f.1).sum();
                        let b = v[0].0.clone();
                        kind = Kind::Gif(v, total);
                        b
                    } else {
                        match img::open(&p) {
                            Ok(i) => {
                                let i = i.cover(w, h);
                                o = set(&sample(&i));
                                shaded(i, o)
                            }
                            Err(e) => {
                                note = Some(format!("Fundalul „{}” nu poate fi citit: {}", spec.media, e));
                                solid(0xff000000, o)
                            }
                        }
                    }
                }
            }
            _ => {
                o = set(&[chan(c1)]);
                solid(c1, o)
            }
        };
        let mut b = Back { spec, w, h, base, over: o, kind, t0: Instant::now(), note };
        b.step();
        b
    }
    pub fn moves(&self) -> bool {
        !matches!(self.kind, Kind::Still)
    }
    /// Pregătește cadrul de la momentul dat în `base` (sau spune ce mai trebuie desenat peste el).
    pub fn step(&mut self) -> bool {
        let t = self.t0.elapsed().as_secs_f32();
        let (w, h, o) = (self.w, self.h, self.over);
        let speed = self.spec.speed.max(0.05);
        let smooth = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        // dus-întors lin, cu o fază
        let swing = |ph: f32| { let x = (t * speed / 20.0 + ph).rem_euclid(2.0); smooth(if x < 1.0 { x } else { 2.0 - x }) };
        match &mut self.kind {
            Kind::Still => false,
            Kind::Parts(..) => true,
            Kind::Shift(lut) => {
                let x = (t * speed / 20.0).rem_euclid(1.0);
                let p = if x < 0.5 { smooth(x * 2.0) } else { smooth(2.0 - x * 2.0) };
                let r = self.spec.angle.to_radians();
                let (sx, sy) = (r.sin(), -r.cos());
                let (gw, gh) = (w as f32 * 3.0, h as f32 * 3.0);
                let len = gw * sx.abs() + gh * sy.abs();
                let lut = &*lut;
                bands(&mut self.base, w, |y, row| {
                    let b = 0.5 + ((p * 2.0 * w as f32 - gw / 2.0) * sx + (y as f32 + h as f32 - gh / 2.0) * sy) / len;
                    let d = BAYER[y & 3].map(|v| v * 16 + 8);
                    let (mut i, st) = ((b * 2048.0 * 65536.0) as i64, (sx / len * 2048.0 * 65536.0) as i64);
                    for (x, q) in row.iter_mut().enumerate() {
                        *q = unpack(lut[(i >> 16).clamp(0, 2048) as usize], d[x & 3]);
                        i += st;
                    }
                });
                true
            }
            Kind::Aurora => {
                let (fw, fh) = (w as f32, h as f32);
                let m = fw.max(fh);
                let [c1, c2, c3] = self.spec.c.map(chan);
                let (a, b, c) = (swing(0.0), swing(0.5), swing(0.25));
                // cercuri mari, difuze: centru, rază, culoare, opacitate
                let blob = |x: f32, y: f32, d: f32, k: f32, c: [f32; 3], o: f32| (x + d / 2.0 + 0.14 * fw * k, y + d / 2.0 + 0.10 * fh * k, d / 2.0 * (1.0 + 0.25 * k), c, o);
                let bl = [blob(-0.15 * m, -0.20 * m, 0.6 * m, a, c2, 0.55), blob(fw + 0.20 * m - 0.6 * m, fh + 0.25 * m - 0.6 * m, 0.6 * m, b, c3, 0.55), blob(0.25 * fw, 0.30 * fh, 0.45 * m, c, c2, 0.35)];
                let sig = 0.09 * m;
                const S: usize = 16;
                let (lw, lh) = (w / S + 2, h / S + 2);
                let low: Vec<[f32; 3]> = (0..lw * lh).map(|i| {
                    let (x, y) = (((i % lw) * S) as f32, ((i / lw) * S) as f32);
                    let mut p = c1;
                    for (cx, cy, r, c, o) in &bl {
                        let d = ((x - cx) * (x - cx) + (y - cy) * (y - cy)).sqrt();
                        let k = o * smooth(0.5 - (d - r) / (3.4 * sig));
                        for j in 0..3 {
                            p[j] += (c[j] - p[j]) * k;
                        }
                    }
                    shade(p, o.0, o.1).map(|v| v.min(65150) as f32)
                }).collect();
                bands(&mut self.base, w, |y, row| {
                    let (iy, fy) = (y / S, (y % S) as f32 / S as f32);
                    let (l0, l1) = (&low[iy * lw..], &low[(iy + 1) * lw..]);
                    let at = |k: usize| [0, 1, 2].map(|j| ((l0[k][j] + (l1[k][j] - l0[k][j]) * fy) * 256.0) as i32);
                    let d: [i32; S] = std::array::from_fn(|i| ((BAYER[y & 3][i & 3] * 16 + 8) * 256) as i32);
                    let mut a = at(0);
                    for (k, part) in row.chunks_mut(S).enumerate() {
                        let b = at(k + 1);
                        let st = [0, 1, 2].map(|j| (b[j] - a[j]) / S as i32);
                        // 16 pixeli odată, doar cu întregi: compilatorul le face împreună
                        let o: [u32; S] = std::array::from_fn(|i| {
                            let f = |j: usize| ((a[j] + st[j] * i as i32 + d[i]) >> 16) as u32 & 255;
                            0xff00_0000 | f(0) << 16 | f(1) << 8 | f(2)
                        });
                        let n = part.len();
                        part.copy_from_slice(&o[..n]);
                        a = b;
                    }
                });
                true
            }
            Kind::Gif(v, total) => {
                let mut ms = (t * 1000.0) as u32 % (*total).max(1);
                for (f, d) in v.iter() {
                    if ms < *d {
                        self.base.copy_from_slice(f);
                        break;
                    }
                    ms -= d;
                }
                true
            }
            Kind::Video(v, lut) => {
                let f = v.frame.lock().unwrap_or_else(|e| e.into_inner()).take();
                if let Some(f) = f.filter(|f| f.len() == w * h) {
                    if lut.is_none() {
                        if let Some(tc) = self.spec.contrast {
                            self.over = needed(tc, &sample(&Image { w, h, px: f.clone() }), self.spec.overlay);
                        }
                        *lut = Some((0..256).map(|v| shade([v as f32; 3], self.over.0, self.over.1)[0] >> 8).collect());
                    }
                    let l = lut.as_ref().unwrap();
                    bands(&mut self.base, w, |y, row| {
                        for (q, p) in row.iter_mut().zip(&f[y * w..]) {
                            *q = 0xff00_0000 | l[(p >> 16 & 255) as usize] << 16 | l[(p >> 8 & 255) as usize] << 8 | l[(p & 255) as usize];
                        }
                    });
                    return true;
                }
                false
            }
        }
    }
    /// Ce se mișcă peste fundalul fix.
    pub fn parts(&mut self, f: &mut Frame, dt: f32, dirty: &[[i32; 4]]) {
        let t = self.t0.elapsed().as_secs_f32();
        let speed = self.spec.speed;
        if let Kind::Parts(ps, st, c) = &mut self.kind {
            let mut cv = f.canvas();
            for p in ps {
                p.y -= p.v * 0.0004 * speed * if *st { 0.4 } else { 1.0 } * dt * 60.0;
                if p.y < -0.1 {
                    p.y = 1.1;
                }
                let a = if *st { 0.4 + 0.6 * (t * speed + p.p).sin().abs() } else { 0.12 };
                for d in dirty {
                    cv.clip = *d;
                    dot(&mut cv, p.x * self.w as f32, p.y * self.h as f32, p.r, alpha(*c, a));
                }
            }
        }
    }
}
/// Cerc cu margini netede, la poziție fracționară.
pub fn dot(c: &mut Canvas, x: f32, y: f32, r: f32, col: Color) {
    let a = (col >> 24) as f32;
    if let Some((x0, y0, x1, y1)) = c.span((x - r - 1.0).floor() as i32, (y - r - 1.0).floor() as i32, (x + r + 2.0) as i32, (y + r + 2.0) as i32) {
        for py in y0..y1 {
            let dy = py as f32 + 0.5 - y;
            for (i, p) in c.row(py, x0, x1).iter_mut().enumerate() {
                let dx = (x0 + i) as f32 + 0.5 - x;
                let k = (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
                if k > 0.0 {
                    *p = over(*p, col | 0xff00_0000, (a * k) as u32);
                }
            }
        }
    }
}
/// Încarcă fundaluri în fundal, ca proiecția să nu se oprească nicio clipă; ultimele folosite rămân gata.
pub struct Loader {
    pub media: PathBuf,
    tx: std::sync::mpsc::Sender<Back>,
    rx: std::sync::mpsc::Receiver<Back>,
    pub busy: usize,
}
impl Loader {
    pub fn new(media: PathBuf) -> Loader {
        let (tx, rx) = std::sync::mpsc::channel();
        Loader { media, tx, rx, busy: 0 }
    }
    pub fn ask(&mut self, s: Spec, w: usize, h: usize, eco: bool) {
        self.busy += 1;
        let (tx, m) = (self.tx.clone(), self.media.clone());
        std::thread::spawn(move || tx.send(Back::build(s, w, h, &m, eco)));
    }
    pub fn take(&mut self) -> Option<Back> {
        let b = self.rx.try_recv().ok()?;
        self.busy -= 1;
        Some(b)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contrast() {
        assert!(needed(0xffffffff, &[[255.0; 3]], 0.0).0 > 0.4);
        assert_eq!(needed(0xffffffff, &[[0.0; 3]], 0.2), (0.2, true));
        assert!(!needed(0xff000000, &[[0.0; 3]], 0.0).1);
        for (k, a) in [("solid", ""), ("gradient", ""), ("animated", "stars"), ("animated", "shift"), ("animated", "aurora"), ("animated", "bokeh")] {
            let b = Back::build(Spec { kind: k.into(), anim: a.into(), speed: 1.0, c: [0xff102030, 0xff405060, 0xff708090], angle: 160.0, ..Default::default() }, 65, 33, Path::new("/"), false);
            assert_eq!((b.base.len(), b.moves()), (65 * 33, k == "animated"));
            assert!(b.base.iter().all(|p| p >> 24 == 255));
        }
    }
}
