//! Animația de pornire: scântei care se rotesc și formează porumbelul, literele numelui, apoi panoul se deschide
//! ca un cerc de lumină, iar porumbelul zboară la locul lui din antet. Orice tastă sau clic o scurtează.
use super::font::{Fonts, Glyph};
use super::gfx::*;
use super::theme;
use super::ui::{Pal, Ui};
use std::sync::Arc;
use std::time::Instant;

const SOLID: f32 = 0.86; // porumbelul devine plin
const NAME: f32 = 0.92; // prima literă
const SUB: f32 = 1.34; // numele Bibliei
const OPEN: f32 = 1.85; // se deschide panoul
const FLY: f32 = 0.68; // cât durează deschiderea
const GOLDEN: f32 = 2.399_963;

/// Forma porumbelului, la mai multe mărimi, ca să fie netedă și mare, și mică.
struct Shape {
    w: usize,
    h: usize,
    a: Vec<u8>,
}
struct Spark {
    x: f32, // ținta, față de mijlocul porumbelului, în înălțimi de porumbel
    y: f32,
    turn: f32,
    far: f32,
    at: f32,
    size: f32,
    gold: bool,
}
type Line = (Vec<(Arc<Glyph>, f32)>, f32);

pub struct Splash {
    t0: Instant,
    go: Option<f32>,
    calm: bool,
    size: (usize, usize),
    k: f32,
    c: Pal,
    dove: Vec<Shape>,
    sparks: Vec<Spark>,
    name: Line,
    sub: Line,
    bg: Vec<u32>,
    mid: (f32, f32),
    tall: f32,
    reach: usize,
    ang: Vec<u16>,
    fall: Vec<u8>,
    dist: Vec<u16>,
    rays: [Vec<u16>; 2],
}
fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Pornește lin, se termină lin, cu mijlocul mai repede.
fn swing(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 }
}
impl Splash {
    /// `calm`: animații discrete, deci fără raze și mai scurt.
    pub fn new(ui: &mut Ui, sub: &str, calm: bool) -> Splash {
        let k = ui.scale;
        // porumbelul e alb, deci și pe temele luminoase pornirea are fundal închis
        let c = if ui.p.light { theme::THEMES[0].pal() } else { ui.p };
        let mut dove = Vec::new();
        if let Ok(im) = super::img::decode(include_bytes!("../../assets/dove.png")) {
            let mut im = im;
            while im.h >= 24 {
                dove.push(Shape { w: im.w, h: im.h, a: im.px.iter().map(|p| (p >> 24) as u8).collect() });
                im = im.scaled(im.w / 2, im.h / 2);
            }
        }
        // ținte răspândite egal pe suprafața porumbelului
        let mut seed = 0x9E37_79B9u32;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f32 / 16_777_216.0
        };
        let mut sparks = Vec::new();
        if let Some(s) = dove.get(1).or(dove.first()) {
            let n = if calm { 700 } else { 1700 };
            for i in 0..n * 12 {
                if sparks.len() == n {
                    break;
                }
                let (x, y) = (rnd(), rnd());
                if s.a[(y * s.h as f32) as usize * s.w + (x * s.w as f32) as usize] > 140 {
                    sparks.push(Spark { x: (x - 0.5) * s.w as f32 / s.h as f32, y: y - 0.5, turn: i as f32 * GOLDEN, far: 1.2 + rnd() * 2.4, at: rnd() * 0.34 + x * 0.12, size: 0.7 + rnd() * rnd() * 1.6, gold: rnd() < 0.22 });
                }
            }
        }
        let mut line = |s: &str, w: u32, px: f32, sp: f32| -> Line {
            let (v, l) = ui.fonts.shape(s, &Fonts::inter(w), px * k, sp);
            (v.iter().map(|p| (ui.fonts.mask(p.face, p.g, px * k, p.x - p.x.floor()), p.x.floor())).collect(), l)
        };
        let (name, sub) = (line("Scriptora", 600, 40.0, 0.03), line(sub, 400, 14.0, 0.01));
        // razele: două coroane cu număr diferit de raze, care se rotesc în sensuri opuse
        let crown = |a: f32, b: f32, p: i32| -> Vec<u16> { (0..1024).map(|i| { let t = i as f32 / 1024.0 * std::f32::consts::TAU; ((0.5 + 0.3 * (t * a).sin() + 0.2 * (t * b + 1.7).sin()).max(0.0).powi(p) * 256.0) as u16 }).collect() };
        Splash { t0: Instant::now(), go: None, calm, size: (0, 0), k, c, dove, sparks, name, sub, bg: Vec::new(), mid: (0.0, 0.0), tall: 0.0, reach: 0, ang: Vec::new(), fall: Vec::new(), dist: Vec::new(), rays: [crown(7.0, 12.0, 3), crown(5.0, 9.0, 3)] }
    }
    pub fn start(&mut self) {
        self.t0 = Instant::now();
    }
    fn t(&self) -> f32 {
        self.t0.elapsed().as_secs_f32() * if self.calm { 1.6 } else { 1.0 }
    }
    /// Omul a apăsat ceva: panoul se deschide acum.
    pub fn hurry(&mut self) {
        if self.t() < self.go.unwrap_or(OPEN) {
            self.go = Some(self.t());
        }
    }
    /// De acum încolo se vede și panoul, deci trebuie desenat.
    pub fn opening(&self) -> bool {
        self.t() >= self.go.unwrap_or(OPEN)
    }
    fn fit(&mut self, w: usize, h: usize) {
        self.size = (w, h);
        let k = self.k;
        self.tall = (w.min(h) as f32 * 0.27).clamp(90.0 * k, 210.0 * k);
        self.mid = (w as f32 / 2.0, h as f32 * 0.5 - self.tall * 0.28);
        let (cx, cy) = self.mid;
        // fundalul: mai luminos în mijloc, cu puțin zgomot ca treptele de culoare să nu se vadă
        let (a, b) = (chan(mix(self.c.bg, self.c.h1, 0.42)), chan(mix(self.c.bg, 0xff000000, 0.25)));
        let far = (w as f32).hypot(h as f32) * 0.52;
        self.bg = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let t = smooth((x as f32 - cx).hypot(y as f32 - cy) / far).sqrt();
                let n = ((x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) >> 24;
                let q = |i: usize| (a[i] + (b[i] - a[i]) * t + n as f32 / 256.0) as u8;
                self.bg.push(rgb(q(0), q(1), q(2)));
            }
        }
        // hărțile din jurul porumbelului: unghi, depărtare, stingere
        self.reach = (self.tall * 1.9) as usize;
        let (r, n) = (self.reach as f32, self.reach * 2);
        (self.ang, self.fall, self.dist) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n), Vec::with_capacity(n * n));
        for y in 0..n {
            for x in 0..n {
                let (dx, dy) = (x as f32 - r + 0.5, y as f32 - r + 0.5);
                let d = dx.hypot(dy);
                self.ang.push(((dy.atan2(dx) / std::f32::consts::TAU + 0.5) * 1024.0) as u16 & 1023);
                self.fall.push(((1.0 - d / r).max(0.0).powi(2) * 255.0) as u8);
                self.dist.push(d as u16);
            }
        }
    }
    /// Desenează momentul de acum. `panel`: cadrul panoului, odată ce începe să se vadă. `true`: animația s-a încheiat.
    pub fn frame(&mut self, f: &mut Frame, panel: Option<&Frame>) -> bool {
        let t = self.t();
        self.paint(f, panel, t)
    }
    fn paint(&mut self, f: &mut Frame, panel: Option<&Frame>, t: f32) -> bool {
        if (f.w, f.h) != self.size {
            self.fit(f.w, f.h);
        }
        let (w, h, k) = (f.w, f.h, self.k);
        let go = self.go.unwrap_or(OPEN);
        let u = ((t - go) / FLY).clamp(0.0, 1.0);
        let panel = panel.filter(|p| (p.w, p.h) == (w, h) && t >= go);
        let (cx, cy) = self.mid;
        // cercul prin care se vede panoul; marginea lui e moale și luminoasă
        let soft = 110.0 * k;
        let last = cx.max(w as f32 - cx).hypot(cy.max(h as f32 - cy)) + soft;
        let iris = if panel.is_some() { swing(u) * last } else { -1.0 };
        let shine = smooth(t / 0.9) * if self.calm { 0.0 } else { 1.0 };
        let burst = if t > SOLID { (-(t - SOLID) * 3.2).exp() } else { smooth((t - SOLID + 0.3) / 0.3) };
        let dim = 1.0 - smooth(u * 2.0);
        let (base, beam) = ((0.10 + 0.22 * burst) * smooth(t / 0.5) * dim, (0.36 + 0.34 * burst) * shine * dim);
        let (base, beam) = ((base * 65536.0) as u32, (beam * 256.0) as u32);
        let ring = if t > SOLID { ease_out((t - SOLID) / 0.9) * self.reach as f32 } else { -99.0 };
        let (ringw, ringa) = (14.0 * k, (1.0 - smooth((t - SOLID) / 0.85)) * 120.0 * dim);
        let turn = [(t * 34.0) as usize, 4096 - (t * 21.0) as usize % 1024];
        let (n, r) = (self.reach * 2, self.reach as i32);
        let (left, top) = (cx as i32 - r, cy as i32 - r);
        let (ac, gold) = (mix(self.c.ac, 0xffffffff, 0.25), self.c.gd);
        let me = &*self;
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8);
        let row = |y: usize, px: &mut [u32]| {
            px.copy_from_slice(&me.bg[y * w..(y + 1) * w]);
            let my = y as i32 - top;
            if my >= 0 && (my as usize) < n && (beam > 0 || base > 0) {
                let (x0, x1) = (left.max(0), (left + n as i32).min(w as i32));
                let o = my as usize * n + (x0 - left) as usize;
                let len = (x1 - x0).max(0) as usize;
                let maps = me.fall[o..o + len].iter().zip(&me.ang[o..o + len]).zip(&me.dist[o..o + len]);
                for (d, ((&fall, &a), &dist)) in px[x0 as usize..x1 as usize].iter_mut().zip(maps) {
                    if fall == 0 {
                        continue;
                    }
                    let ray = me.rays[0][(a as usize + turn[0]) & 1023] as u32 * me.rays[1][(a as usize + turn[1]) & 1023] as u32 >> 8;
                    let v = fall as u32 * (base + ray * beam) >> 16;
                    if v > 0 {
                        *d = over(*d, ac, v.min(255));
                    }
                    let e = (dist as f32 - ring).abs();
                    if e < ringw && ringa > 1.0 {
                        let q = 1.0 - e / ringw;
                        *d = over(*d, gold, (q * q * ringa) as u32);
                    }
                }
            }
            if let (Some(p), true) = (panel, iris > 0.0) {
                let dy = y as f32 + 0.5 - cy;
                let span = |rad: f32| if rad <= dy.abs() { None } else { let q = (rad * rad - dy * dy).sqrt(); Some((((cx - q).max(0.0)) as usize, ((cx + q).min(w as f32)) as usize)) };
                if let Some((a, b)) = span(iris) {
                    let src = &p.px[y * w..(y + 1) * w];
                    let (c, d) = span(iris - soft).unwrap_or((b, b));
                    if c < d {
                        px[c..d].copy_from_slice(&src[c..d]);
                    }
                    for x in (a..c.min(b)).chain(d.max(a)..b) {
                        let q = ((iris - (x as f32 + 0.5 - cx).hypot(dy)) / soft).clamp(0.0, 1.0);
                        let edge = (1.0 - (2.0 * q - 0.7).abs() * 1.6).max(0.0) * 90.0 * (1.0 - u);
                        px[x] = over(over(px[x], src[x], (smooth(q * 1.3) * 255.0) as u32), ac, edge as u32);
                    }
                }
            }
        };
        std::thread::scope(|s| {
            let rows = h.div_ceil(threads).max(1);
            for (i, px) in f.px.chunks_mut((rows * w).max(1)).enumerate() {
                let mut run = { let row = &row; move || px.chunks_mut(w.max(1)).enumerate().for_each(|(j, p)| row(i * rows + j, p)) };
                if (i + 1) * rows >= h { run() } else { s.spawn(run); }
            }
        });
        let mut c = f.canvas();
        // scânteile: vin în spirală, lasă o urmă, apoi se topesc în porumbel
        let gone = 1.0 - smooth((t - SOLID - 0.05) / 0.4);
        if gone > 0.0 && dim > 0.0 {
            for s in &self.sparks {
                for (back, op) in [(0.045, 0.22), (0.022, 0.45), (0.0, 1.0)] {
                    let p = ((t - back - s.at) / 0.62).clamp(0.0, 1.0);
                    if p <= 0.0 {
                        continue;
                    }
                    let q = 1.0 - ease_out(p);
                    let a = s.turn + q * q * 3.4;
                    let (x, y) = (cx + (s.x + a.cos() * s.far * q) * self.tall, cy + (s.y + a.sin() * s.far * q * 0.8) * self.tall);
                    let light = smooth(p * 4.0) * op * gone * dim * (0.75 + 0.25 * (t * 23.0 + s.turn).sin());
                    dot(&mut c, x, y, s.size * k * (1.0 + q * 0.8), if s.gold { gold } else { mix(ac, 0xffffffff, 0.35 + 0.65 * p) }, light);
                }
            }
        }
        // porumbelul: se umple de la coadă spre cap, apoi zboară spre antet dând din aripi
        let fill = if self.go.is_some() { ((t - go) / 0.12).max((t - SOLID) / 0.34) } else { (t - SOLID) / 0.34 };
        if fill > 0.0 {
            let end = (30.0 * k).floor();
            let ratio = self.dove.first().map(|d| d.w as f32 / d.h as f32).unwrap_or(1.0);
            let home = (16.0 * k + end * ratio / 2.0, 12.0 * k + end / 2.0);
            let v = u / 0.94;
            let (gx, gy) = (swing(v), swing(v.powf(0.8)));
            let tall = self.tall + (end - self.tall) * smooth(v);
            let hover = (t * 2.6).sin() * 3.0 * k * (1.0 - smooth(u * 3.0)) * smooth((t - SOLID) / 0.6);
            let pop = 1.0 + 0.10 * (1.0 - ease_out((t - SOLID) / 0.45)) * (1.0 - smooth(u * 4.0));
            // aripa: o bătaie amplă când se naște, apoi bătăi repezi în zbor, care se liniștesc la sosire
            let born = (t - SOLID).max(0.0);
            let flap = 1.0 - 0.34 * (born * 7.5).sin().max(0.0) * (-born * 2.2).exp() - 0.42 * (u * FLY * 30.0).sin().abs() * (1.0 - smooth((v - 0.72) / 0.28)) * smooth(u * 6.0);
            let (x, y) = (cx + (home.0 - cx) * gx, cy + hover + (home.1 - cy) * gy);
            self.bird(&mut c, x, y, tall * pop, flap, fill);
        }
        // numele: fiecare literă urcă și se luminează, iar spațiile se strâng
        let cap = |c: &mut Canvas, l: &Line, y: f32, from: f32, gap: f32, tint: Color, wide: f32| {
            let n = l.0.len().max(1) as f32;
            for (i, (g, x)) in l.0.iter().enumerate() {
                let e = ease_out((t - from - i as f32 * gap) / 0.5);
                let a = e * (1.0 - smooth(u * 4.0)) * if self.go.is_some() && t < from + 0.5 { 0.0 } else { 1.0 };
                if a > 0.0 {
                    let spread = (i as f32 - (n - 1.0) / 2.0) * wide * k * (1.0 - ease_out((t - from) / 0.95));
                    let px = cx - l.1 / 2.0 + x + spread;
                    c.mask(&g.mask, px.round() as i32 + g.x, (y + (1.0 - e) * 18.0 * k).round() as i32 + g.y, alpha(tint, a));
                }
            }
        };
        let foot = cy + self.tall * 0.5 + 66.0 * k;
        cap(&mut c, &self.name, foot, NAME, 0.038, self.c.tx, 7.0);
        cap(&mut c, &self.sub, foot + 40.0 * k, SUB, 0.006, self.c.mu, 1.2);
        // linia aurie dintre ele crește din mijloc
        let line = ease_out((t - NAME - 0.28) / 0.6) * (1.0 - smooth(u * 4.0)) * if self.go.is_some() { 0.0 } else { 1.0 };
        if line > 0.0 {
            let half = (58.0 * k * line).max(1.0);
            let y = foot + 16.0 * k;
            for x in (cx - half) as i32..(cx + half) as i32 {
                let q = 1.0 - ((x as f32 - cx) / half).abs();
                c.fill(&rect(x as f32, y, 1.0, (1.6 * k).max(1.0)), alpha(gold, q.powf(0.7) * line));
            }
        }
        u >= 1.0
    }
    /// Porumbelul, cu mijlocul în (cx, cy). `flap`: 1 = aripa întinsă, mai puțin = coborâtă; `fill`: 0..1, cât s-a umplut.
    fn bird(&self, c: &mut Canvas, cx: f32, cy: f32, tall: f32, flap: f32, fill: f32) {
        let s = match self.dove.iter().rev().find(|s| s.h as f32 >= tall).or(self.dove.first()) {
            Some(s) => s,
            None => return,
        };
        let z = s.h as f32 / tall;
        let wide = tall * s.w as f32 / s.h as f32;
        let (left, top) = (cx - wide / 2.0, cy - tall / 2.0);
        // umărul și marginea din dreapta a aripii, în fracțiuni din imagine: capul nu se mișcă
        let (sy, sx) = (0.505 * s.h as f32, 0.665 * s.w as f32);
        let get = |x: i32, y: i32| if x < 0 || y < 0 || x >= s.w as i32 || y >= s.h as i32 { 0.0 } else { s.a[y as usize * s.w + x as usize] as f32 };
        let (white, gold) = (0xffffffffu32, self.c.gd);
        if let Some((x0, y0, x1, y1)) = c.span(left.floor() as i32 - 1, (top - tall * 0.1).floor() as i32, (left + wide).ceil() as i32 + 1, (top + tall).ceil() as i32 + 1) {
            for y in y0..y1 {
                let row = c.row(y, x0, x1);
                for (d, x) in row.iter_mut().zip(x0..) {
                    let (mut u, mut v) = ((x as f32 + 0.5 - left) * z, (y as f32 + 0.5 - top) * z);
                    if v < sy && u < sx {
                        let up = (sy - v) / flap;
                        u += (up - (sy - v)) * 0.35;
                        v = sy - up;
                        if u >= sx {
                            continue;
                        }
                    }
                    let (fx, fy) = (u - 0.5, v - 0.5);
                    let (ix, iy) = (fx.floor(), fy.floor());
                    let (dx, dy, ix, iy) = (fx - ix, fy - iy, ix as i32, iy as i32);
                    let a = (get(ix, iy) * (1.0 - dx) + get(ix + 1, iy) * dx) * (1.0 - dy) + (get(ix, iy + 1) * (1.0 - dx) + get(ix + 1, iy + 1) * dx) * dy;
                    if a < 0.5 {
                        continue;
                    }
                    let (mut a, mut tint) = (a, white);
                    if fill < 1.4 {
                        // valul de umplere merge pe diagonală, cu o margine aurie
                        let q = fill * 1.25 - (u / s.w as f32 + 1.0 - v / s.h as f32) * 0.5;
                        a *= smooth(q / 0.22);
                        tint = mix(white, gold, (1.0 - ((q - 0.12) / 0.16).abs()).max(0.0) * 0.8);
                    }
                    *d = over(*d, tint, a as u32);
                }
            }
        }
    }
}
/// Un punct moale de lumină, cu poziție sub un pixel.
fn dot(c: &mut Canvas, x: f32, y: f32, r: f32, tint: Color, light: f32) {
    let q = r * 1.9;
    if light < 0.01 {
        return;
    }
    if let Some((x0, y0, x1, y1)) = c.span((x - q).floor() as i32, (y - q).floor() as i32, (x + q).ceil() as i32, (y + q).ceil() as i32) {
        for py in y0..y1 {
            let dy = (py as f32 + 0.5 - y) / q;
            let row = c.row(py, x0, x1);
            for (d, px) in row.iter_mut().zip(x0..) {
                let dx = (px as f32 + 0.5 - x) / q;
                let v = 1.0 - dx * dx - dy * dy;
                if v > 0.0 {
                    *d = over(*d, tint, (v * v * light * 255.0) as u32);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Momentele animației: fiecare cadru diferă, iar la sfârșit rămâne exact panoul (cu porumbelul la locul lui).
    #[test]
    fn plays() {
        let mut ui = Ui::new(1.0);
        ui.p = theme::THEMES[0].pal();
        let mut s = Splash::new(&mut ui, "Biblia de probă · 31.102 versete", false);
        let panel = Frame { w: 1280, h: 720, px: vec![0xff35_6040; 1280 * 720] };
        let mut f = Frame::new(1280, 720);
        let (mut seen, out) = (std::collections::HashSet::new(), std::env::var("SCRIPTORA_SHOTS").ok());
        let at = [0.12, 0.35, 0.6, 0.85, 1.0, 1.2, 1.6, 1.98, 2.14, 2.26, 2.4, 2.6];
        for t in at {
            let done = s.paint(&mut f, Some(&panel), t);
            assert_eq!(done, t > OPEN + FLY);
            seen.insert(f.px.iter().step_by(7).fold(0u64, |a, p| a.wrapping_mul(1_000_003) ^ *p as u64));
            if let Some(d) = &out {
                std::fs::write(format!("{}/splash-{:.2}.png", d, t), super::super::img::write_png(f.w, f.h, &f.px)).unwrap();
            }
        }
        assert_eq!(seen.len(), at.len());
        let other = (0..720 * 1280).filter(|i| f.px[*i] != panel.px[*i]).filter(|i| i % 1280 > 60 || i / 1280 > 60).count();
        assert_eq!(other, 0, "în afara colțului cu porumbelul trebuie să se vadă doar panoul");
        assert!(f.px[27 * 1280 + 34] != panel.px[0], "porumbelul a ajuns în antet");
    }
    #[test]
    #[ignore]
    fn speed() {
        let mut ui = Ui::new(1.0);
        let mut s = Splash::new(&mut ui, "Biblia", false);
        let (panel, mut f) = (Frame::new(1920, 1080), Frame::new(1920, 1080));
        s.paint(&mut f, None, 0.0);
        for t in [0.3, 0.6, 1.0, 1.6, 2.0, 2.2, 2.4] {
            let b = Instant::now();
            (0..20).for_each(|_| drop(s.paint(&mut f, Some(&panel), t)));
            println!("t={} {:.2} ms", t, b.elapsed().as_secs_f32() * 50.0);
        }
    }
}
