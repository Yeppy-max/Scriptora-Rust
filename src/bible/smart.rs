//! Căutare aproximativă („citat din memorie”) și versete înrudite: index inversat pe rădăcini de cuvinte (primele 5 litere), cu ponderi după raritate.
use super::VerseEntry;
use std::collections::{HashMap, HashSet};

pub struct SmartIndex {
    post: HashMap<Box<str>, Vec<u32>>,
    size: Vec<u16>,
    mag: Vec<f64>,
}
#[derive(Clone, Copy)]
pub struct SmartHit {
    pub i: usize,
    pub score: u32,
}

fn stems(norm_text: &str) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for w in norm_text.split(|c: char| !c.is_alphanumeric()) {
        if w.chars().count() >= 3 {
            let s: String = w.chars().take(5).collect();
            if seen.insert(s.clone()) {
                out.push(s);
            }
        }
    }
    out
}

fn top(mut v: Vec<(f64, usize, f64)>, limit: usize) -> Vec<SmartHit> {
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    v.into_iter().take(limit).map(|(_, i, s)| SmartHit { i, score: (s * 100.0).round() as u32 }).collect()
}

impl SmartIndex {
    pub fn new(entries: &[VerseEntry]) -> SmartIndex {
        let mut ix = SmartIndex { post: HashMap::new(), size: Vec::with_capacity(entries.len()), mag: vec![0.0; entries.len()] };
        for (i, e) in entries.iter().enumerate() {
            let s = stems(&e.norm);
            ix.size.push(s.len() as u16);
            for w in s {
                ix.post.entry(w.into_boxed_str()).or_default().push(i as u32);
            }
        }
        for p in ix.post.values_mut() {
            p.shrink_to_fit();
            let w = (1.0 + entries.len() as f64 / p.len() as f64).ln();
            for i in p.iter() {
                ix.mag[*i as usize] += w * w;
            }
        }
        ix
    }
    fn idf(&self, df: f64) -> f64 {
        (1.0 + self.size.len() as f64 / df).ln()
    }
    /// Cât din citat (ponderat) se regăsește în verset. Minimum 40%.
    pub fn quote(&self, q: &str, limit: usize) -> Vec<SmartHit> {
        let ws = stems(&crate::util::norm(q));
        if ws.len() < 2 || self.size.is_empty() {
            return Vec::new();
        }
        let mut acc: HashMap<u32, f64> = HashMap::new();
        let mut total = 0.0;
        for w in &ws {
            let p = self.post.get(w.as_str());
            let g = self.idf(p.map(|p| p.len() as f64).unwrap_or((self.size.len() as f64 / 50.0).max(1.0)));
            total += g;
            for i in p.into_iter().flatten() {
                *acc.entry(*i).or_insert(0.0) += g;
            }
        }
        top(acc.into_iter().map(|(i, s)| (i as usize, s / total)).filter(|x| x.1 >= 0.4).map(|(i, cov)| (cov / (1.0 + 0.004 * self.size[i] as f64), i, cov)).collect(), limit)
    }
    /// Versete cu vocabular comun rar (similaritate cosinus).
    pub fn related(&self, me: usize, norm_text: &str, limit: usize) -> Vec<SmartHit> {
        let mut acc: HashMap<u32, f64> = HashMap::new();
        for w in stems(norm_text) {
            if let Some(p) = self.post.get(w.as_str()) {
                let g = self.idf(p.len() as f64);
                for i in p.iter().filter(|i| **i as usize != me) {
                    *acc.entry(*i).or_insert(0.0) += g * g;
                }
            }
        }
        top(acc.into_iter().map(|(i, s)| (i as usize, s / (self.mag[me] * self.mag[i as usize]).sqrt())).filter(|x| x.1 >= 0.15).map(|(i, r)| (r, i, r)).collect(), limit)
    }
}
