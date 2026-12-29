//! Căutarea după cuvinte: toate cuvintele trebuie să apară; opțional diacritice exacte, cuvinte întregi, wildcard `*` și `?`.
use super::{index_of_code, Bible};
use std::sync::Arc;
use crate::util::{is_word, norm};

pub struct Hit {
    pub book: usize,
    pub ch: u32,
    pub v: u32,
    pub text: Arc<str>,
    /// Intervale [început, sfârșit) în caractere (nu în octeți), unite dacă se suprapun.
    pub spans: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tok {
    Lit(char),
    One,
    Star,
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn build_pattern(word: &str, wild: bool) -> Vec<Tok> {
    word.chars()
        .map(|c| {
            if wild && c == '*' {
                Tok::Star
            } else if wild && c == '?' {
                Tok::One
            } else {
                Tok::Lit(lower(c))
            }
        })
        .collect()
}

fn match_here(pat: &[Tok], hay: &[char], i: usize, whole: bool) -> Option<usize> {
    match pat.first() {
        None => {
            if whole && i < hay.len() && is_word(hay[i]) {
                None
            } else {
                Some(i)
            }
        }
        Some(Tok::Lit(c)) => {
            if i < hay.len() && lower(hay[i]) == *c {
                match_here(&pat[1..], hay, i + 1, whole)
            } else {
                None
            }
        }
        Some(Tok::One) => {
            if i < hay.len() && is_word(hay[i]) {
                match_here(&pat[1..], hay, i + 1, whole)
            } else {
                None
            }
        }
        Some(Tok::Star) => {
            let mut j = i;
            while j < hay.len() && is_word(hay[j]) {
                j += 1;
            }
            loop {
                if let Some(e) = match_here(&pat[1..], hay, j, whole) {
                    return Some(e);
                }
                if j == i {
                    return None;
                }
                j -= 1;
            }
        }
    }
}

fn find_all(pat: &[Tok], hay: &[char], whole: bool) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i <= hay.len() {
        let start_ok = !whole || i == 0 || !is_word(hay[i - 1]);
        if start_ok {
            if let Some(e) = match_here(pat, hay, i, whole) {
                out.push((i, e));
                i = if e > i { e } else { i + 1 };
                continue;
            }
        }
        i += 1;
    }
    out
}

pub fn search(b: &Bible, q: &str, rng: &str, accent: bool, whole: bool, wild: bool, limit: usize) -> Vec<Hit> {
    let words: Vec<String> = q.split_whitespace().map(|w| if accent { w.to_string() } else { norm(w) }).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let pats: Vec<Vec<Tok>> = words.iter().map(|w| build_pattern(w, wild)).collect();
    let needles: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let rng_idx = index_of_code(rng);
    let mut out: Vec<Hit> = Vec::new();
    for e in &b.index {
        if (rng == "ot" && e.book >= 39) || (rng == "nt" && e.book < 39) {
            continue;
        }
        if let Some(ri) = rng_idx {
            if e.book != ri {
                continue;
            }
        }
        let hay_s: &str = if accent { &e.text } else { &e.norm };
        if !wild && !accent && needles.iter().any(|n| !hay_s.contains(n.as_str())) {
            continue;
        }
        let hay: Vec<char> = hay_s.chars().collect();
        let mut spans: Vec<(usize, usize)> = Vec::new();
        let mut all = true;
        for p in &pats {
            let m = find_all(p, &hay, whole);
            if m.is_empty() {
                all = false;
                break;
            }
            spans.extend(m);
        }
        if !all {
            continue;
        }
        spans.sort();
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (a, bb) in spans {
            let extend = match merged.last() {
                Some(l) => a <= l.1,
                None => false,
            };
            if extend {
                let last = merged.len() - 1;
                if bb > merged[last].1 {
                    merged[last].1 = bb;
                }
            } else {
                merged.push((a, bb));
            }
        }
        out.push(Hit { book: e.book, ch: e.ch, v: e.v, text: e.text.clone(), spans: merged });
        if out.len() >= limit {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::Books;
    use std::collections::BTreeMap;

    fn sample() -> Bible {
        let mut vs = BTreeMap::new();
        vs.insert(1u32, "Domnul este Păstorul meu: nu voi duce lipsă de nimic.".into());
        vs.insert(2u32, "El mă paște în pajiști verzi".into());
        let mut chs = BTreeMap::new();
        chs.insert(23u32, vs);
        let mut books: Books = BTreeMap::new();
        books.insert(18usize, chs);
        Bible::new("t".to_string(), books)
    }
    #[test]
    fn plain_and_accents() {
        let b = sample();
        let r = search(&b, "pastorul", "bible", false, false, false, 10);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].spans, vec![(12, 20)]);
        assert!(search(&b, "pastorul", "bible", true, false, false, 10).is_empty());
        assert_eq!(search(&b, "Păstorul", "bible", true, false, false, 10).len(), 1);
    }
    #[test]
    fn wild_and_whole() {
        let b = sample();
        assert_eq!(search(&b, "pas*", "bible", false, true, true, 10).len(), 2);
        assert!(search(&b, "past", "bible", false, true, false, 10).is_empty());
        assert_eq!(search(&b, "ver?i", "bible", false, true, true, 10).len(), 1);
    }
}
