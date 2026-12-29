//! Fereastra de instalare și cea de dezinstalare: aceeași înfățișare ca aplicația, desenată de aceeași mână.
use super::app::trace;
use super::font::Fonts;
use super::gfx::*;
use super::icons::Icon;
use super::plat::*;
use super::sys::Display;
use super::theme::THEMES;
use super::ui::{id, Al, Kind, Ui};
use crate::install::{self, Old, Plan};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(PartialEq)]
enum St {
    Ask,
    Work,
    /// Gata: unde este programul și dacă o versiune veche a rămas deschisă.
    Done(PathBuf, bool),
    Fail(String),
}
struct Setup {
    ui: Ui,
    logo: Arc<Image>,
    remove: bool,
    old: Option<Old>,
    dir: String,
    desktop: bool,
    st: St,
    jobs: (Sender<St>, Receiver<St>),
    wake: super::sys::Waker,
    quit: bool,
}
const W: f32 = 580.0;
const H: f32 = 406.0;

/// Deschide fereastra și așteaptă până când omul termină. `dir`: folderul cerut în linia de comandă.
pub fn run(remove: bool, dir: Option<PathBuf>) -> Result<(), String> {
    let mut d = Display::open()?;
    let icon = crate::files::embedded("assets/icon.png").and_then(|d| super::img::decode(d).ok()).unwrap_or_default().scaled(128, 128);
    let k = d.scale;
    let dove = super::img::decode(include_bytes!("../../assets/dove.png")).unwrap_or_default();
    let m = d.monitors();
    let m = m.iter().find(|m| m.primary).or(m.first()).copied().ok_or("niciun ecran")?;
    let (w, h) = ((W * k) as usize, (H * k) as usize);
    let title = if remove { "Dezinstalare Scriptora" } else { "Instalare Scriptora" };
    let win = d.window(&WinOpt { title, x: Some((m.x + (m.w - w as i32) / 2, m.y + (m.h - h as i32) / 2)), w, h, full: false, max: false, min: (w, h), icon: Some(&icon) });
    let old = install::installed();
    let mut s = Setup {
        logo: Arc::new(dove.scaled((78.0 * k * dove.w as f32 / dove.h.max(1) as f32) as usize, (78.0 * k) as usize)),
        remove,
        dir: dir.or(old.as_ref().map(|o| o.dir.clone())).unwrap_or_else(install::default_dir).display().to_string(),
        desktop: old.is_none() || install::on_desktop(),
        st: if remove && old.is_none() { St::Fail("Scriptora nu este instalată.".into()) } else { St::Ask },
        old,
        ui: Ui::new(k),
        jobs: channel(),
        wake: d.waker(),
        quit: false,
    };
    s.ui.p = THEMES[0].pal();
    let (mut f, mut size, mut all) = (Frame::default(), (0, 0), true);
    let step = Duration::from_micros(8300);
    let mut last = Instant::now() - step;
    while !s.quit {
        let now = Instant::now();
        let due = s.ui.again.map(|t| t.max(last + step)).unwrap_or(now + Duration::from_millis(500)).min(now + Duration::from_millis(500));
        for (_, e) in d.poll(due.saturating_duration_since(now))? {
            match e {
                Ev::Resize(a, b) => (size, all) = ((a, b), true),
                Ev::Expose => all = true,
                // cât timp se copiază, fereastra nu se închide la jumătate
                Ev::Close => s.quit = s.st != St::Work,
                e => s.ui.event(e),
            }
        }
        if let Ok(st) = s.jobs.1.try_recv() {
            s.st = st;
            s.ui.wake(0);
        }
        if size.0 == 0 {
            size = d.size(win);
        }
        let now = Instant::now();
        if !(all || s.ui.again.map(|t| now >= t).unwrap_or(false)) {
            continue;
        }
        last = now;
        f.resize(size.0, size.1);
        s.ui.begin(size.0, size.1);
        s.draw();
        let r = s.ui.end(&mut f, all);
        if !r.is_empty() {
            d.present(win, &f, &r);
        }
        all = false;
        d.cursor(win, s.ui.cursor);
        if let Some(t) = s.ui.copy.take() {
            d.copy(&t);
        }
        if std::mem::take(&mut s.ui.want_paste) {
            d.paste(win);
        }
        trace(&s.ui);
    }
    d.close(win);
    Ok(())
}
impl Setup {
    fn start(&mut self) {
        self.st = St::Work;
        let (tx, wake, remove) = (self.jobs.0.clone(), self.wake.clone(), self.remove);
        let plan = Plan { dir: PathBuf::from(self.dir.trim()), desktop: self.desktop };
        std::thread::spawn(move || {
            let t = Instant::now();
            let r = if remove { install::remove().map(|_| (PathBuf::new(), false)) } else { install::install(&plan) };
            // copierea durează o clipă; bara trebuie totuși văzută
            std::thread::sleep(Duration::from_millis(650).saturating_sub(t.elapsed()));
            let _ = tx.send(match r { Ok((p, still)) => St::Done(p, still), Err(e) => St::Fail(e) });
            wake.wake();
        });
    }
    fn draw(&mut self) {
        let (w, h) = (self.ui.w, self.ui.h);
        let p = self.ui.p;
        let u = &mut self.ui;
        u.fill(&rect(0.0, 0.0, w, h), 0.0, p.bg);
        u.glow(w / 2.0, 40.0, 420.0, 260.0, p.glow);
        // totul stă într-o coloană în mijloc, oricât de mare e fereastra
        let mut a = rect((w - W) / 2.0 + 40.0, ((h - H) / 2.0).max(0.0), W - 80.0, H);
        let born = u.appear(id("logo"), 500.0);
        let lw = self.logo.w as f32 / u.scale;
        u.glow(w / 2.0, a.y + 67.0, 120.0, 90.0, alpha(p.ac, 0.22 * born));
        u.image(&self.logo, (w - lw) / 2.0, a.y + 28.0 + (1.0 - born) * 10.0, born);
        a.top(116.0);
        let (big, mid) = (Fonts::inter(600), Fonts::inter(400));
        let update = !self.remove && self.old.is_some();
        let title = match (&self.st, self.remove) {
            (St::Fail(_), _) => "Nu a mers".to_string(),
            (St::Done(..), false) => "Scriptora este instalată".into(),
            (St::Done(..), true) => "Scriptora a fost scoasă".into(),
            (_, true) => "Dezinstalezi Scriptora?".into(),
            _ => format!("Scriptora {}", crate::VERSION),
        };
        u.text(&a.top(34.0), &title, &big, 23.0, p.tx, Al::C);
        let old = self.old.as_ref().map(|o| o.version.clone()).unwrap_or_default();
        let sub = match (&self.st, self.remove) {
            (St::Fail(_), _) => String::new(),
            (St::Done(_, true), _) => "Versiunea veche e încă deschisă: închide-o, apoi pornește Scriptora din nou.".into(),
            (St::Done(..), true) => format!("Biblia, cântările și setările au rămas în {}", crate::config::data_root().display()),
            (St::Done(..), false) => if cfg!(windows) { "O găsești în meniul Start.".into() } else { "O găsești în meniul de aplicații.".into() },
            (_, true) => "Biblia, cântările și setările rămân pe calculator.".into(),
            _ if update && old == crate::VERSION => "Este deja instalată. O instalez din nou peste ea; datele tale rămân.".into(),
            _ if update && !old.is_empty() => format!("Înlocuiește versiunea {}. Biblia, cântările și setările rămân.", old),
            _ if update => "Înlocuiește versiunea instalată. Biblia, cântările și setările rămân.".into(),
            _ => "Proiecție de versete și cântări. Nu cere parolă de administrator.".into(),
        };
        u.text(&a.top(24.0), &sub, &mid, 13.5, p.mu, Al::C);
        a.top(20.0);
        let foot = rect(a.x, a.y + 134.0, a.w, 42.0);
        match &self.st {
            St::Ask if !self.remove => {
                u.text(&a.top(22.0), "Folder", &mid, 13.0, p.mu, Al::L);
                u.input(id("dir"), a.top(38.0), &mut self.dir, "", 14.0);
                a.top(14.0);
                if cfg!(windows) || u.trace.is_some() {
                    let r = a.top(34.0);
                    let (hot, _, click) = u.press(id("desk"), &r);
                    u.switch(id("desks"), r.x, r.y + 5.0, self.desktop, hot);
                    u.text(&rect(r.x + 54.0, r.y, r.w - 54.0, r.h), "Scurtătură pe desktop", &mid, 14.0, p.tx, Al::L);
                    if click {
                        self.desktop = !self.desktop;
                    }
                }
            }
            St::Work => {
                // nu se știe cât mai durează, deci bara doar arată că lucrează
                let bar = rect(a.x + 90.0, a.y + 50.0, a.w - 180.0, 6.0);
                let t = (u.now - u.t0).as_secs_f32() * 1.1 % 1.0;
                u.fill(&bar, 3.0, p.el);
                let x = -0.35 + 1.35 * t;
                let (l, r) = (x.max(0.0), (x + 0.35).min(1.0));
                u.fill(&rect(bar.x + bar.w * l, bar.y, bar.w * (r - l), bar.h), 3.0, p.ac);
                u.text(&rect(a.x, a.y + 66.0, a.w, 24.0), if self.remove { "Se dezinstalează…" } else { "Se instalează…" }, &mid, 13.5, p.mu, Al::C);
                u.wake(0);
            }
            St::Done(exe, _) => {
                let t = u.appear(id("done"), 420.0);
                let r = 24.0 * (0.6 + 0.4 * t);
                u.fill(&rect(w / 2.0 - r, a.y + 28.0 - r, r * 2.0, r * 2.0), r, alpha(0xff1f6f3f, t));
                u.icon(Icon::Check, w / 2.0, a.y + 28.0, 26.0, alpha(0xffffffff, t));
                if !self.remove {
                    let s = exe.display().to_string();
                    u.text(&rect(a.x, a.y + 66.0, a.w, 24.0), &s, &mid, 12.5, p.mu, Al::C);
                }
            }
            St::Fail(e) => {
                let r = rect(a.x, a.y, a.w, 96.0);
                u.fill(&r, 12.0, p.card);
                u.line(&r, 12.0, 1.0, 0xff7a2330);
                let q = u.para(e, &mid, 14.0, r.w - 32.0, 1.4);
                u.draw_para(r.x + 16.0, r.y + 14.0, r.w - 32.0, e, &q, &mid, 14.0, p.tx, Al::L);
                u.note(&r, e);
            }
            St::Ask => {}
        }
        // butoanele: cel important în dreapta; Enter îl apasă, Esc închide
        let (enter, esc) = (u.hit("Enter") || u.enter == id("dir"), u.hit("Escape"));
        let (r, l) = (rect(foot.right() - 190.0, foot.y, 190.0, foot.h), rect(foot.right() - 190.0 - 10.0 - 120.0, foot.y, 120.0, foot.h));
        match &self.st {
            St::Ask => {
                let (name, ic, kind) = if self.remove { ("Dezinstalează", Icon::Trash, Kind::Stop) } else if update { ("Actualizează", Icon::Refresh, Kind::On) } else { ("Instalează", Icon::Down, Kind::On) };
                let ok = self.remove || !self.dir.trim().is_empty();
                let go = u.button_en(id("go"), r, name, Some(ic), kind, 15.0, ok) || enter && ok;
                self.quit |= u.button(id("no"), l, "Renunță", None, Kind::Ghost, 14.0) || esc;
                if go {
                    self.start();
                }
            }
            St::Work => {}
            St::Done(exe, still) if !self.remove && !still => {
                let exe = exe.clone();
                let go = u.button(id("open"), r, "Deschide Scriptora", Some(Icon::Play), Kind::Go, 14.5) || enter;
                self.quit |= u.button(id("bye"), l, "Închide", None, Kind::Ghost, 14.0) || esc;
                if go {
                    match install::launch(&exe) {
                        Ok(()) => self.quit = true,
                        Err(e) => self.st = St::Fail(e),
                    }
                }
            }
            St::Done(..) => self.quit |= u.button(id("bye"), r, "Închide", None, Kind::On, 14.5) || enter || esc,
            St::Fail(_) => {
                let again = !self.remove || self.old.is_some();
                if again && u.button(id("again"), r, "Încearcă din nou", Some(Icon::Refresh), Kind::On, 14.5) {
                    self.st = St::Ask;
                    u.wake(0);
                }
                self.quit |= u.button(id("bye"), if again { l } else { r }, "Închide", None, Kind::Ghost, 14.0) || esc;
            }
        }
    }
}
