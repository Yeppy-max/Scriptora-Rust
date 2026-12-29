//! Fonturi fără biblioteci: TrueType (glyf) și OpenType (CFF), kerning din GPOS sau `kern`, fonturile din sistem, măști de litere ținute minte.
use super::gfx::{Mask, Path};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

struct Rd<'a>(&'a [u8]);
impl Rd<'_> {
    fn u8(&self, p: usize) -> usize {
        self.0.get(p).copied().unwrap_or(0) as usize
    }
    fn u16(&self, p: usize) -> usize {
        self.u8(p) << 8 | self.u8(p + 1)
    }
    fn i16(&self, p: usize) -> i32 {
        self.u16(p) as u16 as i16 as i32
    }
    fn u32(&self, p: usize) -> usize {
        self.u16(p) << 16 | self.u16(p + 2)
    }
}

struct Cff {
    chars: Vec<(usize, usize)>,
    gsubr: Vec<(usize, usize)>,
    subr: Vec<Vec<(usize, usize)>>, // câte o listă pentru fiecare dicționar privat
    fd: Vec<u8>,
}
enum Outline {
    Glyf { glyf: usize, loca: Vec<u32> },
    Cff(Cff),
}
enum Pair {
    One { cov: HashMap<u16, u16>, sets: Vec<HashMap<u16, i16>> },
    Class { cov: HashMap<u16, u16>, a: HashMap<u16, u16>, b: HashMap<u16, u16>, n2: usize, v: Vec<i16> },
    Old(HashMap<(u16, u16), i16>),
}
pub struct Face {
    data: Vec<u8>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub family: String,
    pub weight: u32,
    pub italic: bool,
    pub upem: f32,
    hmtx: usize,
    nh: usize,
    glyphs: usize,
    out: Outline,
    cmap: (usize, usize), // poziția subtabelei și formatul ei
    pairs: Vec<Pair>,
}

fn tables(d: &[u8], index: usize) -> Option<HashMap<[u8; 4], (usize, usize)>> {
    let r = Rd(d);
    let base = if d.get(..4)? == b"ttcf" { r.u32(12 + index * 4) } else { 0 };
    let sig = d.get(base..base + 4)?;
    if sig != [0, 1, 0, 0] && sig != b"OTTO" && sig != b"true" {
        return None;
    }
    let n = r.u16(base + 4);
    let mut t = HashMap::new();
    for i in 0..n {
        let p = base + 12 + i * 16;
        let tag: [u8; 4] = d.get(p..p + 4)?.try_into().ok()?;
        let (o, l) = (r.u32(p + 8), r.u32(p + 12));
        if o < d.len() {
            t.insert(tag, (o, l.min(d.len() - o)));
        }
    }
    Some(t)
}
/// WOFF (versiunea 1): aceleași tabele, comprimate cu zlib.
fn unwoff(d: &[u8]) -> Option<Vec<u8>> {
    if d.get(..4)? != b"wOFF" {
        return None;
    }
    let r = Rd(d);
    let n = r.u16(12);
    let mut out = d.get(4..8)?.to_vec();
    out.extend_from_slice(&(n as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    out.resize(12 + n * 16, 0);
    for i in 0..n {
        let p = 44 + i * 20;
        let (o, c, l) = (r.u32(p + 4), r.u32(p + 8), r.u32(p + 12));
        let raw = d.get(o..o + c)?;
        let t = if c < l { super::pack::zlib(raw, l).ok()? } else { raw.to_vec() };
        let at = out.len();
        let e = 12 + i * 16;
        out[e..e + 4].copy_from_slice(&d[p..p + 4]);
        out[e + 8..e + 12].copy_from_slice(&(at as u32).to_be_bytes());
        out[e + 12..e + 16].copy_from_slice(&(t.len() as u32).to_be_bytes());
        out.extend_from_slice(&t);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    Some(out)
}
/// Numele, grosimea și stilul, fără a citi tot fontul.
fn describe(d: &[u8], t: &HashMap<[u8; 4], (usize, usize)>) -> (String, u32, bool) {
    let r = Rd(d);
    let (mut fam, mut best) = (String::new(), 0);
    if let Some(&(o, _)) = t.get(b"name") {
        let (n, st) = (r.u16(o + 2), o + r.u16(o + 4));
        for i in 0..n {
            let p = o + 6 + i * 12;
            let (pl, lang, id, len, off) = (r.u16(p), r.u16(p + 4), r.u16(p + 6), r.u16(p + 8), r.u16(p + 10));
            let s = match d.get(st + off..st + off + len) {
                Some(s) => s,
                None => continue,
            };
            // familia „tipografică” (16) e mai bună decât cea veche (1); engleza e de preferat
            let score = match id { 16 => 4, 1 => 2, _ => 0 } + if pl == 3 && lang == 0x409 { 1 } else { 0 };
            if (id == 1 || id == 16) && score > best {
                let v = if pl == 1 { s.iter().map(|&b| b as char).collect() } else { String::from_utf16_lossy(&s.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()) };
                if !v.trim().is_empty() {
                    (fam, best) = (v.trim().to_string(), score);
                }
            }
        }
    }
    let (mut w, mut it) = (400, false);
    if let Some(&(o, l)) = t.get(b"OS/2") {
        if l >= 64 {
            w = (r.u16(o + 4) as u32).clamp(100, 900);
            it = r.u16(o + 62) & 1 != 0;
        }
    }
    (fam, w, it)
}

impl Face {
    pub fn parse(d: Vec<u8>, index: usize) -> Option<Face> {
        let d = unwoff(&d).unwrap_or(d);
        let t = tables(&d, index)?;
        let r = Rd(&d);
        let get = |k: &[u8; 4]| t.get(k).copied();
        let (head, hhea, maxp, hmtx) = (get(b"head")?.0, get(b"hhea")?.0, get(b"maxp")?.0, get(b"hmtx")?.0);
        let (family, weight, italic) = describe(&d, &t);
        let upem = (r.u16(head + 18) as f32).max(16.0);
        let glyphs = r.u16(maxp + 4);
        let nh = r.u16(hhea + 34).max(1);
        let out = if let (Some((glyf, _)), Some((loca, ll))) = (get(b"glyf"), get(b"loca")) {
            let long = r.u16(head + 50) != 0;
            let n = (glyphs + 1).min(if long { ll / 4 } else { ll / 2 });
            Outline::Glyf { glyf, loca: (0..n).map(|i| if long { r.u32(loca + i * 4) } else { r.u16(loca + i * 2) * 2 } as u32).collect() }
        } else {
            let (o, l) = get(b"CFF ")?;
            Outline::Cff(cff(&d, o, l)?)
        };
        let mut cmap = (0, 0);
        let mut best = 0;
        if let Some((o, _)) = get(b"cmap") {
            for i in 0..r.u16(o + 2) {
                let p = o + 4 + i * 8;
                let (pl, en, at) = (r.u16(p), r.u16(p + 2), o + r.u32(p + 4));
                let f = r.u16(at);
                let s = match (pl, en, f) { (3, 10, 12) | (0, 4..=6, 12) => 4, (3, 1, 4) | (0, _, 4) => 3, (3, 0, 4) => 2, (_, _, 12) => 1, _ => 0 };
                if s > best {
                    best = s;
                    cmap = (at, f);
                }
            }
        }
        if best == 0 {
            return None;
        }
        let mut pairs = Vec::new();
        if let Some((o, _)) = get(b"GPOS") {
            gpos(&r, o, &mut pairs);
        }
        if pairs.is_empty() {
            if let Some((o, _)) = get(b"kern") {
                if r.u16(o) == 0 && r.u16(o + 2) > 0 && r.u16(o + 8) >> 8 == 0 {
                    let n = r.u16(o + 10);
                    pairs.push(Pair::Old((0..n).map(|i| { let p = o + 18 + i * 6; ((r.u16(p) as u16, r.u16(p + 2) as u16), r.i16(p + 4) as i16) }).collect()));
                }
            }
        }
        Some(Face { family, weight, italic, upem, hmtx, nh, glyphs, out, cmap, pairs, data: d })
    }
    pub fn glyph(&self, c: char) -> u16 {
        let (r, (p, f)) = (Rd(&self.data), self.cmap);
        let c = c as usize;
        if f == 12 {
            let n = r.u32(p + 12);
            let (mut a, mut b) = (0, n);
            while a < b {
                let m = (a + b) / 2;
                let q = p + 16 + m * 12;
                if c < r.u32(q) {
                    b = m;
                } else if c > r.u32(q + 4) {
                    a = m + 1;
                } else {
                    return (r.u32(q + 8) + c - r.u32(q)) as u16;
                }
            }
            return 0;
        }
        if c > 0xffff {
            return 0;
        }
        let n = r.u16(p + 6) / 2;
        let (mut a, mut b) = (0, n);
        while a < b {
            let m = (a + b) / 2;
            if r.u16(p + 14 + m * 2) < c { a = m + 1 } else { b = m }
        }
        if a >= n {
            return 0;
        }
        let s = r.u16(p + 16 + n * 2 + a * 2);
        if c < s {
            return 0;
        }
        let (delta, rp) = (r.u16(p + 16 + n * 4 + a * 2), p + 16 + n * 6 + a * 2);
        let ro = r.u16(rp);
        if ro == 0 {
            return (c + delta) as u16;
        }
        match r.u16(rp + ro + (c - s) * 2) {
            0 => 0,
            g => (g + delta) as u16,
        }
    }
    pub fn advance(&self, g: u16) -> f32 {
        let r = Rd(&self.data);
        r.u16(self.hmtx + (g as usize).min(self.nh - 1) * 4) as f32 / self.upem
    }
    pub fn kern(&self, a: u16, b: u16) -> f32 {
        for p in &self.pairs {
            let v = match p {
                Pair::One { cov, sets } => cov.get(&a).and_then(|i| sets.get(*i as usize)).and_then(|s| s.get(&b)).copied(),
                Pair::Class { cov, a: ca, b: cb, n2, v } => cov.get(&a).map(|_| v.get(ca.get(&a).copied().unwrap_or(0) as usize * n2 + cb.get(&b).copied().unwrap_or(0) as usize).copied().unwrap_or(0)),
                Pair::Old(m) => m.get(&(a, b)).copied(),
            };
            if let Some(v) = v {
                return v as f32 / self.upem;
            }
        }
        0.0
    }
    /// Conturul literei, în em, cu y în jos.
    pub fn outline(&self, g: u16) -> Path {
        let mut p = Path::new();
        match &self.out {
            Outline::Glyf { glyf, loca } => self.glyf(&mut p, *glyf, loca, g as usize, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], 0),
            Outline::Cff(c) => {
                if let Some(&(s, e)) = c.chars.get(g as usize) {
                    let fd = c.fd.get(g as usize).copied().unwrap_or(0) as usize;
                    let none = Vec::new();
                    let mut m = Type2 { d: &self.data, g: &c.gsubr, l: c.subr.get(fd).unwrap_or(&none), p: &mut p, x: 0.0, y: 0.0, st: Vec::with_capacity(48), hints: 0, first: true, end: false };
                    m.run(s, e, 0);
                    p.close();
                }
            }
        }
        let k = 1.0 / self.upem;
        // curbele au fost aplatizate în unități de font, deci sunt destul de fine pentru orice mărime
        p.map(|x, y| (x * k, -y * k))
    }
    fn glyf(&self, p: &mut Path, glyf: usize, loca: &[u32], g: usize, m: [f32; 6], depth: u32) {
        if g + 1 >= loca.len() || g >= self.glyphs || depth > 6 || loca[g] == loca[g + 1] {
            return;
        }
        let r = Rd(&self.data);
        let o = glyf + loca[g] as usize;
        let n = r.i16(o);
        let tr = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        if n < 0 {
            let mut q = o + 10;
            loop {
                let (f, gi) = (r.u16(q), r.u16(q + 2));
                q += 4;
                let (dx, dy) = if f & 1 != 0 { q += 4; (r.i16(q - 4), r.i16(q - 2)) } else { q += 2; (r.u8(q - 2) as u8 as i8 as i32, r.u8(q - 1) as u8 as i8 as i32) };
                let f2 = |q: usize| r.i16(q) as f32 / 16384.0;
                let (mut a, mut b, mut c, mut d) = (1.0, 0.0, 0.0, 1.0);
                if f & 8 != 0 {
                    a = f2(q);
                    d = a;
                    q += 2;
                } else if f & 0x40 != 0 {
                    (a, d) = (f2(q), f2(q + 2));
                    q += 4;
                } else if f & 0x80 != 0 {
                    (a, b, c, d) = (f2(q), f2(q + 2), f2(q + 4), f2(q + 6));
                    q += 8;
                }
                let (dx, dy) = if f & 2 != 0 { (dx as f32, dy as f32) } else { (0.0, 0.0) };
                let (tx, ty) = tr(dx, dy);
                let k = [m[0] * a + m[2] * b, m[1] * a + m[3] * b, m[0] * c + m[2] * d, m[1] * c + m[3] * d, tx, ty];
                self.glyf(p, glyf, loca, gi, k, depth + 1);
                if f & 0x20 == 0 {
                    break;
                }
            }
            return;
        }
        let n = n as usize;
        let ends: Vec<usize> = (0..n).map(|i| r.u16(o + 10 + i * 2)).collect();
        let np = ends.last().map(|e| e + 1).unwrap_or(0);
        let mut q = o + 10 + n * 2;
        q += 2 + r.u16(q);
        let mut fl = Vec::with_capacity(np);
        while fl.len() < np && q < self.data.len() {
            let f = r.u8(q);
            q += 1;
            fl.push(f);
            if f & 8 != 0 {
                for _ in 0..r.u8(q) {
                    fl.push(f);
                }
                q += 1;
            }
        }
        if fl.len() < np {
            return;
        }
        let mut axis = |short: usize, same: usize| -> Vec<f32> {
            let mut v = 0i32;
            fl[..np].iter().map(|f| {
                if f & short != 0 {
                    let d = r.u8(q) as i32;
                    q += 1;
                    v += if f & same != 0 { d } else { -d };
                } else if f & same == 0 {
                    v += r.i16(q);
                    q += 2;
                }
                v as f32
            }).collect()
        };
        let xs = axis(2, 16);
        let ys = axis(4, 32);
        let mut s = 0;
        for e in ends {
            if e < s || e >= np {
                break;
            }
            let k = e - s + 1;
            let at = |i: usize| { let j = s + i % k; let (x, y) = tr(xs[j], ys[j]); (x, y, fl[j] & 1 != 0) };
            let mid = |a: (f32, f32, bool), b: (f32, f32, bool)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let f0 = at(0);
            let (st, from) = if f0.2 { ((f0.0, f0.1), 1) } else if at(k - 1).2 { let l = at(k - 1); ((l.0, l.1), 0) } else { (mid(f0, at(k - 1)), 0) };
            p.move_to(st.0, st.1);
            let mut i = from;
            while i < k + from {
                let a = at(i);
                if a.2 {
                    p.line_to(a.0, a.1);
                } else {
                    let b = at(i + 1);
                    let e = if i + 1 >= k + from { st } else if b.2 { i += 1; (b.0, b.1) } else { mid(a, b) };
                    p.quad_to(a.0, a.1, e.0, e.1);
                }
                i += 1;
            }
            p.close();
            s = e + 1;
        }
    }
}

fn index(r: &Rd, p: usize) -> (Vec<(usize, usize)>, usize) {
    let n = r.u16(p);
    if n == 0 {
        return (Vec::new(), p + 2);
    }
    let z = r.u8(p + 2);
    let off = |i: usize| (0..z).fold(0, |a, k| a << 8 | r.u8(p + 3 + i * z + k));
    let base = p + 3 + (n + 1) * z - 1;
    let len = r.0.len();
    ((0..n).map(|i| ((base + off(i)).min(len), (base + off(i + 1)).min(len))).collect(), base + off(n))
}
fn dict(r: &Rd, (mut p, e): (usize, usize)) -> HashMap<usize, Vec<f64>> {
    let (mut m, mut st) = (HashMap::new(), Vec::new());
    while p < e {
        let b = r.u8(p);
        p += 1;
        match b {
            0..=21 => {
                let op = if b == 12 { p += 1; 1200 + r.u8(p - 1) } else { b };
                m.insert(op, std::mem::take(&mut st));
            }
            28 => { st.push(r.i16(p) as f64); p += 2 }
            29 => { st.push(r.u32(p) as u32 as i32 as f64); p += 4 }
            30 => {
                let mut s = String::new();
                'o: while p < e {
                    let x = r.u8(p);
                    p += 1;
                    for n in [x >> 4, x & 15] {
                        match n { 0..=9 => s.push((b'0' + n as u8) as char), 10 => s.push('.'), 11 => s.push('E'), 12 => s.push_str("E-"), 14 => s.push('-'), 15 => break 'o, _ => {} }
                    }
                }
                st.push(s.parse().unwrap_or(0.0));
            }
            32..=246 => st.push(b as f64 - 139.0),
            247..=250 => { st.push(((b - 247) * 256 + r.u8(p) + 108) as f64); p += 1 }
            251..=254 => { st.push(-(((b - 251) * 256 + r.u8(p) + 108) as f64)); p += 1 }
            _ => {}
        }
    }
    m
}
fn cff(d: &[u8], o: usize, l: usize) -> Option<Cff> {
    let r = Rd(d.get(..o + l)?);
    let (_, p) = index(&r, o + r.u8(o + 2));
    let (tops, p) = index(&r, p);
    let (_, p) = index(&r, p);
    let (gsubr, _) = index(&r, p);
    let top = dict(&r, *tops.first()?);
    let at = |m: &HashMap<usize, Vec<f64>>, k: usize| m.get(&k).and_then(|v| v.first()).map(|v| *v as usize);
    let (chars, _) = index(&r, o + at(&top, 17)?);
    let private = |m: &HashMap<usize, Vec<f64>>| -> Vec<(usize, usize)> {
        match m.get(&18) {
            Some(v) if v.len() == 2 => {
                let s = o + v[1] as usize;
                at(&dict(&r, (s, s + v[0] as usize)), 19).map(|x| index(&r, s + x).0).unwrap_or_default()
            }
            _ => Vec::new(),
        }
    };
    let (mut subr, mut fd) = (Vec::new(), Vec::new());
    if let (Some(a), Some(sel)) = (at(&top, 1236), at(&top, 1237)) {
        for e in index(&r, o + a).0 {
            subr.push(private(&dict(&r, e)));
        }
        let s = o + sel;
        fd = vec![0u8; chars.len()];
        if r.u8(s) == 0 {
            for (i, f) in fd.iter_mut().enumerate() {
                *f = r.u8(s + 1 + i) as u8;
            }
        } else {
            for i in 0..r.u16(s + 1) {
                let q = s + 3 + i * 3;
                for g in r.u16(q)..r.u16(q + 3).min(fd.len()) {
                    fd[g] = r.u8(q + 2) as u8;
                }
            }
        }
    } else {
        subr.push(private(&top));
    }
    Some(Cff { chars, gsubr, subr, fd })
}
/// Interpretul de contururi Type 2.
struct Type2<'a> {
    d: &'a [u8],
    g: &'a [(usize, usize)],
    l: &'a [(usize, usize)],
    p: &'a mut Path,
    x: f32,
    y: f32,
    st: Vec<f32>,
    hints: usize,
    first: bool,
    end: bool,
}
impl Type2<'_> {
    fn mv(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
        self.p.move_to(self.x, self.y);
        self.first = false;
        self.st.clear();
    }
    fn ln(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
        self.p.line_to(self.x, self.y);
    }
    fn cv(&mut self, v: [f32; 6]) {
        let (a, b) = (self.x + v[0], self.y + v[1]);
        let (c, d) = (a + v[2], b + v[3]);
        self.x = c + v[4];
        self.y = d + v[5];
        self.p.cubic_to(a, b, c, d, self.x, self.y);
    }
    fn stems(&mut self) {
        self.hints += self.st.len() / 2;
        self.first = false;
        self.st.clear();
    }
    fn run(&mut self, mut p: usize, e: usize, depth: u32) {
        let d = self.d;
        let r = Rd(d);
        while p < e && !self.end {
            let b = r.u8(p);
            p += 1;
            match b {
                1 | 3 | 18 | 23 => self.stems(),
                19 | 20 => { self.stems(); p += self.hints.div_ceil(8) }
                21 => { let n = self.st.len(); if n >= 2 { let (x, y) = (self.st[n - 2], self.st[n - 1]); self.mv(x, y) } }
                22 => { if let Some(&x) = self.st.last() { self.mv(x, 0.0) } }
                4 => { if let Some(&y) = self.st.last() { self.mv(0.0, y) } }
                5 => { let s = std::mem::take(&mut self.st); s.chunks_exact(2).for_each(|c| self.ln(c[0], c[1])) }
                6 | 7 => { let s = std::mem::take(&mut self.st); for (i, v) in s.iter().enumerate() { if (i % 2 == 0) == (b == 6) { self.ln(*v, 0.0) } else { self.ln(0.0, *v) } } }
                8 => { let s = std::mem::take(&mut self.st); s.chunks_exact(6).for_each(|c| self.cv(c.try_into().unwrap())) }
                24 => { let s = std::mem::take(&mut self.st); let n = s.len().saturating_sub(2); s[..n].chunks_exact(6).for_each(|c| self.cv(c.try_into().unwrap())); if s.len() >= 2 { self.ln(s[n], s[n + 1]) } }
                25 => { let s = std::mem::take(&mut self.st); let n = s.len().saturating_sub(6); s[..n].chunks_exact(2).for_each(|c| self.ln(c[0], c[1])); if s.len() >= 6 { self.cv(s[n..].try_into().unwrap()) } }
                26 | 27 => {
                    let s = std::mem::take(&mut self.st);
                    let (mut k, body) = if s.len() % 4 == 1 { (s[0], &s[1..]) } else { (0.0, &s[..]) };
                    for c in body.chunks_exact(4) {
                        if b == 26 { self.cv([k, c[0], c[1], c[2], 0.0, c[3]]) } else { self.cv([c[0], k, c[1], c[2], c[3], 0.0]) }
                        k = 0.0;
                    }
                }
                30 | 31 => {
                    let s = std::mem::take(&mut self.st);
                    let (mut h, mut i) = (b == 31, 0);
                    while i + 4 <= s.len() {
                        let last = if s.len() - i == 5 { s[i + 4] } else { 0.0 };
                        if h { self.cv([s[i], 0.0, s[i + 1], s[i + 2], last, s[i + 3]]) } else { self.cv([0.0, s[i], s[i + 1], s[i + 2], s[i + 3], last]) }
                        h = !h;
                        i += 4;
                    }
                }
                10 | 29 => {
                    let l = if b == 10 { self.l } else { self.g };
                    let bias = if l.len() < 1240 { 107 } else if l.len() < 33900 { 1131 } else { 32768 };
                    if let (Some(v), true) = (self.st.pop(), depth < 12) {
                        if let Some(&(a, z)) = l.get((v as i32 + bias) as usize) {
                            self.run(a, z, depth + 1);
                        }
                    }
                }
                11 => return,
                14 => { self.end = true; return }
                12 => {
                    let op = r.u8(p);
                    p += 1;
                    let s = std::mem::take(&mut self.st);
                    match (op, s.len()) {
                        (35, 13) => { self.cv(s[..6].try_into().unwrap()); self.cv(s[6..12].try_into().unwrap()) }
                        (34, 7) => { self.cv([s[0], 0.0, s[1], s[2], s[3], 0.0]); self.cv([s[4], 0.0, s[5], -s[2], s[6], 0.0]) }
                        (36, 9) => { self.cv([s[0], s[1], s[2], s[3], s[4], 0.0]); self.cv([s[5], 0.0, s[6], s[7], s[8], -(s[1] + s[3] + s[7])]) }
                        (37, 11) => {
                            let (dx, dy) = (s[0] + s[2] + s[4] + s[6] + s[8], s[1] + s[3] + s[5] + s[7] + s[9]);
                            self.cv(s[..6].try_into().unwrap());
                            if dx.abs() > dy.abs() { self.cv([s[6], s[7], s[8], s[9], s[10], -dy]) } else { self.cv([s[6], s[7], s[8], s[9], -dx, s[10]]) }
                        }
                        _ => {}
                    }
                }
                28 => { self.st.push(r.i16(p) as f32); p += 2 }
                32..=246 => self.st.push(b as f32 - 139.0),
                247..=250 => { self.st.push(((b - 247) * 256 + r.u8(p) + 108) as f32); p += 1 }
                251..=254 => { self.st.push(-(((b - 251) * 256 + r.u8(p) + 108) as f32)); p += 1 }
                255 => { self.st.push(r.u32(p) as u32 as i32 as f32 / 65536.0); p += 4 }
                _ => self.st.clear(),
            }
        }
    }
}

fn coverage(r: &Rd, p: usize) -> HashMap<u16, u16> {
    let n = r.u16(p + 2);
    if r.u16(p) == 1 {
        return (0..n).map(|i| (r.u16(p + 4 + i * 2) as u16, i as u16)).collect();
    }
    let mut m = HashMap::new();
    for i in 0..n {
        let q = p + 4 + i * 6;
        let (a, b, s) = (r.u16(q), r.u16(q + 2), r.u16(q + 4));
        for g in a..=b {
            m.insert(g as u16, (s + g - a) as u16);
        }
    }
    m
}
fn classes(r: &Rd, p: usize) -> HashMap<u16, u16> {
    let mut m = HashMap::new();
    if r.u16(p) == 1 {
        let s = r.u16(p + 2);
        for i in 0..r.u16(p + 4) {
            m.insert((s + i) as u16, r.u16(p + 6 + i * 2) as u16);
        }
    } else {
        for i in 0..r.u16(p + 2) {
            let q = p + 4 + i * 6;
            for g in r.u16(q)..=r.u16(q + 2) {
                m.insert(g as u16, r.u16(q + 4) as u16);
            }
        }
    }
    m
}
/// Perechile de kerning: caracteristica `kern`, tipurile 2 și 9.
fn gpos(r: &Rd, o: usize, out: &mut Vec<Pair>) {
    let (fl, ll) = (o + r.u16(o + 6), o + r.u16(o + 8));
    let mut ids: Vec<usize> = Vec::new();
    for i in 0..r.u16(fl) {
        let p = fl + 2 + i * 6;
        if r.0.get(p..p + 4) == Some(b"kern") {
            let f = fl + r.u16(p + 4);
            for k in 0..r.u16(f + 2) {
                let l = r.u16(f + 4 + k * 2);
                if !ids.contains(&l) {
                    ids.push(l);
                }
            }
        }
    }
    for l in ids {
        let t = ll + r.u16(ll + 2 + l * 2);
        for k in 0..r.u16(t + 4) {
            let (mut s, mut ty) = (t + r.u16(t + 6 + k * 2), r.u16(t));
            if ty == 9 {
                ty = r.u16(s + 2);
                s += r.u32(s + 4);
            }
            let (f1, f2) = (r.u16(s + 4), r.u16(s + 6));
            if ty != 2 || f1 & 4 == 0 {
                continue; // doar avansul pe orizontală al primei litere
            }
            let (z1, z2) = (f1.count_ones() as usize, f2.count_ones() as usize);
            let at = (f1 & 3).count_ones() as usize * 2;
            let cov = coverage(r, s + r.u16(s + 2));
            if r.u16(s) == 1 {
                let sets = (0..r.u16(s + 8)).map(|i| {
                    let p = s + r.u16(s + 10 + i * 2);
                    (0..r.u16(p)).map(|j| { let q = p + 2 + j * (2 + 2 * (z1 + z2)); (r.u16(q) as u16, r.i16(q + 2 + at) as i16) }).collect()
                }).collect();
                out.push(Pair::One { cov, sets });
            } else if r.u16(s) == 2 {
                let (a, b) = (classes(r, s + r.u16(s + 8)), classes(r, s + r.u16(s + 10)));
                let (n1, n2) = (r.u16(s + 12), r.u16(s + 14));
                let v = (0..n1 * n2).map(|i| r.i16(s + 16 + i * 2 * (z1 + z2) + at) as i16).collect();
                out.push(Pair::Class { cov, a, b, n2, v });
            }
        }
    }
}

// ---------------------------------------------------------------- fonturile din sistem
#[derive(Clone)]
pub struct Found {
    pub family: String,
    pub weight: u32,
    pub italic: bool,
    path: PathBuf,
    index: usize,
}
fn dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        let mut v = vec![env("WINDIR").unwrap_or_else(|| "C:\\Windows".into()).join("Fonts")];
        v.extend(env("LOCALAPPDATA").map(|p| p.join("Microsoft\\Windows\\Fonts")));
        return v;
    }
    let mut v: Vec<PathBuf> = ["/usr/share/fonts", "/usr/local/share/fonts", "/run/host/fonts", "/System/Library/Fonts", "/Library/Fonts", "/system/fonts", "/product/fonts"].iter().map(PathBuf::from).collect();
    if let Some(h) = env("HOME") {
        v.extend([".local/share/fonts", ".fonts", "Library/Fonts"].iter().map(|d| h.join(d)));
    }
    v
}
/// Citește doar antetele, deci sute de fonturi se listează repede.
fn scan() -> Vec<Found> {
    use std::io::{Read, Seek, SeekFrom};
    let (mut out, mut todo) = (Vec::new(), dirs());
    let mut seen = 0;
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
                continue;
            }
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "otc") || seen > 6000 {
                continue;
            }
            seen += 1;
            let mut f = match std::fs::File::open(&p) {
                Ok(f) => f,
                _ => continue,
            };
            let mut head = [0u8; 12];
            if f.read_exact(&mut head).is_err() {
                continue;
            }
            let bases: Vec<u64> = if &head[..4] == b"ttcf" {
                let n = u32::from_be_bytes(head[8..12].try_into().unwrap()).min(32) as usize;
                let mut b = vec![0u8; n * 4];
                if f.read_exact(&mut b).is_err() {
                    continue;
                }
                b.chunks_exact(4).map(|c| u32::from_be_bytes(c.try_into().unwrap()) as u64).collect()
            } else {
                vec![0]
            };
            for (i, base) in bases.into_iter().enumerate() {
                let mut part = |at: u64, n: usize| -> Option<Vec<u8>> {
                    let mut b = vec![0u8; n];
                    f.seek(SeekFrom::Start(at)).ok()?;
                    f.read_exact(&mut b).ok()?;
                    Some(b)
                };
                let one = (|| {
                    let h = part(base, 12)?;
                    let n = u16::from_be_bytes([h[4], h[5]]) as usize;
                    let dir = part(base + 12, n * 16)?;
                    if !dir.chunks_exact(16).any(|e| &e[..4] == b"glyf" || &e[..4] == b"CFF ") {
                        return None; // doar imagini sau CFF2: nu le putem desena
                    }
                    let (mut d, mut t) = (Vec::new(), HashMap::new());
                    for e in dir.chunks_exact(16) {
                        let tag: [u8; 4] = e[..4].try_into().unwrap();
                        if &tag == b"name" || &tag == b"OS/2" {
                            let (o, l) = (u32::from_be_bytes(e[8..12].try_into().unwrap()), u32::from_be_bytes(e[12..16].try_into().unwrap()).min(1 << 20));
                            t.insert(tag, (d.len(), l as usize));
                            d.extend(part(o as u64, l as usize)?);
                        }
                    }
                    Some(describe(&d, &t))
                })();
                if let Some((family, weight, italic)) = one {
                    if !family.is_empty() && !family.starts_with('.') {
                        out.push(Found { family, weight, italic, path: p.clone(), index: i });
                    }
                }
            }
        }
    }
    out
}

/// Setul de fonturi folosite: fețele încărcate, cele găsite în sistem și măștile literelor.
pub type FaceId = usize;
pub struct Fonts {
    pub faces: Vec<Arc<Face>>,
    found: Option<Vec<Found>>,
    byfile: HashMap<(PathBuf, usize), Option<FaceId>>,
    cache: HashMap<(FaceId, u16, u32, u8), Arc<Glyph>>,
    pub gen: u64,
}
#[derive(Default)]
pub struct Glyph {
    pub mask: Mask,
    pub x: i32,
    pub y: i32,
}
/// Un stil: fețele încercate pe rând, plus ce se imită când fontul nu are grosimea sau cursivul cerute.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Style {
    pub faces: Vec<FaceId>,
    pub bold: f32, // îngroșare artificială, în em
    pub slant: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub face: FaceId,
    pub g: u16,
    pub x: f32,
    pub at: usize, // poziția în text, în octeți
}
pub const REG: FaceId = 0;
pub const MED: FaceId = 1;
pub const SEMI: FaceId = 2;
pub const BOLD: FaceId = 3;

impl Fonts {
    pub fn new() -> Fonts {
        let mut f = Fonts { faces: Vec::new(), found: None, byfile: HashMap::new(), cache: HashMap::new(), gen: 1 };
        for d in [&include_bytes!("../../assets/Inter-Regular.otf")[..], include_bytes!("../../assets/Inter-Medium.otf"), include_bytes!("../../assets/Inter-SemiBold.otf"), include_bytes!("../../assets/Inter-Bold.otf")] {
            f.faces.push(Arc::new(Face::parse(d.to_vec(), 0).expect("fontul interfeței")));
        }
        f
    }
    pub fn system(&mut self) -> &[Found] {
        self.found.get_or_insert_with(scan)
    }
    /// Familiile din sistem, în ordine alfabetică.
    pub fn families(&mut self) -> Vec<String> {
        let mut v: Vec<String> = self.system().iter().map(|f| f.family.clone()).collect();
        v.sort_by_key(|s| s.to_lowercase());
        v.dedup();
        v
    }
    fn load(&mut self, path: PathBuf, index: usize) -> Option<FaceId> {
        if let Some(r) = self.byfile.get(&(path.clone(), index)) {
            return *r;
        }
        let r = std::fs::read(&path).ok().and_then(|d| Face::parse(d, index)).map(|f| {
            self.faces.push(Arc::new(f));
            self.faces.len() - 1
        });
        self.byfile.insert((path, index), r);
        self.gen += 1;
        r
    }
    pub fn file(&mut self, path: &std::path::Path) -> Option<FaceId> {
        self.load(path.to_path_buf(), 0)
    }
    pub fn inter(weight: u32) -> Style {
        Style { faces: vec![match weight { 0..=450 => REG, 451..=550 => MED, 551..=650 => SEMI, _ => BOLD }], ..Default::default() }
    }
    fn best(&mut self, family: &str, weight: u32, italic: bool) -> Option<(FaceId, u32, bool)> {
        let f = self.system().iter().filter(|f| f.family.eq_ignore_ascii_case(family)).min_by_key(|f| (f.italic != italic) as u32 * 1000 + f.weight.abs_diff(weight))?.clone();
        let id = self.load(f.path, f.index)?;
        Some((id, f.weight, f.italic))
    }
    /// Stilul pentru o listă CSS de familii („Georgia, serif”); un font încărcat de utilizator are întâietate.
    pub fn style(&mut self, own: Option<FaceId>, css: &str, weight: u32, italic: bool) -> Style {
        let mut s = Style::default();
        let note = |s: &mut Style, id: FaceId, w: u32, it: bool| {
            if s.faces.is_empty() {
                s.bold = if weight >= 600 && w < 550 { (weight - 400) as f32 / 400.0 * 0.022 } else { 0.0 };
                s.slant = if italic && !it { 0.2 } else { 0.0 };
            }
            if !s.faces.contains(&id) {
                s.faces.push(id);
            }
        };
        if let Some(id) = own {
            let (w, it) = (self.faces[id].weight, self.faces[id].italic);
            note(&mut s, id, w, it);
        }
        for fam in css.split(',') {
            let fam = fam.trim().trim_matches(|c| c == '\'' || c == '"');
            let list: &[&str] = match fam {
                "serif" => &["Georgia", "Noto Serif", "Liberation Serif", "Times New Roman", "DejaVu Serif"],
                "Georgia" => &["Georgia", "Gelasio"],
                "Times New Roman" => &["Times New Roman", "Liberation Serif", "Tinos"],
                "Arial" => &["Arial", "Liberation Sans", "Arimo"],
                "Courier New" => &["Courier New", "Liberation Mono", "Cousine"],
                "monospace" => &["Consolas", "DejaVu Sans Mono", "Liberation Mono"],
                "system-ui" | "sans-serif" | "Inter" => {
                    let id = Fonts::inter(weight).faces[0];
                    let w = [400, 500, 600, 700][id];
                    note(&mut s, id, w, false);
                    continue;
                }
                "" => continue,
                f => {
                    if let Some((id, w, it)) = self.best(f, weight, italic) {
                        note(&mut s, id, w, it);
                    }
                    continue;
                }
            };
            for f in list {
                if let Some((id, w, it)) = self.best(f, weight, italic) {
                    note(&mut s, id, w, it);
                    break;
                }
            }
        }
        let ui = Fonts::inter(weight).faces[0];
        note(&mut s, ui, weight, false);
        s
    }
    /// Un font din sistem care are litera cerută (alfabete rare, simboluri).
    fn rescue(&mut self, c: char) -> Option<(FaceId, u16)> {
        for i in 4..self.faces.len() {
            let g = self.faces[i].glyph(c);
            if g != 0 {
                return Some((i, g));
            }
        }
        for f in ["DejaVu Sans", "Noto Sans", "Segoe UI", "Segoe UI Symbol", "Noto Sans Symbols2", "Noto Sans Symbols", "Arial Unicode MS", "Noto Sans Hebrew", "Noto Sans Arabic", "Noto Sans CJK SC", "Microsoft YaHei"] {
            if let Some((id, _, _)) = self.best(f, 400, false) {
                let g = self.faces[id].glyph(c);
                if g != 0 {
                    return Some((id, g));
                }
            }
        }
        None
    }
    /// Așază literele unui rând: poziții în pixeli, cu kerning. Întoarce și lățimea.
    pub fn shape(&mut self, s: &str, st: &Style, size: f32, spacing: f32) -> (Vec<Placed>, f32) {
        let mut v: Vec<Placed> = Vec::with_capacity(s.len());
        let mut x = 0.0;
        for (at, c) in s.char_indices() {
            if c == '\u{200b}' || (c.is_control() && c != '\t') {
                continue;
            }
            let c = match c { '\u{a0}' | '\t' | '\u{202f}' => ' ', c => c };
            let hit = st.faces.iter().map(|&f| (f, self.faces[f].glyph(c))).find(|x| x.1 != 0);
            let (face, g) = hit.or_else(|| self.rescue(c)).unwrap_or((st.faces.first().copied().unwrap_or(REG), 0));
            if let Some(p) = v.last() {
                if p.face == face {
                    x += self.faces[face].kern(p.g, g) * size;
                }
            }
            v.push(Placed { face, g, x, at });
            x += (self.faces[face].advance(g) + spacing) * size;
        }
        (v, x)
    }
    pub fn width(&mut self, s: &str, st: &Style, size: f32) -> f32 {
        self.shape(s, st, size, 0.0).1
    }
    /// Masca unei litere la o poziție cu sfert de pixel; se desenează o singură dată.
    pub fn mask(&mut self, face: FaceId, g: u16, size: f32, frac: f32) -> Arc<Glyph> {
        let q = ((frac * 4.0) as u8).min(3);
        let key = (face, g, (size * 8.0) as u32, q);
        if let Some(m) = self.cache.get(&key) {
            return m.clone();
        }
        if self.cache.len() > 6000 {
            self.cache.clear();
        }
        let dx = q as f32 / 4.0;
        let (mut mask, x, y) = self.faces[face].outline(g).map(|x, y| (x * size + dx, y * size)).fill();
        // literele mici, deschise pe fond închis, par subțiri: puțin mai multă acoperire le face mai ușor de citit
        if size < 22.0 {
            mask.a.iter_mut().for_each(|a| *a = ((*a as f32 / 255.0).powf(0.82) * 255.0 + 0.5) as u8);
        }
        let m = Arc::new(Glyph { mask, x, y });
        self.cache.insert(key, m.clone());
        m
    }
}

/// „a” + semn combinat → literă întreagă, pentru textele scrise în forma descompusă (macOS).
pub fn compose(s: &str) -> String {
    if !s.chars().any(|c| ('\u{300}'..='\u{36f}').contains(&c)) {
        return s.to_string();
    }
    const T: &[(char, &str, &str)] = &[
        ('\u{306}', "aAeEgGiIoOuU", "ăĂĕĔğĞĭĬŏŎŭŬ"), ('\u{302}', "aAiIeEoOuUcCgGsS", "âÂîÎêÊôÔûÛĉĈĝĜŝŜ"), ('\u{326}', "sStT", "șȘțȚ"), ('\u{327}', "sStTcC", "șȘțȚçÇ"),
        ('\u{301}', "aAeEiIoOuUcCnNsSzZyY", "áÁéÉíÍóÓúÚćĆńŃśŚźŹýÝ"), ('\u{300}', "aAeEiIoOuU", "àÀèÈìÌòÒùÙ"), ('\u{308}', "aAeEiIoOuU", "äÄëËïÏöÖüÜ"), ('\u{303}', "aAnNoO", "ãÃñÑõÕ"),
        ('\u{30c}', "cCsSzZeErRnN", "čČšŠžŽěĚřŘňŇ"), ('\u{30b}', "oOuU", "őŐűŰ"), ('\u{30a}', "aAuU", "åÅůŮ"),
    ];
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        let new = T.iter().find(|t| t.0 == c).and_then(|t| { let l = o.chars().last()?; t.1.chars().position(|x| x == l).and_then(|i| t.2.chars().nth(i)) });
        match new {
            Some(n) => { o.pop(); o.push(n) }
            None => o.push(c),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_faces() {
        let mut f = Fonts::new();
        assert_eq!((f.faces[0].family.as_str(), f.faces[2].weight), ("Inter", 600));
        for c in "ășțâîĂȘȚÂÎ„”–0123456789⁰¹²".chars() {
            assert_ne!(f.faces[0].glyph(c), 0, "{}", c);
        }
        let st = Fonts::inter(400);
        let (v, w) = f.shape("Doamne", &st, 100.0, 0.0);
        assert!(v.len() == 6 && w > 300.0 && w < 420.0, "{}", w);
        assert!(f.width("AV", &st, 100.0) < f.width("A", &st, 100.0) + f.width("V", &st, 100.0) - 2.0, "kerning");
        let m = f.mask(0, v[1].g, 40.0, 0.0);
        assert!(m.mask.w > 15 && m.mask.a.iter().any(|&a| a == 255));
        assert_eq!(compose("s\u{326}i a\u{306} i\u{302}"), "și ă î");
        assert!(Face::parse(vec![0, 1, 0, 0, 0, 9], 0).is_none());
    }
}
