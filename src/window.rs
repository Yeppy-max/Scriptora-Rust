//! Fereastra aplicației, fără Electron: un browser deja instalat, în mod „aplicație” (fără bară de adrese), cu profil separat în folderul de date.
//! Chromium/Chrome/Brave/Edge/Vivaldi: `--app`. Firefox și derivatele: profil propriu cu bara ascunsă. SCRIPTORA_BROWSER forțează un anumit program.
use crate::errors::{AppError, Res};
use crate::json::Json;
use crate::state::App;
use crate::storage;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;

#[derive(Clone)]
struct Browser {
    exe: PathBuf,
    firefox: bool,
}
const CHROMIUM: &[&str] = &["chromium", "chromium-browser", "google-chrome-stable", "google-chrome", "brave", "brave-browser", "microsoft-edge-stable", "microsoft-edge", "vivaldi-stable", "vivaldi", "thorium-browser", "helium-browser", "opera"];
const FIREFOX: &[&str] = &["firefox", "firefox-esr", "librewolf", "zen-browser", "floorp", "waterfox"];

fn is_firefox(p: &Path) -> bool {
    let n = p.file_stem().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    FIREFOX.iter().any(|f| n.contains(f.trim_end_matches("-browser")))
}
fn candidates() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for root in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].iter().filter_map(std::env::var_os) {
            for p in ["Google/Chrome/Application/chrome.exe", "BraveSoftware/Brave-Browser/Application/brave.exe", "Microsoft/Edge/Application/msedge.exe", "Vivaldi/Application/vivaldi.exe", "Mozilla Firefox/firefox.exe"] {
                v.push(Path::new(&root).join(p));
            }
        }
    } else if cfg!(target_os = "macos") {
        for a in ["Google Chrome", "Brave Browser", "Microsoft Edge", "Chromium", "Vivaldi"] {
            v.push(format!("/Applications/{0}.app/Contents/MacOS/{0}", a).into());
        }
        v.push("/Applications/Firefox.app/Contents/MacOS/firefox".into());
    } else {
        let dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
        for n in CHROMIUM.iter().chain(FIREFOX) {
            v.extend(dirs.iter().map(|d| d.join(n)));
        }
    }
    v
}
fn browser() -> Option<Browser> {
    static B: OnceLock<Option<Browser>> = OnceLock::new();
    B.get_or_init(|| {
        let forced = std::env::var_os("SCRIPTORA_BROWSER").filter(|v| !v.is_empty()).map(PathBuf::from);
        forced.or_else(|| candidates().into_iter().find(|p| p.is_file())).map(|exe| Browser { firefox: is_firefox(&exe), exe })
    })
    .clone()
}
pub fn available() -> bool {
    browser().is_some()
}

/// Poziția și mărimea ecranului pe care se deschide proiecția (x, y, lățime, înălțime).
pub type Rect = Option<(i64, i64, i64, i64)>;

/// Argumentele pentru o fereastră curată. `kind`: „panel” sau „live” (fiecare cu profilul ei, deci pot fi închise separat).
fn args(b: &Browser, url: &str, profile: &Path, live: bool, at: Rect, full: bool, x11: bool) -> Vec<String> {
    let dir = profile.display().to_string();
    if b.firefox {
        let _ = std::fs::create_dir_all(profile.join("chrome"));
        let _ = std::fs::write(profile.join("user.js"), "user_pref(\"toolkit.legacyUserProfileCustomizations.stylesheets\", true);\nuser_pref(\"browser.aboutwelcome.enabled\", false);\nuser_pref(\"browser.shell.checkDefaultBrowser\", false);\nuser_pref(\"datareporting.policy.dataSubmissionEnabled\", false);\nuser_pref(\"media.autoplay.default\", 0);\nuser_pref(\"full-screen-api.warning.timeout\", 0);\nuser_pref(\"browser.sessionstore.resume_from_crash\", false);\nuser_pref(\"browser.tabs.warnOnClose\", false);\n");
        let _ = std::fs::write(profile.join("chrome").join("userChrome.css"), "#navigator-toolbox{visibility:collapse!important;height:0!important;min-height:0!important;overflow:hidden!important}\n");
        let mut a: Vec<String> = vec!["--profile".into(), dir, "--new-instance".into(), "--name".into(), "scriptora".into()];
        if full {
            a.push("--kiosk".into());
        } else if let Some((_, _, w, h)) = at {
            a.extend(["--width".into(), w.to_string(), "--height".into(), h.to_string()]);
        }
        a.push(url.into());
        return a;
    }
    let mut a: Vec<String> = [
        "--no-first-run", "--no-default-browser-check", "--disable-sync", "--disable-background-networking", "--disable-component-update", "--disable-features=Translate,MediaRouter", "--disable-background-timer-throttling", "--disable-renderer-backgrounding",
        "--autoplay-policy=no-user-gesture-required",
        // pe Wayland o aplicație nu își poate alege ecranul, deci proiecția trece prin XWayland, unde poziția de mai jos este respectată
        if x11 { "--ozone-platform=x11" } else { "--ozone-platform-hint=auto" },
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    a.push(format!("--app={}", url));
    a.push(format!("--user-data-dir={}", dir));
    a.push(if live { "--class=scriptora-live".into() } else { "--class=scriptora".into() });   // pentru reguli de fereastră (Hyprland, i3, KWin)
    match at {
        Some((x, y, w, h)) => a.extend([format!("--window-position={},{}", x, y), format!("--window-size={},{}", w, h)]),
        None => a.push("--window-size=1480,900".into()),
    }
    if full {
        a.push("--start-fullscreen".into());
    }
    a.extend(std::env::var("SCRIPTORA_BROWSER_ARGS").unwrap_or_default().split_whitespace().map(|s| s.to_string()));
    a
}
/// Panoul are voie din start să afle ecranele calculatorului; altfel Chromium întreabă, iar proiecția nu se deschide până la răspuns.
/// Traducerea automată este oprită, ca bula ei să nu apară peste verset.
/// Se scrie doar în profilul propriu al Scriptorei, cât timp browserul nu rulează.
fn prepare_profile(profile: &Path, port: u16) {
    let f = profile.join("Default").join("Preferences");
    let site = format!("http://127.0.0.1:{},*", port);
    if profile.join("SingletonLock").symlink_metadata().is_ok() {
        return; // rulează deja
    }
    let mut root = match storage::read_json(&f) {
        Some(j) if j.is_obj() => j,
        Some(_) => return,
        None if f.exists() => return,
        None => Json::obj(),
    };
    /// Pune valoarea la calea dată, dacă nu este deja ceva acolo.
    fn put(o: &mut Json, path: &[&str], v: Json) -> bool {
        let (k, rest) = (path[0], &path[1..]);
        if rest.is_empty() {
            let new = o.get(k).is_none();
            if new {
                o.set(k, v);
            }
            return new;
        }
        let mut child = o.get(k).filter(|c| c.is_obj()).cloned().unwrap_or_else(Json::obj);
        let changed = put(&mut child, rest, v);
        if changed {
            o.set(k, child);
        }
        changed
    }
    let a = put(&mut root, &["profile", "content_settings", "exceptions", "window_placement", &site], jobj! { "setting" => 1 });
    let b = put(&mut root, &["translate", "enabled"], Json::Bool(false));
    if a || b {
        let _ = std::fs::create_dir_all(profile.join("Default"));
        let _ = storage::write_json(&f, &root);
    }
}
pub fn open(app: &App, path: &str, live: bool, at: Rect, full: bool) -> Res<Child> {
    let b = browser().ok_or_else(|| AppError::bad("Nu am găsit niciun browser (Chromium, Chrome, Brave, Edge, Vivaldi sau Firefox)."))?;
    let profile = app.lock().paths.data.join("browser").join(if live { "live" } else { "panel" });
    let _ = std::fs::create_dir_all(&profile);
    if !b.firefox {
        prepare_profile(&profile, app.cfg.port);
    }
    let set = |k: &str| std::env::var_os(k).map(|v| !v.is_empty()).unwrap_or(false);
    let x11 = live && !b.firefox && set("WAYLAND_DISPLAY") && set("DISPLAY");
    let url = format!("http://127.0.0.1:{}{}", app.cfg.port, path);
    storage::info(&format!("Deschid {} cu {}", url, b.exe.display()));
    Command::new(&b.exe).args(args(&b, &url, &profile, live, at, full, x11)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| AppError::internal(format!("Nu pot porni {}: {}", b.exe.display(), e)))
}
/// Deschide sau închide fereastra de proiecție. `full`: pe tot ecranul (proiector); altfel o fereastră obișnuită, ca să nu acopere panoul. Întoarce dacă s-a închis ceva.
pub fn live(app: &App, on: bool, at: Rect, full: bool) -> Res<bool> {
    let mut g = app.live_window.lock().unwrap_or_else(|e| e.into_inner());
    let running = g.as_mut().map(|c| matches!(c.try_wait(), Ok(None))).unwrap_or(false);
    if on && !running {
        let mut c = open(app, "/live", true, at, full)?;
        // un browser care nu poate porni se închide imediat: panoul trebuie să afle, ca să deschidă el fereastra
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if app.lock().live_count() > 0 {
                break;
            }
            if let Ok(Some(s)) = c.try_wait() {
                if s.success() {
                    break; // a predat fereastra unui browser deja pornit
                }
                let m = format!("Browserul nu a putut deschide fereastra ({}).", s);
                storage::error(&m);
                return Err(AppError::internal(m));
            }
        }
        *g = Some(c);
    } else if !on {
        if let Some(mut c) = g.take() {
            let _ = c.kill();
            let _ = c.wait();
            return Ok(running);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags() {
        assert!(is_firefox(Path::new("/usr/bin/librewolf")) && is_firefox(Path::new("C:/x/firefox.exe")) && !is_firefox(Path::new("/usr/bin/brave")));
        let a = args(&Browser { exe: "/usr/bin/chromium".into(), firefox: false }, "http://127.0.0.1:8000/", Path::new("/tmp/p"), false, None, false, false);
        assert!(a.contains(&"--app=http://127.0.0.1:8000/".to_string()) && a.contains(&"--user-data-dir=/tmp/p".to_string()) && !a.contains(&"--start-fullscreen".to_string()));
        let l = args(&Browser { exe: "/usr/bin/chromium".into(), firefox: false }, "http://127.0.0.1:8000/live", Path::new("/tmp/p"), true, Some((1920, 0, 1280, 720)), true, true);
        assert!(l.contains(&"--window-position=1920,0".to_string()) && l.contains(&"--start-fullscreen".to_string()) && l.contains(&"--ozone-platform=x11".to_string()));
        let w = args(&Browser { exe: "/usr/bin/chromium".into(), firefox: false }, "http://127.0.0.1:8000/live", Path::new("/tmp/p"), true, Some((900, 400, 800, 450)), false, false);
        assert!(w.contains(&"--window-size=800,450".to_string()) && !w.contains(&"--start-fullscreen".to_string()) && w.contains(&"--ozone-platform-hint=auto".to_string()));
        let f = args(&Browser { exe: "/usr/bin/firefox".into(), firefox: true }, "http://127.0.0.1:8000/live", &std::env::temp_dir().join("scriptora-ff"), true, Some((0, 0, 800, 450)), false, false);
        assert!(!f.contains(&"--kiosk".to_string()) && f.contains(&"--width".to_string()));
    }
}
