//! Starea aplicației: setări validate, conținutul proiectat, traduceri multiple, clienți SSE, istoric (doar în memorie), layouturi, texte, programe, profil.
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::bible::{index_of_code, Bible};
use crate::config::Config;
use crate::defaults::defaults;
use crate::errors::{AppError, Res};
use crate::json::Json;
use crate::library;
use crate::phones::{Phone, Phones};
use crate::storage;
use crate::util::{clamp_chars, is_bible_id, now_iso, now_ms, rand_hex};

pub const HIST_MAX: usize = 60;
pub const STORES: [&str; 3] = ["texts", "programs", "prog"];
/// „Layoutul”: poziții, mărimi și ce se afișează. O „scenă” păstrează toate setările proiecției.
const LAYOUT_KEYS: &[&str] = &[
    "margin", "align", "maxFont", "idleMode", "showLabel", "clockStyle", "format24", "showSeconds", "blinkColon", "clockSize", "clockFont", "clockPos", "showDate", "dateStyle", "title", "titleSize", "cdOn", "cdTime",
    "cdLabel", "tickOn", "tickText", "tickSpeed", "logoOn", "logoFile", "logoPos", "logoSize", "idleLogo", "mainMulti", "labelPos", "labelSize", "valign", "boxX", "boxY", "boxW", "boxH", "clockX", "clockY", "logoX", "logoY",
];

pub struct Paths {
    pub data: PathBuf,
    pub bibles: PathBuf,
    pub staging: PathBuf,
    pub media: PathBuf,
    pub store: PathBuf,
}
pub struct Staged {
    pub path: PathBuf,
    pub original: String,
}
#[derive(Clone, PartialEq)]
pub struct Ref {
    pub book: String,
    pub chapter: u32,
    pub verse: u32,
    pub to: Option<u32>,
}
fn int_of(j: Option<&Json>) -> Option<u32> {
    match j {
        Some(Json::Num(n)) if *n >= 0.0 && n.fract() == 0.0 && *n < 1.0e6 => Some(*n as u32),
        Some(Json::Str(s)) if !s.is_empty() && s.len() <= 6 && s.bytes().all(|c| c.is_ascii_digit()) => s.parse().ok(),
        _ => None,
    }
}
impl Ref {
    pub fn from_json(j: Option<&Json>) -> Option<Ref> {
        let j = j?;
        let book = j.get("book")?.as_str()?.to_string();
        index_of_code(&book)?;
        let (chapter, verse) = (int_of(j.get("chapter"))?, int_of(j.get("verse"))?);
        Some(Ref { book, chapter, verse, to: int_of(j.get("to")).filter(|t| *t > verse) })
    }
    pub fn to_json(&self) -> Json {
        let mut o = jobj! { "book" => self.book.clone(), "chapter" => self.chapter, "verse" => self.verse };
        if let Some(t) = self.to {
            o.set("to", Json::from(t));
        }
        o
    }
}

#[derive(Default)]
pub struct Content {
    pub visible: bool,
    pub label: String,
    pub text: String,
    pub rf: Option<Ref>,
    pub is_text: bool,
    pub hl: Vec<u32>,
    pub read: Option<(u64, u32)>,
    pub mask: u32,
}
#[derive(Clone)]
pub struct HistItem {
    pub label: String,
    pub text: String,
    pub is_text: bool,
    pub rf: Option<Ref>,
}
/// panel = panoul de control (execută comenzi); phone = telefonul asociat; trusted = a dat PIN-ul sau cheia lui; live = fereastra de proiecție (nu previzualizarea, nu OBS)
#[derive(Clone, Default)]
pub struct Who {
    pub lan: bool,
    pub panel: bool,
    pub live: bool,
    /// Un ecran din rețea (ecran.rs).
    pub screen: bool,
    pub trusted: bool,
    pub phone: Option<String>,
}
pub type Reply = Result<Json, String>;
pub struct Client {
    pub id: u64,
    pub lan: bool,
    pub who: Who,
    pub tx: Sender<Arc<str>>,
}
#[derive(Clone)]
struct Layout {
    id: String,
    name: String,
    created: String,
    updated: String,
    full: bool,
    settings: Json,
    ui_layout: Json,
}

pub struct Inner {
    pub paths: Paths,
    pub settings: Json,
    pub content: Content,
    pub history: Vec<HistItem>,
    pub bible: Option<Arc<Bible>>,
    pub bible_id: Option<String>,
    pub bible_path: Option<PathBuf>,
    pub env_bible: Option<PathBuf>,
    pub cache: Vec<(String, Arc<Bible>)>,
    pub staged: HashMap<String, Staged>,
    pub clients: Vec<Client>,
    pub plugins: crate::plugins::Plugins,
    pub phones: Phones,
    calls: HashMap<String, Sender<Reply>>,
    client_seq: u64,
    dirty: bool,
    native_live: bool,
}

pub struct App {
    pub cfg: Config,
    inner: Mutex<Inner>,
    pub lan: crate::lan::Lan,
    pub live_window: Mutex<Option<std::process::Child>>,
    /// Fereastra nativă este deschisă; `raise` o aduce în față când aplicația e pornită a doua oară.
    pub native: std::sync::atomic::AtomicBool,
    pub raise: std::sync::atomic::AtomicBool,
    /// Proiecția cerută din afară (panoul din browser, telefonul): deschisă sau închisă. `poke` trezește fereastra nativă.
    pub ask_show: Mutex<Option<bool>>,
    pub poke: Mutex<Option<Box<dyn Fn() + Send>>>,
}

impl App {
    /// Trezește fereastra nativă, dacă este deschisă.
    pub fn poke(&self) {
        if let Some(f) = &*self.poke.lock().unwrap_or_else(|e| e.into_inner()) {
            f();
        }
    }
    pub fn new(cfg: Config) -> Res<App> {
        let mut data = cfg.data.clone();
        if fs::create_dir_all(data.join("bibles")).is_err() {
            data = std::env::temp_dir().join("Scriptora");
            fs::create_dir_all(data.join("bibles")).map_err(|e| AppError::internal(format!("Nu pot crea folderul de date {}: {}", data.display(), e)))?;
        }
        let bibles = data.join("bibles");
        let paths = Paths { staging: bibles.join(".staging"), media: data.join("media"), store: data.join("store"), bibles, data: data.clone() };
        for d in [&paths.staging, &paths.media, &paths.store, &data.join("logs")] {
            let _ = fs::create_dir_all(d);
        }
        let plugins = crate::plugins::Plugins::new(&data, &paths.store);
        let mut inner = Inner {
            paths,
            plugins,
            phones: Phones::new(data.join("phones.json")),
            calls: HashMap::new(),
            settings: defaults(),
            content: Content::default(),
            history: Vec::new(),
            bible: None,
            bible_id: None,
            bible_path: None,
            env_bible: cfg.env_bible.clone(),
            cache: Vec::new(),
            staged: HashMap::new(),
            clients: Vec::new(),
            client_seq: 0,
            dirty: false, native_live: false,
        };
        inner.adopt_old();
        if let Some(d) = storage::read_json(&data.join("settings.json")) {
            inner.merge(&d);
        }
        library::init_library(&mut inner);
        Ok(App { cfg, inner: Mutex::new(inner), lan: Default::default(), live_window: Mutex::new(None), native: Default::default(), raise: Default::default(), ask_show: Default::default(), poke: Default::default() })
    }
    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Scrie setările dacă s-au schimbat. Un fir le verifică de câteva ori pe secundă, deci mișcarea unui cursor nu înseamnă zeci de scrieri.
    pub fn flush(&self) {
        let (path, text) = {
            let mut st = self.lock();
            if !st.dirty {
                return;
            }
            st.dirty = false;
            (st.paths.data.join("settings.json"), st.settings.dump())
        };
        if let Err(e) = storage::atomic_write(&path, text.as_bytes()) {
            storage::error(&format!("Nu pot salva setările: {}", e));
        }
    }
    pub fn local_clients(&self) -> usize {
        self.lock().clients.iter().filter(|c| !c.lan).count()
    }
}

pub fn bible_list(j: Option<&Json>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in j.and_then(|x| x.as_arr()).into_iter().flatten().filter_map(|v| v.as_str()) {
        if is_bible_id(s) && !out.iter().any(|x| x == s) && out.len() < 4 {
            out.push(s.to_string());
        }
    }
    out
}
fn multi(j: Option<&Json>) -> &'static str {
    if j.and_then(|x| x.as_str()) == Some("columns") {
        "columns"
    } else {
        "stack"
    }
}
/// Doar chei cunoscute, cu tipul corect: o valoare greșită este ignorată, nu ajunge niciodată pe ecran.
pub fn clean_settings(upd: &Json) -> Vec<(String, Json)> {
    let base = defaults();
    let mut out = Vec::new();
    for (k, v) in upd.as_obj().into_iter().flatten() {
        let d = match base.get(k) {
            Some(d) => d,
            None => continue,
        };
        let c = match (k.as_str(), d, v) {
            ("mainBibles", _, _) => Json::Arr(bible_list(Some(v)).into_iter().map(Json::from).collect()),
            ("mainMulti", _, _) => Json::from(multi(Some(v))),
            ("ui" | "plug", _, Json::Obj(_)) => v.clone(),
            (_, Json::Num(_), Json::Num(n)) if n.is_finite() => v.clone(),
            (_, Json::Bool(_), Json::Bool(_)) => v.clone(),
            (_, Json::Str(_), Json::Str(s)) if s.len() <= 80_000 => v.clone(),
            _ => continue,
        };
        out.push((k.clone(), c));
    }
    out
}

impl Inner {
    /// Prima pornire după 1.x: preia setările și layouturile contului root (sau ale utilizatorului implicit). Fișierele vechi rămân neatinse.
    fn adopt_old(&self) {
        let d = &self.paths.data;
        if d.join("settings.json").exists() {
            return;
        }
        let id = |f: &str, get: fn(&Json) -> Option<String>| storage::read_json(&d.join(f)).as_ref().and_then(get).filter(|s| crate::util::is_hex(s, 8));
        let dir = id("accounts.json", |j| Some(j.get("root")?.get("id")?.as_str()?.to_string()))
            .map(|i| d.join("accounts").join(i))
            .or_else(|| id("users.json", |j| Some(j.get("default")?.as_str()?.to_string())).map(|i| d.join("users").join(i)));
        if let Some(dir) = dir.filter(|p| p.is_dir()) {
            for f in ["settings.json", "layouts.json"] {
                let _ = fs::copy(dir.join(f), d.join(f));
            }
            storage::info(&format!("Setările din versiunea anterioară au fost preluate din {}.", dir.display()));
        }
    }
    pub fn merge(&mut self, upd: &Json) {
        for (k, v) in clean_settings(upd) {
            self.settings.set(&k, v);
        }
    }
    pub fn save_soon(&mut self) {
        self.dirty = true;
    }

    // ---------------------------------------------------------------- conținutul proiectat
    pub fn update(&mut self, b: &Json) {
        let c = &mut self.content;
        if let Some(Json::Bool(v)) = b.get("visible") {
            c.visible = *v;
        }
        if let Some(Json::Str(s)) = b.get("label") {
            c.label = clamp_chars(s, 400);
        }
        if let Some(Json::Str(s)) = b.get("text") {
            // conținut nou: fără evidențieri vechi
            *c = Content { visible: c.visible, label: std::mem::take(&mut c.label), text: clamp_chars(s, 40_000), rf: Ref::from_json(b.get("ref")), is_text: b.str_or("kind", "") == "text", ..Default::default() };
        }
        if let Some(Json::Arr(a)) = b.get("hl") {
            c.hl.clear();
            for n in a.iter().filter_map(|x| int_of(Some(x))) {
                if !c.hl.contains(&n) && c.hl.len() < 400 {
                    c.hl.push(n);
                }
            }
        }
        if let Some(r) = b.get("read") {
            c.read = int_of(r.get("wpm")).filter(|w| *w > 0).map(|w| (now_ms(), w.clamp(20, 400)));
        }
        if let Some(Json::Num(n)) = b.get("mask") {
            c.mask = n.round().clamp(0.0, 100.0) as u32;
        }
    }
    /// Cu traduceri alese și o referință, versetul se citește din fiecare traducere la fiecare trimitere: schimbarea setărilor se vede imediat.
    fn derive(&mut self) -> (String, Vec<(String, String)>) {
        let ids = bible_list(self.settings.get("mainBibles"));
        let mut items: Vec<(String, String)> = Vec::new();
        if let (false, Some(r)) = (ids.is_empty(), self.content.rf.clone()) {
            let numbered = self.settings.get("vnum").map(|v| v.truthy()).unwrap_or(true);
            for id in &ids {
                if let (Some(b), Some(bk)) = (library::bible_by_id(self, id), index_of_code(&r.book)) {
                    if let Some(t) = b.verses(bk, r.chapter, r.verse, r.to, numbered) {
                        items.push((b.name.clone(), t));
                    }
                }
            }
        }
        match items.first() {
            None => (self.content.text.clone(), Vec::new()),
            Some(f) => (f.1.clone(), if items.len() > 1 { items } else { Vec::new() }),
        }
    }
    /// `lan`: pentru telefoane, fără setări.
    pub fn payload(&mut self, lan: bool) -> Json {
        let (text, texts) = self.derive();
        let c = &self.content;
        let mut o = jobj! {
            "visible" => c.visible, "label" => c.label.clone(), "text" => text,
            "texts" => texts.into_iter().map(|(n, t)| jobj! { "name" => n, "text" => t }).collect::<Vec<Json>>(),
            "multi" => multi(self.settings.get("mainMulti")), "kind" => if c.is_text { "text" } else { "verse" },
            "ref" => c.rf.as_ref().map(|r| r.to_json()).unwrap_or(Json::Null),
            "hl" => c.hl.iter().map(|n| Json::from(*n)).collect::<Vec<Json>>(),
            "read" => c.read.map(|(t0, wpm)| jobj! { "t0" => t0, "wpm" => wpm }).unwrap_or(Json::Null),
            "mask" => c.mask
        };
        if !lan {
            o.set("settings", self.settings.clone());
        }
        o
    }
    pub fn add_client(&mut self, who: Who) -> (u64, Receiver<Arc<str>>) {
        let lan = who.lan;
        let (tx, rx) = channel();
        self.client_seq += 1;
        let _ = tx.send(format!("data: {}\n\n", self.payload(lan).dump()).into());
        let (panel, live) = (who.panel, who.live);
        self.clients.push(Client { id: self.client_seq, lan, who, tx: tx.clone() });
        if live {
            self.tell_live();
        }
        if panel {
            let _ = tx.send(format!("event: live\ndata: {{\"n\":{}}}\n\n", self.live_count()).into());
        }
        (self.client_seq, rx)
    }
    pub fn drop_client(&mut self, id: u64) {
        let live = self.clients.iter().any(|c| c.id == id && c.who.live);
        self.clients.retain(|c| c.id != id);
        if live {
            self.tell_live();
        }
    }
    pub fn live_count(&self) -> usize {
        self.clients.iter().filter(|c| c.who.live).count() + self.native_live as usize
    }
    /// Fereastra nativă de proiecție s-a deschis sau s-a închis.
    pub fn set_native_live(&mut self, on: bool) {
        if self.native_live != on {
            self.native_live = on;
            self.tell_live();
        }
    }
    fn tell_live(&mut self) {
        let n = self.live_count();
        self.send("live", &jobj! { "n" => n }, |w| w.panel);
    }
    pub fn broadcast(&mut self) {
        for lan in [false, true] {
            if self.clients.iter().any(|c| c.lan == lan) {
                let m: Arc<str> = format!("data: {}\n\n", self.payload(lan).dump()).into();
                self.clients.retain(|c| c.lan != lan || c.tx.send(m.clone()).is_ok());
            }
        }
    }
    /// O comandă de la telecomandă, executată de panou (respectă Freeze, programul și diapozitivele).
    pub fn command(&mut self, cmd: &Json) -> usize {
        self.send("cmd", cmd, |w| w.panel)
    }
    fn send(&mut self, event: &str, data: &Json, to: impl Fn(&Who) -> bool) -> usize {
        let m: Arc<str> = format!("event: {}\ndata: {}\n\n", event, data.dump()).into();
        self.clients.retain(|c| !to(&c.who) || c.tx.send(m.clone()).is_ok());
        self.clients.iter().filter(|c| to(&c.who)).count()
    }
    /// Un telefon întreabă partea din panou a unui plugin. Răspunsul vine pe canalul întors (`end_call` la final).
    pub fn call(&mut self, id: &str, data: Json, phone: Option<&Phone>) -> Res<(String, Receiver<Reply>)> {
        self.plugins.must_run(id)?;
        let (tx, rx) = channel();
        let rid = rand_hex(8);
        if self.send("plug", &jobj! { "id" => id, "rid" => rid.clone(), "phone" => Phone::brief(phone), "data" => data }, |w| w.panel) == 0 {
            return Err(AppError::new(409, "Panoul de control nu este deschis pe calculator.", ""));
        }
        self.calls.insert(rid.clone(), tx);
        Ok((rid, rx))
    }
    pub fn end_call(&mut self, rid: &str) {
        self.calls.remove(rid);
    }
    pub fn reply(&mut self, rid: &str, r: Reply) {
        if let Some(tx) = self.calls.remove(rid) {
            let _ = tx.send(r);
        }
    }
    /// Mesaje fără răspuns: de la panou la telefoane; de la panou sau telefon la ecranul de proiecție.
    pub fn push(&mut self, id: &str, data: Json, to: Option<&str>) -> Res<usize> {
        self.plugins.must_run(id)?;
        Ok(self.send("plug", &jobj! { "id" => id, "data" => data }, |w| w.lan && w.trusted && to.map(|t| w.phone.as_deref() == Some(t)).unwrap_or(true)))
    }
    pub fn to_live(&mut self, id: &str, data: Json, phone: Option<&Phone>, lan: bool) -> Res<usize> {
        self.plugins.must_run(id)?;
        Ok(self.send("plug", &jobj! { "id" => id, "phone" => Phone::brief(phone), "data" => data }, |w| !w.lan && (lan || !w.panel)))
    }
    pub fn phones_payload(&self) -> Json {
        self.phones.payload(|id| self.clients.iter().any(|c| c.who.phone.as_deref() == Some(id)))
    }
    /// Un telefon scos sau schimbat: conexiunea lui se reia, deci află imediat.
    pub fn drop_phone(&mut self, id: &str) {
        self.clients.retain(|c| c.who.phone.as_deref() != Some(id));
    }
    /// Pluginurile s-au schimbat: paginile deschise se reîncarcă singure.
    pub fn plugins_changed(&mut self) {
        let m: Arc<str> = "event: plugins\ndata: {}\n\n".into();
        self.clients.retain(|c| c.tx.send(m.clone()).is_ok());
    }
    pub fn clear_projection(&mut self) {
        self.content = Content::default();
        self.broadcast();
    }
    pub fn hist_push(&mut self, h: HistItem) {
        self.history.retain(|x| x.label != h.label || x.text != h.text);
        self.history.insert(0, h);
        self.history.truncate(HIST_MAX);
    }

    // ---------------------------------------------------------------- layouturi și scene
    fn layouts(&self) -> Vec<Layout> {
        let d = storage::read_json(&self.paths.data.join("layouts.json")).unwrap_or(Json::Null);
        Inner::parse_layouts(d.get("layouts"))
    }
    fn parse_layouts(j: Option<&Json>) -> Vec<Layout> {
        let one = |l: &Json| {
            let (id, name) = (l.str_or("id", ""), l.str_or("name", ""));
            let settings = l.get("settings").filter(|s| s.is_obj()).cloned().unwrap_or_else(Json::obj);
            let ui_layout = l.get("ui").and_then(|u| u.get("layout")).cloned().unwrap_or(Json::Null);
            let full = l.get("full").map(|x| x.truthy()).unwrap_or(false);
            Some(Layout { id, name, created: l.str_or("created", ""), updated: l.str_or("updated", ""), full, settings, ui_layout }).filter(|l| !l.id.is_empty() && !l.name.is_empty())
        };
        j.and_then(|x| x.as_arr()).into_iter().flatten().filter_map(one).collect()
    }
    fn layouts_json(all: &[Layout]) -> Json {
        let one = |l: &Layout| {
            let mut o = Inner::brief_of(l);
            o.set("settings", l.settings.clone());
            o.set("ui", jobj! { "layout" => l.ui_layout.clone() });
            o
        };
        Json::Arr(all.iter().map(one).collect())
    }
    fn save_layouts(&self, all: &[Layout]) -> Res<()> {
        Ok(storage::write_json(&self.paths.data.join("layouts.json"), &jobj! { "version" => 2, "layouts" => Inner::layouts_json(all) })?)
    }
    fn brief_of(l: &Layout) -> Json {
        jobj! { "id" => l.id.clone(), "name" => l.name.clone(), "created" => l.created.clone(), "updated" => l.updated.clone(), "full" => l.full }
    }
    pub fn brief(&self) -> Json {
        Json::Arr(self.layouts().iter().map(Inner::brief_of).collect())
    }
    fn in_layout(k: &str, full: bool) -> bool {
        if full {
            k != "ui"
        } else {
            LAYOUT_KEYS.contains(&k)
        }
    }
    fn snapshot(&self, full: bool) -> (Json, Json) {
        let mut s = Json::obj();
        for (k, v) in self.settings.as_obj().into_iter().flatten().filter(|(k, _)| Inner::in_layout(k, full)) {
            s.set(k, v.clone());
        }
        (s, self.settings.get("ui").and_then(|u| u.get("layout")).filter(|l| l.truthy()).cloned().unwrap_or(Json::Null))
    }
    fn layout_name(name: Option<&Json>, all: &[Layout], full: bool, except: &str) -> Res<String> {
        let nm = match name {
            None | Some(Json::Null) => String::new(),
            Some(Json::Str(s)) if s.is_empty() => String::new(),
            Some(Json::Str(s)) => Some(s.split_whitespace().collect::<Vec<&str>>().join(" ")).filter(|n| (1..=40).contains(&n.chars().count())).ok_or_else(|| AppError::bad("Numele trebuie să aibă între 1 și 40 de caractere."))?,
            _ => return Err(AppError::bad("Numele trebuie să aibă între 1 și 40 de caractere.")),
        };
        if nm.is_empty() {
            let w = if full { "Scena" } else { "Layout" };
            return Ok((1..).map(|n| format!("{} {}", w, n)).find(|n| !all.iter().any(|l| l.name == *n)).unwrap_or_default());
        }
        if all.iter().any(|l| l.id != except && l.name.to_lowercase() == nm.to_lowercase()) {
            return Err(AppError::bad("Există deja un layout cu acest nume."));
        }
        Ok(nm)
    }
    pub fn save_layout(&mut self, name: Option<&Json>, full: bool) -> Res<String> {
        let mut all = self.layouts();
        if all.len() >= 100 {
            return Err(AppError::bad("Maximum 100 de layouturi."));
        }
        let (settings, ui_layout) = self.snapshot(full);
        let l = Layout { id: rand_hex(4), name: Inner::layout_name(name, &all, full, "")?, created: now_iso(), updated: now_iso(), full, settings, ui_layout };
        let id = l.id.clone();
        all.push(l);
        self.save_layouts(&all)?;
        Ok(id)
    }
    fn edit(&self, id: &str, f: impl FnOnce(&mut Vec<Layout>, usize) -> Res<()>) -> Res<()> {
        let mut all = self.layouts();
        let i = all.iter().position(|l| l.id == id).ok_or_else(|| AppError::not_found("Layoutul nu există."))?;
        f(&mut all, i)?;
        self.save_layouts(&all)
    }
    pub fn overwrite_layout(&self, id: &str) -> Res<()> {
        self.edit(id, |all, i| {
            let (s, u) = self.snapshot(all[i].full);
            all[i].settings = s;
            all[i].ui_layout = u;
            all[i].updated = now_iso();
            Ok(())
        })
    }
    pub fn rename_layout(&self, id: &str, name: &str) -> Res<()> {
        self.edit(id, |all, i| {
            let nm = Json::from(if name.is_empty() { " " } else { name });
            all[i].name = Inner::layout_name(Some(&nm), all, false, id)?;
            all[i].updated = now_iso();
            Ok(())
        })
    }
    pub fn delete_layout(&self, id: &str) -> Res<()> {
        self.edit(id, |all, i| {
            all.remove(i);
            Ok(())
        })
    }
    pub fn apply_layout(&mut self, id: &str) -> Res<()> {
        let l = self.layouts().into_iter().find(|l| l.id == id).ok_or_else(|| AppError::not_found("Layoutul nu există."))?;
        for (k, v) in clean_settings(&l.settings) {
            if Inner::in_layout(&k, l.full) {
                self.settings.set(&k, v);
            }
        }
        let mut ui = self.settings.get("ui").cloned().unwrap_or_else(Json::obj);
        if l.ui_layout.truthy() {
            ui.set("layout", l.ui_layout);
        } else {
            ui.remove("layout");
        }
        self.settings.set("ui", ui);
        self.save_soon();
        self.broadcast();
        Ok(())
    }

    // ---------------------------------------------------------------- profil complet
    pub fn store_file(&self, name: &str) -> PathBuf {
        self.paths.store.join(format!("{}.json", name))
    }
    pub fn export_profile(&self) -> Json {
        let mut stores = Json::obj();
        for s in STORES {
            if let Some(v) = storage::read_json(&self.store_file(s)).filter(|v| *v != Json::Null) {
                stores.set(s, v);
            }
        }
        jobj! { "app" => "Scriptora", "version" => 2, "created" => now_iso(), "settings" => self.settings.clone(), "layouts" => Inner::layouts_json(&self.layouts()), "stores" => stores }
    }
    pub fn import_profile(&mut self, p: &Json) -> Res<()> {
        let s = match p.get("settings") {
            Some(s) if s.is_obj() && p.str_or("app", "") == "Scriptora" => s.clone(),
            _ => return Err(AppError::bad("Fișierul nu este un profil Scriptora.")),
        };
        self.settings = defaults();
        self.merge(&s);
        if p.get("layouts").and_then(|l| l.as_arr()).is_some() {
            self.save_layouts(&Inner::parse_layouts(p.get("layouts")))?;
        }
        for name in STORES {
            if let Some(v) = p.get("stores").and_then(|s| s.get(name)) {
                storage::write_json(&self.store_file(name), v)?;
            }
        }
        self.save_soon();
        self.broadcast();
        Ok(())
    }
}
