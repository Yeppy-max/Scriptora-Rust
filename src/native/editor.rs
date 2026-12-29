//! Editorul vizual al proiecției (mută și mărește direct pe imagine) și aranjarea panourilor cu mouse-ul.
use super::font::Fonts;
use super::gfx::*;
use super::icons::Icon;
use super::live::{Demo, Live};
use super::panel::*;
use super::plat::Cursor;
use super::prefs::PANELS;
use super::settings::{Ctl::*, Field, ALIGN, CORN, DIAL, LABP, POS, VALIGN, WEIGHT};
use super::ui::*;
use crate::json::Json;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub enum Drag {
    Col { c: usize, dir: f32, x: f32, w: f32 },
    Prog(usize),
    Panel(String),
    Height { id: String, y: f32, h: f32 },
}
pub struct Editor {
    pub mode: usize,
    pub live: Live,
    fr: Frame,
    im: Arc<Image>,
    next: Option<Instant>,
    drag: Option<(usize, (f32, f32), [f32; 4], [f32; 4])>, // colțul (4 = mutare), punctul de pornire, dreptunghiul, valorile de la început
}
const fn s(k: &'static str, l: &'static str, c: super::settings::Ctl) -> Field {
    Field { ui: false, k, l, c }
}
static VERSE: &[Field] = &[
    s("maxFont", "Mărime maximă", Range(4.0, 20.0, 0.5)), s("fontWeight", "Grosime", Num(WEIGHT)), s("align", "Aliniere", Sel(ALIGN)), s("valign", "Pe verticală", Sel(VALIGN)), s("margin", "Margini", Range(0.0, 20.0, 1.0)), s("labelPos", "Referința", Sel(LABP)), s("labelSize", "Mărime referință", Range(2.0, 12.0, 0.5)), s("textColor", "Culoare", Color), s("boxOn", "Casetă", Check),
    s("boxOp", "Opacitate casetă", Range(0.0, 1.0, 0.05)),
];
static CLOCK: &[Field] = &[
    s("clockStyle", "Stil", Sel(DIAL)), s("clockSize", "Mărime", Range(8.0, 40.0, 1.0)), s("clockColor", "Culoare", Color), s("clockPos", "Colț de pornire", Sel(POS)), s("showDate", "Data", Check), s("title", "Mesaj", Text), s("titleSize", "Mărime mesaj", Range(2.0, 14.0, 1.0)), s("daily", "Versetul zilei", Check),
];
static LOGO: &[Field] = &[s("logoOn", "Vizibil", Check), s("logoFile", "Fișier", Media(false)), s("logoFile", "Încarcă", Upload(false)), s("logoSize", "Mărime", Range(4.0, 60.0, 1.0)), s("logoPos", "Poziție", Sel(CORN))];

/// Se prinde de margini, de centru și de treimi. Întoarce poziția și linia de ghidaj.
fn snap(v: f32, size: f32, off: bool) -> (f32, Option<f32>) {
    if !off {
        for t in [0.0, 100.0 / 3.0, 50.0, 200.0 / 3.0, 100.0] {
            for p in [0.0, size / 2.0, size] {
                if (v + p - t).abs() < 1.1 {
                    return (t - p, Some(t));
                }
            }
        }
    }
    (v, None)
}
fn r1(v: f32) -> Json {
    Json::Num((v as f64 * 10.0).round() / 10.0)
}
impl Panel {
    pub fn open_editor(&mut self, mode: usize) {
        if self.editor.is_some() {
            return;
        }
        let media = self.eng.0.lock().paths.media.clone();
        let e = self.eng.clone();
        let mut live = Live::new(640, 360, true, media, Box::new(move |q| e.lookup(q)));
        live.demo = Some(if mode == 0 { Demo::Verse } else { Demo::Clock });
        live.update(self.st.clone(), &mut self.ui.fonts);
        self.drawer = None;
        self.ui.swallow();
        self.ui.focus = 0;
        self.editor = Some(Editor { mode, live, fr: Frame::default(), im: Arc::new(Image::new(1, 1)), next: Some(Instant::now()), drag: None });
        self.ui.wake(0);
    }
    pub fn close_editor(&mut self) {
        self.editor = None;
        self.focus_search();
        self.ui.wake(0);
    }
    pub fn draw_editor(&mut self) {
        let mut e = match self.editor.take() {
            Some(e) => e,
            None => return,
        };
        let all = rect(0.0, 0.0, self.ui.w, self.ui.h);
        self.ui.over_begin(all);
        let p = self.ui.p;
        self.ui.fill(&all, 0.0, p.bg);
        let bar = rect(0.0, 0.0, all.w, 56.0);
        self.ui.fill(&bar, 0.0, p.pn);
        self.ui.fill(&rect(0.0, 55.0, all.w, 1.0), 0.0, p.ln);
        let mut mode = e.mode;
        // pe telefon butoanele se strâng, iar controalele trec sub imagine
        let narrow = all.w < 760.0;
        let mw = if narrow { 62.0 } else { 92.0 };
        for (i, l) in ["Verset", "Ceas", "Logo"].into_iter().enumerate() {
            if self.ui.button(sub(id("edm"), i), rect(if narrow { 8.0 } else { 14.0 } + i as f32 * mw, 10.0, mw - 4.0, 36.0), l, None, if e.mode == i { Kind::On } else { Kind::Plain }, 13.5) {
                mode = i;
            }
        }
        if self.ui.button(id("edr"), if narrow { rect(200.0, 10.0, 38.0, 36.0) } else { rect(304.0, 12.0, 142.0, 32.0) }, if narrow { "" } else { "Resetează poziția" }, Some(Icon::Refresh).filter(|_| narrow), Kind::Plain, 12.5) {
            match e.mode {
                0 => self.set(vec![("boxX", Json::Num(0.0)), ("boxY", Json::Num(0.0)), ("boxW", Json::Num(100.0)), ("boxH", Json::Num(100.0))]),
                1 => self.set(vec![("clockX", Json::Num(0.0)), ("clockY", Json::Num(0.0))]),
                _ => self.set(vec![("logoPos", Json::from("tr"))]),
            }
            e.live.update(self.st.clone(), &mut self.ui.fonts);
        }
        if self.ui.button(id("edu"), if narrow { rect(242.0, 10.0, 38.0, 36.0) } else { rect(454.0, 12.0, 100.0, 32.0) }, if narrow { "" } else { "Anulează" }, Some(Icon::Undo), Kind::Plain, 12.5) {
            self.undo(false);
        }
        let done = self.ui.button(id("edok"), if narrow { rect(all.w - 78.0, 10.0, 70.0, 36.0) } else { rect(all.w - 104.0, 10.0, 90.0, 36.0) }, "Gata", Some(Icon::Check), Kind::Go, 13.5);
        // imaginea, cât încape
        let (aw, ah) = self.aspect();
        let (side, area) = if narrow {
            let a = rect(12.0, 68.0, all.w - 24.0, ((all.w - 24.0) * ah / aw).min(all.h * 0.5));
            (rect(12.0, a.bottom() + 12.0, all.w - 24.0, all.h - a.bottom() - 20.0), a)
        } else {
            let s = rect(all.w - 316.0, 68.0, 304.0, all.h - 80.0);
            (s, rect(16.0, 72.0, s.x - 32.0, all.h - 90.0))
        };
        let k = (area.w / aw).min(area.h / ah);
        let q = rect(area.x + (area.w - aw * k) / 2.0, area.y + (area.h - ah * k) / 2.0, aw * k, ah * k);
        let sc = self.ui.scale;
        let (pw, ph) = ((q.w * sc).round() as usize, (q.h * sc).round() as usize);
        if (e.live.w, e.live.h) != (pw, ph) {
            e.live.resize(pw, ph, &mut self.ui.fonts);
            e.next = Some(Instant::now());
        }
        if mode != e.mode {
            e.mode = mode;
            e.live.demo = Some(if mode == 0 { Demo::Verse } else { Demo::Clock });
            e.live.update(self.st.clone(), &mut self.ui.fonts);
        }
        let d = e.live.draw(&mut e.fr, &mut self.ui.fonts);
        if !d.dirty.is_empty() {
            e.im = Arc::new(Image { w: e.fr.w, h: e.fr.h, px: e.fr.px.clone() });
        }
        if let Some(n) = d.next {
            self.ui.wake(n.max(Duration::from_millis(16)).as_millis() as u64);
        }
        let im = e.im.clone();
        self.ui.clipped(&q, |u| u.image(&im, q.x, q.y, 1.0));
        self.ui.line(&rect(q.x - 1.0, q.y - 1.0, q.w + 2.0, q.h + 2.0), 2.0, 1.0, p.ln);
        self.ui.direct(&q, false);
        self.handles(&mut e, q);
        // controalele
        let hint = match e.mode { 0 => "Trage caseta ca s-o muți, de colțuri ca s-o mărești. Textul se potrivește singur în ea. Cu Alt nu se prinde de linii.", 1 => "Trage ceasul unde vrei; colțul îi schimbă mărimea.", _ => "Trage logo-ul unde vrei; colțul îi schimbă mărimea." };
        let st = Fonts::inter(400);
        let hp = self.ui.para(hint, &st, 12.5, side.w - 8.0, 1.4);
        self.ui.draw_para(side.x, side.y, side.w, hint, &hp, &st, 12.5, p.mu, Al::L);
        let l = match e.mode { 0 => VERSE, 1 => CLOCK, _ => LOGO };
        let v = rect(side.x, side.y + hp.h() + 10.0, side.w, side.h - hp.h() - 10.0);
        let y = self.ui.scroll_begin(id("edside"), v, l.len() as f32 * 53.0);
        for (i, f) in l.iter().enumerate() {
            self.field(f, rect(v.x, y + i as f32 * 53.0, v.w - 8.0, 46.0), id("ed"));
        }
        self.ui.scroll_end();
        self.ui.over_end();
        if done { self.close_editor() } else { self.editor = Some(e) }
    }
    fn handles(&mut self, e: &mut Editor, q: Rect) {
        let p = self.ui.p;
        let n = |k: &str| self.sts.get(k).map(|v| if let Json::Num(n) = v { *n as f32 } else { 0.0 }).unwrap_or(0.0);
        let bx = |b: [i32; 4]| if b[2] <= b[0] { None } else { Some([b[0] as f32 / e.live.w as f32 * 100.0, b[1] as f32 / e.live.h as f32 * 100.0, (b[2] - b[0]) as f32 / e.live.w as f32 * 100.0, (b[3] - b[1]) as f32 / e.live.h as f32 * 100.0]) };
        let r = match e.mode { 0 => Some([n("boxX"), n("boxY"), n("boxW"), n("boxH")]), 1 => bx(e.live.clock_box), _ => bx(e.live.logo_box) };
        let r = match r {
            Some(r) => r,
            None => {
                let st = Fonts::inter(500);
                return self.ui.text(&rect(q.x, q.y + q.h / 2.0 - 12.0, q.w, 24.0), "Alege un fișier pentru logo și pornește „Vizibil”.", &st, 14.0, p.mu, Al::C);
            }
        };
        let px = |r: &[f32; 4]| rect(q.x + r[0] / 100.0 * q.w, q.y + r[1] / 100.0 * q.h, r[2] / 100.0 * q.w, r[3] / 100.0 * q.h);
        let b = px(&r);
        let cs = [(b.x, b.y), (b.right(), b.y), (b.x, b.bottom()), (b.right(), b.bottom())];
        let mut hot = None;
        for (i, (x, y)) in cs.iter().enumerate() {
            let c = rect(x - 11.0, y - 11.0, 22.0, 22.0);
            if e.drag.is_none() && self.ui.hover(&c) {
                hot = Some(i);
            }
        }
        if hot.is_none() && e.drag.is_none() && self.ui.hover(&b) {
            hot = Some(4);
        }
        if hot.is_some() || e.drag.is_some() {
            self.ui.cursor = Cursor::Move;
        }
        if let (Some(c), true, 0) = (hot, self.ui.pressed, self.ui.active) {
            self.ui.active = id("edh");
            self.ui.focus = 0;
            let v = match e.mode { 0 => r, 1 => [n("clockX"), n("clockY"), n("clockSize"), 0.0], _ => [n("logoX"), n("logoY"), n("logoSize"), 0.0] };
            e.drag = Some((c, self.ui.mouse, r, v));
        }
        let mut guides = (None, None);
        if let Some((c, from, r0, v0)) = e.drag {
            if !self.ui.down {
                e.drag = None;
            } else {
                let (dx, dy) = ((self.ui.mouse.0 - from.0) / q.w * 100.0, (self.ui.mouse.1 - from.1) / q.h * 100.0);
                let alt = self.ui.mods.alt;
                if c == 4 {
                    let (x, gx) = snap(r0[0] + dx, r0[2], alt);
                    let (y, gy) = snap(r0[1] + dy, r0[3], alt);
                    guides = (gx, gy);
                    match e.mode {
                        0 => self.set(vec![("boxX", r1(x.clamp(0.0, 100.0 - r0[2]))), ("boxY", r1(y.clamp(0.0, 100.0 - r0[3])))]),
                        1 => self.set(vec![("clockX", r1(v0[0] + x - r0[0])), ("clockY", r1(v0[1] + y - r0[1]))]),
                        _ => self.set(vec![("logoPos", Json::from("free")), ("logoX", r1(x)), ("logoY", r1(y))]),
                    }
                } else if e.mode == 0 {
                    // latura trasă se mută, cea opusă rămâne pe loc
                    let side = |first: bool, at: f32, len: f32, d: f32, min: f32| if first { let p = (at + d).clamp(0.0, at + len - min); (p, at + len - p) } else { (at, (len + d).clamp(min, 100.0 - at)) };
                    let ((x, w), (y, h)) = (side(c % 2 == 0, r0[0], r0[2], dx, 15.0), side(c < 2, r0[1], r0[3], dy, 12.0));
                    self.set(vec![("boxX", r1(x)), ("boxY", r1(y)), ("boxW", r1(w)), ("boxH", r1(h))]);
                } else {
                    let k = (1.0 + if c % 2 == 0 { -dx } else { dx } / r0[2].max(1.0)).clamp(0.2, 5.0);
                    if e.mode == 1 { self.set(vec![("clockSize", Json::Num((v0[2] * k).round().clamp(8.0, 40.0) as f64))]) } else { self.set(vec![("logoSize", Json::Num((v0[2] * k).round().clamp(4.0, 60.0) as f64))]) }
                }
                e.live.update(self.st.clone(), &mut self.ui.fonts);
                self.ui.wake(0);
            }
        }
        for (g, v) in [(guides.0, true), (guides.1, false)] {
            if let Some(g) = g {
                let r = if v { rect(q.x + g / 100.0 * q.w, q.y, 1.0, q.h) } else { rect(q.x, q.y + g / 100.0 * q.h, q.w, 1.0) };
                self.ui.fill(&r, 0.0, p.gd);
            }
        }
        self.ui.line(&rect(b.x - 1.0, b.y - 1.0, b.w + 2.0, b.h + 2.0), 4.0, 2.0, p.ac);
        for (i, (x, y)) in cs.iter().enumerate() {
            let k = if hot == Some(i) { 9.0 } else { 7.5 };
            self.ui.fill(&rect(x - k, y - k, 2.0 * k, 2.0 * k), k, p.ac);
            self.ui.fill(&rect(x - k + 2.5, y - k + 2.5, 2.0 * k - 5.0, 2.0 * k - 5.0), k, 0xffffffff);
        }
    }

    // ---------------------------------------------------------------- aranjarea panourilor
    pub fn draw_arrange(&mut self, app: Rect, at: &super::view::Placed) {
        self.ui.over_begin(rect(0.0, 50.0, self.ui.w, self.ui.h - 50.0));
        let p = self.ui.p;
        let (mx, my) = self.ui.mouse;
        let moving = if let Some(Drag::Panel(i)) = &self.drag { Some(i.clone()) } else { None };
        let mut hide = None;
        let mut auto = None;
        for (i, r) in at {
            let k = sub(id("arr"), id(i) as usize);
            let name = PANELS.iter().find(|x| x.0 == i).map(|x| x.1).unwrap_or("");
            self.ui.fill(r, self.ui.rad, alpha(p.pn, 0.72));
            let hot = self.ui.hover(r) && moving.is_none();
            self.ui.line(r, self.ui.rad, if hot { 2.0 } else { 1.0 }, p.ac);
            let hr = rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, 34.0);
            self.ui.fill(&hr, self.ui.rad, p.pn);
            let bw = 74.0;
            let hb = rect(r.right() - bw - 8.0, r.y + 6.0, bw, 24.0);
            if self.ui.button(sub(k, 1), hb, "Ascunde", None, Kind::Plain, 11.5) {
                hide = Some(i.clone());
            }
            let grip = rect(r.x + r.w / 2.0 - 40.0, r.bottom() - 14.0, 80.0, 14.0);
            let g = self.ui.hover(&grip) && self.ui.active == 0 || self.ui.active == sub(k, 2);
            self.ui.fill(&rect(r.x + r.w / 2.0 - 26.0, r.bottom() - 9.0, 52.0, 4.0), 2.0, if g { p.gd } else { p.ac });
            if g {
                self.ui.cursor = Cursor::ResizeV;
                if self.ui.pressed && self.ui.active == 0 {
                    self.ui.active = sub(k, 2);
                    if self.ui.clicks >= 2 { auto = Some(i.clone()) } else { self.drag = Some(Drag::Height { id: i.clone(), y: my, h: r.h }) }
                }
            }
            let (_, held, _) = self.ui.press(k, r);
            if hot && !g {
                self.ui.cursor = Cursor::Move;
            }
            if held && self.drag.is_none() && (mx - self.ui.grab.0).abs() + (my - self.ui.grab.1).abs() > 8.0 {
                self.drag = Some(Drag::Panel(i.clone()));
            }
            let st = Fonts::inter(700);
            self.ui.text(&rect(r.x + 12.0, r.y + 6.0, r.w - bw - 28.0, 24.0), name, &st, 13.5, if moving.as_deref() == Some(i) { p.gd } else { p.tx }, Al::L);
        }
        let mut save = false;
        if let Some(i) = hide {
            self.pf.pan(&i).vis = false;
            save = true;
        }
        if let Some(i) = auto {
            self.pf.pan(&i).h = super::prefs::def_pans().iter().find(|p| p.id == i).map(|p| p.h).unwrap_or(0.0);
            save = true;
        }
        if let Some(Drag::Height { id: i, y, h }) = &self.drag {
            let (i, v) = (i.clone(), (h + my - y).round().max(70.0));
            // jumătățile alăturate cresc împreună
            let pair: Vec<String> = at.iter().filter(|a| at.iter().find(|x| x.0 == i).map(|x| (x.1.y - a.1.y).abs() < 1.0 && x.1.w == a.1.w && self.pf.pans.iter().any(|p| p.id == a.0 && p.half && self.pf.pans.iter().any(|q| q.id == i && q.half && q.col == p.col))).unwrap_or(false)).map(|a| a.0.clone()).chain([i.clone()]).collect();
            if self.ui.down { pair.iter().for_each(|p| self.pf.pan(p).h = v) } else { self.drag = None; save = true }
        }
        if let Some(i) = moving {
            // coloana de sub mouse și locul în ea
            let mut slot: Option<(usize, f32, Rect)> = None;
            for c in 0..4 {
                let col = self.pf.column(c);
                let rs: Vec<(f32, Rect)> = col.iter().filter_map(|p| at.iter().find(|a| a.0 == p.id).map(|a| (p.o, a.1))).collect();
                let (x0, x1) = match rs.iter().fold(None, |b: Option<(f32, f32)>, r| Some(b.map(|b| (b.0.min(r.1.x), b.1.max(r.1.right()))).unwrap_or((r.1.x, r.1.right())))) { Some(b) => b, None => continue };
                if mx < x0 - 6.0 || mx > x1 + 6.0 {
                    continue;
                }
                let near = rs.iter().min_by(|a, b| { let d = |r: &Rect| (my - (r.y + r.h / 2.0)).abs() + if mx < r.x || mx > r.right() { 300.0 } else { 0.0 }; d(&a.1).total_cmp(&d(&b.1)) }).unwrap();
                let below = my > near.1.y + near.1.h / 2.0;
                slot = Some((c, near.0 + if below { 1.0 } else { -1.0 }, rect(near.1.x, if below { near.1.bottom() + 2.0 } else { near.1.y - 6.0 }, near.1.w, 4.0)));
            }
            // o coloană goală se poate folosi din nou: marginea din dreapta
            if let (None, Some(c)) = (&slot, (0..4).rev().find(|c| self.pf.column(*c).is_empty())) {
                if mx > app.right() - 20.0 {
                    slot = Some((c, 0.0, rect(app.right() - 6.0, app.y, 5.0, app.h)));
                }
            }
            if let Some((_, _, r)) = &slot {
                self.ui.fill(r, 2.0, p.gd);
            }
            self.ui.cursor = Cursor::Move;
            if !self.ui.down {
                self.drag = None;
                if let Some((c, o, _)) = slot {
                    let q = self.pf.pan(&i);
                    if q.col != c {
                        q.half = false;
                    }
                    (q.col, q.o) = (c, o);
                    self.pf.renumber();
                    save = true;
                }
            }
        }
        // bara de jos: panourile ascunse și butoanele
        let hidden: Vec<(String, String)> = PANELS.iter().filter(|x| self.pf.pans.iter().any(|p| p.id == x.0 && !p.vis)).map(|x| (x.0.to_string(), x.1.to_string())).collect();
        let msg = "Trage panourile unde vrei. Marginea de jos schimbă înălțimea, dublu clic pe ea = automat.";
        let st = Fonts::inter(500);
        let mw = self.ui.text_w(msg, &st, 13.0);
        let ws: Vec<f32> = hidden.iter().map(|h| self.ui.btn_w(&format!("+ {}", h.1), false, 12.5)).collect();
        let w = (mw + ws.iter().map(|w| w + 6.0).sum::<f32>() + 230.0).min(self.ui.w - 24.0);
        let b = rect((self.ui.w - w) / 2.0, self.ui.h - 84.0, w, 48.0);
        self.ui.over_begin(b);
        self.ui.drop_shadow(&b, 24.0, 30.0, 0x99000000);
        self.ui.fill(&b, 24.0, p.pn);
        self.ui.line(&b, 24.0, 1.0, p.ac);
        let mut x = b.right() - 10.0 - 76.0;
        if self.ui.button(id("arrok"), rect(x, b.y + 8.0, 76.0, 32.0), "Gata", None, Kind::Go, 13.0) {
            self.arr = false;
            self.drag = None;
        }
        x -= 92.0;
        if self.ui.button(id("arrrs"), rect(x, b.y + 8.0, 86.0, 32.0), "Resetează", None, Kind::Plain, 12.5) {
            self.reset_layout();
        }
        for (i, h) in hidden.iter().enumerate() {
            x -= ws[i] + 6.0;
            if x < b.x + 10.0 {
                break;
            }
            if self.ui.button(sub(id("arrh"), i), rect(x, b.y + 9.0, ws[i], 30.0), &format!("+ {}", h.1), None, Kind::Plain, 12.5) {
                self.pf.pan(&h.0).vis = true;
                save = true;
            }
        }
        self.ui.text(&rect(b.x + 18.0, b.y, x - b.x - 26.0, b.h), msg, &st, 13.0, p.tx, Al::L);
        self.ui.over_end();
        self.ui.over_end();
        if save {
            self.save_ui();
        }
    }
}
