//! Scriptora pe telefon și tabletă: aceeași logică (panel.rs), altă așezare. Se comandă cu degetul, iar proiectorul primește doar versetul.
use super::dialogs::btn;
use super::font::Fonts;
use super::gfx::*;
use super::icons::Icon;
use super::panel::*;
use super::settings::{Drawer, PRE, TABS};
use super::show;
use super::ui::*;
use crate::json::Json;
use std::time::Instant;

pub enum Sheet {
    /// Cum se leagă telefonul de proiector.
    Link,
    Verse(usize),
    Song(String),
    Prog(usize),
}
#[derive(Default)]
pub struct Mob {
    /// 0 Biblia, 1 Cântări, 2 Program, 3 Ecran.
    pub tab: usize,
    lvl: u8, // 0 cărți, 1 capitole, 2 versete
    book: usize,
    song: bool, // strofele unei cântări, în locul listei
    last: Option<(String, u32, i64)>,
    from: Option<usize>, // primul verset al intervalului
    /// Proiecția pe tot ecranul telefonului, pentru televizoarele care doar îl oglindesc.
    pub mirror: Option<Instant>,
    sheet: Option<Sheet>,
    pub set: Option<usize>,
    draw: Drawer,
    awake: Option<bool>,
}
const TOP: f32 = 56.0;
/// Setările care nu au rost pe telefon.
const SKIP: [&str; 3] = ["Butoane", "Taste", "Aranjare"];

impl Panel {
    fn m(&mut self) -> &mut Mob {
        self.mob.get_or_insert_with(Default::default)
    }
    /// O cerere către partea de Android (vibrație, ecran aprins, alegerea ecranului fără fir…).
    pub fn phone(&mut self, _cmd: &str) {
        #[cfg(droid)]
        self.d.call(_cmd);
    }
    /// Proiectorul legat de telefon, dacă este unul.
    pub fn external(&self) -> Option<(usize, usize)> {
        Some(&self.mons.1).filter(|m| !m.is_empty()).map(|m| show::place(m, (m[0].x, m[0].y))).filter(|p| p.full).map(|p| (p.w, p.h))
    }
    /// Pagina în care se vede ce tocmai s-a deschis.
    pub fn settle(&mut self) {
        let song = self.mode == Mode::Text;
        let last = self.items.first().filter(|_| self.mode == Mode::Chapter).map(|i| (i.book.clone(), i.chapter, self.items.get(self.idx.max(0) as usize).map(|i| i.v as i64).unwrap_or(1)));
        let m = self.m();
        if song { (m.tab, m.song) = (1, true) } else { (m.tab, m.lvl) = (0, 2) }
        m.last = last.or(m.last.take());
        m.from = None;
        self.ui.focus = 0;
        if !self.status.1 {
            self.status.0.clear(); // pagina deschisă spune deja ce e în ea
        }
        self.ui.wake(0);
    }
    fn open_page(&mut self, t: usize) {
        self.ui.focus = 0;
        let same = self.m().tab == t;
        self.m().tab = t;
        self.m().from = None;
        if same {
            // încă o apăsare pe aceeași filă: înapoi la începutul ei
            let m = self.m();
            match t { 0 => m.lvl = 0, 1 => m.song = false, 3 => m.set = None, _ => {} }
        } else if t == 0 && self.mode == Mode::Text && self.m().lvl == 2 {
            // între timp lista a arătat o cântare: capitolul se deschide din nou, fără să se proiecteze
            match self.m().last.clone() { Some((b, c, v)) => { self.load_chapter(&b, c, v, true, false, None); } None => self.m().lvl = 0 }
        }
        if t == 3 {
            self.lib = self.eng.get("/api/bible/library", &[]);
            self.refresh_media();
        }
        self.ui.wake(0);
    }
    /// Butonul „înapoi” al telefonului: închide ce e deasupra, apoi urcă o pagină.
    pub fn back(&mut self) {
        self.ui.wake(0);
        if self.mob.as_ref().map(|m| m.mirror.is_some()).unwrap_or(false) {
            return self.set_mirror(false);
        }
        if self.ui.menu.take().is_some() {
            return;
        }
        if !self.modals.is_empty() {
            return self.ui.keys.push(KeyEv { name: "Escape".into(), text: String::new(), mods: Default::default(), used: false });
        }
        if self.editor.is_some() {
            return self.close_editor();
        }
        if self.ui.focus != 0 {
            self.ui.focus = 0;
            self.sug.clear();
            return;
        }
        let found = self.mode == Mode::Search;
        let m = self.m();
        if m.sheet.take().is_some() || m.from.take().is_some() || (m.tab == 3 && m.set.take().is_some()) {
            return;
        }
        if m.tab == 1 && m.song {
            m.song = false;
        } else if m.tab == 0 && m.lvl > 0 {
            m.lvl -= if found { m.lvl } else { 1 };
        } else if m.tab != 0 {
            self.open_page(0);
        } else {
            self.phone("acasa");
        }
    }
    pub fn set_mirror(&mut self, on: bool) {
        self.m().mirror = Some(Instant::now()).filter(|_| on);
        self.m().sheet = None;
        self.phone(if on { "oglinda 1" } else { "oglinda 0" });
        self.ui.wake(0);
    }
    /// Setările deschise din altă parte (de exemplu din fereastra de fundaluri) ajung în fila lor.
    pub fn open_setting(&mut self, i: usize) {
        self.open_page(3);
        self.m().set = Some(i);
        self.ui.scroll_top(id("mpane"));
    }
    /// Ce urmărește telefonul mereu: ecranul aprins și butoanele de volum cât timp se proiectează.
    pub fn mobile_tick(&mut self) {
        let live = self.show.is_some() || self.m().mirror.is_some() || (crate::ecran::on() && crate::ecran::watching(&self.eng.0.clone()) > 0);
        if self.m().awake != Some(live) {
            self.m().awake = Some(live);
            self.phone(if live { "treaz 1" } else { "treaz 0" });
        }
    }

    // ---------------------------------------------------------------- desenul
    pub fn draw_mobile(&mut self) {
        let (w, h) = (self.ui.w, self.ui.h);
        let p = self.ui.p;
        if self.m().mirror.is_some() {
            self.draw_mirror(w, h);
            return self.keys();
        }
        self.ui.fill(&rect(0.0, 0.0, w, h), 0.0, p.bg);
        self.ui.glow(w * 0.5, -40.0, w.max(500.0), 420.0, p.glow);
        if self.ui.panning() && self.modals.is_empty() && self.ui.focus != 0 && self.ui.focus != id("q") {
            self.ui.focus = 0; // la derulare tastatura face loc
        }
        // cu tastatura deschisă rămâne loc doar pentru ce scrii și ce găsești
        let typing = self.ui.focus != 0 && h < 560.0;
        let wide = w >= 700.0;
        let body = if wide {
            let rail = rect(0.0, TOP, 84.0, h - TOP);
            let side = (w * 0.4).clamp(280.0, 480.0);
            self.m_tabs(rail, true);
            self.m_monitor(rect(w - side - 12.0, TOP, side, h - TOP - 12.0));
            rect(rail.right(), TOP, w - rail.w - side - 24.0, h - TOP - 8.0)
        } else if typing {
            rect(0.0, TOP, w, h - TOP)
        } else {
            let strip = if h < 620.0 { 64.0 } else { 132.0 };
            let tabs = rect(0.0, h - 60.0, w, 60.0);
            self.m_tabs(tabs, false);
            self.m_strip(rect(0.0, tabs.y - strip, w, strip));
            rect(0.0, TOP, w, tabs.y - strip - TOP)
        };
        match self.m().tab {
            0 => self.page_bible(body),
            1 => self.page_songs(body),
            2 => self.page_prog(body),
            _ => self.page_set(body),
        }
        let low = if self.m().tab == 2 && !self.prog.is_empty() { 58.0 } else { 0.0 };
        self.m_toast(&rect(body.x, body.y, body.w, body.h - low));
        self.m_head(w);
        self.m_sheet();
        if self.editor.is_some() {
            self.draw_editor();
        }
        self.m_welcome();
        self.draw_modals();
        self.keys();
    }
    fn m_head(&mut self, w: f32) {
        let p = self.ui.p;
        let l = self.logo_at(30.0);
        self.ui.image(&l, 16.0, 12.0, 1.0);
        let x = 16.0 + l.w as f32 / self.ui.scale + 10.0;
        let on = self.show.is_some() || crate::ecran::on();
        let c = rect(w - 56.0, 8.0, 44.0, 40.0);
        let q = rect(x, 8.0, c.x - x - 8.0, 40.0);
        if self.ui.input_in(id("q"), q, &mut self.q, "ps 23 1 sau cuvinte…", 16.0, 20.0, 18.0) {
            self.typed_search();
        }
        self.ui.icon(Icon::Search, q.x + 20.0, q.y + 20.0, 16.0, p.mu);
        if !self.q.is_empty() {
            let r = rect(q.right() - 38.0, q.y, 38.0, q.h);
            let (_, _, cl) = self.ui.press(id("qx"), &r);
            self.ui.icon(Icon::Close, r.x + 18.0, r.y + 20.0, 13.0, p.mu);
            if cl {
                self.q.clear();
                self.sug.clear();
                self.ui.set_focus(id("q"), true, 0);
            }
        }
        if self.ui.enter == id("q") {
            self.ui.hit("Enter");
            let old = self.items.len();
            self.submit();
            if !self.status.1 || self.items.len() != old {
                self.settle();
            }
        }
        // legătura cu proiectorul: verde când e pornită
        let t = self.ui.ease(id("mlnk"), on as u8 as f32, 240.0);
        if self.ui.button(id("mcon"), c, "", Some(Icon::Screen), Kind::Plain, 17.0) {
            self.m().sheet = Some(Sheet::Link);
            self.ui.swallow();
        }
        if t > 0.0 {
            self.ui.fill(&rect(c.right() - 13.0, c.y + 3.0, 10.0 * t, 10.0 * t), 5.0, 0xff2ecc71);
        }
        self.ui.note(&c, if on { "legat" } else { "nelegat" });
        // sugestiile acoperă pagina
        if self.ui.focus != id("q") || self.sug.is_empty() {
            return;
        }
        let r = rect(8.0, TOP, (w - 16.0).min(720.0), self.sug.len() as f32 * 58.0 + 12.0);
        self.ui.over_begin(r);
        self.ui.drop_shadow(&r, 16.0, 30.0, 0x99000000);
        self.ui.fill(&r, 16.0, p.pn);
        self.ui.line(&r, 16.0, 1.0, p.ln);
        let mut go = None;
        for i in 0..self.sug.len() {
            let b = rect(r.x + 6.0, r.y + 6.0 + i as f32 * 58.0, r.w - 12.0, 56.0);
            if self.ui.hover(&b) {
                self.ui.fill(&b, 11.0, p.el);
                if self.ui.released {
                    go = Some(self.sug[i].go.clone());
                }
            }
            let (a, t) = (self.sug[i].a.clone(), self.sug[i].b.clone());
            self.ui.text(&rect(b.x + 12.0, b.y + 7.0, b.w - 24.0, 21.0), &a, &Fonts::inter(600), 15.0, p.gd, Al::L);
            self.ui.text(&rect(b.x + 12.0, b.y + 29.0, b.w - 24.0, 19.0), &t, &Fonts::inter(400), 13.0, p.mu2, Al::L);
        }
        self.ui.over_end();
        if let Some(g) = go {
            self.ui.swallow();
            self.go(g);
            self.settle();
        }
    }
    fn m_tabs(&mut self, r: Rect, tall: bool) {
        let p = self.ui.p;
        self.ui.fill(&r, 0.0, p.pn);
        self.ui.fill(&if tall { rect(r.right() - 1.0, r.y, 1.0, r.h) } else { rect(r.x, r.y, r.w, 1.0) }, 0.0, p.ln);
        let cur = self.m().tab;
        for (i, (n, ic)) in [("Biblia", Icon::Book), ("Cântări", Icon::Music), ("Program", Icon::Layers), ("Ecran", Icon::Screen)].into_iter().enumerate() {
            let q = if tall { rect(r.x, r.y + 6.0 + i as f32 * 66.0, r.w, 64.0) } else { rect(r.x + r.w / 4.0 * i as f32, r.y, r.w / 4.0, r.h) };
            let (h, _, c) = self.ui.press(sub(id("mtab"), i), &q);
            let t = self.ui.ease(sub(id("mtabe"), i), (i == cur) as u8 as f32, 220.0);
            let col = mix(if h { p.tx } else { p.mu }, mix(p.ac, 0xffffffff, if p.light { 0.0 } else { 0.35 }), t);
            let (cx, cy) = (q.x + q.w / 2.0, q.y + if tall { 22.0 } else { 21.0 });
            self.ui.fill(&rect(cx - 28.0, cy - 14.0, 56.0, 28.0), 14.0, alpha(p.ac, 0.24 * t));
            self.ui.icon(ic, cx, cy, 20.0, col);
            self.ui.text(&rect(q.x, cy + 14.0, q.w, 18.0), n, &Fonts::inter(if i == cur { 600 } else { 500 }), 11.5, col, Al::C);
            if c {
                self.open_page(i);
            }
        }
    }
    /// Ce se vede în sală, mic, într-un dreptunghi dat.
    fn m_live(&mut self, r: Rect) -> bool {
        let p = self.ui.p;
        let (aw, ah) = self.aspect();
        let k = (r.w / aw).min(r.h / ah);
        let q = rect(r.x + (r.w - aw * k) / 2.0, r.y + (r.h - ah * k) / 2.0, aw * k, ah * k);
        let s = self.ui.scale;
        self.preview_size((q.w * s).round().max(16.0) as usize, (q.h * s).round().max(9.0) as usize);
        self.ui.fill(&q, 0.0, 0xff000000);
        let im = self.prev_im.clone();
        if im.w > 1 {
            self.ui.clipped(&q, |u| u.image(&im, q.x, q.y, 1.0));
        }
        let g = self.ui.ease(id("dot"), self.visible() as u8 as f32, 220.0);
        self.ui.line(&rect(q.x - 2.0, q.y - 2.0, q.w + 4.0, q.h + 4.0), 5.0, 2.0, mix(p.ln, 0xffe53935, g));
        self.ui.press(id("mprev"), &q).2
    }
    fn m_now(&self) -> (String, String) {
        if self.visible() {
            (self.st.str_or("label", ""), self.st.str_or("text", "").replace('\n', " / "))
        } else {
            let s = self.sel_item();
            ("Ascuns".into(), s.map(|s| format!("Urmează: {}", s.label)).unwrap_or_else(|| "Alege un verset sau o cântare".into()))
        }
    }
    fn m_buttons(&mut self, r: Rect) {
        let vis = self.visible();
        let side = (r.w * 0.27).min(150.0);
        let mid = rect(r.x + side + 8.0, r.y, r.w - 2.0 * side - 16.0, r.h);
        let small = side < 70.0;
        if self.ui.button(id("mprv"), rect(r.x, r.y, side, r.h), "", Some(Icon::Prev), Kind::Plain, 19.0) {
            self.act("prev");
        }
        if self.ui.button(id("mnxt"), rect(r.right() - side, r.y, side, r.h), "", Some(Icon::Next), Kind::Plain, 19.0) {
            self.act("next");
        }
        if vis {
            if self.ui.button(id("mhid"), mid, "Ascunde", Some(Icon::Stop).filter(|_| !small), Kind::Stop, 15.5) {
                self.act("hide");
            }
        } else {
            let can = self.sel_item().is_some();
            if self.ui.button_en(id("mshw"), mid, "Arată", Some(Icon::Play).filter(|_| !small), Kind::Go, 15.5, can) {
                self.act("show");
            }
        }
    }
    fn m_strip(&mut self, r: Rect) {
        let p = self.ui.p;
        self.ui.fill(&r, 0.0, p.pn);
        self.ui.fill(&rect(r.x, r.y, r.w, 1.0), 0.0, p.ln);
        if r.h < 100.0 {
            return self.m_buttons(rect(12.0, r.y + 10.0, r.w - 24.0, r.h - 16.0));
        }
        let (aw, ah) = self.aspect();
        let pw = (56.0 * aw / ah).min(r.w * 0.36);
        let tap = self.m_live(rect(14.0, r.y + 11.0, pw, 56.0));
        let x = 14.0 + pw + 14.0;
        let (a, b) = self.m_now();
        self.ui.text(&rect(x, r.y + 10.0, r.w - x - 12.0, 20.0), &a, &Fonts::inter(600), 15.0, if self.visible() { p.gd } else { p.mu }, Al::L);
        let st = Fonts::inter(400);
        let q = self.ui.para(&b, &st, 13.0, r.w - x - 12.0, 1.35);
        self.ui.clipped(&rect(x, r.y + 31.0, r.w - x - 8.0, 36.0), |u| u.draw_para(x, r.y + 31.0, r.w, &b, &q, &st, 13.0, p.mu2, Al::L));
        self.m_buttons(rect(12.0, r.y + 78.0, r.w - 24.0, 46.0));
        if tap {
            self.m().sheet = Some(Sheet::Link);
            self.ui.swallow();
        }
    }
    /// Pe tabletă sau cu telefonul culcat: monitorul stă mereu în dreapta.
    fn m_monitor(&mut self, r: Rect) {
        let p = self.ui.p;
        let (aw, ah) = self.aspect();
        let lh = (r.w * ah / aw).min(r.h - 104.0).max(40.0);
        let live = rect(r.x, r.y + 4.0, r.w, lh);
        if self.m_live(live) {
            self.m().sheet = Some(Sheet::Link);
            self.ui.swallow();
        }
        let y = live.bottom() + 10.0;
        let (a, b) = self.m_now();
        let low = r.bottom() - 52.0;
        self.ui.text(&rect(r.x, y, r.w, 20.0), &a, &Fonts::inter(600), 15.0, if self.visible() { p.gd } else { p.mu }, Al::L);
        let st = Fonts::inter(400);
        let q = self.ui.para(&b, &st, 14.0, r.w, 1.4);
        if low - y > 50.0 {
            self.ui.clipped(&rect(r.x, y + 24.0, r.w, low - y - 34.0), |u| u.draw_para(r.x, y + 24.0, r.w, &b, &q, &st, 14.0, p.mu2, Al::L));
        }
        self.m_buttons(rect(r.x, low, r.w, 52.0));
    }
    fn draw_mirror(&mut self, w: f32, h: f32) {
        let at = self.m().mirror.unwrap_or_else(Instant::now);
        let all = rect(0.0, 0.0, w, h);
        let s = self.ui.scale;
        self.ui.fill(&all, 0.0, 0xff000000);
        self.preview_size((w * s).round() as usize, (h * s).round() as usize);
        let im = self.prev_im.clone();
        if im.w > 1 {
            self.ui.image(&im, 0.0, 0.0, 1.0);
        }
        let (_, _, c) = self.ui.press(id("mirror"), &all);
        if self.ui.long {
            self.phone("vibreaza");
            return self.set_mirror(false);
        }
        if c {
            self.act(if self.ui.mouse.0 < w / 3.0 { "prev" } else { "next" });
        }
        let left = 3.5 - at.elapsed().as_secs_f32();
        if left > 0.0 {
            let k = (left / 0.5).min(1.0);
            let t = "Atinge în dreapta: înainte · în stânga: înapoi · ține apăsat: ieșire";
            let st = Fonts::inter(500);
            let tw = self.ui.text_w(t, &st, 14.0).min(w - 60.0);
            let q = rect((w - tw) / 2.0 - 16.0, h - 62.0, tw + 32.0, 38.0);
            self.ui.fill(&q, 19.0, alpha(0xff000000, 0.72 * k));
            self.ui.text(&rect(q.x + 16.0, q.y, tw + 1.0, q.h), t, &st, 14.0, alpha(0xffffffff, k), Al::C);
            self.ui.wake(30);
        }
    }

    // ---------------------------------------------------------------- bucăți comune
    /// Antetul unei pagini. 0 = înapoi, 1 = titlul, 2… = butoanele din dreapta.
    fn m_bar(&mut self, r: &mut Rect, title: &str, back: bool, b: &[Icon]) -> Option<usize> {
        let p = self.ui.p;
        let q = r.top(48.0);
        let mut out = None;
        let mut x = q.x + 14.0;
        if back {
            let k = rect(q.x + 4.0, q.y + 3.0, 44.0, 42.0);
            if self.ui.button(id("mback"), k, "", Some(Icon::Left), Kind::Ghost, 18.0) {
                out = Some(0);
            }
            self.ui.note(&k, "înapoi");
            x = q.x + 54.0;
        }
        let mut right = q.right() - 8.0;
        for (i, ic) in b.iter().enumerate().rev() {
            right -= 46.0;
            if self.ui.button(sub(id("mbar"), i), rect(right, q.y + 4.0, 42.0, 40.0), "", Some(*ic), Kind::Ghost, 16.5) {
                out = Some(i + 2);
            }
        }
        let t = rect(x, q.y, right - x - 6.0, q.h);
        if back && self.ui.press(id("mtitle"), &t).2 {
            out = Some(1);
        }
        self.ui.text(&t, title, &Fonts::inter(700), 18.0, p.tx, Al::L);
        out
    }
    /// Butoane egale, pe câte coloane încap. Întoarce pe cel apăsat și înălțimea ocupată.
    fn m_grid(&mut self, x: f32, y: f32, w: f32, key: Id, l: &[(String, bool)], min: f32, h: f32, size: f32) -> (Option<usize>, f32) {
        let n = ((w + 8.0) / (min + 8.0)).floor().max(1.0);
        let cw = (w - 8.0 * (n - 1.0)) / n;
        let mut out = None;
        for (i, (t, on)) in l.iter().enumerate() {
            let q = rect(x + (i % n as usize) as f32 * (cw + 8.0), y + (i / n as usize) as f32 * (h + 8.0), cw, h);
            if self.ui.button(sub(key, i), q, t, None, if *on { Kind::On } else { Kind::Plain }, size) {
                out = Some(i);
            }
        }
        (out, (l.len() as f32 / n).ceil() * (h + 8.0))
    }
    fn m_empty(&mut self, r: Rect, s: &str) {
        let st = Fonts::inter(400);
        let c = self.ui.p.mu;
        let q = self.ui.para(s, &st, 15.0, r.w - 56.0, 1.5);
        self.ui.draw_para(r.x + 28.0, r.y + ((r.h - q.h()) * 0.4).max(8.0), r.w - 56.0, s, &q, &st, 15.0, c, Al::C);
    }
    fn m_cap(&mut self, x: f32, y: f32, w: f32, s: &str) {
        let c = self.ui.p.gd;
        self.ui.text(&rect(x, y, w, 20.0), &s.to_uppercase(), &Fonts::inter(700), 11.5, c, Al::L);
    }

    // ---------------------------------------------------------------- Biblia
    fn page_bible(&mut self, mut r: Rect) {
        match self.m().lvl {
            0 => self.page_books(r),
            1 => {
                let i = self.m().book.min(self.books.len().max(1) - 1);
                let (name, code, chs) = match self.books.get(i) { Some(b) => (b.name.clone(), b.code.clone(), b.chs.clone()), None => return self.m().lvl = 0 };
                if self.m_bar(&mut r, &name, true, &[]).is_some() {
                    return self.back();
                }
                let l: Vec<(String, bool)> = chs.iter().map(|c| (c.to_string(), self.cur.book == code && self.cur.chapter == *c)).collect();
                let n = ((r.w - 24.0 + 8.0) / 64.0).floor().max(1.0);
                let total = (l.len() as f32 / n).ceil() * 60.0 + 16.0;
                let y = self.ui.scroll_begin(id("mchs"), r, total);
                let hit = self.m_grid(r.x + 12.0, y + 4.0, r.w - 24.0, id("mch"), &l, 56.0, 52.0, 16.0).0;
                self.ui.scroll_end();
                if let Some(c) = hit {
                    if self.load_chapter(&code, chs[c], 1, false, false, None) {
                        self.ui.scroll_top(id("list"));
                        self.settle();
                    }
                }
            }
            _ => {
                let from = self.m().from;
                let title = match (from, self.mode) {
                    (Some(_), _) => "Atinge ultimul verset".into(),
                    (_, Mode::Search) => format!("Rezultate ({})", self.items.len()),
                    _ => format!("{} {}", self.cur.name, self.cur.chapter),
                };
                let chap = self.mode == Mode::Chapter && from.is_none();
                match self.m_bar(&mut r, &title, true, if from.is_some() { &[Icon::Close] } else if chap { &[Icon::Left, Icon::Right] } else { &[] }) {
                    Some(2) if from.is_some() => self.m().from = None,
                    Some(0) | Some(1) => return self.back(),
                    Some(2) => self.chap(-1),
                    Some(3) => self.chap(1),
                    _ => {}
                }
                self.m_list(r);
            }
        }
    }
    fn page_books(&mut self, r: Rect) {
        if self.books.is_empty() {
            let q = rect(r.x + r.w / 2.0 - 110.0, r.y + r.h * 0.5, 220.0, 48.0);
            self.m_empty(rect(r.x, r.y, r.w, r.h * 0.6), "Nu este instalată nicio Biblie. Ai nevoie de un fișier Zefania XML.");
            if self.ui.button(id("mimp"), q, "Alege Biblia", Some(Icon::Book), Kind::On, 15.5) {
                self.import_bible();
            }
            return;
        }
        let recent: Vec<Shot> = self.hist.iter().take(6).cloned().collect();
        let (x, w) = (r.x + 12.0, r.w - 24.0);
        let n = ((w + 8.0) / 116.0).floor().max(1.0);
        let split = self.books.iter().position(|b| b.i >= 39).unwrap_or(self.books.len());
        let rows = |k: usize| (k as f32 / n).ceil() * 52.0;
        let total = (if recent.is_empty() { 0.0 } else { 30.0 + rows(recent.len()) }) + 60.0 + rows(split) + rows(self.books.len() - split) + 16.0;
        let mut y = self.ui.scroll_begin(id("mbooks"), r, total) + 8.0;
        let mut go = None;
        if !recent.is_empty() {
            self.m_cap(x, y, w, "Recente");
            let l: Vec<_> = recent.iter().map(|s| (if s.song { format!("♪ {}", s.label) } else { s.label.clone() }, false)).collect();
            let (h, dy) = self.m_grid(x, y + 26.0, w, id("mrec"), &l, 108.0, 44.0, 13.0);
            go = h;
            y += 30.0 + dy;
        }
        let mut pick = None;
        for (t, a, b) in [("Vechiul Testament", 0, split), ("Noul Testament", split, self.books.len())] {
            if a == b {
                continue;
            }
            self.m_cap(x, y, w, t);
            let l: Vec<_> = self.books[a..b].iter().map(|k| (k.name.clone(), k.code == self.cur.book && self.idx >= 0)).collect();
            let (h, dy) = self.m_grid(x, y + 26.0, w, sub(id("mbk"), a), &l, 108.0, 44.0, 13.5);
            pick = pick.or(h.map(|i| a + i));
            y += 30.0 + dy;
        }
        self.ui.scroll_end();
        if let Some(i) = pick {
            let one = self.books[i].chs.len() == 1; // Obadia, Filimon, Iuda…
            let (code, ch) = (self.books[i].code.clone(), self.books[i].chs.first().copied().unwrap_or(1));
            self.m().book = i;
            self.m().lvl = 1;
            self.ui.scroll_top(id("mchs"));
            if one && self.load_chapter(&code, ch, 1, false, false, None) {
                self.settle();
                self.m().book = i;
            }
        } else if let Some(s) = go.map(|i| recent[i].clone()) {
            match s.rf {
                Some(f) => { if self.load_chapter(&f.book, f.chapter, f.verse as i64, true, false, f.to) { self.settle() } }
                None => { if let Some(i) = self.find_song(&s.label) { let k = self.songs[i].id.clone(); self.open_song(&k, false); self.settle() } }
            }
        }
    }
    /// Versetele, rezultatele sau strofele: o atingere proiectează, una lungă deschide celelalte acțiuni.
    fn m_list(&mut self, v: Rect) {
        let p = self.ui.p;
        let n = self.items.len();
        if n == 0 {
            return self.m_empty(v, "Nimic de arătat aici.");
        }
        let fs = self.ui.fs * 1.2;
        let st = Fonts::inter(400);
        let find = self.mode == Mode::Search;
        let lab = if find { 0.0 } else { 38.0 };
        let (cx, cw) = (v.x + 10.0, v.w - 20.0);
        let tw = cw - lab - 14.0 - 50.0;
        let mut tops = Vec::with_capacity(n + 1);
        let mut y = 4.0;
        for i in 0..n {
            tops.push(y);
            let head = if find || !self.items[i].part.is_empty() { 20.0 } else { 0.0 };
            y += (self.ui.para(&self.items[i].text, &st, fs, tw, 1.4).h() + 24.0 + head).max(54.0) + 8.0;
        }
        tops.push(y);
        if let Some(mid) = self.list_to.take() {
            let (a, z) = self.range();
            if a >= 0 && (z as usize) < n {
                let i = if self.idx2 >= 0 && !mid { self.idx2 } else { self.idx } as usize;
                self.ui.scroll_to(id("list"), tops[i] - 40.0, tops[i + 1] + 40.0, v.h, mid);
            }
        }
        let y0 = self.ui.scroll_begin(id("list"), v, y);
        let (a, z) = self.range();
        let from = self.m().from;
        let (mut tap, mut long, mut add) = (None, None, None);
        for i in 0..n {
            let q = rect(cx, y0 + tops[i], cw, tops[i + 1] - tops[i] - 8.0);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("card"), i);
            let plus = rect(q.right() - 46.0, q.y, 46.0, q.h);
            let (ph, _, pc) = self.ui.press(sub(k, 2), &plus);
            let (h, _, c) = self.ui.press(k, &q);
            if self.ui.long_on(&q) {
                long = Some(i);
            }
            let on = self.is_on(i);
            let g = self.ui.ease(sub(k, 4), on as u8 as f32, 260.0);
            let t = self.ui.ease(sub(k, 3), (h && !ph) as u8 as f32, 120.0);
            if g > 0.0 {
                let (l1, l2) = if p.light { (mix(p.gd, 0xffffffff, 0.68), mix(p.gd, 0xffffffff, 0.45)) } else { (mix(p.gd, 0xffffffff, 0.25), mix(p.gd, 0xff000000, 0.12)) };
                self.ui.grad(&q, 14.0, 135.0, &[mix(p.card, l1, g), mix(p.card, l2, g)]);
                self.ui.line(&q, 14.0, 1.0, mix(p.cardb, l1, g));
            } else {
                self.ui.fill(&q, 14.0, mix(p.card, p.cardh, t));
                self.ui.line(&q, 14.0, 1.0, mix(p.cardb, p.elb, t));
            }
            if from == Some(i) || self.idx >= 0 && i as i32 >= a && i as i32 <= z {
                self.ui.line(&q, 14.0, 2.0, if on { mix(p.ac, 0xff000000, 0.2) } else { p.ac });
            }
            let (tx, lc) = if g > 0.5 { (0xff1b1205, 0xff4a2c00) } else { (p.tx, p.gd) };
            let it = &self.items[i];
            let (text, part) = (it.text.clone(), if find { it.label() } else { it.part.clone() });
            let num = if self.mode == Mode::Text { (i + 1).to_string() } else { it.v.to_string() };
            let mut ty = q.y + 12.0;
            if !part.is_empty() {
                self.ui.text(&rect(q.x + 14.0 + lab, ty - 1.0, tw, 18.0), &part, &Fonts::inter(700), 13.0, lc, Al::L);
                ty += 20.0;
            }
            if !find {
                self.ui.text(&rect(q.x + 6.0, ty, lab, fs * 1.4), &num, &Fonts::inter(700), 15.0, lc, Al::C);
            }
            let pr = self.ui.para(&text, &st, fs, tw, 1.4);
            if part.is_empty() && pr.h() < q.h - 24.0 {
                ty = q.y + (q.h - pr.h()) / 2.0;
            }
            self.ui.draw_para(q.x + 14.0 + lab, ty, tw, &text, &pr, &st, fs, tx, Al::L);
            self.ui.icon(Icon::Plus, plus.x + 22.0, q.y + q.h / 2.0, 16.0, if ph { p.gd } else { alpha(if g > 0.5 { tx } else { p.mu }, 0.8) });
            if pc { add = Some(i) } else if c { tap = Some(i) }
        }
        self.ui.scroll_end();
        if let Some(i) = add {
            self.phone("vibreaza");
            self.card(i, 2);
        } else if let Some(i) = tap {
            if let Some(f) = from {
                self.m().from = None;
                (self.idx, self.idx2) = (f as i32, if f == i { -1 } else { i as i32 });
                return self.show_sel();
            }
            self.card(i, 1);
            self.settle();
        } else if let Some(i) = long {
            self.phone("vibreaza");
            self.m().sheet = Some(Sheet::Verse(i));
        }
    }

    // ---------------------------------------------------------------- cântările
    fn page_songs(&mut self, mut r: Rect) {
        if self.m().song && self.mode == Mode::Text {
            let t = self.cur.title.clone();
            match self.m_bar(&mut r, &t, true, &[Icon::Plus, Icon::Pencil]) {
                Some(0) | Some(1) => return self.back(),
                Some(2) => self.add_song(&self.song_sel.clone()),
                Some(_) => self.edit_song(&self.song_sel.clone()),
                None => {}
            }
            return self.m_list(r);
        }
        let p = self.ui.p;
        let q = r.top(56.0);
        let n = self.songs.len();
        let hint = if n > 1 { format!("Caută în {} cântări…", thousands(n)) } else { "Caută în cântări…".into() };
        if self.ui.input_in(id("tf"), rect(q.x + 12.0, q.y + 6.0, q.w - 24.0 - 100.0, 42.0), &mut self.tf, &hint, 15.0, 12.0, 0.0) {
            self.filter_songs();
            self.ui.scroll_top(id("songs"));
        }
        if self.ui.enter == id("tf") {
            self.ui.hit("Enter");
            self.ui.focus = 0;
        }
        for (i, ic) in [Icon::Folder, Icon::Plus].into_iter().enumerate() {
            let b = rect(q.right() - 104.0 + i as f32 * 48.0, q.y + 6.0, 44.0, 42.0);
            self.ui.note(&b, ["importă", "cântare nouă"][i]);
            if self.ui.button(sub(id("msb"), i), b, "", Some(ic), if i == 0 { Kind::Plain } else { Kind::On }, 17.0) {
                if i == 0 { self.import_dialog() } else { self.edit_song("") }
            }
        }
        if !self.song_dirs.is_empty() {
            let q = r.top(46.0);
            let mut items = vec![format!("Toate folderele ({})", thousands(n))];
            items.extend(self.song_dirs.iter().map(|d| format!("{} ({})", d.0, thousands(d.1))));
            let cur = self.song_dirs.iter().position(|d| d.0 == self.song_dir).map(|i| i + 1).unwrap_or(0);
            if let Some(i) = self.ui.select(id("tdir"), rect(q.x + 12.0, q.y, q.w - 24.0, 38.0), &items, cur) {
                self.song_dir = if i == 0 { String::new() } else { self.song_dirs[i - 1].0.clone() };
                self.filter_songs();
                self.ui.scroll_top(id("songs"));
            }
        }
        if self.song_view.is_empty() {
            if n > 0 {
                return self.m_empty(r, "Nimic găsit.");
            }
            self.m_empty(rect(r.x, r.y, r.w, r.h * 0.55), "Încă nu ai cântări pe telefon. Pune folderul lor pe telefon și importă-l dintr-o dată: .txt, .pptx, .ppt.");
            let w = (r.w - 64.0).min(320.0);
            if self.ui.button(id("msimp"), rect(r.x + (r.w - w) / 2.0, r.y + r.h * 0.5, w, 50.0), "Importă cântările", Some(Icon::Folder), Kind::On, 15.5) {
                self.import_dialog();
            }
            return;
        }
        let rh = 56.0;
        let total = self.song_view.len();
        let y = self.ui.scroll_begin(id("songs"), r, total as f32 * rh + 8.0);
        let first = ((r.y - y) / rh).max(0.0) as usize;
        let (mut go, mut add, mut long) = (None, None, None);
        for i in first..total.min(first + (r.h / rh) as usize + 2) {
            let q = rect(r.x + 10.0, y + i as f32 * rh, r.w - 20.0, rh - 4.0);
            let (sid, title, dir) = { let s = &self.songs[self.song_view[i]]; (s.id.clone(), s.title.clone(), s.dir.clone()) };
            let k = sub(id("song"), i);
            let plus = rect(q.right() - 46.0, q.y, 46.0, q.h);
            let a = self.ui.press(sub(k, 2), &plus);
            let (h, _, c) = self.ui.press(k, &q);
            if self.ui.long_on(&q) {
                long = Some(sid.clone());
            }
            let on = sid == self.song_sel;
            let t = self.ui.ease(sub(k, 1), (h && !a.0) as u8 as f32, 110.0);
            self.ui.fill(&q, 12.0, mix(p.card, p.cardh, t));
            self.ui.line(&q, 12.0, if on { 2.0 } else { 1.0 }, if on { p.ac } else { p.cardb });
            let two = !dir.is_empty() && self.song_dir.is_empty();
            self.ui.text(&rect(q.x + 14.0, q.y + if two { 6.0 } else { 0.0 }, q.w - 66.0, if two { 22.0 } else { q.h }), &title, &Fonts::inter(if on { 600 } else { 500 }), 15.0, p.tx, Al::L);
            if two {
                self.ui.text(&rect(q.x + 14.0, q.y + 28.0, q.w - 66.0, 17.0), &dir, &Fonts::inter(400), 12.0, p.mu, Al::L);
            }
            self.ui.icon(Icon::Plus, plus.x + 22.0, q.y + q.h / 2.0, 16.0, if a.0 { p.gd } else { p.mu });
            if a.2 { add = Some(sid) } else if c { go = Some(sid) }
        }
        self.ui.scroll_end();
        if let Some(s) = add {
            self.phone("vibreaza");
            self.add_song(&s);
        } else if let Some(s) = go {
            self.open_song(&s, false);
            self.settle();
        } else if let Some(s) = long {
            self.phone("vibreaza");
            self.m().sheet = Some(Sheet::Song(s));
        }
    }
    fn add_song(&mut self, sid: &str) {
        if let Some(s) = self.songs.iter().find(|s| s.id == sid).cloned() {
            if let Some(f) = super::songs::slides(&s.body).into_iter().next() {
                self.add_prog(Shot { label: s.title, text: f.text, song: true, tid: s.id, rf: None });
            }
        }
    }

    // ---------------------------------------------------------------- programul
    fn page_prog(&mut self, mut r: Rect) {
        let p = self.ui.p;
        match self.m_bar(&mut r, "Program", false, &[Icon::Folder, Icon::Data, Icon::Trash]) {
            Some(2) => self.open_named(),
            Some(3) => self.save_named(),
            Some(4) if !self.prog.is_empty() => self.dlg("Golește programul", "Scot toate elementele? Programele salvate rămân.", vec![btn("Anulează", Kind::Plain), btn("Golește", Kind::Stop)], |p, r| if r == Some(1) { p.prog.clear(); p.prog_i = -1; p.save_prog() }),
            _ => {}
        }
        if self.prog.is_empty() {
            return self.m_empty(r, "Programul e gol. Apasă + lângă un verset sau o cântare ca să o pui aici, în ordinea slujbei.");
        }
        let foot = r.low(58.0);
        let auto = self.ap.on;
        let w = (foot.w - 24.0 - 16.0) / 3.0;
        for (i, (l, ic, a)) in [("Înapoi", Icon::Up, "progPrev"), (if auto { "Oprește" } else { "Singur" }, Icon::Timer, "autoplay"), ("Înainte", Icon::Down, "progNext")].into_iter().enumerate() {
            if self.ui.button(sub(id("mpg"), i), rect(foot.x + 12.0 + i as f32 * (w + 8.0), foot.y + 6.0, w, 44.0), l, Some(ic), if i == 1 && auto { Kind::On } else { Kind::Plain }, 14.0) {
                self.act(a);
            }
        }
        let n = self.prog.len();
        let rh = 60.0;
        let y = self.ui.scroll_begin(id("prog"), r, n as f32 * rh + 4.0);
        let (mut go, mut more) = (None, None);
        for i in 0..n {
            let q = rect(r.x + 10.0, y + i as f32 * rh, r.w - 20.0, rh - 6.0);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("pr"), i);
            let dots = rect(q.right() - 46.0, q.y, 46.0, q.h);
            let m = self.ui.press(sub(k, 2), &dots);
            let (h, _, c) = self.ui.press(k, &q);
            let on = i as i32 == self.prog_i;
            let t = self.ui.ease(sub(k, 1), (h && !m.0) as u8 as f32, 110.0);
            self.ui.fill(&q, 12.0, if on { p.ac } else { mix(p.card, p.cardh, t) });
            self.ui.line(&q, 12.0, 1.0, if on { p.ac } else { p.cardb });
            let s = &self.prog[i];
            let (l, b) = (format!("{}{}", if s.song || !s.tid.is_empty() { "♪ " } else { "" }, s.label), s.text.replace('\n', " / "));
            self.ui.text(&rect(q.x + 14.0, q.y + 7.0, q.w - 66.0, 21.0), &l, &Fonts::inter(600), 15.0, if on { 0xffffffff } else { p.tx }, Al::L);
            self.ui.text(&rect(q.x + 14.0, q.y + 29.0, q.w - 66.0, 18.0), &b, &Fonts::inter(400), 12.5, if on { 0xffdde8ff } else { p.mu }, Al::L);
            for d in 0..3 {
                self.ui.fill(&rect(dots.x + 21.0, q.y + q.h / 2.0 - 9.5 + d as f32 * 8.0, 3.6, 3.6), 1.8, if on { 0xffffffff } else { p.mu });
            }
            if m.2 || self.ui.long_on(&q) { more = Some(i) } else if c { go = Some(i) }
        }
        self.ui.scroll_end();
        if let Some(i) = more {
            self.m().sheet = Some(Sheet::Prog(i));
            self.ui.swallow();
        } else if let Some(i) = go {
            let t = self.m().tab;
            self.run_prog(i);
            self.settle();
            self.m().tab = t; // rămâne în program, ca să mergi mai departe
        }
    }

    // ---------------------------------------------------------------- ecranul și setările
    fn page_set(&mut self, mut r: Rect) {
        if let Some(i) = self.m().set {
            let name = TABS[i].0;
            if matches!(self.m_bar(&mut r, name, true, &[]), Some(0..=1)) {
                self.m().set = None;
                return self.ui.wake(0);
            }
            let mut d = std::mem::take(&mut self.m().draw);
            self.pane_page(name, r, &mut d);
            self.m().draw = d;
            return;
        }
        let p = self.ui.p;
        let (x, w) = (r.x + 12.0, r.w - 24.0);
        let nt = ((w + 8.0) / 112.0).floor().max(2.0);
        let tw = (w - 8.0 * (nt - 1.0)) / nt;
        let tiles = (PRE.len() as f32 / nt).ceil() * 66.0;
        let list: Vec<usize> = (0..TABS.len()).filter(|i| !SKIP.contains(&TABS[*i].0)).collect();
        let total = 8.0 + 78.0 + 32.0 + 54.0 + 32.0 + tiles + 34.0 + 54.0 + 12.0 + 32.0 + list.len() as f32 * 54.0 + 12.0;
        let mut y = self.ui.scroll_begin(id("mset"), r, total) + 8.0;
        // legătura
        let q = rect(x, y, w, 70.0);
        let (h, _, c) = self.ui.press(id("mlk"), &q);
        let (a, b, on) = self.m_link_text();
        self.ui.fill(&q, 14.0, if on { 0xff14532d } else if h { p.cardh } else { p.card });
        self.ui.line(&q, 14.0, 1.0, if on { 0xff2c9a58 } else { p.cardb });
        self.ui.icon(Icon::Screen, q.x + 28.0, q.y + 35.0, 24.0, if on { 0xffffffff } else { p.gd });
        self.ui.text(&rect(q.x + 56.0, q.y + 14.0, q.w - 90.0, 22.0), &a, &Fonts::inter(600), 15.5, if on { 0xffffffff } else { p.tx }, Al::L);
        self.ui.text(&rect(q.x + 56.0, q.y + 37.0, q.w - 90.0, 19.0), &b, &Fonts::inter(400), 13.0, if on { 0xffcdeedb } else { p.mu }, Al::L);
        self.ui.icon(Icon::Right, q.right() - 18.0, q.y + 35.0, 15.0, p.mu);
        if c {
            self.m().sheet = Some(Sheet::Link);
            self.ui.swallow();
        }
        y += 78.0;
        self.m_cap(x, y + 4.0, w, "Când nu e nimic afișat");
        y += 32.0;
        let idle = self.sts.str_or("idleMode", "clock");
        for (i, (l, ic, m)) in [("Ceas", Icon::Clock, "clock"), ("Ecran negru", Icon::Moon, "black")].into_iter().enumerate() {
            if self.ui.button(sub(id("midle"), i), rect(x + i as f32 * (w / 2.0 + 4.0), y, w / 2.0 - 4.0, 44.0), l, Some(ic), if idle == m { Kind::On } else { Kind::Plain }, 14.5) {
                self.set(vec![("idleMode", Json::from(m))]);
            }
        }
        y += 54.0;
        self.m_cap(x, y + 4.0, w, "Fundal");
        y += 32.0;
        for i in 0..PRE.len() {
            if self.tile(sub(id("tile"), i), rect(x + (i % nt as usize) as f32 * (tw + 8.0), y + (i / nt as usize) as f32 * 66.0, tw, 58.0), i) {
                self.use_preset(i);
            }
        }
        y += tiles;
        if self.ui.button(id("mfoto"), rect(x, y, w / 2.0 - 4.0, 44.0), "Poza mea…", Some(Icon::Image), Kind::Plain, 14.0) {
            self.pick("Alege o imagine", super::dialogs::MEDIA, false, false, |p, v| p.upload(v[0].clone(), |p, n| p.set_background(&n)));
        }
        if self.ui.button(id("medit"), rect(x + w / 2.0 + 4.0, y, w / 2.0 - 4.0, 44.0), "Mută pe ecran", Some(Icon::Move), Kind::Plain, 14.0) {
            self.open_editor(0);
        }
        y += 54.0 + 12.0;
        self.m_cap(x, y + 4.0, w, "Toate setările");
        y += 32.0 + 2.0;
        let mut open = None;
        for i in list {
            let q = rect(x, y, w, 48.0);
            y += 54.0;
            if !self.ui.visible(&q) {
                continue;
            }
            let (h, _, c) = self.ui.press(sub(id("mtabs"), i), &q);
            self.ui.fill(&q, 12.0, if h { p.cardh } else { p.card });
            self.ui.line(&q, 12.0, 1.0, p.cardb);
            self.ui.icon(TABS[i].1, q.x + 24.0, q.y + 24.0, 18.0, p.mu);
            self.ui.text(&rect(q.x + 48.0, q.y, q.w - 80.0, q.h), TABS[i].0, &Fonts::inter(500), 15.0, p.tx, Al::L);
            self.ui.icon(Icon::Right, q.right() - 18.0, q.y + 24.0, 14.0, p.mu);
            if c {
                open = Some(i);
            }
        }
        self.ui.scroll_end();
        if open.is_some() {
            self.m().set = open;
            self.m().draw = Drawer::default();
            self.bible_msg.0.clear();
            self.ui.scroll_top(id("mpane"));
            self.ui.swallow();
        }
    }
    fn m_link_text(&mut self) -> (String, String, bool) {
        let n = if crate::ecran::on() { crate::ecran::watching(&self.eng.0.clone()) } else { 0 };
        match (self.external(), self.show.is_some()) {
            (Some((w, h)), true) => ("Proiectorul e legat".into(), format!("Primește {} × {}; telefonul rămâne telecomandă", w, h), true),
            (Some(_), false) => ("Proiector găsit".into(), "Atinge ca să pornești proiecția".into(), false),
            _ if n > 0 => ("Se vede în rețea".into(), format!("{} {} acum", n, if n == 1 { "ecran privește" } else { "ecrane privesc" }), true),
            _ => ("Leagă proiectorul".into(), "Prin cablu, fără fir sau în browser".into(), false),
        }
    }

    // ---------------------------------------------------------------- foile de jos
    fn m_sheet(&mut self) {
        let s = match self.m().sheet.take() {
            Some(s) => s,
            None => return,
        };
        let k = self.ui.appear(id("msheet"), 240.0);
        let all = rect(0.0, 0.0, self.ui.w, self.ui.h);
        self.ui.over_begin(all);
        self.ui.fill(&all, 0.0, alpha(0xff000000, 0.55 * k));
        let keep = match s {
            Sheet::Link => self.sheet_link(k),
            Sheet::Verse(i) => {
                let label = self.items.get(i).map(|x| self.shot(x).label).unwrap_or_default();
                let chap = self.mode == Mode::Chapter;
                let mut l = vec![(Icon::Play, "Proiectează"), (Icon::Plus, "Adaugă în program"), (Icon::File, "Copiază textul")];
                if chap {
                    l.insert(1, (Icon::Down, "De aici până la…"));
                }
                match self.sheet_list(&label, &l, k) {
                    Some(Some(a)) => {
                        match a { 0 => { self.card(i, 1); self.settle() } 1 if chap => self.m().from = Some(i), n if n == l.len() - 1 => { let s = self.shot(&self.items[i].clone()); self.ui.copy = Some(format!("{}\n{}", s.text, s.label)); self.say("Copiat") } _ => self.card(i, 2) }
                        false
                    }
                    Some(None) => false,
                    None => { self.m().sheet = Some(Sheet::Verse(i)); true }
                }
            }
            Sheet::Song(id_) => {
                let t = self.songs.iter().find(|s| s.id == id_).map(|s| s.title.clone()).unwrap_or_default();
                match self.sheet_list(&t, &[(Icon::Play, "Proiectează prima strofă"), (Icon::Plus, "Adaugă în program"), (Icon::Pencil, "Editează sau șterge")], k) {
                    Some(Some(a)) => {
                        match a { 0 => { self.open_song(&id_, true); self.settle() } 1 => self.add_song(&id_), _ => self.edit_song(&id_) }
                        false
                    }
                    Some(None) => false,
                    None => { self.m().sheet = Some(Sheet::Song(id_)); true }
                }
            }
            Sheet::Prog(i) => {
                let t = self.prog.get(i).map(|s| s.label.clone()).unwrap_or_default();
                match self.sheet_list(&t, &[(Icon::Up, "Mută mai sus"), (Icon::Down, "Mută mai jos"), (Icon::Trash, "Scoate din program")], k) {
                    Some(Some(a)) => {
                        let n = self.prog.len();
                        let mut next = None;
                        match a {
                            0 if i > 0 => { self.prog.swap(i, i - 1); next = Some(i - 1) }
                            1 if i + 1 < n => { self.prog.swap(i, i + 1); next = Some(i + 1) }
                            2 if i < n => { self.prog.remove(i); }
                            _ => {}
                        }
                        self.prog_i = -1;
                        self.save_prog();
                        // la mutare foaia rămâne deschisă: de obicei muți de mai multe ori
                        self.m().sheet = next.map(Sheet::Prog);
                        next.is_some()
                    }
                    Some(None) => false,
                    None => { self.m().sheet = Some(Sheet::Prog(i)); true }
                }
            }
        };
        self.ui.over_end();
        if !keep {
            self.ui.swallow();
        }
    }
    /// Cadrul foii: întoarce interiorul și dacă s-a atins în afara ei.
    fn m_frame(&mut self, h: f32, k: f32) -> (Rect, bool) {
        let p = self.ui.p;
        let w = self.ui.w.min(560.0);
        let h = h.min(self.ui.h - 24.0);
        let r = rect((self.ui.w - w) / 2.0, self.ui.h - h * k, w, h + 24.0);
        self.ui.fill(&r, 22.0, p.pn);
        self.ui.line(&r, 22.0, 1.0, p.ln);
        self.ui.fill(&rect(r.x + r.w / 2.0 - 20.0, r.y + 8.0, 40.0, 4.0), 2.0, p.elb);
        let out = self.ui.pressed && !r.has(self.ui.mouse.0, self.ui.mouse.1);
        (rect(r.x + 16.0, r.y + 20.0, r.w - 32.0, h - 20.0), out || self.ui.hit("Escape"))
    }
    /// Listă de acțiuni. `None`: încă deschisă; `Some(None)`: închisă fără alegere.
    fn sheet_list(&mut self, title: &str, l: &[(Icon, &str)], k: f32) -> Option<Option<usize>> {
        let p = self.ui.p;
        let (mut r, out) = self.m_frame(20.0 + 36.0 + l.len() as f32 * 54.0 + 14.0, k);
        self.ui.text(&r.top(34.0), title, &Fonts::inter(700), 17.0, p.tx, Al::L);
        let mut hit = None;
        for (i, (ic, t)) in l.iter().enumerate() {
            let q = r.top(54.0);
            let (h, _, c) = self.ui.press(sub(id("mact"), i), &q);
            if h {
                self.ui.fill(&rect(q.x - 8.0, q.y + 2.0, q.w + 16.0, q.h - 4.0), 12.0, p.el);
            }
            self.ui.icon(*ic, q.x + 14.0, q.y + 27.0, 19.0, p.gd);
            self.ui.text(&rect(q.x + 42.0, q.y, q.w - 50.0, q.h), t, &Fonts::inter(500), 16.0, p.tx, Al::L);
            if c {
                hit = Some(i);
            }
        }
        if hit.is_some() { Some(hit) } else if out { Some(None) } else { None }
    }
    /// Toate felurile de a ajunge pe proiector.
    fn sheet_link(&mut self, k: f32) -> bool {
        let p = self.ui.p;
        let (mut r, out) = self.m_frame(self.ui.h * 0.9, k);
        let t = r.top(40.0);
        self.ui.text(&t, "Leagă proiectorul", &Fonts::inter(700), 19.0, p.tx, Al::L);
        let x = rect(t.right() - 40.0, t.y - 2.0, 44.0, 40.0);
        let mut close = out | self.ui.button(id("mlx"), x, "", Some(Icon::Close), Kind::Ghost, 15.0);
        let (ext, live, net) = (self.external(), self.show.is_some(), crate::ecran::on());
        let urls = crate::ecran::urls();
        let seen = if net { crate::ecran::watching(&self.eng.0.clone()) } else { 0 };
        let addr = if !net { String::new() } else if urls.is_empty() { "Telefonul nu este în nicio rețea Wi-Fi. Conectează-l sau pornește-i hotspotul.".into() } else { format!("Scrie în browser:  {}\n{}", urls.iter().take(2).cloned().collect::<Vec<_>>().join("   sau   "), match seen { 0 => "Încă nu privește nimeni.".into(), 1 => "Un ecran privește acum.".into(), n => format!("{} ecrane privesc acum.", n) }) };
        let cable = match (ext, live) {
            (Some((w, h)), true) => format!("Legat, {} × {}. Pe proiector se vede doar versetul; telefonul rămâne telecomandă.", w, h),
            (Some((w, h)), false) => format!("Am găsit un ecran de {} × {}.", w, h),
            _ => "Adaptor USB-C – HDMI, apoi cablul proiectorului. Proiecția pornește singură. Merge la telefoanele care scot imagine prin USB-C (DisplayPort); multe modele ieftine nu pot.".into(),
        };
        let cards: [(Icon, &str, String, &str, Kind); 4] = [
            (Icon::Bolt, "Prin cablu", cable, if ext.is_none() { "" } else if live { "Oprește proiecția" } else { "Pornește proiecția" }, if live { Kind::Stop } else { Kind::Go }),
            (Icon::Screen, "Fără fir", "Proiector, televizor sau stick cu Miracast (Smart View, Screen Mirroring, Wireless Display). Alegi ecranul din setările telefonului, iar proiecția pornește singură.".into(), "Caută ecrane", Kind::On),
            (Icon::Globe, "În browser", if net { addr } else { "Laptopul legat la proiector sau televizorul deschide o adresă și arată proiecția. Trebuie să fie în același Wi-Fi sau pe hotspotul telefonului; internet nu trebuie.".into() }, if net { "Oprește" } else { "Pornește" }, if net { Kind::Stop } else { Kind::On }),
            (Icon::Layers, "Oglindă", "Dacă televizorul doar copiază ecranul telefonului (Chromecast, unele stickuri), versetul se arată pe tot telefonul. Înainte și înapoi: atingi ecranul sau butoanele de volum.".into(), "Pe tot ecranul", Kind::Plain),
        ];
        let st = Fonts::inter(400);
        let hs: Vec<f32> = cards.iter().map(|c| 46.0 + self.ui.para(&c.2, &st, 13.5, r.w - 28.0, 1.45).h() + if c.3.is_empty() { 14.0 } else { 66.0 }).collect();
        let total = hs.iter().sum::<f32>() + 10.0 * 4.0 + 16.0;
        let mut y = self.ui.scroll_begin(id("mlinks"), r, total);
        let mut hit = None;
        for (i, (ic, t, b, l, kind)) in cards.iter().enumerate() {
            let q = rect(r.x, y, r.w, hs[i]);
            y += hs[i] + 10.0;
            let on = i == 0 && live || i == 2 && seen > 0;
            self.ui.fill(&q, 14.0, p.card);
            self.ui.line(&q, 14.0, if on { 2.0 } else { 1.0 }, if on { 0xff2c9a58 } else { p.cardb });
            self.ui.icon(*ic, q.x + 24.0, q.y + 25.0, 18.0, if on { 0xff2ecc71 } else { p.gd });
            self.ui.text(&rect(q.x + 44.0, q.y + 13.0, q.w - 60.0, 24.0), t, &Fonts::inter(600), 16.0, p.tx, Al::L);
            let pr = self.ui.para(b, &st, 13.5, q.w - 28.0, 1.45);
            self.ui.draw_para(q.x + 14.0, q.y + 42.0, q.w - 28.0, b, &pr, &st, 13.5, if i == 2 && net { p.tx } else { p.mu2 }, Al::L);
            if !l.is_empty() && self.ui.button(sub(id("mlk"), i), rect(q.x + 14.0, q.bottom() - 56.0, q.w - 28.0, 44.0), l, None, *kind, 15.0) {
                hit = Some(i);
            }
        }
        self.ui.scroll_end();
        if net {
            self.ui.wake(700); // numărul celor care privesc
        }
        match hit {
            Some(0) => self.open_show(false),
            Some(1) => self.phone("fara-fir"),
            Some(2) => if net { crate::ecran::stop(&self.eng.0.clone()) } else if let Err(e) = crate::ecran::start(&self.eng.0.clone()) { self.fail(e) },
            Some(_) => { self.set_mirror(true); close = true }
            None => {}
        }
        if !close {
            self.m().sheet = Some(Sheet::Link);
        }
        !close
    }

    // ---------------------------------------------------------------- mesaje
    /// Ultimul mesaj, câteva secunde, deasupra butoanelor.
    fn m_toast(&mut self, body: &Rect) {
        let (m, bad, at) = self.status.clone();
        let left = if bad { 5.0 } else { 2.6 } - at.elapsed().as_secs_f32();
        if m.is_empty() || left <= 0.0 {
            return;
        }
        let k = (left / 0.3).min(1.0) * (at.elapsed().as_secs_f32() / 0.15).min(1.0);
        let st = Fonts::inter(500);
        let mw = body.w.min(520.0) - 24.0 - 28.0;
        let q = self.ui.para(&m, &st, 13.5, mw, 1.4);
        let tw = q.lines.iter().map(|l| l.2).fold(0.0, f32::max);
        let r = rect(body.x + (body.w - tw) / 2.0 - 14.0, body.bottom() - q.h() - 26.0, tw + 28.0, q.h() + 16.0);
        self.ui.drop_shadow(&r, 14.0, 18.0, alpha(0xff000000, 0.45 * k));
        self.ui.fill(&r, 14.0, alpha(if bad { 0xff5a1a24 } else { 0xff24324f }, k));
        self.ui.draw_para(r.x + 14.0, r.y + 8.0, tw + 1.0, &m, &q, &st, 13.5, alpha(0xffffffff, k), Al::C);
        self.ui.wake(if k < 1.0 { 0 } else { ((left - 0.3) * 1000.0).max(1.0) as u64 });
    }
    fn m_welcome(&mut self) {
        let (err, busy) = match &self.welcome {
            Some(w) => (w.err.clone(), w.busy),
            None => return,
        };
        let k = self.ui.appear(id("welcome"), 450.0);
        let all = rect(0.0, 0.0, self.ui.w, self.ui.h);
        let p = self.ui.p;
        self.ui.over_begin(all);
        self.ui.fill(&all, 0.0, p.bg);
        self.ui.glow(all.w / 2.0, 60.0, 520.0, 420.0, p.glow);
        let w = (all.w - 48.0).min(420.0);
        let x = (all.w - w) / 2.0;
        let (reg, st) = (Fonts::inter(400), Fonts::inter(500));
        let msg = if err.is_empty() { "Pentru versete ai nevoie de o Biblie în format Zefania XML: descarc-o pe telefon, apoi alege fișierul. Rămâne doar pe acest telefon.".to_string() } else { err.clone() };
        let q = self.ui.para(&msg, &reg, 14.5, w, 1.5);
        let lh = if all.h < 560.0 { 0.0 } else { 116.0 };
        let mut y = ((all.h - lh - 60.0 - q.h() - 150.0) / 2.0).max(12.0) + (1.0 - k) * 16.0;
        if lh > 0.0 {
            let l = self.logo_at(96.0);
            self.ui.image(&l, (all.w - l.w as f32 / self.ui.scale) / 2.0, y, k);
            y += lh;
        }
        self.ui.text(&rect(x, y, w, 34.0), "Bine ai venit", &Fonts::inter(700), 25.0, p.tx, Al::C);
        y += 46.0;
        self.ui.draw_para(x, y, w, &msg, &q, &reg, 14.5, if err.is_empty() { p.mu2 } else { 0xffff9aa6 }, Al::C);
        y += q.h() + 24.0;
        if busy {
            self.ui.text(&rect(x, y, w, 50.0), "Se verifică și se importă Biblia…", &st, 15.0, p.mu, Al::C);
        } else {
            if self.ui.button(id("wimp"), rect(x, y, w, 50.0), "Alege Biblia", Some(Icon::Book), Kind::On, 16.0) {
                self.import_bible();
            }
            if self.ui.button(id("wskip"), rect(x, y + 60.0, w, 46.0), "Doar cântări, deocamdată", None, Kind::Ghost, 14.5) {
                self.welcome = None;
                self.m().tab = 1;
                self.ui.swallow();
            }
        }
        self.ui.over_end();
    }
}
