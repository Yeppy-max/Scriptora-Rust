//! X11 vorbit direct prin conexiunea lui (fără libX11): ferestre, taste, clipboard, trageri de fișiere, ecrane, memorie partajată pentru cadre.
//! Pe Wayland merge prin XWayland, prezent în GNOME, KDE și majoritatea celorlalte.
use super::gfx::Frame;
use super::plat::*;
use std::collections::{HashMap, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::os::raw::{c_int, c_void};
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}
#[cfg(target_os = "linux")]
type Nfds = std::os::raw::c_ulong;
#[cfg(not(target_os = "linux"))]
type Nfds = std::os::raw::c_uint;
extern "C" {
    fn poll(fds: *mut PollFd, n: Nfds, timeout: c_int) -> c_int;
    fn shmget(key: c_int, size: usize, flags: c_int) -> c_int;
    fn shmat(id: c_int, addr: *const c_void, flags: c_int) -> *mut c_void;
    fn shmdt(addr: *const c_void) -> c_int;
    fn shmctl(id: c_int, cmd: c_int, buf: *mut c_void) -> c_int;
}

enum Sock {
    Unix(UnixStream),
    Tcp(TcpStream),
}
impl Sock {
    fn fd(&self) -> RawFd {
        match self {
            Sock::Unix(s) => s.as_raw_fd(),
            Sock::Tcp(s) => s.as_raw_fd(),
        }
    }
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Sock::Unix(s) => s.read(b),
            Sock::Tcp(s) => s.read(b),
        }
    }
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        match self {
            Sock::Unix(s) => s.write(b),
            Sock::Tcp(s) => s.write(b),
        }
    }
}
fn g16(b: &[u8], p: usize) -> u32 {
    b.get(p..p + 2).map(|x| u16::from_ne_bytes([x[0], x[1]]) as u32).unwrap_or(0)
}
fn g32(b: &[u8], p: usize) -> u32 {
    b.get(p..p + 4).map(|x| u32::from_ne_bytes([x[0], x[1], x[2], x[3]])).unwrap_or(0)
}
fn pad(n: usize) -> usize {
    (4 - n % 4) % 4
}
/// O cerere: opcode, al doilea octet, apoi cuvinte; lungimea se scrie la trimitere.
struct Req(Vec<u8>);
impl Req {
    fn new(op: u8, b: u8) -> Req {
        Req(vec![op, b, 0, 0])
    }
    fn d(mut self, v: u32) -> Req {
        self.0.extend(v.to_ne_bytes());
        self
    }
    fn w(mut self, a: i32, b: i32) -> Req {
        self.0.extend((a as u16).to_ne_bytes());
        self.0.extend((b as u16).to_ne_bytes());
        self
    }
    fn b(mut self, s: &[u8]) -> Req {
        self.0.extend(s);
        self.0.resize(self.0.len() + pad(s.len()), 0);
        self
    }
}

struct Shm {
    seg: u32,
    ptr: *mut u32,
    len: usize,
    busy: bool,
}
struct Win {
    id: Wid,
    gc: u32,
    w: usize,
    h: usize,
    shm: Option<Shm>,
    cursor: Cursor,
    full: bool,
    click: (Instant, f32, f32, u8, u32),
}
#[derive(Clone)]
pub struct Waker(Arc<UnixStream>);
impl Waker {
    pub fn wake(&self) {
        let _ = (&*self.0).write(&[1]);
    }
}
pub struct Display {
    s: Sock,
    rx: Vec<u8>,
    at: usize,
    out: Vec<u8>,
    seq: u32,
    ids: (u32, u32, u32),
    root: u32,
    depth: u8,
    max_req: usize,
    atoms: HashMap<&'static str, u32>,
    names: HashMap<u32, String>,
    q: VecDeque<Vec<u8>>,
    wins: Vec<Win>,
    keys: (u32, usize, Vec<u32>),
    dead: Option<char>,
    clip: String,
    paste: Vec<u8>,
    incr: bool,
    drag: (u32, u32, u32, i32, i32), // sursa, versiunea, tipul uri-list, poziția
    cursors: HashMap<u8, u32>,
    shm: Option<(u8, u8)>, // opcode, primul eveniment
    randr: Option<u8>,
    wake: (UnixStream, Waker),
    pub scale: f32,
    saver: Option<std::process::Child>,
    reset: Instant,
    dead_conn: bool,
}

fn cookie(num: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    let p = std::env::var_os("XAUTHORITY").map(std::path::PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".Xauthority")))?;
    let d = std::fs::read(p).ok()?;
    let host = std::fs::read_to_string("/etc/hostname").or_else(|_| std::fs::read_to_string("/proc/sys/kernel/hostname")).unwrap_or_default();
    let (mut i, mut best) = (0, None);
    while i + 2 <= d.len() {
        let fam = u16::from_be_bytes([d[i], d[i + 1]]);
        i += 2;
        let mut f = Vec::new();
        for _ in 0..4 {
            let n = u16::from_be_bytes([*d.get(i)?, *d.get(i + 1)?]) as usize;
            f.push(d.get(i + 2..i + 2 + n)?.to_vec());
            i += 2 + n;
        }
        if f[2] == b"MIT-MAGIC-COOKIE-1" && (f[1].is_empty() || f[1] == num.as_bytes()) {
            let r = Some((f[2].clone(), f[3].clone()));
            if fam == 256 && f[0] == host.trim().as_bytes() {
                return r;
            }
            best = best.or(r);
        }
    }
    best
}

const ATOMS: &[&str] = &[
    "WM_PROTOCOLS", "WM_DELETE_WINDOW", "_NET_WM_PING", "_NET_WM_NAME", "UTF8_STRING", "_NET_WM_ICON", "_NET_WM_STATE", "_NET_WM_STATE_FULLSCREEN", "_NET_WM_STATE_MAXIMIZED_VERT", "_NET_WM_STATE_MAXIMIZED_HORZ", "CLIPBOARD", "TARGETS", "INCR", "SCRIPTORA_SEL",
    "text/plain;charset=utf-8", "XdndAware", "XdndEnter", "XdndPosition", "XdndStatus", "XdndLeave", "XdndDrop", "XdndFinished", "XdndSelection", "XdndActionCopy", "XdndTypeList", "text/uri-list", "_GTK_THEME_VARIANT", "_NET_WM_PID", "_NET_ACTIVE_WINDOW", "TEXT",
];

impl Display {
    pub fn open() -> Result<Display, String> {
        let name = std::env::var("DISPLAY").map_err(|_| "Nu există un ecran grafic (DISPLAY nu este setat).".to_string())?;
        let (host, rest) = name.rsplit_once(':').ok_or("DISPLAY are o formă necunoscută.")?;
        let num = rest.split('.').next().unwrap_or("0");
        let fail = |e: std::io::Error| format!("Nu mă pot conecta la ecranul {}: {}", name, e);
        let s = if host.is_empty() || host == "unix" {
            let p = format!("/tmp/.X11-unix/X{}", num);
            let c = UnixStream::connect(&p);
            #[cfg(target_os = "linux")]
            let c = c.or_else(|_| {
                use std::os::linux::net::SocketAddrExt;
                std::os::unix::net::SocketAddr::from_abstract_name(p.as_bytes()).and_then(|a| UnixStream::connect_addr(&a))
            });
            Sock::Unix(c.map_err(fail)?)
        } else {
            Sock::Tcp(TcpStream::connect((host, 6000 + num.parse::<u16>().unwrap_or(0))).map_err(fail)?)
        };
        let (a, b) = UnixStream::pair().map_err(|e| e.to_string())?;
        let _ = (a.set_nonblocking(true), b.set_nonblocking(true));
        let mut d = Display {
            s, rx: Vec::new(), at: 0, out: Vec::new(), seq: 0, ids: (0, 0, 0), root: 0, depth: 24, max_req: 65535 * 4, atoms: HashMap::new(), names: HashMap::new(), q: VecDeque::new(), wins: Vec::new(), keys: (8, 0, Vec::new()), dead: None, clip: String::new(),
            paste: Vec::new(), incr: false, drag: (0, 0, 0, 0, 0), cursors: HashMap::new(), shm: None, randr: None, wake: (a, Waker(Arc::new(b))), scale: 1.0, saver: None, reset: Instant::now(), dead_conn: false,
        };
        let (an, av) = cookie(num).unwrap_or_default();
        let mut hello = vec![if cfg!(target_endian = "little") { b'l' } else { b'B' }, 0];
        for v in [11u16, 0, an.len() as u16, av.len() as u16, 0] {
            hello.extend(v.to_ne_bytes());
        }
        for v in [&an, &av] {
            hello.extend(v);
            hello.resize(hello.len() + pad(v.len()), 0);
        }
        d.out = hello;
        d.flush();
        d.need(8)?;
        let n = 8 + g16(&d.rx, 6) as usize * 4;
        d.need(n)?;
        let r: Vec<u8> = d.rx.drain(..n).collect();
        if r[0] != 1 {
            return Err(format!("Ecranul a refuzat conexiunea: {}", String::from_utf8_lossy(&r[8..(8 + r[1] as usize).min(n)]).trim()));
        }
        d.ids = (g32(&r, 12), g32(&r, 16), 0);
        d.max_req = g16(&r, 26) as usize * 4;
        let (vl, nf, k0, k1) = (g16(&r, 24) as usize, r[29] as usize, r[34] as u32, r[35] as u32);
        let sc = 40 + vl + pad(vl) + nf * 8;
        d.root = g32(&r, sc);
        d.depth = r[sc + 38];
        if d.depth < 24 {
            return Err("Ecranul are sub 24 de biți de culoare.".into());
        }
        let _ = match &d.s {
            Sock::Unix(s) => s.set_nonblocking(true),
            Sock::Tcp(s) => { let _ = s.set_nodelay(true); s.set_nonblocking(true) }
        };
        let seqs: Vec<u32> = ATOMS.iter().map(|a| d.send(Req::new(16, 0).w(a.len() as i32, 0).b(a.as_bytes()))).collect();
        for (a, s) in ATOMS.iter().zip(seqs) {
            let v = g32(&d.reply(s).ok_or("Ecranul nu răspunde.")?, 8);
            d.atoms.insert(a, v);
            d.names.insert(v, a.to_string());
        }
        if let Some((op, _)) = d.ext("BIG-REQUESTS") {
            let s = d.send(Req::new(op, 0));
            if let Some(r) = d.reply(s) {
                d.max_req = g32(&r, 8) as usize * 4;
            }
        }
        if matches!(d.s, Sock::Unix(_)) && std::env::var_os("SCRIPTORA_NO_SHM").is_none() {
            d.shm = d.ext("MIT-SHM");
        }
        d.randr = d.ext("RANDR").map(|e| e.0);
        if let Some((op, _)) = d.ext("XKEYBOARD") {
            let s = d.send(Req::new(op, 0).w(1, 0)); // de acum, evenimentele spun și ce aranjament de taste e ales
            d.reply(s);
        }
        d.keymap(k0, k1);
        // mărimea scrisului din setările mediului grafic
        let s = d.send(Req::new(20, 0).d(d.root).d(23).d(31).d(0).d(100_000));
        if let Some(r) = d.reply(s) {
            let t = String::from_utf8_lossy(&r[32..]).to_string();
            if let Some(v) = t.lines().find_map(|l| l.strip_prefix("Xft.dpi:")).and_then(|v| v.trim().parse::<f32>().ok()) {
                d.scale = (v / 96.0).clamp(0.75, 4.0);
            }
        }
        if let Some(v) = std::env::var("SCRIPTORA_SCALE").ok().and_then(|v| v.parse::<f32>().ok()) {
            d.scale = v.clamp(0.5, 4.0);
        }
        Ok(d)
    }
    fn keymap(&mut self, k0: u32, k1: u32) {
        let s = self.send(Req::new(101, 0).b(&[k0 as u8, (k1 - k0 + 1) as u8]));
        if let Some(r) = self.reply(s) {
            self.keys = (k0, r[1] as usize, r[32..].chunks_exact(4).map(|c| g32(c, 0)).collect());
        }
    }
    fn ext(&mut self, name: &str) -> Option<(u8, u8)> {
        let s = self.send(Req::new(98, 0).w(name.len() as i32, 0).b(name.as_bytes()));
        let r = self.reply(s)?;
        if r[8] == 1 { Some((r[9], r[10])) } else { None }
    }
    fn id(&mut self) -> u32 {
        self.ids.2 += 1;
        self.ids.0 | (self.ids.2 << self.ids.1.trailing_zeros())
    }
    fn a(&self, n: &str) -> u32 {
        self.atoms.get(n).copied().unwrap_or(0)
    }
    fn send(&mut self, mut r: Req) -> u32 {
        let words = (r.0.len() / 4) as u32;
        if words > 0xffff {
            let mut v = r.0[..4].to_vec();
            v[2..4].copy_from_slice(&[0, 0]);
            v.extend((words + 1).to_ne_bytes());
            v.extend(&r.0[4..]);
            r.0 = v;
        } else {
            r.0[2..4].copy_from_slice(&(words as u16).to_ne_bytes());
        }
        self.out.extend(r.0);
        self.seq = self.seq.wrapping_add(1);
        if self.out.len() > 1 << 16 {
            self.flush();
        }
        self.seq
    }
    fn wait(&mut self, write: bool, ms: i32) -> bool {
        let mut f = [PollFd { fd: self.s.fd(), events: if write { 5 } else { 1 }, revents: 0 }, PollFd { fd: self.wake.0.as_raw_fd(), events: 1, revents: 0 }];
        unsafe { poll(f.as_mut_ptr(), if write { 1 } else { 2 }, ms) };
        if f[1].revents != 0 {
            let mut b = [0u8; 64];
            while matches!(self.wake.0.read(&mut b), Ok(n) if n > 0) {}
        }
        f[0].revents != 0
    }
    fn flush(&mut self) {
        let mut o = std::mem::take(&mut self.out);
        let mut p = 0;
        while p < o.len() && !self.dead_conn {
            match self.s.write(&o[p..]) {
                Ok(n) => p += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    self.wait(true, 1000);
                    self.pull(); // și ecranul poate aștepta să citim
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => self.dead_conn = true,
            }
        }
        o.clear();
        self.out = o;
    }
    fn pull(&mut self) {
        let mut b = [0u8; 65536];
        loop {
            match self.s.read(&mut b) {
                Ok(0) => return self.dead_conn = true,
                Ok(n) => self.rx.extend_from_slice(&b[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => return,
                Err(_) => return self.dead_conn = true,
            }
        }
    }
    fn need(&mut self, n: usize) -> Result<(), String> {
        let mut b = [0u8; 4096];
        while self.rx.len() < n {
            match self.s.read(&mut b) {
                Ok(0) => return Err("Ecranul a închis conexiunea.".into()),
                Ok(k) => self.rx.extend_from_slice(&b[..k]),
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(())
    }
    /// Următorul mesaj întreg din ce s-a primit.
    fn packet(&mut self) -> Option<Vec<u8>> {
        let b = &self.rx[self.at..];
        if b.len() < 32 {
            if self.at > 0 {
                self.rx.drain(..self.at);
                self.at = 0;
            }
            return None;
        }
        let n = 32 + if b[0] == 1 || b[0] & 127 == 35 { g32(b, 4) as usize * 4 } else { 0 };
        if b.len() < n {
            return None;
        }
        let v = b[..n].to_vec();
        self.at += n;
        Some(v)
    }
    fn reply(&mut self, seq: u32) -> Option<Vec<u8>> {
        self.flush();
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            while let Some(p) = self.packet() {
                if p[0] <= 1 && g16(&p, 2) == seq & 0xffff {
                    return if p[0] == 1 { Some(p) } else { None };
                }
                if p[0] > 1 {
                    self.q.push_back(p);
                }
            }
            if self.dead_conn || Instant::now() > end {
                return None;
            }
            self.wait(false, 200);
            self.pull();
        }
    }
    pub fn waker(&self) -> Waker {
        self.wake.1.clone()
    }

    fn prop(&mut self, w: Wid, name: u32, ty: u32, d: &[u32]) {
        let r = d.iter().fold(Req::new(18, 0).d(w).d(name).d(ty).b(&[32, 0, 0, 0]).d(d.len() as u32), |r, v| r.d(*v));
        self.send(r);
    }
    fn prop8(&mut self, w: Wid, name: u32, ty: u32, d: &[u8]) {
        self.send(Req::new(18, 0).d(w).d(name).d(ty).b(&[8, 0, 0, 0]).d(d.len() as u32).b(d));
    }
    pub fn window(&mut self, o: &WinOpt) -> Wid {
        let (id, gc) = (self.id(), self.id());
        let mask = 1 | 2 | 4 | 8 | 0x20 | 0x40 | 0x8000 | 0x20000 | 0x200000 | 0x400000;
        let (x, y) = o.x.unwrap_or((0, 0));
        // fundal negru, gravitație spre colț (fără clipire la redimensionare), evenimentele dorite
        self.send(Req::new(1, 0).d(id).d(self.root).w(x, y).w(o.w as i32, o.h as i32).w(0, 1).d(0).d(2 | 16 | 0x800).d(0).d(1).d(mask));
        self.send(Req::new(55, 0).d(gc).d(id).d(1 << 16).d(0)); // fără evenimente GraphicsExpose
        self.title(id, o.title);
        self.prop8(id, 67, 31, b"scriptora\0scriptora\0");
        let (del, ping) = (self.a("WM_DELETE_WINDOW"), self.a("_NET_WM_PING"));
        self.prop(id, self.a("WM_PROTOCOLS"), 4, &[del, ping]);
        self.prop(id, self.a("_NET_WM_PID"), 6, &[std::process::id()]);
        self.prop(id, self.a("XdndAware"), 4, &[5]);
        self.prop8(id, self.a("_GTK_THEME_VARIANT"), self.a("UTF8_STRING"), b"dark");
        let mut h = [0u32; 18];
        h[0] = 16 | if o.x.is_some() { 1 } else { 0 };
        (h[1], h[2], h[5], h[6]) = (x as u32, y as u32, o.min.0 as u32, o.min.1 as u32);
        self.prop(id, 40, 41, &h);
        self.prop(id, 35, 35, &[1 | 2, 1, 1, 0, 0, 0, 0, 0, 0]); // primește tastatura, pornește normal
        if let Some(i) = o.icon {
            let mut v = vec![i.w as u32, i.h as u32];
            v.extend(&i.px);
            self.prop(id, self.a("_NET_WM_ICON"), 6, &v);
        }
        if o.full {
            self.prop(id, self.a("_NET_WM_STATE"), 4, &[self.a("_NET_WM_STATE_FULLSCREEN")]);
        } else if o.max {
            self.prop(id, self.a("_NET_WM_STATE"), 4, &[self.a("_NET_WM_STATE_MAXIMIZED_VERT"), self.a("_NET_WM_STATE_MAXIMIZED_HORZ")]);
        }
        self.send(Req::new(8, 0).d(id));
        self.flush();
        self.wins.push(Win { id, gc, w: o.w, h: o.h, shm: None, cursor: Cursor::Arrow, full: o.full, click: (Instant::now() - Duration::from_secs(9), 0.0, 0.0, 0, 0) });
        id
    }
    pub fn title(&mut self, w: Wid, t: &str) {
        self.prop8(w, 39, 31, t.as_bytes());
        self.prop8(w, self.a("_NET_WM_NAME"), self.a("UTF8_STRING"), t.as_bytes());
    }
    fn client(&mut self, to: Wid, win: Wid, ty: u32, d: [u32; 5], root: bool) {
        let mut e = vec![33u8, 32, 0, 0];
        for v in [win, ty].iter().chain(&d) {
            e.extend(v.to_ne_bytes());
        }
        let mut r = Req::new(25, 0).d(to).d(if root { 0x180000 } else { 0 });
        r.0.extend(e);
        self.send(r);
    }
    pub fn fullscreen(&mut self, w: Wid, on: bool) {
        if let Some(x) = self.wins.iter_mut().find(|x| x.id == w) {
            x.full = on;
        }
        let (st, fs) = (self.a("_NET_WM_STATE"), self.a("_NET_WM_STATE_FULLSCREEN"));
        self.client(self.root, w, st, [on as u32, fs, 0, 1, 0], true);
        self.flush();
    }
    /// Mută fereastra pe alt ecran (sau înapoi într-o fereastră obișnuită).
    pub fn put(&mut self, w: Wid, at: (i32, i32), size: (usize, usize), full: bool) {
        if self.is_full(w) {
            self.fullscreen(w, false);
        }
        self.send(Req::new(12, 0).d(w).w(15, 0).d(at.0 as u32).d(at.1 as u32).d(size.0 as u32).d(size.1 as u32));
        if full {
            self.fullscreen(w, true);
        }
        self.flush();
    }
    pub fn is_full(&self, w: Wid) -> bool {
        self.wins.iter().any(|x| x.id == w && x.full)
    }
    pub fn raise(&mut self, w: Wid) {
        self.send(Req::new(12, 0).d(w).w(64, 0).d(0));
        self.client(self.root, w, self.a("_NET_ACTIVE_WINDOW"), [2, 0, 0, 0, 0], true); // 2: cerut de om, deci nu e refuzat ca „furt de focus”
        self.flush();
    }
    pub fn close(&mut self, w: Wid) {
        if let Some(i) = self.wins.iter().position(|x| x.id == w) {
            let mut x = self.wins.remove(i);
            self.drop_shm(&mut x);
            self.send(Req::new(4, 0).d(w));
            self.flush();
        }
    }
    fn drop_shm(&mut self, w: &mut Win) {
        if let (Some(s), Some((op, _))) = (w.shm.take(), self.shm) {
            self.send(Req::new(op, 2).d(s.seg));
            self.flush();
            unsafe { shmdt(s.ptr as *const c_void) };
        }
    }
    pub fn cursor(&mut self, w: Wid, c: Cursor) {
        match self.wins.iter_mut().find(|x| x.id == w) {
            Some(x) if x.cursor != c => x.cursor = c,
            _ => return,
        }
        let cur = match self.cursors.get(&(c as u8)) {
            Some(&c) => c,
            None => {
                let id = self.id();
                if c == Cursor::None {
                    let pm = self.id();
                    self.send(Req::new(53, 1).d(pm).d(self.root).w(1, 1));
                    let gc = self.id();
                    self.send(Req::new(55, 0).d(gc).d(pm).d(4).d(0));
                    self.send(Req::new(70, 0).d(pm).d(gc).w(0, 0).w(1, 1));
                    self.send(Req::new(93, 0).d(id).d(pm).d(pm).d(0).d(0).d(0).w(0, 0));
                } else {
                    let f = self.id();
                    self.send(Req::new(45, 0).d(f).w(6, 0).b(b"cursor"));
                    let g = match c { Cursor::Hand => 60, Cursor::Text => 152, Cursor::ResizeH => 108, Cursor::ResizeV => 116, Cursor::Move => 52, _ => 68 };
                    self.send(Req::new(94, 0).d(id).d(f).d(f).w(g, g + 1).w(0, 0).w(0, -1).w(-1, -1));
                }
                self.cursors.insert(c as u8, id);
                id
            }
        };
        self.send(Req::new(2, 0).d(w).d(0x4000).d(cur));
        self.flush();
    }
    pub fn monitors(&mut self) -> Vec<Monitor> {
        let mut v = Vec::new();
        let mut hz = HashMap::new();
        if let Some(op) = self.randr {
            // întâi frecvențele: ieșire → mod → tact / (total orizontal × vertical)
            let s = self.send(Req::new(op, 25).d(self.root));
            if let Some(r) = self.reply(s) {
                let (nc, no, nm, ts) = (g16(&r, 16) as usize, g16(&r, 18) as usize, g16(&r, 20) as usize, g32(&r, 12));
                let m0 = 32 + (nc + no) * 4;
                let mode: HashMap<u32, f32> = (0..nm).map(|i| { let p = m0 + i * 32; (g32(&r, p), g32(&r, p + 8) as f32 / (g16(&r, p + 16) as f32 * g16(&r, p + 24) as f32).max(1.0)) }).collect();
                for c in 0..nc {
                    let s = self.send(Req::new(op, 20).d(g32(&r, 32 + c * 4)).d(ts));
                    if let Some(k) = self.reply(s) {
                        hz.insert((g16(&k, 12) as u16 as i16 as i32, g16(&k, 14) as u16 as i16 as i32), mode.get(&g32(&k, 20)).copied().unwrap_or(0.0));
                    }
                }
            }
            let s = self.send(Req::new(op, 42).d(self.root).d(1));
            if let Some(r) = self.reply(s) {
                let mut p = 32;
                for _ in 0..g32(&r, 12) {
                    let i = |o: usize| g16(&r, p + o) as u16 as i16 as i32;
                    let f = hz.get(&(i(8), i(10))).copied().unwrap_or(0.0);
                    v.push(Monitor { x: i(8), y: i(10), w: g16(&r, p + 12) as i32, h: g16(&r, p + 14) as i32, primary: r[p + 4] != 0, hz: if (20.0..=1000.0).contains(&f) { f } else { 60.0 } });
                    p += 24 + g16(&r, p + 6) as usize * 4;
                }
            }
        }
        if v.is_empty() {
            let s = self.send(Req::new(14, 0).d(self.root));
            let (w, h) = self.reply(s).map(|r| (g16(&r, 16) as i32, g16(&r, 18) as i32)).unwrap_or((1920, 1080));
            v.push(Monitor { x: 0, y: 0, w, h, primary: true, hz: 60.0 });
        }
        v
    }
    pub fn size(&self, w: Wid) -> (usize, usize) {
        self.wins.iter().find(|x| x.id == w).map(|x| (x.w, x.h)).unwrap_or((1, 1))
    }
    /// Unde se află fereastra pe ecran.
    pub fn origin(&mut self, w: Wid) -> (i32, i32) {
        let s = self.send(Req::new(40, 0).d(w).d(self.root).w(40, 40));
        self.reply(s).map(|r| (g16(&r, 12) as u16 as i16 as i32, g16(&r, 14) as u16 as i16 as i32)).unwrap_or((0, 0))
    }
    pub fn copy(&mut self, s: &str) {
        if let Some(w) = self.wins.first().map(|w| w.id) {
            self.clip = s.to_string();
            self.send(Req::new(22, 0).d(w).d(self.a("CLIPBOARD")).d(0));
            self.flush();
        }
    }
    /// Cere textul din clipboard; ajunge ca `Ev::Paste`.
    pub fn paste(&mut self, w: Wid) {
        self.send(Req::new(24, 0).d(w).d(self.a("CLIPBOARD")).d(self.a("UTF8_STRING")).d(self.a("SCRIPTORA_SEL")).d(0));
        self.flush();
    }
    /// Cât timp proiecția e pornită, ecranul nu se stinge.
    pub fn awake(&mut self, on: bool) {
        if on && self.reset.elapsed() > Duration::from_secs(40) {
            self.reset = Instant::now();
            self.send(Req::new(115, 0));
            self.flush();
        }
        if on && self.saver.is_none() {
            use std::process::{Command, Stdio};
            self.saver = Command::new("systemd-inhibit").args(["--what=idle:sleep", "--who=Scriptora", "--why=Proiecție pornită", "sleep", "infinity"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        } else if !on {
            if let Some(mut c) = self.saver.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }

    /// Trimite pe ecran dreptunghiurile schimbate din pânză.
    pub fn present(&mut self, w: Wid, c: &Frame, dirty: &[[i32; 4]]) {
        let i = match self.wins.iter().position(|x| x.id == w) {
            Some(i) => i,
            None => return,
        };
        let need = c.w * c.h;
        if let Some((op, _)) = self.shm {
            if self.wins[i].shm.as_ref().map(|s| s.len < need).unwrap_or(true) {
                let mut win = self.wins.remove(i);
                self.drop_shm(&mut win);
                let len = need + need / 8;
                unsafe {
                    let id = shmget(0, len * 4, 0o1600);
                    let ptr = if id >= 0 { shmat(id, std::ptr::null(), 0) } else { usize::MAX as *mut c_void };
                    if ptr as usize != usize::MAX {
                        let seg = self.id();
                        self.send(Req::new(op, 1).d(seg).d(id as u32).d(0));
                        // dacă ecranul nu poate vedea memoria (altă mașină, sandbox), se folosește conexiunea
                        let s = self.send(Req::new(43, 0));
                        let mut ok = false;
                        self.flush();
                        let end = Instant::now() + Duration::from_secs(3);
                        'w: while Instant::now() < end && !self.dead_conn {
                            while let Some(p) = self.packet() {
                                if p[0] == 0 && g16(&p, 2) == s.wrapping_sub(1) & 0xffff {
                                    self.shm = None;
                                } else if p[0] == 1 && g16(&p, 2) == s & 0xffff {
                                    ok = self.shm.is_some();
                                    break 'w;
                                } else if p[0] > 1 {
                                    self.q.push_back(p);
                                }
                            }
                            self.wait(false, 100);
                            self.pull();
                        }
                        shmctl(id, 0, std::ptr::null_mut());
                        if ok { win.shm = Some(Shm { seg, ptr: ptr as *mut u32, len, busy: false }) } else { shmdt(ptr); }
                    } else {
                        if id >= 0 {
                            shmctl(id, 0, std::ptr::null_mut());
                        }
                        self.shm = None;
                    }
                }
                self.wins.insert(i, win);
            }
        }
        self.settle(i);
        let (gc, depth) = (self.wins[i].gc, self.depth);
        let last = dirty.len().wrapping_sub(1);
        for (k, r) in dirty.iter().enumerate() {
            let (x0, y0) = (r[0].max(0) as usize, r[1].max(0) as usize);
            let (x1, y1) = ((r[2].max(0) as usize).min(c.w), (r[3].max(0) as usize).min(c.h));
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            let (rw, rh) = (x1 - x0, y1 - y0);
            if let (Some(s), Some((op, _))) = (self.wins[i].shm.as_mut(), self.shm) {
                for y in y0..y1 {
                    let src = &c.px[y * c.w + x0..y * c.w + x1];
                    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), s.ptr.add(y * c.w + x0), rw) };
                }
                s.busy |= k == last;
                let seg = s.seg;
                self.send(Req::new(op, 3).d(w).d(gc).w(c.w as i32, c.h as i32).w(x0 as i32, y0 as i32).w(rw as i32, rh as i32).w(x0 as i32, y0 as i32).b(&[depth, 2, (k == last) as u8, 0]).d(seg).d(0));
            } else {
                let rows = ((self.max_req - 64) / (rw * 4)).clamp(1, 4096);
                let mut y = y0;
                while y < y1 {
                    let n = rows.min(y1 - y);
                    let mut r = Req::new(72, 2).d(w).d(gc).w(rw as i32, n as i32).w(x0 as i32, y as i32).b(&[0, depth, 0, 0]);
                    r.0.reserve(rw * n * 4);
                    for yy in y..y + n {
                        r.0.extend(c.px[yy * c.w + x0..yy * c.w + x1].iter().flat_map(|p| p.to_ne_bytes()));
                    }
                    self.send(r);
                    y += n;
                }
            }
        }
        self.flush();
    }
    /// Așteaptă ca ecranul să termine de citit cadrul trecut din memoria comună.
    fn settle(&mut self, i: usize) {
        let end = Instant::now() + Duration::from_millis(250);
        while self.wins[i].shm.as_ref().map(|s| s.busy).unwrap_or(false) && Instant::now() < end && !self.dead_conn {
            while let Some(p) = self.packet() {
                self.done(&p);
                self.q.push_back(p);
            }
            if self.wins[i].shm.as_ref().map(|s| s.busy).unwrap_or(false) {
                self.wait(false, 50);
                self.pull();
            }
        }
        if let Some(s) = &mut self.wins[i].shm {
            s.busy = false;
        }
    }
    fn done(&mut self, p: &[u8]) {
        if let Some((_, ev)) = self.shm {
            if p[0] & 127 == ev {
                let w = g32(p, 4);
                if let Some(s) = self.wins.iter_mut().find(|x| x.id == w).and_then(|x| x.shm.as_mut()) {
                    s.busy = false;
                }
            }
        }
    }

    /// Evenimentele sosite; așteaptă cel mult `wait` dacă nu e nimic.
    pub fn poll(&mut self, wait: Duration) -> Result<Vec<(Wid, Ev)>, String> {
        self.flush();
        self.pull();
        let mut out = Vec::new();
        loop {
            while let Some(p) = self.packet() {
                if p[0] > 1 {
                    self.q.push_back(p);
                }
            }
            while let Some(p) = self.q.pop_front() {
                self.done(&p);
                self.event(&p, &mut out);
            }
            if self.dead_conn {
                return Err("Legătura cu ecranul s-a întrerupt.".into());
            }
            if !out.is_empty() || wait.is_zero() {
                break;
            }
            self.flush();
            let ms = wait.as_micros().div_ceil(1000).min(60_000) as i32;
            self.wait(false, ms);
            self.pull();
            while let Some(p) = self.packet() {
                if p[0] > 1 {
                    self.q.push_back(p);
                }
            }
            while let Some(p) = self.q.pop_front() {
                self.done(&p);
                self.event(&p, &mut out);
            }
            break;
        }
        // doar ultima mișcare și ultima mărime contează
        let mut keep: Vec<(Wid, Ev)> = Vec::with_capacity(out.len());
        for e in out {
            if let Some(l) = keep.last_mut() {
                if l.0 == e.0 && matches!((&l.1, &e.1), (Ev::Move(..), Ev::Move(..)) | (Ev::Resize(..), Ev::Resize(..)) | (Ev::Expose, Ev::Expose)) {
                    *l = e;
                    continue;
                }
            }
            keep.push(e);
        }
        self.flush();
        Ok(keep)
    }
    fn mods(st: u32) -> Mods {
        Mods { shift: st & 1 != 0, ctrl: st & 4 != 0, alt: st & 8 != 0, meta: st & 64 != 0 }
    }
    fn event(&mut self, p: &[u8], out: &mut Vec<(Wid, Ev)>) {
        let (win, x, y) = (g32(p, 12), g16(p, 24) as u16 as i16 as f32, g16(p, 26) as u16 as i16 as f32);
        match p[0] & 127 {
            2 => {
                let st = g16(p, 28);
                if let Some((name, text)) = self.key(p[1] as u32, st) {
                    let mut m = Self::mods(st);
                    if st & 0x80 != 0 {
                        m.alt = false; // AltGr scrie litere, nu e o scurtătură
                    }
                    out.push((win, Ev::Key { name, text, mods: m }));
                }
            }
            4 => {
                let (b, m) = (p[1], Self::mods(g16(p, 28)));
                if (4..=7).contains(&b) {
                    let (dx, dy) = match b { 4 => (0.0, -1.0), 5 => (0.0, 1.0), 6 => (-1.0, 0.0), _ => (1.0, 0.0) };
                    let (dx, dy) = if m.shift && dx == 0.0 { (dy, 0.0) } else { (dx, dy) };
                    out.push((win, Ev::Wheel { x, y, dx, dy, mods: m }));
                } else if let Some(w) = self.wins.iter_mut().find(|w| w.id == win) {
                    let c = &mut w.click;
                    let near = c.0.elapsed() < Duration::from_millis(400) && (c.1 - x).abs() < 5.0 && (c.2 - y).abs() < 5.0 && c.3 == b;
                    *c = (Instant::now(), x, y, b, if near { c.4 + 1 } else { 1 });
                    let clicks = c.4;
                    out.push((win, Ev::Down { x, y, btn: b, mods: m, clicks }));
                }
            }
            5 if !(4..=7).contains(&p[1]) => out.push((win, Ev::Up { x, y, btn: p[1] })),
            6 => out.push((win, Ev::Move(x, y))),
            8 => out.push((win, Ev::Leave)),
            9 | 10 if p[1] < 5 => out.push((g32(p, 4), Ev::Focus(p[0] & 127 == 9))),
            12 => out.push((g32(p, 4), Ev::Expose)),
            22 => {
                let (win, w, h) = (g32(p, 4), g16(p, 20) as usize, g16(p, 22) as usize);
                if let Some(x) = self.wins.iter_mut().find(|x| x.id == win) {
                    if (x.w, x.h) != (w, h) {
                        (x.w, x.h) = (w, h);
                        out.push((win, Ev::Resize(w, h)));
                    }
                }
            }
            28 => {
                // starea ferestrei (tot ecranul) sau o bucată dintr-un clipboard mare
                let (win, atom) = (g32(p, 4), g32(p, 8));
                if atom == self.a("_NET_WM_STATE") {
                    let s = self.send(Req::new(20, 0).d(win).d(atom).d(4).d(0).d(64));
                    if let Some(r) = self.reply(s) {
                        let fs = self.a("_NET_WM_STATE_FULLSCREEN");
                        let on = r[32..].chunks_exact(4).any(|c| g32(c, 0) == fs);
                        if let Some(x) = self.wins.iter_mut().find(|x| x.id == win) {
                            x.full = on;
                        }
                    }
                } else if self.incr && p[16] == 0 && atom == self.a("SCRIPTORA_SEL") {
                    let d = self.take_prop(win, atom).1;
                    if d.is_empty() {
                        self.incr = false;
                        let t = std::mem::take(&mut self.paste);
                        out.push((win, Ev::Paste(String::from_utf8_lossy(&t).into_owned())));
                    } else {
                        self.paste.extend(d);
                    }
                }
            }
            30 => self.serve(p),
            31 => {
                let (win, sel, pr) = (g32(p, 8), g32(p, 12), g32(p, 20));
                if pr == 0 {
                    return;
                }
                let (ty, d) = self.take_prop(win, pr);
                if ty == self.a("INCR") {
                    self.incr = true;
                    self.paste.clear();
                } else if sel == self.a("XdndSelection") {
                    let (src, fin, act) = (self.drag.0, self.a("XdndFinished"), self.a("XdndActionCopy"));
                    self.client(src, src, fin, [win, 1, act, 0, 0], false);
                    let v = uris(&String::from_utf8_lossy(&d));
                    if !v.is_empty() {
                        out.push((win, Ev::Drop(v)));
                    }
                } else {
                    out.push((win, Ev::Paste(String::from_utf8_lossy(&d).into_owned())));
                }
            }
            33 => {
                let (win, ty, d) = (g32(p, 4), g32(p, 8), [g32(p, 12), g32(p, 16), g32(p, 20), g32(p, 24), g32(p, 28)]);
                let name = self.names.get(&ty).cloned().unwrap_or_default();
                match name.as_str() {
                    "WM_PROTOCOLS" if d[0] == self.a("WM_DELETE_WINDOW") => out.push((win, Ev::Close)),
                    "WM_PROTOCOLS" if d[0] == self.a("_NET_WM_PING") => self.client(self.root, self.root, ty, d, true),
                    "XdndEnter" => {
                        let want = self.a("text/uri-list");
                        let types = if d[1] & 1 != 0 { let l = self.a("XdndTypeList"); let s = self.send(Req::new(20, 0).d(d[0]).d(l).d(4).d(0).d(256)); self.reply(s).map(|r| r[32..].chunks_exact(4).map(|c| g32(c, 0)).collect()).unwrap_or_default() } else { d[2..].to_vec() };
                        self.drag = (d[0], d[1] >> 24, if types.contains(&want) { want } else { 0 }, 0, 0);
                    }
                    "XdndPosition" => {
                        let (ok, st, act) = (self.drag.2 != 0, self.a("XdndStatus"), self.a("XdndActionCopy"));
                        self.client(d[0], d[0], st, [win, ok as u32, 0, 0, if ok { act } else { 0 }], false);
                    }
                    "XdndDrop" => {
                        if self.drag.2 != 0 {
                            let r = Req::new(24, 0).d(win).d(self.a("XdndSelection")).d(self.drag.2).d(self.a("SCRIPTORA_SEL")).d(d[2]);
                            self.send(r);
                        } else {
                            let fin = self.a("XdndFinished");
                            self.client(d[0], d[0], fin, [win, 0, 0, 0, 0], false);
                        }
                    }
                    _ => {}
                }
            }
            34 if p[4] != 2 => {
                let (k0, n) = (self.keys.0, if self.keys.1 > 0 { self.keys.2.len() / self.keys.1 } else { 0 });
                if n > 0 {
                    self.keymap(k0, k0 + n as u32 - 1);
                }
            }
            _ => {}
        }
    }
    fn take_prop(&mut self, w: Wid, a: u32) -> (u32, Vec<u8>) {
        let s = self.send(Req::new(20, 1).d(w).d(a).d(0).d(0).d(0x1fffffff));
        match self.reply(s) {
            Some(r) => {
                let n = (g32(&r, 16) as usize * r[1] as usize / 8).min(r.len() - 32);
                (g32(&r, 8), r[32..32 + n].to_vec())
            }
            None => (0, Vec::new()),
        }
    }
    /// Alt program cere textul copiat de noi.
    fn serve(&mut self, p: &[u8]) {
        let (time, req, sel, target, prop) = (g32(p, 4), g32(p, 12), g32(p, 16), g32(p, 20), g32(p, 24));
        let prop = if prop == 0 { target } else { prop };
        let text = [self.a("UTF8_STRING"), self.a("text/plain;charset=utf-8"), self.a("TEXT"), 31];
        let mut ok = prop;
        if target == self.a("TARGETS") {
            let l: Vec<u32> = std::iter::once(target).chain(text).collect();
            self.prop(req, prop, 4, &l);
        } else if text.contains(&target) {
            let t = self.clip.clone().into_bytes();
            let t = &t[..t.len().min(self.max_req.saturating_sub(64))];
            self.prop8(req, prop, if target == text[2] { text[0] } else { target }, t);
        } else {
            ok = 0;
        }
        let mut r = Req::new(25, 0).d(req).d(0);
        r.0.extend([31, 0, 0, 0]);
        for v in [time, req, sel, target, ok, 0, 0] {
            r.0.extend(v.to_ne_bytes());
        }
        self.send(r);
        self.flush();
    }
    fn sym(&self, code: u32, group: usize, level: usize) -> u32 {
        let (k0, per, m) = (self.keys.0, self.keys.1, &self.keys.2);
        let row = match code.checked_sub(k0).map(|i| i as usize * per).and_then(|i| m.get(i..i + per)) {
            Some(r) => r,
            None => return 0,
        };
        let i = match (group, level) { (0, l @ 0..=1) => l, (1, l @ 0..=1) => 2 + l, (0, l) => 2 + l, (1, l) => 4 + l, (g, l) => 8 + (g - 2) * 4 + l };
        row.get(i).copied().unwrap_or(0)
    }
    fn key(&mut self, code: u32, st: u32) -> Option<(String, String)> {
        let (shift, lock, num, l3, group) = (st & 1 != 0, st & 2 != 0, st & 16 != 0, st & 0x80 != 0, (st >> 13 & 3) as usize);
        let g = if (0..4).any(|l| self.sym(code, group, l) != 0) { group } else { 0 };
        let base = l3 as usize * 2;
        let plain = self.sym(code, g, base);
        let pad = (0xff80..=0xffbd).contains(&self.sym(code, g, 1));
        let mut lvl = base + shift as usize;
        if pad {
            lvl = (num ^ shift) as usize;
        } else if lock && char_of(plain).map(|c| c.is_alphabetic()).unwrap_or(false) {
            lvl = base + (!shift) as usize;
        }
        let mut s = self.sym(code, g, lvl);
        if s == 0 {
            s = self.sym(code, g, base);
        }
        if s == 0 && l3 {
            s = self.sym(code, g, shift as usize);
        }
        let name = match s {
            0xff0d | 0xff8d => "Enter", 0xff1b => "Escape", 0xff08 => "Backspace", 0xffff | 0xff9f => "Delete", 0xff09 | 0xfe20 => "Tab", 0xff50 | 0xff95 => "Home", 0xff57 | 0xff9c => "End", 0xff51 | 0xff96 => "ArrowLeft", 0xff52 | 0xff97 => "ArrowUp",
            0xff53 | 0xff98 => "ArrowRight", 0xff54 | 0xff99 => "ArrowDown", 0xff55 | 0xff9a => "PageUp", 0xff56 | 0xff9b => "PageDown", 0xff63 | 0xff9e => "Insert", 0xff13 => "Pause", 0xff61 => "PrintScreen", 0xff67 => "ContextMenu",
            // telecomenzile de prezentare și tastele media
            0x1008ff26 => "BrowserBack", 0x1008ff27 => "BrowserForward", 0x1008ff14 => "MediaPlayPause", 0x1008ff16 => "MediaTrackPrevious", 0x1008ff17 => "MediaTrackNext",
            _ => "",
        };
        if !name.is_empty() {
            self.dead = None;
            return Some((name.into(), if name == "Enter" { "\n".into() } else { String::new() }));
        }
        if (0xffbe..=0xffd5).contains(&s) {
            return Some((format!("F{}", s - 0xffbe + 1), String::new()));
        }
        if (0xffe1..=0xffee).contains(&s) || (0xfe01..=0xfe13).contains(&s) || s == 0xff7f || s == 0xff20 {
            return None;
        }
        if let Some(d) = dead_of(s) {
            if self.dead.take() == Some(d) {
                return None;
            }
            self.dead = Some(d);
            return None;
        }
        let c = char_of(s)?;
        let text = match self.dead.take() {
            Some(d) => super::font::compose(&format!("{}{}", c, d)),
            None => c.to_string(),
        };
        // scurtăturile merg și pe aranjamente nelatine (rusă): se ia litera din primul aranjament
        let mut n = char_of(self.sym(code, g, 0)).unwrap_or(c);
        if !n.is_ascii() {
            n = char_of(self.sym(code, 0, 0)).filter(|c| c.is_ascii()).unwrap_or(n);
        }
        let name = if n == ' ' { "Space".to_string() } else if n.is_alphabetic() || n.is_ascii_digit() { n.to_uppercase().collect() } else { c.to_uppercase().collect() };
        Some((name, text))
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        self.awake(false);
        for w in &self.wins {
            if let Some(s) = &w.shm {
                unsafe { shmdt(s.ptr as *const c_void) };
            }
        }
    }
}
fn dead_of(s: u32) -> Option<char> {
    Some(match s { 0xfe50 => '\u{300}', 0xfe51 => '\u{301}', 0xfe52 => '\u{302}', 0xfe53 => '\u{303}', 0xfe55 => '\u{306}', 0xfe57 => '\u{308}', 0xfe58 => '\u{30a}', 0xfe59 => '\u{30b}', 0xfe5a => '\u{30c}', 0xfe5b => '\u{327}', 0xfe6e => '\u{326}', _ => return None })
}
fn char_of(s: u32) -> Option<char> {
    match s {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(s),
        0x0100_0000..=0x0110_ffff => char::from_u32(s - 0x0100_0000),
        0xffaa..=0xffb9 => char::from_u32(s - 0xff80),
        0xff80 => Some(' '),
        0x1c3 => Some('Ă'), 0x1e3 => Some('ă'), 0x1aa => Some('Ș'), 0x1ba => Some('ș'), 0x1de => Some('Ț'), 0x1fe => Some('ț'),
        0x1a3 => Some('Ł'), 0x1b3 => Some('ł'), 0x1a1 => Some('Ą'), 0x1b1 => Some('ą'), 0x1ca => Some('Ę'), 0x1ea => Some('ę'), 0x1c6 => Some('Ć'), 0x1e6 => Some('ć'), 0x1d1 => Some('Ń'), 0x1f1 => Some('ń'), 0x1a6 => Some('Ś'), 0x1b6 => Some('ś'),
        0x1ac => Some('Ź'), 0x1bc => Some('ź'), 0x1af => Some('Ż'), 0x1bf => Some('ż'), 0x1a9 => Some('Š'), 0x1b9 => Some('š'), 0x1ae => Some('Ž'), 0x1be => Some('ž'), 0x1c8 => Some('Č'), 0x1e8 => Some('č'), 0x1d5 => Some('Ő'), 0x1f5 => Some('ő'), 0x1db => Some('Ű'), 0x1fb => Some('ű'),
        0x6c0..=0x6ff => "юабцдефгхийклмнопярстужвьызшэщчъЮАБЦДЕФГХИЙКЛМНОПЯРСТУЖВЬЫЗШЭЩЧЪ".chars().nth(s as usize - 0x6c0),
        0x6a3 => Some('ё'), 0x6b3 => Some('Ё'), 0x6a4 => Some('є'), 0x6b4 => Some('Є'), 0x6a6 => Some('і'), 0x6b6 => Some('І'), 0x6a7 => Some('ї'), 0x6b7 => Some('Ї'),
        0x20ac => Some('€'), 0xafe => Some('„'), 0xad2 => Some('“'), 0xad3 => Some('”'), 0xad0 => Some('‘'), 0xad1 => Some('’'), 0xaaa => Some('–'), 0xaa9 => Some('—'), 0xaae => Some('…'),
        _ => None,
    }
}
