//! „Ecran în rețea”: proiecția, într-un browser din aceeași rețea Wi-Fi (laptopul legat la proiector, televizorul).
//! Se deschide doar la cerere și lasă numai privitul: nimic nu se poate schimba prin ea.
use crate::state::App;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Open {
    port: u16,
    stop: Arc<AtomicBool>,
}
static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn get() -> std::sync::MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(|e| e.into_inner())
}
pub fn start(app: &Arc<App>) -> Result<(), String> {
    let mut g = get();
    if g.is_none() {
        // un port ușor de scris de la telecomandă; dacă e ocupat, următoarele
        let l = (8080..8090).chain([0]).find_map(|p| TcpListener::bind(("0.0.0.0", p)).ok()).ok_or("Nu pot deschide ecranul în rețea.")?;
        let port = l.local_addr().map_err(|e| e.to_string())?.port();
        let stop = Arc::new(AtomicBool::new(false));
        *g = Some(Open { port, stop: stop.clone() });
        let app = app.clone();
        std::thread::spawn(move || crate::server::serve_screen(app, l, stop));
    }
    Ok(())
}
pub fn stop(app: &App) {
    if let Some(o) = get().take() {
        o.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(&([127, 0, 0, 1], o.port).into(), Duration::from_millis(300)); // trezește accept()
        app.lock().clients.retain(|c| !c.who.screen);
    }
}
pub fn on() -> bool {
    get().is_some()
}
/// Adresele la care se vede, cea mai probabilă întâi.
pub fn urls() -> Vec<String> {
    let port = match &*get() {
        Some(o) => o.port,
        None => return Vec::new(),
    };
    addresses().into_iter().map(|a| format!("{}:{}", a, port)).collect()
}
/// Câte ecrane privesc acum.
pub fn watching(app: &App) -> usize {
    app.lock().clients.iter().filter(|c| c.who.screen).count()
}

/// Adresele din rețelele locale. Pe telefon ieșirea spre internet e adesea prin datele mobile, deci se citesc toate interfețele.
#[cfg(unix)]
fn addresses() -> Vec<Ipv4Addr> {
    use std::ffi::{c_void, CStr};
    use std::os::raw::{c_char, c_int};
    #[repr(C)]
    struct If {
        next: *mut If,
        name: *const c_char,
        flags: u32,
        addr: *const u8,
        mask: *const c_void,
        dst: *const c_void,
        data: *const c_void,
    }
    extern "C" {
        fn getifaddrs(p: *mut *mut If) -> c_int;
        fn freeifaddrs(p: *mut If);
    }
    let mut out: Vec<(u8, Ipv4Addr)> = Vec::new();
    unsafe {
        let mut head = std::ptr::null_mut();
        if getifaddrs(&mut head) != 0 {
            return Vec::new();
        }
        let mut p = head;
        while !p.is_null() {
            let i = &*p;
            p = i.next;
            if i.addr.is_null() || i.name.is_null() || i.flags & 1 == 0 {
                continue;
            }
            // sockaddr: familia pe primii doi octeți (pe macOS lungimea, apoi familia), adresa de la al cincilea
            let fam = if cfg!(target_os = "macos") { *i.addr.add(1) } else { *i.addr };
            if fam != 2 {
                continue;
            }
            let a = Ipv4Addr::new(*i.addr.add(4), *i.addr.add(5), *i.addr.add(6), *i.addr.add(7));
            let n = CStr::from_ptr(i.name).to_string_lossy().to_lowercase();
            let has = |l: &[&str]| l.iter().any(|x| n.starts_with(x));
            if a.is_loopback() || has(&["rmnet", "ccmni", "pdp", "tun", "ppp", "dummy", "docker", "veth", "br-"]) {
                continue; // date mobile, VPN, rețele interne
            }
            out.push((if has(&["wlan", "wl", "swlan", "ap", "softap"]) { 0 } else if a.is_private() { 1 } else { 2 }, a));
        }
        freeifaddrs(head);
    }
    out.sort();
    out.dedup();
    out.into_iter().map(|a| a.1).collect()
}
#[cfg(not(unix))]
fn addresses() -> Vec<Ipv4Addr> {
    crate::lan::local_ips().into_iter().filter_map(|a| match a { std::net::IpAddr::V4(a) => Some(a), _ => None }).collect()
}
