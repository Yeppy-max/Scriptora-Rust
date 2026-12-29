//! Pluginuri: fiecare stă în <date>/plugins/<id>/ cu un plugin.json. Motorul doar le păstrează, le servește și le poate da deoparte dacă strică pornirea.
use crate::errors::{AppError, Res};
use crate::files::safe_join;
use crate::json::{self, Json};
use crate::storage;
use crate::util::now_ms;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Plugin {
    id: String,
    enabled: bool,
    manifest: Json,
    files: u32,
    size: u64,
}
pub struct Plugins {
    pub safe: bool,
    reason: String,
    list: Vec<Plugin>,
    enabled: BTreeMap<String, bool>,
    boot: u64,
    dir: PathBuf,
    state_file: PathBuf,
    data_dir: PathBuf,
}
const MAX_FILES: usize = 400;
const MAX_SIZE: usize = 40 * 1024 * 1024;
const SLOW_MS: u64 = 4000;

fn is_id(s: &str) -> bool {
    (2..=40).contains(&s.len()) && !s.starts_with('-') && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
/// Ce poate înlocui un plugin: orice pagină, stil, script sau imagine a interfeței (nu și /safe, pagina de salvare).
fn replaceable(rel: &str) -> bool {
    if ["index.html", "live.html", "remote.html", "follow.html"].contains(&rel) {
        return true;
    }
    let f = ["css/", "js/", "assets/"].iter().find_map(|d| rel.strip_prefix(d)).unwrap_or("");
    !f.is_empty() && f.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}
fn path_ok(p: &str) -> bool {
    let part = |c: &str| !c.is_empty() && c.encode_utf16().count() <= 100 && !c.starts_with('.') && !c.ends_with('.') && !c.ends_with(' ') && !c.chars().any(|x| x < ' ' || "\\:*?\"<>|".contains(x));
    p.encode_utf16().count() <= 200 && p.split('/').count() <= 8 && p.split('/').all(part)
}
fn version_ok(v: &str) -> bool {
    let n: Vec<&str> = v.split('.').collect();
    n.len() <= 4 && n.iter().all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit()))
}
fn ext(p: &str) -> &str {
    Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or("")
}
fn base64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut acc, mut n) = (0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\r' | b'\n' => continue,
            _ => return None,
        };
        acc = acc << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    Some(out)
}
fn measure(d: &Path, files: &mut u32, size: &mut u64) {
    for e in fs::read_dir(d).into_iter().flatten().flatten() {
        match e.metadata() {
            Ok(m) if m.is_dir() => measure(&e.path(), files, size),
            Ok(m) if m.is_file() => {
                *files += 1;
                *size += m.len();
            }
            _ => {}
        }
    }
}
fn wipe(d: &Path) {
    let _ = fs::remove_dir_all(d);
}

impl Plugins {
    pub fn new(data: &Path, store: &Path) -> Plugins {
        let state_file = data.join("plugins.json");
        let s = storage::read_json(&state_file).unwrap_or(Json::Null);
        let enabled = s.get("enabled").and_then(|e| e.as_obj()).into_iter().flatten().filter(|(k, _)| is_id(k)).map(|(k, v)| (k.clone(), *v == Json::Bool(true))).collect();
        let boot = s.get("boot").and_then(|b| b.as_i64()).filter(|b| *b > 0).unwrap_or(0) as u64;
        let safe = std::env::var("SCRIPTORA_SAFE").map(|v| v == "1").unwrap_or(false);
        let mut p = Plugins { safe, reason: if safe { "cerut la pornire".into() } else { String::new() }, list: Vec::new(), enabled, boot, dir: data.join("plugins"), state_file, data_dir: store.to_path_buf() };
        let _ = fs::create_dir_all(&p.dir);
        p.scan();
        p
    }
    fn save(&self) {
        let mut e = Json::obj();
        for (k, v) in &self.enabled {
            e.set(k, Json::Bool(*v));
        }
        if let Err(e) = storage::write_json(&self.state_file, &jobj! { "enabled" => e, "boot" => self.boot }) {
            storage::error(&format!("Nu pot salva starea pluginurilor: {}", e));
        }
    }
    /// Recitește folderul: un autor poate edita fișierele direct acolo și doar reîncarcă panoul.
    pub fn scan(&mut self) {
        let mut names: Vec<String> = fs::read_dir(&self.dir).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| is_id(n)).collect();
        names.sort();
        self.list = names
            .into_iter()
            .filter_map(|id| {
                let d = self.dir.join(&id);
                let manifest = storage::read_json(&d.join("plugin.json")).filter(|m| m.str_or("id", "") == id)?;
                let (mut files, mut size) = (0, 0);
                measure(&d, &mut files, &mut size);
                Some(Plugin { enabled: self.enabled.get(&id).copied().unwrap_or(false), id, manifest, files, size })
            })
            .collect();
    }
    fn active(&self) -> impl DoubleEndedIterator<Item = &Plugin> {
        let on = !self.safe;
        self.list.iter().filter(move |p| on && p.enabled)
    }
    pub fn must_run(&self, id: &str) -> Res<()> {
        if self.active().any(|p| p.id == id) {
            Ok(())
        } else {
            Err(AppError::not_found("Pluginul nu este instalat sau este oprit."))
        }
    }
    /// Are ceva de arătat pe telefoane: cod pentru paginile lor sau `phone: true`.
    fn for_phones(p: &Plugin) -> bool {
        ["remote", "follow", "phone"].iter().any(|k| p.manifest.get(k).map(|v| v.truthy()).unwrap_or(false))
    }
    /// Un plugin pornit are nevoie de telefoane, deci de accesul din rețea.
    pub fn wants_lan(&self) -> bool {
        self.active().any(Plugins::for_phones)
    }
    pub fn payload(&self, lan: bool) -> Json {
        if lan {
            let one = |p: &Plugin| {
                let mut m = jobj! { "id" => p.id.clone() };
                for k in ["name", "version", "remote", "follow"] {
                    if let Some(v) = p.manifest.get(k) {
                        m.set(k, v.clone());
                    }
                }
                jobj! { "id" => p.id.clone(), "enabled" => true, "manifest" => m }
            };
            return jobj! { "ok" => true, "safe" => self.safe, "plugins" => Json::Arr(self.active().filter(|p| Plugins::for_phones(p)).map(one).collect()) };
        }
        let one = |p: &Plugin| jobj! { "id" => p.id.clone(), "enabled" => p.enabled, "manifest" => p.manifest.clone(), "files" => p.files, "size" => p.size };
        jobj! { "ok" => true, "safe" => self.safe, "reason" => self.reason.clone(), "dir" => self.dir.display().to_string(), "plugins" => Json::Arr(self.list.iter().map(one).collect()) }
    }

    /// Panoul se deschide. Dacă deschiderea trecută nu s-a încheiat cu bine, pluginurile stau deoparte de data asta.
    pub fn opening(&mut self) {
        self.scan();
        if self.active().next().is_none() {
            return;
        }
        let now = now_ms();
        if self.boot > 0 && now.saturating_sub(self.boot) > SLOW_MS {
            self.safe = true;
            self.reason = "data trecută panoul nu a reușit să pornească cu ele".into();
            self.boot = 0;
            storage::warn("Pornire fără pluginuri: ultima deschidere a panoului nu s-a terminat.");
        } else {
            self.boot = now;
        }
        self.save();
    }
    pub fn opened(&mut self) {
        if self.boot > 0 {
            self.boot = 0;
            self.save();
        }
    }
    pub fn set_safe(&mut self, on: bool) {
        self.safe = on;
        self.reason = if on { "cerut de tine".into() } else { String::new() };
        self.boot = 0;
        self.save();
    }

    /// Fișierul cu care un plugin pornit înlocuiește unul din interfață.
    pub fn replacement(&self, rel: &str) -> Option<PathBuf> {
        if !replaceable(rel) {
            return None;
        }
        self.active().rev().find_map(|p| {
            let r = p.manifest.get("replace")?.get(rel)?.as_str()?.to_string();
            safe_join(&self.dir.join(&p.id), &r).filter(|f| f.is_file())
        })
    }
    /// „<id>/<cale>” → fișier. În rețea se văd doar pluginurile pornite care au ceva pentru telefoane.
    pub fn file(&self, rel: &str, lan: bool) -> Option<PathBuf> {
        let (id, path) = rel.split_once('/')?;
        if !is_id(id) || !path_ok(path) || (lan && !self.active().any(|p| p.id == id && Plugins::for_phones(p))) {
            return None;
        }
        safe_join(&self.dir.join(id), path)
    }

    pub fn install(&mut self, files: Option<&Json>, enable: bool) -> Res<(String, bool)> {
        let bad = |m: String| AppError::new(400, m, "plugin");
        let files = files.and_then(|f| f.as_obj()).ok_or_else(|| bad("Pachetul este gol.".into()))?;
        if files.len() > MAX_FILES {
            return Err(bad(format!("Un plugin poate avea cel mult {} de fișiere.", MAX_FILES)));
        }
        let mut data: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
        let mut size = 0;
        for (n, v) in files {
            let b = v.as_str().filter(|_| path_ok(n)).and_then(base64).ok_or_else(|| bad(format!("Nume de fișier nepermis în pachet: {}", n.chars().take(80).collect::<String>())))?;
            size += b.len();
            if size > MAX_SIZE {
                return Err(bad("Pluginul depășește 40 MB.".into()));
            }
            data.insert(n, b);
        }
        let m = data.get("plugin.json").and_then(|b| json::parse(String::from_utf8_lossy(b).trim_start_matches('\u{feff}')).ok()).filter(|m| m.is_obj()).ok_or_else(|| bad("Lipsește plugin.json sau nu este JSON valid.".into()))?;
        let (id, name, version) = (m.str_or("id", ""), m.str_or("name", ""), m.str_or("version", ""));
        if !is_id(&id) {
            return Err(bad("„id” din plugin.json trebuie să aibă 2–40 de litere mici, cifre sau cratime.".into()));
        }
        if name.trim().is_empty() || name.encode_utf16().count() > 60 {
            return Err(bad("„name” din plugin.json lipsește sau este prea lung.".into()));
        }
        if !version_ok(&version) {
            return Err(bad("„version” din plugin.json trebuie să fie de forma 1.0.0.".into()));
        }
        if let Some(r) = m.get("replace") {
            for (k, v) in r.as_obj().ok_or_else(|| bad("„replace” din plugin.json trebuie să fie un obiect.".into()))? {
                let v = v.as_str().unwrap_or("");
                if !replaceable(k) || !data.contains_key(v) || ext(k) != ext(v) {
                    return Err(bad(format!("„replace” greșit pentru {}.", k.chars().take(80).collect::<String>())));
                }
            }
        }
        let (dest, tmp, old) = (self.dir.join(&id), self.dir.join(format!(".nou-{}", id)), self.dir.join(format!(".vechi-{}", id)));
        wipe(&tmp);
        wipe(&old);
        let put = || -> std::io::Result<bool> {
            for (n, b) in &data {
                let f = n.split('/').fold(tmp.clone(), |p, c| p.join(c));
                fs::create_dir_all(f.parent().unwrap_or(&tmp))?;
                fs::write(f, b)?;
            }
            let updated = dest.exists();
            if updated {
                fs::rename(&dest, &old)?;
            }
            if let Err(e) = fs::rename(&tmp, &dest) {
                if updated {
                    let _ = fs::rename(&old, &dest);
                }
                return Err(e);
            }
            Ok(updated)
        };
        let r = put();
        wipe(&tmp);
        wipe(&old);
        let updated = r?;
        if enable || !updated {
            self.enabled.insert(id.clone(), enable);
        }
        self.boot = 0;
        self.save();
        self.scan();
        storage::info(&format!("Plugin {}: {} {}", if updated { "actualizat" } else { "instalat" }, id, version));
        Ok((id, updated))
    }
    fn must(&self, id: &str) -> Res<String> {
        self.list.iter().find(|p| p.id == id).map(|p| p.id.clone()).ok_or_else(|| AppError::not_found("Pluginul nu există."))
    }
    pub fn set_enabled(&mut self, id: &str, on: bool) -> Res<()> {
        let id = self.must(id)?;
        self.enabled.insert(id, on);
        self.boot = 0;
        self.save();
        self.scan();
        Ok(())
    }
    pub fn remove(&mut self, id: &str) -> Res<()> {
        let f = self.data_file(id)?;
        fs::remove_dir_all(self.dir.join(id))?;
        let _ = fs::remove_file(f);
        self.enabled.remove(id);
        self.save();
        self.scan();
        Ok(())
    }
    pub fn data_file(&self, id: &str) -> Res<PathBuf> {
        Ok(self.data_dir.join(format!("plugin-{}.json", self.must(id)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks() {
        assert!(is_id("ninsoare") && is_id("p2") && !is_id("a") && !is_id("-x") && !is_id("A1") && !is_id("a/b"));
        assert!(replaceable("css/live.css") && replaceable("index.html") && !replaceable("safe.html") && !replaceable("js/../x.js") && !replaceable("css/"));
        assert!(path_ok("a/b.js") && path_ok("imagini/fulg mic.png") && !path_ok("../x") && !path_ok("a//b") && !path_ok(".x") && !path_ok("a\\b") && !path_ok("c:x"));
        assert!(version_ok("1.0.0") && version_ok("2") && !version_ok("1.") && !version_ok("v1"));
        assert_eq!(base64("U2NyaXB0b3Jh").unwrap(), b"Scriptora");
        assert_eq!(base64("QQ==").unwrap(), b"A");
        assert!(base64("a!b").is_none());
    }
}
