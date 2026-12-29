//! Încărcător pentru Biblii în format JSON: cărți ca listă sau obiect; capitole ca liste/obiecte; versete ca texte sau obiecte {number, text}.
use super::{compress, resolve_book, Books, Chapters, Verses};
use crate::json::{parse as json_parse, Json};

fn as_u32(j: &Json) -> Option<u32> {
    match j {
        Json::Num(n) if *n >= 0.0 && n.fract() == 0.0 => Some(*n as u32),
        Json::Str(s) => s.trim().parse::<u32>().ok(),
        _ => None,
    }
}

fn text_of(j: &Json) -> String {
    match j {
        Json::Str(s) => s.clone(),
        other => other.dump(),
    }
}

fn verses_of(v: &Json) -> Result<Verses, String> {
    let mut out = Verses::new();
    match v {
        Json::Arr(items) => {
            for (i, x) in items.iter().enumerate() {
                if x.is_obj() {
                    let n = x.get("number").or_else(|| x.get("verse")).and_then(as_u32).unwrap_or((i + 1) as u32);
                    let t = x.get("text").or_else(|| x.get("value")).map(text_of).unwrap_or_default();
                    out.insert(n, t.into());
                } else {
                    out.insert((i + 1) as u32, text_of(x).into());
                }
            }
        }
        Json::Obj(kv) => {
            for (k, x) in kv {
                let n = k.trim().parse::<u32>().map_err(|_| format!("număr de verset invalid „{}”", k))?;
                out.insert(n, text_of(x).into());
            }
        }
        _ => return Err("versetele nu sunt listă sau obiect".to_string()),
    }
    Ok(out)
}

fn chapters_of(c: &Json) -> Result<Chapters, String> {
    let mut out = Chapters::new();
    match c {
        Json::Arr(items) => {
            for (i, x) in items.iter().enumerate() {
                if x.is_obj() && x.has("verses") {
                    let n = x.get("number").or_else(|| x.get("chapter")).and_then(as_u32).unwrap_or((i + 1) as u32);
                    out.insert(n, verses_of(x.get("verses").unwrap_or(&Json::Null))?);
                } else {
                    out.insert((i + 1) as u32, verses_of(x)?);
                }
            }
        }
        Json::Obj(kv) => {
            for (k, x) in kv {
                let n = k.trim().parse::<u32>().map_err(|_| format!("număr de capitol invalid „{}”", k))?;
                out.insert(n, verses_of(x)?);
            }
        }
        _ => return Err("capitolele nu sunt listă sau obiect".to_string()),
    }
    Ok(out)
}

pub fn parse(text: &str, stem: &str) -> Result<(String, Books), String> {
    let data = json_parse(text.trim_start_matches('\u{feff}')).map_err(|e| format!("Fișierul JSON este invalid: {}", e))?;
    let raw = data.get("books").ok_or_else(|| "Structura fișierului JSON nu este cea așteptată (lipsește „books”).".to_string())?;
    let name = match data.get("name") {
        Some(Json::Str(s)) if !s.is_empty() => s.clone(),
        _ => stem.to_string(),
    };
    let mut books: Books = Books::new();
    match raw {
        Json::Arr(list) => {
            for (i, b) in list.iter().enumerate() {
                let mut idx: Option<usize> = b.get("id").and_then(|x| x.as_str()).and_then(super::index_of_code);
                if idx.is_none() {
                    idx = b.get("name").and_then(|x| x.as_str()).and_then(|n| resolve_book(&compress(n)));
                }
                if idx.is_none() {
                    if let Some(n) = b.get("number").and_then(|x| x.as_i64()) {
                        if n >= 1 && n <= 66 {
                            idx = Some((n - 1) as usize);
                        }
                    }
                }
                if idx.is_none() && i < 66 {
                    idx = Some(i);
                }
                if let Some(ix) = idx {
                    books.insert(ix, chapters_of(b.get("chapters").unwrap_or(&Json::Null))?);
                }
            }
        }
        Json::Obj(kv) => {
            for (k, v) in kv {
                let idx = super::index_of_code(k).or_else(|| resolve_book(&compress(k)));
                if let Some(ix) = idx {
                    books.insert(ix, chapters_of(v)?);
                }
            }
        }
        _ => return Err("Structura fișierului JSON nu este cea așteptată („books”).".to_string()),
    }
    Ok((name, books))
}
