//! Desenarea panoului: antet, coloane, panouri, bara de jos.
use super::font::Fonts;
use super::gfx::*;
use super::icons::Icon;
use super::panel::*;
use super::prefs::{self, pretty, GROW};
use super::settings::PRE;
use super::ui::*;
use crate::json::Json;
use crate::util::norm;

/// Panoul așezat: id, dreptunghi.
pub type Placed = Vec<(String, Rect)>;

/// O coloană așezată; `at` are înălțimile măsurate de la începutul ei.
pub struct Column {
    pub id: usize,
    pub area: Rect,
    pub total: f32,
    pub over: bool,
    pub at: Placed,
}

impl Panel {
    pub fn draw(&mut self) {
        if self.mob.is_some() {
            return self.draw_mobile();
        }
        let (w, h) = (self.ui.w, self.ui.h);
        let p = self.ui.p;
        self.ui.fill(&rect(0.0, 0.0, w, h), 0.0, p.bg);
        self.ui.glow(w * 0.2, -h * 0.1, 1200.0, 600.0, p.glow);
        let app = rect(10.0, 54.0, w - 20.0, h - 54.0 - 28.0);
        let mut at: Placed = Vec::new();
        for c in self.columns(app) {
            // o coloană mai înaltă decât fereastra se derulează; listele din ea au întâietate la rotiță
            let y = if c.over { self.ui.scroll_begin(sub(id("col"), c.id), rect(c.area.x - 4.0, c.area.y, c.area.w + 9.0, c.area.h), c.total) } else { app.y };
            for (i, r) in c.at {
                let r = rect(r.x, r.y + y, r.w, r.h);
                self.panel(&i, r);
                at.push((i, r));
            }
            if c.over {
                self.ui.scroll_end();
            }
        }
        if !self.arr {
            self.gutters(app, &at);
        }
        self.footer(rect(16.0, h - 27.0, w - 32.0, 26.0));
        self.header(w);
        if self.arr {
            self.draw_arrange(app, &at);
        }
        if self.editor.is_some() {
            self.draw_editor();
        }
        if self.drawer.is_some() {
            self.draw_drawer();
        }
        self.draw_welcome();
        self.draw_modals();
        self.keys();
    }

    // ---------------------------------------------------------------- așezarea
    /// Coloanele folosite. Pe ferestre înguste ultimele se unesc, ca panourile să rămână de citit.
    pub fn groups(&self, w: f32) -> Vec<Vec<usize>> {
        let gap = self.pf.n("gap");
        let mut g: Vec<Vec<usize>> = (0..4).filter(|c| !self.pf.column(*c).is_empty()).map(|c| vec![c]).collect();
        while g.len() > 2 && self.squeeze(&g, w - gap * (g.len() as f32 - 1.0)) < 0.78 {
            let f = Self::flex(&g);
            // se unesc două coloane vecine fixe; dacă nu există, ultima trece sub vecina ei
            let i = (1..g.len()).rev().find(|i| *i != f && *i - 1 != f).unwrap_or(g.len() - 1);
            let last = g.remove(i);
            if i - 1 == f && g.len() > 1 && i > 1 { g[i - 2].extend(last) } else { g[i - 1].extend(last) }
        }
        g
    }
    fn flex(g: &[Vec<usize>]) -> usize {
        g.iter().position(|c| c.contains(&1)).unwrap_or(0)
    }
    fn col_w(&self, g: &[usize]) -> f32 {
        g.iter().map(|c| self.pf.cols[*c]).fold(150.0, f32::max)
    }
    /// Cât se strâng coloanele fixe, ca lista de versete să rămână folosibilă.
    fn squeeze(&self, g: &[Vec<usize>], room: f32) -> f32 {
        let f = Self::flex(g);
        let fixed: f32 = g.iter().enumerate().filter(|(i, _)| *i != f).map(|(_, c)| self.col_w(c)).sum();
        ((room - 300.0f32.max(room * 0.3)) / fixed.max(1.0)).clamp(0.45, 1.0)
    }
    pub fn columns(&mut self, app: Rect) -> Vec<Column> {
        let gap = self.pf.n("gap");
        let used = self.groups(app.w);
        if used.is_empty() {
            return Vec::new();
        }
        let flex = Self::flex(&used);
        let room = app.w - gap * (used.len() as f32 - 1.0);
        let k = self.squeeze(&used, room);
        let fixed: f32 = used.iter().enumerate().filter(|(i, _)| *i != flex).map(|(_, c)| self.col_w(c)).sum();
        let mut x = app.x;
        let mut out = Vec::new();
        for (gi, c) in used.iter().enumerate() {
            let cw = if gi == flex { room - fixed * k } else { self.col_w(c) * k };
            let col = rect(x, app.y, cw, app.h);
            x += cw + gap;
            let ps: Vec<(String, f32, bool)> = c.iter().flat_map(|c| self.pf.column(*c)).map(|p| (p.id.clone(), p.h, p.half)).collect();
            // rânduri: un panou sau o pereche de jumătăți
            let mut rows: Vec<(Vec<String>, f32, bool)> = Vec::new();
            let mut i = 0;
            while i < ps.len() {
                let (id, h, half) = &ps[i];
                if *half && i + 1 < ps.len() && ps[i + 1].2 {
                    let m = h.max(ps[i + 1].1);
                    rows.push((vec![id.clone(), ps[i + 1].0.clone()], if m > 0.0 { m } else { 260.0 }, false));
                    i += 2;
                    continue;
                }
                let grow = *h == 0.0 && GROW.contains(&id.as_str());
                rows.push((vec![id.clone()], if *h > 0.0 { *h } else if grow { self.least(id) } else { self.natural(id, cw) }, grow));
                i += 1;
            }
            let total: f32 = rows.iter().map(|r| r.1).sum::<f32>() + gap * (rows.len() as f32 - 1.0);
            let ng = rows.iter().filter(|r| r.2).count();
            let extra = (app.h - total).max(0.0) / ng.max(1) as f32;
            let mut y = 0.0;
            let mut at = Vec::new();
            for (ids, h, grow) in rows {
                let h = h + if grow { extra } else { 0.0 };
                let n = ids.len() as f32;
                let w = (cw - gap * (n - 1.0)) / n;
                for (j, i) in ids.into_iter().enumerate() {
                    at.push((i, rect(col.x + j as f32 * (w + gap), y, w, h)));
                }
                y += h + gap;
            }
            out.push(Column { id: c[0], area: col, total, over: total > app.h + 1.0, at });
        }
        out
    }
    /// Cel mai mic loc în care o listă mai e de folos.
    fn least(&self, i: &str) -> f32 {
        match i {
            "ref" | "txt" => 210.0,
            "brw" => 220.0,
            _ => 130.0,
        }
    }
    /// Înălțimea firească a panourilor care nu cresc.
    fn natural(&mut self, i: &str, w: f32) -> f32 {
        match i {
            "ctl" => self.ctl_layout(w).1 + 37.0,
            "mon" => { let (a, b) = self.aspect(); 35.0 + 10.0 + (w - 20.0) * b / a + 48.0 + if self.pf.on("showNext") { 24.0 } else { 0.0 } + if self.pf.on("showWords") { 58.0 } else { 0.0 } }
            "auto" => 238.0,
            "srch" => 246.0,
            _ => 200.0,
        }
    }
    pub fn aspect(&self) -> (f32, f32) {
        let a = self.sts.str_or("aspect", "16/9");
        a.split_once('/').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).unwrap_or((16.0, 9.0))
    }
    /// Spațiul dintre coloane se poate trage oricând.
    fn gutters(&mut self, app: Rect, at: &Placed) {
        let gap = self.pf.n("gap").max(6.0);
        let used = self.groups(app.w);
        let flex = Self::flex(&used);
        // lățimea coloanelor unite e a celei mai late dintre ele
        let wide = |s: &Self, g: &[usize]| g.iter().copied().max_by(|a, b| s.pf.cols[*a].total_cmp(&s.pf.cols[*b])).unwrap_or(0);
        for i in 1..used.len() {
            let w = [i - 1, i];
            let first = match self.pf.column(used[i][0]).first().and_then(|p| at.iter().find(|a| a.0 == p.id)) {
                Some(a) => a.1,
                None => continue,
            };
            let r = rect(first.x - gap, app.y, gap, app.h);
            let g = sub(id("gut"), w[0]);
            let h = self.ui.hover(&r) && self.ui.active == 0 || self.ui.active == g;
            let t = self.ui.ease(g, h as u8 as f32, 160.0);
            if h {
                self.ui.cursor = super::plat::Cursor::ResizeH;
                if self.ui.pressed && self.ui.active == 0 {
                    self.ui.active = g;
                    let (c, dir) = if w[0] < flex { (wide(self, &used[w[0]]), 1.0) } else { (wide(self, &used[w[1]]), -1.0) };
                    let cur = self.pf.column(c).first().and_then(|p| at.iter().find(|a| a.0 == p.id)).map(|a| if self.pf.pan(&a.0).half { self.pf.cols[c] } else { a.1.w }).unwrap_or(280.0);
                    self.drag = Some(super::editor::Drag::Col { c, dir, x: self.ui.mouse.0, w: cur });
                }
            }
            if t > 0.0 {
                let p = self.ui.p;
                self.ui.fill(&rect(r.x + r.w / 2.0 - 1.5, r.y + 30.0, 3.0, r.h - 60.0), 1.5, alpha(p.ac, 0.7 * t));
            }
        }
        if let Some(super::editor::Drag::Col { c, dir, x, w }) = self.drag {
            if self.ui.down {
                self.pf.cols[c] = (w + (self.ui.mouse.0 - x) * dir).round().clamp(150.0, 900.0);
            } else {
                self.drag = None;
                self.save_ui();
            }
        }
    }

    // ---------------------------------------------------------------- antet și subsol
    fn header(&mut self, w: f32) {
        let p = self.ui.p;
        let l = self.logo_at(30.0);
        let lw = l.w as f32 / self.ui.scale;
        self.ui.image(&l, 16.0, 12.0, 1.0);
        let tw = self.ui.text_at(16.0 + lw + 9.0, 33.0, "Scriptora", &Fonts::inter(700), 18.0, p.tx, 0.02);
        let x = 16.0 + lw + 9.0 + tw + 20.0;
        let small = w < 1000.0;
        let sw = if small { 36.0 } else { self.ui.btn_w("Setări", true, 13.5) };
        let right = w - 16.0 - sw - 88.0;
        let q = rect(x, 7.0, (right - x - 14.0).min(560.0), 40.0);
        if self.ui.input(id("q"), q, &mut self.q, "ps 23 1 · 1cor13.4 · ioan trei cu șaisprezece · sau cuvinte dintr-un verset", 17.0) {
            self.typed_search();
        }
        if self.ui.enter == id("q") {
            self.ui.hit("Enter");
            self.submit();
        }
        // scenele
        let n = self.lays.len().min(9);
        let mut cx = right - 6.0;
        for i in (0..n).rev() {
            let (name, on) = (self.lays[i].name.clone(), self.lays[i].id == self.scene);
            let cw = self.ui.btn_w(&name, false, 12.5).min(150.0);
            if cx - cw < q.right() + 14.0 {
                break;
            }
            cx -= cw;
            let r = rect(cx, 13.0, cw, 28.0);
            if self.ui.button(sub(id("scn"), i), r, &name, None, if on { Kind::On } else { Kind::Plain }, 12.5) {
                self.apply_scene(i);
            }
            self.ui.tip(sub(id("scn"), i), &r, &format!("Alt+{}", i + 1));
            cx -= 6.0;
        }
        for (i, (ic, tip, on)) in [(Icon::Command, "Comenzi (Ctrl+P)", false), (Icon::Layout, "Aranjează panourile", self.arr)].into_iter().enumerate() {
            let r = rect(right + 6.0 + i as f32 * 42.0, 10.0, 36.0, 34.0);
            if self.ui.button(sub(id("hb"), i), r, "", Some(ic), if on { Kind::On } else { Kind::Ghost }, 14.5) {
                if i == 0 { self.open_palette() } else { self.arr = !self.arr }
            }
            self.ui.tip(sub(id("hb"), i), &r, tip);
        }
        if self.ui.button(id("bset"), rect(w - 16.0 - sw, 10.0, sw, 34.0), if small { "" } else { "Setări" }, Some(Icon::Settings), Kind::Ghost, 13.5) {
            self.toggle_drawer();
        }
        // sugestiile
        if self.ui.focus != id("q") {
            self.sug.clear();
        }
        if !self.sug.is_empty() {
            let r = rect(q.x, q.bottom() + 6.0, q.w.max(420.0), self.sug.len() as f32 * 36.0 + 12.0);
            self.ui.over_begin(r);
            self.ui.drop_shadow(&r, 14.0, 30.0, 0x99000000);
            self.ui.fill(&r, 14.0, p.pn);
            self.ui.line(&r, 14.0, 1.0, p.ln);
            let mut go = None;
            for i in 0..self.sug.len() {
                let b = rect(r.x + 6.0, r.y + 6.0 + i as f32 * 36.0, r.w - 12.0, 36.0);
                // apăsarea nu ia focalizarea din câmp
                if self.ui.hover(&b) {
                    self.ui.cursor = super::plat::Cursor::Hand;
                    self.ui.fill(&b, 9.0, p.el);
                    if self.ui.released {
                        go = Some(self.sug[i].go.clone());
                    }
                }
                let (st, a, t) = (Fonts::inter(600), self.sug[i].a.clone(), self.sug[i].b.clone());
                let aw = self.ui.text_w(&a, &st, 14.0).min(b.w * 0.5);
                self.ui.text(&rect(b.x + 10.0, b.y, aw + 1.0, b.h), &a, &st, 14.0, p.gd, Al::L);
                self.ui.text(&rect(b.x + 20.0 + aw, b.y, b.w - aw - 30.0, b.h), &t, &Fonts::inter(400), 14.0, p.mu2, Al::L);
            }
            self.ui.over_end();
            if self.ui.hit("Escape") {
                self.sug.clear();
            }
            if let Some(g) = go {
                self.go(g);
            }
        }
    }
    fn footer(&mut self, r: Rect) {
        let p = self.ui.p;
        let (m, bad, at) = self.status.clone();
        let age = (self.ui.now - at).as_secs_f32();
        let k = (1.0 - age / 0.6).clamp(0.0, 1.0);
        if k > 0.0 && self.ui.motion > 0.0 {
            self.ui.wake(16);
        }
        let c = mix(if bad { 0xffff9aa6 } else { p.tx }, p.gd, k);
        let st = Fonts::inter(500);
        let w = self.ui.text_w(&m, &st, 12.5).min(r.w * 0.72);
        self.ui.text(&rect(r.x, r.y, w + 1.0, r.h), &m, &st, 12.5, c, Al::L);
        let kb = |a: &str| pretty(self.pf.kb(a));
        let h = format!("{} caută · {} afișează · {}/{} verset · {} ascunde · {} setări · {} toate comenzile", kb("search"), kb("show"), kb("prev"), kb("next"), kb("hide"), kb("settings"), kb("palette"));
        self.ui.text(&rect(r.x + w + 24.0, r.y, r.w - w - 24.0, r.h), &h, &Fonts::inter(400), 12.0, p.mu, Al::R);
    }

    // ---------------------------------------------------------------- panourile
    /// Cadrul unui panou: întoarce (zona din dreapta antetului, interiorul).
    fn frame(&mut self, r: Rect, title: &str) -> (Rect, Rect) {
        let p = self.ui.p;
        let rad = self.ui.rad;
        if self.ui.shadow {
            self.ui.drop_shadow(&rect(r.x, r.y + 4.0, r.w, r.h), rad, 16.0, if p.light { 0x181b2540 } else { 0x44000000 });
        }
        self.ui.fill(&r, rad, p.pn);
        let h = rect(r.x, r.y, r.w, 35.0);
        match self.pf.t("headStyle") {
            "none" => {}
            s => { let c = if s == "flat" { [p.h2, p.h2] } else { [p.h1, p.h2] }; self.ui.clipped(&h, |u| u.grad(&rect(r.x, r.y, r.w, 35.0 + rad), rad, 90.0, &c)) }
        }
        self.ui.line(&r, rad, 1.0, p.ln);
        let t = title.to_uppercase();
        let st = Fonts::inter(700);
        let tw = self.ui.text_w(&t, &st, 12.0) + t.chars().count() as f32 * 12.0 * 0.07;
        self.ui.note(&rect(h.x + 14.0, h.y + 10.0, tw, 15.0), &t);
        self.ui.clipped(&rect(h.x, h.y, h.w - 12.0, h.h), |u| u.text_at(h.x + 14.0, h.y + 22.0, &t, &st, 12.0, p.h3t, 0.07));
        (rect(h.x + 22.0 + tw, h.y + 6.0, (h.w - tw - 32.0).max(0.0), 23.0), rect(r.x + 1.0, h.bottom(), r.w - 2.0, r.h - 36.0))
    }
    /// Butoanele mici din antet, de la dreapta la stânga. Întoarce pe cel apăsat.
    fn heads(&mut self, r: Rect, key: Id, b: &[(&str, Option<Icon>, bool, &str)]) -> Option<usize> {
        let mut x = r.right();
        let mut out = None;
        for (i, (l, ic, on, tip)) in b.iter().enumerate().rev() {
            let w = if l.is_empty() { 26.0 } else { self.ui.btn_w(l, ic.is_some(), 11.5) - 3.0 };
            if x - w < r.x - 4.0 {
                break;
            }
            x -= w;
            let q = rect(x, r.y, w, r.h);
            if self.ui.button(sub(key, i), q, l, *ic, if *on { Kind::On } else { Kind::Plain }, 11.5) {
                out = Some(i);
            }
            self.ui.tip(sub(key, i), &q, tip);
            x -= 5.0;
        }
        out
    }
    fn note(&mut self, r: Rect, s: &str) {
        let st = Fonts::inter(400);
        let c = self.ui.p.mu;
        let q = self.ui.para(s, &st, 12.5, r.w - 24.0, 1.4);
        self.ui.clipped(&r, |u| u.draw_para(r.x + 12.0, r.y + 10.0, r.w, s, &q, &st, 12.5, c, Al::L));
    }
    fn panel(&mut self, i: &str, r: Rect) {
        if !self.ui.visible(&r) {
            return;
        }
        match i {
            "ref" => self.p_ref(r),
            "ctl" => self.p_ctl(r),
            "brw" => self.p_brw(r),
            "rel" => self.p_rel(r),
            "mon" => self.p_mon(r),
            "thm" => self.p_thm(r),
            "srch" => self.p_srch(r),
            "hist" => self.p_hist(r),
            "prog" => self.p_prog(r),
            "txt" => self.p_txt(r),
            "auto" => self.p_auto(r),
            _ => {}
        }
    }
    fn p_ref(&mut self, r: Rect) {
        let p = self.ui.p;
        let (_, mut b) = self.frame(r, "Referință");
        let fs = self.ui.fs;
        let v = b.top(44.0);
        let v = rect(v.x + 8.0, v.y + 8.0, v.w - 16.0, 32.0);
        self.ui.fill(&v, 8.0, p.verbg);
        self.ui.icon(Icon::Check, v.x + 17.0, v.y + 16.0, 14.0, p.vert);
        let n = self.info.str_or("name", "");
        self.ui.text(&rect(v.x + 30.0, v.y, v.w - 38.0, v.h), if n.is_empty() { "—" } else { &n }, &Fonts::inter(500), 13.0, p.vert, Al::L);
        let i = b.top(44.0);
        self.ui.input(id("bf"), rect(i.x + 8.0, i.y + 6.0, i.w - 16.0, 32.0), &mut self.bf, "Filtru cărți…", 13.5);
        let foot = b.low(62.0);
        self.ui.fill(&rect(foot.x, foot.y, foot.w, 1.0), 0.0, p.ln);
        let bw = (foot.w * 0.36).clamp(74.0, 96.0);
        let fw = (foot.w - 16.0 - bw - 12.0) / 2.0;
        for (k, (l, f)) in [("Capitol", 0), ("Verset", 1)].into_iter().enumerate() {
            let x = foot.x + 8.0 + k as f32 * (fw + 6.0);
            self.ui.text(&rect(x, foot.y + 6.0, fw, 14.0), l, &Fonts::inter(400), 11.0, p.mu, Al::L);
            let q = rect(x, foot.y + 22.0, fw, 32.0);
            let i = sub(id("num"), k);
            let s = if f == 0 { &mut self.nch } else { &mut self.nv };
            if self.ui.input(i, q, s, "1", 13.5) {
                s.retain(|c| c.is_ascii_digit());
                s.truncate(3);
            }
            let step = if self.ui.hover(&q) && self.ui.wheel_for(i) { let d = -self.ui.wheel.1 as i32; if d != 0 { self.ui.wheel.1 = 0.0 } d } else { 0 };
            if step != 0 {
                *s = (s.parse::<i32>().unwrap_or(1) + step).clamp(1, 176).to_string();
            }
            if self.ui.enter == i {
                self.ui.hit("Enter");
                self.view_ref();
            }
        }
        if self.ui.button(id("bview"), rect(foot.right() - 8.0 - bw, foot.y + 22.0, bw, 32.0), "Afișează", None, Kind::Go, 13.5) {
            self.view_ref();
        }
        // cărțile
        let rh = (fs * 1.35 + 10.0 * self.pf.n("dens")).round();
        let f = norm(self.bf.trim());
        let mut rows: Vec<Option<usize>> = Vec::new(); // None = titlu de testament
        let mut sec = 9;
        for (i, b) in self.books.iter().enumerate() {
            if !f.is_empty() && !norm(&b.name).contains(&f) {
                continue;
            }
            let s = (b.i >= 39) as usize;
            if s != sec {
                sec = s;
                rows.push(None);
            }
            rows.push(Some(i));
        }
        let b = rect(b.x + 4.0, b.y, b.w - 6.0, b.h - 2.0);
        if std::mem::take(&mut self.book_to) {
            // cartea deschisă rămâne la vedere
            if let Some(k) = rows.iter().position(|r| r.is_some() && *r == self.bk) {
                let y = k as f32 * rh + rows[..k].iter().filter(|r| r.is_none()).count() as f32 * 4.0;
                self.ui.scroll_to(id("books"), y - rh, y + 2.0 * rh, b.h, false);
            }
        }
        let nh = rows.iter().filter(|r| r.is_none()).count() as f32;
        let y0 = self.ui.scroll_begin(id("books"), b, rows.len() as f32 * rh + nh * 4.0);
        let mut y = y0;
        let mut go = None;
        for (k, x) in rows.iter().enumerate() {
            match x {
                None => {
                    let nt = rows[k + 1..].iter().flatten().next().map(|i| self.books[*i].i >= 39).unwrap_or(false);
                    self.ui.text_at(b.x + 8.0, y + rh * 0.72 + 3.0, if nt { "NOUL TESTAMENT" } else { "VECHIUL TESTAMENT" }, &Fonts::inter(500), 11.0, p.gd, 0.06);
                    y += rh + 4.0;
                }
                Some(i) => {
                    let q = rect(b.x, y, b.w - 8.0, rh);
                    if self.ui.visible(&q) {
                        let (h, _, c) = self.ui.press(sub(id("bk"), *i), &q);
                        let on = self.bk == Some(*i) && self.mode != Mode::Text;
                        if h || on {
                            self.ui.fill(&q, 6.0, if on { p.ac } else { p.el });
                        }
                        let n = self.books[*i].name.clone();
                        self.ui.text(&rect(q.x + 10.0, q.y, q.w - 14.0, q.h), &n, &Fonts::inter(if on { 600 } else { 400 }), fs, if on { 0xffffffff } else { p.tx }, Al::L);
                        if c {
                            go = Some(*i);
                        }
                    }
                    y += rh;
                }
            }
        }
        if rows.is_empty() {
            self.note(b, if self.books.is_empty() { "Nicio Biblie instalată." } else { "Nicio carte cu acest nume." });
        }
        self.ui.scroll_end();
        if let Some(i) = go {
            let (c, n) = (self.books[i].code.clone(), self.books[i].chs.first().copied().unwrap_or(1));
            self.load_chapter(&c, n, 1, false, false, None);
            self.focus_search();
        }
    }
    /// Butoanele din Control au mărime fixă: când panoul crește, doar se așază altfel.
    fn ctl_layout(&mut self, w: f32) -> (Vec<(String, Rect)>, f32) {
        let (bw, bh) = match self.pf.t("btnSize") { "s" => (84.0, 30.0), "l" => (150.0, 52.0), _ => (104.0, 36.0) };
        let (x0, x1) = (10.0, w - 10.0);
        let (mut x, mut y, mut out) = (x0, 10.0, Vec::new());
        // dacă nu încap două pe rând, se îngustează cât trebuie
        let bw = if x0 + 2.0 * bw + 8.0 > x1 { ((x1 - x0 - 8.0) / 2.0).max(60.0) } else { bw };
        for b in &self.pf.btns {
            let go = prefs::act(b).map(|a| a.kind == Kind::Go).unwrap_or(false);
            if prefs::act(b).map(|a| a.label.is_empty()).unwrap_or(!self.pf.macros.iter().any(|m| b.strip_prefix("m:") == Some(&m.id))) {
                continue;
            }
            let ww = if go { 2.0 * bw + 8.0 } else { bw };
            if x + ww > x1 + 0.5 && x > x0 {
                x = x0;
                y += bh + 8.0;
            }
            out.push((b.clone(), rect(x, y, ww, bh)));
            x += ww + 8.0;
        }
        (out, y + bh + 10.0)
    }
    fn p_ctl(&mut self, r: Rect) {
        let (_, b) = self.frame(r, "Control");
        let (l, h) = self.ctl_layout(r.w);
        let y = self.ui.scroll_begin(id("ctl"), b, h);
        let mut go = None;
        for (i, q) in l {
            let q = rect(r.x + q.x, y + q.y, q.w, q.h);
            let k = sub(id("ctlb"), id(&i) as usize);
            let fs = if q.h > 45.0 { 15.0 } else if q.h < 32.0 { 12.0 } else { 13.5 };
            if let Some(m) = i.strip_prefix("m:") {
                let j = self.pf.macros.iter().position(|x| x.id == m).unwrap_or(0);
                let n = self.pf.macros[j].name.clone();
                if self.ui.button(k, q, &n, Some(Icon::Bolt), Kind::Plain, fs) {
                    self.run_macro(j);
                }
                let g = self.ui.p.gd;
                self.ui.line(&q, (self.ui.rad * 0.6).min(q.h / 2.0), 1.0, g);
                continue;
            }
            if let Some(a) = prefs::act(&i) {
                let (label, kind) = self.button_kind(a);
                if self.ui.button(k, q, &label, Some(a.icon), kind, fs) {
                    go = Some(a.id);
                }
                let kb = self.pf.kb(a.id);
                let t = if kb.is_empty() { a.name.to_string() } else { format!("{} ({})", a.name, pretty(kb)) };
                self.ui.tip(k, &q, &t);
            }
        }
        self.ui.scroll_end();
        if let Some(a) = go {
            self.act(a);
        }
    }
    fn p_brw(&mut self, r: Rect) {
        let p = self.ui.p;
        let title = match self.mode { Mode::Chapter if self.cur.name.is_empty() => "Versete".into(), Mode::Chapter => format!("{} {}", self.cur.name, self.cur.chapter), Mode::Text => format!("♪ {}", self.cur.title), _ => format!("Rezultate ({})", self.items.len()) };
        let (hd, b) = self.frame(r, &title);
        if self.mode == Mode::Chapter && !self.items.is_empty() {
            match self.heads(hd, id("bh"), &[("‹ Cap.", None, false, "Capitolul anterior"), ("Cap. ›", None, false, "Capitolul următor")]) { Some(0) => self.chap(-1), Some(_) => self.chap(1), None => {} }
        }
        let v = rect(b.x + 3.0, b.y + 3.0, b.w - 6.0, b.h - 6.0);
        if self.items.is_empty() {
            return self.note(v, if self.books.is_empty() { "Importă o Biblie din Setări → Biblie." } else { "Alege o carte sau caută ceva în bara de sus." });
        }
        let dens = self.pf.n("dens").max(0.3);
        let fs = self.ui.fs * 1.15;
        let st = Fonts::inter(400);
        let song = self.mode == Mode::Text;
        let cols = if song { ((v.w - 8.0) / 400.0).floor().clamp(1.0, 4.0) as usize } else { 1 };
        let cw = (v.w - 14.0 - 8.0 * (cols as f32 - 1.0)) / cols as f32;
        let lab = if self.mode == Mode::Search { 112.0 } else { 70.0 };
        let tw = cw - lab - 36.0;
        let pad = 10.0 * dens;
        // înălțimile: textul fiecărui card încape întreg
        let n = self.items.len();
        let mut hs: Vec<f32> = Vec::with_capacity(n);
        for i in 0..n {
            let h = self.ui.para(&self.items[i].text, &st, fs, tw, 1.4).h();
            hs.push((h + 2.0 * pad).max(if self.items[i].score.is_some() { 78.0f32 } else { 62.0f32 }.min(48.0 + 2.0 * pad)));
        }
        let mut tops = Vec::with_capacity(n);
        let mut y = 4.0;
        for row in hs.chunks_mut(cols) {
            let m = row.iter().cloned().fold(0.0, f32::max);
            row.iter_mut().for_each(|h| { *h = m; tops.push(y) });
            y += m + 8.0;
        }
        if let Some(mid) = self.list_to.take() {
            let (a, z) = self.range();
            if a >= 0 && (z as usize) < n {
                let i = if self.idx2 >= 0 && !mid { self.idx2 } else { self.idx } as usize;
                self.ui.scroll_to(id("list"), tops[i] - 6.0, tops[i] + hs[i] + 6.0, v.h, mid);
            }
        }
        let y0 = self.ui.scroll_begin(id("list"), v, y);
        let (a, z) = self.range();
        let mut todo: Option<(usize, u8)> = None;
        for i in 0..n {
            let q = rect(v.x + 4.0 + (i % cols) as f32 * (cw + 8.0), y0 + tops[i], cw, hs[i]);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("card"), i);
            let on = self.is_on(i);
            let sel = self.idx >= 0 && i as i32 >= a && i as i32 <= z;
            let (bp, ba) = (rect(q.x + lab / 2.0 - 27.0, q.y + pad + 22.0, 30.0, 26.0), rect(q.x + lab / 2.0 + 9.0, q.y + pad + 22.0, 30.0, 26.0));
            let play = self.ui.button(sub(k, 1), bp, "", Some(Icon::Play), Kind::Plain, 12.0);
            let add = self.ui.button(sub(k, 2), ba, "", Some(Icon::Plus), Kind::Plain, 12.0);
            let (h, _, c) = self.ui.press(k, &q);
            let t = self.ui.ease(sub(k, 3), h as u8 as f32, 130.0);
            let g = self.ui.ease(sub(k, 4), on as u8 as f32, 260.0);
            if g > 0.0 {
                let (l1, l2) = if p.light { (mix(p.gd, 0xffffffff, 0.68), mix(p.gd, 0xffffffff, 0.45)) } else { (mix(p.gd, 0xffffffff, 0.25), mix(p.gd, 0xff000000, 0.12)) };
                self.ui.grad(&q, 12.0, 135.0, &[mix(p.card, l1, g), mix(p.card, l2, g)]);
                self.ui.line(&q, 12.0, 1.0, mix(p.cardb, l1, g));
            } else {
                self.ui.fill(&q, 12.0, mix(p.card, p.cardh, t));
                self.ui.line(&q, 12.0, 1.0, mix(p.cardb, p.elb, t));
            }
            if sel {
                self.ui.line(&q, 12.0, 2.0, if on { mix(p.ac, 0xff000000, 0.2) } else { p.ac });
            }
            let it = &self.items[i];
            let (tx, lc) = if g > 0.5 { (0xff1b1205, 0xff4a2c00) } else { (p.tx, p.gd) };
            let l = match self.mode { Mode::Chapter => format!("{} : {}", it.chapter, it.v), Mode::Text => if it.part.is_empty() { (i + 1).to_string() } else { it.part.clone() }, _ => it.label() };
            let (text, spans, score) = (it.text.clone(), it.spans.clone(), it.score);
            self.ui.text(&rect(q.x + 6.0, q.y + pad, lab - 6.0, 18.0), &l, &Fonts::inter(700), 14.0, lc, Al::C);
            // butoanele se desenează peste card
            for (r, ic, red) in [(bp, Icon::Play, true), (ba, Icon::Plus, false)] {
                let hot = self.ui.hover(&r);
                let bg = if red { if hot { 0xffde4440 } else { 0xffc9302c } } else if hot { p.elh } else { p.el };
                self.ui.fill(&r, 7.0, bg);
                self.ui.line(&r, 7.0, 1.0, if red { 0xffe05a55 } else { p.elb });
                self.ui.icon(ic, r.x + 15.0, r.y + 13.0, if red { 12.0 } else { 14.0 }, if red { 0xffffffff } else { p.tx });
            }
            if let Some(s) = score {
                self.ui.text(&rect(q.x + 6.0, bp.bottom() + 3.0, lab - 6.0, 14.0), &format!("{}%", s), &st, 11.0, if g > 0.5 { lc } else { p.mu }, Al::C);
            }
            let pr = self.ui.para(&text, &st, fs, tw, 1.4);
            let tx0 = q.x + lab + 12.0;
            let ty = q.y + if song || pr.h() + 2.0 * pad > hs[i] - 1.0 { pad } else { (hs[i] - pr.h()) / 2.0 };
            for (sa, sb) in spans {
                // potrivirile căutării: evidențiate pe rândurile lor
                let at = |n: usize| text.char_indices().nth(n).map(|c| c.0).unwrap_or(text.len());
                let (sa, sb) = (at(sa), at(sb));
                for (li, ln) in pr.lines.iter().enumerate() {
                    let (x, y) = (sa.max(ln.0), sb.min(ln.1));
                    if x < y {
                        let (w0, w1) = (self.ui.text_w(&text[ln.0..x], &st, fs), self.ui.text_w(&text[x..y], &st, fs));
                        self.ui.fill(&rect(tx0 + w0 - 1.5, ty + li as f32 * pr.lh + 2.0, w1 + 3.0, pr.lh - 4.0), 3.0, if on { alpha(0xff1b1205, 0.25) } else { alpha(0xff2f6df6, 0.75) });
                    }
                }
            }
            self.ui.draw_para(tx0, ty, tw, &text, &pr, &st, fs, tx, Al::L);
            if play {
                todo = Some((i, 1));
            } else if add {
                todo = Some((i, 2));
            } else if c {
                todo = Some((i, if self.ui.mods.shift { 3 } else { 0 }));
            }
        }
        self.ui.scroll_end();
        if let Some((i, k)) = todo {
            self.card(i, k);
        }
    }
    /// Ce face un clic pe un card: 0 = clic, 1 = ▶, 2 = +, 3 = cu Shift (interval).
    pub fn card(&mut self, i: usize, k: u8) {
        let it = self.items[i].clone();
        if k == 2 {
            let s = self.shot(&it);
            return self.add_prog(s);
        }
        let proj = k == 1 || k == 0 && self.pf.on("clickProject");
        if self.mode == Mode::Search {
            self.load_chapter(&it.book, it.chapter, it.v as i64, true, proj, None);
            return;
        }
        if k == 3 && self.idx >= 0 && self.mode == Mode::Chapter {
            self.idx2 = if i as i32 == self.idx { -1 } else { i as i32 };
            let l = self.sel_item().map(|s| s.label).unwrap_or_default();
            self.say(format!("Selectat: {}", l));
        } else {
            // clic într-un interval selectat: se proiectează tot intervalul
            let (a, z) = self.range();
            if !(k == 1 && self.idx2 >= 0 && (a..=z).contains(&(i as i32))) {
                (self.idx, self.idx2) = (i as i32, -1);
            }
            if proj {
                self.show_sel();
            }
        }
        if self.mode == Mode::Chapter {
            self.relate();
        }
    }
    fn p_rel(&mut self, r: Rect) {
        let p = self.ui.p;
        let (_, b) = self.frame(r, "Versete înrudite");
        let v = rect(b.x + 4.0, b.y + 3.0, b.w - 6.0, b.h - 6.0);
        let l = match &self.related {
            None => return self.note(v, "Alege un verset ca să vezi ce alte versete vorbesc despre același lucru."),
            Some(l) if l.is_empty() => return self.note(v, "Niciun verset apropiat."),
            Some(l) => l.clone(),
        };
        let y = self.ui.scroll_begin(id("rel"), v, l.len() as f32 * 34.0);
        let mut go = None;
        for (i, it) in l.iter().enumerate() {
            let q = rect(v.x, y + i as f32 * 34.0, v.w - 8.0, 34.0);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("relr"), i);
            let play = self.ui.button(sub(k, 1), rect(q.right() - 36.0, q.y + 5.0, 30.0, 24.0), "", Some(Icon::Play), Kind::Plain, 11.0);
            let (h, _, c) = self.ui.press(k, &q);
            if h {
                self.ui.fill(&q, 9.0, p.el);
            }
            let hot = self.ui.hover(&rect(q.right() - 36.0, q.y + 5.0, 30.0, 24.0));
            self.ui.fill(&rect(q.right() - 36.0, q.y + 5.0, 30.0, 24.0), 7.0, if hot { p.elh } else { p.el });
            self.ui.icon(Icon::Play, q.right() - 21.0, q.y + 17.0, 11.0, p.tx);
            let st = Fonts::inter(600);
            let lab = it.label();
            let w = self.ui.text_w(&lab, &st, 13.5);
            self.ui.text(&rect(q.x + 8.0, q.y, w + 1.0, q.h), &lab, &st, 13.5, p.gd, Al::L);
            self.ui.text(&rect(q.x + 18.0 + w, q.y, q.w - w - 62.0, q.h), &it.text, &Fonts::inter(400), 13.5, p.mu2, Al::L);
            if play { go = Some((i, true)) } else if c { go = Some((i, false)) }
        }
        self.ui.scroll_end();
        if let Some((i, play)) = go {
            let it = l[i].clone();
            if play {
                self.project(&Shot { label: it.label(), text: it.text.clone(), rf: Some(Rf { book: it.book, chapter: it.chapter, verse: it.v, to: None }), ..Default::default() });
            } else {
                self.load_chapter(&it.book, it.chapter, it.v as i64, true, false, None);
            }
        }
    }
    fn p_mon(&mut self, r: Rect) {
        let p = self.ui.p;
        let (hd, mut b) = self.frame(r, "Monitor");
        if self.heads(hd, id("mh"), &[("Editor", Some(Icon::Move), false, "Mută și mărește elementele direct pe ecran")]).is_some() {
            self.open_editor(0);
        }
        let words = self.pf.on("showWords");
        let hl = if words { b.low(58.0) } else { rect(0.0, 0.0, 0.0, 0.0) };
        let nx = if self.pf.on("showNext") { b.low(24.0) } else { rect(0.0, 0.0, 0.0, 0.0) };
        let bar = b.low(48.0);
        // imaginea
        let (aw, ah) = self.aspect();
        let area = rect(b.x + 9.0, b.y + 10.0, b.w - 18.0, b.h - 10.0);
        let k = (area.w / aw).min(area.h / ah).max(1.0);
        let q = rect(area.x + (area.w - aw * k) / 2.0, area.y, aw * k, ah * k);
        let s = self.ui.scale;
        self.preview_size((q.w * s).round().max(16.0) as usize, (q.h * s).round().max(9.0) as usize);
        self.ui.fill(&q, 0.0, 0xff000000);
        let im = self.prev_im.clone();
        if im.w > 1 {
            self.ui.clipped(&q, |u| u.image(&im, q.x, q.y, 1.0));
        }
        self.ui.line(&rect(q.x - 1.0, q.y - 1.0, q.w + 2.0, q.h + 2.0), 2.0, 1.0, if self.visible() { 0xffe53935 } else { p.ln });
        // starea
        let vis = self.visible();
        let g = self.ui.ease(id("dot"), vis as u8 as f32, 220.0);
        let (dx, dy) = (bar.x + 15.0, bar.y + 24.0);
        if g > 0.0 {
            self.ui.fill(&rect(dx - 9.0, dy - 9.0, 18.0, 18.0), 9.0, alpha(0xffe53935, 0.28 * g));
        }
        self.ui.fill(&rect(dx - 5.0, dy - 5.0, 10.0, 10.0), 5.0, mix(0xff555555, 0xffe53935, g));
        let pw = self.ui.btn_w("Proiecție", true, 13.0);
        let (sw, tight) = if bar.w < 390.0 { (36.0, true) } else { (82.0, false) };
        let x = bar.right() - 9.0 - pw;
        let live = self.show.is_some();
        if self.ui.button(id("blive"), rect(x, bar.y + 8.0, pw, 32.0), "Proiecție", Some(Icon::Screen), if live { Kind::On } else { Kind::Plain }, 13.0) {
            self.open_show(false);
        }
        let idle = self.sts.str_or("idleMode", "clock");
        for (i, (l, ic, m)) in [("Ceas", Icon::Clock, "clock"), ("Black", Icon::Moon, "black")].into_iter().enumerate() {
            let q = rect(x - 8.0 - 2.0 * sw + i as f32 * sw, bar.y + 8.0, sw - 1.0, 32.0);
            if self.ui.button(sub(id("idle"), i), q, if tight { "" } else { l }, Some(ic), if idle == m { Kind::On } else { Kind::Plain }, 13.0) {
                self.set(vec![("idleMode", Json::from(m))]);
            }
            self.ui.tip(sub(id("idle"), i), &q, if i == 0 { "Când nu e verset: ceas și widgeturi" } else { "Când nu e verset: ecran negru" });
        }
        let t = if vis { let l = self.st.str_or("label", ""); let t = self.st.str_or("text", "").replace('\n', " / "); if l.is_empty() { t } else { format!("{} — {}", l, t) } } else { "Ascuns".into() };
        self.ui.text(&rect(dx + 14.0, bar.y, x - 16.0 - 2.0 * sw - dx - 14.0, bar.h), &t, &Fonts::inter(400), 13.0, p.mu2, Al::L);
        if nx.h > 0.0 {
            let t = self.next_text().replace('\n', " / ");
            self.ui.text(&rect(nx.x + 12.0, nx.y - 3.0, nx.w - 24.0, nx.h), &t, &Fonts::inter(400), 12.5, p.mu, Al::L);
        }
        if words {
            self.words(hl);
        }
    }
    /// Cuvintele de pe ecran: clic pe unul îl evidențiază în sală.
    fn words(&mut self, r: Rect) {
        let p = self.ui.p;
        self.ui.fill(&rect(r.x, r.y, r.w, 1.0), 0.0, p.ln);
        let st = Fonts::inter(400);
        if !self.visible() {
            return self.ui.text(&rect(r.x + 12.0, r.y + 4.0, r.w - 24.0, 24.0), "Când un text e pe ecran, clic pe un cuvânt de aici îl evidențiază în sală.", &st, 12.5, p.mu, Al::L);
        }
        let t = self.st.str_or("text", "");
        let hl = self.hl();
        let v = rect(r.x + 10.0, r.y + 4.0, r.w - 14.0, r.h - 7.0);
        let mut at = Vec::new();
        let (mut x, mut y) = (0.0, 0.0);
        for w in t.split_whitespace() {
            let ww = self.ui.text_w(w, &st, 13.0) + 5.0;
            if x + ww > v.w - 10.0 && x > 0.0 {
                x = 0.0;
                y += 23.0;
            }
            at.push((w, rect(x, y, ww, 21.0)));
            x += ww;
        }
        let y0 = self.ui.scroll_begin(id("words"), v, y + 23.0);
        let mut hit = None;
        for (i, (w, q)) in at.iter().enumerate() {
            let q = rect(v.x + q.x, y0 + q.y, q.w, q.h);
            let (h, _, c) = self.ui.press(sub(id("word"), i), &q);
            let on = hl.contains(&(i as i64));
            if on || h {
                self.ui.fill(&q, 4.0, if on { p.gd } else { p.el });
            }
            self.ui.text(&rect(q.x + 2.5, q.y, q.w, q.h), w, &st, 13.0, if on { 0xff1b1205 } else { p.tx }, Al::L);
            if c {
                hit = Some(i as i64);
            }
        }
        self.ui.scroll_end();
        if let Some(i) = hit {
            let s = self.ui.mods.shift;
            self.toggle_word(i, s);
        }
    }
    fn p_thm(&mut self, r: Rect) {
        let p = self.ui.p;
        let (hd, b) = self.frame(r, "Teme și fundaluri");
        let idle = self.pf.t("bgTarget") == "idle";
        match self.heads(hd, id("th"), &[("Afișare", None, !idle, "Fundalul folosit când se afișează un verset"), ("Idle", None, idle, "Fundalul folosit când nu e afișat nimic"), ("Mai multe", None, false, "Toate setările fundalului")]) {
            Some(2) => self.open_tab("Fundal"),
            Some(i) => self.pref("bgTarget", Json::from(if i == 1 { "idle" } else { "main" })),
            None => {}
        }
        let v = rect(b.x + 4.0, b.y + 4.0, b.w - 8.0, b.h - 8.0);
        let files: Vec<String> = self.media.iter().filter(|m| !super::settings::is_font(m)).cloned().collect();
        let n = ((v.w - 4.0) / 102.0).floor().max(1.0);
        let w = (v.w - 14.0 - 8.0 * (n - 1.0)) / n;
        let total = PRE.len() + files.len() + 1;
        let y0 = self.ui.scroll_begin(id("thm"), v, (total as f32 / n).ceil() * 64.0 + 8.0);
        let at = |i: usize| rect(v.x + 6.0 + (i % n as usize) as f32 * (w + 8.0), y0 + 6.0 + (i / n as usize) as f32 * 64.0, w, 56.0);
        let mut go: Option<usize> = None;
        for i in 0..PRE.len() {
            if self.tile(sub(id("tile"), i), at(i), i) {
                go = Some(i);
            }
        }
        let pre = if idle { "i" } else { "" };
        let cur = if self.sts.str_or(&format!("{}bgType", pre), "") == "media" { self.sts.str_or(&format!("{}media", pre), "") } else { String::new() };
        let mut pick = None;
        for (j, f) in files.iter().enumerate() {
            let q = at(PRE.len() + j);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("mtile"), j);
            let (h, _, c) = self.ui.press(k, &q);
            let t = self.ui.ease(sub(k, 1), h as u8 as f32, 150.0);
            self.ui.fill(&q, 9.0, 0xff16213a);
            if let Some(im) = self.thumb(f) {
                let (iw, ih) = (im.w as f32 / self.ui.scale, im.h as f32 / self.ui.scale);
                self.ui.clipped(&q, |u| u.image(&im, q.x + (q.w - iw) / 2.0, q.y + (q.h - ih) / 2.0, 1.0));
            }
            let vid = super::back::is_video(f);
            if vid || self.thumbs.get(f).map(|t| t.is_none()).unwrap_or(true) {
                self.ui.text(&rect(q.x + 7.0, q.bottom() - 22.0, q.w - 12.0, 18.0), f, &Fonts::inter(500), 11.0, 0xffffffff, Al::L);
            }
            if vid {
                self.ui.icon(Icon::Play, q.right() - 13.0, q.y + 13.0, 12.0, 0xffffffff);
            }
            let on = *f == cur;
            self.ui.line(&rect(q.x - 1.0, q.y - 1.0, q.w + 2.0, q.h + 2.0), 4.0, if on || t > 0.0 { 2.0 } else { 1.0 }, if on { p.ac } else { mix(p.pn, p.gd, t) });
            self.ui.tip(k, &q, f);
            if c {
                pick = Some(f.clone());
            }
        }
        let q = at(total - 1);
        if self.ui.button(id("madd"), q, "Adaugă", Some(Icon::Plus), Kind::Ghost, 12.0) {
            self.pick("Alege o imagine sau un video", super::dialogs::MEDIA, false, false, |p, v| p.upload(v[0].clone(), |p, n| p.set_background(&n)));
        }
        self.ui.scroll_end();
        if let Some(i) = go {
            self.use_preset(i);
        }
        if let Some(f) = pick {
            self.set_background(&f);
        }
    }
    fn check_row(&mut self, r: Rect, key: Id, l: &str, v: bool) -> bool {
        let p = self.ui.p;
        let (h, _, c) = self.ui.press(key, &r);
        self.ui.text(&rect(r.x, r.y, r.w - 30.0, r.h), l, &Fonts::inter(400), 13.5, p.tx, Al::L);
        let t = self.ui.ease(sub(key, 1), v as u8 as f32, 130.0);
        let q = rect(r.right() - 19.0, r.y + (r.h - 18.0) / 2.0, 18.0, 18.0);
        self.ui.fill(&q, 5.0, mix(p.inp, p.ac, t));
        self.ui.line(&q, 5.0, 1.0, if v || h { p.ac } else { p.elb });
        if t > 0.0 {
            self.ui.icon(Icon::Check, q.x + 9.0, q.y + 9.0, 13.0, alpha(0xffffffff, t));
        }
        c
    }
    fn p_srch(&mut self, r: Rect) {
        let p = self.ui.p;
        let (_, b) = self.frame(r, "Căutare");
        let y0 = self.ui.scroll_begin(id("srch"), b, 203.0);
        let mut f = rect(b.x + 12.0, y0 + 9.0, b.w - 24.0, 400.0);
        let i = f.top(33.0);
        self.ui.input(id("sq"), i, &mut self.sq, "cuvinte…", 13.5);
        let mut go = None;
        if self.ui.enter == id("sq") {
            self.ui.hit("Enter");
            go = Some(false);
        }
        f.top(6.0);
        let q = f.top(32.0);
        self.ui.text(&q, "Interval", &Fonts::inter(400), 13.5, p.tx, Al::L);
        let items: Vec<String> = ["Biblia", "V. Testament", "N. Testament", "Cartea curentă"].iter().map(|s| s.to_string()).collect();
        let w = (q.w - 62.0).min(160.0);
        if let Some(i) = self.ui.select(id("sr"), rect(q.right() - w, q.y + 1.0, w, 30.0), &items, self.sr) {
            self.sr = i;
        }
        for (i, l) in ["Cu diacritice", "Cuvinte întregi", "Wildcards * ?"].into_iter().enumerate() {
            let q = f.top(25.0);
            if self.check_row(q, sub(id("sopt"), i), l, self.sopt[i]) {
                self.sopt[i] = !self.sopt[i];
            }
        }
        f.top(9.0);
        let q = f.top(34.0);
        let w = (q.w - 6.0) / 2.0;
        if self.ui.button(id("bs"), rect(q.x, q.y, w, q.h), "Caută", None, Kind::Go, 13.0) {
            go = Some(false);
        }
        let a = rect(q.x + w + 6.0, q.y, w, q.h);
        if self.ui.button(id("ba"), a, "Aproximativ", None, Kind::Plain, if w < 100.0 { 12.0 } else { 13.0 }) {
            go = Some(true);
        }
        self.ui.tip(id("ba"), &a, "Găsește versetul chiar dacă nu ții minte cuvintele exact");
        self.ui.scroll_end();
        if let Some(a) = go {
            self.search(a);
        }
    }
    /// Rânduri simple, cu derulare. `f` desenează conținutul și spune ce s-a apăsat.
    fn list_row(&mut self, key: Id, q: Rect, on: bool) -> (bool, bool) {
        let p = self.ui.p;
        let (h, _, c) = self.ui.press(key, &q);
        let t = self.ui.ease(sub(key, 1), h as u8 as f32, 110.0);
        if on { self.ui.fill(&q, 7.0, p.ac) } else if t > 0.0 { self.ui.fill(&q, 7.0, alpha(p.el, t)) }
        (h, c)
    }
    fn p_hist(&mut self, r: Rect) {
        let p = self.ui.p;
        let (hd, b) = self.frame(r, "Istoric");
        let j = self.journal.as_ref().map(|j| format!("{} cap.", j.1.len()));
        match self.heads(hd, id("hh"), &[(j.as_deref().unwrap_or("Capitole"), Some(if j.is_some() { Icon::Record } else { Icon::Timer }), j.is_some(), "Notează orele la care apar versetele și face capitole pentru video"), ("Șterge", None, false, "Șterge istoricul sesiunii")]) {
            Some(0) => self.chapters_dialog(),
            Some(_) => { self.eng.post("/api/history/clear", &Json::obj()); self.hist.clear(); self.say("Istoricul a fost șters.") }
            None => {}
        }
        let v = rect(b.x + 4.0, b.y + 3.0, b.w - 6.0, b.h - 6.0);
        if self.hist.is_empty() {
            return self.note(v, "Ce proiectezi apare aici, până închizi aplicația.");
        }
        let y = self.ui.scroll_begin(id("hist"), v, self.hist.len() as f32 * 30.0);
        let mut go = None;
        for i in 0..self.hist.len() {
            let q = rect(v.x, y + i as f32 * 30.0, v.w - 8.0, 30.0);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("hr"), i);
            let (_, c) = self.list_row(k, q, false);
            let h = &self.hist[i];
            let l = format!("{}{}", if h.song { "♪ " } else { "" }, if h.label.is_empty() { h.text.lines().next().unwrap_or("") } else { &h.label });
            let t = h.text.clone();
            self.ui.text(&rect(q.x + 10.0, q.y, q.w - 14.0, q.h), &l, &Fonts::inter(400), 13.0, p.tx, Al::L);
            self.ui.tip(k, &q, &t);
            if c {
                go = Some(i);
            }
        }
        self.ui.scroll_end();
        if let Some(i) = go {
            let s = self.hist[i].clone();
            self.project(&s);
        }
    }
    fn chapters_dialog(&mut self) {
        use super::dialogs::{btn, Dlg, Modal};
        let l = match &self.journal {
            None => { self.journal = Some((std::time::Instant::now(), Vec::new())); return self.say("Transmisie pornită: apasă din nou la final pentru capitolele video") }
            Some((_, l)) => Panel::chapters(l),
        };
        let t = l.clone();
        self.modal(Modal::Dlg(Dlg { title: "Capitole pentru video".into(), body: "Lipește-le în descrierea transmisiei; YouTube le transformă în capitole.".into(), pre: l, btns: vec![btn("Închide", Kind::Plain), btn("Încheie transmisia", Kind::Stop), btn("Copiază", Kind::Go)], then: Some(Box::new(move |p, (b, _)| match b { Some(2) => { p.ui.copy = Some(t); p.say("Capitole copiate") } Some(1) => p.journal = None, _ => {} })), ..Default::default() }));
    }
    fn p_prog(&mut self, r: Rect) {
        let p = self.ui.p;
        let (_, mut b) = self.frame(r, "Program");
        let foot = b.low(46.0);
        self.ui.fill(&rect(foot.x, foot.y, foot.w, 1.0), 0.0, p.ln);
        let w = (foot.w - 16.0 - 15.0) / 4.0;
        for (i, l) in ["Adaugă", "Golește", "Deschide", "Salvează"].into_iter().enumerate() {
            if self.ui.button(sub(id("pb"), i), rect(foot.x + 8.0 + i as f32 * (w + 5.0), foot.y + 8.0, w, 31.0), l, None, Kind::Plain, if w < 62.0 { 11.0 } else { 12.5 }) {
                match i {
                    0 => self.act("addProg"),
                    1 => { self.prog.clear(); self.prog_i = -1; self.save_prog() }
                    2 => self.open_named(),
                    _ => self.save_named(),
                }
            }
        }
        let v = rect(b.x + 4.0, b.y + 3.0, b.w - 6.0, b.h - 6.0);
        if self.prog.is_empty() {
            return self.note(v, "Adaugă versete și texte cu +, apoi trage-le în ordinea dorită.");
        }
        let n = self.prog.len();
        let y = self.ui.scroll_begin(id("prog"), v, n as f32 * 31.0);
        let (mut go, mut del) = (None, None);
        let mv = if let Some(super::editor::Drag::Prog(i)) = self.drag { Some(i) } else { None };
        let slot = (((self.ui.mouse.1 - y) / 31.0).round().max(0.0) as usize).min(n);
        for i in 0..n {
            let q = rect(v.x, y + i as f32 * 31.0, v.w - 8.0, 30.0);
            if !self.ui.visible(&q) {
                continue;
            }
            let k = sub(id("pr"), i);
            let xb = rect(q.right() - 28.0, q.y + 4.0, 24.0, 22.0);
            let x = self.ui.button(sub(k, 2), xb, "", Some(Icon::Close), Kind::Ghost, 10.5);
            let (h, held, c) = self.ui.press(k, &q);
            let on = i as i32 == self.prog_i;
            let t = self.ui.ease(sub(k, 1), h as u8 as f32, 110.0);
            if on { self.ui.fill(&q, 7.0, p.ac) } else if t > 0.0 { self.ui.fill(&q, 7.0, alpha(p.el, t)) }
            if h || on {
                self.ui.icon(Icon::Close, xb.x + 12.0, xb.y + 11.0, 11.0, if on { 0xffffffff } else { p.mu });
            }
            let s = &self.prog[i];
            let (l, tip) = (format!("{}{}", if s.song || !s.tid.is_empty() { "♪ " } else { "" }, s.label), s.text.clone());
            let c1 = if on { 0xffffffff } else { p.tx };
            self.ui.text(&rect(q.x + 10.0, q.y, q.w - 42.0, q.h), &l, &Fonts::inter(400), 13.0, if mv == Some(i) { alpha(c1, 0.4) } else { c1 }, Al::L);
            if mv.is_none() {
                self.ui.tip(k, &q, &tip);
            }
            if held && mv.is_none() && (self.ui.mouse.1 - self.ui.grab.1).abs() > 6.0 {
                self.drag = Some(super::editor::Drag::Prog(i));
            }
            if x { del = Some(i) } else if c && mv.is_none() { go = Some(i) }
        }
        if mv.is_some() {
            self.ui.cursor = super::plat::Cursor::Move;
            self.ui.fill(&rect(v.x + 4.0, y + slot as f32 * 31.0 - 1.5, v.w - 16.0, 2.5), 1.0, p.gd);
        }
        self.ui.scroll_end();
        if let Some(i) = mv {
            if !self.ui.down {
                self.drag = None;
                if slot != i && slot != i + 1 {
                    let s = self.prog.remove(i);
                    self.prog.insert(if slot > i { slot - 1 } else { slot }, s);
                    self.prog_i = -1;
                    self.save_prog();
                }
            }
        }
        if let Some(i) = del {
            self.prog.remove(i);
            if self.prog_i >= i as i32 {
                self.prog_i -= 1;
            }
            self.save_prog();
        } else if let Some(i) = go {
            self.run_prog(i);
        }
    }
    fn p_txt(&mut self, r: Rect) {
        let p = self.ui.p;
        let (hd, mut b) = self.frame(r, "Cântări");
        match self.heads(hd, id("xh"), &[("Importă", None, false, "Importă un folder cu cântări sau câteva fișiere (.txt, PowerPoint)"), ("Nou", Some(Icon::Plus), false, "Scrie o cântare sau un anunț")]) {
            Some(0) => self.import_dialog(),
            Some(_) => self.edit_song(""),
            None => {}
        }
        let i = b.top(44.0);
        let n = self.songs.len();
        let hint = if n > 1 { format!("Caută în {} titluri și versuri…", thousands(n)) } else { "Caută în titluri și versuri…".into() };
        if self.ui.input(id("tf"), rect(i.x + 8.0, i.y + 8.0, i.w - 16.0, 32.0), &mut self.tf, &hint, 13.5) {
            self.filter_songs();
            self.ui.scroll_top(id("songs"));
        }
        if self.ui.enter == id("tf") {
            if let Some(i) = self.song_view.first().map(|i| self.songs[*i].id.clone()) {
                self.ui.hit("Enter");
                self.open_song(&i, false);
            }
        }
        if !self.song_dirs.is_empty() {
            let q = b.top(38.0);
            let mut items = vec![format!("Toate folderele ({})", thousands(n))];
            items.extend(self.song_dirs.iter().map(|d| format!("{} ({})", d.0, thousands(d.1))));
            let cur = self.song_dirs.iter().position(|d| d.0 == self.song_dir).map(|i| i + 1).unwrap_or(0);
            if let Some(i) = self.ui.select(id("tdir"), rect(q.x + 8.0, q.y + 4.0, q.w - 16.0, 30.0), &items, cur) {
                self.song_dir = if i == 0 { String::new() } else { self.song_dirs[i - 1].0.clone() };
                self.filter_songs();
                self.ui.scroll_top(id("songs"));
            }
        }
        let v = rect(b.x + 4.0, b.y + 3.0, b.w - 6.0, b.h - 6.0);
        if self.song_view.is_empty() {
            return self.note(v, if n > 0 { "Nimic găsit." } else { "Adaugă o cântare cu „Nou” sau importă tot folderul cu „Importă”. Poți și să tragi folderul aici." });
        }
        let rh = 33.0;
        let total = self.song_view.len();
        let y = self.ui.scroll_begin(id("songs"), v, total as f32 * rh);
        let first = ((v.y - y) / rh).max(0.0) as usize;
        let (mut go, mut add, mut edit) = (None, None, None);
        for i in first..total.min(first + (v.h / rh) as usize + 2) {
            let q = rect(v.x, y + i as f32 * rh, v.w - 8.0, rh - 1.0);
            let (sid, title, dir) = { let s = &self.songs[self.song_view[i]]; (s.id.clone(), s.title.clone(), s.dir.clone()) };
            let k = sub(id("song"), i);
            let (ra, re) = (rect(q.right() - 60.0, q.y + 5.0, 26.0, 22.0), rect(q.right() - 31.0, q.y + 5.0, 26.0, 22.0));
            let a = self.ui.button(sub(k, 2), ra, "", Some(Icon::Plus), Kind::Ghost, 11.0);
            let e = self.ui.button(sub(k, 3), re, "", Some(Icon::Pencil), Kind::Ghost, 11.0);
            let on = sid == self.song_sel;
            let (h, _, c) = self.ui.press(k, &q);
            let t = self.ui.ease(sub(k, 1), h as u8 as f32, 110.0);
            if on { self.ui.fill(&q, 7.0, p.ac) } else if t > 0.0 { self.ui.fill(&q, 7.0, alpha(p.el, t)) }
            for (r, ic) in [(ra, Icon::Plus), (re, Icon::Pencil)] {
                let hot = self.ui.hover(&r);
                self.ui.fill(&r, 6.0, if hot { p.elh } else if on { mix(p.ac, 0xff000000, 0.25) } else { p.el });
                self.ui.line(&r, 6.0, 1.0, if on { mix(p.ac, 0xffffffff, 0.2) } else { p.elb });
                self.ui.icon(ic, r.x + 13.0, r.y + 11.0, 11.5, if on { 0xffffffff } else { p.tx });
            }
            self.ui.text(&rect(q.x + 10.0, q.y, q.w - 76.0, q.h), &title, &Fonts::inter(if on { 600 } else { 400 }), 13.0, if on { 0xffffffff } else { p.tx }, Al::L);
            self.ui.tip(k, &rect(q.x, q.y, q.w - 64.0, q.h), &if dir.is_empty() { title.clone() } else { format!("{} · {}", title, dir) });
            if a { add = Some(self.song_view[i]) } else if e { edit = Some(sid) } else if c { go = Some(sid) }
        }
        self.ui.scroll_end();
        if let Some(i) = add {
            let s = self.songs[i].clone();
            if let Some(f) = super::songs::slides(&s.body).into_iter().next() {
                self.add_prog(Shot { label: s.title, text: f.text, song: true, tid: s.id, rf: None });
            }
        }
        if let Some(s) = edit {
            self.edit_song(&s);
        }
        if let Some(s) = go {
            self.open_song(&s, false);
        }
    }
    fn p_auto(&mut self, r: Rect) {
        let p = self.ui.p;
        let (_, b) = self.frame(r, "AutoPlay");
        let y0 = self.ui.scroll_begin(id("auto"), b, 202.0);
        let mut f = rect(b.x + 12.0, y0 + 8.0, b.w - 24.0, 400.0);
        let q = f.top(34.0);
        self.ui.text(&q, "Durată (secunde)", &Fonts::inter(400), 13.5, p.tx, Al::L);
        let mut s = format!("{}", self.pf.n("apDur"));
        let i = rect(q.right() - 70.0, q.y + 1.0, 70.0, 31.0);
        let d = if self.ui.hover(&i) && self.ui.wheel_for(id("apd")) { -self.ui.wheel.1 } else { 0.0 };
        if d != 0.0 {
            self.ui.wheel.1 = 0.0;
            let v = (self.pf.n("apDur") + d).clamp(1.0, 3600.0);
            self.pref("apDur", Json::Num(v as f64));
        } else if self.ui.input(id("apd"), i, &mut s, "8", 13.5) {
            let v: f64 = s.chars().filter(|c| c.is_ascii_digit()).take(4).collect::<String>().parse().unwrap_or(0.0);
            self.pref("apDur", Json::Num(v));
        }
        for (k, l) in [("apLoop", "Buclă continuă"), ("apShuf", "Amestecă versetele")] {
            let q = f.top(25.0);
            let v = self.pf.on(k);
            if self.check_row(q, id(k), l, v) {
                self.pref(k, Json::Bool(!v));
            }
        }
        let q = f.top(34.0);
        self.ui.text(&rect(q.x, q.y, q.w * 0.5, q.h), "Stil tranziție", &Fonts::inter(400), 13.5, p.tx, Al::L);
        let items: Vec<String> = super::settings::TRANS.iter().map(|t| t.1.to_string()).collect();
        let cur = self.sts.str_or("transition", "fade");
        let w = (q.w * 0.5).min(140.0);
        if let Some(i) = self.ui.select(id("aptr"), rect(q.right() - w, q.y + 2.0, w, 30.0), &items, super::settings::TRANS.iter().position(|t| t.0 == cur).unwrap_or(0)) {
            self.set(vec![("transition", Json::from(super::settings::TRANS[i].0))]);
        }
        let q = f.top(32.0);
        self.ui.text(&rect(q.x, q.y, q.w * 0.5, q.h), "Tranziție (ms)", &Fonts::inter(400), 13.5, p.tx, Al::L);
        let v = self.sts.get("fade").and_then(|f| f.as_i64()).unwrap_or(500) as f32;
        if let Some(n) = self.ui.slider(id("apf"), rect(q.right() - w, q.y + 3.0, w, 26.0), v, 0.0, 2000.0, 50.0) {
            self.set(vec![("fade", Json::Num(n as f64))]);
        }
        f.top(4.0);
        let q = f.top(35.0);
        let on = self.ap.on;
        if self.ui.button(id("app"), q, if on { "Stop" } else { "Play" }, Some(if on { Icon::Stop } else { Icon::Play }), if on { Kind::Stop } else { Kind::Go }, 13.5) {
            self.act("autoplay");
        }
        self.ui.scroll_end();
    }
}
