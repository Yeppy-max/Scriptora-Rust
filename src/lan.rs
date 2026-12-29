//! Accesul din rețeaua locală (telecomandă pe telefon, „Biblia în bancă”). Oprit implicit; un PIN nou la fiecare pornire.
use crate::errors::{AppError, Res};
use crate::json::Json;
use crate::phones::Phone;
use crate::state::App;
use crate::storage;
use crate::util::rand_u64;
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Open {
    port: u16,
    pin: String,
    stop: Arc<AtomicBool>,
    fails: u32,
    until: Option<Instant>,
}
#[derive(Default)]
pub struct Lan(Mutex<Option<Open>>);

/// Adresele acestui calculator în rețea (fără a trimite nimic: sistemul doar alege interfața de ieșire).
pub fn local_ips() -> Vec<IpAddr> {
    let mut out: Vec<IpAddr> = Vec::new();
    for probe in ["8.8.8.8:80", "192.168.255.254:80", "10.255.255.254:80", "172.31.255.254:80"] {
        let ip = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect(probe).and_then(|_| s.local_addr())).map(|a| a.ip());
        if let Ok(ip) = ip {
            if !ip.is_loopback() && !ip.is_unspecified() && !out.contains(&ip) {
                out.push(ip);
            }
        }
    }
    out
}

impl Lan {
    fn get(&self) -> std::sync::MutexGuard<'_, Option<Open>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn start(&self, app: &Arc<App>) -> Res<()> {
        let mut g = self.get();
        if g.is_some() {
            return Ok(());
        }
        let l = TcpListener::bind(("0.0.0.0", app.cfg.port.wrapping_add(1))).or_else(|_| TcpListener::bind(("0.0.0.0", 0))).map_err(|e| AppError::internal(format!("Nu pot deschide accesul din rețea: {}", e)))?;
        let port = l.local_addr()?.port();
        let stop = Arc::new(AtomicBool::new(false));
        *g = Some(Open { port, pin: (100_000 + rand_u64() % 900_000).to_string(), stop: stop.clone(), fails: 0, until: None });
        let app = Arc::clone(app);
        std::thread::spawn(move || crate::server::serve(app, l, true, stop));
        storage::info(&format!("Acces din rețea pornit pe portul {}.", port));
        Ok(())
    }
    pub fn stop(&self, app: &App) {
        if let Some(o) = self.get().take() {
            o.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect_timeout(&([127, 0, 0, 1], o.port).into(), Duration::from_millis(500)); // trezește accept()
            app.lock().clients.retain(|c| !c.lan);
            storage::info("Acces din rețea oprit.");
        }
    }
    /// Telefoanele țin de un plugin: fără unul pornit, accesul din rețea se închide, fiindcă nu mai are nici de unde fi oprit.
    pub fn check(&self, app: &App) {
        let wanted = app.lock().plugins.wants_lan();
        if !wanted {
            self.stop(app);
        }
    }
    pub fn status(&self, app: &App) -> Json {
        match &*self.get() {
            None => jobj! { "ok" => true, "on" => false, "port" => 0, "pin" => "", "urls" => Json::arr(), "followers" => 0 },
            Some(o) => {
                let urls: Vec<Json> = local_ips().iter().map(|ip| Json::from(format!("http://{}:{}", ip, o.port))).collect();
                let followers = app.lock().clients.iter().filter(|c| c.lan).count();
                jobj! { "ok" => true, "on" => true, "port" => o.port as u32, "pin" => o.pin.clone(), "urls" => urls, "followers" => followers }
            }
        }
    }
    /// PIN-ul de pe ecran sau cheia unui telefon asociat. Întoarce telefonul, dacă se știe care este.
    pub fn auth(&self, app: &App, key: &str) -> Res<Option<Phone>> {
        if key.len() == 32 {
            // o cheie nu se poate ghici, deci una veche nu blochează pe nimeni
            return app.lock().phones.find(key).map(Some).ok_or_else(|| AppError::new(403, "Telefonul nu mai este asociat. Scanează din nou codul.", "pin"));
        }
        self.check_pin(key).map(|_| None)
    }
    fn check_pin(&self, pin: &str) -> Res<()> {
        let mut g = self.get();
        let o = g.as_mut().ok_or_else(|| AppError::new(403, "PIN greșit.", "pin"))?;
        if o.until.map(|u| Instant::now() < u).unwrap_or(false) {
            return Err(AppError::new(429, "Prea multe încercări. Așteaptă un minut.", "throttle"));
        }
        let same = pin.len() == o.pin.len() && pin.bytes().zip(o.pin.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0;
        if same {
            o.fails = 0;
            return Ok(());
        }
        o.fails += 1;
        if o.fails >= 10 {
            o.fails = 0;
            o.until = Some(Instant::now() + Duration::from_secs(60));
        }
        Err(AppError::new(403, "PIN greșit.", "pin"))
    }
}
