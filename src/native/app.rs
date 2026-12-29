//! Pornirea ferestrei native și bucla ei: evenimente, desen, trimiterea pe ecran.
use super::engine::Eng;
use super::gfx::Frame;
use super::panel::Panel;
use super::plat::Ev;
use super::splash::Splash;
use super::sys::Display;
use crate::state::App;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Dimensiunea ferestrei poate fi cerută prin SCRIPTORA_SIZE=1500x900 (teste).
fn asked() -> Option<(usize, usize)> {
    let s = std::env::var("SCRIPTORA_SIZE").ok()?;
    let (a, b) = s.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}
/// Pentru teste: textele desenate și locul lor, în fișierul din SCRIPTORA_TRACE.
pub fn trace(ui: &super::ui::Ui) {
    if let (Some(t), Some(f)) = (&ui.trace, std::env::var_os("SCRIPTORA_TRACE")) {
        let k = ui.scale;
        let s: String = t.iter().map(|(l, r, s)| format!("{} {:.0} {:.0} {:.0} {:.0} {}\n", l, r.x * k, r.y * k, r.w * k, r.h * k, s.replace('\n', "⏎"))).collect();
        let f = std::path::PathBuf::from(f);
        let _ = std::fs::write(f.with_extension("tmp"), s).and_then(|_| std::fs::rename(f.with_extension("tmp"), &f));
    }
}
/// Animația de pornire: din setări; SCRIPTORA_SPLASH=0/1 are întâietate (testele merg fără ea).
fn splash(p: &mut Panel) -> Option<Splash> {
    let want = match std::env::var("SCRIPTORA_SPLASH").as_deref() { Ok("0") => false, Ok(_) => true, _ => p.ui.trace.is_none() && p.pf.on("splash") && p.ui.motion > 0.0 };
    let has = p.info.get("hasBible").map(|h| h.truthy()).unwrap_or(false);
    let sub = if has { format!("{} · {} versete", p.info.str_or("name", ""), super::panel::thousands(p.info.get("verses").and_then(|v| v.as_i64()).unwrap_or(0) as usize)) } else { "Bine ai venit".into() };
    let calm = p.ui.motion < 1.0;
    want.then(|| Splash::new(&mut p.ui, &sub, calm))
}
pub fn run(app: Arc<App>, live: bool, mobile: bool, stop: &AtomicBool) -> Result<(), String> {
    let d = Display::open()?;
    let mut p = Panel::new(Eng(app.clone()), d, asked(), mobile);
    app.native.store(true, Ordering::SeqCst);
    let w = p.waker.clone();
    *app.poke.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(move || w.wake()));
    p.listen();
    let (mut f, mut out) = (Frame::default(), Frame::default());
    let mut intro = splash(&mut p);
    let mut warm = false;
    let (mut w, mut h) = (0, 0);
    let step = Duration::from_secs_f32(1.0 / p.d.monitors().iter().map(|m| m.hz).fold(30.0, f32::max).clamp(30.0, 240.0).max(std::env::var("SCRIPTORA_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0)));
    let mut last = Instant::now() - step;
    let (mut all, mut flushed) = (true, Instant::now());
    let log = std::env::var_os("SCRIPTORA_FPS").is_some();
    let (mut frames, mut spent, mut since, mut parts) = (0u32, Duration::ZERO, Instant::now(), [Duration::ZERO; 3]);
    if live || mobile && p.external().is_some() {
        p.open_show(true);
    }
    while !p.quit && !stop.load(Ordering::SeqCst) {
        let now = Instant::now();
        // cel mult un cadru la fiecare împrospătare a ecranului; fără treabă, programul doarme
        let due = intro.as_ref().map(|_| last + step).or(p.next_due()).map(|t| t.max(last + step)).unwrap_or(now + Duration::from_millis(500)).min(now + Duration::from_millis(500));
        let evs = match p.d.poll(due.saturating_duration_since(now)) {
            Ok(v) => v,
            Err(e) => {
                // ecranul nu mai există (delogare, server grafic oprit): nu rămâne un proces fără fereastră
                crate::storage::error(&e);
                break;
            }
        };
        for (win, e) in evs {
            if win != p.win {
                continue;
            }
            match e {
                Ev::Resize(a, b) => {
                    (w, h) = (a, b);
                    all = true;
                }
                Ev::Expose => {
                    all = true;
                    p.preview_soon();
                }
                // un clic scurtează animația și atât; o tastă o scurtează și ajunge în panou
                Ev::Down { .. } | Ev::Key { .. } if intro.is_some() => {
                    intro.iter_mut().for_each(Splash::hurry);
                    if matches!(e, Ev::Down { .. }) {
                        continue;
                    }
                }
                _ => {}
            }
            p.event(e);
        }
        if flushed.elapsed() > Duration::from_millis(300) {
            flushed = Instant::now();
            app.flush();
        }
        p.tick();
        #[cfg(droid)]
        if !p.d.shown() {
            // aplicația e în fundal: proiecția merge mai departe, panoul așteaptă
            p.rest();
            continue;
        }
        if w == 0 {
            (w, h) = p.d.size(p.win);
        }
        let now = Instant::now();
        let want = all || intro.is_some() || p.ui.again.map(|t| now + Duration::from_micros(600) >= t).unwrap_or(false);
        if !want || now + Duration::from_micros(600) < last + step {
            continue;
        }
        last = now;
        if intro.as_ref().map(|s| !s.opening()).unwrap_or(false) {
            if let Some(s) = &mut intro {
                out.resize(w, h);
                s.frame(&mut out, None);
                p.d.present(p.win, &out, &[[0, 0, w as i32, h as i32]]);
                if !warm {
                    // primul desen al panoului e cel mai lung (literele): se face acum, pe ascuns, ca deschiderea să fie lină
                    warm = true;
                    f.resize(w, h);
                    p.ui.begin(w, h);
                    p.draw();
                    p.ui.end(&mut f, true);
                    s.start();
                }
                frames += 1;
                spent += now.elapsed();
            }
            continue;
        }
        f.resize(w, h);
        p.ui.begin(w, h);
        p.draw();
        let t1 = now.elapsed();
        let r = p.ui.end(&mut f, all);
        let t2 = now.elapsed();
        all = false;
        if let Some(s) = &mut intro {
            out.resize(w, h);
            let done = s.frame(&mut out, Some(&f));
            p.d.present(p.win, &out, &[[0, 0, w as i32, h as i32]]);
            if done {
                (intro, all, out) = (None, true, Frame::default());
            }
        } else if !r.is_empty() {
            p.d.present(p.win, &f, &r);
        }
        p.d.cursor(p.win, p.ui.cursor);
        #[cfg(droid)]
        p.d.ime(p.ui.field.as_ref());
        if let Some(t) = p.ui.copy.take() {
            p.d.copy(&t);
        }
        if std::mem::take(&mut p.ui.want_paste) {
            p.d.paste(p.win);
        }
        trace(&p.ui);
        frames += 1;
        let t3 = now.elapsed();
        [t1, t2 - t1, t3 - t2].iter().zip(&mut parts).for_each(|(a, b)| *b += *a);
        spent += t3;
        if log && since.elapsed() > Duration::from_secs(1) {
            let ms = |d: Duration| d.as_secs_f32() * 1000.0 / frames as f32;
            println!("cadre {} · {:.2} ms pe cadru (descriere {:.2}, desenare {:.2}, trimitere {:.2})", frames, ms(spent), ms(parts[0]), ms(parts[1]), ms(parts[2]));
            (frames, spent, since, parts) = (0, Duration::ZERO, Instant::now(), Default::default());
        }
    }
    p.stop();
    app.native.store(false, Ordering::SeqCst);
    app.flush();
    Ok(())
}
