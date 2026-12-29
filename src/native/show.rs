//! Fereastra de proiecție: merge pe firul ei, deci nimic din panou nu o poate încetini.
use super::engine::Eng;
use super::font::Fonts;
use super::gfx::{Frame, Image};
use super::live::Live;
use super::plat::*;
use super::sys::{Display, Waker};
use crate::json::Json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub enum Say {
    State(Arc<Json>),
    Transition,
    Raise,
    /// Ecranele s-au schimbat (proiector scos sau conectat): locul nou.
    Put(Place),
    Close,
}
pub enum Hear {
    Key(String, String, Mods),
    Note(String),
    Opened,
    Closed,
}
pub struct Show {
    tx: Sender<Say>,
    waker: Waker,
    pub open: Arc<AtomicBool>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub w: usize,
    pub h: usize,
    pub full: bool,
}
/// Proiecția merge pe al doilea ecran; cu un singur ecran, într-o fereastră mai mică, în colțul din dreapta jos.
pub fn place(ms: &[Monitor], panel: (i32, i32)) -> Place {
    let here = ms.iter().position(|m| panel.0 >= m.x && panel.0 < m.x + m.w && panel.1 >= m.y && panel.1 < m.y + m.h).or_else(|| ms.iter().position(|m| m.primary)).unwrap_or(0);
    let same = |a: &Monitor, b: &Monitor| (a.x, a.y) == (b.x, b.y); // ecrane în oglindă
    let other = ms.iter().filter(|m| !same(m, &ms[here])).find(|m| !m.primary).or_else(|| ms.iter().find(|m| !same(m, &ms[here])));
    match other {
        Some(m) => Place { x: m.x, y: m.y, w: m.w as usize, h: m.h as usize, full: true },
        None => {
            let m = ms[here];
            let w = (m.w / 2).clamp(480, 1280).min(m.w);
            let h = w * 9 / 16;
            Place { x: m.x + m.w - w - 16, y: m.y + m.h - h - 48, w: w as usize, h: h as usize, full: false }
        }
    }
}
impl Show {
    pub fn start(eng: Eng, at: Place, st: Arc<Json>, icon: Arc<Image>, out: Sender<Hear>, main: Waker) -> Result<Show, String> {
        let (tx, rx) = channel();
        let (ready_tx, ready) = channel();
        let open = Arc::new(AtomicBool::new(true));
        let o = open.clone();
        std::thread::Builder::new().name("proiecție".into()).spawn(move || {
            let r = Display::open();
            match r {
                Ok(d) => {
                    let _ = ready_tx.send(Ok(d.waker()));
                    if let Err(e) = run(d, eng, at, st, &icon, &rx, &out, &main) {
                        let _ = out.send(Hear::Note(e));
                    }
                }
                Err(e) => { let _ = ready_tx.send(Err(e)); }
            }
            o.store(false, Ordering::SeqCst);
            let _ = out.send(Hear::Closed);
            main.wake();
        }).map_err(|e| e.to_string())?;
        let waker = ready.recv_timeout(Duration::from_secs(10)).map_err(|_| "Fereastra de proiecție nu a pornit.".to_string())??;
        Ok(Show { tx, waker, open })
    }
    pub fn say(&self, s: Say) {
        let _ = self.tx.send(s);
        self.waker.wake();
    }
}
#[allow(clippy::too_many_arguments)]
fn run(mut d: Display, eng: Eng, at: Place, st: Arc<Json>, icon: &Image, rx: &Receiver<Say>, out: &Sender<Hear>, main: &Waker) -> Result<(), String> {
    let media = eng.0.lock().paths.media.clone();
    let mut f = Fonts::new();
    let mut live = Live::new(at.w, at.h, false, media, Box::new(move |q| eng.lookup(q)));
    live.update(st, &mut f);
    let mut fr = Frame::default();
    live.draw(&mut fr, &mut f); // primul cadru e gata înainte să apară fereastra
    let w = d.window(&WinOpt { title: "Scriptora – Proiecție", x: Some((at.x, at.y)), w: at.w, h: at.h, full: at.full, max: false, min: (160, 90), icon: Some(icon) });
    let hz = d.monitors().iter().map(|m| m.hz).fold(30.0, f32::max).clamp(30.0, 240.0);
    let step = Duration::from_secs_f32(1.0 / hz);
    let (mut last, mut moved, mut hidden) = (Instant::now(), Instant::now(), false);
    let mut next = Some(Duration::ZERO);
    let mut expose = true;
    let _ = out.send(Hear::Opened);
    main.wake();
    loop {
        let mut wait = next.unwrap_or(Duration::from_secs(20)).max(step.saturating_sub(last.elapsed()));
        if !hidden {
            wait = wait.min(Duration::from_millis(2050));
        }
        for (_, e) in d.poll(wait)? {
            match e {
                Ev::Close => return Ok(d.close(w)),
                Ev::Resize(a, b) => {
                    live.resize(a, b, &mut f);
                    expose = true;
                }
                Ev::Expose => expose = true,
                Ev::Move(..) => {
                    moved = Instant::now();
                    if hidden {
                        hidden = false;
                        d.cursor(w, Cursor::Arrow);
                    }
                }
                Ev::Down { clicks: 2, btn: 1, .. } => { let on = !d.is_full(w); d.fullscreen(w, on) }
                Ev::Key { name, text, mods } => {
                    if mods == Mods::default() && (name == "F" || name == "F11") {
                        let on = !d.is_full(w);
                        d.fullscreen(w, on);
                    } else {
                        let _ = out.send(Hear::Key(name, text, mods));
                        main.wake();
                    }
                }
                _ => {}
            }
        }
        for s in rx.try_iter().collect::<Vec<_>>() {
            match s {
                Say::State(s) => live.update(s, &mut f),
                Say::Transition => live.show_transition(&mut f),
                Say::Raise => d.raise(w),
                Say::Put(p) => { d.put(w, (p.x, p.y), (p.w, p.h), p.full); expose = true }
                Say::Close => return Ok(d.close(w)),
            }
        }
        if !hidden && moved.elapsed() > Duration::from_secs(2) {
            hidden = true;
            d.cursor(w, Cursor::None);
        }
        d.awake(true);
        if last.elapsed() + Duration::from_micros(700) < step && !expose {
            next = Some(step.saturating_sub(last.elapsed()));
            continue;
        }
        let r = live.draw(&mut fr, &mut f);
        if expose {
            d.present(w, &fr, &[[0, 0, fr.w as i32, fr.h as i32]]);
        } else if !r.dirty.is_empty() {
            d.present(w, &fr, &r.dirty);
        }
        last = Instant::now();
        expose = false;
        next = r.next;
        if let Some(n) = live.note.take() {
            let _ = out.send(Hear::Note(n));
            main.wake();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn where_to_project() {
        let m = |x, w, h, primary| Monitor { x, y: 0, w, h, primary, hz: 60.0 };
        assert_eq!(place(&[m(0, 1920, 1080, true), m(1920, 1280, 720, false)], (10, 10)), Place { x: 1920, y: 0, w: 1280, h: 720, full: true });
        assert_eq!(place(&[m(0, 1920, 1080, true), m(1920, 1280, 720, false)], (2000, 10)).x, 0);
        let one = place(&[m(0, 1920, 1080, true)], (0, 0));
        assert!(!one.full && one.w == 960 && one.h == 540 && one.x + 960 < 1920);
        assert!(!place(&[m(0, 1920, 1080, true), m(0, 1920, 1080, false)], (0, 0)).full, "oglindă");
    }
}
