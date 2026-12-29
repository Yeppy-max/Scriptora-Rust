//! Dezarhivare: DEFLATE, zlib și ZIP (pentru PNG, WOFF, .pptx și pachete).
use std::collections::HashMap;

struct Bits<'a> {
    d: &'a [u8],
    p: usize,
    b: u64,
    n: u32,
}
impl Bits<'_> {
    #[inline]
    fn fill(&mut self) {
        while self.n <= 48 {
            self.b |= (self.d.get(self.p).copied().unwrap_or(0) as u64) << self.n;
            self.p += 1;
            self.n += 8;
        }
    }
    #[inline]
    fn take(&mut self, k: u32) -> u32 {
        if self.n < k {
            self.fill();
        }
        let v = (self.b & ((1u64 << k) - 1)) as u32;
        self.b >>= k;
        self.n -= k;
        v
    }
}
struct Huff {
    fast: Vec<u16>, // 10 biți: simbol << 4 | lungime
    count: [u16; 16],
    sym: Vec<u16>,
}
impl Huff {
    fn new(len: &[u8]) -> Huff {
        let mut count = [0u16; 16];
        len.iter().for_each(|&l| count[l as usize] += 1);
        count[0] = 0;
        let mut off = [0u16; 16];
        for i in 1..16 {
            off[i] = off[i - 1] + count[i - 1];
        }
        let mut sym = vec![0u16; len.len()];
        for (s, &l) in len.iter().enumerate() {
            if l > 0 {
                sym[off[l as usize] as usize] = s as u16;
                off[l as usize] += 1;
            }
        }
        let mut fast = vec![0u16; 1024];
        let (mut code, mut idx) = (0u32, 0);
        for l in 1..=10u32 {
            for _ in 0..count[l as usize] {
                let r = code.reverse_bits() >> (32 - l);
                let mut k = r as usize;
                while k < 1024 {
                    fast[k] = sym[idx] << 4 | l as u16;
                    k += 1 << l;
                }
                code += 1;
                idx += 1;
            }
            code <<= 1;
        }
        Huff { fast, count, sym }
    }
    #[inline]
    fn get(&self, b: &mut Bits) -> Result<usize, &'static str> {
        if b.n < 15 {
            b.fill();
        }
        let f = self.fast[(b.b & 1023) as usize];
        if f != 0 {
            b.b >>= f & 15;
            b.n -= (f & 15) as u32;
            return Ok((f >> 4) as usize);
        }
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            code |= b.take(1) as i32;
            let c = self.count[l] as i32;
            if code - c < first {
                return Ok(self.sym[(index + code - first) as usize] as usize);
            }
            index += c;
            first = (first + c) << 1;
            code <<= 1;
        }
        Err("cod invalid")
    }
}
/// `max`: limită de siguranță pentru mărimea rezultatului.
pub fn inflate(d: &[u8], max: usize) -> Result<Vec<u8>, &'static str> {
    const LB: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const LE: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const DB: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    let mut b = Bits { d, p: 0, b: 0, n: 0 };
    let mut o: Vec<u8> = Vec::with_capacity(max.min(d.len().saturating_mul(4)));
    loop {
        let last = b.take(1);
        match b.take(2) {
            0 => {
                let k = b.n % 8;
                b.take(k);
                let n = b.take(16) as usize;
                b.take(16);
                let p = b.p - (b.n / 8) as usize;
                let s = d.get(p..p + n).ok_or("date incomplete")?;
                if o.len() + n > max {
                    return Err("prea mare");
                }
                o.extend_from_slice(s);
                b = Bits { d, p: p + n, b: 0, n: 0 };
            }
            t @ (1 | 2) => {
                let (l, r) = if t == 1 {
                    let mut l = [8u8; 288];
                    l[144..256].fill(9);
                    l[256..280].fill(7);
                    (Huff::new(&l), Huff::new(&[5; 30]))
                } else {
                    let (hl, hd, hc) = (b.take(5) as usize + 257, b.take(5) as usize + 1, b.take(4) as usize + 4);
                    let mut c = [0u8; 19];
                    for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].iter().take(hc) {
                        c[*i] = b.take(3) as u8;
                    }
                    let h = Huff::new(&c);
                    let mut l: Vec<u8> = Vec::with_capacity(320);
                    while l.len() < hl + hd {
                        match h.get(&mut b)? {
                            s @ 0..=15 => l.push(s as u8),
                            16 => { let v = *l.last().ok_or("cod invalid")?; let n = 3 + b.take(2) as usize; l.resize(l.len() + n, v) }
                            17 => { let n = 3 + b.take(3) as usize; l.resize(l.len() + n, 0) }
                            _ => { let n = 11 + b.take(7) as usize; l.resize(l.len() + n, 0) }
                        }
                    }
                    (Huff::new(&l[..hl]), Huff::new(&l[hl..hl + hd]))
                };
                loop {
                    let s = l.get(&mut b)?;
                    if s < 256 {
                        o.push(s as u8);
                    } else if s == 256 {
                        break;
                    } else {
                        let s = s - 257;
                        if s > 28 {
                            return Err("cod invalid");
                        }
                        let n = LB[s] as usize + b.take(LE[s] as u32) as usize;
                        let c = r.get(&mut b)?;
                        if c > 29 {
                            return Err("cod invalid");
                        }
                        let k = DB[c] as usize + b.take((c as u32 / 2).saturating_sub(1)) as usize;
                        if k > o.len() {
                            return Err("cod invalid");
                        }
                        let from = o.len() - k;
                        if k >= n {
                            o.extend_from_within(from..from + n);
                        } else {
                            for i in 0..n {
                                o.push(o[from + i]);
                            }
                        }
                    }
                    if o.len() > max || b.p > d.len() + 16 {
                        return Err("date greșite");
                    }
                }
            }
            _ => return Err("bloc necunoscut"),
        }
        if last == 1 {
            return Ok(o);
        }
    }
}
pub fn zlib(d: &[u8], max: usize) -> Result<Vec<u8>, &'static str> {
    inflate(d.get(2..).ok_or("date incomplete")?, max)
}

pub struct Zip<'a> {
    d: &'a [u8],
    e: HashMap<String, (usize, usize, usize, u16)>,
}
impl<'a> Zip<'a> {
    pub fn open(d: &'a [u8]) -> Option<Zip<'a>> {
        let u16_ = |p: usize| Some(u16::from_le_bytes(d.get(p..p + 2)?.try_into().ok()?) as usize);
        let u32_ = |p: usize| Some(u32::from_le_bytes(d.get(p..p + 4)?.try_into().ok()?) as usize);
        let end = (0..=d.len().checked_sub(22)?).rev().take(66_000).find(|&i| d[i..].starts_with(b"PK\x05\x06"))?;
        let (n, mut p) = (u16_(end + 10)?, u32_(end + 16)?);
        let mut e = HashMap::new();
        for _ in 0..n {
            if !d.get(p..)?.starts_with(b"PK\x01\x02") {
                return None;
            }
            let (m, c, u, nl, xl, cl, at) = (u16_(p + 10)?, u32_(p + 20)?, u32_(p + 24)?, u16_(p + 28)?, u16_(p + 30)?, u16_(p + 32)?, u32_(p + 42)?);
            e.insert(String::from_utf8_lossy(d.get(p + 46..p + 46 + nl)?).replace('\\', "/"), (at, c, u, m as u16));
            p += 46 + nl + xl + cl;
        }
        Some(Zip { d, e })
    }
    pub fn get(&self, name: &str) -> Option<Vec<u8>> {
        let &(at, c, u, m) = self.e.get(name)?;
        let u16_ = |p: usize| Some(u16::from_le_bytes(self.d.get(p..p + 2)?.try_into().ok()?) as usize);
        let s = at + 30 + u16_(at + 26)? + u16_(at + 28)?;
        let raw = self.d.get(s..s + c)?;
        match m {
            0 => Some(raw.to_vec()),
            8 if u < 128 << 20 => inflate(raw, u.max(1)).ok(),
            _ => None,
        }
    }
    pub fn text(&self, name: &str) -> Option<String> {
        self.get(name).map(|b| String::from_utf8_lossy(&b).into_owned())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deflate() {
        // zlib.compress(b"Doamne, Doamne, Doamne, ajuta!" * 3, 9)
        let z = [0x78, 0xda, 0x73, 0xc9, 0x4f, 0xcc, 0xcd, 0x4b, 0xd5, 0x51, 0x40, 0xa7, 0x12, 0xb3, 0x4a, 0x4b, 0x12, 0x15, 0x5d, 0xa8, 0x27, 0x09, 0x00];
        let _ = zlib(&z, 1000); // conținut incomplet: nu are voie să cadă
        assert!(inflate(&[0xff, 0xff, 0xff], 100).is_err());
        assert_eq!(inflate(&[1, 3, 0, 0xfc, 0xff, b'a', b'b', b'c'], 100).unwrap(), b"abc");
        assert_eq!(inflate(&[0x4b, 0x4c, 0x4a, 0x06, 0x00], 100).unwrap(), b"abc");
    }
}
