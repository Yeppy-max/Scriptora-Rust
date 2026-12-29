//! Panoul de control: starea și tot ce știe să facă. Desenarea stă în view.rs, settings.rs, dialogs.rs și editor.rs.
use super::dialogs::Modal;
use super::engine::Eng;
use super::gfx::*;
use super::live::Live;
use super::plat::*;
use super::prefs::{self, pretty, Prefs};
use super::show::{self, Hear, Say, Show};
use super::songs::{self, Song};
use super::sys::{Display, Waker};
use super::ui::{id, Kind, Ui};
use crate::json::Json;
use crate::util::norm;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub type Job = Box<dyn FnOnce(&mut Panel) + Send>;
pub struct Book {
    pub code: String,
    pub name: String,
    pub i: usize,
    pub chs: Vec<u32>,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Rf {
    pub book: String,
    pub chapter: u32,
    pub verse: u32,
    pub to: Option<u32>,
}
impl Rf {
    pub fn of(j: Option<&Json>) -> Option<Rf> {
        let j = j?;
        let n = |k: &str| j.get(k).and_then(|v| v.as_i64()).map(|v| v as u32);
        Some(Rf { book: j.get("book")?.as_str()?.into(), chapter: n("chapter")?, verse: n("verse")?, to: n("to") })
    }
    pub fn json(&self) -> Json {
        let mut o = jobj! { "book" => self.book.clone(), "chapter" => self.chapter, "verse" => self.verse };
        if let Some(t) = self.to {
            o.set("to", Json::from(t));
        }
        o
    }
}
/// Ceva ce se poate proiecta: verset, interval, strofă.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Shot {
    pub label: String,
    pub text: String,
    pub rf: Option<Rf>,
    pub song: bool,
    pub tid: String,
}
impl Shot {
    pub fn of(j: &Json) -> Option<Shot> {
        Some(Shot { label: j.get("label")?.as_str()?.into(), text: j.get("text")?.as_str()?.into(), rf: Rf::of(j.get("ref")), song: j.str_or("kind", "") == "text", tid: j.str_or("tid", "") })
    }
    pub fn json(&self) -> Json {
        let mut o = jobj! { "label" => self.label.clone(), "text" => self.text.clone() };
        if let Some(r) = &self.rf {
            o.set("ref", r.json());
        }
        if self.song {
            o.set("kind", Json::from("text"));
        }
        if !self.tid.is_empty() {
            o.set("tid", Json::from(self.tid.as_str()));
        }
        o
    }
}
pub fn shots(j: &Json) -> Vec<Shot> {
    j.as_arr().map(|a| a.iter().filter_map(Shot::of).collect()).unwrap_or_default()
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Chapter,
    Search,
    Text,
}
#[derive(Clone, Default, Debug)]
pub struct Item {
    pub v: u32,
    pub text: String,
    pub part: String,
    pub book: String,
    pub name: String,
    pub chapter: u32,
    pub spans: Vec<(usize, usize)>,
    pub score: Option<i64>,
}
impl Item {
    pub fn hit(j: &Json) -> Item {
        let n = |k: &str| j.get(k).and_then(|v| v.as_i64()).unwrap_or(0) as u32;
        let spans = j.get("spans").and_then(|s| s.as_arr()).map(|a| a.iter().filter_map(|p| p.as_arr()).filter_map(|p| Some((p.first()?.as_i64()? as usize, p.get(1)?.as_i64()? as usize))).collect()).unwrap_or_default();
        Item { v: n("verse"), text: j.str_or("text", ""), book: j.str_or("book", ""), name: j.str_or("bookName", ""), chapter: n("chapter"), spans, score: j.get("score").and_then(|s| s.as_i64()), ..Default::default() }
    }
    pub fn label(&self) -> String {
        format!("{} {}:{}", self.name, self.chapter, self.v)
    }
}
#[derive(Default, Clone)]
pub struct Cur {
    pub book: String,
    pub name: String,
    pub chapter: u32,
    pub title: String,
}
pub struct Lay {
    pub id: String,
    pub name: String,
    pub full: bool,
}
struct Undo {
    before: Vec<(String, Json)>,
    after: Vec<(String, Json)>,
    at: Instant,
}
#[derive(Default)]
pub struct Auto {
    pub on: bool,
    pub k: usize,
    pub order: Vec<usize>,
    pub next: Option<Instant>,
}
struct Run {
    name: String,
    steps: Vec<String>,
    i: usize,
    at: Instant,
}
/// O sugestie sub bara de căutare: titlu, text și ce se întâmplă la clic.
pub struct Sug {
    pub a: String,
    pub b: String,
    pub go: Go,
}
#[derive(Clone, Debug)]
pub enum Go {
    Submit,
    Song(String),
    Verse(String, u32, u32),
}
pub struct Panel {
    pub eng: Eng,
    pub ui: Ui,
    pub d: Display,
    pub win: Wid,
    pub icon: Arc<Image>,
    pub logo: Image,
    pub logos: HashMap<u32, Arc<Image>>,
    pub waker: Waker,
    jobs: (Sender<Job>, Receiver<Job>),
    pub st: Arc<Json>,
    pub sts: Json,
    pub pf: Prefs,
    pf_at: Option<Instant>,
    undos: Vec<Undo>,
    redos: Vec<Undo>,
    pub info: Json,
    pub lib: Json,
    pub books: Vec<Book>,
    pub bk: Option<usize>,
    pub mode: Mode,
    pub cur: Cur,
    pub items: Vec<Item>,
    pub idx: i32,
    pub idx2: i32,
    pub pages: Option<(Shot, Vec<String>, usize)>,
    pub frozen: bool,
    pub hist: Vec<Shot>,
    pub journal: Option<(Instant, Vec<(Duration, String)>)>,
    pub prog: Vec<Shot>,
    pub prog_i: i32,
    pub progs: Vec<(String, Vec<Shot>)>,
    pub ap: Auto,
    pub songs: Vec<Song>,
    hay: Vec<(String, String)>,
    pub song_view: Vec<usize>,
    pub song_dirs: Vec<(String, usize)>,
    pub song_dir: String,
    pub song_sel: String,
    pub lays: Vec<Lay>,
    pub scene: String,
    pub related: Option<Vec<Item>>,
    rel_at: Option<Instant>,
    pub media: Vec<String>,
    pub thumbs: HashMap<String, Option<Arc<Image>>>,
    /// Textul din căutare s-a schimbat și încă nu a fost căutat.
    pub fresh: bool,
    refocus: bool,
    pub mons: (Instant, Vec<super::plat::Monitor>),
    pub show: Option<Show>,
    hear: (Sender<Hear>, Receiver<Hear>),
    pub prev: Live,
    prev_fr: Frame,
    pub prev_im: Arc<Image>,
    prev_at: Option<Instant>,
    pub status: (String, bool, Instant),
    // câmpurile
    pub q: String,
    pub bf: String,
    pub nch: String,
    pub nv: String,
    pub sq: String,
    pub sr: usize,
    pub sopt: [bool; 3],
    pub tf: String,
    pub sug: Vec<Sug>,
    sug_at: Option<Instant>,
    pub modals: Vec<Modal>,
    pub drawer: Option<super::settings::Drawer>,
    pub tab: usize,
    pub editor: Option<super::editor::Editor>,
    pub arr: bool,
    pub drag: Option<super::editor::Drag>,
    pub capture: Option<String>,
    pub kb_note: String,
    run: Option<Run>,
    pub welcome: Option<super::dialogs::Welcome>,
    pub quit: bool,
    pub importing: bool,
    pub dropped: Vec<PathBuf>,
    /// Așezarea pentru telefon, când e cazul.
    pub mob: Option<super::mobil::Mob>,
    /// Android: ce se face cu fișierele alese în fereastra sistemului.
    #[cfg(droid)]
    pub picking: Option<Box<dyn FnOnce(&mut Panel, Vec<PathBuf>)>>,
    pub list_to: Option<bool>, // la următorul desen: adu selecția în vedere (true = la mijloc)
    pub book_to: bool,
    /// Strofa proiectată: într-o cântare refrenul apare de mai multe ori cu același text.
    pub air: usize,
    pub web: String,
    pub later: Vec<Box<dyn FnOnce(&mut Panel)>>,
    pub bible_msg: (String, char),
}
const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
pub fn sup(n: u32) -> String {
    n.to_string().bytes().map(|b| SUP[(b - b'0') as usize]).collect()
}
pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    s.bytes().enumerate().fold(String::new(), |mut o, (i, b)| { if i > 0 && (s.len() - i) % 3 == 0 { o.push('.') } o.push(b as char); o })
}
/// Împarte un text lung în pagini, la sfârșit de propoziție dacă se poate.
pub fn paginate(t: &str, max: usize) -> Vec<String> {
    let mut s: Vec<char> = t.trim().chars().collect();
    let mut out = Vec::new();
    while s.len() > max {
        let w = &s[..max + 1];
        let last = |e: &[char]| w.windows(2).rposition(|p| e.contains(&p[0]) && p[1] == ' ').map(|i| i + 1).unwrap_or(0);
        let min = max * 45 / 100;
        let mut c = last(&['.', ';', '?', '!']);
        if c < min { c = last(&[',']) }
        if c < min { c = w.iter().rposition(|c| *c == ' ').unwrap_or(0) }
        if c == 0 { c = max }
        out.push(s[..c].iter().collect::<String>().trim().to_string());
        s = s[c..].iter().collect::<String>().trim().chars().collect();
    }
    if !s.is_empty() {
        out.push(s.into_iter().collect());
    }
    out
}

impl Panel {
    pub fn new(eng: Eng, mut d: Display, size: Option<(usize, usize)>, mobile: bool) -> Panel {
        let st = Arc::new(eng.0.lock().payload(false));
        let sts = st.get("settings").cloned().unwrap_or(Json::obj());
        let pf = Prefs::new(sts.get("ui"));
        let logo = crate::files::embedded("assets/logo.png").and_then(|d| super::img::decode(d).ok()).unwrap_or_default();
        let icon = Arc::new(crate::files::embedded("assets/icon.png").and_then(|d| super::img::decode(d).ok()).unwrap_or_default().scaled(128, 128));
        let m = d.monitors();
        let m = m.iter().find(|m| m.primary).copied().unwrap_or(m[0]);
        let (w, h) = size.unwrap_or(((m.w as usize * 88 / 100).clamp(900, 1760), (m.h as usize * 86 / 100).clamp(560, 1020)));
        let (w, h) = (w.min(m.w as usize), h.min(m.h as usize));
        let win = d.window(&WinOpt { title: "Scriptora", x: Some((m.x + (m.w - w as i32) / 2, m.y + (m.h - h as i32) / 2)), w, h, full: false, max: size.is_none() && m.w < 1500, min: if mobile { (320, 300) } else { (820, 520) }, icon: Some(&icon) });
        let media = eng.0.lock().paths.media.clone();
        let e2 = eng.clone();
        let web = format!("http://127.0.0.1:{}", eng.0.cfg.port);
        let waker = d.waker();
        let mut p = Panel {
            ui: Ui::new(d.scale), d, win, icon, logo, logos: HashMap::new(), waker, jobs: channel(), sts, pf, pf_at: None, undos: Vec::new(), redos: Vec::new(), info: Json::obj(), lib: Json::obj(), books: Vec::new(), bk: None, mode: Mode::Chapter, cur: Cur::default(), items: Vec::new(), idx: -1, idx2: -1,
            pages: None, frozen: false, hist: Vec::new(), journal: None, prog: Vec::new(), prog_i: -1, progs: Vec::new(), ap: Auto::default(), songs: Vec::new(), hay: Vec::new(), song_view: Vec::new(), song_dirs: Vec::new(), song_dir: String::new(), song_sel: String::new(), lays: Vec::new(),
            scene: String::new(), related: None, rel_at: None, media: Vec::new(), thumbs: HashMap::new(), fresh: false, refocus: false, mons: (Instant::now(), Vec::new()), show: None, hear: channel(), prev: Live::new(480, 270, true, media, Box::new(move |q| e2.lookup(q))), prev_fr: Frame::default(), prev_im: Arc::new(Image::new(1, 1)), prev_at: Some(Instant::now()),
            status: (String::new(), false, Instant::now()), q: String::new(), bf: String::new(), nch: "1".into(), nv: "1".into(), sq: String::new(), sr: 0, sopt: [false; 3], tf: String::new(), sug: Vec::new(), sug_at: None, modals: Vec::new(), drawer: None, tab: 0, editor: None, arr: false, drag: None,
            capture: None, kb_note: String::new(), run: None, welcome: None, quit: false, importing: false, dropped: Vec::new(), mob: if mobile { Some(Default::default()) } else { None }, #[cfg(droid)] picking: None, list_to: None, book_to: false, air: usize::MAX, st, eng, web, later: Vec::new(), bible_msg: (String::new(), 'i'),
        };
        p.apply_look();
        p.reload_bible();
        p.reload_stores();
        p.refresh_layouts();
        p.refresh_media();
        let s = p.st.clone();
        p.prev.update(s, &mut p.ui.fonts);
        if mobile {
            p.ui.touch = true;
            p.ui.focus = 0;
            p.mons = (Instant::now(), p.d.monitors());
        } else {
            p.focus_search();
        }
        p
    }
    /// Istoricul, programul și cântările, așa cum sunt pe disc.
    pub fn reload_stores(&mut self) {
        self.hist = self.eng.get("/api/history", &[]).get("items").map(shots).unwrap_or_default();
        self.prog = shots(&self.eng.store("prog"));
        self.progs = self.eng.store("programs").as_obj().map(|o| o.iter().map(|(k, v)| (k.clone(), shots(v))).collect()).unwrap_or_default();
        self.songs = self.eng.store("texts").as_arr().map(|a| a.iter().filter_map(|t| Some(Song { id: t.get("id")?.as_str()?.into(), title: t.get("title")?.as_str()?.into(), body: t.get("body")?.as_str()?.into(), dir: t.str_or("dir", "") })).collect()).unwrap_or_default();
        self.index_songs();
        self.refresh_layouts();
    }
    /// Lucru lung, pe alt fir; `f` întoarce ce trebuie făcut apoi în panou.
    pub fn spawn(&self, f: impl FnOnce(&Eng) -> Job + Send + 'static) {
        let (tx, eng, w) = (self.jobs.0.clone(), self.eng.clone(), self.waker.clone());
        std::thread::spawn(move || {
            let j = f(&eng);
            let _ = tx.send(j);
            w.wake();
        });
    }
    pub fn say(&mut self, m: impl Into<String>) {
        self.status = (m.into(), false, Instant::now());
        self.ui.wake(0);
    }
    pub fn fail(&mut self, m: impl Into<String>) {
        self.status = (m.into(), true, Instant::now());
        self.ui.wake(0);
    }
    pub fn focus_search(&mut self) {
        if self.mob.is_some() && self.ui.focus != id("q") && !self.q.is_empty() {
            return; // pe telefon tastatura nu apare neîntrebată
        }
        let n = self.q.len();
        self.ui.set_focus(id("q"), true, n);
    }

    // ---------------------------------------------------------------- setări
    pub fn set(&mut self, kv: Vec<(&str, Json)>) {
        self.set_all(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect(), true);
    }
    pub fn set_all(&mut self, kv: Vec<(String, Json)>, note: bool) {
        if note {
            let old = |k: &str| self.sts.get(k).cloned().unwrap_or(Json::Null);
            let ch: Vec<(String, Json, Json)> = kv.iter().filter(|(k, v)| self.sts.get(k) != Some(v)).map(|(k, v)| (k.clone(), old(k), v.clone())).collect();
            if !ch.is_empty() {
                let now = Instant::now();
                match self.undos.last_mut().filter(|u| now - u.at < Duration::from_millis(900) && u.after.len() == ch.len() && u.after.iter().zip(&ch).all(|(a, c)| a.0 == c.0)) {
                    Some(u) => { u.after = ch.into_iter().map(|c| (c.0, c.2)).collect(); u.at = now }
                    None => {
                        self.undos.push(Undo { before: ch.iter().map(|c| (c.0.clone(), c.1.clone())).collect(), after: ch.into_iter().map(|c| (c.0, c.2)).collect(), at: now });
                        if self.undos.len() > 200 {
                            self.undos.remove(0);
                        }
                    }
                }
                self.redos.clear();
            }
        }
        self.post(&jobj! { "settings" => Json::Obj(kv) });
    }
    pub fn undo(&mut self, redo: bool) {
        self.flush_ui();
        let (from, to) = if redo { (&mut self.redos, &mut self.undos) } else { (&mut self.undos, &mut self.redos) };
        match from.pop() {
            None => self.say(if redo { "Nimic de refăcut" } else { "Nimic de anulat" }),
            Some(mut u) => {
                let kv = if redo { u.after.clone() } else { u.before.clone() };
                u.at = Instant::now() - Duration::from_secs(9);
                to.push(u);
                self.set_all(kv, false);
                self.reload_prefs();
                self.say(if redo { "Refăcut" } else { "Anulat: ultima schimbare de setări" });
            }
        }
    }
    /// Trimite o schimbare motorului și împrospătează tot ce depinde de ea.
    pub fn post(&mut self, b: &Json) {
        self.eng.post("/api/state", b);
        self.sync();
    }
    pub fn sync(&mut self) {
        let p = Arc::new(self.eng.0.lock().payload(false));
        self.sts = p.get("settings").cloned().unwrap_or(Json::obj());
        self.st = p.clone();
        self.prev.update(p.clone(), &mut self.ui.fonts);
        self.prev_at = Some(Instant::now());
        if let Some(e) = &mut self.editor {
            e.live.update(p.clone(), &mut self.ui.fonts);
        }
        if let Some(s) = &self.show {
            s.say(Say::State(p));
        }
        self.ui.wake(0);
    }
    pub fn reload_prefs(&mut self) {
        self.pf = Prefs::new(self.sts.get("ui"));
        self.apply_look();
    }
    /// Preferințele panoului se scriu puțin mai târziu, ca trasul de margini să nu însemne sute de scrieri.
    pub fn save_ui(&mut self) {
        self.pf.pack();
        self.apply_look();
        self.pf_at = Some(Instant::now() + Duration::from_millis(200));
    }
    pub fn pref(&mut self, k: &str, v: Json) {
        self.pf.raw.set(k, v);
        self.save_ui();
    }
    pub fn flush_ui(&mut self) {
        if self.pf_at.take().is_some() {
            let raw = self.pf.raw.clone();
            self.set(vec![("ui", raw)]);
        }
    }
    pub fn apply_look(&mut self) {
        let u = &mut self.ui;
        u.p = self.pf.pal();
        u.fs = self.pf.n("fs").clamp(10.0, 24.0);
        u.rad = self.pf.n("radius");
        u.shadow = self.pf.on("shadow");
        u.motion = match self.pf.t("anim") { "off" => 0.0, "less" => 0.6, _ => 1.0 };
        u.wake(0);
    }

    // ---------------------------------------------------------------- Biblia și navigarea
    pub fn reload_bible(&mut self) {
        self.info = self.eng.get("/api/info", &[]);
        self.lib = self.eng.get("/api/bible/library", &[]);
        self.books = self.eng.get("/api/books", &[]).as_arr().map(|a| a.iter().map(|b| Book { code: b.str_or("code", ""), name: b.str_or("name", ""), i: b.get("i").and_then(|i| i.as_i64()).unwrap_or(0) as usize, chs: b.get("chs").and_then(|c| c.as_arr()).map(|c| c.iter().filter_map(|x| x.as_i64()).map(|x| x as u32).collect()).unwrap_or_default() }).collect()).unwrap_or_default();
        (self.bk, self.idx, self.idx2, self.mode, self.cur) = (None, -1, -1, Mode::Chapter, Cur::default());
        self.items.clear();
        self.related = None;
        let has = self.info.get("hasBible").map(|h| h.truthy()).unwrap_or(false);
        if has {
            if let Some((c, n)) = self.books.first().map(|b| (b.code.clone(), b.chs.first().copied().unwrap_or(1))) {
                self.load_chapter(&c, n, 1, false, false, None);
            }
            let s = format!("Biblie: {} · {} versete", self.info.str_or("name", ""), thousands(self.info.get("verses").and_then(|v| v.as_i64()).unwrap_or(0) as usize));
            self.say(s);
            self.welcome = None;
            // indexul pentru căutarea aproximativă se pregătește din timp
            self.spawn(|e| { let b = e.0.lock().bible.clone(); if let Some(b) = b { b.smart(); } Box::new(|_| {}) });
        } else {
            self.say("Nicio Biblie instalată");
            self.welcome = Some(Default::default());
        }
    }
    pub fn verse_row(&mut self, r: &Json) -> bool {
        if r.str_or("type", "") != "ref" {
            let m = r.str_or("msg", &r.str_or("error", "Nu am găsit."));
            self.fail(m);
            return false;
        }
        true
    }
    pub fn load_chapter(&mut self, book: &str, ch: u32, v: i64, sel: bool, proj: bool, to: Option<u32>) -> bool {
        let r = self.eng.get("/api/chapter", &[("book", book), ("chapter", &ch.to_string()), ("verse", &v.to_string())]);
        if !self.verse_row(&r) {
            return false;
        }
        self.set_chapter(&r, sel, proj, to);
        true
    }
    pub fn set_chapter(&mut self, r: &Json, sel: bool, proj: bool, to: Option<u32>) {
        self.fresh = false;
        let n = |k: &str| r.get(k).and_then(|v| v.as_i64()).map(|v| v as u32);
        self.mode = Mode::Chapter;
        self.cur = Cur { book: r.str_or("book", ""), name: r.str_or("bookName", ""), chapter: n("chapter").unwrap_or(1), ..Default::default() };
        let c = &self.cur;
        self.items = r.get("verses").and_then(|v| v.as_arr()).map(|a| a.iter().filter_map(|x| x.as_arr()).filter_map(|x| Some(Item { v: x.first()?.as_i64()? as u32, text: x.get(1)?.as_str()?.into(), book: c.book.clone(), name: c.name.clone(), chapter: c.chapter, ..Default::default() })).collect()).unwrap_or_default();
        let v = n("verse").unwrap_or(1);
        let at = |it: &[Item], v: u32| it.iter().position(|i| i.v == v).map(|i| i as i32);
        self.idx = if sel { at(&self.items, v).unwrap_or(0) } else { -1 };
        self.idx2 = if sel { to.or(n("to")).and_then(|t| at(&self.items, t)).unwrap_or(-1) } else { -1 };
        let code = self.cur.book.clone();
        self.bk = self.books.iter().position(|b| b.code == code).or(self.bk);
        self.book_to = true;
        self.nch = self.cur.chapter.to_string();
        self.nv = v.to_string();
        self.song_sel.clear();
        self.ui.scroll_top(id("list"));
        let s = format!("{} {} · {} versete", self.cur.name, self.cur.chapter, self.items.len());
        self.say(s);
        if sel {
            self.list_to = Some(true);
            if proj {
                self.show_sel();
            }
            self.relate();
        }
    }
    pub fn show_results(&mut self, r: &Json, kind: &str) {
        self.fresh = false;
        self.mode = Mode::Search;
        self.items = r.as_arr().map(|a| a.iter().map(Item::hit).collect()).unwrap_or_default();
        (self.idx, self.idx2) = (-1, -1);
        self.ui.scroll_top(id("list"));
        let s = format!("{} rezultate{} – ↑/↓ sau clic", self.items.len(), if kind.is_empty() { String::new() } else { format!(" {} – cele mai apropiate de ce ai scris", kind) });
        self.say(s);
    }
    /// Căutarea din bara principală: referință, cuvinte, citat aproximativ, titlu de cântare.
    pub fn submit(&mut self) {
        self.fresh = false;
        let v = self.q.trim().to_string();
        if v.is_empty() {
            return;
        }
        self.sug.clear();
        self.sug_at = None;
        let r = self.eng.lookup(&v);
        let ty = r.str_or("type", "");
        if ty == "ref" {
            let auto = self.pf.on("autoProject");
            self.set_chapter(&r, true, auto, None);
            self.focus_search();
            if !auto {
                let s = format!("Găsit: {} – apasă „Proiectează” / {}", self.sel_item().map(|s| s.label).unwrap_or_default(), pretty(self.pf.kb("show")));
                self.say(s);
            }
            return;
        }
        let song = self.find_song(&v);
        if let Some(i) = song.filter(|i| ty != "search" || norm(&self.songs[*i].title) == norm(&v)) {
            let id = self.songs[i].id.clone();
            self.open_song(&id, false);
        } else if ty == "search" || ty == "smart" {
            self.show_results(r.get("results").unwrap_or(&Json::Null), if ty == "smart" { "aproximative" } else { "" });
        } else {
            let m = r.str_or("msg", "Nu am găsit nimic.");
            self.fail(m);
            return;
        }
        self.focus_search();
    }
    pub fn typed_search(&mut self) {
        self.fresh = true;
        self.sug.clear();
        self.sug_at = if self.pf.on("suggest") && self.q.trim().chars().count() > 1 { Some(Instant::now() + Duration::from_millis(60)) } else { None };
    }
    fn suggest(&mut self) {
        let v = self.q.trim().to_string();
        self.sug.clear();
        if let Some(i) = self.find_song(&v) {
            let s = &self.songs[i];
            let first = songs::slides(&s.body).first().map(|s| s.text.replace('\n', " / ")).unwrap_or_default();
            self.sug.push(Sug { a: format!("♪ {}", s.title), b: first, go: Go::Song(s.id.clone()) });
        }
        let r = self.eng.lookup(&v);
        if r.str_or("type", "") == "ref" {
            let n = |k: &str| r.get(k).and_then(|v| v.as_i64());
            let vs = n("verse").unwrap_or(1);
            let t = r.get("verses").and_then(|v| v.as_arr()).and_then(|a| a.iter().filter_map(|x| x.as_arr()).find(|x| x.first().and_then(|n| n.as_i64()) == Some(vs))).and_then(|x| x.get(1)?.as_str()).unwrap_or("");
            self.sug.push(Sug { a: format!("{} {}:{}{}", r.str_or("bookName", ""), n("chapter").unwrap_or(0), vs, n("to").map(|t| format!("-{}", t)).unwrap_or_default()), b: t.into(), go: Go::Submit });
        } else {
            for h in r.get("results").and_then(|r| r.as_arr()).unwrap_or(&Vec::new()).iter().take(6).map(Item::hit) {
                self.sug.push(Sug { a: h.label(), b: h.text, go: Go::Verse(h.book, h.chapter, h.v) });
            }
        }
        self.ui.wake(0);
    }
    pub fn go(&mut self, g: Go) {
        self.sug.clear();
        match g {
            Go::Submit => self.submit(),
            Go::Song(i) => self.open_song(&i, false),
            Go::Verse(b, c, v) => { let p = self.pf.on("autoProject"); self.load_chapter(&b, c, v as i64, true, p, None); }
        }
    }
    pub fn search(&mut self, approx: bool) {
        let v = self.sq.trim().to_string();
        if v.is_empty() {
            return;
        }
        let rg = match self.sr { 1 => "ot".into(), 2 => "nt".into(), 3 => self.bk.map(|b| self.books[b].code.clone()).unwrap_or("bible".into()), _ => "bible".to_string() };
        let o = self.sopt.map(|b| if b { "1" } else { "0" });
        let mut r = if approx { Json::arr() } else { self.eng.get("/api/search", &[("q", &v), ("range", &rg), ("accent", o[0]), ("whole", o[1]), ("wild", o[2])]) };
        let mut kind = "";
        if r.as_arr().map(|a| a.is_empty()).unwrap_or(true) {
            r = self.eng.get("/api/smart", &[("q", &v)]);
            kind = "aproximative";
        }
        if r.as_arr().map(|a| a.is_empty()).unwrap_or(true) { self.fail(format!("Nicio potrivire pentru „{}”", v)) } else { self.show_results(&r, kind) }
    }
    pub fn view_ref(&mut self) {
        if let Some(c) = self.bk.map(|b| self.books[b].code.clone()) {
            let n = |s: &str| s.trim().parse::<u32>().unwrap_or(1).max(1);
            let (a, b) = (n(&self.nch), n(&self.nv));
            self.load_chapter(&c, a, b as i64, true, true, None);
        }
    }
    pub fn range(&self) -> (i32, i32) {
        (self.idx.min(if self.idx2 < 0 { self.idx } else { self.idx2 }), self.idx.max(self.idx2))
    }
    /// Selecția ca element de proiectat: un verset, un interval sau o strofă.
    pub fn sel_item(&self) -> Option<Shot> {
        let (a, b) = self.range();
        let it = self.items.get(usize::try_from(a).ok()?)?;
        if self.mode == Mode::Text {
            return Some(Shot { label: self.cur.title.clone(), text: it.text.clone(), song: true, ..Default::default() });
        }
        let mut s = self.shot(it);
        if self.mode == Mode::Chapter && b > a {
            let part = &self.items[a as usize..=b as usize];
            let num = self.sts.get("vnum") != Some(&Json::Bool(false));
            let last = part.last()?.v;
            s.label = format!("{}-{}", s.label, last);
            s.text = part.iter().map(|x| if num { format!("{}\u{a0}{}", sup(x.v), x.text) } else { x.text.clone() }).collect::<Vec<_>>().join(" ");
            s.rf.as_mut()?.to = Some(last);
        }
        Some(s)
    }
    pub fn shot(&self, it: &Item) -> Shot {
        if self.mode == Mode::Text {
            return Shot { label: self.cur.title.clone(), text: it.text.clone(), song: true, ..Default::default() };
        }
        Shot { label: it.label(), text: it.text.clone(), rf: Some(Rf { book: it.book.clone(), chapter: it.chapter, verse: it.v, to: None }), ..Default::default() }
    }
    pub fn visible(&self) -> bool {
        self.st.get("visible").map(|v| v.truthy()).unwrap_or(false)
    }
    pub fn project(&mut self, it: &Shot) -> bool {
        if self.frozen {
            self.say("Înghețat – apasă Freeze pentru a continua");
            return false;
        }
        let max = self.pf.n("pageLen") as usize;
        let many = self.sts.get("mainBibles").and_then(|m| m.as_arr()).map(|a| !a.is_empty()).unwrap_or(false);
        let l = if max >= 80 && !it.song && !many { paginate(&it.text, max) } else { vec![it.text.clone()] };
        let first = l[0].clone();
        self.pages = if l.len() > 1 { Some((it.clone(), l, 0)) } else { None };
        self.send(it, &first);
        self.push_hist(it);
        if self.pf.on("autoLive") && self.show.is_none() {
            self.open_show(true);
        }
        true
    }
    fn send(&mut self, it: &Shot, text: &str) {
        self.post(&jobj! { "visible" => true, "label" => it.label.clone(), "text" => text, "ref" => it.rf.as_ref().map(|r| r.json()).unwrap_or(Json::Null), "kind" => if it.song { "text" } else { "verse" } });
    }
    fn turn(&mut self, d: i32) -> bool {
        let lab = self.st.str_or("label", "");
        let vis = self.visible();
        let (it, t, n, i) = match &mut self.pages {
            Some((it, l, i)) if vis && it.label == lab => {
                let n = *i as i32 + d;
                if n < 0 || n >= l.len() as i32 {
                    return false;
                }
                if self.frozen {
                    return true;
                }
                *i = n as usize;
                (it.clone(), l[*i].clone(), l.len(), *i)
            }
            _ => return false,
        };
        self.send(&it, &t);
        self.say(format!("{} · pagina {} din {}", it.label, i + 1, n));
        true
    }
    pub fn hide(&mut self) {
        self.post(&jobj! { "visible" => false });
    }
    pub fn show_sel(&mut self) {
        match self.sel_item() {
            None => self.say("Nimic selectat – caută mai întâi o referință"),
            Some(s) => {
                if self.project(&s) {
                    self.air = self.idx.max(0) as usize;
                }
            }
        }
    }
    pub fn is_on(&self, i: usize) -> bool {
        let it = &self.items[i];
        if !self.visible() {
            return false;
        }
        let r = Rf::of(self.st.get("ref"));
        match self.mode {
            Mode::Text => self.st.str_or("kind", "") == "text" && self.st.str_or("label", "") == self.cur.title && self.st.get("text").and_then(|t| t.as_str()) == Some(&it.text) && (i == self.air || self.items.get(self.air).map(|a| a.text != it.text).unwrap_or(true)),
            _ => r.map(|r| r.book == it.book && r.chapter == it.chapter && it.v >= r.verse && it.v <= if self.mode == Mode::Chapter { r.to.unwrap_or(r.verse) } else { r.verse }).unwrap_or(false),
        }
    }
    pub fn nav_proj(&self) -> bool {
        match self.pf.t("navMode") { "live" => true, "ifVisible" => self.visible(), _ => false }
    }
    pub fn step(&mut self, d: i32) {
        self.fresh = false;
        if self.turn(d) || self.items.is_empty() {
            return;
        }
        let (a, b) = self.range();
        let n = if d > 0 { b } else { a } + d;
        if n >= 0 && n < self.items.len() as i32 {
            (self.idx, self.idx2) = (n, -1);
            self.list_to = Some(false);
            if self.nav_proj() && self.mode != Mode::Search {
                self.show_sel();
            }
            if self.mode == Mode::Chapter {
                self.relate();
            }
        } else if self.mode == Mode::Chapter {
            self.chap(d);
        } else if self.mode == Mode::Text {
            self.say(if d > 0 { "Sfârșitul textului" } else { "Începutul textului" });
        }
    }
    pub fn extend(&mut self, d: i32) {
        if self.mode != Mode::Chapter || self.idx < 0 {
            return;
        }
        let e = if self.idx2 < 0 { self.idx } else { self.idx2 } + d;
        if e >= 0 && e < self.items.len() as i32 {
            self.idx2 = if e == self.idx { -1 } else { e };
            self.list_to = Some(false);
            let l = self.sel_item().map(|s| s.label).unwrap_or_default();
            self.say(format!("Selectat: {}", l));
        }
    }
    pub fn chap(&mut self, d: i32) {
        if let (Mode::Chapter, Some(b), false) = (self.mode, self.bk, self.cur.book.is_empty()) {
            let n = self.cur.chapter as i32 + d;
            let c = &self.books[b].chs;
            if n >= c.first().copied().unwrap_or(1) as i32 && n <= c.last().copied().unwrap_or(1) as i32 {
                let (code, p) = (self.cur.book.clone(), self.nav_proj());
                self.load_chapter(&code, n as u32, if d > 0 { 1 } else { -1 }, true, p, None);
            }
        }
    }
    /// Versetele înrudite se caută la scurt timp după ce te oprești pe un verset.
    pub fn relate(&mut self) {
        if self.pf.pans.iter().any(|p| p.id == "rel" && p.vis) {
            self.rel_at = Some(Instant::now() + Duration::from_millis(140));
        }
    }
    /// Ce urmează la următoarea apăsare.
    pub fn next_text(&self) -> String {
        if let (Some((_, l, i)), true) = (&self.pages, self.visible()) {
            if i + 1 < l.len() {
                return format!("Urmează: pagina {}: {}", i + 2, l[i + 1]);
            }
        }
        match self.items.get((self.range().1 + 1) as usize).filter(|_| self.idx >= 0) {
            Some(it) if self.mode == Mode::Text => format!("Urmează: {}", it.text.lines().next().unwrap_or("")),
            Some(it) => format!("Urmează: {} — {}", it.label(), it.text),
            None => String::new(),
        }
    }

    // ---------------------------------------------------------------- evidențiere, citire, memorare
    pub fn hl(&self) -> Vec<i64> {
        self.st.get("hl").and_then(|h| h.as_arr()).map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default()
    }
    pub fn mask(&self) -> i64 {
        self.st.get("mask").and_then(|m| m.as_i64()).unwrap_or(0)
    }
    pub fn reading(&self) -> bool {
        self.visible() && self.st.get("read").and_then(|r| r.get("t0")).and_then(|t| t.as_i64()).map(|t| crate::util::now_ms().saturating_sub(t as u64) < 600_000).unwrap_or(false)
    }
    pub fn toggle_word(&mut self, i: i64, range: bool) {
        let mut h = self.hl();
        match h.last().copied().filter(|_| range) {
            Some(a) => (a.min(i)..=a.max(i)).for_each(|k| if !h.contains(&k) { h.push(k) }),
            None if h.contains(&i) => h.retain(|x| *x != i),
            None => h.push(i),
        }
        self.post(&jobj! { "hl" => Json::Arr(h.into_iter().map(|x| Json::Num(x as f64)).collect()) });
    }
    fn read_together(&mut self) {
        if !self.visible() {
            return self.say("Proiectează mai întâi un text");
        }
        let on = self.reading();
        let wpm = self.sts.get("readWpm").and_then(|w| w.as_i64()).unwrap_or(110);
        self.post(&jobj! { "read" => if on { Json::Null } else { jobj! { "wpm" => wpm } } });
        self.say(if on { "Citire oprită".to_string() } else { format!("Citire împreună: {} cuvinte/minut (Setări → Text)", wpm) });
    }
    fn memorize(&mut self) {
        if !self.visible() {
            return self.say("Proiectează mai întâi un text");
        }
        let n = match self.mask() { m @ 0..=80 => m / 20 * 20 + 20, _ => 0 };
        self.post(&jobj! { "mask" => n });
        self.say(if n > 0 { format!("Memorare: {}% din cuvinte ascunse – apasă din nou pentru mai mult", n) } else { "Toate cuvintele sunt vizibile".into() });
    }

    // ---------------------------------------------------------------- istoric și program
    pub fn push_hist(&mut self, it: &Shot) {
        self.hist.retain(|h| h.label != it.label || h.text != it.text);
        self.hist.insert(0, it.clone());
        self.hist.truncate(60);
        if let Some((t0, l)) = &mut self.journal {
            if l.last().map(|x| x.1 != it.label).unwrap_or(true) {
                l.push((t0.elapsed(), it.label.clone()));
            }
        }
        self.eng.post("/api/history", &it.json());
    }
    /// Capitole YouTube: primul la 0:00, fiecare de cel puțin 10 secunde (cerința platformei).
    pub fn chapters(l: &[(Duration, String)]) -> String {
        let mut out: Vec<(u64, String)> = vec![(0, "Început".into())];
        for (t, n) in l {
            let t = t.as_secs();
            let k = out.len();
            let last = out.last_mut().unwrap();
            if t - last.0 < 10 {
                if k > 1 || t < 10 {
                    last.1 = n.clone();
                }
            } else {
                out.push((t, n.clone()));
            }
        }
        out.iter().map(|(s, n)| if *s >= 3600 { format!("{}:{:02}:{:02} {}", s / 3600, s % 3600 / 60, s % 60, n) } else { format!("{}:{:02} {}", s / 60, s % 60, n) }).collect::<Vec<_>>().join("\n")
    }
    pub fn save_prog(&mut self) {
        let j = Json::Arr(self.prog.iter().map(|s| s.json()).collect());
        if let Err(e) = self.eng.save("prog", &j) {
            self.fail(format!("Programul nu a putut fi salvat: {}", e));
        }
    }
    pub fn save_progs(&mut self) {
        let j = Json::Obj(self.progs.iter().map(|(k, v)| (k.clone(), Json::Arr(v.iter().map(|s| s.json()).collect()))).collect());
        if let Err(e) = self.eng.save("programs", &j) {
            self.fail(format!("Programele nu au putut fi salvate: {}", e));
        }
    }
    pub fn add_prog(&mut self, s: Shot) {
        let l = s.label.clone();
        self.prog.push(s);
        self.save_prog();
        self.say(format!("Adăugat în program: {}", l));
    }
    pub fn run_prog(&mut self, i: usize) {
        let p = match self.prog.get(i) {
            Some(p) => p.clone(),
            None => return,
        };
        self.prog_i = i as i32;
        if !p.tid.is_empty() && self.songs.iter().any(|s| s.id == p.tid) {
            self.open_song(&p.tid, true);
        } else {
            self.project(&p);
            if let Some(r) = p.rf {
                self.load_chapter(&r.book, r.chapter, r.verse as i64, true, false, r.to);
            }
        }
    }
    fn step_prog(&mut self, d: i32) {
        if self.prog.is_empty() {
            return self.say("Programul e gol");
        }
        let n = self.prog.len() as i32;
        let i = if self.prog_i < 0 { if d > 0 { 0 } else { n - 1 } } else { (self.prog_i + d).clamp(0, n - 1) };
        self.run_prog(i as usize);
    }
    fn auto_toggle(&mut self) {
        if self.ap.on {
            self.ap = Auto::default();
            return self.ui.wake(0);
        }
        if self.prog.is_empty() {
            return self.say("Programul e gol – adaugă versete cu +");
        }
        let mut o: Vec<usize> = (0..self.prog.len()).collect();
        if self.pf.on("apShuf") {
            for i in (1..o.len()).rev() {
                o.swap(i, (crate::util::rand_u64() % (i as u64 + 1)) as usize);
            }
        }
        self.ap = Auto { on: true, k: 0, order: o, next: Some(Instant::now()) };
        self.ui.wake(0);
    }
    fn auto_step(&mut self) {
        if self.ap.k >= self.ap.order.len() || self.prog.is_empty() {
            if !self.pf.on("apLoop") || self.prog.is_empty() {
                self.ap = Auto::default();
                return;
            }
            self.ap.k = 0;
        }
        let i = self.ap.order[self.ap.k];
        self.ap.k += 1;
        if let Some(p) = self.prog.get(i).cloned() {
            self.prog_i = i as i32;
            self.project(&p);
        }
        self.ap.next = Some(Instant::now() + Duration::from_secs_f32(self.pf.n("apDur").max(1.0)));
    }

    // ---------------------------------------------------------------- cântări
    pub fn index_songs(&mut self) {
        self.hay = self.songs.iter().map(|s| (norm(&s.title), norm(&s.body))).collect();
        self.song_dirs.clear();
        for s in self.songs.iter().filter(|s| !s.dir.is_empty()) {
            match self.song_dirs.iter_mut().find(|d| d.0 == s.dir) { Some(d) => d.1 += 1, None => self.song_dirs.push((s.dir.clone(), 1)) }
        }
        self.song_dirs.sort_by_key(|d| norm(&d.0));
        if !self.song_dirs.iter().any(|d| d.0 == self.song_dir) {
            self.song_dir.clear();
        }
        self.filter_songs();
    }
    /// Întâi potrivirile din titlu, apoi cele din versuri; numerele se compară ca numere.
    pub fn filter_songs(&mut self) {
        let f = norm(self.tf.trim());
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for (i, (t, v)) in self.hay.iter().enumerate() {
            if !self.song_dir.is_empty() && self.songs[i].dir != self.song_dir {
                continue;
            }
            if f.is_empty() || t.contains(&f) { a.push(i) } else if v.contains(&f) { b.push(i) }
        }
        let key = |i: &usize| natural(&self.hay[*i].0);
        a.sort_by_cached_key(key);
        b.sort_by_cached_key(key);
        a.extend(b);
        self.song_view = a;
    }
    pub fn save_songs(&mut self) {
        self.index_songs();
        let j = Json::Arr(self.songs.iter().map(|s| { let mut o = jobj! { "id" => s.id.clone(), "title" => s.title.clone(), "body" => s.body.clone() }; if !s.dir.is_empty() { o.set("dir", Json::from(s.dir.as_str())) } o }).collect());
        self.spawn(move |e| { let r = e.save("texts", &j); Box::new(move |p| if let Err(e) = r { p.fail(format!("Cântările nu au putut fi salvate: {}", e)) }) });
    }
    pub fn find_song(&self, v: &str) -> Option<usize> {
        let n = norm(v.trim());
        if n.chars().count() < 2 {
            return None;
        }
        self.hay.iter().position(|h| h.0 == n).or_else(|| self.hay.iter().position(|h| h.0.starts_with(&n)))
    }
    pub fn open_song(&mut self, sid: &str, proj: bool) {
        self.fresh = false;
        let s = match self.songs.iter().find(|s| s.id == sid) {
            Some(s) => s.clone(),
            None => return,
        };
        let sl = songs::slides(&s.body);
        if sl.is_empty() {
            return self.say(format!("„{}” nu are conținut", s.title));
        }
        self.mode = Mode::Text;
        self.cur = Cur { title: s.title.clone(), ..Default::default() };
        let n = sl.len();
        self.items = sl.into_iter().map(|x| Item { text: x.text, part: x.part, ..Default::default() }).collect();
        (self.idx, self.idx2) = (0, -1);
        self.song_sel = s.id;
        self.related = None;
        self.ui.scroll_top(id("list"));
        self.say(format!("♪ {} · {} {}", s.title, n, if n == 1 { "diapozitiv" } else { "diapozitive" }));
        if proj {
            self.show_sel();
        }
    }
    pub fn new_id() -> String {
        format!("{:x}{}", crate::util::now_ms(), crate::util::rand_hex(2))
    }

    // ---------------------------------------------------------------- layouturi, scene, media
    pub fn refresh_layouts(&mut self) {
        let r = self.eng.get("/api/layouts", &[]);
        self.take_layouts(&r);
    }
    pub fn take_layouts(&mut self, r: &Json) {
        if let Some(a) = r.get("layouts").and_then(|l| l.as_arr()) {
            self.lays = a.iter().map(|l| Lay { id: l.str_or("id", ""), name: l.str_or("name", ""), full: l.get("full").map(|f| f.truthy()).unwrap_or(false) }).collect();
        }
    }
    pub fn apply_scene(&mut self, i: usize) {
        self.flush_ui();
        let (lid, name) = match self.lays.get(i) {
            Some(l) => (l.id.clone(), l.name.clone()),
            None => return,
        };
        let before = self.sts.clone();
        let r = self.eng.post("/api/layouts/apply", &jobj! { "id" => lid.clone() });
        if r.get("ok") != Some(&Json::Bool(true)) {
            let m = r.str_or("error", "Nu s-a putut aplica.");
            return self.fail(m);
        }
        self.sync();
        let empty = Vec::new();
        let ch: Vec<(String, Json, Json)> = self.sts.as_obj().unwrap_or(&empty).iter().filter(|(k, v)| before.get(k) != Some(v)).map(|(k, v)| (k.clone(), before.get(k).cloned().unwrap_or(Json::Null), v.clone())).collect();
        if !ch.is_empty() {
            self.undos.push(Undo { before: ch.iter().map(|c| (c.0.clone(), c.1.clone())).collect(), after: ch.into_iter().map(|c| (c.0, c.2)).collect(), at: Instant::now() - Duration::from_secs(9) });
            self.redos.clear();
        }
        self.reload_prefs();
        self.scene = lid;
        self.say(format!("Aplicat: {}", name));
    }
    pub fn refresh_media(&mut self) {
        self.media = self.eng.media();
        let m = &self.media;
        self.thumbs.retain(|k, _| m.contains(k));
    }
    /// Miniatura unui fișier media (se face o dată, în alt fir).
    pub fn thumb(&mut self, f: &str) -> Option<Arc<Image>> {
        if let Some(t) = self.thumbs.get(f) {
            return t.clone();
        }
        self.thumbs.insert(f.into(), None);
        let (n, s) = (f.to_string(), self.ui.scale);
        self.spawn(move |e| {
            let p = e.0.lock().paths.media.join(&n);
            let im = super::img::open(&p).ok().map(|i| Arc::new(i.cover((150.0 * s) as usize, (90.0 * s) as usize)));
            Box::new(move |p| { if im.is_some() { p.thumbs.insert(n, im); } })
        });
        None
    }
    pub fn upload(&mut self, f: PathBuf, then: impl FnOnce(&mut Panel, String) + Send + 'static) {
        let name = crate::util::secure_filename(&f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        self.say(format!("Se încarcă {}…", name));
        self.spawn(move |e| {
            let to = e.0.lock().paths.media.join(&name);
            let r = if name.is_empty() { Err("nume nepotrivit".to_string()) } else { std::fs::copy(&f, &to).map(|_| ()).map_err(|e| e.to_string()) };
            Box::new(move |p| match r {
                Ok(()) => { p.thumbs.remove(&name); p.refresh_media(); p.say(format!("Încărcat: {}", name)); then(p, name) }
                Err(e) => p.fail(format!("Fișierul nu a putut fi încărcat: {}", e)),
            })
        });
    }

    // ---------------------------------------------------------------- proiecția
    pub fn open_show(&mut self, only: bool) {
        if let Some(s) = &self.show {
            if only { s.say(Say::Raise) } else { s.say(Say::Close) }
            return;
        }
        self.mons = (Instant::now(), self.d.monitors());
        let at = show::place(&self.mons.1, self.d.origin(self.win));
        if self.mob.is_some() && !at.full {
            // fără proiector legat, telefonul nu are unde deschide o a doua fereastră
            if !only {
                self.say("Niciun ecran legat încă");
            }
            return;
        }
        match Show::start(self.eng.clone(), at, self.st.clone(), self.icon.clone(), self.hear.0.clone(), self.waker.clone()) {
            Ok(s) => {
                self.show = Some(s);
                self.refocus = at.full;
                if !at.full {
                    self.say("Un singur ecran: proiecția e în colț. Trage fereastra pe proiector, apoi dublu clic pe ea pentru tot ecranul.");
                }
            }
            Err(e) => self.fail(e),
        }
    }
    pub fn idle_mode(&mut self, m: &str) {
        self.set(vec![("idleMode", Json::from(m))]);
        if self.visible() {
            self.hide();
        }
    }

    // ---------------------------------------------------------------- acțiuni și macro-uri
    pub fn act(&mut self, a: &str) {
        match a {
            "focusSearch" => self.focus_search(),
            "search" => self.submit(),
            // ai scris ceva nou în căutare: Ctrl+Enter îl caută și, dacă e o referință, îl proiectează
            "show" if self.fresh && !self.q.trim().is_empty() && self.ui.focus == id("q") => {
                self.sug.clear();
                self.sug_at = None;
                let r = self.eng.lookup(self.q.trim());
                if r.str_or("type", "") == "ref" { self.set_chapter(&r, true, true, None); self.focus_search() } else { self.submit() }
            }
            "show" => { self.show_sel(); self.list_to = Some(false) }
            "hide" => { self.hide(); self.ap = Auto::default() }
            "prev" => self.step(-1),
            "next" => self.step(1),
            "prevChap" => self.chap(-1),
            "nextChap" => self.chap(1),
            "extUp" => self.extend(-1),
            "extDown" => self.extend(1),
            "freeze" => { self.frozen = !self.frozen; self.say(if self.frozen { "Înghețat – proiecția nu se schimbă" } else { "Freeze oprit" }) }
            "resync" => { self.sync(); self.say("Resincronizat cu ecranul de proiecție") }
            "settings" => self.toggle_drawer(),
            "read" => self.read_together(),
            "mem" => self.memorize(),
            "progPrev" => self.step_prog(-1),
            "progNext" => self.step_prog(1),
            "autoplay" => self.auto_toggle(),
            "addProg" => match self.sel_item() { Some(s) => self.add_prog(s), None => self.say("Nimic selectat") },
            "clock" => self.idle_mode("clock"),
            "black" => self.idle_mode("black"),
            "live" => self.open_show(false),
            "editor" => self.open_editor(0),
            "palette" => self.open_palette(),
            "undo" => self.undo(false),
            "redo" => self.undo(true),
            _ => {}
        }
    }
    pub fn run_macro(&mut self, i: usize) {
        if let Some(m) = self.pf.macros.get(i).cloned() {
            self.say(m.name.clone());
            self.run = Some(Run { name: m.name, steps: m.steps, i: 0, at: Instant::now() });
        }
    }
    fn macro_step(&mut self) {
        let (name, s) = match &mut self.run {
            Some(r) if Instant::now() >= r.at => match r.steps.get(r.i) {
                Some(s) => { r.i += 1; (r.name.clone(), s.clone()) }
                None => { self.run = None; return }
            },
            _ => return,
        };
        let (k, a) = s.trim().split_once(char::is_whitespace).unwrap_or((s.trim(), ""));
        let (k, a) = (norm(k), a.trim());
        let err = match k.as_str() {
            "" => None,
            "scena" | "layout" => match self.lays.iter().position(|l| norm(&l.name) == norm(a)) { Some(i) => { self.apply_scene(i); None } None => Some(format!("nu există scena „{}”", a)) },
            "text" | "cantare" => match self.find_song(a) { Some(i) => { let s = self.songs[i].id.clone(); self.open_song(&s, true); None } None => Some(format!("nu există textul „{}”", a)) },
            "vers" | "verset" => { let r = self.eng.lookup(a); if r.str_or("type", "") == "ref" { self.set_chapter(&r, true, true, None); None } else { Some(format!("nu găsesc „{}”", a)) } }
            "pauza" => { let s = a.replace(',', ".").parse::<f32>().unwrap_or(1.0).clamp(0.0, 600.0); if let Some(r) = &mut self.run { r.at = Instant::now() + Duration::from_secs_f32(s) } None }
            _ => match prefs::ACTS.iter().find(|x| x.id.to_lowercase() == k && x.id != "palette") { Some(x) => { self.act(x.id); None } None => Some(format!("pas necunoscut „{}”", s)) },
        };
        if let Some(e) = err {
            self.run = None;
            self.fail(format!("Macro „{}”: {}", name, e));
        }
        self.ui.wake(0);
    }

    // ---------------------------------------------------------------- bucla principală
    /// Ascultă ce schimbă alții (panoul din browser, telecomanda): starea se reîmprospătează, comenzile se execută.
    pub fn listen(&self) {
        let (_, rx) = self.eng.0.lock().add_client(crate::state::Who { panel: true, ..Default::default() });
        let (tx, w) = (self.jobs.0.clone(), self.waker.clone());
        std::thread::spawn(move || {
            for m in rx {
                let cmd = m.strip_prefix("event: cmd\ndata: ").and_then(|d| crate::json::parse(d.trim()).ok());
                let job: Job = match cmd {
                    Some(c) => Box::new(move |p| p.remote(&c)),
                    None if m.starts_with("data: ") => Box::new(|p| p.outside()),
                    None => continue,
                };
                if tx.send(job).is_err() {
                    return;
                }
                w.wake();
            }
        });
    }
    fn outside(&mut self) {
        if self.pf_at.is_some() || *self.st == self.eng.0.lock().payload(false) {
            return; // schimbarea era a noastră
        }
        self.sync();
        self.reload_prefs();
    }
    /// O comandă de la telecomandă.
    fn remote(&mut self, c: &Json) {
        match (c.str_or("cmd", "").as_str(), Rf::of(c.get("ref"))) {
            ("show", Some(r)) => { self.load_chapter(&r.book, r.chapter, r.verse as i64, true, true, r.to); }
            ("show", None) => self.show_sel(),
            (k @ ("next" | "prev"), _) => {
                self.step(if k == "next" { 1 } else { -1 });
                if !self.visible() && self.mode != Mode::Search {
                    self.show_sel();
                }
            }
            ("mask", _) => self.act("mem"),
            (k @ ("hide" | "read" | "black" | "clock"), _) => { let k = k.to_string(); self.act(&k) }
            _ => {}
        }
        self.ui.wake(0);
    }
    /// Tot ce se întâmplă fără o apăsare: lucrări terminate, cronometre, proiecția.
    pub fn tick(&mut self) {
        while let Ok(j) = self.jobs.1.try_recv() {
            j(self);
            self.ui.wake(0);
        }
        for f in std::mem::take(&mut self.later) {
            f(self);
            self.ui.wake(0);
        }
        self.take_drop();
        if self.eng.0.raise.swap(false, std::sync::atomic::Ordering::SeqCst) {
            self.d.raise(self.win);
        }
        let ask = self.eng.0.ask_show.lock().unwrap_or_else(|e| e.into_inner()).take();
        match ask {
            Some(true) if self.show.is_none() => self.open_show(true),
            Some(false) if self.show.is_some() => self.open_show(false),
            _ => {}
        }
        // proiector scos sau conectat cu proiecția deschisă: ea se mută singură
        let phone = self.mob.is_some();
        if (self.show.is_some() || phone) && self.mons.0.elapsed() > Duration::from_millis(if phone { 500 } else { 1500 }) {
            let ms = self.d.monitors();
            let place = |m: &Vec<super::plat::Monitor>| m.iter().map(|m| (m.x, m.y, m.w, m.h)).collect::<Vec<_>>();
            if place(&ms) != place(&self.mons.1) {
                let at = show::place(&ms, self.d.origin(self.win));
                if phone && self.show.is_none() {
                    // proiector tocmai legat: proiecția pornește singură, ca pe el să nu se vadă telefonul
                    if at.full {
                        self.later.push(Box::new(|p| p.open_show(true)));
                        self.say("Proiector legat");
                    }
                } else if let Some(s) = &self.show {
                    s.say(if phone && !at.full { Say::Close } else { Say::Put(at) });
                    self.say(if phone && !at.full { "Proiectorul nu mai este legat" } else if at.full { "Proiecția a trecut pe celălalt ecran" } else { "Proiectorul nu mai este conectat: proiecția e într-o fereastră, în colț" });
                }
                self.ui.wake(0);
            }
            self.mons = (Instant::now(), ms);
        }
        while let Ok(h) = self.hear.1.try_recv() {
            match h {
                Hear::Closed => { self.show = None; self.eng.0.lock().set_native_live(false); self.ui.wake(0) }
                Hear::Opened => {
                    self.eng.0.lock().set_native_live(true);
                    // proiecția e pe alt ecran: tastatura rămâne la panou, ca să poți scrie mai departe
                    if std::mem::take(&mut self.refocus) {
                        self.d.raise(self.win);
                    }
                    self.ui.wake(0)
                }
                Hear::Note(n) => self.fail(n),
                Hear::Key(name, text, mods) => { self.shortcut(&name, &text, mods, true); self.ui.wake(0) }
            }
        }
        if let Some(n) = self.prev.note.take() {
            self.fail(n);
        }
        let now = Instant::now();
        let due = |t: &mut Option<Instant>| if t.map(|t| now >= t).unwrap_or(false) { *t = None; true } else { false };
        if due(&mut self.pf_at) {
            self.pf_at = Some(now);
            self.flush_ui();
        }
        if due(&mut self.sug_at) {
            self.suggest();
        }
        if due(&mut self.rel_at) && self.mode == Mode::Chapter {
            if let Some(it) = self.items.get(self.idx.max(0) as usize).cloned() {
                self.spawn(move |e| {
                    let r = e.get("/api/related", &[("book", &it.book), ("chapter", &it.chapter.to_string()), ("verse", &it.v.to_string())]);
                    Box::new(move |p| if p.mode == Mode::Chapter { p.related = Some(r.as_arr().map(|a| a.iter().map(Item::hit).collect()).unwrap_or_default()); p.ui.scroll_top(id("rel")) })
                });
            }
        }
        if due(&mut self.ap.next) {
            self.auto_step();
        }
        self.macro_step();
        if self.prev_at.map(|t| now >= t).unwrap_or(false) {
            self.prev_at = None;
            let r = self.prev.draw(&mut self.prev_fr, &mut self.ui.fonts);
            if !r.dirty.is_empty() {
                self.prev_im = Arc::new(Image { w: self.prev_fr.w, h: self.prev_fr.h, px: self.prev_fr.px.clone() });
                self.ui.wake(0);
            }
            self.prev_at = r.next.map(|n| now + n.max(Duration::from_millis(if self.pf.on("eco") { 24 } else { 12 })));
        }
        if self.mob.is_some() {
            self.mobile_tick();
        } else if self.show.is_some() {
            self.d.awake(true);
        }
    }
    pub fn preview_size(&mut self, w: usize, h: usize) {
        self.prev.eco = self.pf.on("eco");
        if (self.prev.w, self.prev.h) != (w, h) {
            self.prev.resize(w, h, &mut self.ui.fonts);
            self.prev_at = Some(Instant::now());
            self.ui.wake(0);
        }
    }
    /// Panoul nu se vede: nimic de desenat până revine.
    #[cfg(droid)]
    pub fn rest(&mut self) {
        self.ui.again = None;
        self.prev_at = None;
    }
    pub fn preview_soon(&mut self) {
        self.prev_at = Some(Instant::now());
        self.ui.wake(0);
    }
    /// Când mai e ceva de făcut singur.
    pub fn next_due(&self) -> Option<Instant> {
        [self.pf_at, self.sug_at, self.rel_at, self.ap.next, self.prev_at, self.run.as_ref().map(|r| r.at), self.ui.again].into_iter().flatten().min()
    }
    pub fn event(&mut self, e: Ev) {
        match e {
            #[cfg(droid)]
            Ev::Drop(f) if self.picking.is_some() => {
                if let Some(then) = self.picking.take().filter(|_| !f.is_empty()) {
                    then(self, f);
                }
            }
            Ev::Drop(f) => self.dropped.extend(f),
            Ev::Close => self.quit = true,
            e => self.ui.event(e),
        }
        self.ui.wake(0);
    }
    /// Tastele pe care nu le-a folosit niciun câmp.
    pub fn keys(&mut self) {
        let ks: Vec<_> = self.ui.keys.iter().filter(|k| !k.used).cloned().collect();
        self.ui.keys.clear();
        for k in ks {
            self.shortcut(&k.name, &k.text, k.mods, false);
        }
    }
    fn shortcut(&mut self, name: &str, text: &str, m: Mods, remote: bool) {
        if self.mob.is_some() {
            match name {
                "Back" | "Escape" => return self.back(),
                "VolumeUp" => return self.act("prev"),
                "VolumeDown" => return self.act("next"),
                _ => {}
            }
        }
        let c = combo(name, m);
        if self.welcome.is_some() || !self.modals.is_empty() {
            return;
        }
        if let Some(t) = self.capture.take() {
            return self.captured(&t, &c);
        }
        let act = prefs::ACTS.iter().find(|a| self.pf.kb(a.id) == c).map(|a| a.id);
        if self.editor.is_some() {
            if name == "Escape" { self.close_editor() } else if matches!(act, Some("undo") | Some("redo")) { self.act(act.unwrap()) }
            return;
        }
        if self.arr && name == "Escape" {
            self.arr = false;
            return;
        }
        if m.alt && !m.ctrl && name.len() == 1 && name.as_bytes()[0].is_ascii_digit() && name != "0" {
            return self.apply_scene((name.as_bytes()[0] - b'1') as usize);
        }
        if self.drawer.is_some() && !remote {
            if name == "Escape" || act == Some("settings") { self.toggle_drawer() } else if matches!(act, Some("undo") | Some("redo")) { self.act(act.unwrap()) } else if self.ui.focus == 0 && m == Mods::default() && name.len() == 1 && name.as_bytes()[0].is_ascii_digit() { self.tab = (name.as_bytes()[0] as usize - 48 + 9) % 10 }
            return;
        }
        if let Some(i) = self.pf.macros.iter().position(|x| !x.key.is_empty() && x.key == c) {
            return self.run_macro(i);
        }
        // telecomenzile de prezentare și tastele media
        match name {
            "BrowserBack" | "MediaTrackPrevious" => return self.act("prev"),
            "BrowserForward" | "MediaTrackNext" => return self.act("next"),
            _ => {}
        }
        match act {
            Some("search") => if remote && self.ui.focus == id("q") { self.submit() },
            Some(a) => self.act(a),
            None if self.pf.on("autoFocus") && self.ui.focus == 0 && !text.is_empty() && text != "\n" && !m.ctrl && !m.alt && !m.meta && !remote => {
                // tastarea merge direct în căutare
                self.q = text.trim_start().to_string();
                let n = self.q.len();
                self.ui.set_focus(id("q"), false, n);
                self.typed_search();
            }
            // scris cu focusul pe fereastra de proiecție: tot în căutare ajunge
            None if remote && self.pf.on("autoFocus") && !m.ctrl && !m.alt && !m.meta && (name == "Backspace" || !text.trim_matches(|c: char| c.is_control()).is_empty()) => {
                let go_on = self.fresh && self.ui.focus == id("q");
                if name == "Backspace" {
                    if go_on { self.q.pop(); } else { return }
                } else if go_on {
                    self.q.push_str(text);
                } else {
                    self.q = text.trim_start().to_string();
                }
                let n = self.q.len();
                self.ui.set_focus(id("q"), false, n);
                self.typed_search();
            }
            None => {}
        }
    }
    fn captured(&mut self, t: &str, c: &str) {
        if c == "Escape" && t != "hide" {
            return self.ui.wake(0);
        }
        self.kb_note.clear();
        if let Some(a) = prefs::ACTS.iter().find(|a| a.id != t && self.pf.kb(a.id) == c) {
            self.pf.set_kb(a.id, "");
            self.kb_note = format!("Atenție: {} era folosită la „{}” – acea scurtătură a fost dezactivată.", pretty(c), a.name);
        }
        if let Some(m) = self.pf.macros.iter_mut().find(|m| format!("m:{}", m.id) != t && m.key == c) {
            m.key.clear();
            self.kb_note = format!("Atenție: {} era folosită la „{}” – acea scurtătură a fost dezactivată.", pretty(c), m.name);
        }
        match t.strip_prefix("m:") {
            Some(i) => if let Some(m) = self.pf.macros.iter_mut().find(|m| m.id == i) { m.key = c.into() },
            None => self.pf.set_kb(t, c),
        }
        self.save_ui();
    }
    pub fn button_kind(&self, a: &prefs::Act) -> (String, Kind) {
        match a.id {
            "freeze" if self.frozen => ("Înghețat".into(), Kind::On),
            "read" if self.reading() => (a.label.into(), Kind::On),
            "mem" if self.mask() > 0 && self.visible() => (format!("{}%", self.mask()), Kind::On),
            "autoplay" if self.ap.on => ("Stop".into(), Kind::On),
            "live" if self.show.is_some() => (a.label.into(), Kind::On),
            _ => (a.label.into(), a.kind),
        }
    }
    pub fn stop(&mut self) {
        self.flush_ui();
        if let Some(s) = self.show.take() {
            s.say(Say::Close);
            let end = Instant::now() + Duration::from_secs(2);
            while s.open.load(std::sync::atomic::Ordering::SeqCst) && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        self.d.awake(false);
    }
}
/// Cheie de sortare: „2. Doi” înainte de „10. Zece”.
fn natural(s: &str) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    let mut r = s;
    while !r.is_empty() {
        let n = r.bytes().take_while(|b| b.is_ascii_digit()).count();
        let num = if n > 0 { r[..n].parse().unwrap_or(u64::MAX - 1) } else { u64::MAX };
        r = &r[n..];
        let t = r.find(|c: char| c.is_ascii_digit()).unwrap_or(r.len());
        out.push((num, r[..t].to_string()));
        r = &r[t..];
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers() {
        let mut v = vec!["10 zece", "2 doi", "abc", "1 unu"];
        v.sort_by_key(|s| natural(s));
        assert_eq!(v, ["1 unu", "2 doi", "10 zece", "abc"]);
        assert_eq!((thousands(1234567), thousands(12), sup(105)), ("1.234.567".into(), "12".into(), "¹⁰⁵".into()));
        assert_eq!(paginate("Unu doi trei. Patru cinci șase. Șapte opt.", 20), ["Unu doi trei.", "Patru cinci șase.", "Șapte opt."]);
        let l = [(Duration::from_secs(4), "Ps 1".to_string()), (Duration::from_secs(70), "Ps 2".into()), (Duration::from_secs(75), "Ps 3".into()), (Duration::from_secs(3700), "Ps 4".into())];
        assert_eq!(Panel::chapters(&l), "0:00 Ps 1\n1:10 Ps 3\n1:01:40 Ps 4");
        let s = Shot { label: "A".into(), text: "b".into(), rf: Some(Rf { book: "gen".into(), chapter: 1, verse: 2, to: Some(4) }), song: false, tid: String::new() };
        assert_eq!(Shot::of(&s.json()), Some(s));
    }
}
