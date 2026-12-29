//! Serverul HTTP: o conexiune = un fir ușor. Pagini, media, SSE și protecția față de site-uri străine; restul în `api.rs`.
use crate::api::{self, Out};
use crate::errors::AppError;
use crate::files;
use crate::http::{read_request, write_response, Request, Response};
use crate::state::App;
use crate::storage;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub fn serve(app: Arc<App>, l: TcpListener, remote: bool, stop: Arc<AtomicBool>) {
    for conn in l.incoming() {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        if let Ok(s) = conn {
            let app = Arc::clone(&app);
            let _ = thread::Builder::new().stack_size(512 * 1024).spawn(move || handle(app, s, remote));
        }
    }
}

fn static_rel(p: &str, remote: bool) -> Option<&str> {
    Some(match (p, remote) {
        ("/", false) => "index.html",
        ("/live", false) => "live.html",
        ("/safe", false) => "safe.html",
        ("/", true) | ("/follow", true) => "follow.html",
        ("/remote", true) => "remote.html",
        ("/logo.png", _) => "assets/logo.png",
        ("/icon.png", _) | ("/favicon.ico", _) => "assets/icon.png",
        _ if p.starts_with("/css/") || p.starts_with("/js/") || p.starts_with("/assets/") => &p[1..],
        _ => return None,
    })
}

/// Un site străin deschis în browser nu poate comanda aplicația: verificăm gazda (anti DNS-rebinding) și originea cererii.
fn guard(req: &Request, remote: bool) -> Result<(), AppError> {
    let host = req.header("host").unwrap_or("");
    let name = host.rsplit_once(':').filter(|(_, p)| p.bytes().all(|c| c.is_ascii_digit())).map(|(h, _)| h).unwrap_or(host);
    if !remote && !["127.0.0.1", "localhost", "[::1]"].contains(&name.to_lowercase().as_str()) {
        return Err(AppError::new(403, "Gazdă nepermisă.", "host"));
    }
    let foreign = req.header("origin").map(|o| o.strip_prefix("http://") != Some(host)).unwrap_or(false);
    if foreign || req.header("sec-fetch-site") == Some("cross-site") {
        return Err(AppError::new(403, "Origine nepermisă.", "origin"));
    }
    Ok(())
}

fn err(e: &AppError) -> Response {
    let mut o = jobj! { "ok" => false, "error" => e.msg.clone() };
    if !e.code.is_empty() {
        o.set("code", e.code.into());
    }
    Response::json(e.status, &o)
}

fn handle(app: Arc<App>, mut s: TcpStream, remote: bool) {
    let _ = s.set_nodelay(true);
    // din rețea se primesc puține date; mai mult (o poză) doar de la un telefon care a dat PIN-ul sau cheia lui
    let limit = |path: &str, key: &str| match remote {
        false => crate::http::MAX_BODY,
        true if path == "/api/plugins/call" && app.lan.auth(&app, key).is_ok() => 8 * 1024 * 1024,
        true => 64 * 1024,
    };
    let req = match read_request(&mut s, limit) {
        Ok(r) => r,
        Err(_) => return,
    };
    if req.method == "GET" {
        if let Some(rel) = static_rel(&req.path, remote) {
            let other = {
                let mut st = app.lock();
                if rel == "index.html" {
                    st.plugins.opening();
                }
                st.plugins.replacement(rel)
            };
            let r = other.map(|f| files::plain(&f)).unwrap_or_else(|| files::page(app.cfg.frontend.as_deref(), rel));
            let _ = write_response(&mut s, &r);
            return;
        }
        if let Some(rel) = req.path.strip_prefix("/plugins/") {
            let f = app.lock().plugins.file(rel, remote).filter(|f| f.is_file());
            let _ = write_response(&mut s, &f.map(|f| files::plain(&f)).unwrap_or_else(|| err(&AppError::not_found("Fișierul nu există."))));
            return;
        }
        if let Some(name) = req.path.strip_prefix("/media/").filter(|_| !remote || req.q("pin").map(|k| app.lan.auth(&app, k).is_ok()).unwrap_or(false)) {
            let media = app.lock().paths.media.clone();
            let _ = write_response(&mut s, &files::media_file(&media, req.header("range"), name));
            return;
        }
    }
    let r = match guard(&req, remote) {
        Err(e) => Err(e),
        Ok(()) => catch_unwind(AssertUnwindSafe(|| api::route(&app, &req, remote))).unwrap_or_else(|_| {
            storage::error(&format!("Panică în {} {}", req.method, req.path));
            Err(AppError::internal("Eroare neașteptată. Detalii în jurnal (folderul logs)."))
        }),
    };
    match r {
        Ok(Out::Json(j)) => drop(write_response(&mut s, &Response::json(200, &j).header("Cache-Control", "no-store"))),
        Err(e) => drop(write_response(&mut s, &err(&e))),
        Ok(Out::Sse(who)) => stream(app, s, who),
    }
}
/// Ține conexiunea deschisă și trimite fiecare schimbare, cât timp cineva ascultă.
fn stream(app: Arc<App>, mut s: TcpStream, who: crate::state::Who) {
    let (id, rx) = app.lock().add_client(who);
    let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
    let send = |s: &mut TcpStream, b: &[u8]| s.write_all(b).is_ok() && s.flush().is_ok();
    /// Browserul a închis conexiunea? Se află imediat, fără să așteptăm ca o scriere să eșueze.
    fn gone(s: &TcpStream) -> bool {
        let _ = s.set_nonblocking(true);
        let r = s.peek(&mut [0u8; 1]);
        let _ = s.set_nonblocking(false);
        match r {
            Ok(n) => n == 0,
            Err(e) => e.kind() != std::io::ErrorKind::WouldBlock,
        }
    }
    let mut alive = send(&mut s, b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n");
    let mut quiet = 0;
    while alive {
        alive = match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(m) => {
                quiet = 0;
                send(&mut s, m.as_bytes())
            }
            Err(RecvTimeoutError::Timeout) => {
                quiet += 1;
                !gone(&s) && (quiet % 7 != 0 || send(&mut s, b": ping\n\n"))
            }
            Err(RecvTimeoutError::Disconnected) => false,
        };
    }
    app.lock().drop_client(id);
}

/// „Ecran în rețea”: pagina de proiecție și ce îi trebuie ei, numai pentru citit. Un laptop sau un televizor o deschide în browser.
pub fn serve_screen(app: Arc<App>, l: TcpListener, stop: Arc<AtomicBool>) {
    for conn in l.incoming() {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        if let Ok(s) = conn {
            let app = Arc::clone(&app);
            let _ = thread::Builder::new().stack_size(512 * 1024).spawn(move || screen(app, s));
        }
    }
}
fn screen(app: Arc<App>, mut s: TcpStream) {
    let _ = s.set_nodelay(true);
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let req = match read_request(&mut s, |_, _| 1024) {
        Ok(r) => r,
        Err(_) => return,
    };
    // adresa se scrie mereu cu cifre: un nume ar însemna un site străin care încearcă să ajungă aici
    let host = req.header("host").unwrap_or("");
    let ip = host.rsplit_once(':').map(|h| h.0).unwrap_or(host).parse::<std::net::Ipv4Addr>().is_ok();
    let r = match req.path.as_str() {
        _ if !ip || req.method != "GET" => err(&AppError::new(403, "Nepermis.", "host")),
        "/" | "/live" => files::page(app.cfg.frontend.as_deref(), "live.html"),
        "/logo.png" => files::page(app.cfg.frontend.as_deref(), "assets/logo.png"),
        "/icon.png" | "/favicon.ico" => files::page(app.cfg.frontend.as_deref(), "assets/icon.png"),
        p if p.starts_with("/css/") || p.starts_with("/js/") || p.starts_with("/assets/") => files::page(app.cfg.frontend.as_deref(), &p[1..]),
        "/api/state" => Response::json(200, &app.lock().payload(false)),
        "/api/plugins" => Response::json(200, &jobj! { "ok" => true, "plugins" => crate::json::Json::arr(), "safe" => true }),
        "/api/lookup" => {
            let b = app.lock().bible.clone();
            Response::json(200, &api::lookup(b, req.q("q").unwrap_or("")))
        }
        "/api/events" => return stream(app, s, crate::state::Who { live: true, screen: true, ..Default::default() }),
        p => match p.strip_prefix("/media/") {
            Some(n) => {
                let media = app.lock().paths.media.clone();
                files::media_file(&media, req.header("range"), n)
            }
            None => err(&AppError::not_found("Nu există.")),
        },
    };
    let _ = write_response(&mut s, &r);
}
