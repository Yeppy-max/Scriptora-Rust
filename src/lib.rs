//! Scriptora: un singur executabil, fără dependențe. Fără argumente deschide aplicația în fereastra ei nativă; `--web` o deschide în browserul instalat, iar `--serve` pornește doar motorul (pentru teste, Flutter sau browserul tău).
#![cfg_attr(any(windows, target_os = "macos", feature = "wincheck", feature = "maccheck"), allow(dead_code))]
#[macro_use]
mod json;
mod api;
mod bible;
mod config;
mod defaults;
mod ecran;
mod errors;
mod files;
mod http;
mod install;
mod lan;
mod library;
mod native;
mod phones;
mod plugins;
mod server;
mod state;
mod storage;
mod util;
mod window;

use state::App;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
static STOP: AtomicBool = AtomicBool::new(false);

/// Oprire curată la Ctrl+C / SIGTERM: setările nesalvate ajung pe disc.
#[cfg(unix)]
fn catch_signals() {
    extern "C" fn on(_: i32) {
        STOP.store(true, Ordering::SeqCst);
    }
    extern "C" {
        fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    }
    unsafe {
        signal(2, on);
        signal(15, on);
    }
}
#[cfg(not(unix))]
fn catch_signals() {}

/// Ce Scriptora rulează deja pe acest port, cu aceleași date? Întoarce motorul ei: „rust” sau „ts” (Electron).
fn running(port: u16, data: &str) -> Option<String> {
    let mut out = String::new();
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300)).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(800))).ok()?;
    write!(s, "GET /api/info HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port).ok()?;
    s.read_to_string(&mut out).ok()?;
    let j = out.split_once("\r\n\r\n").and_then(|(_, b)| json::parse(b).ok())?;
    (j.str_or("app", "") == "Scriptora" && j.str_or("dataDir", "") == data).then(|| j.str_or("engine", ""))
}

/// Cere aplicației deja pornite să-și aducă fereastra în față. `false` dacă aceea nu are fereastră nativă.
fn raise(port: u16) -> bool {
    let mut out = String::new();
    let r = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300)).and_then(|mut s| {
        s.set_read_timeout(Some(Duration::from_millis(1500)))?;
        write!(s, "POST /api/raise HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}", port)?;
        s.read_to_string(&mut out)
    });
    r.is_ok() && out.contains("\"native\":true")
}

/// Instalarea: fereastra ei sau, cu `--silent`, fără nicio fereastră. `false`: nu s-a cerut așa ceva.
fn setup(args: &[String]) -> bool {
    let has = |a: &str| args.iter().any(|x| x == a);
    let dir = args.iter().position(|a| a == "--dir").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from);
    // pe Windows ajunge numele fișierului: Scriptora-Setup-3.1.0-x64.exe
    let named = cfg!(windows) && std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase().contains("setup"))).unwrap_or(false);
    let remove = has("--uninstall");
    if !(remove || has("--setup") || has("--install") || named) {
        return false;
    }
    let done = if has("--silent") || has("--install") {
        if remove {
            install::remove().map(|_| "Scriptora a fost dezinstalată. Biblia, cântările și setările au rămas.".to_string())
        } else {
            let desktop = install::installed().is_none() || install::on_desktop();
            install::install(&install::Plan { dir: dir.or(install::installed().map(|o| o.dir)).unwrap_or_else(install::default_dir), desktop }).map(|(p, _)| format!("Instalat în {} – Scriptora apare acum în meniul de aplicații.", p.display()))
        }
    } else {
        native::setup::run(remove, dir).map(|_| String::new())
    };
    match done {
        Ok(s) if s.is_empty() => {}
        Ok(s) => println!("{}", s),
        Err(e) => {
            println!("{} a eșuat: {}", if remove { "Dezinstalarea" } else { "Instalarea" }, e);
            std::process::exit(1);
        }
    }
    true
}

/// Pe Android nu există nici linie de comandă, nici server local: doar motorul și interfața de telefon.
#[cfg(droid)]
fn phone_main(ready: impl FnOnce(Arc<App>)) -> Result<(), String> {
    let cfg = config::Config::from_env();
    storage::init_logging(&cfg.data, false);
    let app = Arc::new(App::new(cfg).map_err(|e| e.msg)?);
    ready(app.clone());
    storage::info(&format!("Scriptora {} pe Android", VERSION));
    native::app::run(app, false, true, &STOP)
}

#[cfg_attr(droid, allow(dead_code))]
pub fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") {
        return println!("scriptora {}", VERSION);
    }
    if has("--help") || has("-h") {
        return println!("Scriptora {}\n\n  scriptora            deschide aplicația\n  scriptora --web      deschide panoul în browserul instalat (pentru pluginuri și telefon)\n  scriptora --serve    pornește doar motorul, fără fereastră (--follow-stdin: se oprește odată cu programul care l-a pornit)\n  scriptora --safe     pornește fără pluginuri\n  scriptora --live     deschide și ecranul de proiecție\n  scriptora --mobil    interfața de telefon, într-o fereastră (de probă)\n  scriptora --setup    deschide fereastra de instalare\n  scriptora --install  instalează fără întrebări (--dir FOLDER alege locul)\n  scriptora --uninstall [--silent]  dezinstalează; Biblia, cântările și setările rămân\n\nMediu: PORT, SCRIPTORA_DATA, SCRIPTORA_BIBLE, SCRIPTORA_BROWSER, SCRIPTORA_BROWSER_ARGS, SCRIPTORA_FRONTEND", VERSION);
    }
    #[cfg(target_os = "linux")]
    if install::appimage(&args) {
        return;
    }
    if setup(&args) {
        return;
    }
    if has("--safe") {
        std::env::set_var("SCRIPTORA_SAFE", "1");
    }
    let serve = has("--serve");
    let mut cfg = config::Config::from_env();
    storage::init_logging(&cfg.data, true);
    let die = |m: String| -> ! {
        storage::error(&m);
        std::process::exit(2)
    };
    let running = !serve && running(cfg.port, &cfg.data.display().to_string()).is_some();
    if running && !has("--web") && raise(cfg.port) {
        return;
    }
    let listener = if running {
        None
    } else {
        let l = TcpListener::bind(("127.0.0.1", cfg.port));
        let l = if serve { l } else { l.or_else(|_| TcpListener::bind(("127.0.0.1", 0))) }; // portul preferat e ocupat de alt program
        Some(l.unwrap_or_else(|e| die(format!("Nu pot asculta pe portul {}: {}", cfg.port, e))))
    };
    if let Some(l) = &listener {
        cfg.port = l.local_addr().map(|a| a.port()).unwrap_or(cfg.port);
    }
    let app = Arc::new(App::new(cfg).unwrap_or_else(|e| die(format!("Pornirea a eșuat: {}", e.msg))));
    if let Some(l) = listener {
        storage::info(&format!("Scriptora {} pe http://127.0.0.1:{} (date: {})", VERSION, app.cfg.port, app.lock().paths.data.display()));
        let a = Arc::clone(&app);
        std::thread::spawn(move || server::serve(a, l, false, Arc::new(AtomicBool::new(false))));
    }
    let wanted = {
        let st = app.lock();
        st.phones.auto && st.plugins.wants_lan()
    };
    if !running && wanted {
        if let Err(e) = app.lan.start(&app) {
            storage::error(&format!("Accesul din rețea nu a pornit: {}", e.msg));
        }
    }
    catch_signals();
    if has("--follow-stdin") {
        // pornit de altă aplicație (Flutter): când aceea se închide sau cade, sistemul închide conducta și motorul se oprește singur
        std::thread::spawn(|| {
            let mut b = [0u8; 256];
            while matches!(std::io::stdin().read(&mut b), Ok(n) if n > 0) {}
            STOP.store(true, Ordering::SeqCst);
        });
    }
    // Fereastra nativă; dacă sistemul nu o poate deschide, rămâne cea din browser.
    if !serve && !running && !has("--web") {
        match native::app::run(app.clone(), has("--live"), has("--mobil"), &STOP) {
            Ok(()) => return app.flush(),
            Err(e) => storage::error(&format!("Fereastra nativă nu a pornit ({}). Se deschide panoul în browser.", e)),
        }
    }
    let mut child = None;
    if !serve {
        match window::open(&app, "/", false, None, false) {
            Ok(c) => {
                child = Some(c);
                if has("--live") {
                    let _ = window::live(&app, true, None, true);
                }
            }
            Err(e) => println!("{}\nDeschide în browserul tău: http://127.0.0.1:{}", e.msg, app.cfg.port),
        }
        if running {
            return; // fereastra nouă folosește motorul deja pornit
        }
    }
    // Bucla principală: salvează setările, iar în modul aplicație se oprește când s-a închis ultima fereastră.
    let mut idle = Instant::now();
    while !STOP.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(100));
        app.flush();
        if let Some(c) = &mut child {
            if matches!(c.try_wait(), Ok(None)) || app.local_clients() > 0 {
                idle = Instant::now();
            } else if idle.elapsed() > Duration::from_secs(5) {
                break;
            }
        }
    }
    let _ = window::live(&app, false, None, true);
    app.flush();
}
