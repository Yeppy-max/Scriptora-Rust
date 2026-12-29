//! Biblia: tabelul celor 66 de cărți (cu aliasuri), recunoașterea referințelor („ps 23 1”, „1cor13.4”), structuri de date și validare.
pub mod books_table;
pub mod index;
pub mod json;
pub mod smart;
pub mod zefania;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

use crate::errors::{AppError, Res};
use crate::util::{compress, norm};

/// Textul este partajat (`Arc<str>`) între structura pe capitole și index, deci există o singură copie în memorie.
pub type Verses = BTreeMap<u32, Arc<str>>;
pub type Chapters = BTreeMap<u32, Verses>;
/// Cărțile după indexul canonic (0 = Geneza … 65 = Apocalipsa).
pub type Books = BTreeMap<usize, Chapters>;

pub struct BookInfo {
    pub code: String,
    pub name: String,
}

pub struct Table {
    pub books: Vec<BookInfo>,
    pub alias: Vec<(String, usize)>,
    pub alias_map: HashMap<String, usize>,
}

static TABLE: OnceLock<Table> = OnceLock::new();

pub fn table() -> &'static Table {
    TABLE.get_or_init(|| {
        let mut books: Vec<BookInfo> = Vec::new();
        let mut raw: Vec<Vec<String>> = Vec::new();
        for line in books_table::BOOKS_RAW.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() != 3 {
                continue;
            }
            books.push(BookInfo { code: parts[0].to_string(), name: parts[1].to_string() });
            raw.push(parts[2].split(',').map(|s| s.to_string()).collect());
        }
        let mut alias: Vec<(String, usize)> = Vec::new();
        let mut alias_map: HashMap<String, usize> = HashMap::new();
        for (i, als) in raw.iter().enumerate() {
            for a in als {
                let k = compress(a);
                if !alias_map.contains_key(&k) {
                    alias_map.insert(k.clone(), i);
                    alias.push((k, i));
                }
            }
        }
        for (i, b) in books.iter().enumerate() {
            let k = compress(&b.name);
            if !alias_map.contains_key(&k) {
                alias_map.insert(k.clone(), i);
                alias.push((k, i));
            }
        }
        Table { books, alias, alias_map }
    })
}

pub const BOOK_COUNT: usize = 66;

pub fn code(i: usize) -> &'static str {
    table().books[i].code.as_str()
}
pub fn name(i: usize) -> &'static str {
    table().books[i].name.as_str()
}
pub fn index_of_code(c: &str) -> Option<usize> {
    table().books.iter().position(|b| b.code == c)
}

/// Aliasul exact sau, altfel, cea mai timpurie carte (în ordine canonică) ai cărei alias începe cu cheia.
pub fn resolve_book(key: &str) -> Option<usize> {
    let t = table();
    if let Some(i) = t.alias_map.get(key) {
        return Some(*i);
    }
    if key.chars().count() < 2 {
        return None;
    }
    t.alias.iter().filter(|(a, _)| a.starts_with(key)).map(|(_, i)| *i).min()
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}
fn is_alpha(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_lowercase())
}
/// Cratima se păstrează doar între două numere (interval de versete).
fn keep_ranges(t: Vec<String>) -> Vec<String> {
    let n = t.len();
    (0..n).filter(|&i| t[i] != "-" || (i > 0 && i + 1 < n && is_digits(&t[i - 1]) && is_digits(&t[i + 1]))).map(|i| t[i].clone()).collect()
}

fn tokenize(q: &str) -> Vec<String> {
    let mut toks: Vec<String> = Vec::new();
    let mut last = 0u8; // 1 = cifre, 2 = litere
    for c in norm(q).chars() {
        let kind = if c.is_ascii_digit() { 1 } else if c.is_ascii_lowercase() { 2 } else { 0 };
        if kind == 0 {
            if matches!(c, '-' | '–' | '—') {
                toks.push("-".to_string());
            }
        } else if kind == last {
            toks.last_mut().unwrap().push(c);
        } else {
            toks.push(c.to_string());
        }
        last = kind;
    }
    keep_ranges(toks)
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct RefQuery {
    pub book: usize,
    pub chapter: i64,
    pub verse: Option<i64>,
    pub to: Option<i64>,
}

fn parse_tokens(t: &[String], spoken: bool) -> Option<RefQuery> {
    let first = t.first()?;
    let mut i = if matches!(first.as_str(), "1" | "2" | "3") && t.len() > 1 && is_alpha(&t[1]) { 2 } else if is_alpha(first) { 1 } else { return None };
    while i < t.len() && is_alpha(&t[i]) {
        i += 1;
    }
    let (key, rest) = (t[..i].concat(), &t[i..]);
    if rest.is_empty() || !rest.iter().all(|x| x == "-" || is_digits(x)) {
        return None;
    }
    let mut book = resolve_book(&key);
    if book.is_none() && spoken {
        // „psalmul”, „exodului”: forma articulată
        book = ["ului", "ul", "lui", "ei"].iter().filter_map(|s| key.strip_suffix(s)).filter(|k| k.len() >= 3).find_map(resolve_book);
    }
    let mut nums: Vec<i64> = Vec::new();
    let mut to = None;
    for (k, x) in rest.iter().enumerate() {
        if x != "-" {
            let n = x.parse::<i64>().unwrap_or(i64::MAX);
            if nums.len() == 2 && to.is_none() && rest[k - 1] == "-" {
                to = Some(n);
            }
            nums.push(n);
        }
    }
    let verse = nums.get(1).copied();
    Some(RefQuery { book: book?, chapter: nums[0], verse, to: to.filter(|x| verse.map(|v| *x > v).unwrap_or(false)) })
}

fn unit(w: &str) -> Option<i64> {
    Some(match w {
        "zero" => 0,
        "un" | "unu" | "una" | "intai" | "intaia" | "prima" => 1,
        "doi" | "doua" => 2,
        "trei" | "treia" => 3,
        "patru" => 4,
        "cinci" => 5,
        "sase" => 6,
        "sapte" => 7,
        "opt" => 8,
        "noua" => 9,
        _ => return None,
    })
}
fn teen(w: &str) -> Option<i64> {
    Some(match w {
        "zece" => 10,
        "unsprezece" => 11,
        "doisprezece" | "douasprezece" => 12,
        "treisprezece" => 13,
        "paisprezece" => 14,
        "cincisprezece" => 15,
        "saisprezece" => 16,
        "saptesprezece" => 17,
        "optsprezece" => 18,
        "nouasprezece" => 19,
        _ => return None,
    })
}
fn tens(w: &str) -> Option<i64> {
    ["douazeci", "treizeci", "patruzeci", "cincizeci", "saizeci", "saptezeci", "optzeci", "nouazeci"].iter().position(|x| *x == w).map(|i| 20 + 10 * i as i64)
}
const FILLER: &[&str] = &[
    "a", "al", "ale", "lui", "epistola", "epistolei", "cartea", "catre", "evanghelia", "dupa", "capitolul", "capitol", "versetul", "versetele", "verset", "cu", "de", "la", "si",
];

/// Zeci (+ „și” + unitate), 10–19 sau unități, de la poziția `i`.
fn small(t: &[String], i: &mut usize) -> Option<i64> {
    let w = t.get(*i)?;
    if let Some(z) = tens(w) {
        *i += 1;
        if t.get(*i).map(|x| x == "si").unwrap_or(false) {
            if let Some(u) = t.get(*i + 1).and_then(|x| unit(x)).filter(|u| *u > 0) {
                *i += 2;
                return Some(z + u);
            }
        }
        return Some(z);
    }
    let s = teen(w).or_else(|| unit(w))?;
    *i += 1;
    Some(s)
}

/// „ioan trei cu șaisprezece”, „psalmul o sută nouăsprezece” -> jetoane cu cifre.
fn spoken_tokens(t: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < t.len() {
        let hundred = if t[i] == "suta" { 1 } else if t[i] == "o" && t.get(i + 1).map(|x| x == "suta").unwrap_or(false) { 2 } else { 0 };
        if t[i] == "pana" {
            out.push("-".into());
            i += 1;
        } else if hundred > 0 {
            i += hundred;
            if t.get(i).map(|x| x == "si").unwrap_or(false) {
                i += 1;
            }
            out.push((100 + small(t, &mut i).unwrap_or(0)).to_string());
        } else if let Some(n) = small(t, &mut i) {
            out.push(n.to_string());
        } else {
            if !FILLER.contains(&t[i].as_str()) {
                out.push(t[i].clone());
            }
            i += 1;
        }
    }
    keep_ranges(out)
}

/// „ps 23 1-3” / „1cor13.4” / „ioan trei cu șaisprezece” -> carte, capitol, verset, capătul intervalului. Altfel `None` (se caută ca text).
pub fn parse_ref(q: &str) -> Option<RefQuery> {
    let t = tokenize(q);
    parse_tokens(&t, false).or_else(|| parse_tokens(&spoken_tokens(&t), true))
}

pub fn superscript(n: u32) -> String {
    n.to_string().bytes().map(|b| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][(b - b'0') as usize]).collect()
}

pub struct VerseEntry {
    pub book: usize,
    pub ch: u32,
    pub v: u32,
    pub text: Arc<str>,
    pub norm: Box<str>,
}

pub struct Bible {
    pub name: String,
    pub books: Books,
    pub index: Vec<VerseEntry>,
    smart: OnceLock<smart::SmartIndex>,
}

impl Bible {
    pub fn new(name: String, books: Books) -> Bible {
        let mut index: Vec<VerseEntry> = Vec::new();
        for (b, chs) in &books {
            for (c, vs) in chs {
                for (v, t) in vs {
                    index.push(VerseEntry { book: *b, ch: *c, v: *v, text: t.clone(), norm: norm(t).into() });
                }
            }
        }
        Bible { name, books, index, smart: OnceLock::new() }
    }
    /// Indexul pentru căutarea aproximativă; se construiește la prima folosire.
    pub fn smart(&self) -> &smart::SmartIndex {
        self.smart.get_or_init(|| smart::SmartIndex::new(&self.index))
    }
    pub fn verse(&self, book: usize, ch: u32, v: u32) -> Option<&Arc<str>> {
        self.books.get(&book).and_then(|c| c.get(&ch)).and_then(|vs| vs.get(&v))
    }
}

impl Bible {
    /// Versetele de la `v` la `to` (inclusiv, cel mult 60), unite cu spațiu și, la cerere, numerotate; `None` dacă lipsește vreunul.
    pub fn verses(&self, book: usize, ch: u32, v: u32, to: Option<u32>, numbered: bool) -> Option<String> {
        let end = to.filter(|t| *t >= v && *t - v < 60).unwrap_or(v);
        let mut out: Vec<String> = Vec::new();
        for n in v..=end {
            let t = self.verse(book, ch, n)?;
            out.push(if numbered && end > v { format!("{}\u{a0}{}", superscript(n), t) } else { t.to_string() });
        }
        Some(out.join(" "))
    }
}

pub struct Summary {
    pub name: String,
    pub books: usize,
    pub chapters: usize,
    pub verses: usize,
}

/// Validează structura. Cu `strict` refuză Bibliile incomplete (cărți lipsă, capitole lipsă, prea multe versete goale).
pub fn summarize(title: &str, books: &Books, strict: bool) -> Res<Summary> {
    if books.is_empty() {
        return Err(AppError::bible("Fișierul nu conține nicio carte biblică recunoscută. Nu pare un fișier Zefania XML valid."));
    }
    let verses: usize = books.values().map(|chs| chs.values().map(|v| v.len()).sum::<usize>()).sum();
    let filled: usize = books.values().map(|chs| chs.values().map(|v| v.values().filter(|t| !t.trim().is_empty()).count()).sum::<usize>()).sum();
    if strict {
        let missing: Vec<&str> = (0..BOOK_COUNT).filter(|i| !books.contains_key(i)).map(name).collect();
        if !missing.is_empty() {
            let shown: Vec<&str> = missing.iter().take(6).copied().collect();
            return Err(AppError::bible(format!(
                "Biblia este incompletă: lipsesc {} din cele 66 de cărți ({}{}).",
                missing.len(),
                shown.join(", "),
                if missing.len() > 6 { "…" } else { "" }
            )));
        }
        for i in 0..BOOK_COUNT {
            let chs = &books[&i];
            let max = chs.keys().max().copied().unwrap_or(0);
            for n in 1..=max {
                if !chs.contains_key(&n) {
                    return Err(AppError::bible(format!("Cartea «{}» este incompletă: lipsește capitolul {}.", name(i), n)));
                }
            }
        }
        if (filled as f64) < 0.9 * (verses as f64) {
            return Err(AppError::bible(format!("Prea multe versete sunt goale ({} din {}).", verses - filled, verses)));
        }
    }
    let nm: String = title.trim().chars().take(120).collect();
    Ok(Summary { name: if nm.is_empty() { "Biblie".to_string() } else { nm }, books: books.len(), chapters: books.values().map(|c| c.len()).sum(), verses })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_ok() {
        assert_eq!(table().books.len(), 66);
        assert_eq!(code(0), "gen");
        assert_eq!(code(65), "apo");
        assert_eq!(resolve_book("ps"), Some(18));
        assert_eq!(resolve_book("1cor"), Some(45));
    }
    #[test]
    fn refs() {
        let r = |q: &str| parse_ref(q).map(|r| (code(r.book), r.chapter, r.verse, r.to));
        assert_eq!(r("ps 23 1"), Some(("psa", 23, Some(1), None)));
        assert_eq!(r("1cor13.4"), Some(("1co", 13, Some(4), None)));
        assert_eq!(r("ps 23 1–3"), Some(("psa", 23, Some(1), Some(3))));
        assert_eq!(r("ioan 3-16"), Some(("ioa", 3, Some(16), None)));
        assert_eq!(r("psalmul o sută nouăsprezece o sută cinci"), Some(("psa", 119, Some(105), None)));
        assert_eq!(r("a doua epistolă către timotei trei șaisprezece"), Some(("2ti", 3, Some(16), None)));
        assert_eq!(r("trei zile și trei nopți"), None);
        assert_eq!(r("dragoste"), None);
        assert_eq!(r("ioan"), None);
    }
}
