//! Imaginea proiecției: verset, traduceri, ceas, widgeturi, tranziții. Același cod desenează fereastra mare și Monitorul din panou.
use super::back::{Back, Loader, Spec};
use super::clock::{self, Local};
use super::font::{FaceId, Fonts, Placed, Style};
use super::gfx::*;
use super::ui::break_line;
use crate::json::Json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Citirea setărilor din starea motorului.
#[derive(Clone, Copy)]
pub struct Set<'a>(pub &'a Json);
impl<'a> Set<'a> {
    pub fn n(&self, k: &str) -> f32 {
        match self.0.get(k) {
            Some(Json::Num(n)) => *n as f32,
            Some(Json::Str(s)) => s.parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }
    pub fn t(&self, k: &str) -> &'a str {
        self.0.get(k).and_then(|v| v.as_str()).unwrap_or("")
    }
    pub fn on(&self, k: &str) -> bool {
        self.0.get(k).map(|v| v.truthy()).unwrap_or(false)
    }
    pub fn c(&self, k: &str) -> Color {
        hex(self.t(k))
    }
}

// ---------------------------------------------------------------- mișcări
#[derive(Clone, Copy)]
pub struct Pose {
    o: f32,
    x: f32, // în unități de „pixel la 1600” sau fracțiuni de ecran (vw, vh)
    y: f32,
    vw: f32,
    vh: f32,
    s: f32,
    rot: f32,
    rx: f32,
    ry: f32,
    blur: f32,
    cx: f32, // cât se taie din stânga și din dreapta (0..0.5)
    cy: f32,
    top: bool,
    persp: f32,
}
const P0: Pose = Pose { o: 1.0, x: 0.0, y: 0.0, vw: 0.0, vh: 0.0, s: 1.0, rot: 0.0, rx: 0.0, ry: 0.0, blur: 0.0, cx: 0.0, cy: 0.0, top: false, persp: 1000.0 };
const H: Pose = Pose { o: 0.0, ..P0 };
#[derive(Clone, Copy)]
enum Ease {
    Out,
    In,
    Pop,
    Swing,
    Drop,
}
impl Ease {
    fn at(self, x: f32) -> f32 {
        let (a, b, c, d) = match self { Ease::Out => (0.22, 1.0, 0.36, 1.0), Ease::In => (0.42, 0.0, 1.0, 1.0), Ease::Pop => (0.34, 1.56, 0.64, 1.0), Ease::Swing => (0.25, 1.45, 0.5, 1.0), Ease::Drop => (0.34, 1.45, 0.64, 1.0) };
        if x <= 0.0 || x >= 1.0 {
            return x.clamp(0.0, 1.0);
        }
        let f = |t: f32, p: f32, q: f32| { let u = 1.0 - t; 3.0 * u * u * t * p + 3.0 * u * t * t * q + t * t * t };
        let (mut l, mut h) = (0.0, 1.0);
        for _ in 0..18 {
            let m = (l + h) / 2.0;
            if f(m, a, c) < x { l = m } else { h = m }
        }
        f((l + h) / 2.0, b, d)
    }
}
/// (de unde intră, unde iese, cum)
fn fx(k: &str) -> Option<(Pose, Pose, Ease)> {
    let e = Ease::Out;
    Some(match k {
        "none" => return None,
        "slide-up" => (Pose { y: 44.0, ..H }, Pose { y: -32.0, ..H }, e),
        "slide-down" => (Pose { y: -44.0, ..H }, Pose { y: 32.0, ..H }, e),
        "slide-left" => (Pose { x: 60.0, ..H }, Pose { x: -45.0, ..H }, e),
        "slide-right" => (Pose { x: -60.0, ..H }, Pose { x: 45.0, ..H }, e),
        "push-up" => (Pose { vh: 0.18, ..H }, Pose { vh: -0.18, ..H }, e),
        "push-left" => (Pose { vw: 0.18, ..H }, Pose { vw: -0.18, ..H }, e),
        "push-right" => (Pose { vw: -0.18, ..H }, Pose { vw: 0.18, ..H }, e),
        "zoom-in" => (Pose { s: 0.86, ..H }, Pose { s: 1.08, ..H }, e),
        "zoom-out" => (Pose { s: 1.16, ..H }, Pose { s: 0.9, ..H }, e),
        "pop" => (Pose { s: 0.76, ..H }, Pose { s: 0.86, ..H }, Ease::Pop),
        "shrink" => (Pose { s: 1.3, ..H }, Pose { s: 0.75, ..H }, e),
        "blur" => (Pose { blur: 18.0, ..H }, Pose { blur: 14.0, ..H }, e),
        "blur-zoom" => (Pose { blur: 16.0, s: 0.92, ..H }, Pose { blur: 14.0, s: 1.06, ..H }, e),
        "reveal-h" => (Pose { cx: 0.5, ..H }, Pose { cx: 0.5, ..H }, e),
        "reveal-v" => (Pose { cy: 0.5, ..H }, Pose { cy: 0.5, ..H }, e),
        "cinema" => (Pose { cy: 0.46, s: 1.05, ..H }, Pose { cy: 0.46, ..H }, e),
        "flip-x" => (Pose { rx: 70.0, ..H }, Pose { rx: -60.0, ..H }, e),
        "flip-y" => (Pose { ry: -70.0, ..H }, Pose { ry: 60.0, ..H }, e),
        "tilt" => (Pose { rx: 24.0, y: 34.0, s: 0.94, persp: 900.0, ..H }, Pose { rx: -18.0, y: -24.0, persp: 900.0, ..H }, e),
        "rotate" => (Pose { rot: -5.0, s: 0.92, ..H }, Pose { rot: 4.0, s: 0.94, ..H }, e),
        "swing" => (Pose { rot: 8.0, top: true, ..H }, Pose { y: 20.0, ..H }, Ease::Swing),
        "drop" => (Pose { y: -70.0, s: 0.95, ..H }, Pose { y: 50.0, ..H }, Ease::Drop),
        _ => (H, H, e),
    })
}
#[derive(Clone, Copy)]
struct Play {
    far: Pose,
    ease: Ease,
    t0: Instant,
    ms: f32,
    out: bool,
    o0: f32,
}
impl Play {
    fn pose(&self, now: Instant) -> (Pose, bool) {
        let t = (now - self.t0).as_secs_f32() * 1000.0 / self.ms.max(1.0);
        let k = self.ease.at(t);
        let k = if self.out { k } else { 1.0 - k }; // 0 = la locul lui, 1 = departe
        let (a, b) = (P0, self.far);
        let m = |a: f32, b: f32| a + (b - a) * k;
        let p = Pose { o: (m(1.0, b.o) * self.o0).clamp(0.0, 1.0), x: m(a.x, b.x), y: m(a.y, b.y), vw: m(0.0, b.vw), vh: m(0.0, b.vh), s: m(1.0, b.s), rot: m(0.0, b.rot), rx: m(0.0, b.rx), ry: m(0.0, b.ry), blur: m(0.0, b.blur).max(0.0), cx: m(0.0, b.cx).clamp(0.0, 0.5), cy: m(0.0, b.cy).clamp(0.0, 0.5), top: b.top, persp: b.persp };
        (p, t >= 1.0)
    }
}

// ---------------------------------------------------------------- textul așezat
#[derive(Clone)]
struct Gd {
    face: FaceId,
    g: u16,
    x: f32,
    y: f32,
    size: f32,
    c: Color,
    word: i32,
    ghost: bool, // literă ascunsă (două puncte pâlpâitoare)
    main: bool,  // primește contur și umbra versetului
}
#[derive(Clone)]
struct Bar {
    r: Rect,
    rad: f32,
    c: Color,
    word: i32,
    above: bool,
}
/// Un strat gata desenat, cu alfa premultiplicat, și locul lui pe ecran.
#[derive(Default)]
pub struct Layer {
    im: Image,
    x: i32,
    y: i32,
    pivot: Rect, // zona față de care se rotește și se mărește
    spans: Vec<(i32, i32)>,
    half: Option<(Image, Image)>, // la jumătate și la sfert, pentru estompare
    glass: Option<(Rect, f32, f32, Color)>, // caseta din spatele textului: zonă, rotunjire, estompare, culoare
    read: Option<Reading>,
}
struct Reading {
    raw: Raw,
    ends: Vec<f32>, // sfârșitul fiecărui cuvânt, în ms
    t0: u64,
    now: i32,
    hl: Color,
}
/// Bucățile din care se compune stratul; masca umbrelor se calculează o singură dată.
struct Raw {
    gs: Vec<(Gd, Arc<Mask>, i32, i32, Option<(Arc<Mask>, i32, i32)>)>,
    bars: Vec<Bar>,
    shade: Vec<u8>,
    w: usize,
    h: usize,
    x: i32,
    y: i32,
    stroke: Color,
}
#[derive(Clone, Copy, Default)]
struct Shadow {
    dy: f32,
    near: (f32, f32), // estompare și tărie
    far: (f32, f32),
}

/// Estompează o mască; pentru raze mari lucrează la o fracțiune din mărime.
fn soften(src: &[u8], w: usize, h: usize, sigma: f32) -> Vec<u8> {
    let f = if sigma > 12.0 { 8 } else if sigma > 5.0 { 4 } else if sigma > 2.0 { 2 } else { 1 };
    let (lw, lh) = (w.div_ceil(f), h.div_ceil(f));
    let mut lo = vec![0u8; lw * lh];
    for y in 0..lh {
        for x in 0..lw {
            let (mut s, mut n) = (0u32, 0u32);
            for yy in y * f..((y + 1) * f).min(h) {
                for v in &src[yy * w + x * f..yy * w + ((x + 1) * f).min(w)] {
                    s += *v as u32;
                    n += 1;
                }
            }
            lo[y * lw + x] = (s / n.max(1)) as u8;
        }
    }
    let r = ((sigma / f as f32 * 0.94).round() as usize).max(1);
    let k = 65536 / (2 * r as u32 + 1);
    let mut tmp = vec![0u8; lw.max(lh)];
    let mut line = |get: &dyn Fn(usize) -> usize, n: usize, d: &mut [u8]| {
        for _ in 0..3 {
            for i in 0..n {
                tmp[i] = d[get(i)];
            }
            let at = |i: isize| if i < 0 || i >= n as isize { 0 } else { tmp[i as usize] as u32 };
            let mut s: u32 = (0..=r as isize).map(at).sum();
            for i in 0..n {
                d[get(i)] = ((s * k + 32768) >> 16) as u8;
                s = s + at((i + r + 1) as isize) - at(i as isize - r as isize);
            }
        }
    };
    for y in 0..lh {
        line(&|i| y * lw + i, lw, &mut lo);
    }
    for x in 0..lw {
        line(&|i| i * lw + x, lh, &mut lo);
    }
    if f == 1 {
        return lo;
    }
    let mut o = vec![0u8; w * h];
    for y in 0..h {
        let fy = ((y as f32 + 0.5) / f as f32 - 0.5).max(0.0);
        let (y0, ky) = (fy as usize, (fy.fract() * 256.0) as u32);
        let (a, b) = (&lo[y0.min(lh - 1) * lw..], &lo[(y0 + 1).min(lh - 1) * lw..]);
        for x in 0..w {
            let fx = ((x as f32 + 0.5) / f as f32 - 0.5).max(0.0);
            let (x0, kx) = (fx as usize, (fx.fract() * 256.0) as u32);
            let (i, j) = (x0.min(lw - 1), (x0 + 1).min(lw - 1));
            let t = a[i] as u32 * (256 - kx) + a[j] as u32 * kx;
            let u = b[i] as u32 * (256 - kx) + b[j] as u32 * kx;
            o[y * w + x] = ((t * (256 - ky) + u * ky) >> 16) as u8;
        }
    }
    o
}
fn pre(c: Color, a: u32) -> u32 {
    let a = a * (c >> 24) / 255;
    let m = |s: u32| ((c >> s & 255) * a + 127) / 255;
    a << 24 | m(16) << 16 | m(8) << 8 | m(0)
}
fn put(im: &mut Image, m: &Mask, x: i32, y: i32, c: Color) {
    for my in 0..m.h {
        let py = y + my as i32;
        if py < 0 || py >= im.h as i32 {
            continue;
        }
        for mx in 0..m.w {
            let a = m.a[my * m.w + mx];
            let px = x + mx as i32;
            if a > 0 && px >= 0 && px < im.w as i32 {
                let d = &mut im.px[py as usize * im.w + px as usize];
                *d = over_pre(*d, pre(c, a as u32), 256);
            }
        }
    }
}
fn bar(im: &mut Image, b: &Bar, ox: i32, oy: i32, o: f32) {
    let r = rect(b.r.x - ox as f32, b.r.y - oy as f32, b.r.w, b.r.h);
    let rad = b.rad.min(r.w / 2.0).min(r.h / 2.0);
    let c = alpha(b.c, o);
    for y in (r.y.floor().max(0.0) as usize)..(r.bottom().ceil().max(0.0) as usize).min(im.h) {
        for x in (r.x.floor().max(0.0) as usize)..(r.right().ceil().max(0.0) as usize).min(im.w) {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let dx = (r.x + rad - fx).max(fx - r.right() + rad).max(0.0);
            let dy = (r.y + rad - fy).max(fy - r.bottom() + rad).max(0.0);
            let k = (rad + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            let d = &mut im.px[y * im.w + x];
            *d = over_pre(*d, pre(c, (k * 255.0) as u32), 256);
        }
    }
}
impl Raw {
    fn new(f: &Fonts, gs: Vec<Gd>, bars: Vec<Bar>, st: &HashMap<usize, (f32, f32)>, sh: Shadow, stroke: (f32, Color), sw: usize, shh: usize) -> Raw {
        let mut cache: HashMap<(FaceId, u16, u32, u8, bool), (Arc<Mask>, i32, i32, Option<(Arc<Mask>, i32, i32)>)> = HashMap::new();
        let mut out = Vec::with_capacity(gs.len());
        let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        let mut big = 0f32;
        for g in gs {
            let fr = (g.x - g.x.floor(), ((g.x - g.x.floor()) * 4.0) as u8);
            let (bold, slant) = st.get(&(g.size.to_bits() as usize)).copied().unwrap_or_default();
            let e = cache.entry((g.face, g.g, g.size.to_bits(), fr.1, g.main)).or_insert_with(|| {
                let dx = fr.1 as f32 / 4.0;
                let p = f.faces[g.face].outline(g.g).map(|x, y| ((x - y * slant) * g.size + dx, y * g.size));
                let (mut m, mx, my) = p.fill();
                let (mut mx, mut my) = (mx, my);
                if bold > 0.0 && m.w > 0 {
                    // îngroșare: conturul de aceeași culoare, contopit cu litera
                    let (t, tx, ty) = p.stroke(bold * g.size);
                    let mut j = t;
                    for y in 0..m.h {
                        for x in 0..m.w {
                            let q = &mut j.a[(y as i32 + my - ty) as usize * j.w + (x as i32 + mx - tx) as usize];
                            *q = (*q).max(m.a[y * m.w + x]);
                        }
                    }
                    (m, mx, my) = (j, tx, ty);
                }
                let s = if g.main && stroke.0 > 0.0 && m.w > 0 { let (t, tx, ty) = p.stroke((stroke.0 + bold) * g.size); Some((Arc::new(t), tx, ty)) } else { None };
                (Arc::new(m), mx, my, s)
            }).clone();
            let (gx, gy) = (g.x.floor() as i32, g.y.round() as i32);
            if e.0.w > 0 {
                b = (b.0.min(gx + e.1), b.1.min(gy + e.2), b.2.max(gx + e.1 + e.0.w as i32), b.3.max(gy + e.2 + e.0.h as i32));
                big = big.max(g.size);
            }
            out.push((g, e.0, gx + e.1, gy + e.2, e.3.map(|s| (s.0, gx + s.1, gy + s.2))));
        }
        for r in &bars {
            b = (b.0.min(r.r.x as i32), b.1.min(r.r.y as i32), b.2.max(r.r.right() as i32 + 1), b.3.max(r.r.bottom() as i32 + 1));
        }
        if b.0 > b.2 {
            return Raw { gs: out, bars, shade: Vec::new(), w: 0, h: 0, x: 0, y: 0, stroke: stroke.1 };
        }
        let m = ((sh.near.0.max(sh.far.0) * 1.3 + sh.dy + stroke.0) * big).ceil() as i32 + 2;
        // în afara ecranului nu are rost să se deseneze decât puțin (tranzițiile mută stratul)
        let (mw, mh) = (sw as i32 / 4, shh as i32 / 4);
        let (x0, y0, x1, y1) = ((b.0 - m).max(-mw), (b.1 - m).max(-mh), (b.2 + m).min(sw as i32 + mw), (b.3 + m).min(shh as i32 + mh));
        let (w, h) = ((x1 - x0).max(1) as usize, (y1 - y0).max(1) as usize);
        let mut shade = Vec::new();
        if sh.near.1 > 0.0 {
            let mut cov = vec![0u8; w * h];
            for (g, m, x, y, s) in &out {
                let (m, x, y) = match s { Some(s) => (&s.0, s.1, s.2), None => (m, *x, *y) };
                if g.ghost || g.c >> 24 < 40 && g.word >= 0 {
                    continue;
                }
                let dy = y - y0 + (sh.dy * g.size).round() as i32;
                for my in 0..m.h {
                    for mx in 0..m.w {
                        let (px, py) = (x - x0 + mx as i32, dy + my as i32);
                        if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                            let d = &mut cov[py as usize * w + px as usize];
                            *d = (*d).max(m.a[my * m.w + mx]);
                        }
                    }
                }
            }
            shade = soften(&cov, w, h, sh.near.0 * big / 2.0);
            let k = |a: f32| (a * 256.0) as u32;
            if sh.far.1 > 0.0 {
                let far = soften(&cov, w, h, sh.far.0 * big / 2.0);
                shade.iter_mut().zip(far).for_each(|(a, b)| { let (p, q) = (*a as u32 * k(sh.near.1) >> 8, b as u32 * k(sh.far.1) >> 8); *a = (255 - (255 - p) * (255 - q) / 255) as u8 });
            } else {
                shade.iter_mut().for_each(|a| *a = (*a as u32 * k(sh.near.1) >> 8) as u8);
            }
        }
        Raw { gs: out, bars, shade, w, h, x: x0, y: y0, stroke: stroke.1 }
    }
    /// `look(cuvânt)` dă opacitatea și, dacă e cazul, altă culoare.
    fn compose(&self, look: impl Fn(i32) -> (f32, Option<Color>)) -> Image {
        let mut im = Image::new(self.w, self.h);
        im.px.iter_mut().zip(&self.shade).for_each(|(p, a)| *p = (*a as u32) << 24);
        for b in self.bars.iter().filter(|b| !b.above) {
            bar(&mut im, b, self.x, self.y, look(b.word).0);
        }
        for (g, _, _, _, s) in &self.gs {
            if let (Some((m, x, y)), false) = (s, g.ghost) {
                put(&mut im, m, x - self.x, y - self.y, alpha(self.stroke, look(g.word).0));
            }
        }
        for (g, m, x, y, _) in &self.gs {
            if !g.ghost {
                let (o, c) = look(g.word);
                put(&mut im, m, x - self.x, y - self.y, alpha(c.unwrap_or(g.c), o));
            }
        }
        for b in self.bars.iter().filter(|b| b.above) {
            bar(&mut im, b, self.x, self.y, 1.0);
        }
        im
    }
}
impl Layer {
    fn from(raw: Raw, pivot: Rect) -> Layer {
        Layer { im: raw.compose(|_| (1.0, None)), x: raw.x, y: raw.y, pivot, ..Default::default() }
    }
    fn bounds(&self) -> [i32; 4] {
        let mut b = [self.x, self.y, self.x + self.im.w as i32, self.y + self.im.h as i32];
        if let Some((r, ..)) = &self.glass {
            b = [b[0].min(r.x as i32), b[1].min(r.y as i32), b[2].max(r.right() as i32 + 1), b[3].max(r.bottom() as i32 + 1)];
        }
        b
    }
}

type M3 = [f32; 9];
fn mul(a: &M3, b: &M3) -> M3 {
    let mut o = [0.0; 9];
    for i in 0..3 {
        for j in 0..3 {
            o[i * 3 + j] = (0..3).map(|k| a[i * 3 + k] * b[k * 3 + j]).sum();
        }
    }
    o
}
fn inv(m: &M3) -> Option<M3> {
    let c = |a: usize, b: usize, c: usize, d: usize| m[a] * m[d] - m[b] * m[c];
    let k = [c(4, 5, 7, 8), -c(3, 5, 6, 8), c(3, 4, 6, 7)];
    let d = m[0] * k[0] + m[1] * k[1] + m[2] * k[2];
    if d.abs() < 1e-9 {
        return None;
    }
    Some([k[0], -c(1, 2, 7, 8), c(1, 2, 4, 5), k[1], c(0, 2, 6, 8), -c(0, 2, 3, 5), k[2], -c(0, 1, 6, 7), c(0, 1, 3, 4)].map(|v| v / d))
}
fn apply(m: &M3, x: f32, y: f32) -> (f32, f32) {
    let w = m[6] * x + m[7] * y + m[8];
    ((m[0] * x + m[1] * y + m[2]) / w, (m[3] * x + m[4] * y + m[5]) / w)
}
#[inline(always)]
fn lerp(p: u32, q: u32, t: u32) -> u32 {
    let rb = ((p & 0xff00ff) * (256 - t) + (q & 0xff00ff) * t) >> 8 & 0xff00ff;
    let ag = ((p >> 8 & 0xff00ff) * (256 - t) + (q >> 8 & 0xff00ff) * t) & 0xff00ff00;
    rb | ag
}
/// Unde începe și unde se termină partea ne-goală a fiecărui rând: restul nu se mai calculează.
fn spans(im: &Image) -> Vec<(i32, i32)> {
    im.px.chunks(im.w.max(1)).map(|r| match r.iter().position(|p| *p != 0) { Some(a) => (a as i32, r.iter().rposition(|p| *p != 0).unwrap_or(a) as i32 + 1), None => (0, 0) }).collect()
}
/// Desenează o imagine transformată; `im` acoperă dreptunghiul (x, y, w, h) din planul stratului.
fn warp(f: &mut Frame, im: &Image, sp: &[(i32, i32)], at: Rect, m: &M3, o: f32, clip: [i32; 4]) {
    let i = match inv(m) {
        Some(i) => i,
        None => return,
    };
    if o <= 0.003 || im.w < 2 || im.h < 2 {
        return;
    }
    let ps = [(at.x, at.y), (at.right(), at.y), (at.x, at.bottom()), (at.right(), at.bottom())].map(|(x, y)| apply(m, x, y));
    let b = ps.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)));
    let (x0, y0, x1, y1) = ((b.0.floor() as i32).max(clip[0]).max(0), (b.1.floor() as i32).max(clip[1]).max(0), (b.2.ceil() as i32).min(clip[2]).min(f.w as i32), (b.3.ceil() as i32).min(clip[3]).min(f.h as i32));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let (kx, ky) = (im.w as f32 / at.w, im.h as f32 / at.h);
    let op = (o * 256.0) as u32;
    let (w, iw, ih) = (f.w, im.w as i32, im.h as i32);
    let flat = i[6] == 0.0 && i[7] == 0.0;
    let level = i[3] == 0.0 && i[6] == 0.0; // fiecare rând de pe ecran vine dintr-un singur rând al stratului
    let part = &mut f.px[y0 as usize * w..y1 as usize * w];
    super::back::bands(part, w, |y, row| {
        let v = (y as i32 + y0) as f32 + 0.5;
        let span = |r: i32| if r >= 0 && r < ih { sp[r as usize] } else { (0, 0) };
        if level {
            let d = i[7] * v + i[8];
            if d <= 0.0 {
                return;
            }
            let sy = ((i[4] * v + i[5]) / d - at.y) * ky - 0.5;
            let (iy, ay) = (sy.floor() as i32, ((sy - sy.floor()) * 256.0) as u32);
            let (a, b) = (span(iy), span(iy + 1));
            let (lo, hi) = match (a.0 < a.1, b.0 < b.1) { (true, true) => (a.0.min(b.0), a.1.max(b.1)), (true, false) => a, (false, true) => b, _ => return };
            // coloanele de pe ecran în care cade partea ne-goală
            let (sx0, st) = (((i[0] * 0.5 + i[1] * v + i[2]) / d - at.x) * kx - 0.5, i[0] / d * kx);
            let from = (((lo as f32 - 1.0 - sx0) / st).floor() as i32).max(x0);
            let to = (((hi as f32 + 1.0 - sx0) / st).ceil() as i32).min(x1);
            let zero = [0u32; 0];
            let line = |r: i32| if r >= 0 && r < ih { &im.px[(r * iw) as usize..((r + 1) * iw) as usize] } else { &zero[..] };
            let (r0, r1) = (line(iy), line(iy + 1));
            let px = |r: &[u32], x: i32| if x < 0 { 0 } else { r.get(x as usize).copied().unwrap_or(0) };
            let (mut fx, step) = (((sx0 + st * from as f32) * 65536.0) as i64, (st * 65536.0) as i64);
            for p in row.get_mut(from.min(to) as usize..to.max(from.min(to)) as usize).unwrap_or(&mut []) {
                let (ix, ax) = ((fx >> 16) as i32, (fx >> 8 & 255) as u32);
                fx += step;
                let (a, b, c, e) = (px(r0, ix), px(r0, ix + 1), px(r1, ix), px(r1, ix + 1));
                if a | b | c | e != 0 {
                    *p = over_pre(*p, lerp(lerp(a, b, ax), lerp(c, e, ax), ay), op);
                }
            }
            return;
        }
        let g = |x: i32, y: i32| if x < 0 || y < 0 || x >= iw || y >= ih { 0 } else { im.px[(y * iw + x) as usize] };
        let (mut nx, mut ny, mut nd) = (i[0] * (x0 as f32 + 0.5) + i[1] * v + i[2], i[3] * (x0 as f32 + 0.5) + i[4] * v + i[5], i[6] * (x0 as f32 + 0.5) + i[7] * v + i[8]);
        for p in &mut row[x0 as usize..x1 as usize] {
            let (px, py, d) = (nx, ny, nd);
            nx += i[0];
            ny += i[3];
            nd += i[6];
            if d <= 0.0 {
                continue;
            }
            let q = if flat { 1.0 } else { 1.0 / d };
            let sy = (py * q - at.y) * ky - 0.5;
            let iy = sy.floor() as i32;
            let (a, b) = (span(iy), span(iy + 1));
            if a.0 >= a.1 && b.0 >= b.1 {
                continue;
            }
            let sx = (px * q - at.x) * kx - 0.5;
            let ix = sx.floor() as i32;
            if (ix + 1 < a.0 || ix >= a.1) && (ix + 1 < b.0 || ix >= b.1) {
                continue;
            }
            let (ax, ay) = (((sx - ix as f32) * 256.0) as u32, ((sy - iy as f32) * 256.0) as u32);
            let (a, b, c, e) = (g(ix, iy), g(ix + 1, iy), g(ix, iy + 1), g(ix + 1, iy + 1));
            if a | b | c | e != 0 {
                *p = over_pre(*p, lerp(lerp(a, b, ax), lerp(c, e, ax), ay), op);
            }
        }
    });
}
/// Jumătate din mărime, media a câte patru pixeli.
fn halved(im: &Image) -> Image {
    let (w, h) = (im.w.div_ceil(2), im.h.div_ceil(2));
    let mut o = Image::new(w, h);
    for y in 0..h {
        let r0 = &im.px[2 * y * im.w..(2 * y + 1) * im.w];
        let r1 = &im.px[(2 * y + 1).min(im.h - 1) * im.w..][..im.w];
        for (x, p) in o.px[y * w..(y + 1) * w].iter_mut().enumerate() {
            let x1 = (2 * x + 1).min(im.w - 1);
            let (a, b, c, d) = (r0[2 * x], r0[x1], r1[2 * x], r1[x1]);
            if a | b | c | d != 0 {
                let rb = ((a & 0xff00ff) + (b & 0xff00ff) + (c & 0xff00ff) + (d & 0xff00ff) + 0x20002) >> 2 & 0xff00ff;
                let ag = ((a >> 8 & 0xff00ff) + (b >> 8 & 0xff00ff) + (c >> 8 & 0xff00ff) + (d >> 8 & 0xff00ff) + 0x20002) >> 2 & 0xff00ff;
                *p = rb | ag << 8;
            }
        }
    }
    o
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Demo {
    Verse,
    Clock,
}
#[derive(Default)]
struct Slot {
    layer: Option<Layer>,
    play: Option<Play>,
    on: bool,
}
pub struct Live {
    pub w: usize,
    pub h: usize,
    pub eco: bool,
    pub demo: Option<Demo>,
    pub lookup: Box<dyn Fn(&str) -> Json + Send>,
    brand: Image,
    st: Arc<Json>,
    have: bool,
    // fundal
    load: Loader,
    back: Option<Back>,
    keep: Vec<Back>, // fundalurile folosite de curând
    want: Option<Spec>,
    fade: Option<(Vec<u32>, Instant, f32)>,
    // conținut
    verse: Slot,
    clock: Slot,
    key: String,
    next: Option<Next>,
    sec: u32,
    daily: (String, String),
    logo: Option<(String, u32, Image)>,
    tick: Option<(String, Image, Instant)>,
    own: (String, Option<FaceId>),
    old: Vec<[i32; 4]>,
    all: bool,
    black: bool,
    dirty: bool,
    step_at: Instant,
    pub note: Option<String>,
    pub clock_box: [i32; 4],
    pub logo_box: [i32; 4],
    demo_play: Option<Instant>,
}
enum Next {
    Verse,
    Hide,
}
/// Ce s-a schimbat pe ecran și peste cât timp mai trebuie un cadru.
pub struct Drawn {
    pub dirty: Vec<[i32; 4]>,
    pub next: Option<Duration>,
}
pub const DEMO_LABEL: &str = "Ioan 3:16";
pub const DEMO_TEXT: &str = "Fiindcă atât de mult a iubit Dumnezeu lumea, că a dat pe singurul Lui Fiu, pentru ca oricine crede în El să nu piară, ci să aibă viața veșnică.";
pub fn is_num(w: &str) -> bool {
    !w.is_empty() && w.chars().all(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".contains(c))
}
fn hidden(i: usize, mask: u32) -> bool {
    (i as u32 + 1).wrapping_mul(2654435761) % 100 < mask
}
fn hidden_word(i: usize, mask: u32) -> bool {
    hidden(i, mask)
}

impl Live {
    pub fn new(w: usize, h: usize, eco: bool, media: PathBuf, lookup: Box<dyn Fn(&str) -> Json + Send>) -> Live {
        let brand = crate::files::embedded("assets/logo.png").and_then(|d| super::img::decode(&d).ok()).unwrap_or_default();
        Live {
            w, h, eco, demo: None, lookup, brand, st: Arc::new(Json::obj()), have: false, load: Loader::new(media), back: None, keep: Vec::new(), want: None, fade: None, verse: Slot::default(), clock: Slot::default(), key: String::new(), next: None, sec: 99, daily: Default::default(),
            logo: None, tick: None, own: Default::default(), old: Vec::new(), all: true, black: false, dirty: true, step_at: Instant::now(), note: None, clock_box: [0; 4], logo_box: [0; 4], demo_play: None,
        }
    }
    pub fn resize(&mut self, w: usize, h: usize, f: &mut Fonts) {
        if (w, h) == (self.w, self.h) || w < 8 || h < 8 {
            return;
        }
        (self.w, self.h) = (w, h);
        self.back = None;
        self.keep.clear();
        self.want = None;
        self.fade = None;
        self.logo = None;
        self.tick = None;
        self.sec = 99;
        self.all = true;
        if self.have {
            let s = self.st.clone();
            self.ask_back(&s);
            self.rebuild(f);
        }
    }
    fn vis(&self) -> bool {
        match self.demo {
            Some(d) => d == Demo::Verse,
            None => self.st.get("visible").map(|v| v.truthy()).unwrap_or(false),
        }
    }
    fn set(s: &Json) -> Set<'_> {
        static NONE: Json = Json::Null;
        Set(s.get("settings").unwrap_or(&NONE))
    }
    fn ask_back(&mut self, st: &Arc<Json>) {
        let s = Self::set(st);
        let i = if !self.vis() && s.on("idleBg") { "i" } else { "" };
        let k = |n: &str| format!("{}{}", i, n);
        let mut spec = Spec { kind: s.t(&k("bgType")).into(), anim: s.t(&k("anim")).into(), speed: s.n(&k("animSpeed")), c: [s.c(&k("color1")), s.c(&k("color2")), s.c(&k("color3"))], angle: s.n(&k("angle")), media: s.t(&k("media")).into(), overlay: s.n(&k("overlay")), contrast: if s.on("autoContrast") { Some(s.c("textColor")) } else { None } };
        // ce nu contează pentru tipul ales nu trebuie să reîncarce fundalul
        if spec.kind != "media" { spec.media.clear() }
        if spec.kind != "animated" { spec.anim.clear(); spec.speed = 1.0; spec.c[2] = 0 }
        if spec.kind == "solid" { spec.c[1] = 0; spec.angle = 0.0 }
        if spec.kind == "media" { spec.c = [0; 3]; spec.angle = 0.0 }
        if self.want.as_ref() == Some(&spec) {
            return;
        }
        self.want = Some(spec.clone());
        if self.back.as_ref().map(|b| b.spec == spec).unwrap_or(false) {
            return;
        }
        if let Some(p) = self.keep.iter().position(|b| b.spec == spec) {
            let b = self.keep.remove(p);
            return self.swap(b);
        }
        // culorile simple se calculează pe loc, fișierele într-un fir separat
        if spec.kind == "media" && self.back.is_some() {
            self.load.ask(spec, self.w, self.h, self.eco);
        } else {
            let b = Back::build(spec, self.w, self.h, &self.load.media, self.eco);
            self.swap(b);
        }
    }
    fn swap(&mut self, b: Back) {
        if b.note.is_some() {
            self.note = b.note.clone();
        }
        let s = self.st.clone();
        let ms = Self::set(&s).n("fade");
        if let Some(o) = self.back.take() {
            if ms > 0.0 && o.base.len() == b.base.len() {
                self.fade = Some((o.base.clone(), Instant::now(), ms));
            }
            if o.spec.kind == "media" || o.spec.kind == "animated" {
                self.keep.push(o);
                if self.keep.len() > 3 {
                    self.keep.remove(0);
                }
            }
        }
        self.back = Some(b);
        self.all = true;
    }

    /// Starea nouă de la motor.
    pub fn update(&mut self, st: Arc<Json>, f: &mut Fonts) {
        let old = std::mem::replace(&mut self.st, st.clone());
        let s = Self::set(&st);
        let changed = !self.have || old.get("settings").map(|o| o != s.0).unwrap_or(true);
        self.have = true;
        self.ask_back(&st);
        if s.t("fontFile") != self.own.0 {
            let n = s.t("fontFile").to_string();
            let id = if n.is_empty() { None } else { f.file(&self.load.media.join(&n)) };
            if id.is_none() && !n.is_empty() {
                self.note = Some(format!("Fontul „{}” nu poate fi citit (sunt bune .ttf, .otf, .woff).", n));
            }
            self.own = (n, id);
        }
        if changed {
            self.sec = 99;
            self.all = true;
            self.tick = None;
        }
        let vis = self.vis();
        let demo = self.demo == Some(Demo::Verse) && !st.get("visible").map(|v| v.truthy()).unwrap_or(false);
        let key = if !vis { String::new() } else if demo { "demo".into() } else { ["label", "text", "texts", "multi", "kind"].iter().map(|k| st.get(k).map(|v| v.dump()).unwrap_or_default()).collect::<Vec<_>>().join("\n") };
        let dur = if s.t("transition") == "none" { 0.0 } else { s.n("fade") };
        let e = fx(s.t("transition"));
        let clock = !vis && s.t("idleMode") == "clock" || self.demo == Some(Demo::Clock);
        let now = Instant::now();
        let (Some((come, go, ease)), true) = (e, dur > 0.0) else {
            // fără tranziție
            self.next = None;
            self.verse.play = None;
            self.clock.play = None;
            if vis {
                self.build_verse(f);
            }
            self.verse.on = vis;
            self.clock.on = clock;
            self.key = key;
            self.dirty = true;
            return;
        };
        let out = |slot: &Slot, k: f32| Play { far: go, ease: Ease::In, t0: now, ms: dur * k, out: true, o0: slot.play.map(|p| p.pose(now).0.o).unwrap_or(1.0) };
        let enter = |k: f32| Play { far: come, ease, t0: now, ms: dur * k, out: false, o0: 1.0 };
        if vis && self.verse.on {
            if self.next.is_some() {
                self.next = Some(Next::Verse);
            } else if self.key != key {
                self.verse.play = Some(out(&self.verse, 0.42));
                self.next = Some(Next::Verse);
            } else {
                self.build_verse(f);
            }
        } else if vis {
            if self.clock.on {
                self.clock.play = Some(out(&self.clock, 0.4));
            }
            self.build_verse(f);
            self.verse.on = true;
            self.verse.play = Some(enter(1.0));
        } else if self.verse.on {
            if self.next.is_none() {
                self.verse.play = Some(out(&self.verse, 0.45));
            }
            self.next = Some(Next::Hide);
        } else {
            let leaving = self.clock.play.map(|p| p.out).unwrap_or(false);
            if clock && (!self.clock.on || leaving) {
                self.clock.on = true;
                self.clock.play = Some(enter(1.0));
            } else if !clock {
                self.clock.on = false;
            }
        }
        self.key = key;
        self.dirty = true;
    }
    /// Arată o dată tranziția aleasă, chiar dacă nu e nimic pe ecran.
    pub fn show_transition(&mut self, f: &mut Fonts) {
        let st = self.st.clone();
        let s = Self::set(&st);
        if let Some((come, _, ease)) = fx(s.t("transition")) {
            let now = Instant::now();
            if !self.verse.on {
                self.demo = Some(Demo::Verse);
                self.build_verse(f);
                self.verse.on = true;
                self.clock.on = false;
                self.demo_play = Some(now + Duration::from_millis(s.n("fade") as u64 + 900));
            }
            self.verse.play = Some(Play { far: come, ease, t0: now, ms: s.n("fade").max(1.0), out: false, o0: 1.0 });
            self.dirty = true;
        }
    }
    fn rebuild(&mut self, f: &mut Fonts) {
        if self.verse.on {
            self.build_verse(f);
        }
        self.dirty = true;
    }

    /// Versetul (sau strofa) și referința: mărimea se alege astfel încât textul să umple caseta fără să o depășească.
    fn build_verse(&mut self, f: &mut Fonts) {
        let st = self.st.clone();
        let s = Self::set(&st);
        let (w, h) = (self.w as f32, self.h as f32);
        let (vw, vh) = (w / 100.0, h / 100.0);
        let demo = self.demo == Some(Demo::Verse) && !st.get("visible").map(|v| v.truthy()).unwrap_or(false);
        let song = !demo && st.str_or("kind", "") == "text";
        let label = if demo { DEMO_LABEL.to_string() } else { st.str_or("label", "") };
        let texts: Vec<(String, String)> = if demo { vec![] } else { st.get("texts").and_then(|t| t.as_arr()).map(|a| a.iter().map(|x| (x.str_or("name", ""), x.str_or("text", ""))).collect()).unwrap_or_default() };
        let many = texts.len() > 1;
        let cols = many && st.str_or("multi", "") == "columns";
        let tidy = |t: &str| { let t = super::font::compose(t); let t = if song { t } else { t.split([' ', '\n', '\t', '\r']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") }; let t = if s.on("upper") { t.to_uppercase() } else { t }; if s.on("quotes") && !song { format!("„{}”", t) } else { t } };
        let body: Vec<(String, String)> = if many { texts.iter().map(|(n, t)| (n.to_uppercase(), tidy(t))).collect() } else { vec![(String::new(), tidy(if demo { DEMO_TEXT } else { st.get("text").and_then(|t| t.as_str()).unwrap_or("") }))] };
        let region = rect(s.n("boxX") * vw, s.n("boxY") * vh, s.n("boxW") * vw, s.n("boxH") * vh);
        let (k, kh) = (s.n("boxW") / 100.0, s.n("boxH") / 100.0);
        let ticker = s.on("tickOn") && !s.t("tickText").is_empty();
        let mut r = region;
        let m = s.n("margin");
        r.top(m * 0.8 * kh * vh);
        r.low((m * 0.8 * kh + if ticker && s.n("boxY") + s.n("boxH") > 93.0 { 7.0 } else { 0.0 }) * vh);
        r.left(m * k * vw);
        r.rest(m * k * vw);
        let weight = s.n("fontWeight") as u32;
        let main = f.style(self.own.1, s.t("fontFamily"), weight, s.on("italic"));
        let lab = f.style(self.own.1, s.t("fontFamily"), 600, false);
        let mut styles: HashMap<usize, (f32, f32)> = HashMap::new();
        let mut gs: Vec<Gd> = Vec::new();
        let mut bars: Vec<Bar> = Vec::new();
        let align = |x: f32, w: f32, lw: f32| match s.t("align") { "left" => x, "right" => x + w - lw, _ => x + (w - lw) / 2.0 };
        // referința
        if s.on("showLabel") && !label.is_empty() {
            let size = s.n("labelSize") * vh;
            let n = size * 1.22;
            let q = if s.t("labelPos") == "top" { let mut q = r.top(2.0 * vh + n); q.top(2.0 * vh); q } else { r.low(n) };
            if s.t("labelPos") != "top" {
                r.low(2.0 * vh);
            }
            let (mut g, mut lw) = f.shape(&label, &lab, size, 0.0);
            let mut size = size;
            if lw > q.w {
                size *= q.w / lw;
                (g, lw) = f.shape(&label, &lab, size, 0.0);
            }
            let x = align(q.x, q.w, lw);
            styles.insert(size.to_bits() as usize, (lab.bold, lab.slant));
            gs.extend(g.iter().map(|p| Gd { face: p.face, g: p.g, x: x + p.x, y: q.y + q.h / 2.0 + size * 0.35, size, c: s.c("labelColor"), word: -1, ghost: false, main: false }));
        }
        // textul, măsurat o dată la mărimea 1; restul e doar scalare
        let (lh, ls) = (s.n("lineH").max(0.7), s.n("letterSp"));
        type Unit<'a> = Vec<(&'a str, Vec<Placed>, f32)>;
        let units: Vec<Unit> = body.iter().map(|(_, t)| t.split('\n').map(|p| { let (g, w) = f.shape(p, &main, 100.0, ls); (p, g.into_iter().map(|g| Placed { x: g.x / 100.0, ..g }).collect(), w / 100.0) }).collect()).collect();
        let pad = if s.on("boxOn") { (0.7, 0.42) } else { (0.0, 0.0) };
        let nc = units.len() as f32;
        let width = |z: f32| if cols { (r.w / z - 2.0 * pad.0 - 1.2 * (nc - 1.0)) / nc } else { r.w / z - 2.0 * pad.0 };
        let small = if many { 0.38 * lh + 0.38 * 0.35 } else { 0.0 };
        let measure = |z: f32, w: f32| -> (Vec<f32>, bool, usize) {
            let (mut hs, mut bad, mut n) = (Vec::new(), false, 0);
            for u in &units {
                let mut c = 0;
                for (p, g, t) in u {
                    bad |= break_line(p, g, *t, w, &mut |_, _, _| c += 1);
                }
                n += c;
                hs.push(c as f32 * lh + small);
            }
            let _ = z;
            (hs, bad, n)
        };
        let total = |hs: &[f32]| if cols { hs.iter().cloned().fold(0.0, f32::max) } else { hs.iter().sum::<f32>() + 0.55 * (hs.len() as f32 - 1.0) };
        let (mut lo, mut hi) = (4.0f32.min(h * 0.01), h * s.n("maxFont").max(1.0) / 100.0);
        for _ in 0..16 {
            let z = (lo + hi) / 2.0;
            let wz = width(z);
            let ok = wz > 0.5 && { let (hs, bad, _) = measure(z, wz); !bad && (total(&hs) + 2.0 * pad.1) * z <= r.h };
            if ok { lo = z } else { hi = z }
        }
        let mut z = lo;
        // la cântări, versurile rămân întregi dacă e destul să fie scrise puțin mai mic
        if song && measure(z, width(z)).2 > units.iter().map(|u| u.len()).sum::<usize>() {
            let longest = units.iter().flatten().map(|l| l.2).fold(0.0, f32::max);
            let one = r.w / (longest * 1.002 + 2.0 * pad.0);
            if one >= z * 0.7 {
                z = one.min(z);
            }
        }
        let mut wz = width(z).max(0.5);
        // rânduri echilibrate: aceeași înălțime, dar fără un cuvânt rătăcit pe ultimul rând
        let n0 = measure(z, wz);
        if !cols && !song && s.t("align") == "center" && n0.2 > 1 && !n0.1 {
            let (mut a, mut b) = (wz * 0.4, wz);
            for _ in 0..12 {
                let m = (a + b) / 2.0;
                let q = measure(z, m);
                if q.2 <= n0.2 && !q.1 && q.0 == n0.0 { b = m } else { a = m }
            }
            wz = b;
        }
        let hs = measure(z, wz).0;
        let th = total(&hs) * z;
        let full = th + 2.0 * pad.1 * z;
        let y0 = r.y + match s.t("valign") { "top" => 0.0, "bottom" => r.h - full, _ => (r.h - full) / 2.0 } + pad.1 * z;
        styles.insert(z.to_bits() as usize, (main.bold, main.slant));
        let (hl, mask) = (st.get("hl").and_then(|a| a.as_arr()).map(|a| a.iter().filter_map(|x| x.as_i64()).collect::<Vec<_>>()).unwrap_or_default(), st.get("mask").and_then(|m| m.as_i64()).unwrap_or(0) as u32);
        let read = st.get("read").filter(|r| r.is_obj() && !demo);
        let (hc, hs_) = (s.c("hlColor"), s.t("hlStyle"));
        let color = s.c("textColor");
        let words = !demo && (!hl.is_empty() || mask > 0 || read.is_some());
        let mut wl: Vec<f32> = Vec::new(); // „lungimea” fiecărui cuvânt, pentru ritmul citirii
        let mut widest = 0f32;
        let mut y = y0;
        let cw = width(z) * z;
        for (i, u) in units.iter().enumerate() {
            let (cx, cw) = if cols { (r.x + pad.0 * z + i as f32 * (cw + 1.2 * z), cw) } else { (r.x, r.w) };
            let mut ly = if cols { y0 + (th - hs[i] * z) / 2.0 } else { y };
            if many {
                let size = z * 0.38;
                let (g, w) = f.shape(&body[i].0, &main, size, 0.08);
                let x = align(cx, cw, w);
                styles.insert(size.to_bits() as usize, (main.bold, main.slant));
                gs.extend(g.iter().map(|p| Gd { face: p.face, g: p.g, x: x + p.x, y: ly + size * lh / 2.0 + size * 0.35, size, c: alpha(color, 0.6), word: -1, ghost: false, main: false }));
                ly += small * z;
            }
            for (p, g, t) in u {
                let mut lines = Vec::new();
                break_line(p, g, *t, if cols { width(z) } else { wz }, &mut |a, b, w| lines.push((a, b, w)));
                for (a, b, lw) in lines {
                    let x = align(cx, cw, lw * z);
                    widest = widest.max(lw * z);
                    let first = g.iter().find(|q| q.at >= a).map(|q| q.x).unwrap_or(0.0);
                    let base = ly + lh * z / 2.0 + z * 0.33;
                    let row: Vec<&Placed> = g.iter().filter(|q| q.at >= a && q.at < b).collect();
                    // cuvintele rândului: început, sfârșit
                    let mut from: Option<(usize, f32)> = None;
                    let mut mark = Vec::new();
                    let flush = |from: &mut Option<(usize, f32)>, end: f32, to: usize, wl: &mut Vec<f32>, mark: &mut Vec<(usize, f32, f32, bool)>| {
                        if let Some((at, x)) = from.take() {
                            let t = &p[at..to];
                            mark.push((wl.len(), x, end, is_num(t)));
                            wl.push(if is_num(t) { 0.0 } else { t.chars().count() as f32 + 3.0 + if t.ends_with(['.', ',', ';', ':', '!', '?']) { 4.0 } else { 0.0 } });
                        }
                    };
                    for (j, q) in row.iter().enumerate() {
                        let sp = p[q.at..].starts_with(|c: char| c.is_whitespace());
                        if sp && i == 0 {
                            flush(&mut from, q.x - ls, q.at, &mut wl, &mut mark);
                        } else if from.is_none() && i == 0 {
                            from = Some((q.at, q.x));
                        }
                        let _ = j;
                        gs.push(Gd { face: q.face, g: q.g, x: x + (q.x - first) * z, y: base, size: z, c: color, word: if words && i == 0 { wl.len() as i32 } else { -1 }, ghost: false, main: true });
                    }
                    flush(&mut from, first + lw - ls, b, &mut wl, &mut mark);
                    if words && i == 0 {
                        for (n, a, b, num) in mark {
                            let (a, b) = (x + (a - first) * z, x + (b - first) * z);
                            let hide = mask > 0 && !num && hidden_word(n, mask);
                            let on = hl.contains(&(n as i64));
                            let sel = gs.iter_mut().filter(|g| g.word == n as i32);
                            if hide {
                                sel.for_each(|g| g.ghost = true);
                                bars.push(Bar { r: rect(a, base + z * 0.12, b - a, (z * 0.07).max(1.0)), rad: 0.0, c: hc, word: -2, above: true });
                            } else if on {
                                match hs_ {
                                    "color" => sel.for_each(|g| g.c = hc),
                                    "underline" => bars.push(Bar { r: rect(a, base + z * 0.14, b - a, (z * 0.09).max(1.0)), rad: 0.0, c: hc, word: n as i32, above: true }),
                                    "glow" => bars.push(Bar { r: rect(a - z * 0.1, base - z * 0.82, b - a + z * 0.2, z * 1.1), rad: z * 0.3, c: alpha(hc, 0.42), word: n as i32, above: false }),
                                    _ => {
                                        sel.for_each(|g| { g.c = 0xff111111; g.main = false });
                                        bars.push(Bar { r: rect(a - z * 0.1, base - z * 0.86, b - a + z * 0.2, z * 1.12), rad: z * 0.12, c: hc, word: n as i32, above: false });
                                    }
                                }
                            }
                        }
                    }
                    ly += lh * z;
                }
            }
            if !cols {
                y += (hs[i] + 0.55) * z;
            }
        }
        // evidențierile vecine se unesc, ca un marker adevărat
        let mut j = 1;
        while j < bars.len() {
            let (a, b) = (bars[j - 1].clone(), bars[j].clone());
            if a.word >= 0 && b.word == a.word + 1 && a.r.y == b.r.y && read.is_none() {
                bars[j - 1].r.w = b.r.right() - a.r.x;
                bars[j - 1].word = b.word;
                bars.remove(j);
            } else {
                j += 1;
            }
        }
        let sh = s.n("shadow");
        let shadow = Shadow { dy: 0.04, near: (0.14, sh), far: (0.5, sh * 0.35) };
        let raw = Raw::new(f, gs, bars, &styles, shadow, (s.n("stroke"), s.c("strokeColor")), self.w, self.h);
        let glass = if s.on("boxOn") {
            let bw = if cols { r.w } else { (widest + 2.0 * pad.0 * z).min(r.w) };
            Some((rect(align(r.x, r.w, bw), y0 - pad.1 * z, bw, full), s.n("boxRad") * vh, s.n("boxBlur") * w / 1600.0, alpha(s.c("boxColor"), s.n("boxOp"))))
        } else {
            None
        };
        let reading = read.map(|r| {
            let sum: f32 = wl.iter().sum::<f32>().max(1.0);
            let total = wl.len() as f32 / (r.get("wpm").and_then(|w| w.as_i64()).unwrap_or(110) as f32) * 60_000.0;
            let mut acc = 0.0;
            (wl.iter().map(|v| { acc += v / sum * total; acc }).collect::<Vec<f32>>(), r.get("t0").and_then(|t| t.as_i64()).unwrap_or(0) as u64)
        }).filter(|(e, t0)| crate::util::now_ms().saturating_sub(*t0) as f32 <= e.last().copied().unwrap_or(0.0) + 1200.0);
        let mut l = match reading {
            Some((ends, t0)) => Layer { x: raw.x, y: raw.y, pivot: region, read: Some(Reading { raw, ends, t0, now: -9, hl: hc }), ..Default::default() },
            None => Layer::from(raw, region),
        };
        l.glass = glass;
        step_read(&mut l);
        self.verse.layer = Some(l);
        self.dirty = true;
    }

    /// Ecranul de așteptare: ceas, dată, mesaj, sărbătoare, numărătoare inversă, versetul zilei.
    fn build_clock(&mut self, f: &mut Fonts, t: &Local) {
        let st = self.st.clone();
        let s = Self::set(&st);
        let (w, h) = (self.w as f32, self.h as f32);
        let (vw, vh) = (w / 100.0, h / 100.0);
        let fam = if s.t("clockFont").is_empty() { s.t("fontFamily") } else { s.t("clockFont") };
        let own = if s.t("clockFont").is_empty() { self.own.1 } else { None };
        let col = s.c("clockColor");
        let gold = 0xfff5c542;
        let thin = f.style(own, fam, 300, false);
        let reg = f.style(own, fam, 400, false);
        let semi = f.style(own, fam, 600, false);
        let ital = f.style(own, fam, 400, true);
        // (înălțime, spațiu deasupra, conținut)
        enum It<'a> { Logo, Dial(f32), Line(String, &'a Style, f32, Color, bool) }
        let mut v: Vec<(f32, f32, It)> = Vec::new();
        let size = s.n("clockSize");
        if s.on("idleLogo") {
            v.push((12.0 * vh, 0.0, It::Logo));
        }
        if !s.t("title").is_empty() {
            let z = s.n("titleSize") * vh;
            v.push((z * 1.2, if v.is_empty() { 0.0 } else { 2.5 * vh }, It::Line(s.t("title").into(), &semi, z, col, false)));
        }
        let gap = if v.is_empty() { 0.0 } else if matches!(v.last(), Some((_, _, It::Logo))) { 2.5 * vh } else { 2.0 * vh };
        if s.t("clockStyle") == "analog" {
            v.push((size * 1.8 * vh, gap, It::Dial(size * 1.8 * vh)));
        } else {
            v.push((size * vh, gap, It::Line(t.time(s.on("format24"), s.on("showSeconds")), &thin, size * vh, col, true)));
        }
        if s.on("showDate") {
            let z = (size * 0.19).max(3.0) * vh;
            v.push((z * 1.2, 2.0 * vh, It::Line(t.date(s.t("dateStyle")), &reg, z, alpha(col, 0.9), false)));
        }
        let fm = clock::feast(t, s.t("feast"));
        if !fm.is_empty() {
            v.push((6.0 * vh, 2.0 * vh, It::Line(fm.into(), &semi, 5.0 * vh, gold, false)));
        }
        if s.on("cdOn") {
            let p: Vec<i64> = s.t("cdTime").split(':').filter_map(|x| x.parse().ok()).collect();
            if let [a, b] = p[..] {
                let n = a * 3600 + b * 60 - t.seconds();
                if n > 0 {
                    let z = (size * 0.22).max(3.5) * vh;
                    let c = if n >= 3600 { format!("{}:{:02}:{:02}", n / 3600, n % 3600 / 60, n % 60) } else { format!("{:02}:{:02}", n / 60, n % 60) };
                    let l = s.t("cdLabel").trim();
                    v.push((z * 1.2, 2.5 * vh, It::Line(if l.is_empty() { c } else { format!("{} {}", l, c) }, &reg, z, gold, true)));
                }
            }
        }
        if s.on("daily") {
            let k = format!("{}-{}-{}", t.y, t.m, t.d);
            if self.daily.0 != k {
                let r = (self.lookup)(clock::daily(t));
                self.daily = (k, String::new());
                if r.str_or("type", "") == "ref" {
                    let n = |k: &str| r.get(k).and_then(|v| v.as_i64());
                    let (a, b) = (n("verse").unwrap_or(1), n("to"));
                    let tx: Vec<String> = r.get("verses").and_then(|v| v.as_arr()).map(|l| l.iter().filter_map(|x| x.as_arr()).filter(|x| x[0].as_i64().map(|i| i >= a && i <= b.unwrap_or(a)).unwrap_or(false)).filter_map(|x| x[1].as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
                    self.daily.1 = format!("„{}” — {}\u{a0}{}:{}{}", tx.join(" "), r.str_or("bookName", "").replace(' ', "\u{a0}"), n("chapter").unwrap_or(0), a, b.map(|b| format!("-{}", b)).unwrap_or_default());
                }
            }
            if !self.daily.1.is_empty() {
                let z = 3.1 * vh;
                let d = self.daily.1.clone();
                let ls = super::ui::wrap(f, &d, &ital, z, 74.0 * vw, 0.0);
                for (i, l) in ls.iter().enumerate() {
                    v.push((z * 1.4, if i == 0 { 3.2 * vh } else { 0.0 }, It::Line(d[l.0..l.1].into(), &ital, z, alpha(col, 0.86), false)));
                }
            }
        }
        let total: f32 = v.iter().map(|x| x.0 + x.1).sum();
        let pos = s.t("clockPos");
        let (ox, oy) = (s.n("clockX") * vw, s.n("clockY") * vh);
        let mut y = oy + match pos { "tl" | "tr" | "tc" => 5.0 * vh, "bl" | "br" | "bc" => h - 5.0 * vh - total, _ => (h - total) / 2.0 };
        let place = |lw: f32| ox + match pos { "tl" | "bl" => 5.0 * vw, "tr" | "br" => w - 5.0 * vw - lw, _ => (w - lw) / 2.0 };
        let mut gs = Vec::new();
        let mut styles = HashMap::new();
        let mut logo = None;
        let mut dial = None;
        let mut bb = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for (ih, gap, it) in &v {
            y += gap;
            let lw;
            match it {
                It::Logo => {
                    lw = ih * self.brand.w as f32 / self.brand.h.max(1) as f32;
                    logo = Some(rect(place(lw), y, lw, *ih));
                }
                It::Dial(d) => {
                    lw = *d;
                    dial = Some(rect(place(lw), y, *d, *d));
                }
                It::Line(t, st, z, c, tab) => {
                    let (mut g, mut tw) = f.shape(t, st, *z, 0.0);
                    if *tab {
                        // cifre de aceeași lățime: ceasul nu tremură de la o secundă la alta
                        let dw = "0123456789".chars().map(|c| f.width(&c.to_string(), st, *z)).fold(0.0, f32::max);
                        let (mut x, mut prev) = (0.0, 0.0);
                        let ends: Vec<f32> = g.iter().skip(1).map(|p| p.x).chain([tw]).collect();
                        for (p, e) in g.iter_mut().zip(ends) {
                            let own = e - prev;
                            prev = e;
                            let dig = t[p.at..].starts_with(|c: char| c.is_ascii_digit());
                            p.x = if dig { x + (dw - own) / 2.0 } else { x };
                            x += if dig { dw } else { own };
                        }
                        tw = x;
                    }
                    lw = tw;
                    let x = place(tw);
                    styles.insert(z.to_bits() as usize, (st.bold, st.slant));
                    let blink = *tab && s.on("blinkColon") && t.len() < 12 && self.sec_odd();
                    gs.extend(g.iter().map(|p| Gd { face: p.face, g: p.g, x: x + p.x, y: y + ih / 2.0 + z * 0.35, size: *z, c: *c, word: -1, ghost: blink && t[p.at..].starts_with(':'), main: false }));
                }
            }
            let x = place(lw);
            bb = [bb[0].min(x), bb[1].min(y), bb[2].max(x + lw), bb[3].max(y + ih)];
            y += ih;
        }
        self.clock_box = bb.map(|v| v as i32);
        let raw = Raw::new(f, gs, Vec::new(), &styles, Shadow { dy: 0.04, near: (0.14, 0.65), far: (0.0, 0.0) }, (0.0, 0), self.w, self.h);
        let mut l = Layer::from(raw, rect(0.0, 0.0, w, h));
        if logo.is_some() || dial.is_some() {
            // stratul se întinde ca să cuprindă și desenele
            let u = [logo, dial].iter().flatten().fold(l.bounds(), |b, r| [b[0].min(r.x as i32 - 4), b[1].min(r.y as i32 - 4), b[2].max(r.right() as i32 + 4), b[3].max(r.bottom() as i32 + 4)]);
            let u = if l.im.w == 0 { let r = logo.or(dial).unwrap(); [r.x as i32 - 4, r.y as i32 - 4, r.right() as i32 + 4, r.bottom() as i32 + 4] } else { u };
            let mut im = Image::new((u[2] - u[0]).max(1) as usize, (u[3] - u[1]).max(1) as usize);
            for yy in 0..l.im.h {
                let o = (yy as i32 + l.y - u[1]) as usize * im.w + (l.x - u[0]) as usize;
                im.px[o..o + l.im.w].copy_from_slice(&l.im.px[yy * l.im.w..(yy + 1) * l.im.w]);
            }
            if let Some(r) = logo {
                let b = self.brand.scaled(r.w as usize, r.h as usize);
                let (bx, by) = (r.x as i32 - u[0], r.y as i32 - u[1]);
                for yy in 0..b.h {
                    for xx in 0..b.w {
                        let (x, y) = (bx + xx as i32, by + yy as i32);
                        if x >= 0 && y >= 0 && (x as usize) < im.w && (y as usize) < im.h {
                            let d = &mut im.px[y as usize * im.w + x as usize];
                            *d = over_pre(*d, b.px[yy * b.w + xx], 235);
                        }
                    }
                }
            }
            if let Some(r) = dial {
                let (cx, cy, k) = (r.x + r.w / 2.0 - u[0] as f32, r.y + r.w / 2.0 - u[1] as f32, r.w / 200.0);
                let mut hand = |a: f32, y0: f32, y1: f32, t: f32, c: Color| {
                    let (sn, cs) = a.to_radians().sin_cos();
                    let mut p = Path::new();
                    p.segs.push([cx + sn * y0 * k, cy - cs * y0 * k, cx + sn * y1 * k, cy - cs * y1 * k]);
                    let (m, x, y) = p.stroke((t * k).max(1.0));
                    put(&mut im, &m, x, y, c);
                };
                for i in 0..12 {
                    hand(i as f32 * 30.0, 88.0, if i % 3 > 0 { 80.0 } else { 72.0 }, if i % 3 > 0 { 2.0 } else { 4.0 }, col);
                }
                let (sec, mi) = (t.s as f32, t.mi as f32);
                hand((t.h as f32 % 12.0 + mi / 60.0) * 30.0, 0.0, 48.0, 7.0, col);
                hand((mi + sec / 60.0) * 6.0, 0.0, 72.0, 5.0, col);
                if s.on("showSeconds") {
                    hand(sec * 6.0, 0.0, 80.0, 2.0, gold);
                }
            }
            (l.im, l.x, l.y) = (im, u[0], u[1]);
        }
        self.clock.layer = Some(l);
        self.dirty = true;
    }
    fn sec_odd(&self) -> bool {
        self.sec % 2 == 1
    }

    /// Desenează ce s-a schimbat.
    pub fn draw(&mut self, fr: &mut Frame, f: &mut Fonts) -> Drawn {
        let now = Instant::now();
        let dt = (now - self.step_at).as_secs_f32().min(0.1);
        if fr.resize(self.w, self.h) {
            self.all = true;
        }
        let st = self.st.clone();
        let s = Self::set(&st);
        while let Some(b) = self.load.take() {
            if self.want.as_ref() == Some(&b.spec) && (b.base.len() == self.w * self.h) {
                self.swap(b);
            }
        }
        if self.demo_play.map(|t| now >= t).unwrap_or(false) {
            self.demo_play = None;
            self.demo = None;
            self.key.clear();
            let st = self.st.clone();
            self.update(st, f);
        }
        // sfârșitul ieșirii: intră ce urmează
        if self.verse.play.map(|p| p.pose(now).1).unwrap_or(false) {
            self.verse.play = None;
            self.dirty = true;
            let (dur, e) = (s.n("fade"), fx(s.t("transition")));
            let enter = |k: f32| e.map(|(come, _, ease)| Play { far: come, ease, t0: Instant::now(), ms: dur * k, out: false, o0: 1.0 });
            match self.next.take() {
                Some(Next::Verse) => {
                    self.build_verse(f);
                    self.verse.play = enter(0.65);
                }
                Some(Next::Hide) => {
                    self.verse.on = false;
                    if s.t("idleMode") == "clock" {
                        self.clock.on = true;
                        self.clock.play = enter(1.0);
                    }
                }
                None => {}
            }
        }
        if self.clock.play.map(|p| p.pose(now).1).unwrap_or(false) {
            if self.clock.play.map(|p| p.out).unwrap_or(false) {
                self.clock.on = false;
            }
            self.clock.play = None;
            self.dirty = true;
        }
        let t = clock::now();
        if self.clock.on && (self.sec != t.s || self.clock.layer.is_none()) {
            let slow = self.sec < 60 && !s.on("showSeconds") && !s.on("blinkColon") && !s.on("cdOn") && s.t("clockStyle") != "analog" && t.s != 0 && self.clock.layer.is_some();
            self.sec = t.s;
            if !slow {
                self.build_clock(f, &t);
            }
        }
        if self.verse.on && self.verse.layer.as_mut().map(step_read).unwrap_or(false) {
            self.dirty = true;
        }
        let black = !self.vis() && !self.verse.on && s.t("idleMode") == "black" && self.demo.is_none();
        if black != self.black {
            self.black = black; // ecranul negru acoperă tot, deci și ieșirea din el redesenează tot
            self.all = true;
        }
        let ticker = s.on("tickOn") && !s.t("tickText").is_empty() && !black;
        let moving = self.back.as_ref().map(|b| b.moves()).unwrap_or(false) && !self.eco && !black;
        let playing = self.verse.play.is_some() || self.clock.play.is_some();
        if !self.dirty && !playing && !self.all && !moving && self.fade.is_none() && !(ticker && !self.eco) {
            return Drawn { dirty: Vec::new(), next: self.pause(ticker, moving, &t) };
        }
        self.dirty = false;
        let whole = [0, 0, self.w as i32, self.h as i32];
        let stepped = moving && (self.all || now - self.step_at >= Duration::from_millis(31));
        if stepped {
            self.step_at = now;
            if let Some(b) = &mut self.back {
                b.step();
            }
        }
        let full = self.all || stepped || self.fade.is_some();
        // ce acoperă straturile acum
        let mut boxes: Vec<[i32; 4]> = Vec::new();
        let mut jobs: Vec<(bool, Pose)> = Vec::new();
        for (v, slot) in [(false, &self.clock), (true, &self.verse)] {
            if let (true, Some(l)) = (slot.on, &slot.layer) {
                let p = slot.play.map(|p| p.pose(now).0).unwrap_or(P0);
                boxes.push(if slot.play.is_some() { spread(l, &self.matrix(l, &p), p.blur, self.w, self.h) } else { l.bounds() });
                jobs.push((v, p));
            }
        }
        let bar_h = (0.06 * self.h as f32).ceil() as i32;
        if ticker {
            boxes.push([0, self.h as i32 - bar_h, self.w as i32, self.h as i32]);
        }
        let mut dirty: Vec<[i32; 4]> = if full { vec![whole] } else { self.old.iter().chain(&boxes).copied().collect() };
        dirty.iter_mut().for_each(|d| *d = [d[0].max(0), d[1].max(0), d[2].min(whole[2]), d[3].min(whole[3])]);
        dirty.retain(|d| d[0] < d[2] && d[1] < d[3]);
        // dreptunghiurile care se ating se unesc, ca nimic să nu se deseneze de două ori peste el însuși
        let mut i = 0;
        while i < dirty.len() {
            match (i + 1..dirty.len()).find(|&j| { let (a, b) = (dirty[i], dirty[j]); a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] }) {
                Some(j) => { let b = dirty.remove(j); let a = &mut dirty[i]; *a = [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]; i = 0 }
                None => i += 1,
            }
        }
        self.old = boxes;
        if self.all && self.logo.is_none() || self.logo.as_ref().map(|l| l.0 != s.t("logoFile") || l.1 != (s.n("logoSize") * 10.0) as u32).unwrap_or(false) {
            self.load_logo(&s);
        }
        // fundalul
        if black {
            fr.px.fill(0xff000000);
        } else if let Some(b) = &mut self.back {
            let mut mixk = None;
            if let Some((_, t0, ms)) = &self.fade {
                let k = (now - *t0).as_secs_f32() * 1000.0 / ms;
                mixk = Some(k.clamp(0.0, 1.0));
            }
            let w = self.w;
            if let (Some(k), Some((old, ..))) = (mixk, &self.fade) {
                let a = (k * k * (3.0 - 2.0 * k) * 255.0) as u32;
                let (new, old) = (&b.base, old);
                super::back::bands(&mut fr.px, w, |y, row| row.iter_mut().zip(&new[y * w..]).zip(&old[y * w..]).for_each(|((d, n), o)| *d = over(*o, *n, a)));
                if k >= 1.0 {
                    self.fade = None;
                }
            } else if full && self.w * self.h > 200_000 {
                let new = &b.base;
                super::back::bands(&mut fr.px, w, |y, row| row.copy_from_slice(&new[y * w..(y + 1) * w]));
            } else {
                for d in &dirty {
                    for y in d[1] as usize..d[3] as usize {
                        let (p, q) = (y * w + d[0] as usize, y * w + d[2] as usize);
                        fr.px[p..q].copy_from_slice(&b.base[p..q]);
                    }
                }
            }
            b.parts(fr, if self.eco || !stepped { 0.0 } else { dt }, &dirty);
        } else {
            fr.px.fill(0xff000000);
        }
        // straturile
        for (v, p) in jobs {
            let m = { let l = if v { &self.verse } else { &self.clock }.layer.as_ref().unwrap(); self.matrix(l, &p) };
            let still = (if v { &self.verse } else { &self.clock }).play.is_none();
            let slot = if v { &mut self.verse } else { &mut self.clock };
            draw_layer(fr, slot.layer.as_mut().unwrap(), &p, &m, still, &dirty);
        }
        if !black {
            self.draw_logo(fr, &s, ticker, &dirty);
        }
        if ticker {
            self.draw_ticker(fr, f, &s, bar_h);
        }
        self.all = false;
        Drawn { dirty, next: self.pause(ticker, moving, &t) }
    }
    fn pause(&self, ticker: bool, moving: bool, t: &Local) -> Option<Duration> {
        if self.verse.play.is_some() || self.clock.play.is_some() || self.fade.is_some() || self.dirty || self.all || (ticker && !self.eco) {
            return Some(Duration::ZERO);
        }
        let mut d: Option<u64> = None;
        let mut min = |v: u64| d = Some(d.map(|d| d.min(v)).unwrap_or(v));
        if moving || self.load.busy > 0 || self.demo_play.is_some() || self.verse.layer.as_ref().map(|l| self.verse.on && l.read.is_some()).unwrap_or(false) || self.back.as_ref().map(|b| b.moves() && self.eco && b.base.first() == Some(&0xff000000)).unwrap_or(false) {
            min(33);
        }
        if self.clock.on {
            min(1000 - t.ms.min(999) as u64 + 5);
        }
        d.map(Duration::from_millis)
    }
    fn matrix(&self, l: &Layer, p: &Pose) -> M3 {
        let k = self.w as f32 / 1600.0;
        let (cx, cy) = (l.pivot.x + l.pivot.w / 2.0, if p.top { l.pivot.y } else { l.pivot.y + l.pivot.h / 2.0 });
        let tr = |x: f32, y: f32| [1.0, 0.0, x, 0.0, 1.0, y, 0.0, 0.0, 1.0];
        let mut m = tr(cx + p.x * k + p.vw * self.w as f32, cy + p.y * k + p.vh * self.h as f32);
        let d = p.persp * k;
        if p.rx != 0.0 {
            let (s, c) = p.rx.to_radians().sin_cos();
            m = mul(&m, &[1.0, 0.0, 0.0, 0.0, c, 0.0, 0.0, -s / d, 1.0]);
        }
        if p.ry != 0.0 {
            let (s, c) = p.ry.to_radians().sin_cos();
            m = mul(&m, &[c, 0.0, 0.0, 0.0, 1.0, 0.0, s / d, 0.0, 1.0]);
        }
        if p.rot != 0.0 {
            let (s, c) = p.rot.to_radians().sin_cos();
            m = mul(&m, &[c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0]);
        }
        if p.s != 1.0 {
            m = mul(&m, &[p.s, 0.0, 0.0, 0.0, p.s, 0.0, 0.0, 0.0, 1.0]);
        }
        mul(&m, &tr(-cx, -cy))
    }
    fn load_logo(&mut self, s: &Set) {
        let n = s.t("logoFile");
        self.logo = None;
        if s.on("logoOn") && !n.is_empty() {
            let im = super::img::open(&self.load.media.join(n)).unwrap_or_default();
            if im.w > 0 {
                let h = s.n("logoSize") / 100.0 * self.h as f32;
                let w = (h * im.w as f32 / im.h as f32).min(self.w as f32 * 0.4);
                let im = im.scaled(w as usize, (w * im.h as f32 / im.w as f32) as usize);
                self.logo = Some((n.into(), (s.n("logoSize") * 10.0) as u32, im));
            }
        }
    }
    fn draw_logo(&mut self, fr: &mut Frame, s: &Set, ticker: bool, dirty: &[[i32; 4]]) {
        self.logo_box = [0; 4];
        if !s.on("logoOn") {
            return;
        }
        if let Some((_, _, im)) = &self.logo {
            let (w, h) = (self.w as f32, self.h as f32);
            let p = s.t("logoPos");
            let (x, y) = if p == "free" {
                (s.n("logoX") * w / 100.0, s.n("logoY") * h / 100.0)
            } else {
                (if p.ends_with('l') { 0.03 * w } else { w - 0.03 * w - im.w as f32 }, if p.starts_with('t') { 0.03 * h } else { h - im.h as f32 - if ticker { 0.09 } else { 0.03 } * h })
            };
            self.logo_box = [x as i32, y as i32, x as i32 + im.w as i32, y as i32 + im.h as i32];
            let mut c = fr.canvas();
            for d in dirty {
                c.clip = *d;
                c.image(im, x as i32, y as i32, 1.0);
            }
        }
    }
    fn draw_ticker(&mut self, fr: &mut Frame, f: &mut Fonts, s: &Set, bar_h: i32) {
        let (w, h) = (self.w as f32, self.h as f32);
        let y = self.h as i32 - bar_h;
        fr.canvas().fill(&rect(0.0, y as f32, w, bar_h as f32), 0x8c000000);
        if self.tick.is_none() {
            let z = 0.034 * h;
            let st = f.style(None, "system-ui", 500, false);
            let (g, tw) = f.shape(s.t("tickText"), &st, z, 0.0);
            let mut im = Image::new(tw as usize + 4, bar_h as usize);
            for p in &g {
                let (m, mx, my) = f.faces[p.face].outline(p.g).map(|x, y| (x * z + p.x.fract(), y * z)).fill();
                put(&mut im, &m, p.x as i32 + mx, (bar_h as f32 / 2.0 + z * 0.36) as i32 + my, 0xffffffff);
            }
            self.tick = Some((s.t("tickText").into(), im, Instant::now()));
        }
        if let Some((_, im, t0)) = &self.tick {
            let run = w + im.w as f32;
            let x = if self.eco { 0.02 * w } else { w - (t0.elapsed().as_secs_f32() * s.n("tickSpeed") * 40.0 * w / 1600.0).rem_euclid(run) };
            let m = [1.0, 0.0, x, 0.0, 1.0, y as f32, 0.0, 0.0, 1.0];
            warp(fr, im, &vec![(0, im.w as i32); im.h], rect(0.0, 0.0, im.w as f32, im.h as f32), &m, 1.0, [0, y, self.w as i32, self.h as i32]);
        }
    }
}
/// Citirea împreună: cuvintele se aprind pe rând. Întoarce `true` dacă imaginea s-a schimbat.
fn step_read(l: &mut Layer) -> bool {
    let r = match &mut l.read {
        Some(r) => r,
        None => return false,
    };
    let t = crate::util::now_ms().saturating_sub(r.t0) as f32;
    let total = r.ends.last().copied().unwrap_or(0.0);
    let n = if t > total + 1200.0 { i32::MAX } else { r.ends.iter().position(|e| t < *e).map(|i| i as i32).unwrap_or(r.ends.len() as i32) };
    if n == r.now {
        return false;
    }
    r.now = n;
    let hl = r.hl;
    l.im = r.raw.compose(|w| if w < 0 || n == i32::MAX { (1.0, None) } else if w == n { (1.0, Some(hl)) } else if w < n { (1.0, None) } else { (0.38, None) });
    l.half = None;
    l.spans.clear();
    if n == i32::MAX {
        l.read = None;
    }
    true
}
fn spread(l: &Layer, m: &M3, blur: f32, w: usize, h: usize) -> [i32; 4] {
    let b = l.bounds();
    let g = blur * w as f32 / 1600.0 * 2.0;
    let ps = [(b[0], b[1]), (b[2], b[1]), (b[0], b[3]), (b[2], b[3])].map(|(x, y)| apply(m, x as f32, y as f32));
    let r = ps.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)));
    let c = |v: f32, m: usize| v.clamp(-1.0, m as f32 + 1.0) as i32;
    [c(r.0 - g - 1.0, w), c(r.1 - g - 1.0, h), c(r.2 + g + 2.0, w), c(r.3 + g + 2.0, h)]
}
fn draw_layer(fr: &mut Frame, l: &mut Layer, p: &Pose, m: &M3, still: bool, dirty: &[[i32; 4]]) {
    let (w, h) = (fr.w as i32, fr.h as i32);
    let mut clip = [0, 0, w, h];
    if p.cx > 0.0 || p.cy > 0.0 {
        let v = l.pivot;
        clip = [(v.x + v.w * p.cx) as i32, (v.y + v.h * p.cy) as i32, (v.right() - v.w * p.cx) as i32, (v.bottom() - v.h * p.cy) as i32];
    }
    if let Some((r, rad, blur, c)) = l.glass {
        let (a, b) = (apply(m, r.x, r.y), apply(m, r.right(), r.bottom()));
        let q = if p.rx != 0.0 || p.ry != 0.0 || p.rot != 0.0 { r } else { rect(a.0, a.1, b.0 - a.0, b.1 - a.1) };
        glass(fr, &q, rad, blur, c, p.o, clip);
    }
    let at = rect(l.x as f32, l.y as f32, l.im.w as f32, l.im.h as f32);
    if still {
        let mut c = fr.canvas();
        for d in dirty {
            c.clip = *d;
            c.image(&l.im, l.x, l.y, 1.0);
        }
        return;
    }
    if l.spans.is_empty() {
        l.spans = spans(&l.im);
    }
    if p.blur > 0.4 {
        let k = fr.w as f32 / 1600.0;
        let (half, quarter) = l.half.get_or_insert_with(|| { let h = halved(&l.im); let q = halved(&h); (h, q) });
        let sig = p.blur * k;
        let (mut b, z) = if sig > 5.0 { (quarter.clone(), 4.0) } else { (half.clone(), 2.0) };
        b.blur(sig / z);
        let t = (p.blur / 2.5).min(1.0);
        warp(fr, &l.im, &l.spans, at, m, p.o * (1.0 - t), clip);
        let q = rect(at.x, at.y, b.w as f32 * z, b.h as f32 * z);
        warp(fr, &b, &vec![(0, b.w as i32); b.h], q, m, p.o * t, clip);
    } else if p.s == 1.0 && p.rot == 0.0 && p.rx == 0.0 && p.ry == 0.0 && p.x == 0.0 && p.y == 0.0 && p.vw == 0.0 && p.vh == 0.0 {
        let mut c = fr.canvas();
        c.clip = [clip[0].max(0), clip[1].max(0), clip[2].min(w), clip[3].min(h)];
        c.image(&l.im, l.x, l.y, p.o);
    } else {
        warp(fr, &l.im, &l.spans, at, m, p.o, clip);
    }
}
/// Caseta din spatele textului, cu fundalul estompat sub ea.
fn glass(fr: &mut Frame, r: &Rect, rad: f32, blur: f32, c: Color, o: f32, clip: [i32; 4]) {
    if o < 0.01 {
        return;
    }
    let (x0, y0, x1, y1) = ((r.x.floor() as i32).max(0), (r.y.floor() as i32).max(0), (r.right().ceil() as i32).min(fr.w as i32), (r.bottom().ceil() as i32).min(fr.h as i32));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut im = Image::new(w, h);
    for y in 0..h {
        let s = (y0 as usize + y) * fr.w + x0 as usize;
        im.px[y * w..(y + 1) * w].copy_from_slice(&fr.px[s..s + w]);
    }
    if blur > 0.5 {
        let q = if blur > 6.0 { 4 } else { 2 };
        let mut lo = im.scaled((w / q).max(1), (h / q).max(1));
        lo.blur(blur / q as f32);
        im = lo.scaled(w, h);
    }
    let a = c >> 24;
    im.px.iter_mut().for_each(|p| *p = over(*p, c | 0xff000000, a));
    // colțurile rotunjite: imaginea se pune printr-o mască
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    for y in 0..h {
        let fy = (y0 + y as i32) as f32 + 0.5;
        if y0 + (y as i32) < clip[1] || y0 + y as i32 >= clip[3] {
            continue;
        }
        let dy = (r.y + rad - fy).max(fy - r.bottom() + rad).max(0.0);
        for x in 0..w {
            let px = x0 + x as i32;
            if px < clip[0] || px >= clip[2] {
                continue;
            }
            let fx = px as f32 + 0.5;
            let dx = (r.x + rad - fx).max(fx - r.right() + rad).max(0.0);
            let k = if dx > 0.0 && dy > 0.0 { (rad + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0) } else { 1.0 };
            let d = &mut fr.px[(y0 as usize + y) * fr.w + px as usize];
            *d = over(*d, im.px[y * w + x], (k * o * 255.0) as u32);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn state(set: &[(&str, Json)], extra: Json) -> Arc<Json> {
        let mut s = crate::defaults::defaults();
        set.iter().for_each(|(k, v)| s.set(k, v.clone()));
        let mut o = jobj! { "visible" => true, "label" => "Psalmii 23:1-2", "text" => "¹\u{a0}Domnul este Păstorul meu: nu voi duce lipsă de nimic. ²\u{a0}El mă paște în pășuni verzi și mă duce la ape de odihnă;", "kind" => "verse", "settings" => s };
        if let Json::Obj(l) = extra { l.into_iter().for_each(|(k, v)| o.set(&k, v)) }
        Arc::new(o)
    }
    fn shot(name: &str, l: &mut Live, f: &mut Fonts) -> Frame {
        let mut fr = Frame::default();
        l.all = true;
        l.draw(&mut fr, f);
        if let Ok(d) = std::env::var("SCRIPTORA_SHOTS") {
            std::fs::write(format!("{}/{}.png", d, name), super::super::img::write_png(fr.w, fr.h, &fr.px)).unwrap();
        }
        fr
    }
    fn j(s: &str) -> Json { crate::json::parse(s).unwrap() }
    fn live() -> Live { Live::new(960, 540, false, std::env::var("SCRIPTORA_MEDIA").unwrap_or("/".into()).into(), Box::new(|_| Json::Null)) }
    #[test]
    fn verse_fits_and_changes() {
        let (mut l, mut f) = (live(), Fonts::new());
        let t = Instant::now();
        l.update(state(&[("transition", j("\"none\""))], Json::obj()), &mut f);
        println!("verset {:?}", t.elapsed());
        let a = shot("verset", &mut l, &mut f);
        // rama rămâne fundal curat, iar mijlocul are text alb
        assert!(a.px[..960 * 20].iter().all(|p| p & 255 < 90));
        assert!(a.px.iter().filter(|p| **p == 0xffffffff).count() > 3000);
        // fără schimbări nu se desenează nimic
        let mut fr = Frame::default();
        l.draw(&mut fr, &mut f);
        assert!(l.draw(&mut fr, &mut f).dirty.is_empty());
        let mut cases: Vec<(&str, Vec<(&str, Json)>, Json)> = vec![
            ("marker", vec![], j(r#"{"hl":[0,1,2,8,9]}"#)),
            ("memorare", vec![("hlStyle", j("\"underline\""))], j(r#"{"mask":60,"hl":[1]}"#)),
            ("caseta", vec![("boxOn", j("true")), ("boxRad", j("3")), ("boxOp", j("0.5")), ("boxColor", j("\"#7a2330\"")), ("bgType", j("\"animated\"")), ("quotes", j("true")), ("stroke", j("0.06")), ("italic", j("true")), ("fontWeight", j("700"))], Json::obj()),
            ("traduceri", vec![("bgType", j("\"animated\"")), ("anim", j("\"bokeh\""))], j(r#"{"texts":[{"name":"Cornilescu","text":"Domnul este Păstorul meu: nu voi duce lipsă de nimic."},{"name":"KJV","text":"The LORD is my shepherd; I shall not want."}],"multi":"stack"}"#)),
            ("coloane", vec![("bgType", j("\"animated\"")), ("anim", j("\"shift\"")), ("labelPos", j("\"top\""))], j(r#"{"texts":[{"name":"Cornilescu","text":"Domnul este Păstorul meu: nu voi duce lipsă de nimic."},{"name":"KJV","text":"The LORD is my shepherd; I shall not want."}],"multi":"columns"}"#)),
            ("strofa", vec![("bgType", j("\"animated\"")), ("anim", j("\"stars\"")), ("tickOn", j("true")), ("tickText", j("\"Bine ați venit! Programul începe la ora 10:00\""))], j(r#"{"kind":"text","label":"Cât de mare ești","text":"O, Doamne mare, când privesc eu lumea\nCe ai creat-o prin al Tău cuvânt\nȘi văd ființele ce-mpodobesc natura\nCum le-ngrijești cu brațul Tău cel sfânt"}"#)),
            ("ceas", vec![("bgType", j("\"animated\"")), ("title", j("\"Bine ați venit\"")), ("cdOn", j("true")), ("cdTime", j("\"23:59\"")), ("feast", j("\"nou\"")), ("showSeconds", j("true"))], j(r#"{"visible":false}"#)),
            ("analog", vec![("clockStyle", j("\"analog\"")), ("showSeconds", j("true")), ("idleLogo", j("false")), ("autoContrast", j("true"))], j(r#"{"visible":false}"#)),
        ];
        if std::env::var("SCRIPTORA_MEDIA").is_ok() {
            cases.push(("poza", vec![("bgType", j("\"media\"")), ("media", j("\"foto.jpg\"")), ("autoContrast", j("true")), ("overlay", j("0"))], Json::obj()));
        }
        for (n, s, x) in cases {
            let mut l = live();
            let mut s = s;
            s.push(("transition", j("\"none\"")));
            l.update(state(&s, x), &mut f);
            std::thread::sleep(Duration::from_millis(5));
            let t = Instant::now();
            let a = shot(n, &mut l, &mut f);
            println!("{} {:?}", n, t.elapsed());
            assert!(a.px.iter().any(|p| *p != a.px[0]), "{}", n);
        }
    }
    #[test]
    fn transitions_end_on_new_text() {
        let mut f = Fonts::new();
        for k in ["fade", "slide-up", "zoom-in", "pop", "blur", "blur-zoom", "reveal-h", "cinema", "flip-x", "flip-y", "tilt", "rotate", "swing", "drop", "push-left", "shrink"] {
            let set = [("transition", Json::from(k)), ("fade", Json::Num(120.0))];
            let mut l = live();
            l.update(state(&set, Json::obj()), &mut f);
            let (mut fr, t0) = (Frame::default(), Instant::now());
            let (mut mid, mut seen) = (None, std::collections::HashSet::new());
            while l.draw(&mut fr, &mut f).next == Some(Duration::ZERO) && t0.elapsed() < Duration::from_secs(5) {
                seen.insert(fr.px.iter().fold(0u64, |h, p| (h ^ *p as u64).wrapping_mul(0x100_0000_01b3)));
                if mid.is_none() && t0.elapsed() > Duration::from_millis(30) {
                    mid = Some(fr.px.clone());
                    if let Ok(d) = std::env::var("SCRIPTORA_SHOTS") {
                        std::fs::write(format!("{}/tr-{}.png", d, k), super::super::img::write_png(fr.w, fr.h, &fr.px)).unwrap();
                    }
                }
            }
            assert!(seen.len() > 3, "{}: doar {} cadre diferite", k, seen.len());
            // la capăt, cadrul e identic cu unul desenat de la zero
            let a = shot("x", &mut l, &mut f);
            let bad = a.px.iter().zip(&fr.px).filter(|(a, b)| a != b).count();
            assert_eq!(bad, 0, "{}: au rămas urme după tranziție", k);
            // schimbarea textului, apoi ascunderea
            l.update(state(&set, j(r#"{"text":"Isus plângea.","label":"Ioan 11:35"}"#)), &mut f);
            while l.draw(&mut fr, &mut f).next == Some(Duration::ZERO) {}
            let b = shot("x", &mut l, &mut f);
            assert_eq!(b.px.iter().zip(&fr.px).filter(|(a, b)| a != b).count(), 0, "{}: urme după schimbare", k);
            assert!(a.px != b.px);
            l.update(state(&set, j(r#"{"visible":false}"#)), &mut f);
            while l.draw(&mut fr, &mut f).next == Some(Duration::ZERO) {}
            assert!(l.clock.on && !l.verse.on, "{}", k);
            // din ecran negru înapoi la verset: fundalul reapare peste tot
            let dark = [("transition", Json::from(k)), ("fade", Json::Num(60.0)), ("idleMode", Json::from("black"))];
            l.update(state(&dark, j(r#"{"visible":false}"#)), &mut f);
            while l.draw(&mut fr, &mut f).next == Some(Duration::ZERO) {}
            assert!(fr.px.iter().all(|p| *p == 0xff000000), "{}: ecranul nu e negru", k);
            l.update(state(&dark, Json::obj()), &mut f);
            while l.draw(&mut fr, &mut f).next == Some(Duration::ZERO) {}
            assert_eq!(shot("x", &mut l, &mut f).px.iter().zip(&fr.px).filter(|(a, b)| a != b).count(), 0, "{}: urme după ecranul negru", k);
        }
    }
    /// cargo test --release speed -- --ignored --nocapture
    #[test]
    #[ignore]
    fn speed() {
        let mut f = Fonts::new();
        for (n, set) in [("fade", vec![("transition", j("\"fade\""))]), ("flip-x", vec![("transition", j("\"flip-x\""))]), ("blur", vec![("transition", j("\"blur\""))]), ("aurora + zoom", vec![("bgType", j("\"animated\"")), ("transition", j("\"zoom-in\""))]), ("gradient viu", vec![("bgType", j("\"animated\"")), ("anim", j("\"shift\"")), ("transition", j("\"fade\""))]), ("stele", vec![("bgType", j("\"animated\"")), ("anim", j("\"stars\"")), ("transition", j("\"fade\""))])] {
            let mut l = Live::new(1920, 1080, false, "/".into(), Box::new(|_| Json::Null));
            let mut fr = Frame::default();
            l.update(state(&set, Json::obj()), &mut f);
            l.draw(&mut fr, &mut f);
            let (t0, mut n_, mut worst, mut sum) = (Instant::now(), 0, Duration::ZERO, Duration::ZERO);
            while t0.elapsed() < Duration::from_millis(480) {
                let t = Instant::now();
                if !l.draw(&mut fr, &mut f).dirty.is_empty() {
                    sum += t.elapsed();
                    worst = worst.max(t.elapsed());
                    n_ += 1;
                }
            }
            println!("{:14} {} cadre, {:5.1} ms pe cadru, cel mai greu {:.1} ms", n, n_, sum.as_secs_f32() * 1000.0 / n_ as f32, worst.as_secs_f32() * 1000.0);
        }
    }
}
