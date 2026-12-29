//! Ferestrele de deasupra panoului: întrebări, alegerea fișierelor și a culorilor, paleta de comenzi, editorul de cântări, ecranul de bun venit.
use super::font::Fonts;
use super::gfx::*;
use super::icons::Icon;
use super::panel::*;
use super::prefs::{self, pretty};
use super::songs::{self, Progress, Song};
use super::theme;
use super::ui::*;
use crate::json::{parse, Json};
use crate::util::norm;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::SeqCst;
use std::sync::Arc;

pub type Then<T> = Box<dyn FnOnce(&mut Panel, T)>;
pub struct Btn {
    pub label: String,
    pub kind: Kind,
    pub needs: bool, // cere o alegere din listă
}
pub fn btn(l: &str, kind: Kind) -> Btn {
    Btn { label: l.into(), kind, needs: false }
}
#[derive(Default)]
pub struct Dlg {
    pub title: String,
    pub body: String,
    pub pre: String,
    pub choices: Vec<(String, String)>,
    pub pick: Option<usize>,
    pub btns: Vec<Btn>,
    /// (butonul apăsat sau None, alegerea din listă)
    pub then: Option<Then<(Option<usize>, Option<usize>)>>,
}
pub struct Cmdr {
    all: Vec<(String, String, String, String, Do)>, // nume, normalizat, grup, tastă, acțiune
    cur: Vec<usize>,
    q: String,
    k: usize,
}
#[derive(Clone)]
enum Do {
    Act(&'static str),
    Scene(usize),
    Macro(usize),
    Song(String),
    Prog(usize),
    Tab(usize),
    Find(String),
    Theme(&'static str),
}
pub struct Picker {
    pub title: String,
    pub dir: PathBuf,
    pub exts: Vec<String>,
    pub folder: bool, // se alege folderul în care te afli
    pub many: bool,
    pub list: Vec<(String, bool, u64)>, // nume, folder, mărime
    pub sel: Vec<usize>,
    pub path: String,
    pub hidden: usize,
    pub then: Option<Then<Vec<PathBuf>>>,
}
pub struct Hue {
    pub at: Rect,
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub hex: String,
    pub set: Box<dyn Fn(&mut Panel, Color)>,
}
pub enum Modal {
    Dlg(Dlg),
    Ask { title: String, hint: String, val: String, then: Option<Then<String>> },
    Song { id: String, title: String, body: String },
    Palette(Cmdr),
    #[cfg_attr(droid, allow(dead_code))] // pe Android alege telefonul
    Pick(Picker),
    Color(Hue),
    Progress { title: String, p: Arc<Progress> },
}
#[derive(Default)]
pub struct Welcome {
    pub err: String,
    pub busy: bool,
}
fn hsv(h: f32, s: f32, v: f32) -> Color {
    let f = |n: f32| { let k = (n + h / 60.0) % 6.0; (v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0 + 0.5 };
    rgb(f(5.0) as u8, f(3.0) as u8, f(1.0) as u8)
}
fn to_hsv(c: Color) -> (f32, f32, f32) {
    let [r, g, b] = chan(c).map(|x| x / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    let h = if d == 0.0 { 0.0 } else if mx == r { 60.0 * ((g - b) / d).rem_euclid(6.0) } else if mx == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    (h, if mx == 0.0 { 0.0 } else { d / mx }, mx)
}
pub fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(|| "/".into())
}
/// Folderele la care se ajunge dintr-un clic.
fn places() -> Vec<(String, PathBuf, Icon)> {
    let h = home();
    let mut v = vec![("Acasă".to_string(), h.clone(), Icon::Folder)];
    let mut named: Vec<(String, PathBuf)> = Vec::new();
    // numele traduse ale folderelor obișnuite („Descărcări”), din setările sistemului
    if let Ok(t) = std::fs::read_to_string(h.join(".config/user-dirs.dirs")) {
        for (k, n) in [("DOWNLOAD", "Descărcări"), ("DOCUMENTS", "Documente"), ("DESKTOP", "Desktop"), ("PICTURES", "Poze"), ("VIDEOS", "Video")] {
            if let Some(p) = t.lines().find_map(|l| l.strip_prefix(&format!("XDG_{}_DIR=", k))) {
                named.push((n.into(), PathBuf::from(p.trim_matches('"').replace("$HOME", &h.display().to_string()))));
            }
        }
    }
    if named.is_empty() {
        for (d, n) in [("Downloads", "Descărcări"), ("Documents", "Documente"), ("Desktop", "Desktop"), ("Pictures", "Poze"), ("Videos", "Video")] {
            named.push((n.into(), h.join(d)));
        }
    }
    v.extend(named.into_iter().filter(|(_, p)| p.is_dir() && *p != h).map(|(n, p)| (n, p, Icon::Folder)));
    let user = std::env::var("USER").unwrap_or_default();
    for base in [format!("/run/media/{}", user), format!("/media/{}", user), "/mnt".into(), "/Volumes".into()] {
        for e in std::fs::read_dir(&base).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
            v.push((e.file_name().to_string_lossy().to_string(), e.path(), Icon::Data));
        }
    }
    if cfg!(windows) {
        for l in b'A'..=b'Z' {
            let p = PathBuf::from(format!("{}:\\", l as char));
            if p.is_dir() {
                v.push((format!("Disc {}:", l as char), p, Icon::Data));
            }
        }
    } else {
        v.push(("Calculator".into(), "/".into(), Icon::Data));
    }
    v
}
impl Picker {
    fn go(&mut self, d: PathBuf) {
        let mut l = Vec::new();
        self.hidden = 0;
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with('.') {
                continue;
            }
            let p = e.path();
            if p.is_dir() {
                l.push((n, true, 0));
            } else if self.exts.is_empty() || self.exts.contains(&songs::ext(&p)) {
                l.push((n, false, e.metadata().map(|m| m.len()).unwrap_or(0)));
            } else {
                self.hidden += 1;
            }
        }
        l.sort_by_key(|x| (!x.1, norm(&x.0)));
        self.path = d.display().to_string();
        self.dir = d;
        self.list = l;
        self.sel.clear();
    }
}

impl Panel {
    pub fn dlg(&mut self, title: &str, body: &str, btns: Vec<Btn>, then: impl FnOnce(&mut Panel, Option<usize>) + 'static) {
        self.modal(Modal::Dlg(Dlg { title: title.into(), body: body.into(), btns, then: Some(Box::new(move |p, r: (Option<usize>, Option<usize>)| then(p, r.0))), ..Default::default() }));
    }
    pub fn modal(&mut self, m: Modal) {
        self.sug.clear();
        self.ui.menu = None;
        self.ui.swallow();
        let f = match &m { Modal::Ask { val, .. } => Some((id("ask"), val.len())), Modal::Palette(_) => Some((id("pal"), 0)), Modal::Song { id: i, title, body } => Some(if i.is_empty() { (id("st"), title.len()) } else { (id("sb"), body.len()) }), _ => None };
        self.modals.push(m);
        match f {
            Some((i, n)) => { self.ui.edits.remove(&i); self.ui.set_focus(i, matches!(self.modals.last(), Some(Modal::Ask { .. })), n) }
            None => self.ui.focus = 0,
        }
        self.ui.wake(0);
    }
    pub fn ask(&mut self, title: &str, hint: &str, val: &str, then: impl FnOnce(&mut Panel, String) + 'static) {
        self.modal(Modal::Ask { title: title.into(), hint: hint.into(), val: val.into(), then: Some(Box::new(then)) });
    }
    /// Alege fișiere sau un folder. Ultimul loc folosit se ține minte.
    pub fn pick(&mut self, title: &str, exts: &[&str], folder: bool, many: bool, then: impl FnOnce(&mut Panel, Vec<PathBuf>) + 'static) {
        #[cfg(droid)]
        {
            // pe telefon fișierele se aleg cu fereastra sistemului; ele ajung copiate în folderul aplicației
            let _ = title;
            self.picking = Some(Box::new(then));
            return self.phone(&format!("alege {}\n{}", if folder { "folder" } else if many { "fisiere" } else { "fisier" }, exts.join(" ")));
        }
        #[cfg(not(droid))]
        {
        let mut p = Picker { title: title.into(), dir: PathBuf::new(), exts: exts.iter().map(|e| e.to_string()).collect(), folder, many, list: Vec::new(), sel: Vec::new(), path: String::new(), hidden: 0, then: Some(Box::new(then)) };
        let last = PathBuf::from(self.pf.t("lastDir"));
        let d = if last.is_dir() && !self.pf.t("lastDir").is_empty() { last } else { places().into_iter().find(|x| x.0 == "Descărcări").map(|x| x.1).unwrap_or_else(home) };
        p.go(d);
        self.ui.scroll_top(id("fs"));
        self.modal(Modal::Pick(p));
        }
    }
    pub fn pick_color(&mut self, at: Rect, c: Color, set: impl Fn(&mut Panel, Color) + 'static) {
        let (h, s, v) = to_hsv(c);
        self.modal(Modal::Color(Hue { at, h, s, v, hex: to_hex(c), set: Box::new(set) }));
    }
    pub fn open_palette(&mut self) {
        let mut all = Vec::new();
        let mut add = |n: String, g: &str, k: String, d: Do| all.push((n.clone(), norm(&n), g.to_string(), if k == "—" { String::new() } else { k }, d));
        prefs::ACTS.iter().filter(|a| a.id != "search" && a.id != "palette").for_each(|a| add(a.name.into(), "Acțiune", pretty(self.pf.kb(a.id)), Do::Act(a.id)));
        self.lays.iter().enumerate().for_each(|(i, l)| add(l.name.clone(), if l.full { "Scenă" } else { "Layout" }, if i < 9 { format!("Alt+{}", i + 1) } else { String::new() }, Do::Scene(i)));
        self.pf.macros.iter().enumerate().for_each(|(i, m)| add(m.name.clone(), "Macro", pretty(&m.key), Do::Macro(i)));
        self.songs.iter().for_each(|s| add(s.title.clone(), "Cântare", String::new(), Do::Song(s.id.clone())));
        self.progs.iter().enumerate().for_each(|(i, p)| add(p.0.clone(), "Program", String::new(), Do::Prog(i)));
        super::settings::TABS.iter().enumerate().for_each(|(i, t)| add(t.0.into(), "Setări", String::new(), Do::Tab(i)));
        super::settings::labels().into_iter().for_each(|(t, l)| add(l.clone(), &format!("Setări · {}", t), String::new(), Do::Find(l)));
        theme::THEMES.iter().for_each(|t| add(format!("Tema {}", t.name), "Aspect", String::new(), Do::Theme(t.id)));
        let mut c = Cmdr { all, cur: Vec::new(), q: String::new(), k: 0 };
        c.filter();
        self.modal(Modal::Palette(c));
    }
    fn run_cmd(&mut self, d: Do) {
        self.focus_search();
        match d {
            Do::Act(a) => self.act(a),
            Do::Scene(i) => self.apply_scene(i),
            Do::Macro(i) => self.run_macro(i),
            Do::Song(s) => self.open_song(&s, false),
            Do::Prog(i) => self.open_prog(i),
            Do::Tab(i) => { self.tab = i; if self.drawer.is_none() { self.toggle_drawer() } }
            Do::Find(s) => self.find_setting(&s),
            Do::Theme(t) => { self.pf.raw.set("accent", Json::from("")); self.pref("theme", Json::from(t)) }
        }
    }
    pub fn open_prog(&mut self, i: usize) {
        if let Some((n, l)) = self.progs.get(i).cloned() {
            self.prog = l;
            self.prog_i = -1;
            self.save_prog();
            self.say(format!("Program deschis: {}", n));
        }
    }
    pub fn save_named(&mut self) {
        if self.prog.is_empty() {
            return self.say("Programul e gol");
        }
        let t = super::clock::now().date("long");
        self.ask("Salvează programul", "Numele programului", t.rsplit_once(' ').map(|x| x.0).unwrap_or(&t), |p, n| {
            let l = p.prog.clone();
            match p.progs.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 = l, None => p.progs.push((n.clone(), l)) }
            p.save_progs();
            p.say(format!("Program salvat: {}", n));
        });
    }
    pub fn open_named(&mut self) {
        let has = !self.progs.is_empty();
        let mut b = Vec::new();
        if has {
            b.push(Btn { label: "Șterge".into(), kind: Kind::Stop, needs: true });
        }
        b.push(btn("Din fișier…", Kind::Plain));
        b.push(btn("Exportă", Kind::Plain));
        if has {
            b.push(Btn { label: "Deschide".into(), kind: Kind::Go, needs: true });
        }
        self.modal(Modal::Dlg(Dlg {
            title: "Programe salvate".into(),
            body: if has { String::new() } else { "Nu ai salvat încă niciun program. Poți încărca unul dintr-un fișier.".into() },
            choices: self.progs.iter().map(|(n, l)| (n.clone(), format!("{} elemente", l.len()))).collect(),
            btns: b,
            then: Some(Box::new(move |p, (b, c)| match (b.map(|b| if has { b } else { b + 1 }), c) {
                (Some(0), Some(c)) => { p.progs.remove(c); p.save_progs(); p.open_named() }
                (Some(1), _) => p.pick("Deschide un program", &["json"], false, false, |p, f| {
                    match std::fs::read_to_string(&f[0]).ok().and_then(|t| parse(&t).ok()).map(|j| shots(&j)).filter(|l| !l.is_empty()) {
                        Some(l) => { p.say(format!("Program încărcat: {} elemente", l.len())); p.prog = l; p.prog_i = -1; p.save_prog() }
                        None => p.fail("Fișier de program invalid"),
                    }
                }),
                (Some(2), _) => p.save_as("program.json", Json::Arr(p.prog.iter().map(|s| s.json()).collect()).dump()),
                (Some(3), Some(c)) => p.open_prog(c),
                _ => {}
            })),
            ..Default::default()
        }));
    }
    /// Salvează un fișier text într-un folder ales.
    pub fn save_as(&mut self, name: &str, text: String) {
        #[cfg(droid)]
        {
            let f = self.eng.0.lock().paths.data.join("export").join(name);
            let r = std::fs::create_dir_all(f.parent().unwrap_or(&f)).and_then(|_| std::fs::write(&f, text));
            match r { Ok(()) => self.phone(&format!("salveaza {}", f.display())), Err(e) => self.fail(format!("Nu am putut salva: {}", e)) }
            return;
        }
        #[cfg(not(droid))]
        self.save_in(name, text);
    }
    #[cfg(not(droid))]
    fn save_in(&mut self, name: &str, text: String) {
        let name = name.to_string();
        self.pick("Alege folderul în care se salvează", &[], true, false, move |p, d| {
            let mut f = d[0].join(&name);
            let (s, e) = name.rsplit_once('.').unwrap_or((&name, "txt"));
            for i in 2.. {
                if !f.exists() {
                    break;
                }
                f = d[0].join(format!("{} {}.{}", s, i, e)); // nu suprascrie nimic
            }
            match std::fs::write(&f, text) { Ok(()) => p.say(format!("Salvat: {}", f.display())), Err(e) => p.fail(format!("Nu am putut salva: {}", e)) }
        });
    }
    pub fn edit_song(&mut self, sid: &str) {
        let s = self.songs.iter().find(|s| s.id == sid).cloned().unwrap_or_default();
        self.modal(Modal::Song { id: s.id, title: s.title, body: s.body });
    }

    // ---------------------------------------------------------------- importul cântărilor
    pub fn import_dialog(&mut self) {
        self.dlg("Importă cântări", "Alege folderul în care ții cântările. Se iau toate, și din subfoldere; numele fișierului devine titlul, iar fișierele de alt fel se sar.\n\nSe citesc: .txt și PowerPoint (.pptx, .ppt, .ppsx, .pps).", vec![btn("Alege fișiere", Kind::Plain), btn("Alege folderul", Kind::Go)], |p, r| match r {
            Some(0) => p.pick("Alege cântările", &songs::EXTS, false, true, |p, f| p.import(f)),
            Some(1) => p.pick("Alege folderul cu cântări", &songs::EXTS, true, false, |p, f| p.import(f)),
            _ => {}
        });
    }
    pub fn import(&mut self, paths: Vec<PathBuf>) {
        if self.importing || paths.is_empty() {
            return;
        }
        self.importing = true;
        let many = paths.len() > 1 || paths[0].is_dir();
        let pr = Arc::new(Progress { total: 0, done: Default::default(), stop: Default::default(), name: Default::default() });
        self.say("Se caută cântările…");
        self.spawn(move |_| {
            let files = songs::collect(&paths);
            let n = files.iter().filter(|f| songs::known(&f.0)).count();
            let pr = Arc::new(Progress { total: n, done: Default::default(), stop: Default::default(), name: Default::default() });
            let _ = many;
            Box::new(move |p: &mut Panel| {
                if n > 8 {
                    p.modal(Modal::Progress { title: "Import cântările".into(), p: pr.clone() });
                }
                p.spawn(move |_| {
                    let g = songs::load(files, &pr);
                    Box::new(move |p: &mut Panel| {
                        p.modals.retain(|m| !matches!(m, Modal::Progress { .. }));
                        p.importing = false;
                        p.merge(g, many);
                    })
                });
            })
        });
        let _ = pr;
    }
    fn merge(&mut self, g: songs::Got, many: bool) {
        let skipped = g.skipped.iter().map(|(e, n)| format!("{} ({})", if e.is_empty() { "fără extensie".into() } else { format!(".{}", e) }, n)).take(12).collect::<Vec<_>>().join(", ");
        if g.files == 0 {
            if !many && !skipped.is_empty() {
                return self.fail(format!("Nu știu să import fișiere {}. Se citesc .txt, .pptx și .ppt.", skipped.split(' ').next().unwrap_or("")));
            }
            let b = format!("{}Se citesc: .txt, .pptx, .ppsx, .ppt, .pps.", if skipped.is_empty() { "Folderul este gol.\n\n".into() } else { format!("În folder sunt doar fișiere pe care nu le pot citi: {}.\n\n", skipped) });
            return self.dlg("Nu am găsit cântări", &b, vec![btn("Am înțeles", Kind::Go)], |_, _| {});
        }
        let m = songs::merge(&self.songs, g.songs.clone());
        for (i, d) in m.dirs {
            self.songs[i].dir = d;
        }
        let last = m.last.map(|i| self.songs[i].id.clone());
        let fresh = m.fresh.len();
        let mut last = self.add_songs(m.fresh).or(last);
        let same = m.same;
        if m.clash.is_empty() {
            return self.finish_import(g, many, fresh, 0, 0, same, skipped, last);
        }
        let n = m.clash.len();
        let clash = m.clash;
        let names: Vec<String> = clash.iter().take(12).map(|c| c.1.title.clone()).collect();
        let body = names.join("\n") + &if n > 12 { format!("\n… și încă {}", n - 12) } else { String::new() };
        self.dlg(&if n == 1 { "O cântare există deja, cu alt text".to_string() } else { format!("{} cântări există deja, cu alt text", n) }, &body, vec![btn("Ține-le pe amândouă", Kind::Plain), btn("Înlocuiește-le", Kind::Plain), btn("Păstrează-le pe ale mele", Kind::Go)], move |p, r| {
            let (mut add, mut swap, mut kept) = (0, 0, 0);
            match r {
                Some(0) => { add = n; last = p.add_songs(clash.into_iter().map(|c| c.1).collect()).or(last) }
                Some(1) => { swap = n; for (i, s) in clash { p.songs[i].body = s.body; if !s.dir.is_empty() { p.songs[i].dir = s.dir } last = Some(p.songs[i].id.clone()) } }
                _ => kept = n,
            }
            p.finish_import(g, many, fresh + add, swap, kept, same, skipped, last);
        });
    }
    fn add_songs(&mut self, l: Vec<Song>) -> Option<String> {
        let mut last = None;
        for mut s in l {
            s.id = Panel::new_id();
            last = Some(s.id.clone());
            self.songs.push(s);
        }
        last
    }
    #[allow(clippy::too_many_arguments)]
    fn finish_import(&mut self, g: songs::Got, many: bool, n: usize, swap: usize, kept: usize, same: usize, skipped: String, last: Option<String>) {
        if n + swap + same > 0 {
            self.save_songs();
        }
        let pl = |n: usize, a: &str, b: &str| format!("{} {}", thousands(n), if n == 1 { a } else { b });
        if !many {
            if let Some(l) = &last {
                self.open_song(l, false);
                if self.mob.is_some() {
                    self.settle(); // pe telefon: pagina cântării, oriunde erai
                }
            }
            if let Some(b) = g.bad.first() {
                return self.dlg("Importul nu a reușit", b, vec![btn("Am înțeles", Kind::Go)], |_, _| {});
            }
            let t = self.cur.title.clone();
            return self.say(if n > 0 { format!("Importat: {} · {}", t, pl(self.items.len(), "diapozitiv", "diapozitive")) } else if swap > 0 { format!("Înlocuit: {}", t) } else { "Cântarea era deja importată".into() });
        }
        let mut l = Vec::new();
        if swap > 0 { l.push(pl(swap, "înlocuită", "înlocuite")) }
        if same > 0 { l.push(pl(same, "era deja", "erau deja")) }
        if kept > 0 { l.push(pl(kept, "lăsată cum era", "lăsate cum erau")) }
        if g.stopped { l.push("Oprit înainte de final".into()) }
        if !skipped.is_empty() { l.push(format!("Sărite, de alt fel: {}", skipped)) }
        if g.bad.is_empty() && skipped.is_empty() && !g.stopped && n > 0 {
            return self.say(format!("{}{}", pl(n, "cântare importată", "cântări importate"), l.iter().map(|x| format!(" · {}", x)).collect::<String>()));
        }
        let title = if n > 0 { pl(n, "cântare importată", "cântări importate") } else if swap > 0 { "Cântări actualizate".into() } else { "Nimic nou de importat".into() };
        let pre = if g.bad.is_empty() { String::new() } else { format!("{}:\n{}", pl(g.bad.len(), "fișier necitit", "fișiere necitite"), g.bad.iter().take(400).cloned().collect::<Vec<_>>().join("\n")) };
        self.modal(Modal::Dlg(Dlg { title, body: l.join("\n"), pre, btns: vec![btn("Gata", Kind::Go)], ..Default::default() }));
    }

    // ---------------------------------------------------------------- importul Bibliei
    pub fn import_bible(&mut self) {
        self.pick("Alege Biblia (Zefania XML)", &["xml"], false, false, |p, f| p.stage_bible(f[0].clone()));
    }
    pub fn stage_bible(&mut self, f: PathBuf) {
        let name = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if let Some(w) = &mut self.welcome {
            w.err.clear();
            w.busy = true;
        }
        self.set_bible_msg(&format!("Se validează «{}»…", name), 'i');
        self.spawn(move |e| {
            let r = std::fs::read(&f).map_err(|e| format!("Fișierul nu poate fi citit: {}", e)).and_then(|d| crate::library::stage_upload(&mut e.0.lock(), &name, &d).map_err(|e| e.msg));
            let first = e.0.lock().bible.is_none();
            // fără nicio Biblie instalată, prima se activează direct
            let r = r.and_then(|(t, i)| if first { crate::library::commit_staged(&mut e.0.lock(), &t, true).map(|_| (t, i)).map_err(|e| e.msg) } else { Ok((t, i)) });
            Box::new(move |p: &mut Panel| {
                let (token, info) = match r {
                    Ok(x) => x,
                    Err(e) => {
                        if let Some(w) = &mut p.welcome { w.busy = false; w.err = e.clone() }
                        return p.set_bible_msg(&e, 'e');
                    }
                };
                let n = |k: &str| info.get(k).and_then(|v| v.as_i64()).unwrap_or(0) as usize;
                let sum = format!("«{}» · {} cărți · {} versete", info.str_or("name", ""), n("books"), thousands(n("verses")));
                if first {
                    p.reload_bible();
                    p.sync();
                    p.set_bible_msg(&format!("Biblia {} a fost importată și activată.", sum), 'o');
                    return p.focus_search();
                }
                p.dlg("Biblie validă", &format!("{}. Dorești să o activezi acum? Biblia curentă rămâne instalată și o poți reactiva oricând.", sum), vec![btn("Anulează", Kind::Plain), btn("Doar salvează", Kind::Plain), btn("Activează", Kind::Go)], move |p, r| match r {
                    Some(b @ 1..=2) => {
                        let r = p.eng.post("/api/bible/commit", &jobj! { "token" => token, "activate" => b == 2 });
                        if r.get("ok") != Some(&Json::Bool(true)) {
                            let e = r.str_or("error", "Importul a eșuat.");
                            return p.set_bible_msg(&e, 'e');
                        }
                        if b == 2 { p.reload_bible(); p.sync() } else { p.lib = p.eng.get("/api/bible/library", &[]) }
                        p.set_bible_msg(&if b == 2 { format!("Biblia {} este acum activă.", sum) } else { format!("Biblia {} a fost salvată în bibliotecă.", sum) }, 'o');
                    }
                    _ => { p.eng.post("/api/bible/cancel", &jobj! { "token" => token }); p.set_bible_msg("Import anulat. Biblia activă nu a fost modificată.", 'i') }
                });
            })
        });
    }
    pub fn activate_bible(&mut self, bid: &str) {
        let r = self.eng.post("/api/bible/activate", &jobj! { "id" => bid });
        if r.get("ok") == Some(&Json::Bool(false)) {
            let e = r.str_or("error", "Nu s-a putut activa.");
            return self.set_bible_msg(&e, 'e');
        }
        self.reload_bible();
        self.sync();
        self.set_bible_msg("Biblia activă a fost schimbată.", 'o');
    }
    /// Fișierele trase în fereastră: cântări, o Biblie sau imagini pentru fundal.
    pub fn take_drop(&mut self) {
        let f = std::mem::take(&mut self.dropped);
        if f.is_empty() || !self.modals.is_empty() {
            return;
        }
        let is = |p: &Path, e: &[&str]| e.contains(&songs::ext(p).as_str());
        if let Some(x) = f.iter().find(|p| is(p, &["xml"])) {
            return self.stage_bible(x.clone());
        }
        if let Some(x) = f.iter().find(|p| is(p, &["json"])) {
            return self.ask_profile(x);
        }
        if self.welcome.is_some() && self.mob.is_none() {
            return self.fail("Trage aici un fișier Zefania XML.");
        }
        if f.iter().any(|p| is(p, &["scriptora"])) {
            return self.fail("Pluginurile nu funcționează încă în varianta nativă. Pornește „scriptora --web” pentru ele.");
        }
        if f.iter().all(|p| is(p, MEDIA)) {
            let p = f[0].clone();
            return self.upload(p, |p, n| p.set_background(&n));
        }
        self.import(f);
    }
    pub fn set_background(&mut self, n: &str) {
        let i = if self.pf.t("bgTarget") == "idle" { "i" } else { "" };
        let mut v = vec![(format!("{}bgType", i), Json::from("media")), (format!("{}media", i), Json::from(n))];
        if i == "i" {
            v.push(("idleBg".into(), Json::Bool(true)));
        }
        self.set_all(v, true);
    }
}
pub const MEDIA: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp", "avif", "mp4", "webm", "ogv", "mkv", "mov"];
impl Cmdr {
    /// Începutul cuvintelor întâi, apoi literele în ordine.
    fn filter(&mut self) {
        let f = norm(self.q.trim());
        let score = |n: &str| -> i32 {
            if f.is_empty() {
                return 1;
            }
            match n.find(&f) {
                Some(0) => 100,
                Some(i) => if n[..i].ends_with(' ') { 80 } else { 60 },
                None => { let mut it = n.chars(); if f.chars().filter(|c| !c.is_whitespace()).all(|c| it.any(|x| x == c)) { 20 } else { 0 } }
            }
        };
        let mut v: Vec<(i32, usize)> = self.all.iter().enumerate().map(|(i, x)| (score(&x.1), i)).filter(|x| x.0 > 0).collect();
        v.sort_by_key(|x| -x.0);
        self.cur = v.into_iter().take(40).map(|x| x.1).collect();
        self.k = 0;
    }
}

// ---------------------------------------------------------------- desenarea
impl Panel {
    fn shade(&mut self, k: f32) -> bool {
        let r = rect(0.0, 0.0, self.ui.w, self.ui.h);
        self.ui.over_begin(r);
        self.ui.fill(&r, 0.0, alpha(0xff000000, 0.62 * k));
        self.ui.pressed && self.ui.hover(&r)
    }
    /// Cadrul unei ferestre; întoarce interiorul.
    fn sheet(&mut self, w: f32, h: f32, k: f32) -> Rect {
        let u = &mut self.ui;
        let (w, h) = (w.min(u.w - 24.0), h.min(u.h - 24.0));
        let r = rect((u.w - w) / 2.0, (u.h - h) / 2.0 + (1.0 - k) * 14.0, w, h);
        let rad = u.rad + 4.0;
        u.drop_shadow(&r, rad, 40.0, 0x99000000);
        u.fill(&r, rad, u.p.pn);
        u.line(&r, rad, 1.0, u.p.ln);
        r.inset(22.0)
    }
    /// Butoanele de jos, aliniate la dreapta. Întoarce pe cel apăsat (Enter = ultimul activ de tip „Go”).
    fn row(&mut self, r: Rect, key: Id, b: &[Btn], ok: bool) -> Option<usize> {
        let mut out = None;
        let mut x = r.right();
        let all: f32 = b.iter().map(|b| self.ui.btn_w(&b.label, false, 13.5).max(84.0) + 8.0).sum::<f32>() - 8.0;
        let fit = (r.w / all).min(1.0); // pe telefon, multe butoane se strâng
        for (i, b) in b.iter().enumerate().rev() {
            let w = self.ui.btn_w(&b.label, false, 13.5).max(84.0) * fit;
            x -= w;
            let on = ok || !b.needs;
            if self.ui.button_en(sub(key, i), rect(x, r.y, w, 36.0), &b.label, None, b.kind, 13.5, on) || (on && b.kind == Kind::Go && self.ui.hit("Enter")) {
                out = Some(i);
            }
            x -= 8.0 * fit;
        }
        out
    }
    /// Desenează ferestrele deschise, de jos în sus; doar cea mai de sus primește clicuri.
    pub fn draw_modals(&mut self) {
        let n = self.modals.len();
        for i in 0..n {
            if i >= self.modals.len() {
                break;
            }
            // fiecare fereastră se scoate cât se desenează, ca acțiunile ei să poată deschide altele
            let m = std::mem::replace(&mut self.modals[i], Modal::Ask { title: String::new(), hint: String::new(), val: String::new(), then: None });
            let top = i + 1 == n;
            let keys = if top { Vec::new() } else { std::mem::take(&mut self.ui.keys) };
            let r = self.draw_modal(m, sub(id("modal"), i));
            self.ui.over_end();
            if !top {
                self.ui.keys = keys;
            }
            match r {
                Some(m) if i < self.modals.len() => self.modals[i] = m,
                _ => { if i < self.modals.len() { self.modals.remove(i); } if self.modals.is_empty() && self.drawer.is_none() && self.editor.is_none() && self.ui.focus == 0 { self.focus_search() } self.ui.wake(0) }
            }
        }
    }
    /// `None` = s-a închis.
    fn draw_modal(&mut self, m: Modal, key: Id) -> Option<Modal> {
        let k = self.ui.appear(key, 180.0);
        let out = match &m { Modal::Color(_) => { let r = rect(0.0, 0.0, self.ui.w, self.ui.h); self.ui.over_begin(r); self.ui.pressed } _ => self.shade(k) };
        let p = self.ui.p;
        let (reg, semi) = (Fonts::inter(400), Fonts::inter(600));
        match m {
            Modal::Dlg(mut d) => {
                let w = 480.0f32.min(self.ui.w - 24.0);
                let iw = w - 44.0;
                let tp = self.ui.para(&d.title, &semi, 18.0, iw, 1.3);
                let bp = self.ui.para(&d.body, &reg, 14.0, iw, 1.5);
                let bh = if d.body.is_empty() { 0.0 } else { bp.h().min(self.ui.h * 0.5) + 14.0 };
                let ph = if d.pre.is_empty() { 0.0 } else { (d.pre.lines().count() as f32 * 18.2 + 28.0).min(220.0) + 12.0 };
                let ch = if d.choices.is_empty() { 0.0 } else { (d.choices.len() as f32 * 56.0).min(280.0) + 12.0 };
                let mut r = self.sheet(w, 44.0 + tp.h() + 8.0 + bh + ph + ch + 36.0, k);
                let t = r.top(tp.h() + 8.0);
                self.ui.draw_para(t.x, t.y, t.w, &d.title, &tp, &semi, 18.0, p.tx, Al::L);
                if bh > 0.0 {
                    let b = r.top(bh);
                    let b = rect(b.x, b.y, b.w, b.h - 14.0);
                    let y = self.ui.scroll_begin(sub(key, 50), b, bp.h());
                    self.ui.draw_para(b.x, y, b.w, &d.body, &bp, &reg, 14.0, p.mu, Al::L);
                    self.ui.scroll_end();
                }
                if ph > 0.0 {
                    let mut b = r.top(ph);
                    b.h -= 12.0;
                    let mut t = d.pre.clone();
                    self.ui.area(sub(key, 51), b, &mut t, "", 12.5);
                }
                if ch > 0.0 {
                    let mut b = r.top(ch);
                    b.h -= 12.0;
                    let y = self.ui.scroll_begin(sub(key, 52), b, d.choices.len() as f32 * 56.0 - 6.0);
                    for (i, (a, s)) in d.choices.iter().enumerate() {
                        let q = rect(b.x, y + i as f32 * 56.0, b.w - 8.0, 50.0);
                        let (h, _, c) = self.ui.press(sub(sub(key, 53), i), &q);
                        let on = d.pick == Some(i);
                        self.ui.fill(&q, 10.0, if on { p.verbg } else if h { p.el } else { p.pn });
                        self.ui.line(&q, 10.0, 1.0, if on { p.ac } else { p.ln });
                        self.ui.text(&rect(q.x + 12.0, q.y + 6.0, q.w - 24.0, 20.0), a, &semi, 14.0, p.tx, Al::L);
                        self.ui.text(&rect(q.x + 12.0, q.y + 26.0, q.w - 24.0, 18.0), s, &reg, 12.0, p.mu, Al::L);
                        if c {
                            d.pick = Some(i);
                        }
                    }
                    self.ui.scroll_end();
                }
                let b = r.top(36.0);
                let hit = self.row(b, sub(key, 60), &d.btns, d.pick.is_some());
                let esc = self.ui.hit("Escape") || out && !self.hover_sheet(w, 0.0);
                if hit.is_some() || esc {
                    let pick = d.pick;
                    if let Some(t) = d.then.take() {
                        // butonul se socotește apăsat, fereastra se închide abia după
                        self.after(move |p| t(p, (hit, pick)));
                    }
                    return None;
                }
                Some(Modal::Dlg(d))
            }
            Modal::Ask { title, hint, mut val, mut then } => {
                let mut r = self.sheet(440.0, 172.0, k);
                let t = r.top(34.0);
                self.ui.text(&rect(t.x, t.y, t.w, 24.0), &title, &semi, 18.0, p.tx, Al::L);
                let f = r.top(50.0);
                self.ui.input(id("ask"), rect(f.x, f.y, f.w, 38.0), &mut val, &hint, 15.0);
                let ok = self.ui.enter == id("ask");
                let b = r.top(36.0);
                let hit = self.row(b, key, &[btn("Anulează", Kind::Plain), btn("Salvează", Kind::Go)], true);
                if ok || hit == Some(1) {
                    let v: String = val.trim().chars().take(80).collect();
                    if v.is_empty() {
                        return Some(Modal::Ask { title, hint, val, then });
                    }
                    if let Some(t) = then.take() {
                        self.after(move |p| t(p, v));
                    }
                    return None;
                }
                if hit.is_some() || self.ui.hit("Escape") {
                    return None;
                }
                Some(Modal::Ask { title, hint, val, then })
            }
            Modal::Song { id: sid, mut title, mut body } => {
                let h = self.ui.h * 0.86;
                let mut r = self.sheet(660.0, h.min(640.0), k);
                let new = sid.is_empty();
                let t = r.top(34.0);
                self.ui.text(&rect(t.x, t.y, t.w, 24.0), if new { "Cântare nouă" } else { "Editează cântarea" }, &semi, 18.0, p.tx, Al::L);
                let f = r.top(48.0);
                self.ui.input(id("st"), rect(f.x, f.y, f.w, 38.0), &mut title, "Titlu", 15.0);
                let b = r.low(36.0);
                r.low(12.0);
                self.ui.area(id("sb"), r, &mut body, "Strofa 1, rândul 1\nStrofa 1, rândul 2\n\n[Refren]\nUn rând gol începe un diapozitiv nou.", 14.5);
                let n = songs::slides(&body).len();
                self.ui.text(&b, &format!("{} {}", n, if n == 1 { "diapozitiv" } else { "diapozitive" }), &reg, 12.5, p.mu, Al::L);
                let bs: Vec<Btn> = if new { vec![btn("Anulează", Kind::Plain), btn("Salvează", Kind::Go)] } else { vec![btn("Șterge", Kind::Stop), btn("Anulează", Kind::Plain), btn("Salvează", Kind::Go)] };
                let save = self.ui.keys.iter().any(|k| !k.used && k.mods.ctrl && (k.name == "S" || k.name == "Enter"));
                let hit = self.row(b, key, &bs, true).map(|h| if new { h + 1 } else { h });
                if hit == Some(2) || save {
                    let t = if title.trim().is_empty() { songs::slides(&body).first().map(|s| s.text.lines().next().unwrap_or("").chars().take(60).collect()).unwrap_or_default() } else { title.trim().to_string() };
                    if t.is_empty() {
                        self.fail("Scrie un titlu sau un text");
                        return Some(Modal::Song { id: sid, title, body });
                    }
                    let i = if new { Panel::new_id() } else { sid };
                    match self.songs.iter_mut().find(|s| s.id == i) {
                        Some(s) => { s.title = t.clone(); s.body = body }
                        None => self.songs.push(Song { id: i.clone(), title: t.clone(), body, dir: String::new() }),
                    }
                    self.save_songs();
                    self.open_song(&i, false);
                    self.say(format!("Cântare salvată: {}", t));
                    return None;
                }
                if hit == Some(0) {
                    let (i, t) = (sid.clone(), title.clone());
                    self.after(move |p| p.dlg("Șterge cântarea", &format!("Ștergi „{}”?", t), vec![btn("Anulează", Kind::Plain), btn("Șterge", Kind::Stop)], move |p, r| if r == Some(1) {
                        p.songs.retain(|s| s.id != i);
                        p.modals.retain(|m| !matches!(m, Modal::Song { .. }));
                        p.save_songs();
                        p.say("Cântarea a fost ștearsă");
                    }));
                    return Some(Modal::Song { id: sid, title, body });
                }
                if hit == Some(1) || self.ui.hit("Escape") {
                    return None;
                }
                Some(Modal::Song { id: sid, title, body })
            }
            Modal::Progress { title, p: pr } => {
                let mut r = self.sheet(420.0, 178.0, k);
                let (n, t) = (pr.done.load(SeqCst), pr.total.max(1));
                let h = r.top(32.0);
                self.ui.text(&rect(h.x, h.y, h.w, 24.0), &title, &semi, 18.0, p.tx, Al::L);
                let l = r.top(22.0);
                self.ui.text(&l, &format!("{} din {}", thousands(n), thousands(t)), &reg, 13.5, p.mu, Al::L);
                let l = r.top(22.0);
                let name = pr.name.lock().map(|n| n.clone()).unwrap_or_default();
                self.ui.text(&l, &name, &reg, 12.5, p.mu, Al::L);
                let b = r.top(10.0);
                self.ui.fill(&b, 5.0, p.inp);
                self.ui.fill(&rect(b.x, b.y, (b.w * n as f32 / t as f32).max(10.0), b.h), 5.0, p.ac);
                r.top(12.0);
                if self.row(r, key, &[btn("Oprește", Kind::Plain)], true).is_some() || self.ui.hit("Escape") {
                    pr.stop.store(true, SeqCst);
                }
                self.ui.wake(50);
                Some(Modal::Progress { title, p: pr })
            }
            Modal::Palette(mut c) => {
                let w = 600.0f32.min(self.ui.w - 24.0);
                let lh = (c.cur.len().max(1) as f32 * 36.0 + 12.0).min(self.ui.h * 0.5);
                let r = rect((self.ui.w - w) / 2.0, self.ui.h * 0.12 + (1.0 - k) * -10.0, w, 52.0 + lh);
                self.ui.drop_shadow(&r, 16.0, 40.0, 0x99000000);
                self.ui.fill(&r, 16.0, p.pn);
                self.ui.line(&r, 16.0, 1.0, p.ln);
                self.ui.icon(Icon::Search, r.x + 26.0, r.y + 27.0, 18.0, p.mu);
                let mut nav = 0i32;
                for k in self.ui.keys.iter_mut().filter(|k| !k.used) {
                    match k.name.as_str() { "ArrowDown" => { nav += 1; k.used = true } "ArrowUp" => { nav -= 1; k.used = true } "PageDown" => { nav += 8; k.used = true } "PageUp" => { nav -= 8; k.used = true } _ => {} }
                }
                self.ui.focus = id("pal");
                if self.ui.plain_input(id("pal"), rect(r.x + 44.0, r.y + 4.0, w - 60.0, 46.0), &mut c.q, "Scrie ce vrei să faci…", 17.0) {
                    c.filter();
                    self.ui.scroll_top(id("palist"));
                }
                self.ui.fill(&rect(r.x, r.y + 51.0, w, 1.0), 0.0, p.ln);
                let b = rect(r.x + 6.0, r.y + 58.0, w - 12.0, lh - 12.0);
                if nav != 0 && !c.cur.is_empty() {
                    c.k = (c.k as i32 + nav).clamp(0, c.cur.len() as i32 - 1) as usize;
                    self.ui.scroll_to(id("palist"), c.k as f32 * 36.0, c.k as f32 * 36.0 + 36.0, b.h, false);
                }
                let mut run = if self.ui.enter == id("pal") || self.ui.hit("Enter") { Some(c.k) } else { None };
                let y = self.ui.scroll_begin(id("palist"), b, c.cur.len() as f32 * 36.0);
                for (i, x) in c.cur.iter().enumerate() {
                    let q = rect(b.x, y + i as f32 * 36.0, b.w - 6.0, 36.0);
                    if !self.ui.visible(&q) {
                        continue;
                    }
                    let (h, _, cl) = self.ui.press(sub(key, 100 + i), &q);
                    if h || i == c.k {
                        self.ui.fill(&q, 9.0, if i == c.k { p.el } else { alpha(p.el, 0.5) });
                    }
                    if cl {
                        run = Some(i);
                    }
                    let (n, _, g, kb, _) = &c.all[*x];
                    let kw = if kb.is_empty() { 0.0 } else { self.ui.text_w(kb, &reg, 12.0) + 12.0 };
                    let gw = self.ui.text_w(g, &reg, 12.0);
                    self.ui.text(&rect(q.right() - 12.0 - kw + 12.0, q.y, kw, q.h), kb, &reg, 12.0, p.gd, Al::L);
                    self.ui.text(&rect(q.right() - 12.0 - kw - gw, q.y, gw + 1.0, q.h), g, &reg, 12.0, p.mu, Al::L);
                    self.ui.text(&rect(q.x + 12.0, q.y, q.w - kw - gw - 40.0, q.h), n, &Fonts::inter(500), 14.0, p.tx, Al::L);
                }
                if c.cur.is_empty() {
                    self.ui.text(&rect(b.x + 12.0, y, b.w, 30.0), "Nimic găsit.", &reg, 13.0, p.mu, Al::L);
                }
                self.ui.scroll_end();
                if let Some(d) = run.and_then(|i| c.cur.get(i)).map(|x| c.all[*x].4.clone()) {
                    self.after(move |p| p.run_cmd(d));
                    return None;
                }
                if self.ui.hit("Escape") || out && !r.has(self.ui.mouse.0, self.ui.mouse.1) {
                    return None;
                }
                Some(Modal::Palette(c))
            }
            Modal::Color(mut c) => {
                let (w, h) = (252.0, 262.0);
                let x = (c.at.right() - w).clamp(8.0, self.ui.w - w - 8.0);
                let y = if c.at.bottom() + h + 8.0 < self.ui.h { c.at.bottom() + 6.0 } else { (c.at.y - h - 6.0).max(8.0) };
                let r = rect(x, y, w, h);
                self.ui.drop_shadow(&r, 14.0, 26.0, 0x99000000);
                self.ui.fill(&r, 14.0, p.pn);
                self.ui.line(&r, 14.0, 1.0, p.elb);
                let sv = rect(r.x + 12.0, r.y + 12.0, w - 24.0, 140.0);
                // pătratul saturație × luminozitate, din fâșii
                let n = 57;
                for i in 0..n {
                    let q = rect(sv.x + sv.w * i as f32 / n as f32, sv.y, sv.w / n as f32 + 1.0, sv.h);
                    let q = q.cut(&sv);
                    self.ui.grad(&q, 0.0, 180.0, &[hsv(c.h, i as f32 / (n - 1) as f32, 1.0), 0xff000000]);
                }
                let hu = rect(r.x + 12.0, sv.bottom() + 12.0, w - 24.0, 16.0);
                self.ui.grad(&hu, 8.0, 90.0, &[0, 60, 120, 180, 240, 300, 360].map(|h| hsv(h as f32 % 360.0, 1.0, 1.0)));
                self.ui.direct(&sv, false);
                self.ui.direct(&hu, false);
                let (_, a, _) = self.ui.press(sub(key, 1), &sv);
                let (_, b, _) = self.ui.press(sub(key, 2), &hu);
                let (mx, my) = self.ui.mouse;
                let mut ch = false;
                if a {
                    (c.s, c.v) = (((mx - sv.x) / sv.w).clamp(0.0, 1.0), 1.0 - ((my - sv.y) / sv.h).clamp(0.0, 1.0));
                    ch = true;
                }
                if b {
                    c.h = ((mx - hu.x) / hu.w).clamp(0.0, 0.9999) * 360.0;
                    ch = true;
                }
                let cc = hsv(c.h, c.s, c.v);
                for (x, y, col) in [(sv.x + c.s * sv.w, sv.y + (1.0 - c.v) * sv.h, cc), (hu.x + c.h / 360.0 * hu.w, hu.y + 8.0, hsv(c.h, 1.0, 1.0))] {
                    self.ui.fill(&rect(x - 9.0, y - 9.0, 18.0, 18.0), 9.0, 0xffffffff);
                    self.ui.fill(&rect(x - 7.0, y - 7.0, 14.0, 14.0), 7.0, col);
                }
                let y = hu.bottom() + 12.0;
                self.ui.fill(&rect(r.x + 12.0, y, 44.0, 32.0), 8.0, cc);
                self.ui.line(&rect(r.x + 12.0, y, 44.0, 32.0), 8.0, 1.0, p.elb);
                if self.ui.input(sub(key, 3), rect(r.x + 64.0, y, 100.0, 32.0), &mut c.hex, "#ffffff", 13.5) {
                    let h = c.hex.trim().trim_start_matches('#');
                    if h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()) {
                        let v = hex(h);
                        (c.h, c.s, c.v) = to_hsv(v);
                        (c.set)(self, v);
                    }
                }
                let ok = self.ui.button(sub(key, 4), rect(r.right() - 76.0, y, 64.0, 32.0), "Gata", None, Kind::Go, 13.0);
                for (i, s) in ["#ffffff", "#000000", "#f5c542", "#3d8bff", "#19c9a5", "#e5484d", "#9b6bff", "#0b1d3a"].iter().enumerate() {
                    let q = rect(r.x + 12.0 + i as f32 * 28.9, y + 42.0, 25.0, 22.0);
                    let (_, _, cl) = self.ui.press(sub(key, 10 + i), &q);
                    self.ui.fill(&q, 6.0, hex(s));
                    self.ui.line(&q, 6.0, 1.0, p.elb);
                    if cl {
                        let v = hex(s);
                        (c.h, c.s, c.v) = to_hsv(v);
                        ch = true;
                    }
                }
                if ch {
                    let v = hsv(c.h, c.s, c.v);
                    c.hex = to_hex(v);
                    (c.set)(self, v);
                }
                if ok || self.ui.hit("Escape") || self.ui.enter != 0 || out && !r.has(mx, my) && self.ui.active == 0 {
                    return None;
                }
                Some(Modal::Color(c))
            }
            Modal::Pick(mut f) => {
                let (w, h) = (820.0f32.min(self.ui.w - 24.0), 560.0f32.min(self.ui.h - 24.0));
                let mut r = self.sheet(w, h, k);
                let t = r.top(34.0);
                self.ui.text(&rect(t.x, t.y, t.w, 24.0), &f.title.clone(), &semi, 18.0, p.tx, Al::L);
                let bar = r.top(46.0);
                let mut to: Option<PathBuf> = None;
                if self.ui.button(sub(key, 1), rect(bar.x, bar.y, 38.0, 36.0), "", Some(Icon::Up), Kind::Plain, 14.0) || self.ui.focus == 0 && self.ui.hit("Backspace") {
                    to = f.dir.parent().map(|p| p.to_path_buf());
                }
                self.ui.input(sub(key, 2), rect(bar.x + 46.0, bar.y, bar.w - 46.0, 36.0), &mut f.path, "calea folderului", 13.5);
                if self.ui.enter == sub(key, 2) {
                    let q = PathBuf::from(f.path.trim().replacen('~', &home().display().to_string(), if f.path.starts_with('~') { 1 } else { 0 }));
                    if q.is_dir() { to = Some(q) } else if q.is_file() && !f.folder { return self.picked(f, vec![q]) } else { self.fail("Folderul nu există") }
                }
                let foot = r.low(36.0);
                r.low(12.0);
                let mut side = r.left(168.0);
                r.left(12.0);
                for (i, (n, d, ic)) in places().into_iter().enumerate() {
                    let q = side.top(34.0);
                    if q.h < 34.0 {
                        break;
                    }
                    let q = rect(q.x, q.y, q.w, 32.0);
                    let (h, _, c) = self.ui.press(sub(key, 200 + i), &q);
                    let on = d == f.dir;
                    if h || on {
                        self.ui.fill(&q, 8.0, if on { p.verbg } else { p.el });
                    }
                    self.ui.icon(ic, q.x + 18.0, q.y + 16.0, 16.0, p.gd);
                    self.ui.text(&rect(q.x + 34.0, q.y, q.w - 40.0, q.h), &n, &reg, 13.5, p.tx, Al::L);
                    if c {
                        to = Some(d);
                    }
                }
                self.ui.fill(&r, 10.0, p.inp);
                self.ui.line(&r, 10.0, 1.0, p.ln);
                let b = r.inset(5.0);
                let y = self.ui.scroll_begin(id("fs"), b, f.list.len() as f32 * 30.0);
                let mut done = false;
                for i in 0..f.list.len() {
                    let q = rect(b.x, y + i as f32 * 30.0, b.w - 6.0, 30.0);
                    if !self.ui.visible(&q) {
                        continue;
                    }
                    let (n, dir, size) = f.list[i].clone();
                    let (h, _, _) = self.ui.press(sub(key, 1000 + i), &q);
                    let on = f.sel.contains(&i);
                    if on || h {
                        self.ui.fill(&q, 7.0, if on { p.ac } else { p.el });
                    }
                    let dim = f.folder && !dir;
                    let c = if on { 0xffffffff } else if dim { p.mu } else { p.tx };
                    self.ui.icon(if dir { Icon::Folder } else { Icon::File }, q.x + 16.0, q.y + 15.0, 15.0, if dir { p.gd } else { p.mu });
                    self.ui.text(&rect(q.x + 32.0, q.y, q.w - 110.0, q.h), &n, &reg, 13.5, c, Al::L);
                    if !dir {
                        let s = if size > 1 << 20 { format!("{:.1} MB", size as f64 / 1048576.0) } else { format!("{} KB", size.div_ceil(1024)) };
                        self.ui.text(&rect(q.right() - 90.0, q.y, 82.0, q.h), &s, &reg, 12.0, if on { 0xffffffff } else { p.mu }, Al::R);
                    }
                    if h && self.ui.pressed_on(sub(key, 1000 + i)) {
                        if self.ui.clicks >= 2 || dir && !f.folder {
                            if dir { to = Some(f.dir.join(&n)) } else if !f.folder { f.sel = vec![i]; done = true }
                        } else if dir {
                            f.sel = vec![i];
                        } else if !f.folder {
                            if f.many && self.ui.mods.shift && !f.sel.is_empty() {
                                let a = *f.sel.last().unwrap();
                                f.sel = (a.min(i)..=a.max(i)).filter(|x| !f.list[*x].1).collect();
                            } else if f.many && self.ui.mods.ctrl {
                                if on { f.sel.retain(|x| *x != i) } else { f.sel.push(i) }
                            } else {
                                f.sel = vec![i];
                            }
                        }
                    }
                }
                if f.list.is_empty() {
                    self.ui.text(&rect(b.x, b.y + 10.0, b.w, 30.0), "Folder gol", &reg, 13.5, p.mu, Al::C);
                }
                self.ui.scroll_end();
                let into = f.folder.then(|| f.sel.first().filter(|i| f.list[**i].1).map(|i| f.list[*i].0.clone())).flatten();
                let info = if f.folder { let n = f.list.iter().filter(|x| !x.1).count(); match &into { Some(n) => format!("Folderul „{}”", n), None if f.exts.is_empty() => String::new(), None => format!("{} fișiere potrivite aici, plus cele din subfoldere", n) } } else if f.many && f.sel.len() > 1 { format!("{} fișiere alese", f.sel.len()) } else if f.hidden > 0 { format!("{} fișiere de alt fel sunt ascunse", f.hidden) } else { String::new() };
                self.ui.text(&rect(foot.x, foot.y, foot.w - 280.0, foot.h), &info, &reg, 12.5, p.mu, Al::L);
                let bs = [btn("Anulează", Kind::Plain), Btn { label: if f.folder { "Alege folderul".into() } else { "Deschide".into() }, kind: Kind::Go, needs: true }];
                let hit = self.row(foot, sub(key, 9), &bs, f.folder || f.sel.iter().any(|i| !f.list[*i].1));
                if let Some(d) = to {
                    f.go(d);
                    self.ui.scroll_top(id("fs"));
                    self.ui.wake(0);
                } else if hit == Some(1) || done {
                    let v = if f.folder { vec![into.map(|n| f.dir.join(n)).unwrap_or_else(|| f.dir.clone())] } else { f.sel.iter().filter(|i| !f.list[**i].1).map(|i| f.dir.join(&f.list[*i].0)).collect() };
                    return self.picked(f, v);
                }
                if hit == Some(0) || self.ui.hit("Escape") {
                    return None;
                }
                Some(Modal::Pick(f))
            }
        }
    }
    fn picked(&mut self, mut f: Picker, v: Vec<PathBuf>) -> Option<Modal> {
        self.pf.raw.set("lastDir", Json::from(f.dir.display().to_string()));
        self.save_ui();
        if let Some(t) = f.then.take() {
            self.after(move |p| t(p, v));
        }
        None
    }
    fn hover_sheet(&self, w: f32, _h: f32) -> bool {
        let (x, _) = self.ui.mouse;
        (x - self.ui.w / 2.0).abs() < w / 2.0
    }
    /// Se execută după ce cadrul de acum s-a terminat.
    pub fn after(&mut self, f: impl FnOnce(&mut Panel) + 'static) {
        self.later.push(Box::new(f));
        self.ui.wake(0);
    }
    pub fn draw_welcome(&mut self) {
        let w = match &self.welcome {
            Some(w) => (w.err.clone(), w.busy),
            None => return,
        };
        let k = self.ui.appear(id("welcome"), 450.0);
        let r = rect(0.0, 0.0, self.ui.w, self.ui.h);
        self.ui.over_begin(r);
        let p = self.ui.p;
        self.ui.fill(&r, 0.0, p.bg);
        self.ui.glow(r.w / 2.0, -20.0, 900.0, 520.0, p.glow);
        let (reg, semi, bold) = (Fonts::inter(400), Fonts::inter(600), Fonts::inter(700));
        let cw = 540.0f32.min(r.w - 40.0);
        let ep = self.ui.para(&w.0, &reg, 13.5, cw - 94.0, 1.45);
        let eh = if w.0.is_empty() { 0.0 } else { ep.h() + 38.0 };
        let hint = "Format acceptat: Zefania XML (.xml), cu toate cele 66 de cărți. Poți trage fișierul direct în această fereastră. Biblia se păstrează pe acest calculator și o poți schimba oricând din Setări → Biblie.";
        let hp = self.ui.para(hint, &reg, 12.5, cw - 68.0, 1.55);
        let h = 38.0 + 118.0 + 20.0 + 34.0 + 30.0 + 22.0 + 48.0 + eh + 18.0 + hp.h() + 30.0;
        let c = rect((r.w - cw) / 2.0, (r.h - h) / 2.0 + (1.0 - k) * 20.0, cw, h);
        self.ui.drop_shadow(&c, 24.0, 60.0, 0x88000000);
        self.ui.fill(&c, 24.0, p.pn);
        self.ui.line(&c, 24.0, 1.0, p.ln);
        let l = self.logo_at(110.0);
        let f = ((self.ui.now - self.ui.t0).as_secs_f32() * 1.25).sin() * 3.5 * self.ui.motion;
        self.ui.image(&l, r.w / 2.0 - l.w as f32 / self.ui.scale / 2.0, c.y + 38.0 + f, 1.0);
        let mut y = c.y + 38.0 + 118.0 + 20.0;
        self.ui.text(&rect(c.x, y, cw, 34.0), "Bine ai venit în Scriptora", &bold, 27.0, p.tx, Al::C);
        y += 40.0;
        self.ui.text(&rect(c.x + 20.0, y, cw - 40.0, 24.0), "Pentru a începe, importă Biblia pe care dorești să o folosești.", &reg, 15.0, p.mu, Al::C);
        y += 46.0;
        if w.1 {
            self.ui.text(&rect(c.x, y, cw, 48.0), "Se validează și se importă Biblia…", &semi, 15.0, p.mu, Al::C);
        } else if self.ui.button(id("wimp"), rect(r.w / 2.0 - 100.0, y, 200.0, 48.0), "Importă Biblia", Some(Icon::Book), Kind::On, 16.0) || self.modals.is_empty() && self.ui.hit("Enter") {
            self.import_bible();
        }
        y += 48.0;
        if eh > 0.0 {
            let b = rect(c.x + 34.0, y + 16.0, cw - 68.0, ep.h() + 22.0);
            self.ui.fill(&b, 10.0, 0xff3a1219);
            self.ui.line(&b, 10.0, 1.0, 0xff7a2330);
            self.ui.draw_para(b.x + 13.0, b.y + 11.0, b.w, &w.0, &ep, &reg, 13.5, 0xffffd0d6, Al::L);
            y += eh;
        }
        self.ui.draw_para(c.x + 34.0, y + 18.0, cw - 68.0, hint, &hp, &reg, 12.5, p.mu, Al::C);
        if self.ui.motion > 0.0 && self.modals.is_empty() {
            self.ui.wake(33);
        }
        self.ui.over_end();
    }
    pub fn logo_at(&mut self, h: f32) -> Arc<Image> {
        let z = (h * self.ui.scale) as u32;
        let l = &self.logo;
        self.logos.entry(z).or_insert_with(|| Arc::new(l.scaled((l.w as f32 / l.h.max(1) as f32 * z as f32) as usize, z as usize))).clone()
    }
}
