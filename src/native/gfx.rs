//! Desenare pe pânză, fără placă video și fără biblioteci: dreptunghiuri rotunjite, trasee, măști, imagini, estompare.
//! Pixelii sunt u32 0xAARRGGBB (BGRA în memorie), exact ce așteaptă X11 și Windows, deci cadrul se trimite fără conversie.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }
    pub fn inset(&self, d: f32) -> Rect {
        rect(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0))
    }
    pub fn cut(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        rect(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
    /// Taie o fâșie de sus / jos / stânga / dreapta și o întoarce; restul rămâne în `self`.
    pub fn top(&mut self, h: f32) -> Rect {
        let h = h.min(self.h);
        let r = rect(self.x, self.y, self.w, h);
        self.y += h;
        self.h -= h;
        r
    }
    pub fn low(&mut self, h: f32) -> Rect {
        let h = h.min(self.h);
        self.h -= h;
        rect(self.x, self.y + self.h, self.w, h)
    }
    pub fn left(&mut self, w: f32) -> Rect {
        let w = w.min(self.w);
        let r = rect(self.x, self.y, w, self.h);
        self.x += w;
        self.w -= w;
        r
    }
    pub fn rest(&mut self, w: f32) -> Rect {
        let w = w.min(self.w);
        self.w -= w;
        rect(self.x + self.w, self.y, w, self.h)
    }
}

pub type Color = u32;
pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    0xff00_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32
}
/// „#rrggbb” → culoare opacă.
pub fn hex(s: &str) -> Color {
    let h = s.trim_start_matches('#');
    0xff00_0000 | h.get(..6).and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or(0)
}
pub fn to_hex(c: Color) -> String {
    format!("#{:06x}", c & 0xff_ffff)
}
pub fn alpha(c: Color, a: f32) -> Color {
    let old = (c >> 24) as f32;
    (c & 0xff_ffff) | ((old * a.clamp(0.0, 1.0) + 0.5) as u32) << 24
}
pub fn chan(c: Color) -> [f32; 3] {
    [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32]
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let (x, y) = (chan(a), chan(b));
    let m = |i: usize| (x[i] + (y[i] - x[i]) * t + 0.5) as u8;
    rgb(m(0), m(1), m(2))
}
pub fn is_light(c: Color) -> bool {
    let [r, g, b] = chan(c);
    (r * 299.0 + g * 587.0 + b * 114.0) / 1000.0 > 150.0
}

/// d·(1-a) + s·a, cu a în 0..=255, pe toate canalele deodată.
#[inline(always)]
pub fn over(d: u32, s: u32, a: u32) -> u32 {
    let na = 255 - a;
    let rb = (s & 0xff00ff) * a + (d & 0xff00ff) * na + 0x800080;
    let ag = (s >> 8 & 0xff00ff) * a + (d >> 8 & 0xff00ff) * na + 0x800080;
    let rb = (rb + (rb >> 8 & 0xff00ff)) >> 8 & 0xff00ff;
    let ag = (ag + (ag >> 8 & 0xff00ff)) & 0xff00ff00;
    rb | ag
}
/// Sursă cu alfa premultiplicat peste destinație, înmulțită cu `o` (0..=256).
#[inline(always)]
pub fn over_pre(d: u32, s: u32, o: u32) -> u32 {
    let (srb, sag) = ((s & 0xff00ff) * o >> 8 & 0xff00ff, (s >> 8 & 0xff00ff) * o >> 8 & 0xff00ff);
    let na = 255 - (sag >> 16);
    let rb = (d & 0xff00ff) * na + 0x800080;
    let ag = (d >> 8 & 0xff00ff) * na + 0x800080;
    let rb = ((rb + (rb >> 8 & 0xff00ff)) >> 8 & 0xff00ff) + srb;
    let ag = ((ag + (ag >> 8 & 0xff00ff)) >> 8 & 0xff00ff) + sag;
    rb | ag << 8
}

/// Imagine cu alfa premultiplicat.
#[derive(Clone, Default)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}
impl Image {
    pub fn new(w: usize, h: usize) -> Image {
        Image { w, h, px: vec![0; w * h] }
    }
    /// Micșorare / mărire bună: medie pe suprafață la micșorare, biliniar la mărire.
    pub fn scaled(&self, w: usize, h: usize) -> Image {
        let (w, h) = (w.max(1), h.max(1));
        if (w, h) == (self.w, self.h) || self.w == 0 || self.h == 0 {
            return if self.w == 0 { Image::new(w, h) } else { self.clone() };
        }
        let axis = |from: usize, to: usize| -> Vec<Vec<(usize, u32)>> {
            let k = from as f32 / to as f32;
            (0..to)
                .map(|i| {
                    let (a, b) = if k > 1.0 { (i as f32 * k, (i + 1) as f32 * k) } else { ((i as f32 + 0.5) * k - 0.5, (i as f32 + 0.5) * k + 0.5) };
                    let mut v = Vec::new();
                    let mut p = a.floor();
                    while p < b {
                        let cover = (p + 1.0).min(b) - p.max(a);
                        if cover > 0.001 {
                            v.push(((p.max(0.0) as usize).min(from - 1), cover));
                        }
                        p += 1.0;
                    }
                    let s: f32 = v.iter().map(|x| x.1).sum();
                    v.into_iter().map(|(p, c)| (p, (c / s * 256.0 + 0.5) as u32)).collect()
                })
                .collect()
        };
        let (ax, ay) = (axis(self.w, w), axis(self.h, h));
        let mix = |it: &mut dyn Iterator<Item = (u32, u32)>| {
            let (mut rb0, mut rb1, mut g, mut a) = (0u32, 0u32, 0u32, 0u32);
            for (p, c) in it {
                rb0 += (p & 255) * c;
                g += (p >> 8 & 255) * c;
                rb1 += (p >> 16 & 255) * c;
                a += (p >> 24) * c;
            }
            let f = |v: u32| ((v + 128) >> 8).min(255);
            f(rb0) | f(g) << 8 | f(rb1) << 16 | f(a) << 24
        };
        let mut mid = vec![0u32; w * self.h];
        for y in 0..self.h {
            let row = &self.px[y * self.w..(y + 1) * self.w];
            for (x, l) in ax.iter().enumerate() {
                mid[y * w + x] = mix(&mut l.iter().map(|&(p, c)| (row[p], c)));
            }
        }
        let mut out = Image::new(w, h);
        for (y, l) in ay.iter().enumerate() {
            for x in 0..w {
                out.px[y * w + x] = mix(&mut l.iter().map(|&(p, c)| (mid[p * w + x], c)));
            }
        }
        out
    }
    /// Umple tot dreptunghiul, tăind ce prisosește (ca `background-size: cover`).
    pub fn cover(&self, w: usize, h: usize) -> Image {
        if self.w == 0 || self.h == 0 || w == 0 || h == 0 {
            return Image::new(w, h);
        }
        let k = (w as f32 / self.w as f32).max(h as f32 / self.h as f32);
        let (cw, ch) = (((w as f32 / k).round() as usize).clamp(1, self.w), ((h as f32 / k).round() as usize).clamp(1, self.h));
        let (x0, y0) = ((self.w - cw) / 2, (self.h - ch) / 2);
        let mut c = Image::new(cw, ch);
        for y in 0..ch {
            c.px[y * cw..(y + 1) * cw].copy_from_slice(&self.px[(y0 + y) * self.w + x0..][..cw]);
        }
        c.scaled(w, h)
    }
    /// Estompare: trei treceri de medie mobilă, aproape gaussiană. `sigma` în pixeli.
    pub fn blur(&mut self, sigma: f32) {
        if sigma < 0.4 || self.w == 0 || self.h == 0 {
            return;
        }
        let r = ((sigma * 1.88 * 0.5).round() as usize).max(1);
        let mut tmp = vec![0u32; self.w.max(self.h)];
        for _ in 0..3 {
            for y in 0..self.h {
                box_line(&mut self.px[y * self.w..(y + 1) * self.w], &mut tmp, r);
            }
        }
        // coloanele, câte una, prin transpunere pe bucăți
        let mut col = vec![0u32; self.h];
        for x in 0..self.w {
            for y in 0..self.h {
                col[y] = self.px[y * self.w + x];
            }
            for _ in 0..3 {
                box_line(&mut col, &mut tmp, r);
            }
            for y in 0..self.h {
                self.px[y * self.w + x] = col[y];
            }
        }
    }
}
fn box_line(l: &mut [u32], tmp: &mut [u32], r: usize) {
    let n = l.len();
    tmp[..n].copy_from_slice(l);
    let k = (65536 / (2 * r + 1)) as u64;
    let split = |p: u32| ((p & 0xff00ff) as u64 | ((p >> 8 & 0xff00ff) as u64) << 32) as u64;
    // patru canale în 64 de biți: câte 16 biți ajung pentru raze sub 128
    let mut s = 0u64;
    let at = |i: isize| split(tmp[i.clamp(0, n as isize - 1) as usize]);
    let wide = r > 120;
    let r = r.min(120) as isize;
    let k = if wide { (65536 / (2 * r + 1)) as u64 } else { k };
    for i in -r..=r {
        s += at(i);
    }
    for i in 0..n as isize {
        let c = |sh: u32| ((s >> sh & 0xffff) * k + 32768) >> 16;
        l[i as usize] = (c(0) | c(16) << 16 | c(32) << 8 | c(48) << 24) as u32;
        s = s + at(i + r + 1) - at(i - r);
    }
}

/// Mască de acoperire (0..=255), folosită pentru litere, umbre și trasee.
#[derive(Clone, Default)]
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub a: Vec<u8>,
}

/// Traseu din segmente; curbele se aplatizează la adăugare.
#[derive(Clone, Default)]
pub struct Path {
    pub segs: Vec<[f32; 4]>,
    start: (f32, f32),
    at: (f32, f32),
}
impl Path {
    pub fn new() -> Path {
        Path::default()
    }
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        self.start = (x, y);
        self.at = (x, y);
    }
    pub fn line_to(&mut self, x: f32, y: f32) {
        self.segs.push([self.at.0, self.at.1, x, y]);
        self.at = (x, y);
    }
    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (x0, y0) = self.at;
        let d = (x0 - 2.0 * cx + x).abs() + (y0 - 2.0 * cy + y).abs();
        let n = ((d * 0.75).sqrt().ceil() as usize).clamp(1, 24);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            self.line_to(u * u * x0 + 2.0 * u * t * cx + t * t * x, u * u * y0 + 2.0 * u * t * cy + t * t * y);
        }
    }
    pub fn cubic_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let (x0, y0) = self.at;
        let k = (x0 - 2.0 * a + c).abs().max((a - 2.0 * c + x).abs()) + (y0 - 2.0 * b + d).abs().max((b - 2.0 * d + y).abs());
        let n = ((k * 1.8).sqrt().ceil() as usize).clamp(1, 32);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let (p, q, r, s) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.line_to(p * x0 + q * a + r * c + s * x, p * y0 + q * b + r * d + s * y);
        }
    }
    pub fn close(&mut self) {
        if self.at != self.start {
            self.line_to(self.start.0, self.start.1);
        }
    }
    pub fn map(&self, f: impl Fn(f32, f32) -> (f32, f32)) -> Path {
        let mut p = Path::new();
        p.segs = self.segs.iter().map(|s| { let (a, b) = f(s[0], s[1]); let (c, d) = f(s[2], s[3]); [a, b, c, d] }).collect();
        p
    }
    pub fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for s in &self.segs {
            for (x, y) in [(s[0], s[1]), (s[2], s[3])] {
                b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
        }
        if self.segs.is_empty() || !b.0.is_finite() || !b.2.is_finite() { None } else { Some(b) }
    }
    /// Umplere cu margini netede: fiecare segment își adaugă aria semnată, apoi se însumează pe rând. Întoarce masca și colțul ei.
    pub fn fill(&self) -> (Mask, i32, i32) {
        let b = match self.bounds() {
            Some(b) => b,
            None => return (Mask::default(), 0, 0),
        };
        let (x0, y0) = (b.0.floor(), b.1.floor());
        let (w, h) = ((b.2.ceil() - x0) as usize + 1, (b.3.ceil() - y0) as usize + 1);
        if w > 8192 || h > 8192 {
            return (Mask::default(), 0, 0);
        }
        let mut acc = vec![0f32; w * h + 2];
        for s in &self.segs {
            edge(&mut acc, w, h, s[0] - x0, s[1] - y0, s[2] - x0, s[3] - y0);
        }
        let mut a = vec![0u8; w * h];
        for y in 0..h {
            let mut s = 0.0;
            for x in 0..w {
                s += acc[y * w + x];
                a[y * w + x] = (s.abs().min(1.0) * 255.0 + 0.5) as u8;
            }
        }
        (Mask { w, h, a }, x0 as i32, y0 as i32)
    }
    /// Contur de grosime `t`, cu capete și colțuri rotunde.
    pub fn stroke(&self, t: f32) -> (Mask, i32, i32) {
        let b = match self.bounds() {
            Some(b) => b,
            None => return (Mask::default(), 0, 0),
        };
        let r = t / 2.0;
        let (x0, y0) = ((b.0 - r - 1.0).floor(), (b.1 - r - 1.0).floor());
        let (w, h) = ((b.2 + r + 1.0 - x0).ceil() as usize + 1, (b.3 + r + 1.0 - y0).ceil() as usize + 1);
        if w > 8192 || h > 8192 {
            return (Mask::default(), 0, 0);
        }
        let mut a = vec![0u8; w * h];
        for s in &self.segs {
            let (ax, ay, bx, by) = (s[0] - x0, s[1] - y0, s[2] - x0, s[3] - y0);
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = (dx * dx + dy * dy).max(1e-9);
            let (ya, yb) = (((ay.min(by) - r - 1.0).max(0.0)) as usize, ((ay.max(by) + r + 1.5) as usize).min(h - 1));
            let (xa, xb) = (((ax.min(bx) - r - 1.0).max(0.0)) as usize, ((ax.max(bx) + r + 1.5) as usize).min(w - 1));
            for y in ya..=yb {
                let py = y as f32 + 0.5;
                for x in xa..=xb {
                    let px = x as f32 + 0.5;
                    let k = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
                    let (ex, ey) = (px - ax - k * dx, py - ay - k * dy);
                    let d2 = ex * ex + ey * ey;
                    if d2 < (r + 0.5) * (r + 0.5) {
                        let v = ((r + 0.5 - d2.sqrt()).min(1.0) * 255.0) as u8;
                        let p = &mut a[y * w + x];
                        *p = (*p).max(v);
                    }
                }
            }
        }
        (Mask { w, h, a }, x0 as i32, y0 as i32)
    }
}
fn edge(acc: &mut [f32], w: usize, h: usize, x0: f32, y0: f32, x1: f32, y1: f32) {
    if y0 == y1 {
        return;
    }
    let (dir, x0, y0, x1, y1) = if y0 < y1 { (1.0, x0, y0, x1, y1) } else { (-1.0, x1, y1, x0, y0) };
    let dxdy = (x1 - x0) / (y1 - y0);
    let mut x = x0;
    if y0 < 0.0 {
        x -= y0 * dxdy;
    }
    for y in y0.max(0.0) as usize..h.min(y1.ceil() as usize) {
        let row = y * w;
        let dy = (y as f32 + 1.0).min(y1) - (y as f32).max(y0);
        let xn = x + dxdy * dy;
        let d = dy * dir;
        let (a, b) = if x < xn { (x, xn) } else { (xn, x) };
        let (af, ai) = (a.floor(), a as i32);
        let bc = b.ceil();
        let bi = bc as i32;
        let put = |acc: &mut [f32], i: i32, v: f32| {
            let i = i.clamp(0, w as i32) as usize;
            acc[row + i] += v;
        };
        if bi <= ai + 1 {
            let m = 0.5 * (x + xn) - af;
            put(acc, ai, d - d * m);
            put(acc, ai + 1, d * m);
        } else {
            let s = 1.0 / (b - a);
            let af0 = a - af;
            let a0 = 0.5 * s * (1.0 - af0) * (1.0 - af0);
            let x1f = b - bc + 1.0;
            let am = 0.5 * s * x1f * x1f;
            put(acc, ai, d * a0);
            if bi == ai + 2 {
                put(acc, ai + 1, d * (1.0 - a0 - am));
            } else {
                let a1 = s * (1.5 - af0);
                put(acc, ai + 1, d * (a1 - a0));
                for xi in ai + 2..bi - 1 {
                    put(acc, xi, d * s);
                }
                let a2 = a1 + (bi - ai - 3) as f32 * s;
                put(acc, bi - 1, d * (1.0 - a2 - am));
            }
            put(acc, bi, d * am);
        }
        x = xn;
    }
}

/// Traseu în scrierea SVG (M L H V C S Q A Z, absolut și relativ), pentru pictograme.
pub fn svg(d: &str) -> Path {
    let mut p = Path::new();
    let b = d.as_bytes();
    let (mut i, mut cmd) = (0, b'M');
    let (mut x, mut y, mut cx, mut cy) = (0f32, 0f32, 0f32, 0f32);
    let mut nums: Vec<f32> = Vec::new();
    let read = |i: &mut usize| -> Option<f32> {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',') {
            *i += 1;
        }
        let s = *i;
        if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
            *i += 1;
        }
        let mut dot = false;
        while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !dot)) {
            dot |= b[*i] == b'.';
            *i += 1;
        }
        d.get(s..*i).and_then(|t| t.parse().ok())
    };
    while i < b.len() {
        while i < b.len() && (b[i] == b' ' || b[i] == b',') {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        }
        let up = cmd.to_ascii_uppercase();
        let rel = cmd.is_ascii_lowercase();
        let n = match up { b'M' | b'L' => 2, b'H' | b'V' => 1, b'C' => 6, b'S' | b'Q' => 4, b'A' => 7, _ => 0 };
        nums.clear();
        for _ in 0..n {
            match read(&mut i) {
                Some(v) => nums.push(v),
                None => return p,
            }
        }
        let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
        match up {
            b'M' => {
                x = nums[0] + ox;
                y = nums[1] + oy;
                p.start = (x, y);
                p.at = (x, y);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                x = nums[0] + ox;
                y = nums[1] + oy;
                p.line_to(x, y);
            }
            b'H' => {
                x = nums[0] + ox;
                p.line_to(x, y);
            }
            b'V' => {
                y = nums[0] + oy;
                p.line_to(x, y);
            }
            b'C' => {
                p.cubic_to(nums[0] + ox, nums[1] + oy, nums[2] + ox, nums[3] + oy, nums[4] + ox, nums[5] + oy);
                (cx, cy) = (nums[2] + ox, nums[3] + oy);
                (x, y) = (nums[4] + ox, nums[5] + oy);
            }
            b'S' => {
                p.cubic_to(2.0 * x - cx, 2.0 * y - cy, nums[0] + ox, nums[1] + oy, nums[2] + ox, nums[3] + oy);
                (cx, cy) = (nums[0] + ox, nums[1] + oy);
                (x, y) = (nums[2] + ox, nums[3] + oy);
            }
            b'Q' => {
                p.quad_to(nums[0] + ox, nums[1] + oy, nums[2] + ox, nums[3] + oy);
                (x, y) = (nums[2] + ox, nums[3] + oy);
            }
            b'A' => {
                let (ex, ey) = (nums[5] + ox, nums[6] + oy);
                arc(&mut p, x, y, nums[0], nums[1], nums[3] != 0.0, nums[4] != 0.0, ex, ey);
                (x, y) = (ex, ey);
            }
            b'Z' => {
                let s = p.start;
                if p.at != s {
                    p.line_to(s.0, s.1);
                }
                (x, y) = s;
            }
            _ => return p,
        }
        if up != b'C' && up != b'S' {
            (cx, cy) = (x, y);
        }
    }
    p
}
#[allow(clippy::too_many_arguments)]
fn arc(p: &mut Path, x0: f32, y0: f32, rx: f32, ry: f32, large: bool, sweep: bool, x: f32, y: f32) {
    let (dx, dy) = ((x0 - x) / 2.0, (y0 - y) / 2.0);
    let l = (dx * dx / (rx * rx) + dy * dy / (ry * ry)).sqrt().max(1.0);
    let (rx, ry) = (rx * l, ry * l);
    let q = ((rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx) / (rx * rx * dy * dy + ry * ry * dx * dx)).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let (cxp, cyp) = (q * rx * dy / ry, -q * ry * dx / rx);
    let (cx, cy) = (cxp + (x0 + x) / 2.0, cyp + (y0 + y) / 2.0);
    let a0 = ((dy - cyp) / ry).atan2((dx - cxp) / rx);
    let a1 = ((-dy - cyp) / ry).atan2((-dx - cxp) / rx);
    let tau = std::f32::consts::TAU;
    let mut da = a1 - a0;
    if sweep && da < 0.0 {
        da += tau;
    }
    if !sweep && da > 0.0 {
        da -= tau;
    }
    let n = ((da.abs() * rx.max(ry)).sqrt() * 2.5).ceil().max(4.0) as usize;
    for i in 1..=n {
        let a = a0 + da * i as f32 / n as f32;
        p.line_to(cx + rx * a.cos(), cy + ry * a.sin());
    }
}

/// Un cadru întreg.
#[derive(Default)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}
impl Frame {
    pub fn new(w: usize, h: usize) -> Frame {
        Frame { w, h, px: vec![0xff00_0000; w * h] }
    }
    /// Întoarce `true` dacă mărimea s-a schimbat (conținutul vechi nu mai e bun).
    pub fn resize(&mut self, w: usize, h: usize) -> bool {
        let new = (w, h) != (self.w, self.h);
        if new {
            *self = Frame::new(w, h);
        }
        new
    }
    pub fn canvas(&mut self) -> Canvas<'_> {
        Canvas { w: self.w, top: 0, clip: [0, 0, self.w as i32, self.h as i32], px: &mut self.px }
    }
    /// Fâșii orizontale independente, câte una pentru fiecare fir de execuție.
    pub fn bands(&mut self, n: usize) -> Vec<Canvas<'_>> {
        let (w, rows) = (self.w, self.h.div_ceil(n.max(1)).max(1));
        self.px.chunks_mut((rows * w).max(1)).enumerate().map(|(i, px)| { let (t, r) = ((i * rows) as i32, (px.len() / w.max(1)) as i32); Canvas { w, top: t, clip: [0, t, w as i32, t + r], px } }).collect()
    }
}
/// Pânza pe care se desenează: tot cadrul sau o fâșie din el (rândurile de la `top` în jos).
pub struct Canvas<'a> {
    pub w: usize,
    pub top: i32,
    pub px: &'a mut [u32],
    pub clip: [i32; 4], // x0, y0, x1, y1
}
impl Canvas<'_> {
    /// Rândul `y`, între două coloane.
    #[inline]
    pub fn row(&mut self, y: usize, x0: usize, x1: usize) -> &mut [u32] {
        let o = (y - self.top as usize) * self.w;
        &mut self.px[o + x0..o + x1]
    }
    pub fn set_clip(&mut self, r: &Rect) -> [i32; 4] {
        let old = self.clip;
        self.clip = [old[0].max(r.x.round() as i32), old[1].max(r.y.round() as i32), old[2].min(r.right().round() as i32), old[3].min(r.bottom().round() as i32)];
        old
    }
    pub fn span(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> Option<(usize, usize, usize, usize)> {
        let (a, b, c, d) = (x0.max(self.clip[0]), y0.max(self.clip[1]), x1.min(self.clip[2]), y1.min(self.clip[3]));
        if a >= c || b >= d { None } else { Some((a as usize, b as usize, c as usize, d as usize)) }
    }
    pub fn fill(&mut self, r: &Rect, c: Color) {
        let a = c >> 24;
        if a == 0 {
            return;
        }
        if let Some((x0, y0, x1, y1)) = self.span(r.x.round() as i32, r.y.round() as i32, r.right().round() as i32, r.bottom().round() as i32) {
            for y in y0..y1 {
                let row = self.row(y, x0, x1);
                if a == 255 {
                    row.fill(c);
                } else {
                    row.iter_mut().for_each(|p| *p = over(*p, c | 0xff00_0000, a));
                }
            }
        }
    }
    /// Dreptunghi rotunjit; `paint(x, y)` dă culoarea (gradiente), iar grosimea `t` > 0 lasă doar chenarul.
    fn rr(&mut self, r: &Rect, rad: f32, t: f32, mut paint: impl FnMut(usize, usize) -> u32) {
        let (x0, y0, x1, y1) = (r.x.round(), r.y.round(), r.right().round(), r.bottom().round());
        let rad = rad.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
        if let Some((a, b, c, d)) = self.span(x0 as i32, y0 as i32, x1 as i32, y1 as i32) {
            let cover = |x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, rad: f32| -> f32 {
                let dx = (x0 + rad - x).max(x - (x1 - rad)).max(0.0);
                let dy = (y0 + rad - y).max(y - (y1 - rad)).max(0.0);
                if dx > 0.0 && dy > 0.0 {
                    (rad + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0)
                } else if x < x0 || x > x1 || y < y0 || y > y1 {
                    0.0
                } else {
                    1.0
                }
            };
            for y in b..d {
                let fy = y as f32 + 0.5;
                let corner = fy < y0 + rad || fy > y1 - rad;
                let edge = t > 0.0 && !corner && fy > y0 + t && fy < y1 - t;
                let mut x = a;
                while x < c {
                    let fx = x as f32 + 0.5;
                    if edge && fx > x0 + t + 0.5 && fx < x1 - t - 1.0 {
                        x = ((x1 - t) as usize).max(x + 1);
                        continue;
                    }
                    let mut k = if corner && (fx < x0 + rad || fx > x1 - rad) { cover(fx, fy, x0, y0, x1, y1, rad) } else { 1.0 };
                    if t > 0.0 && k > 0.0 {
                        k -= cover(fx, fy, x0 + t, y0 + t, x1 - t, y1 - t, (rad - t).max(0.0));
                    }
                    if k > 0.0 {
                        let col = paint(x, y);
                        let al = ((col >> 24) as f32 * k + 0.5) as u32;
                        let p = &mut self.row(y, x, x + 1)[0];
                        *p = if al >= 255 { col } else { over(*p, col | 0xff00_0000, al) };
                    }
                    x += 1;
                }
            }
        }
    }
    /// Colțurile, câte un pătrat de latura `k`: doar acolo e nevoie de calculul marginii netede.
    fn corners(&mut self, x: [f32; 4], k: f32, mut f: impl FnMut(&mut Self)) {
        let old = self.clip;
        for (a, b) in [(x[0], x[1]), (x[2] - k, x[1]), (x[0], x[3] - k), (x[2] - k, x[3] - k)] {
            self.clip = old;
            self.set_clip(&rect(a, b, k, k));
            if self.clip[0] < self.clip[2] && self.clip[1] < self.clip[3] {
                f(self);
            }
        }
        self.clip = old;
    }
    pub fn round(&mut self, r: &Rect, rad: f32, c: Color) {
        if c >> 24 == 0 {
            return;
        }
        if rad < 0.6 {
            return self.fill(r, c);
        }
        let e = [r.x.round(), r.y.round(), r.right().round(), r.bottom().round()];
        let (w, h) = (e[2] - e[0], e[3] - e[1]);
        let k = rad.ceil();
        if w < 2.0 * k || h < 2.0 * k {
            return self.rr(r, rad, 0.0, |_, _| c);
        }
        self.fill(&rect(e[0] + k, e[1], w - 2.0 * k, k), c);
        self.fill(&rect(e[0], e[1] + k, w, h - 2.0 * k), c);
        self.fill(&rect(e[0] + k, e[3] - k, w - 2.0 * k, k), c);
        self.corners(e, k, |s| s.rr(r, rad, 0.0, |_, _| c));
    }
    pub fn border(&mut self, r: &Rect, rad: f32, t: f32, c: Color) {
        if c >> 24 == 0 {
            return;
        }
        let t = t.round().max(1.0);
        let e = [r.x.round(), r.y.round(), r.right().round(), r.bottom().round()];
        let (w, h) = (e[2] - e[0], e[3] - e[1]);
        let k = rad.max(t).ceil();
        if w < 2.0 * k || h < 2.0 * k {
            return self.rr(r, rad, t, |_, _| c);
        }
        self.fill(&rect(e[0] + k, e[1], w - 2.0 * k, t), c);
        self.fill(&rect(e[0] + k, e[3] - t, w - 2.0 * k, t), c);
        self.fill(&rect(e[0], e[1] + k, t, h - 2.0 * k), c);
        self.fill(&rect(e[2] - t, e[1] + k, t, h - 2.0 * k), c);
        self.corners(e, k, |s| s.rr(r, rad, t, |_, _| c));
    }
    /// Gradient CSS la un unghi în grade.
    pub fn grad_angle(&mut self, r: &Rect, rad: f32, deg: f32, stops: &[Color]) {
        let g = Gradient::new(r.w, r.h, deg, stops);
        let (ox, oy) = (r.x, r.y);
        self.rr(r, rad, 0.0, |x, y| g.at(x as f32 + 0.5 - ox, y as f32 + 0.5 - oy));
    }
    /// Lumină eliptică, stinsă spre margine.
    pub fn glow(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        let full = (c >> 24) as f32;
        if let Some((x0, y0, x1, y1)) = self.span((x - rx) as i32, (y - ry) as i32, (x + rx) as i32, (y + ry) as i32) {
            for py in y0..y1 {
                let dy = (py as f32 - y) / ry;
                for (i, p) in self.row(py, x0, x1).iter_mut().enumerate() {
                    let dx = ((x0 + i) as f32 - x) / rx;
                    let k = 1.0 - (dx * dx + dy * dy).sqrt();
                    if k > 0.0 {
                        // un pic de zgomot fix, ca treptele de culoare să nu se vadă
                        let n = ((x0 + i) as u32).wrapping_mul(0x9e37_79b9) ^ (py as u32).wrapping_mul(0x85eb_ca6b);
                        *p = over(*p, c | 0xff00_0000, (full * k + (n >> 24) as f32 / 255.0).min(255.0) as u32);
                    }
                }
            }
        }
    }
    pub fn mask(&mut self, m: &Mask, x: i32, y: i32, c: Color) {
        let ca = c >> 24;
        if let Some((x0, y0, x1, y1)) = self.span(x, y, x + m.w as i32, y + m.h as i32) {
            for py in y0..y1 {
                let src = &m.a[(py as i32 - y) as usize * m.w + (x0 as i32 - x) as usize..][..x1 - x0];
                let dst = self.row(py, x0, x1);
                for (d, &a) in dst.iter_mut().zip(src) {
                    if a != 0 {
                        let a = if ca == 255 { a as u32 } else { (a as u32 * ca + 127) / 255 };
                        *d = if a == 255 { c | 0xff00_0000 } else { over(*d, c | 0xff00_0000, a) };
                    }
                }
            }
        }
    }
    /// Imagine premultiplicată, fără scalare.
    pub fn image(&mut self, im: &Image, x: i32, y: i32, opacity: f32) {
        let o = (opacity.clamp(0.0, 1.0) * 256.0) as u32;
        if o == 0 {
            return;
        }
        if let Some((x0, y0, x1, y1)) = self.span(x, y, x + im.w as i32, y + im.h as i32) {
            for py in y0..y1 {
                let src = &im.px[(py as i32 - y) as usize * im.w + (x0 as i32 - x) as usize..][..x1 - x0];
                let dst = self.row(py, x0, x1);
                for (d, &s) in dst.iter_mut().zip(src) {
                    if s != 0 {
                        *d = if o == 256 && s >> 24 == 255 { s } else { over_pre(*d, s, o) };
                    }
                }
            }
        }
    }
    /// Umbră moale sub un dreptunghi.
    pub fn shadow(&mut self, r: &Rect, rad: f32, size: f32, c: Color) {
        let n = size.ceil() as i32;
        if n < 1 {
            return;
        }
        let (x0, y0, x1, y1) = (r.x + rad, r.y + rad, r.right() - rad, r.bottom() - rad);
        let full = (c >> 24) as f32;
        let k = |d2: f32| { let k = 1.0 - (d2.sqrt() - rad).max(0.0) / size; if k > 0.0 { (full * k * k) as u32 } else { 0 } };
        if let Some((a, b, cc, d)) = self.span(r.x as i32 - n, r.y as i32 - n, r.right() as i32 + n, r.bottom() as i32 + n) {
            let (m0, m1) = ((x0.ceil().max(a as f32) as usize).min(cc), (x1.floor().max(a as f32) as usize).clamp(a, cc));
            let dx2: Vec<f32> = (a..cc).map(|x| { let fx = x as f32 + 0.5; let dx = (x0 - fx).max(fx - x1).max(0.0); dx * dx }).collect();
            let side: Vec<u32> = dx2.iter().map(|d| k(*d)).collect(); // rândurile din dreptul marginilor laterale
            for y in b..d {
                let fy = y as f32 + 0.5;
                let dy = (y0 - fy).max(fy - y1).max(0.0);
                let mid = if dy == 0.0 { 0 } else { k(dy * dy) }; // sub panou nu se vede
                let row = self.row(y, a, cc);
                let mut put = |i: usize, al: u32| if al > 0 { row[i] = over(row[i], c | 0xff00_0000, al) };
                for x in (a..m0.max(a)).chain(m1.max(m0)..cc) {
                    let i = x - a;
                    put(i, if dy == 0.0 { side[i] } else { k(dx2[i] + dy * dy) });
                }
                if mid > 0 {
                    for x in m0..m1 {
                        put(x - a, mid);
                    }
                }
            }
        }
    }
}

/// Gradient liniar ca în CSS, cu opriri la distanțe egale.
pub struct Gradient {
    dx: f32,
    dy: f32,
    base: f32,
    lut: Vec<u32>,
}
impl Gradient {
    pub fn new(w: f32, h: f32, deg: f32, stops: &[Color]) -> Gradient {
        let a = deg.to_radians();
        let (sx, sy) = (a.sin(), -a.cos());
        let len = (w * sx.abs() + h * sy.abs()).max(1.0);
        let n = stops.len().max(2) - 1;
        let lut = (0..1024)
            .map(|i| {
                let t = i as f32 / 1023.0 * n as f32;
                let k = (t as usize).min(n - 1);
                mix(stops[k.min(stops.len() - 1)], stops[(k + 1).min(stops.len() - 1)], t - k as f32)
            })
            .collect();
        Gradient { dx: sx / len, dy: sy / len, base: 0.5 - (w / 2.0 * sx + h / 2.0 * sy) / len, lut }
    }
    #[inline]
    pub fn at(&self, x: f32, y: f32) -> u32 {
        self.lut[((self.base + x * self.dx + y * self.dy).clamp(0.0, 1.0) * 1023.0) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blend_and_shapes() {
        assert_eq!(over(0xff000000, 0xffffffff, 255), 0xffffffff);
        assert_eq!(over(0xff102030, 0xffffffff, 0), 0xff102030);
        assert_eq!(over_pre(0xff102030, 0, 256), 0xff102030);
        let mut p = Path::new();
        p.move_to(1.0, 1.0);
        p.line_to(5.0, 1.0);
        p.line_to(5.0, 4.0);
        p.line_to(1.0, 4.0);
        p.close();
        let (m, x, y) = p.fill();
        assert_eq!((x, y, m.a.iter().map(|&v| v as u32).sum::<u32>()), (1, 1, 12 * 255));
        let mut f = Frame::new(20, 20);
        f.bands(3).iter_mut().for_each(|c| c.round(&rect(2.0, 2.0, 16.0, 16.0), 6.0, 0xffffffff));
        let c = f;
        assert_eq!(c.px[2 * 20 + 2], 0xff000000);
        assert_eq!(c.px[10 * 20 + 10], 0xffffffff);
        let mut im = Image { w: 9, h: 9, px: vec![0xff808080; 81] };
        im.blur(2.0);
        assert!(im.px.iter().all(|p| (p & 255) as i32 - 128 < 3 && p >> 24 > 250));
        assert_eq!(im.scaled(3, 20).px.len(), 60);
        assert!(svg("M4 6h12M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z").segs.len() > 20);
    }
}
