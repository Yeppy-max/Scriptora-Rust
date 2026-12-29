//! Telefoanele asociate: după prima intrare cu PIN, fiecare primește o cheie proprie și se reconectează singur la următoarele porniri.
use crate::errors::{AppError, Res};
use crate::json::Json;
use crate::storage;
use crate::util::{clamp_chars, is_hex, now_iso, rand_hex, sha1_hex};
use std::path::PathBuf;

#[derive(Clone)]
pub struct Phone {
    pub id: String,
    pub name: String,
    hash: String,
    added: String,
    seen: String,
    pub view: bool,
}
pub struct Phones {
    pub auto: bool,
    list: Vec<Phone>,
    file: PathBuf,
}
const MAX: usize = 60;

fn clean_name(s: &str) -> String {
    let s: String = s.chars().map(|c| if c < ' ' { ' ' } else { c }).collect();
    let s = clamp_chars(s.trim(), 40);
    if s.is_empty() {
        "Telefon".into()
    } else {
        s
    }
}
impl Phone {
    /// Ce află un plugin despre telefonul care îl întreabă.
    pub fn brief(p: Option<&Phone>) -> Json {
        p.map(|p| jobj! { "id" => p.id.clone(), "name" => p.name.clone(), "view" => p.view }).unwrap_or(Json::Null)
    }
}
impl Phones {
    pub fn new(file: PathBuf) -> Phones {
        let d = storage::read_json(&file).unwrap_or(Json::Null);
        let on = |j: &Json, k: &str| j.get(k) == Some(&Json::Bool(true));
        let one = |p: &Json| {
            if on(p, "temp") {
                return None; // asocieri de probă din 2.3
            }
            let (id, hash) = (p.str_or("id", ""), p.str_or("hash", ""));
            Some(Phone { name: clean_name(&p.str_or("name", "")), added: p.str_or("added", ""), seen: p.str_or("seen", ""), view: on(p, "view"), id, hash }).filter(|p| is_hex(&p.id, 8) && is_hex(&p.hash, 40))
        };
        Phones { auto: on(&d, "auto"), list: d.get("phones").and_then(|l| l.as_arr()).into_iter().flatten().filter_map(one).collect(), file }
    }
    fn save(&self) {
        let one = |p: &Phone| jobj! { "id" => p.id.clone(), "name" => p.name.clone(), "hash" => p.hash.clone(), "added" => p.added.clone(), "seen" => p.seen.clone(), "view" => p.view };
        if let Err(e) = storage::write_json(&self.file, &jobj! { "auto" => self.auto, "phones" => Json::Arr(self.list.iter().map(one).collect()) }) {
            storage::error(&format!("Nu pot salva telefoanele asociate: {}", e));
        }
    }
    /// Două telefoane la fel primesc nume diferite, ca să știi pe care îl schimbi.
    fn unique(&self, name: String) -> String {
        let mut n = name.clone();
        let mut i = 1;
        while self.list.iter().any(|p| p.name == n) {
            i += 1;
            n = format!("{} {}", name, i);
        }
        n
    }
    pub fn pair(&mut self, name: &str) -> Json {
        let token = rand_hex(16);
        let p = Phone { id: rand_hex(4), name: self.unique(clean_name(name)), hash: sha1_hex(token.as_bytes()), added: now_iso(), seen: now_iso(), view: false };
        let o = jobj! { "ok" => true, "id" => p.id.clone(), "token" => token, "name" => p.name.clone() };
        self.list.push(p);
        if self.list.len() > MAX {
            self.list.sort_by(|a, b| b.seen.cmp(&a.seen));
            self.list.truncate(MAX);
        }
        self.save();
        o
    }
    pub fn find(&mut self, token: &str) -> Option<Phone> {
        if !is_hex(token, 32) {
            return None;
        }
        let h = sha1_hex(token.as_bytes());
        let i = self.list.iter().position(|p| p.hash == h)?;
        let now = now_iso();
        if self.list[i].seen.get(..13) != now.get(..13) {
            self.list[i].seen = now; // cel mult o scriere pe oră
            self.save();
        }
        Some(self.list[i].clone())
    }
    pub fn set_auto(&mut self, on: bool) {
        self.auto = on;
        self.save();
    }
    pub fn change(&mut self, id: &str, o: &Json) -> Res<String> {
        let p = self.list.iter_mut().find(|p| p.id == id).ok_or_else(|| AppError::not_found("Telefonul nu mai este asociat."))?;
        if let Some(n) = o.get("name").and_then(|n| n.as_str()) {
            p.name = clean_name(n);
        }
        if let Some(Json::Bool(v)) = o.get("view") {
            p.view = *v;
        }
        let name = p.name.clone();
        self.save();
        Ok(name)
    }
    pub fn remove(&mut self, id: &str) {
        self.list.retain(|p| p.id != id);
        self.save();
    }
    pub fn payload(&self, online: impl Fn(&str) -> bool) -> Json {
        let one = |p: &Phone| jobj! { "id" => p.id.clone(), "name" => p.name.clone(), "added" => p.added.clone(), "seen" => p.seen.clone(), "view" => p.view, "online" => online(&p.id) };
        jobj! { "ok" => true, "auto" => self.auto, "phones" => Json::Arr(self.list.iter().map(one).collect()) }
    }
}
