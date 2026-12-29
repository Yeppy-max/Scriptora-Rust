//! Biblioteca de Biblii (folder persistent al utilizatorului): validare, import în două etape (validare -> confirmare), activare per utilizator,
//! eliminare, manifest `bibles/library.json`. Biblia veche nu este atinsă până când cea nouă este validată și confirmată.
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use crate::bible::{self, summarize, Bible, Books, Summary};
use crate::errors::{AppError, Res};
use crate::json::Json;
use crate::state::{Inner, Staged};
use crate::storage;
use crate::util::{is_bible_id, norm, now_iso, rand_hex, sha1_hex};

const MAX_BIBLE_BYTES: u64 = 80 * 1024 * 1024;

#[derive(Clone)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub file: String,
    pub original: String,
    pub format: String,
    pub books: usize,
    pub chapters: usize,
    pub verses: usize,
    pub size: u64,
    pub imported: String,
}

impl Entry {
    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        o.set("id", Json::from(self.id.clone()));
        o.set("name", Json::from(self.name.clone()));
        o.set("file", Json::from(self.file.clone()));
        o.set("original", Json::from(self.original.clone()));
        o.set("format", Json::from(self.format.clone()));
        o.set("books", Json::from(self.books));
        o.set("chapters", Json::from(self.chapters));
        o.set("verses", Json::from(self.verses));
        o.set("size", Json::from(self.size));
        o.set("imported", Json::from(self.imported.clone()));
        o
    }
    fn from_json(j: &Json) -> Option<Entry> {
        let id = j.str_or("id", "");
        let file = j.str_or("file", "");
        if id.is_empty() || file.is_empty() {
            return None;
        }
        let num = |k: &str| j.get(k).and_then(|x| x.as_i64()).unwrap_or(0).max(0) as usize;
        Some(Entry {
            id,
            name: j.str_or("name", ""),
            file,
            original: j.str_or("original", ""),
            format: j.str_or("format", ""),
            books: num("books"),
            chapters: num("chapters"),
            verses: num("verses"),
            size: num("size") as u64,
            imported: j.str_or("imported", ""),
        })
    }
}

pub struct Library {
    pub active: Option<String>,
    pub bibles: Vec<Entry>,
}

pub fn read_library(inner: &Inner) -> Library {
    let mut bibles: Vec<Entry> = Vec::new();
    let mut active: Option<String> = None;
    if let Some(d) = storage::read_json(&inner.paths.bibles.join("library.json")) {
        if let Some(Json::Arr(list)) = d.get("bibles") {
            for b in list {
                if let Some(e) = Entry::from_json(b) {
                    if inner.paths.bibles.join(&e.file).is_file() {
                        bibles.push(e);
                    }
                }
            }
        }
        active = d.get("active").and_then(|x| x.as_str()).map(|s| s.to_string());
    }
    let active = match active {
        Some(a) if bibles.iter().any(|b| b.id == a) => Some(a),
        _ => None,
    };
    Library { active, bibles }
}

pub fn write_library(inner: &Inner, active: &Option<String>, bibles: &[Entry]) -> Res<()> {
    let mut root = Json::obj();
    root.set("version", Json::from(1));
    root.set("active", Json::from(active.clone()));
    root.set("bibles", Json::Arr(bibles.iter().map(|e| e.to_json()).collect()));
    storage::write_json(&inner.paths.bibles.join("library.json"), &root)?;
    Ok(())
}

fn decode_text(data: &[u8]) -> Res<String> {
    let head = String::from_utf8_lossy(&data[..std::cmp::min(200, data.len())]).to_lowercase();
    if head.contains("encoding=") && !head.contains("utf-8") && !head.contains("utf8") {
        if head.contains("8859-1") || head.contains("latin1") || head.contains("windows-1252") {
            return Ok(data.iter().map(|b| *b as char).collect());
        }
        return Err(AppError::bible("Codificarea XML declarată nu este acceptată. Salvează fișierul în UTF-8."));
    }
    Ok(String::from_utf8_lossy(data).to_string())
}

/// Citește un fișier Biblie (Zefania XML sau JSON) -> (nume, cărți, format). Mesajele de eroare sunt afișabile.
pub fn read_bible_file(path: &Path) -> Res<(String, Books, &'static str)> {
    let size = fs::metadata(path).map_err(|e| AppError::bible(format!("Nu pot citi fișierul: {}", e)))?.len();
    if size == 0 {
        return Err(AppError::bible("Fișierul este gol."));
    }
    if size > MAX_BIBLE_BYTES {
        return Err(AppError::bible("Fișierul este prea mare (peste 80 MB)."));
    }
    let data = fs::read(path).map_err(|e| AppError::bible(format!("Nu pot citi fișierul: {}", e)))?;
    let head = &data[..std::cmp::min(65536, data.len())];
    let first = head.iter().copied().find(|b| !matches!(*b, 0xEF | 0xBB | 0xBF | b' ' | b'\t' | b'\r' | b'\n'));
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Biblie").to_string();
    match first {
        Some(b'<') => {
            if head.to_ascii_uppercase().windows(8).any(|w| w == b"<!ENTITY") {
                return Err(AppError::bible("Fișierul XML conține declarații de entități (<!ENTITY) și nu este acceptat din motive de securitate."));
            }
            let text = decode_text(&data)?;
            match bible::zefania::parse(&text, &stem) {
                Ok((name, books)) => Ok((name, books, "Zefania XML")),
                Err(bible::zefania::ZErr::NotZefania) => Err(AppError::bible("Nu este un fișier Zefania XML (lipsește elementul rădăcină XMLBIBLE).")),
                Err(bible::zefania::ZErr::Malformed(m)) => Err(AppError::bible(format!("Fișierul XML este invalid sau deteriorat: {}", m))),
            }
        }
        Some(b'{') | Some(b'[') => {
            let text = decode_text(&data)?;
            match bible::json::parse(&text, &stem) {
                Ok((name, books)) => Ok((name, books, "JSON")),
                Err(m) => Err(AppError::bible(m)),
            }
        }
        _ => Err(AppError::bible("Format necunoscut. Se acceptă Zefania XML (.xml).")),
    }
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for c in norm(s).chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let t: String = out.trim_matches('-').chars().take(40).collect();
    let t = t.trim_matches('-').to_string();
    if t.is_empty() {
        "biblie".to_string()
    } else {
        t
    }
}

/// Adaugă fișierul în bibliotecă. Conținut identic = aceeași Biblie (nu se dublează).
fn add_to_library(inner: &Inner, path: &Path, info: &Summary, format: &str, original: &str) -> Res<(Entry, bool)> {
    let bytes = fs::read(path)?;
    let id: String = sha1_hex(&bytes).chars().take(10).collect();
    let lib = read_library(inner);
    if let Some(e) = lib.bibles.iter().find(|b| b.id == id) {
        let _ = fs::remove_file(path);
        return Ok((e.clone(), true));
    }
    let ext = if format == "JSON" { "json" } else { "xml" };
    let file = format!("{}-{}.{}", slug(&info.name), id, ext);
    let target = inner.paths.bibles.join(&file);
    fs::rename(path, &target)?;
    let size = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    let entry = Entry {
        id,
        name: info.name.clone(),
        file,
        original: original.chars().take(200).collect(),
        format: format.to_string(),
        books: info.books,
        chapters: info.chapters,
        verses: info.verses,
        size,
        imported: now_iso(),
    };
    let mut all = lib.bibles;
    all.push(entry.clone());
    write_library(inner, &lib.active, &all)?;
    storage::info(&format!("Biblie adăugată în bibliotecă: {} ({}, {} cărți, {} versete) -> {}", entry.name, entry.format, entry.books, entry.verses, target.display()));
    Ok((entry, false))
}

fn basename(s: &str) -> String {
    let b = s.rsplit(|c| c == '/' || c == '\\').next().unwrap_or(s);
    b.chars().take(200).collect()
}

/// Pasul 1 al importului: salvează fișierul trimis într-un folder temporar și îl validează. Nu modifică nimic din bibliotecă.
pub fn stage_upload(inner: &mut Inner, original: &str, data: &[u8]) -> Res<(String, Json)> {
    let _ = fs::create_dir_all(&inner.paths.staging);
    if let Ok(rd) = fs::read_dir(&inner.paths.staging) {
        for e in rd.flatten() {
            let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok());
            if old.map(|d| d > Duration::from_secs(3600)).unwrap_or(false) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
    let token = rand_hex(8);
    let path = inner.paths.staging.join(format!("{}.upload", token));
    fs::write(&path, data)?;
    let checked = read_bible_file(&path).and_then(|(name, books, fmt)| summarize(&name, &books, true).map(|s| (s, fmt)));
    let (summary, fmt) = match checked {
        Ok(x) => x,
        Err(e) => {
            let _ = fs::remove_file(&path);
            return Err(e);
        }
    };
    let mut info = Json::obj();
    info.set("name", Json::from(summary.name.clone()));
    info.set("books", Json::from(summary.books));
    info.set("verses", Json::from(summary.verses));
    info.set("chapters", Json::from(summary.chapters));
    info.set("format", Json::from(fmt));
    info.set("original", Json::from(basename(original)));
    info.set("size", Json::from(data.len() as u64));
    storage::info(&format!("Import validat (în așteptare): {} – {}, {} cărți, {} versete", basename(original), summary.name, summary.books, summary.verses));
    inner.staged.insert(token.clone(), Staged { path, original: basename(original) });
    Ok((token, info))
}

/// Pasul 2: mută fișierul validat în bibliotecă (re-validat) și, la cerere, îl activează. Biblia veche nu este atinsă.
pub fn commit_staged(inner: &mut Inner, token: &str, activate: bool) -> Res<(Entry, bool)> {
    let (path, original) = match inner.staged.get(token) {
        Some(s) if s.path.is_file() => (s.path.clone(), s.original.clone()),
        _ => {
            inner.staged.remove(token);
            return Err(AppError::bible("Importul a expirat. Alege din nou fișierul."));
        }
    };
    if activate && inner.env_bible.is_some() {
        return Err(AppError::bible("Biblia este fixată prin variabila SCRIPTORA_BIBLE; schimbarea nu este posibilă."));
    }
    let checked = read_bible_file(&path).and_then(|(name, books, fmt)| summarize(&name, &books, true).map(|s| (s, fmt)));
    let (summary, fmt) = match checked {
        Ok(x) => x,
        Err(e) => {
            inner.staged.remove(token);
            let _ = fs::remove_file(&path);
            return Err(e);
        }
    };
    let (entry, already) = add_to_library(inner, &path, &summary, fmt, &original)?;
    inner.staged.remove(token);
    if activate {
        activate_bible(inner, &entry.id, true)?;
    }
    Ok((entry, already))
}

pub fn cancel_staged(inner: &mut Inner, token: &str) {
    if let Some(s) = inner.staged.remove(token) {
        let _ = fs::remove_file(&s.path);
        storage::info("Import anulat de utilizator.");
    }
}

/// Activează o Biblie pentru utilizatorul curent. Citește și validează ÎNAINTE de a schimba ceva; la eșec rămâne cea veche.
pub fn activate_bible(inner: &mut Inner, bid: &str, hide: bool) -> Res<()> {
    if inner.env_bible.is_some() {
        return Err(AppError::bible("Biblia este fixată prin variabila SCRIPTORA_BIBLE; schimbarea nu este posibilă."));
    }
    let lib = read_library(inner);
    let entry = match lib.bibles.iter().find(|b| b.id == bid) {
        Some(e) => e.clone(),
        None => return Err(AppError::bible("Biblia selectată nu mai este instalată.")),
    };
    let path = inner.paths.bibles.join(&entry.file);
    let (name, books, _) = read_bible_file(&path)?;
    if books.is_empty() {
        return Err(AppError::bible("Fișierul Bibliei nu conține cărți."));
    }
    let shown = if entry.name.is_empty() { name } else { entry.name.clone() };
    let bible = Arc::new(Bible::new(shown.clone(), books));
    if lib.active.as_deref() != Some(bid) {
        write_library(inner, &Some(bid.to_string()), &lib.bibles)?;
    }
    inner.bible = Some(bible);
    inner.bible_id = Some(bid.to_string());
    inner.bible_path = Some(path);
    inner.cache.retain(|(k, _)| k != bid);
    storage::info(&format!("Biblie activată: {} ({})", shown, entry.file));
    if hide {
        inner.clear_projection();
    }
    Ok(())
}

pub fn unload_bible(inner: &mut Inner) {
    inner.bible = None;
    inner.bible_id = None;
    inner.bible_path = None;
}

/// Elimină o Biblie din biblioteca comună. Utilizatorii care o foloseau trec pe următoarea; fără nicio Biblie -> ecranul de import.
pub fn remove_bible(inner: &mut Inner, bid: &str) -> Res<()> {
    if inner.env_bible.is_some() {
        return Err(AppError::bible("Biblia este fixată prin variabila SCRIPTORA_BIBLE; nu poate fi eliminată din aplicație."));
    }
    let lib = read_library(inner);
    let entry = match lib.bibles.iter().find(|b| b.id == bid) {
        Some(e) => e.clone(),
        None => return Err(AppError::bible("Biblia nu mai este instalată.")),
    };
    let was_active = inner.bible_id.as_deref() == Some(bid);
    let remaining: Vec<Entry> = lib.bibles.iter().filter(|b| b.id != bid).cloned().collect();
    let active = if lib.active.as_deref() == Some(bid) { remaining.first().map(|b| b.id.clone()) } else { lib.active.clone() };
    write_library(inner, &active, &remaining)?;   // întâi manifestul, apoi fișierul
    if let Err(e) = fs::remove_file(inner.paths.bibles.join(&entry.file)) {
        storage::warn(&format!("Nu am putut șterge {}: {}", entry.file, e));
    }
    inner.cache.retain(|(k, _)| k != bid);
    storage::info(&format!("Biblie eliminată: {}", entry.name));
    if was_active {
        match remaining.first() {
            Some(n) => {
                if let Err(e) = activate_bible(inner, &n.id.clone(), true) {
                    storage::error(&format!("Nu pot activa următoarea Biblie: {}", e.msg));
                    unload_bible(inner);
                }
            }
            None => {
                unload_bible(inner);
                inner.clear_projection();
            }
        }
    }
    Ok(())
}

pub fn lib_payload(inner: &Inner) -> Json {
    let lib = read_library(inner);
    let mut list: Vec<Json> = Vec::new();
    for b in &lib.bibles {
        let mut o = b.to_json();
        o.set("active", Json::Bool(inner.bible_id.as_deref() == Some(b.id.as_str())));
        list.push(o);
    }
    let mut loaded = Json::obj();
    loaded.set("name", Json::from(inner.bible.as_ref().map(|b| b.name.clone()).unwrap_or_default()));
    loaded.set("books", Json::from(inner.bible.as_ref().map(|b| b.books.len()).unwrap_or(0)));
    loaded.set("verses", Json::from(inner.bible.as_ref().map(|b| b.index.len()).unwrap_or(0)));
    let file: Option<String> = inner.bible_path.as_ref().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().to_string());
    loaded.set("file", Json::from(file));
    let mut p = Json::obj();
    p.set("ok", Json::Bool(true));
    p.set("hasBible", Json::Bool(inner.bible.is_some()));
    p.set("active", Json::from(inner.bible_id.clone()));
    p.set("dir", Json::from(inner.paths.bibles.display().to_string()));
    p.set("locked", Json::Bool(inner.env_bible.is_some()));
    p.set("bibles", Json::Arr(list));
    p.set("loaded", loaded);
    p
}

/// Biblie încărcată pentru un monitor cu altă traducere (în cache, maximum 4).
pub fn bible_by_id(inner: &mut Inner, bid: &str) -> Option<Arc<Bible>> {
    if !is_bible_id(bid) {
        return None;
    }
    if inner.bible_id.as_deref() == Some(bid) {
        return inner.bible.clone();
    }
    if let Some((_, b)) = inner.cache.iter().find(|(k, _)| k == bid) {
        return Some(Arc::clone(b));
    }
    let lib = read_library(inner);
    let entry = lib.bibles.iter().find(|b| b.id == bid)?;
    let (name, books, _) = read_bible_file(&inner.paths.bibles.join(&entry.file)).ok()?;
    let b = Arc::new(Bible::new(name, books));
    if inner.cache.len() >= 4 {
        inner.cache.remove(0);
    }
    inner.cache.push((bid.to_string(), Arc::clone(&b)));
    Some(b)
}

pub fn init_library(inner: &mut Inner) {
    if let Ok(rd) = fs::read_dir(&inner.paths.staging) {
        for e in rd.flatten() {
            let _ = fs::remove_file(e.path());
        }
    }
    if let Ok(rd) = fs::read_dir(&inner.paths.bibles) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with(".tmp-") {
                let _ = fs::remove_file(e.path());
            }
        }
    }
    if let Some(p) = inner.env_bible.clone() {
        match read_bible_file(&p) {
            Ok((name, books, _)) => {
                inner.bible = Some(Arc::new(Bible::new(name, books)));
                inner.bible_path = Some(p.clone());
                storage::info(&format!("Biblie încărcată din SCRIPTORA_BIBLE: {}", p.display()));
                return;
            }
            Err(e) => {
                storage::error(&format!("SCRIPTORA_BIBLE ({}) este invalid: {} – îl ignor.", p.display(), e.msg));
                inner.env_bible = None;
            }
        }
    }
    let lib = read_library(inner);
    let bid: Option<String> = lib.active.clone().or_else(|| lib.bibles.first().map(|b| b.id.clone()));
    match bid {
        Some(b) => {
            if let Err(e) = activate_bible(inner, &b, false) {
                storage::error(&format!("Nu pot încărca Biblia activă: {}", e.msg));
            }
        }
        None => storage::info("Nicio Biblie instalată – se afișează ecranul de import."),
    }
}

