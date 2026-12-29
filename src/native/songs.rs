//! Cântările: împărțirea în strofe, importul din .txt și din PowerPoint (.pptx, .ppsx și formatul vechi .ppt), citit direct, fără Office.
use super::pack::Zip;
use crate::util::norm;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub body: String,
    pub dir: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    pub part: String,
    pub text: String,
}
/// Un rând gol începe un diapozitiv nou; „[Refren]” îi dă nume.
pub fn slides(body: &str) -> Vec<Slide> {
    let body = body.replace('\r', "");
    let (mut out, mut cur) = (Vec::new(), Vec::<&str>::new());
    let mut flush = |cur: &mut Vec<&str>| {
        let t = cur.join("\n");
        cur.clear();
        let t = t.trim_start_matches('\n').trim_end();
        let (part, text) = match t.strip_prefix('[').and_then(|r| r.find(']').map(|i| (&r[..i], &r[i + 1..]))) {
            Some((p, r)) if !p.is_empty() && p.chars().count() <= 40 && !p.contains('\n') => (p, r.trim_start_matches([' ', '\t']).strip_prefix('\n').unwrap_or(r.trim_start_matches([' ', '\t']))),
            _ => ("", t),
        };
        if !text.trim().is_empty() {
            out.push(Slide { part: part.into(), text: text.into() });
        }
    };
    for l in body.split('\n') {
        if l.trim().is_empty() {
            flush(&mut cur);
        } else {
            cur.push(l);
        }
    }
    flush(&mut cur);
    out
}

const CP1250: &str = "€?‚?„…†‡?‰Š‹ŚŤŽŹ?‘’“”•–—?™š›śťžź ˇ˘Ł¤Ą¦§¨©Ş«¬­®Ż°±˛ł´µ¶·¸ąş»Ľ˝ľżŔÁÂĂÄĹĆÇČÉĘËĚÍÎĎĐŃŇÓÔŐÖ×ŘŮÚŰÜÝŢßŕáâăäĺćçčéęëěíîďđńňóôőö÷řůúűüýţ˙";
/// Textele vechi pot fi în Windows-1250, nu UTF-8.
pub fn plain(b: &[u8]) -> String {
    let wide = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>());
    if let Some(r) = b.strip_prefix(&[0xff, 0xfe]) {
        return wide(r, u16::from_le_bytes);
    }
    if let Some(r) = b.strip_prefix(&[0xfe, 0xff]) {
        return wide(r, u16::from_be_bytes);
    }
    let b = b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b);
    match std::str::from_utf8(b) {
        Ok(s) => super::font::compose(s),
        Err(_) => {
            let t: Vec<char> = CP1250.chars().collect();
            // „ş” și „ţ” cu sedilă, din textele vechi, devin literele corecte
            b.iter().map(|&c| if c < 128 { c as char } else { t[c as usize - 128] }).map(|c| match c { 'ş' => 'ș', 'Ş' => 'Ș', 'ţ' => 'ț', 'Ţ' => 'Ț', c => c }).collect()
        }
    }
}

// ---------------------------------------------------------------- XML, doar cât cere PowerPoint
#[derive(Default, Debug)]
struct El {
    name: String,
    attrs: Vec<(String, String)>,
    kids: Vec<El>,
    text: String,
}
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let (mut o, mut r) = (String::new(), s);
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]);
        r = &r[i..];
        let e = r.find(';').filter(|e| *e < 12).unwrap_or(0);
        let c = match &r[1..e.max(1)] {
            "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''),
            n if n.starts_with("#x") => u32::from_str_radix(&n[2..], 16).ok().and_then(char::from_u32),
            n if n.starts_with('#') => n[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match c {
            Some(c) => { o.push(c); r = &r[e + 1..] }
            None => { o.push('&'); r = &r[1..] }
        }
    }
    o + r
}
impl El {
    fn parse(s: &str) -> Option<El> {
        let mut st = vec![El::default()];
        let mut r = s.trim_start_matches('\u{feff}');
        while let Some(i) = r.find('<') {
            if i > 0 {
                st.last_mut()?.text.push_str(&unescape(&r[..i]));
            }
            r = &r[i..];
            if let Some(x) = r.strip_prefix("<!--") {
                r = &x[x.find("-->")? + 3..];
            } else if let Some(x) = r.strip_prefix("<![CDATA[") {
                let e = x.find("]]>")?;
                st.last_mut()?.text.push_str(&x[..e]);
                r = &x[e + 3..];
            } else if r.starts_with("<?") || r.starts_with("<!") {
                r = &r[r.find('>')? + 1..];
            } else if r.starts_with("</") {
                r = &r[r.find('>')? + 1..];
                let e = st.pop()?;
                st.last_mut()?.kids.push(e);
            } else {
                let mut q = None;
                let e = r.char_indices().find(|(_, c)| match q { Some(k) => { if *c == k { q = None } false } None => { if *c == '"' || *c == '\'' { q = Some(*c) } *c == '>' } })?.0;
                let shut = r[..e].ends_with('/');
                let inner = r[1..e].trim_end_matches('/');
                r = &r[e + 1..];
                let n = inner.find(|c: char| c.is_whitespace()).unwrap_or(inner.len());
                let local = |s: &str| s.rsplit(':').next().unwrap_or(s).to_string();
                let mut el = El { name: local(&inner[..n]), ..Default::default() };
                let mut a = inner[n..].trim_start();
                while let Some(k) = a.find('=') {
                    let key = a[..k].trim().to_string();
                    a = a[k + 1..].trim_start();
                    let qc = a.chars().next()?;
                    let z = a[1..].find(qc)?;
                    el.attrs.push((key, unescape(&a[1..1 + z])));
                    a = a[z + 2..].trim_start();
                }
                if shut { st.last_mut()?.kids.push(el) } else { st.push(el) }
            }
        }
        if st.len() != 1 {
            return None;
        }
        st.pop()?.kids.into_iter().next()
    }
    fn kid(&self, n: &str) -> Option<&El> {
        self.kids.iter().find(|k| k.name == n)
    }
    fn deep<'a>(&'a self, n: &str, out: &mut Vec<&'a El>) {
        for k in &self.kids {
            if k.name == n {
                out.push(k);
            }
            k.deep(n, out);
        }
    }
    fn all(&self, n: &str) -> Vec<&El> {
        let mut v = Vec::new();
        self.deep(n, &mut v);
        v
    }
    fn attr(&self, n: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.0 == n).map(|a| a.1.as_str())
    }
}

#[derive(Default)]
struct Page {
    title: String,
    body: Vec<String>,
}
const BROKEN: &str = "nu este un fișier PowerPoint valid";
const LOCKED: &str = "este protejat cu parolă";
fn para(p: &El) -> String {
    p.kids.iter().map(|r| match r.name.as_str() { "r" => r.kids.iter().filter(|t| t.name == "t").map(|t| t.text.as_str()).collect::<String>(), "br" => "\n".into(), _ => String::new() }).collect()
}
fn pptx(d: &[u8]) -> Result<Vec<Page>, String> {
    let z = Zip::open(d).ok_or(BROKEN)?;
    let xml = |n: &str| -> Result<Option<El>, String> { match z.text(n) { Some(t) => El::parse(&t).map(Some).ok_or(BROKEN.into()), None => Ok(None) } };
    let (pres, rel) = (xml("ppt/presentation.xml")?.ok_or(BROKEN)?, xml("ppt/_rels/presentation.xml.rels")?.ok_or(BROKEN)?);
    let to: HashMap<&str, &str> = rel.kids.iter().filter_map(|r| Some((r.attr("Id")?, r.attr("Target")?))).collect();
    let mut out = Vec::new();
    for s in pres.all("sldId") {
        let t = match s.attrs.iter().find(|a| a.0.contains(':') && a.0.ends_with(":id")).and_then(|a| to.get(a.1.as_str())) {
            Some(t) => t,
            None => continue,
        };
        let x = match xml(&if let Some(a) = t.strip_prefix('/') { a.to_string() } else { format!("ppt/{}", t.trim_start_matches("./")) })? {
            Some(x) => x,
            None => continue,
        };
        if x.attr("show") == Some("0") {
            continue;
        }
        let mut o = Page::default();
        fn walk(e: &El, o: &mut Page) {
            for c in &e.kids {
                match c.name.as_str() {
                    "Fallback" => {}
                    "sp" => {
                        let ph = c.kid("nvSpPr").and_then(|n| n.all("ph").first().map(|p| p.attr("type").unwrap_or("body").to_string())).unwrap_or_default();
                        if ["dt", "ftr", "sldNum", "hdr"].contains(&ph.as_str()) {
                            continue;
                        }
                        let t = c.kid("txBody").map(|b| b.kids.iter().filter(|p| p.name == "p").map(para).collect::<Vec<_>>().join("\n")).unwrap_or_default();
                        if (ph == "title" || ph == "ctrTitle") && o.title.is_empty() { o.title = t } else { o.body.push(t) }
                    }
                    "tbl" => o.body.push(c.all("p").into_iter().map(para).collect::<Vec<_>>().join("\n")),
                    _ => walk(c, o),
                }
            }
        }
        match x.all("spTree").first() {
            Some(t) => walk(t, &mut o),
            None => walk(&x, &mut o),
        }
        out.push(o);
    }
    Ok(out)
}

// ---------------------------------------------------------------- .ppt: un „sistem de fișiere” OLE cu un șir de înregistrări binare
fn u16_(d: &[u8], p: usize) -> usize {
    d.get(p..p + 2).map(|b| b[0] as usize | (b[1] as usize) << 8).unwrap_or(0)
}
fn u32_(d: &[u8], p: usize) -> usize {
    u16_(d, p) | u16_(d, p + 2) << 16
}
fn ole(d: &[u8]) -> Result<HashMap<String, Vec<u8>>, String> {
    const END: usize = 0xFFFF_FFF0;
    let sh = u16_(d, 30);
    if !(9..=12).contains(&sh) {
        return Err(BROKEN.into());
    }
    let (s, ms, n) = (1usize << sh, 1usize << u16_(d, 32).min(12), d.len());
    let at = |x: usize| (x + 1).saturating_mul(s);
    let mut fs: Vec<usize> = (0..109).map(|i| u32_(d, 76 + i * 4)).filter(|x| *x < END).collect();
    let (mut x, mut g) = (u32_(d, 68), 0);
    while x < END && g < 9999 && at(x) + s <= n {
        fs.extend((0..s / 4 - 1).map(|i| u32_(d, at(x) + i * 4)).filter(|x| *x < END));
        x = u32_(d, at(x) + s - 4);
        g += 1;
    }
    let fat: Vec<usize> = fs.iter().flat_map(|f| (0..s / 4).map(move |i| (f, i))).map(|(f, i)| if at(*f) + i * 4 + 4 <= n { u32_(d, at(*f) + i * 4) } else { END }).collect();
    let chain = |mut x: usize, size: usize, fat: &[usize], src: &[u8], z: usize, big: bool| -> Vec<u8> {
        let (mut o, mut g) = (Vec::with_capacity(size.min(n)), 0);
        while x < END && o.len() < size && g <= fat.len() {
            let a = if big { at(x) } else { x * z };
            let l = z.min(size - o.len());
            let from = a.min(src.len());
            o.extend_from_slice(&src[from..(a + l).min(src.len()).max(from)]);
            x = fat.get(x).copied().unwrap_or(END);
            g += 1;
        }
        o.resize(size.min(n), 0);
        o
    };
    let len = |mut x: usize| { let mut k = 0; while x < END && k <= fat.len() { k += 1; x = fat.get(x).copied().unwrap_or(END) } k * s };
    let big = |x: usize, size: usize| chain(x, size.min(n), &fat, d, s, true);
    let ds = u32_(d, 48);
    let dir = big(ds, len(ds));
    let (mut root, mut es) = ((END, 0), Vec::new());
    for e in dir.chunks_exact(128) {
        let k = u16_(e, 64);
        if e[66] == 0 || !(2..=64).contains(&k) {
            continue;
        }
        let v = (u32_(e, 116), u32_(e, 120).min(n));
        if e[66] == 5 { root = v } else if e[66] == 2 { es.push((String::from_utf16_lossy(&e[..k - 2].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()), v)) }
    }
    let mf = u32_(d, 60);
    let mini: Vec<usize> = big(mf, len(mf)).chunks_exact(4).map(|c| u32_(c, 0)).collect();
    let store = big(root.0, root.1);
    let cut = u32_(d, 56);
    Ok(es.into_iter().map(|(k, (x, z))| (k, if z < cut { chain(x, z, &mini, &store, ms, false) } else { big(x, z) })).collect())
}
#[derive(Clone, Copy)]
struct Rec {
    t: usize,
    inst: usize,
    bx: bool,
    p: usize,
    end: usize,
}
fn recs(b: &[u8], mut p: usize, end: usize) -> Vec<Rec> {
    let mut o = Vec::new();
    while p + 8 <= end {
        let (v, n) = (u16_(b, p), u32_(b, p + 4));
        if p + 8 + n > b.len() {
            break;
        }
        o.push(Rec { t: u16_(b, p + 2), bx: v & 15 == 15, inst: v >> 4, p: p + 8, end: p + 8 + n });
        p += 8 + n;
    }
    o
}
fn ppt(d: &[u8]) -> Result<Vec<Page>, String> {
    let f = ole(d)?;
    if f.contains_key("EncryptedPackage") || f.contains_key("EncryptedSummary") {
        return Err(LOCKED.into());
    }
    let (b, c) = match (f.get("PowerPoint Document"), f.get("Current User")) { (Some(b), Some(c)) if c.len() >= 20 => (b.as_slice(), c), _ => return Err(BROKEN.into()) };
    if u32_(c, 12) == 0xF3D1_C4DF {
        return Err(LOCKED.into());
    }
    let one = |p: usize| recs(b, p, b.len().min(p.saturating_add(8))).first().copied().or_else(|| { let n = u32_(b, p + 4); if p + 8 + n <= b.len() { Some(Rec { t: u16_(b, p + 2), bx: u16_(b, p) & 15 == 15, inst: u16_(b, p) >> 4, p: p + 8, end: p + 8 + n }) } else { None } });
    // salvările succesive: poziția cea mai nouă a fiecărui obiect
    let (mut wh, mut doc, mut e, mut g) = (HashMap::new(), 0, u32_(c, 16), 0);
    while g < 9999 && e + 28 <= b.len() {
        g += 1;
        let pd = u32_(b, e + 20);
        if doc == 0 {
            doc = u32_(b, e + 24);
        }
        if let Some(r) = one(pd).filter(|r| r.t == 0x1772) {
            let mut p = r.p;
            while p + 4 <= r.end {
                let v = u32_(b, p);
                p += 4;
                for i in 0..v >> 20 {
                    if p + 4 > r.end {
                        break;
                    }
                    wh.entry((v & 0xFFFFF) + i).or_insert(u32_(b, p));
                    p += 4;
                }
            }
        }
        let prev = u32_(b, e + 16);
        if prev == 0 || prev == e {
            break;
        }
        e = prev;
    }
    let doc = wh.get(&doc).and_then(|p| one(*p)).filter(|r| r.t == 0x03E8).ok_or(BROKEN)?;
    let is = |r: &Rec| r.t == 0x0FA0 || r.t == 0x0FA8;
    let text = |r: &Rec| -> String { let s = &b[r.p..r.end]; let t: String = if r.t == 0x0FA0 { String::from_utf16_lossy(&s.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) } else { s.iter().map(|x| *x as char).collect() }; t.replace(['\r', '\u{b}'], "\n").replace('\0', "") };
    let list = match recs(b, doc.p, doc.end).into_iter().find(|r| r.t == 0x0FF0 && r.inst == 0) {
        Some(l) => l,
        None => return Ok(Vec::new()),
    };
    let mut sl: Vec<(usize, Vec<(usize, String)>)> = Vec::new();
    for r in recs(b, list.p, list.end) {
        if r.t == 0x03F3 {
            sl.push((u32_(b, r.p), Vec::new()));
        } else if let Some(s) = sl.last_mut() {
            if r.t == 0x0F9F { s.1.push((u32_(b, r.p), String::new())) } else if is(&r) { if let Some(l) = s.1.last_mut() { l.1 = text(&r) } }
        }
    }
    let mut out = Vec::new();
    for (id, x) in sl {
        let r = match wh.get(&id).and_then(|p| one(*p)).filter(|r| r.t == 0x03EE) {
            Some(r) => r,
            None => continue,
        };
        let (mut hid, mut got) = (false, Vec::new());
        fn flat(b: &[u8], q: &Rec, o: &mut Vec<Rec>, d: u32) {
            for z in recs(b, q.p, q.end) {
                o.push(z);
                if z.bx && d < 40 { flat(b, &z, o, d + 1) }
            }
        }
        let mut st = vec![(r, 0)];
        // în adâncime, în ordinea din fișier
        while let Some((r, depth)) = st.pop() {
            if r.t == 0xF00D {
                let (mut t, mut s) = (4, None);
                for y in recs(b, r.p, r.end) {
                    if y.t == 0x0F9F { t = u32_(b, y.p) } else if is(&y) { s = Some(text(&y)) } else if y.t == 0x0F9E { if let Some(q) = x.get(u32_(b, y.p)) { t = q.0; s = Some(q.1.clone()) } }
                }
                if let Some(s) = s.filter(|s| s.trim() != "*") { got.push((t, s)) }
                continue;
            }
            let k = recs(b, r.p, r.end);
            let foot = k.iter().any(|z| z.t == 0xF011 && { let mut o = Vec::new(); flat(b, z, &mut o, 0); o.iter().any(|y| y.t == 0x0BC3 && (7..=10).contains(&b.get(y.p + 4).copied().unwrap_or(0))) });
            if foot || depth > 40 {
                continue; // dată, număr, subsol
            }
            for z in k.iter().rev() {
                if z.t == 0x03F9 { hid |= u16_(b, z.p + 10) & 4 != 0 } else if z.t == 0xF00D || z.bx { st.push((*z, depth + 1)) }
            }
        }
        if hid {
            continue;
        }
        let mut o = Page::default();
        for (t, s) in if got.is_empty() { x } else { got } {
            if (t == 0 || t == 6) && o.title.is_empty() { o.title = s } else { o.body.push(s) }
        }
        out.push(o);
    }
    Ok(out)
}
/// „Refren:”, „Strofa 2”, „3.” – rânduri care doar numesc strofa.
fn label(s: &str) -> bool {
    let t = s.trim_end().trim_end_matches([':', '.', ')']).trim_end();
    let l = norm(t);
    if !l.is_empty() && l.len() <= 2 && l.bytes().all(|c| c.is_ascii_digit()) {
        return true;
    }
    if t.len() < s.trim_end().len() && s.trim_end().ends_with(')') {
        return false;
    }
    let w = l.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end();
    l.len() - l.trim_end_matches(|c: char| c.is_ascii_digit()).len() <= 2 && matches!(w, "refren" | "cor" | "chorus" | "strofa" | "vers" | "versul" | "verset" | "verse" | "prerefren" | "pre-refren" | "bridge" | "pod" | "punte" | "final" | "intro" | "coda")
}
fn body(pages: Vec<Page>) -> String {
    let lines = |s: &str| -> Vec<String> { s.replace(['\t', '\u{a0}'], " ").split('\n').map(|x| x.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")).filter(|x| !x.is_empty()).collect() };
    let tag = |s: &str| format!("[{}]", s.trim_end_matches([':', '.', ')']).trim_end());
    let ps: Vec<(Vec<String>, Vec<String>)> = pages.iter().map(|p| (lines(&p.title), lines(&p.body.join("\n")))).filter(|p| !p.0.is_empty() || !p.1.is_empty()).collect();
    let full: Vec<String> = ps.iter().filter(|p| !p.0.is_empty() && !p.1.is_empty()).map(|p| p.0.join(" ")).collect();
    let out: Vec<String> = ps.iter().map(|(t, b)| {
        let k = t.join(" ");
        let mut l: Vec<String> = t.iter().chain(b).cloned().collect();
        if !t.is_empty() && !b.is_empty() {
            if label(&k) {
                return format!("{}\n{}", tag(&k), b.join("\n"));
            }
            let n = full.iter().filter(|x| **x == k).count();
            if n > 1 && n * 2 > full.len() {
                l = b.clone(); // titlul repetat pe fiecare diapozitiv nu se proiectează
            }
        }
        if l.len() > 1 && label(&l[0]) { format!("{}\n{}", tag(&l[0]), l[1..].join("\n")) } else { l.join("\n") }
    }).collect();
    super::font::compose(&out.join("\n\n"))
}

pub const EXTS: [&str; 7] = ["txt", "pptx", "ppsx", "pptm", "ppsm", "ppt", "pps"];
pub fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
/// Textul unei cântări dintr-un fișier.
pub fn read(p: &Path) -> Result<String, String> {
    let d = std::fs::read(p).map_err(|e| e.to_string())?;
    let t = if d.starts_with(b"PK") { body(pptx(&d)?) } else if d.starts_with(&[0xd0, 0xcf]) { body(ppt(&d)?) } else if ext(p) == "txt" { plain(&d) } else { return Err(BROKEN.into()) };
    if slides(&t).is_empty() {
        return Err(if ext(p) == "txt" { "nu conține text" } else { "nu conține text (versurile sunt probabil imagini)" }.into());
    }
    Ok(t)
}
#[derive(Default, Clone)]
pub struct Got {
    pub songs: Vec<Song>,
    pub bad: Vec<String>,
    pub skipped: Vec<(String, usize)>, // extensia și câte
    pub files: usize,
    pub stopped: bool,
}
pub struct Progress {
    pub total: usize,
    pub done: std::sync::atomic::AtomicUsize,
    pub stop: std::sync::atomic::AtomicBool,
    pub name: std::sync::Mutex<String>,
}
/// Adună fișierele alese; din foldere se ia tot, cu tot cu subfoldere. (cale, subfolderul față de cel ales)
pub fn collect(paths: &[PathBuf]) -> Vec<(PathBuf, String)> {
    fn walk(p: &Path, rel: &str, out: &mut Vec<(PathBuf, String)>, depth: u32) {
        let mut es: Vec<PathBuf> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
        es.sort();
        for e in es {
            let n = e.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if n.starts_with('.') || n.starts_with("~$") || n == "__MACOSX" || n.eq_ignore_ascii_case("thumbs.db") || n.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            if e.is_dir() {
                if depth < 20 {
                    walk(&e, &if rel.is_empty() { n } else { format!("{}/{}", rel, n) }, out, depth + 1);
                }
            } else {
                out.push((e, rel.chars().take(120).collect()));
            }
        }
    }
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() { walk(p, "", &mut out, 0) } else { out.push((p.clone(), String::new())) }
    }
    out
}
pub fn title_of(p: &Path) -> String {
    super::font::compose(&p.file_stem().map(|s| s.to_string_lossy().replace('_', " ")).unwrap_or_default()).split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn known(p: &Path) -> bool {
    EXTS.contains(&ext(p).as_str())
}
/// Citește fișierele pe mai multe fire.
pub fn load(files: Vec<(PathBuf, String)>, pr: &Arc<Progress>) -> Got {
    use std::sync::atomic::Ordering::SeqCst;
    let (good, other): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| known(&f.0));
    let mut skip: Vec<(String, usize)> = Vec::new();
    for (p, _) in &other {
        let e = ext(p);
        match skip.iter_mut().find(|s| s.0 == e) { Some(s) => s.1 += 1, None => skip.push((e, 1)) }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    type Res = (usize, Result<Song, String>);
    let mut all: Vec<Res> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(2, 8)).map(|_| s.spawn(|| {
            let mut o: Vec<Res> = Vec::new();
            loop {
                let i = next.fetch_add(1, SeqCst);
                if i >= good.len() || pr.stop.load(SeqCst) {
                    return o;
                }
                let (p, dir) = &good[i];
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                // un fișier stricat nu are voie să oprească importul celorlalte
                let r = std::panic::catch_unwind(|| read(p)).unwrap_or_else(|_| Err("nu a putut fi citit".into()));
                o.push((i, r.map(|b| Song { id: String::new(), title: title_of(p), body: b, dir: dir.clone() }).map_err(|e| format!("{}: {}", name, e))));
                *pr.name.lock().unwrap_or_else(|e| e.into_inner()) = name;
                pr.done.fetch_add(1, SeqCst);
            }
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    all.sort_by_key(|x| x.0);
    let mut g = Got { skipped: skip, files: good.len(), stopped: pr.stop.load(SeqCst), ..Default::default() };
    for (_, r) in all {
        match r { Ok(s) => g.songs.push(s), Err(e) => g.bad.push(e) }
    }
    g
}
/// Ce e nou, ce există deja la fel și ce are același titlu, dar alt text (poziția celei vechi, cântarea nouă).
pub struct Merge {
    pub fresh: Vec<Song>,
    pub clash: Vec<(usize, Song)>,
    pub same: usize,
    pub last: Option<usize>,
    pub dirs: Vec<(usize, String)>,
}
pub fn merge(old: &[Song], new: Vec<Song>) -> Merge {
    let mut by: HashMap<String, Vec<usize>> = HashMap::new();
    old.iter().enumerate().for_each(|(i, s)| by.entry(norm(&s.title)).or_default().push(i));
    let mut m = Merge { fresh: Vec::new(), clash: Vec::new(), same: 0, last: None, dirs: Vec::new() };
    let mut seen = HashSet::new();
    for s in new {
        let k = norm(&s.title);
        let l = by.get(&k).cloned().unwrap_or_default();
        if let Some(i) = l.iter().find(|i| old[**i].body == s.body) {
            m.same += 1;
            m.last = Some(*i);
            if !s.dir.is_empty() && old[*i].dir.is_empty() {
                m.dirs.push((*i, s.dir));
            }
        } else if !seen.insert(k + "\n" + &s.body) {
            m.same += 1;
        } else if l.len() == 1 {
            m.clash.push((l[0], s));
        } else {
            m.fresh.push(s);
        }
    }
    m
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slides_and_labels() {
        let s = slides("Rând 1\r\nRând 2\n\n\n[Refren]\nO, Doamne\n   \n[Gol]\n\n[Amin] amin");
        assert_eq!(s.iter().map(|s| (s.part.as_str(), s.text.as_str())).collect::<Vec<_>>(), [("", "Rând 1\nRând 2"), ("Refren", "O, Doamne"), ("Amin", "amin")]);
        assert!(["Refren:", "Strofa 2", "3.", "12", "Pre-refren", "REFREN"].iter().all(|l| label(l)));
        assert!(!["Doamne", "Corul cântă", "1 Ioan"].iter().any(|l| label(l)));
        assert_eq!(plain(&[0xba, 0xe3, 0xfe, b'!']), "șăț!");
        assert_eq!(unescape("a &amp; b &#537; &x"), "a & b ș &x");
        let old = vec![Song { title: "Unu".into(), body: "a".into(), ..Default::default() }];
        let n = |t: &str, b: &str| Song { title: t.into(), body: b.into(), dir: "D".into(), ..Default::default() };
        let m = merge(&old, vec![n("UNU", "a"), n("unu", "b"), n("Doi", "c"), n("doi", "c")]);
        assert_eq!((m.same, m.clash.len(), m.fresh.len(), m.dirs.len()), (2, 1, 1, 1));
    }
    #[test]
    fn powerpoint_files() {
        let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/ppt");
        let (a, b) = (read(&d.join("Cântare_de_probă.pptx")).unwrap(), read(&d.join("Cântare_de_probă.ppt")).unwrap());
        assert_eq!(a, b);
        assert!(a.contains("[Refren]\nAcesta este refrenul\nîmpărțit cu Shift+Enter\n\n[2]\nStrofa a doua,"), "{}", a);
        assert_eq!(slides(&read(&d.join("Lung.ppt")).unwrap()).len(), 150);
        assert_eq!(read(&d.join("Versuri în titlu.ppt")).unwrap(), "Rândul unu\nrândul doi\n\nRândul trei\nrândul patru\n\nRândul unu\nrândul doi");
        assert!(read(&d.join("Doar imagini.pptx")).unwrap_err().contains("imagini"));
    }
}
