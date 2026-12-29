//! Parser Zefania XML (și variante cu `book`/`chapter`/`verse`), scris de mână: bine-formare verificată, entități standard,
//! notele (`NOTE`, `XREF`) sunt ignorate, textul versetelor este normalizat (spații unice).
use super::{compress, resolve_book, Books, Chapters, Verses};
use std::collections::BTreeMap;

pub enum ZErr {
    /// Documentul este XML valid, dar rădăcina nu este `XMLBIBLE`.
    NotZefania,
    /// XML invalid sau deteriorat (mesaj tehnic scurt).
    Malformed(String),
}

enum Ev {
    Start(String, Vec<(String, String)>),
    End(String),
    Text(String),
}

fn decode_entities(s: &str) -> Result<String, String> {
    if !s.contains('&') {
        return Ok(s.to_string());
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        let after = &rest[p + 1..];
        let semi = match after.find(';') {
            Some(x) if x <= 12 => x,
            _ => return Err("entitate neterminată (&)".to_string()),
        };
        let name = &after[..semi];
        match name {
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "amp" => out.push('&'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            n if n.starts_with("#x") || n.starts_with("#X") => {
                let cp = u32::from_str_radix(&n[2..], 16).map_err(|_| format!("referință numerică invalidă &{};", n))?;
                out.push(char::from_u32(cp).ok_or_else(|| format!("referință numerică invalidă &{};", n))?);
            }
            n if n.starts_with('#') => {
                let cp = n[1..].parse::<u32>().map_err(|_| format!("referință numerică invalidă &{};", n))?;
                out.push(char::from_u32(cp).ok_or_else(|| format!("referință numerică invalidă &{};", n))?);
            }
            n => return Err(format!("entitate nedefinită &{};", n)),
        }
        rest = &after[semi + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

fn parse_start(rest: &str) -> Result<(String, Vec<(String, String)>, bool, usize), String> {
    let b = rest.as_bytes();
    let mut i = 1usize;
    let ns = i;
    while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'/' && b[i] != b'>' {
        i += 1;
    }
    if i == ns || i >= b.len() {
        return Err("etichetă invalidă sau neterminată".to_string());
    }
    let name = rest[ns..i].to_string();
    let mut attrs: Vec<(String, String)> = Vec::new();
    loop {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() {
            return Err("etichetă neterminată".to_string());
        }
        if b[i] == b'>' {
            return Ok((name, attrs, false, i + 1));
        }
        if b[i] == b'/' {
            if i + 1 < b.len() && b[i + 1] == b'>' {
                return Ok((name, attrs, true, i + 2));
            }
            return Err("etichetă invalidă (/)".to_string());
        }
        let a0 = i;
        while i < b.len() && b[i] != b'=' && !b[i].is_ascii_whitespace() && b[i] != b'>' && b[i] != b'/' {
            i += 1;
        }
        let an = rest[a0..i].to_string();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() || b[i] != b'=' {
            return Err(format!("atributul „{}” nu are valoare", an));
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() || (b[i] != b'"' && b[i] != b'\'') {
            return Err(format!("valoarea atributului „{}” nu este între ghilimele", an));
        }
        let q = b[i];
        i += 1;
        let v0 = i;
        while i < b.len() && b[i] != q {
            i += 1;
        }
        if i >= b.len() {
            return Err("valoare de atribut neterminată".to_string());
        }
        attrs.push((an, decode_entities(&rest[v0..i])?));
        i += 1;
    }
}

fn tokenize(src: &str) -> Result<Vec<Ev>, String> {
    let s = src.strip_prefix('\u{feff}').unwrap_or(src);
    let mut out: Vec<Ev> = Vec::new();
    let mut pos = 0usize;
    while pos < s.len() {
        match s[pos..].find('<') {
            None => {
                out.push(Ev::Text(decode_entities(&s[pos..])?));
                break;
            }
            Some(rel) => {
                if rel > 0 {
                    out.push(Ev::Text(decode_entities(&s[pos..pos + rel])?));
                }
                pos += rel;
            }
        }
        let rest = &s[pos..];
        if rest.starts_with("<!--") {
            match rest.find("-->") {
                Some(e) => {
                    pos += e + 3;
                    continue;
                }
                None => return Err("comentariu neterminat".to_string()),
            }
        }
        if rest.starts_with("<![CDATA[") {
            match rest.find("]]>") {
                Some(e) => {
                    out.push(Ev::Text(rest[9..e].to_string()));
                    pos += e + 3;
                    continue;
                }
                None => return Err("secțiune CDATA neterminată".to_string()),
            }
        }
        if rest.starts_with("<?") {
            match rest.find("?>") {
                Some(e) => {
                    pos += e + 2;
                    continue;
                }
                None => return Err("instrucțiune de procesare neterminată".to_string()),
            }
        }
        if rest.starts_with("<!") {
            let gt = rest.find('>');
            let br = rest.find('[');
            let end = match (br, gt) {
                (Some(b), Some(g)) if b < g => match rest.find("]>") {
                    Some(e) => e + 1,
                    None => return Err("declarație DOCTYPE neterminată".to_string()),
                },
                (_, Some(g)) => g,
                _ => return Err("declarație neterminată".to_string()),
            };
            pos += end + 1;
            continue;
        }
        if rest.starts_with("</") {
            match rest.find('>') {
                Some(e) => {
                    out.push(Ev::End(rest[2..e].trim().to_string()));
                    pos += e + 1;
                    continue;
                }
                None => return Err("etichetă de închidere neterminată".to_string()),
            }
        }
        let (name, attrs, selfclose, used) = parse_start(rest)?;
        out.push(Ev::Start(name.clone(), attrs));
        if selfclose {
            out.push(Ev::End(name));
        }
        pos += used;
    }
    Ok(out)
}

fn local(name: &str) -> String {
    match name.rfind(':') {
        Some(p) => name[p + 1..].to_lowercase(),
        None => name.to_lowercase(),
    }
}

fn attr(attrs: &[(String, String)], names: &[&str]) -> Option<String> {
    for n in names {
        if let Some(a) = attrs.iter().find(|a| a.0 == *n) {
            return Some(a.1.clone());
        }
    }
    None
}

fn digits(s: &str) -> Option<u32> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

/// Întoarce (numele Bibliei, cărțile). `stem` = numele fișierului fără extensie (nume de rezervă).
pub fn parse(src: &str, stem: &str) -> Result<(String, Books), ZErr> {
    let evs = tokenize(src).map_err(ZErr::Malformed)?;
    let mut stack: Vec<String> = Vec::new();
    let mut root_tag: Option<String> = None;
    let mut root_name: Option<String> = None;
    let mut title: Option<String> = None;
    let mut title_pending = false;
    let mut books: Books = BTreeMap::new();
    let mut book_ord = 0usize;
    let (mut in_book, mut book_idx, mut chapters, mut book_depth) = (false, None::<usize>, Chapters::new(), 0usize);
    let (mut in_chap, mut chap_no, mut verses, mut chap_depth) = (false, None::<u32>, Verses::new(), 0usize);
    let (mut in_verse, mut verse_no, mut vbuf, mut verse_depth, mut skip) = (false, None::<u32>, String::new(), 0usize, 0usize);
    for ev in evs {
        match ev {
            Ev::Start(name, attrs) => {
                let tag = local(&name);
                if stack.is_empty() {
                    if root_tag.is_some() {
                        return Err(ZErr::Malformed("document cu mai multe elemente rădăcină".to_string()));
                    }
                    root_tag = Some(tag.clone());
                    root_name = attr(&attrs, &["biblename", "name"]);
                }
                title_pending = tag == "title" && title.is_none();
                stack.push(name);
                let depth = stack.len();
                if in_verse {
                    if tag == "note" || tag == "xref" {
                        skip += 1;
                    }
                } else if !in_book && (tag == "biblebook" || tag == "book") {
                    book_ord += 1;
                    let mut idx: Option<usize> = None;
                    if let Some(n) = attr(&attrs, &["bnumber", "number", "id"]) {
                        if let Some(k) = digits(&n) {
                            if k >= 1 && k <= 66 {
                                idx = Some((k - 1) as usize);
                            }
                        }
                    }
                    if idx.is_none() {
                        if let Some(nm) = attr(&attrs, &["bname", "name", "bsname"]) {
                            idx = resolve_book(&compress(&nm));
                        }
                    }
                    if idx.is_none() && book_ord - 1 < 66 {
                        idx = Some(book_ord - 1);
                    }
                    in_book = true;
                    book_idx = idx;
                    chapters = Chapters::new();
                    book_depth = depth;
                } else if in_book && !in_chap && tag == "chapter" && depth == book_depth + 1 {
                    in_chap = true;
                    chap_no = attr(&attrs, &["cnumber", "number"]).and_then(|n| digits(&n));
                    verses = Verses::new();
                    chap_depth = depth;
                } else if in_chap && !in_verse && (tag == "vers" || tag == "verse") && depth == chap_depth + 1 {
                    in_verse = true;
                    verse_no = attr(&attrs, &["vnumber", "number"]).and_then(|n| digits(&n));
                    vbuf.clear();
                    verse_depth = depth;
                    skip = 0;
                }
            }
            Ev::End(name) => {
                let top = match stack.pop() {
                    Some(t) => t,
                    None => return Err(ZErr::Malformed(format!("etichetă de închidere fără pereche: </{}>", name))),
                };
                if top != name {
                    return Err(ZErr::Malformed(format!("etichete nepotrivite: </{}> închide <{}>", name, top)));
                }
                title_pending = false;
                let depth = stack.len() + 1;
                let tag = local(&name);
                if in_verse && depth == verse_depth {
                    let text = vbuf.split_whitespace().collect::<Vec<&str>>().join(" ");
                    if let Some(n) = verse_no {
                        verses.insert(n, text.into());
                    }
                    in_verse = false;
                } else if in_verse {
                    if (tag == "note" || tag == "xref") && skip > 0 {
                        skip -= 1;
                    }
                } else if in_chap && depth == chap_depth {
                    if let Some(n) = chap_no {
                        if !verses.is_empty() {
                            chapters.insert(n, std::mem::take(&mut verses));
                        }
                    }
                    in_chap = false;
                } else if in_book && depth == book_depth {
                    if !chapters.is_empty() {
                        if let Some(i) = book_idx {
                            books.insert(i, std::mem::take(&mut chapters));
                        }
                    }
                    in_book = false;
                }
            }
            Ev::Text(t) => {
                if stack.is_empty() {
                    if !t.trim().is_empty() {
                        return Err(ZErr::Malformed("text în afara elementului rădăcină".to_string()));
                    }
                    continue;
                }
                if title_pending {
                    let tt = t.trim();
                    if !tt.is_empty() && title.is_none() {
                        title = Some(tt.to_string());
                    }
                    title_pending = false;
                }
                if in_verse && skip == 0 {
                    vbuf.push_str(&t);
                }
            }
        }
    }
    if !stack.is_empty() {
        return Err(ZErr::Malformed("etichete neînchise la sfârșitul fișierului".to_string()));
    }
    match root_tag {
        None => return Err(ZErr::Malformed("document gol".to_string())),
        Some(t) => {
            if t != "xmlbible" {
                return Err(ZErr::NotZefania);
            }
        }
    }
    let name = root_name.filter(|n| !n.is_empty()).or(title).unwrap_or_else(|| stem.to_string());
    Ok((name, books))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<XMLBIBLE biblename="Test" type="x-bible"><INFORMATION><title>Titlu</title></INFORMATION>
<BIBLEBOOK bnumber="19" bname="Psalmii"><CHAPTER cnumber="23">
<VERS vnumber="1">Domnul este <STYLE css="x">Păstorul</STYLE> meu<NOTE type="x">ignor</NOTE>: nu voi &amp; duce lipsă.</VERS>
<VERS vnumber="2">El mă paște<BR/> în pajiști.</VERS></CHAPTER></BIBLEBOOK></XMLBIBLE>"#;

    #[test]
    fn parses_sample() {
        let (name, books) = match parse(SAMPLE, "x") {
            Ok(r) => r,
            Err(_) => panic!("parsare eșuată"),
        };
        assert_eq!(name, "Test");
        let ps = &books[&18][&23];
        assert_eq!(&*ps[&1], "Domnul este Păstorul meu: nu voi & duce lipsă.");
        assert_eq!(&*ps[&2], "El mă paște în pajiști.");
    }
    #[test]
    fn rejects_bad() {
        assert!(matches!(parse("<XMLBIBLE><a></XMLBIBLE>", "x"), Err(ZErr::Malformed(_))));
        assert!(matches!(parse("<XMLBIBLE>", "x"), Err(ZErr::Malformed(_))));
        assert!(matches!(parse("<bible></bible>", "x"), Err(ZErr::NotZefania)));
        assert!(matches!(parse("<XMLBIBLE>&nbsp;</XMLBIBLE>", "x"), Err(ZErr::Malformed(_))));
    }
}
