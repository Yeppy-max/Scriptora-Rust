//! Imagini: PNG, JPEG (obișnuit și progresiv, cu orientarea din EXIF), GIF (animat) și BMP, citite fără biblioteci.
//! WebP, AVIF și restul se cer lui `ffmpeg`, dacă există pe calculator.
use super::gfx::Image;
use super::pack::zlib;
use std::path::Path;

type R<T> = Result<T, &'static str>;
const BAD: &str = "imagine deteriorată";
const MAX: usize = 120_000_000; // pixeli

pub struct Anim {
    pub frames: Vec<(Image, u32)>, // imagine, milisecunde
}
fn pre(r: u8, g: u8, b: u8, a: u8) -> u32 {
    let m = |c: u8| (c as u32 * a as u32 + 127) / 255;
    (a as u32) << 24 | m(r) << 16 | m(g) << 8 | m(b)
}
fn be16(d: &[u8], p: usize) -> R<usize> {
    d.get(p..p + 2).map(|b| (b[0] as usize) << 8 | b[1] as usize).ok_or(BAD)
}
fn be32(d: &[u8], p: usize) -> R<usize> {
    Ok(be16(d, p)? << 16 | be16(d, p + 2)?)
}

pub fn decode(d: &[u8]) -> R<Image> {
    if d.starts_with(b"\x89PNG") {
        png(d)
    } else if d.starts_with(&[0xff, 0xd8]) {
        jpeg(d)
    } else if d.starts_with(b"GIF8") {
        gif(d, 1)?.frames.into_iter().next().map(|f| f.0).ok_or(BAD)
    } else if d.starts_with(b"BM") {
        bmp(d)
    } else {
        Err("format necunoscut")
    }
}
/// Citește un fișier; formatele pe care nu le știm trec prin ffmpeg.
pub fn open(p: &Path) -> Result<Image, String> {
    let d = std::fs::read(p).map_err(|e| e.to_string())?;
    match decode(&d) {
        Ok(i) => Ok(i),
        Err(e) => {
            let mut c = std::process::Command::new("ffmpeg");
            c.args(["-v", "error", "-i"]).arg(p).args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "png", "-"]).stdin(std::process::Stdio::null());
            super::hide_console(&mut c);
            match c.output() {
                Ok(o) if o.status.success() => decode(&o.stdout).map_err(|e| e.to_string()),
                _ => Err(e.to_string()),
            }
        }
    }
}

// ---------------------------------------------------------------- PNG
fn png(d: &[u8]) -> R<Image> {
    let (w, h, depth, ty, inter) = (be32(d, 16)?, be32(d, 20)?, d[24] as usize, *d.get(25).ok_or(BAD)?, *d.get(28).ok_or(BAD)?);
    if w == 0 || h == 0 || w.saturating_mul(h) > MAX || !matches!(depth, 1 | 2 | 4 | 8 | 16) {
        return Err(BAD);
    }
    let (mut p, mut z, mut pal, mut trns) = (8, Vec::new(), &d[..0], &d[..0]);
    while p + 8 <= d.len() {
        let n = be32(d, p)?;
        let c = d.get(p + 8..p + 8 + n).unwrap_or(&d[p + 8..]);
        match &d[p + 4..p + 8] {
            b"IDAT" => z.extend_from_slice(c),
            b"PLTE" => pal = c,
            b"tRNS" => trns = c,
            b"IEND" => break,
            _ => {}
        }
        p += n + 12;
    }
    let ch = match ty { 0 | 3 => 1, 2 => 3, 4 => 2, 6 => 4, _ => return Err(BAD) };
    let bpp = (ch * depth).div_ceil(8);
    let passes: Vec<(usize, usize, usize, usize)> = if inter == 1 { vec![(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)] } else { vec![(0, 0, 1, 1)] };
    let size = |x0: usize, y0: usize, dx: usize, dy: usize| ((w + dx - 1).saturating_sub(x0) / dx, (h + dy - 1).saturating_sub(y0) / dy);
    let total: usize = passes.iter().map(|&(a, b, c, e)| { let (pw, ph) = size(a, b, c, e); if pw == 0 { 0 } else { ((pw * ch * depth).div_ceil(8) + 1) * ph } }).sum();
    let mut raw = zlib(&z, total + 1024)?;
    raw.resize(total.max(raw.len()), 0);
    let mut im = Image::new(w, h);
    let mut at = 0;
    for (x0, y0, dx, dy) in passes {
        let (pw, ph) = size(x0, y0, dx, dy);
        if pw == 0 || ph == 0 {
            continue;
        }
        let rb = (pw * ch * depth).div_ceil(8);
        let mut prev = vec![0u8; rb];
        for y in 0..ph {
            let f = raw[at];
            let row = &mut raw[at + 1..at + 1 + rb];
            match f {
                1 => for i in bpp..rb { row[i] = row[i].wrapping_add(row[i - bpp]) },
                2 => for i in 0..rb { row[i] = row[i].wrapping_add(prev[i]) },
                3 => for i in 0..rb { let l = if i >= bpp { row[i - bpp] as u32 } else { 0 }; row[i] = row[i].wrapping_add(((l + prev[i] as u32) / 2) as u8) },
                4 => for i in 0..rb {
                    let (a, b, c) = if i >= bpp { (row[i - bpp] as i32, prev[i] as i32, prev[i - bpp] as i32) } else { (0, prev[i] as i32, 0) };
                    let q = a + b - c;
                    let (pa, pb, pc) = ((q - a).abs(), (q - b).abs(), (q - c).abs());
                    row[i] = row[i].wrapping_add(if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c } as u8);
                },
                _ => {}
            }
            let out = &mut im.px[(y0 + y * dy) * w..];
            let s = |i: usize| -> usize {
                match depth {
                    8 => row[i] as usize,
                    16 => row[i * 2] as usize,
                    _ => row[i * depth / 8] as usize >> (8 - depth - i * depth % 8) & ((1 << depth) - 1),
                }
            };
            let up = |v: usize| if depth < 8 { v * 255 / ((1 << depth) - 1) } else { v } as u8;
            for x in 0..pw {
                out[x0 + x * dx] = match ty {
                    0 => { let v = s(x); let g = up(v); pre(g, g, g, if trns.len() >= 2 && (trns[1] as usize == v && depth <= 8) { 0 } else { 255 }) }
                    2 => pre(s(x * 3) as u8, s(x * 3 + 1) as u8, s(x * 3 + 2) as u8, 255),
                    3 => { let i = s(x); pal.get(i * 3..i * 3 + 3).map(|c| pre(c[0], c[1], c[2], trns.get(i).copied().unwrap_or(255))).unwrap_or(0xff000000) }
                    4 => { let g = s(x * 2) as u8; pre(g, g, g, s(x * 2 + 1) as u8) }
                    _ => pre(s(x * 4) as u8, s(x * 4 + 1) as u8, s(x * 4 + 2) as u8, s(x * 4 + 3) as u8),
                };
            }
            prev.copy_from_slice(row);
            at += rb + 1;
        }
    }
    Ok(im)
}

// ---------------------------------------------------------------- JPEG
#[derive(Default, Clone)]
struct Table {
    fast: Vec<u16>, // 9 biți: simbol << 8 | lungime
    max: [i32; 18],
    delta: [i32; 17],
    sym: Vec<u8>,
}
#[derive(Default)]
struct Comp {
    id: u8,
    h: usize,
    v: usize,
    q: usize,
    bw: usize, // blocuri pe lățime, cu completare la MCU
    bh: usize,
    dc: usize,
    ac: usize,
    pred: i32,
    co: Vec<i16>,
}
struct Scan<'a> {
    d: &'a [u8],
    p: usize,
    b: u32,
    n: u32,
    eob: u32,
}
impl Scan<'_> {
    fn fill(&mut self) {
        while self.n <= 24 {
            let v = match self.d.get(self.p) {
                Some(0xff) if self.d.get(self.p + 1) == Some(&0) => { self.p += 2; 0xff }
                Some(0xff) | None => 0, // marcaj: se completează cu zero
                Some(&v) => { self.p += 1; v }
            };
            self.b |= (v as u32) << (24 - self.n);
            self.n += 8;
        }
    }
    fn bits(&mut self, k: u32) -> i32 {
        if k == 0 {
            return 0;
        }
        if self.n < k {
            self.fill();
        }
        let v = self.b >> (32 - k);
        self.b <<= k;
        self.n -= k;
        v as i32
    }
    fn ext(&mut self, k: u32) -> i32 {
        let v = self.bits(k);
        if k > 0 && v < 1 << (k - 1) { v - (1 << k) + 1 } else { v }
    }
    fn huff(&mut self, t: &Table) -> R<u8> {
        if self.n < 16 {
            self.fill();
        }
        let f = t.fast.get((self.b >> 23) as usize).copied().unwrap_or(0);
        if f != 0 {
            let l = (f & 255) as u32;
            self.b <<= l;
            self.n -= l;
            return Ok((f >> 8) as u8);
        }
        let top = (self.b >> 16) as i32;
        for l in 10..=16usize {
            if top < t.max[l] {
                let c = (self.b >> (32 - l)) as i32;
                self.b <<= l;
                self.n -= l as u32;
                return t.sym.get((c + t.delta[l]) as usize).copied().ok_or(BAD);
            }
        }
        Err(BAD)
    }
}
const ZZ: [usize; 80] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63, 63, 63, 63,
    63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63,
];
fn idct(c: &[i16], q: &[u16; 64], out: &mut [u8], stride: usize) {
    // algoritmul AAN în virgulă mobilă, cu tabelul de cuantizare gata scalat ar fi mai scurt; aici separabil, pe rânduri și coloane
    let mut t = [0f32; 64];
    if c[1..].iter().all(|&v| v == 0) {
        let v = ((c[0] as i32 * q[0] as i32) as f32 / 8.0 + 128.5).clamp(0.0, 255.0) as u8;
        for y in 0..8 {
            out[y * stride..y * stride + 8].fill(v);
        }
        return;
    }
    #[inline]
    fn one(v: [f32; 8]) -> [f32; 8] {
        let (p2, p3) = (v[2], v[6]);
        let p1 = (p2 + p3) * 0.541_196_1;
        let t2 = p1 - p3 * 1.847_759;
        let t3 = p1 + p2 * 0.765_366_9;
        let (t0, t1) = (v[0] + v[4], v[0] - v[4]);
        let (x0, x3, x1, x2) = (t0 + t3, t0 - t3, t1 + t2, t1 - t2);
        let (t0, t1, t2, t3) = (v[7], v[5], v[3], v[1]);
        let (p3, p4, p1, p2) = (t0 + t2, t1 + t3, t0 + t3, t1 + t2);
        let p5 = (p3 + p4) * 1.175_875_6;
        let (p1, p2, p3, p4) = (p5 - p1 * 0.899_976_2, p5 - p2 * 2.562_915_4, -p3 * 1.961_570_6, -p4 * 0.390_180_6);
        let (t0, t1, t2, t3) = (t0 * 0.298_631_3, t1 * 2.053_12, t2 * 3.072_711, t3 * 1.501_321_1);
        let (t3, t2, t1, t0) = (t3 + p1 + p4, t2 + p2 + p3, t1 + p2 + p4, t0 + p1 + p3);
        [x0 + t3, x1 + t2, x2 + t1, x3 + t0, x3 - t0, x2 - t1, x1 - t2, x0 - t3]
    }
    for x in 0..8 {
        let mut v = [0f32; 8];
        for y in 0..8 {
            v[y] = (c[y * 8 + x] as i32 * q[y * 8 + x] as i32) as f32;
        }
        let o = one(v);
        for y in 0..8 {
            t[y * 8 + x] = o[y];
        }
    }
    for y in 0..8 {
        let o = one(t[y * 8..y * 8 + 8].try_into().unwrap());
        for x in 0..8 {
            out[y * stride + x] = (o[x] / 8.0 + 128.5).clamp(0.0, 255.0) as u8;
        }
    }
}
fn jpeg(d: &[u8]) -> R<Image> {
    let mut qt = [[1u16; 64]; 4];
    let (mut dc, mut ac) = (vec![Table::default(); 4], vec![Table::default(); 4]);
    let mut comps: Vec<Comp> = Vec::new();
    let (mut w, mut h, mut prog, mut ri, mut adobe, mut turn) = (0, 0, false, 0usize, -1i32, 1);
    let (mut hm, mut vm) = (1, 1);
    let mut p = 2;
    loop {
        while p < d.len() && d[p] != 0xff {
            p += 1;
        }
        while p < d.len() && d[p] == 0xff {
            p += 1;
        }
        let m = match d.get(p) {
            Some(&m) => m,
            None => break,
        };
        p += 1;
        if m == 0xd9 {
            break;
        }
        if m == 0 || m == 1 || (0xd0..=0xd8).contains(&m) {
            continue;
        }
        let n = be16(d, p)?;
        let s = d.get(p + 2..(p + n).min(d.len())).ok_or(BAD)?;
        p += n;
        match m {
            0xdb => {
                let mut i = 0;
                while i < s.len() {
                    let (wide, t) = (s[i] >> 4 != 0, (s[i] & 3) as usize);
                    i += 1;
                    for z in 0..64 {
                        qt[t][ZZ[z]] = if wide { i += 2; be16(s, i - 2)? as u16 } else { i += 1; *s.get(i - 1).ok_or(BAD)? as u16 };
                    }
                }
            }
            0xc4 => {
                let mut i = 0;
                while i + 17 <= s.len() {
                    let (cl, t) = (s[i] >> 4, (s[i] & 3) as usize);
                    let cnt = &s[i + 1..i + 17];
                    let total: usize = cnt.iter().map(|&c| c as usize).sum();
                    let sym = s.get(i + 17..i + 17 + total).ok_or(BAD)?.to_vec();
                    i += 17 + total;
                    let mut tb = Table { fast: vec![0; 512], sym, ..Default::default() };
                    let (mut code, mut k) = (0i32, 0i32);
                    for l in 1..=16usize {
                        tb.delta[l] = k - code;
                        for _ in 0..cnt[l - 1] {
                            if l <= 9 {
                                let a = (code as usize) << (9 - l);
                                for f in a..(a + (1 << (9 - l))).min(512) {
                                    tb.fast[f] = (tb.sym[k as usize] as u16) << 8 | l as u16;
                                }
                            }
                            code += 1;
                            k += 1;
                        }
                        tb.max[l] = code << (16 - l);
                        code <<= 1;
                    }
                    if cl == 0 { dc[t] = tb } else { ac[t] = tb }
                }
            }
            0xc0..=0xc2 => {
                prog = m == 0xc2;
                h = be16(s, 1)?;
                w = be16(s, 3)?;
                let nc = *s.get(5).ok_or(BAD)? as usize;
                if s[0] != 8 || w == 0 || h == 0 || w * h > MAX || !matches!(nc, 1 | 3 | 4) || s.len() < 6 + nc * 3 {
                    return Err(BAD);
                }
                comps = (0..nc).map(|i| { let c = &s[6 + i * 3..]; Comp { id: c[0], h: (c[1] >> 4) as usize, v: (c[1] & 15) as usize, q: (c[2] & 3) as usize, ..Default::default() } }).collect();
                hm = comps.iter().map(|c| c.h).max().unwrap_or(1);
                vm = comps.iter().map(|c| c.v).max().unwrap_or(1);
                if comps.iter().any(|c| !(1..=4).contains(&c.h) || !(1..=4).contains(&c.v)) {
                    return Err(BAD);
                }
                let (mw, mh) = (w.div_ceil(8 * hm), h.div_ceil(8 * vm));
                for c in &mut comps {
                    c.bw = mw * c.h;
                    c.bh = mh * c.v;
                    c.co = vec![0; c.bw * c.bh * 64];
                }
            }
            0xc3 | 0xc5..=0xc7 | 0xc9..=0xcf => return Err("tip de JPEG nesuportat"),
            0xdd => ri = be16(s, 0)?,
            0xee if s.starts_with(b"Adobe") && s.len() >= 12 => adobe = s[11] as i32,
            0xe1 if s.starts_with(b"Exif\0\0") => turn = exif(&s[6..]).unwrap_or(1),
            0xda => {
                let ns = *s.first().ok_or(BAD)? as usize;
                if comps.is_empty() || s.len() < 4 + ns * 2 {
                    return Err(BAD);
                }
                let mut ids = Vec::new();
                for i in 0..ns {
                    let k = comps.iter().position(|c| c.id == s[1 + i * 2]).ok_or(BAD)?;
                    comps[k].dc = (s[2 + i * 2] >> 4 & 3) as usize;
                    comps[k].ac = (s[2 + i * 2] & 3) as usize;
                    ids.push(k);
                }
                let (ss, se, ah, al) = (s[1 + ns * 2] as usize, (s[2 + ns * 2] as usize).min(63), s[3 + ns * 2] >> 4, s[3 + ns * 2] & 15);
                let mut sc = Scan { d, p, b: 0, n: 0, eob: 0 };
                comps.iter_mut().for_each(|c| c.pred = 0);
                let single = ns == 1;
                let (mw, mh) = if single { let c = &comps[ids[0]]; ((w * c.h).div_ceil(8 * hm), (h * c.v).div_ceil(8 * vm)) } else { (w.div_ceil(8 * hm), h.div_ceil(8 * vm)) };
                let mut left = ri;
                'mcu: for my in 0..mh {
                    for mx in 0..mw {
                        for &k in &ids {
                            let (ch, cv) = if single { (1, 1) } else { (comps[k].h, comps[k].v) };
                            for by in 0..cv {
                                for bx in 0..ch {
                                    let c = &mut comps[k];
                                    let o = ((my * cv + by) * c.bw + mx * ch + bx) * 64;
                                    let b = &mut c.co[o..o + 64];
                                    let r = if prog { block_prog(&mut sc, b, &mut c.pred, &dc[c.dc], &ac[c.ac], ss, se, ah, al) } else { block(&mut sc, b, &mut c.pred, &dc[c.dc], &ac[c.ac]) };
                                    if r.is_err() {
                                        break 'mcu; // fișier tăiat: se arată cât s-a citit
                                    }
                                }
                            }
                        }
                        if ri > 0 {
                            left -= 1;
                            if left == 0 {
                                left = ri;
                                let mut q = sc.p;
                                while q + 1 < d.len() && !(d[q] == 0xff && (0xd0..=0xd7).contains(&d[q + 1])) {
                                    if d[q] == 0xff && d[q + 1] != 0 && d[q + 1] != 0xff {
                                        break 'mcu;
                                    }
                                    q += 1;
                                }
                                sc = Scan { d, p: q + 2, b: 0, n: 0, eob: 0 };
                                comps.iter_mut().for_each(|c| c.pred = 0);
                            }
                        }
                    }
                }
                p = sc.p;
            }
            _ => {}
        }
    }
    if comps.is_empty() {
        return Err(BAD);
    }
    // refacerea pixelilor, pe toate nucleele
    let planes: Vec<(Vec<u8>, usize)> = std::thread::scope(|sp| {
        let hs: Vec<_> = comps.iter().map(|c| {
            let q = &qt[c.q];
            sp.spawn(move || {
                let st = c.bw * 8;
                let mut o = vec![0u8; st * c.bh * 8];
                for by in 0..c.bh {
                    for bx in 0..c.bw {
                        let i = (by * c.bw + bx) * 64;
                        idct(&c.co[i..i + 64], q, &mut o[by * 8 * st + bx * 8..], st);
                    }
                }
                (o, st)
            })
        }).collect();
        hs.into_iter().map(|h| h.join().unwrap_or_default()).collect()
    });
    let mut im = Image::new(w, h);
    for y in 0..h {
        let line = |k: usize| -> &[u8] { let (o, st) = &planes[k]; let yy = y * comps[k].v / vm; &o[yy * st..] };
        let out = &mut im.px[y * w..(y + 1) * w];
        let l0 = line(0);
        match comps.len() {
            1 => for (x, p) in out.iter_mut().enumerate() { *p = 0xff000000 | l0[x] as u32 * 0x10101 },
            n => {
                // crominanța se netezește pe orizontală, altfel marginile colorate ies în trepte
                let (l1, l2, k1) = (line(1), line(2), comps[1].h);
                let cw = (w * k1).div_ceil(hm);
                let up = |l: &[u8], x: usize| -> i32 {
                    if k1 == hm { l[x] as i32 } else if hm == 2 * k1 { let i = x / 2; let j = if x & 1 == 0 { i.saturating_sub(1) } else { (i + 1).min(cw - 1) }; (l[i] as i32 * 3 + l[j] as i32 + 2) >> 2 } else { l[x * k1 / hm] as i32 }
                };
                let l3 = if n == 4 { Some(line(3)) } else { None };
                for (x, p) in out.iter_mut().enumerate() {
                    let (a, b, c) = (l0[x * comps[0].h / hm] as i32, up(l1, x), up(l2, x));
                    let (mut r, mut g, mut bl) = if adobe == 0 { (a, b, c) } else {
                        let (cb, cr) = (b - 128, c - 128);
                        (a + ((91881 * cr + 32768) >> 16), a - ((22554 * cb + 46802 * cr + 32768) >> 16), a + ((116130 * cb + 32768) >> 16))
                    };
                    if let Some(l3) = l3 {
                        let k = l3[x * comps[3].h / hm] as i32;
                        (r, g, bl) = (r.clamp(0, 255) * k / 255, g.clamp(0, 255) * k / 255, bl.clamp(0, 255) * k / 255);
                    }
                    *p = 0xff000000 | (r.clamp(0, 255) as u32) << 16 | (g.clamp(0, 255) as u32) << 8 | bl.clamp(0, 255) as u32;
                }
            }
        }
    }
    Ok(rotate(im, turn))
}
fn block(s: &mut Scan, b: &mut [i16], pred: &mut i32, dc: &Table, ac: &Table) -> R<()> {
    let t = s.huff(dc)? as u32;
    *pred += s.ext(t.min(15));
    b[0] = *pred as i16;
    let mut k = 1;
    while k < 64 {
        let rs = s.huff(ac)?;
        let (r, n) = ((rs >> 4) as usize, (rs & 15) as u32);
        if n == 0 {
            if r != 15 {
                break;
            }
            k += 16;
        } else {
            k += r;
            b[ZZ[k]] = s.ext(n) as i16;
            k += 1;
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn block_prog(s: &mut Scan, b: &mut [i16], pred: &mut i32, dc: &Table, ac: &Table, ss: usize, se: usize, ah: u8, al: u8) -> R<()> {
    if ss == 0 {
        if ah == 0 {
            let t = s.huff(dc)? as u32;
            *pred += s.ext(t.min(15));
            b[0] = (*pred << al) as i16;
        } else if s.bits(1) == 1 {
            b[0] |= 1 << al;
        }
        return Ok(());
    }
    if ah == 0 {
        if s.eob > 0 {
            s.eob -= 1;
            return Ok(());
        }
        let mut k = ss;
        while k <= se {
            let rs = s.huff(ac)?;
            let (r, n) = ((rs >> 4) as usize, (rs & 15) as u32);
            if n == 0 {
                if r < 15 {
                    s.eob = (1 << r) - 1 + s.bits(r as u32) as u32;
                    break;
                }
                k += 16;
            } else {
                k += r;
                b[ZZ[k]] = (s.ext(n) << al) as i16;
                k += 1;
            }
        }
        return Ok(());
    }
    let bit = 1i16 << al;
    let fix = |s: &mut Scan, v: &mut i16| {
        if s.bits(1) == 1 && *v & bit == 0 {
            *v += if *v > 0 { bit } else { -bit };
        }
    };
    let mut k = ss;
    if s.eob == 0 {
        while k <= se {
            let rs = s.huff(ac)?;
            let (mut r, n) = ((rs >> 4) as i32, rs & 15);
            let mut v = 0;
            if n == 0 {
                if r < 15 {
                    s.eob = (1 << r) - 1 + s.bits(r as u32) as u32;
                    r = 64; // restul blocului doar se corectează
                }
            } else {
                v = if s.bits(1) == 1 { bit } else { -bit };
            }
            while k <= se {
                let c = &mut b[ZZ[k]];
                k += 1;
                if *c != 0 {
                    fix(s, c);
                } else {
                    if r == 0 {
                        *c = v;
                        break;
                    }
                    r -= 1;
                }
            }
            if r >= 48 {
                return Ok(());
            }
        }
        return Ok(());
    }
    s.eob -= 1;
    while k <= se {
        let c = &mut b[ZZ[k]];
        k += 1;
        if *c != 0 {
            fix(s, c);
        }
    }
    Ok(())
}
fn exif(d: &[u8]) -> Option<u8> {
    let le = d.starts_with(b"II");
    let u = |p: usize, n: usize| -> Option<usize> { let b = d.get(p..p + n)?; Some(if le { b.iter().rev().fold(0, |a, &x| a << 8 | x as usize) } else { b.iter().fold(0, |a, &x| a << 8 | x as usize) }) };
    let i = u(4, 4)?;
    (0..u(i, 2)?).map(|k| i + 2 + k * 12).find(|&p| u(p, 2) == Some(0x112)).and_then(|p| u(p + 8, 2)).map(|v| v as u8)
}
fn rotate(im: Image, t: u8) -> Image {
    if !(2..=8).contains(&t) {
        return im;
    }
    let (w, h) = (im.w, im.h);
    let (nw, nh) = if t >= 5 { (h, w) } else { (w, h) };
    let mut o = Image::new(nw, nh);
    for y in 0..nh {
        for x in 0..nw {
            let (sx, sy) = match t { 2 => (w - 1 - x, y), 3 => (w - 1 - x, h - 1 - y), 4 => (x, h - 1 - y), 5 => (y, x), 6 => (y, h - 1 - x), 7 => (w - 1 - y, h - 1 - x), _ => (w - 1 - y, x) };
            o.px[y * nw + x] = im.px[sy * w + sx];
        }
    }
    o
}

// ---------------------------------------------------------------- GIF și BMP
pub fn gif(d: &[u8], max: usize) -> R<Anim> {
    let le = |p: usize| d.get(p..p + 2).map(|b| b[0] as usize | (b[1] as usize) << 8).ok_or(BAD);
    let (w, h) = (le(6)?, le(8)?);
    if w == 0 || h == 0 || w * h > 40_000_000 {
        return Err(BAD);
    }
    let fl = *d.get(10).ok_or(BAD)?;
    let mut p = 13;
    let table = |p: &mut usize, f: u8| -> R<&[u8]> { let n = 3 << ((f & 7) + 1); *p += n; d.get(*p - n..*p).ok_or(BAD) };
    let global = if fl & 0x80 != 0 { table(&mut p, fl)? } else { &d[..0] };
    let mut cur = Image::new(w, h);
    let (mut frames, mut delay, mut trans, mut disp, mut mem) = (Vec::new(), 100u32, None, 0u8, 0usize);
    while p < d.len() && frames.len() < max && mem < 400 << 20 {
        match d[p] {
            0x21 => {
                if d.get(p + 1) == Some(&0xf9) && p + 8 <= d.len() {
                    let f = d[p + 3];
                    disp = f >> 2 & 7;
                    delay = (le(p + 4)? as u32 * 10).max(20);
                    trans = if f & 1 != 0 { Some(d[p + 6]) } else { None };
                }
                p += 2;
                while *d.get(p).ok_or(BAD)? != 0 {
                    p += d[p] as usize + 1;
                }
                p += 1;
            }
            0x2c => {
                let (x0, y0, fw, fh, f) = (le(p + 1)?, le(p + 3)?, le(p + 5)?, le(p + 7)?, *d.get(p + 9).ok_or(BAD)?);
                p += 10;
                let pal = if f & 0x80 != 0 { table(&mut p, f)? } else { global };
                let min = *d.get(p).ok_or(BAD)? as u32;
                p += 1;
                let mut data = Vec::new();
                while let Some(&n) = d.get(p).filter(|n| **n != 0) {
                    data.extend_from_slice(d.get(p + 1..p + 1 + n as usize).ok_or(BAD)?);
                    p += n as usize + 1;
                }
                p += 1;
                let ix = lzw(&data, min, fw * fh)?;
                let back = if disp == 3 { Some(cur.clone()) } else { None };
                let rows: Vec<usize> = if f & 0x40 != 0 { [(0, 8), (4, 8), (2, 4), (1, 2)].iter().flat_map(|&(s, k)| (s..fh).step_by(k)).collect() } else { (0..fh).collect() };
                for (i, y) in rows.into_iter().enumerate() {
                    for x in 0..fw {
                        let c = match ix.get(i * fw + x) { Some(&c) => c, None => break };
                        if Some(c) != trans && x0 + x < w && y0 + y < h {
                            if let Some(q) = pal.get(c as usize * 3..c as usize * 3 + 3) {
                                cur.px[(y0 + y) * w + x0 + x] = pre(q[0], q[1], q[2], 255);
                            }
                        }
                    }
                }
                mem += w * h * 4;
                frames.push((cur.clone(), delay));
                match disp {
                    2 => for y in y0..(y0 + fh).min(h) { cur.px[y * w + x0.min(w)..y * w + (x0 + fw).min(w)].fill(0) },
                    3 => cur = back.unwrap(),
                    _ => {}
                }
                trans = None;
                disp = 0;
            }
            0x3b => break,
            _ => p += 1,
        }
    }
    Ok(Anim { frames })
}
fn lzw(d: &[u8], min: u32, total: usize) -> R<Vec<u8>> {
    if !(1..=11).contains(&min) {
        return Err(BAD);
    }
    let clear = 1usize << min;
    let (mut prev, mut first, mut len) = ([0u16; 4096], [0u8; 4096], [1u16; 4096]);
    (0..clear.min(256)).for_each(|i| first[i] = i as u8);
    let mut last = first;
    let (mut size, mut next, mut old) = (min + 1, clear + 2, usize::MAX);
    let (mut b, mut n) = (0u32, 0);
    let mut o: Vec<u8> = Vec::with_capacity(total);
    for &x in d {
        b |= (x as u32) << n;
        n += 8;
        while n >= size {
            let c = (b & ((1 << size) - 1)) as usize;
            b >>= size;
            n -= size;
            if c == clear {
                (size, next, old) = (min + 1, clear + 2, usize::MAX);
                continue;
            }
            if c == clear + 1 || o.len() >= total {
                return Ok(o);
            }
            if old == usize::MAX {
                o.push(first[c.min(4095)]);
                old = c;
                continue;
            }
            if next < 4096 {
                prev[next] = old as u16;
                first[next] = first[old];
                last[next] = if c == next { first[old] } else { first[c] };
                len[next] = len[old] + 1;
            }
            if c > next || c > 4095 {
                return Err(BAD);
            }
            let l = len[c] as usize;
            let at = o.len();
            o.resize(at + l, 0);
            let mut k = c;
            for i in (0..l).rev() {
                o[at + i] = last[k];
                k = prev[k] as usize;
            }
            old = c;
            if next < 4096 {
                next += 1;
                if next == 1 << size && size < 12 {
                    size += 1;
                }
            }
        }
    }
    Ok(o)
}
fn bmp(d: &[u8]) -> R<Image> {
    let u = |p: usize| d.get(p..p + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).ok_or(BAD);
    let (off, w, h0, bits, comp) = (u(10)? as usize, u(18)? as i32, u(22)? as i32, u(26)? >> 16, u(30)?);
    let (w, h) = (w as usize, h0.unsigned_abs() as usize);
    if w == 0 || h == 0 || w > 30000 || h > 30000 || w * h > MAX || !matches!(bits, 8 | 24 | 32) || !matches!(comp, 0 | 3) {
        return Err("format BMP nesuportat");
    }
    let (pal, st, mut im) = (14 + u(14)? as usize, (w * bits as usize).div_ceil(32) * 4, Image::new(w, h));
    for y in 0..h {
        let row = d.get(off + st * if h0 > 0 { h - 1 - y } else { y }..).ok_or(BAD)?;
        for x in 0..w {
            let k = bits as usize / 8;
            let c = row.get(x * k..x * k + k).ok_or(BAD)?;
            let c = if bits == 8 { d.get(pal + c[0] as usize * 4..pal + c[0] as usize * 4 + 3).ok_or(BAD)? } else { c };
            im.px[y * w + x] = pre(c[2], c[1], c[0], 255);
        }
    }
    Ok(im)
}

/// Scrie un PNG necomprimat (capturi pentru teste).
#[cfg(test)]
pub fn write_png(w: usize, h: usize, px: &[u32]) -> Vec<u8> {
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 })).collect();
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |t: &[u8], d: &[u8]| {
        o.extend((d.len() as u32).to_be_bytes());
        let at = o.len();
        o.extend(t);
        o.extend(d);
        let c = !o[at..].iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 255) as usize] ^ (c >> 8));
        o.extend(c.to_be_bytes());
    };
    let mut hd = Vec::new();
    hd.extend((w as u32).to_be_bytes());
    hd.extend((h as u32).to_be_bytes());
    hd.extend([8, 2, 0, 0, 0]);
    chunk(b"IHDR", &hd);
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        px[y * w..(y + 1) * w].iter().for_each(|p| raw.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    }
    let mut z = vec![0x78, 1];
    let mut it = raw.chunks(65535).peekable();
    while let Some(c) = it.next() {
        z.push(it.peek().is_none() as u8);
        z.extend((c.len() as u16).to_le_bytes());
        z.extend((!(c.len() as u16)).to_le_bytes());
        z.extend(c);
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), x| { let a = (a + *x as u32) % 65521; (a, (b + a) % 65521) });
    z.extend((b << 16 | a).to_be_bytes());
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_round() {
        let px: Vec<u32> = (0..35u32).map(|i| 0xff000000 | i * 0x030507).collect();
        let im = decode(&write_png(7, 5, &px)).unwrap();
        assert_eq!((im.w, im.h, im.px), (7, 5, px));
        assert!(decode(b"\x89PNG....").is_err());
        assert!(decode(&[0xff, 0xd8, 0xff, 0xda, 0, 9]).is_err());
    }
    /// Comparat cu ImageMagick: tests/test_native.sh pune aici imaginile.
    #[test]
    fn samples() {
        let dir = match std::env::var("SCRIPTORA_IMAGES") { Ok(d) => d, _ => return };
        let truth = std::fs::read(format!("{}/ref.rgb", dir)).unwrap();
        for f in ["base.jpg", "prog.jpg", "gray.jpg", "full.jpg", "pal.png", "inter.png", "rgba.png", "a.gif", "a.bmp", "restart.jpg"] {
            let im = decode(&std::fs::read(format!("{}/{}", dir, f)).unwrap()).unwrap_or_else(|e| panic!("{}: {}", f, e));
            assert_eq!(im.w * im.h * 3, truth.len(), "{}", f);
            let gray = f.starts_with("gray");
            let e: f64 = im.px.iter().zip(truth.chunks(3)).map(|(p, t)| {
                let t: [f64; 3] = if gray { let l = 0.299 * t[0] as f64 + 0.587 * t[1] as f64 + 0.114 * t[2] as f64; [l; 3] } else { [t[0] as f64, t[1] as f64, t[2] as f64] };
                ((p >> 16 & 255) as f64 - t[0]).abs() + ((p >> 8 & 255) as f64 - t[1]).abs() + ((p & 255) as f64 - t[2]).abs()
            }).sum::<f64>() / truth.len() as f64;
            println!("{} {:.2}", f, e);
            assert!(e < 6.0, "{} diferă: {}", f, e);
        }
    }
}
