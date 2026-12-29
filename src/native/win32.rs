//! Windows 7, 10 și 11, vorbit direct (user32, gdi32, shell32), fără biblioteci. Aceeași interfață ca x11.rs.
//! `cargo check --features wincheck` îi verifică tipurile și pe Linux.
use super::gfx::Frame;
use super::plat::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::os::raw::c_void;
use std::path::PathBuf;
use std::time::{Duration, Instant};

type H = isize; // orice „handle”
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Pt {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rc {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: H,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    pt: Pt,
    private: u32,
}
#[repr(C)]
struct WndClass {
    size: u32,
    style: u32,
    proc_: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    cls_extra: i32,
    wnd_extra: i32,
    inst: H,
    icon: H,
    cursor: H,
    brush: H,
    menu: *const u16,
    name: *const u16,
    icon_sm: H,
}
#[repr(C)]
struct MonInfo {
    size: u32,
    mon: Rc,
    work: Rc,
    flags: u32,
    dev: [u16; 32],
}
#[repr(C)]
struct BmpInfo {
    size: u32,
    w: i32,
    h: i32,
    planes: u16,
    bits: u16,
    comp: u32,
    image: u32,
    xppm: i32,
    yppm: i32,
    used: u32,
    important: u32,
    colors: [u32; 3],
}
#[repr(C)]
struct Track {
    size: u32,
    flags: u32,
    hwnd: H,
    hover: u32,
}
#[repr(C)]
struct MinMax {
    reserved: Pt,
    max_size: Pt,
    max_pos: Pt,
    min_track: Pt,
    max_track: Pt,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Placement {
    len: u32,
    flags: u32,
    show: u32,
    min: Pt,
    max: Pt,
    normal: Rc,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, cls: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: *mut c_void) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(h: H) -> i32;
    fn ShowWindow(h: H, c: i32) -> i32;
    fn PeekMessageW(m: *mut Msg, h: H, a: u32, b: u32, rm: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn MsgWaitForMultipleObjectsEx(n: u32, hs: *const H, ms: u32, wake: u32, flags: u32) -> u32;
    fn GetDC(h: H) -> H;
    fn ReleaseDC(h: H, dc: H) -> i32;
    fn SetWindowTextW(h: H, s: *const u16) -> i32;
    fn GetClientRect(h: H, r: *mut Rc) -> i32;
    fn GetWindowRect(h: H, r: *mut Rc) -> i32;
    fn AdjustWindowRectEx(r: *mut Rc, style: u32, menu: i32, ex: u32) -> i32;
    fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, hh: i32, flags: u32) -> i32;
    fn SetWindowLongW(h: H, i: i32, v: i32) -> i32;
    fn GetWindowLongW(h: H, i: i32) -> i32;
    fn GetWindowPlacement(h: H, p: *mut Placement) -> i32;
    fn SetWindowPlacement(h: H, p: *const Placement) -> i32;
    fn MonitorFromWindow(h: H, f: u32) -> H;
    fn GetMonitorInfoW(m: H, i: *mut MonInfo) -> i32;
    fn EnumDisplayMonitors(dc: H, r: *const Rc, f: unsafe extern "system" fn(H, H, *const Rc, isize) -> i32, d: isize) -> i32;
    fn EnumDisplaySettingsW(dev: *const u16, mode: u32, dm: *mut c_void) -> i32;
    fn SetForegroundWindow(h: H) -> i32;
    fn SetCapture(h: H) -> H;
    fn ReleaseCapture() -> i32;
    fn TrackMouseEvent(t: *mut Track) -> i32;
    fn LoadCursorW(inst: H, n: *const u16) -> H;
    fn SetCursor(c: H) -> H;
    fn GetKeyState(k: i32) -> i16;
    fn MapVirtualKeyW(c: u32, t: u32) -> u32;
    fn ScreenToClient(h: H, p: *mut Pt) -> i32;
    fn ClientToScreen(h: H, p: *mut Pt) -> i32;
    fn ValidateRect(h: H, r: *const Rc) -> i32;
    fn OpenClipboard(h: H) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(f: u32, h: H) -> H;
    fn GetClipboardData(f: u32) -> H;
    fn SetProcessDPIAware() -> i32;
    fn CreateIconFromResourceEx(d: *const u8, n: u32, icon: i32, ver: u32, w: i32, h: i32, f: u32) -> H;
}
#[link(name = "gdi32")]
extern "system" {
    fn SetDIBitsToDevice(dc: H, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, start: u32, lines: u32, bits: *const c_void, i: *const BmpInfo, usage: u32) -> i32;
    fn GetDeviceCaps(dc: H, i: i32) -> i32;
    fn GetStockObject(i: i32) -> H;
}
#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(h: H, on: i32);
    fn DragQueryFileW(d: H, i: u32, s: *mut u16, n: u32) -> u32;
    fn DragFinish(d: H);
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(n: *const u16) -> H;
    fn LoadLibraryW(n: *const u16) -> H;
    fn GetProcAddress(m: H, n: *const u8) -> *const c_void;
    fn CreateEventW(a: *const c_void, manual: i32, init: i32, n: *const u16) -> H;
    fn SetEvent(h: H) -> i32;
    fn GlobalAlloc(f: u32, n: usize) -> H;
    fn GlobalLock(h: H) -> *mut c_void;
    fn GlobalUnlock(h: H) -> i32;
    fn SetThreadExecutionState(f: u32) -> u32;
}

const WINDOWED: u32 = 0x00CF_0000; // WS_OVERLAPPEDWINDOW
const POPUP: u32 = 0x8000_0000;
const VISIBLE: u32 = 0x1000_0000;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
/// Ce știe procedura ferestrei: doar evenimente și starea de care depind răspunsurile date pe loc.
#[derive(Default)]
struct Shared {
    q: VecDeque<(Wid, Ev)>,
    wins: Vec<W>,
}
struct W {
    id: Wid,
    hwnd: H,
    size: (usize, usize),
    min: (i32, i32),
    cursor: Cursor,
    inside: bool,
    full: Option<(u32, Placement)>,
    click: (Instant, f32, f32, u8, u32),
}
thread_local! {
    static SH: RefCell<Shared> = RefCell::new(Shared::default());
}
/// Procedura poate fi chemată din nou chiar în timpul altui apel; împrumutul e mereu scurt, iar dacă e ocupat se renunță.
fn with<T>(f: impl FnOnce(&mut Shared) -> T) -> Option<T> {
    SH.with(|s| s.try_borrow_mut().ok().map(|mut s| f(&mut s)))
}
fn push(hwnd: H, e: Ev) {
    with(|s| {
        if let Some(id) = s.wins.iter().find(|w| w.hwnd == hwnd).map(|w| w.id) {
            s.q.push_back((id, e));
        }
    });
}
fn mods() -> Mods {
    let d = |k: i32| unsafe { GetKeyState(k) } < 0;
    Mods { ctrl: d(0x11), shift: d(0x10), alt: d(0x12), meta: d(0x5B) || d(0x5C) }
}
fn point(l: isize) -> (f32, f32) {
    ((l & 0xffff) as u16 as i16 as f32, (l >> 16 & 0xffff) as u16 as i16 as f32)
}
/// Numele tastelor, aceleași ca în scurtăturile din panoul web.
fn key_name(vk: usize) -> String {
    let n = match vk {
        0x0D => "Enter", 0x1B => "Escape", 0x08 => "Backspace", 0x2E => "Delete", 0x09 => "Tab", 0x24 => "Home", 0x23 => "End", 0x25 => "ArrowLeft", 0x26 => "ArrowUp", 0x27 => "ArrowRight", 0x28 => "ArrowDown", 0x21 => "PageUp", 0x22 => "PageDown", 0x2D => "Insert", 0x20 => "Space",
        0x13 => "Pause", 0x5D => "ContextMenu", 0xA6 => "BrowserBack", 0xA7 => "BrowserForward", 0xB0 => "MediaTrackNext", 0xB1 => "MediaTrackPrevious", 0xB3 => "MediaPlayPause", _ => "",
    };
    if !n.is_empty() {
        return n.into();
    }
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => (vk as u8 as char).to_string(),
        0x60..=0x69 => ((b'0' + (vk - 0x60) as u8) as char).to_string(),
        _ => char::from_u32(unsafe { MapVirtualKeyW(vk as u32, 2) } & 0x7fff_ffff).filter(|c| !c.is_control()).map(|c| c.to_uppercase().collect()).unwrap_or_default(),
    }
}
unsafe extern "system" fn proc_(h: H, m: u32, w: usize, l: isize) -> isize {
    match m {
        0x0010 => {
            push(h, Ev::Close);
            return 0;
        }
        0x0014 => return 1, // fundalul îl desenăm noi
        0x000F => {
            ValidateRect(h, std::ptr::null());
            push(h, Ev::Expose);
            return 0;
        }
        0x0005 if w != 1 => {
            let s = ((l & 0xffff) as usize, (l >> 16 & 0xffff) as usize);
            with(|sh| {
                if let Some(x) = sh.wins.iter_mut().find(|x| x.hwnd == h) {
                    x.size = s;
                    let id = x.id;
                    sh.q.push_back((id, Ev::Resize(s.0, s.1)));
                }
            });
            return 0;
        }
        0x0007 | 0x0008 => push(h, Ev::Focus(m == 7)),
        0x0024 => {
            let min = with(|s| s.wins.iter().find(|x| x.hwnd == h).map(|x| x.min)).flatten();
            if let Some(q) = min {
                let i = &mut *(l as *mut MinMax);
                i.min_track = Pt { x: q.0, y: q.1 };
                return 0;
            }
        }
        0x0100 | 0x0104 => {
            // textul scris de tastă: mesajele WM_CHAR puse în coadă de TranslateMessage
            let mut t: Vec<u16> = Vec::new();
            let mut c = Msg::default();
            while PeekMessageW(&mut c, h, 0x0102, 0x0102, 1) != 0 || PeekMessageW(&mut c, h, 0x0106, 0x0106, 1) != 0 {
                t.push(c.w as u16);
            }
            let text: String = String::from_utf16_lossy(&t).chars().filter(|c| !c.is_control()).collect();
            let name = key_name(w);
            let mut md = mods();
            if md.ctrl && md.alt && !text.is_empty() {
                (md.ctrl, md.alt) = (false, false); // AltGr scrie litere, nu e o scurtătură
            }
            if !(0x10..=0x12).contains(&w) && !matches!(w, 0x14 | 0x5B | 0x5C | 0x90 | 0x91 | 0xE5) && (!name.is_empty() || !text.is_empty()) {
                let name = if name.is_empty() { text.to_uppercase() } else { name };
                push(h, Ev::Key { text: if name == "Enter" { "\n".into() } else { text }, name, mods: md });
            }
            // Alt+F4 rămâne al sistemului
            if m == 0x0100 || w != 0x73 {
                return 0;
            }
        }
        0x0106 => return 0,
        // Alt singur nu deschide meniul ferestrei (tasta următoare s-ar pierde)
        0x0105 if w == 0x12 => return 0,
        0x0112 if w & 0xfff0 == 0xF100 => return 0,
        0x0200 => {
            let (x, y) = point(l);
            let first = with(|s| s.wins.iter_mut().find(|x| x.hwnd == h).map(|x| !std::mem::replace(&mut x.inside, true))).flatten().unwrap_or(false);
            if first {
                let mut t = Track { size: std::mem::size_of::<Track>() as u32, flags: 2, hwnd: h, hover: 0 };
                TrackMouseEvent(&mut t);
            }
            push(h, Ev::Move(x, y));
            return 0;
        }
        0x02A3 => {
            with(|s| s.wins.iter_mut().filter(|x| x.hwnd == h).for_each(|x| x.inside = false));
            push(h, Ev::Leave);
            return 0;
        }
        0x0201 | 0x0204 | 0x0207 | 0x0203 | 0x0206 | 0x0209 => {
            let (x, y) = point(l);
            let btn = match m { 0x0201 | 0x0203 => 1, 0x0204 | 0x0206 => 3, _ => 2 };
            SetCapture(h);
            let md = mods();
            with(|s| {
                if let Some(q) = s.wins.iter_mut().find(|q| q.hwnd == h) {
                    let c = &mut q.click;
                    let near = c.0.elapsed() < Duration::from_millis(450) && (c.1 - x).abs() < 5.0 && (c.2 - y).abs() < 5.0 && c.3 == btn;
                    *c = (Instant::now(), x, y, btn, if near { c.4 + 1 } else { 1 });
                    let (id, clicks) = (q.id, c.4);
                    s.q.push_back((id, Ev::Down { x, y, btn, mods: md, clicks }));
                }
            });
            return 0;
        }
        0x0202 | 0x0205 | 0x0208 => {
            let (x, y) = point(l);
            ReleaseCapture();
            push(h, Ev::Up { x, y, btn: match m { 0x0202 => 1, 0x0205 => 3, _ => 2 } });
            return 0;
        }
        0x020A | 0x020E => {
            let (x, y) = point(l);
            let mut p = Pt { x: x as i32, y: y as i32 };
            ScreenToClient(h, &mut p);
            let d = (w >> 16 & 0xffff) as u16 as i16 as f32 / 120.0;
            let md = mods();
            let (dx, dy) = if m == 0x020E { (d, 0.0) } else if md.shift { (-d, 0.0) } else { (0.0, -d) };
            push(h, Ev::Wheel { x: p.x as f32, y: p.y as f32, dx, dy, mods: md });
            return 0;
        }
        0x0020 if l & 0xffff == 1 => {
            if let Some(c) = with(|s| s.wins.iter().find(|x| x.hwnd == h).map(|x| x.cursor)).flatten() {
                SetCursor(system_cursor(c));
                return 1;
            }
        }
        0x0233 => {
            let d = w as H;
            let n = DragQueryFileW(d, u32::MAX, std::ptr::null_mut(), 0);
            let mut v = Vec::new();
            for i in 0..n {
                let k = DragQueryFileW(d, i, std::ptr::null_mut(), 0) as usize;
                let mut b = vec![0u16; k + 1];
                DragQueryFileW(d, i, b.as_mut_ptr(), b.len() as u32);
                v.push(PathBuf::from(String::from_utf16_lossy(&b[..k])));
            }
            DragFinish(d);
            push(h, Ev::Drop(v));
            return 0;
        }
        0x02E0 => {
            // fereastra a trecut pe un ecran cu altă densitate: Windows spune ce mărime să aibă
            let r = *(l as *const Rc);
            SetWindowPos(h, 0, r.l, r.t, r.r - r.l, r.b - r.t, 0x0014);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}
fn system_cursor(c: Cursor) -> H {
    let n = match c { Cursor::Arrow => 32512, Cursor::Hand => 32649, Cursor::Text => 32513, Cursor::ResizeH => 32644, Cursor::ResizeV => 32645, Cursor::Move => 32646, Cursor::None => return 0 };
    unsafe { LoadCursorW(0, n as usize as *const u16) }
}
#[derive(Clone)]
pub struct Waker(H);
impl Waker {
    pub fn wake(&self) {
        unsafe { SetEvent(self.0) };
    }
}
pub struct Display {
    inst: H,
    event: H,
    icon: H,
    next: Wid,
    pub scale: f32,
    awake: bool,
}
impl Display {
    pub fn open() -> Result<Display, String> {
        unsafe {
            // densitatea ecranului: pe fiecare monitor (Windows 8.1+), altfel cea a sistemului
            let sh = LoadLibraryW(wide("shcore.dll").as_ptr());
            let f = if sh != 0 { GetProcAddress(sh, b"SetProcessDpiAwareness\0".as_ptr()) } else { std::ptr::null() };
            if !f.is_null() {
                let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
                f(2);
            } else {
                SetProcessDPIAware();
            }
            let inst = GetModuleHandleW(std::ptr::null());
            let png = crate::files::embedded("assets/icon.png").unwrap_or(&[]);
            let icon = if png.is_empty() { 0 } else { CreateIconFromResourceEx(png.as_ptr(), png.len() as u32, 1, 0x0003_0000, 0, 0, 0) };
            let name = wide("Scriptora");
            let c = WndClass { size: std::mem::size_of::<WndClass>() as u32, style: 0, proc_, cls_extra: 0, wnd_extra: 0, inst, icon, cursor: 0, brush: GetStockObject(4), menu: std::ptr::null(), name: name.as_ptr(), icon_sm: icon };
            RegisterClassExW(&c); // a doua oară (fereastra de proiecție) clasa există deja
            let dc = GetDC(0);
            let dpi = GetDeviceCaps(dc, 88);
            ReleaseDC(0, dc);
            let scale = std::env::var("SCRIPTORA_SCALE").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(dpi as f32 / 96.0).clamp(0.5, 4.0);
            Ok(Display { inst, event: CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()), icon, next: 1, scale, awake: false })
        }
    }
    fn hwnd(&self, w: Wid) -> H {
        with(|s| s.wins.iter().find(|x| x.id == w).map(|x| x.hwnd)).flatten().unwrap_or(0)
    }
    pub fn waker(&self) -> Waker {
        Waker(self.event)
    }
    pub fn window(&mut self, o: &WinOpt) -> Wid {
        unsafe {
            let mut r = Rc { l: 0, t: 0, r: o.w as i32, b: o.h as i32 };
            AdjustWindowRectEx(&mut r, WINDOWED, 0, 0);
            let (x, y) = o.x.map(|p| (p.0 + if o.full { 0 } else { r.l }, p.1 + if o.full { 0 } else { r.t })).unwrap_or((i32::MIN, i32::MIN));
            let title = wide(o.title);
            let h = CreateWindowExW(0, wide("Scriptora").as_ptr(), title.as_ptr(), WINDOWED, x, y.max(if y == i32::MIN { y } else { 0 }), r.r - r.l, r.b - r.t, 0, 0, self.inst, std::ptr::null_mut());
            let id = self.next;
            self.next += 1;
            let old = Instant::now().checked_sub(Duration::from_secs(9)).unwrap_or_else(Instant::now);
            with(|s| s.wins.push(W { id, hwnd: h, size: (o.w, o.h), min: (o.min.0 as i32, o.min.1 as i32), cursor: Cursor::Arrow, inside: false, full: None, click: (old, 0.0, 0.0, 0, 0) }));
            // bara de titlu întunecată (Windows 10 2004+, ignorată în rest)
            let dwm = LoadLibraryW(wide("dwmapi.dll").as_ptr());
            let f = if dwm != 0 { GetProcAddress(dwm, b"DwmSetWindowAttribute\0".as_ptr()) } else { std::ptr::null() };
            if !f.is_null() {
                let f: unsafe extern "system" fn(H, u32, *const i32, u32) -> i32 = std::mem::transmute(f);
                f(h, 20, &1, 4);
            }
            DragAcceptFiles(h, 1);
            if o.full {
                self.fullscreen(id, true);
            }
            ShowWindow(h, if o.max && !o.full { 3 } else { 5 });
            let mut c = Rc::default();
            GetClientRect(h, &mut c);
            with(|s| {
                if let Some(w) = s.wins.iter_mut().find(|w| w.id == id) {
                    w.size = (c.r.max(1) as usize, c.b.max(1) as usize);
                }
            });
            let _ = self.icon;
            id
        }
    }
    pub fn title(&mut self, w: Wid, t: &str) {
        unsafe { SetWindowTextW(self.hwnd(w), wide(t).as_ptr()) };
    }
    pub fn fullscreen(&mut self, w: Wid, on: bool) {
        let h = self.hwnd(w);
        if h == 0 || on == self.is_full(w) {
            return;
        }
        unsafe {
            if on {
                let mut p = Placement { len: std::mem::size_of::<Placement>() as u32, flags: 0, show: 0, min: Pt::default(), max: Pt::default(), normal: Rc::default() };
                GetWindowPlacement(h, &mut p);
                let st = GetWindowLongW(h, -16) as u32;
                with(|s| s.wins.iter_mut().filter(|x| x.id == w).for_each(|x| x.full = Some((st, p))));
                let mut i: MonInfo = std::mem::zeroed();
                i.size = std::mem::size_of::<MonInfo>() as u32;
                GetMonitorInfoW(MonitorFromWindow(h, 2), &mut i);
                SetWindowLongW(h, -16, (st & !WINDOWED | POPUP) as i32);
                SetWindowPos(h, 0, i.mon.l, i.mon.t, i.mon.r - i.mon.l, i.mon.b - i.mon.t, 0x0020 | 0x0040);
            } else if let Some((st, p)) = with(|s| s.wins.iter_mut().find(|x| x.id == w).and_then(|x| x.full.take())).flatten() {
                SetWindowLongW(h, -16, (st | WINDOWED | VISIBLE) as i32);
                SetWindowPlacement(h, &p);
                SetWindowPos(h, 0, 0, 0, 0, 0, 0x0020 | 0x0001 | 0x0002 | 0x0004);
            }
        }
    }
    /// Mută fereastra pe alt ecran (sau înapoi într-o fereastră obișnuită).
    pub fn put(&mut self, w: Wid, at: (i32, i32), size: (usize, usize), full: bool) {
        self.fullscreen(w, false);
        unsafe {
            let mut r = Rc { l: 0, t: 0, r: size.0 as i32, b: size.1 as i32 };
            AdjustWindowRectEx(&mut r, WINDOWED, 0, 0);
            SetWindowPos(self.hwnd(w), 0, at.0 + r.l, (at.1 + r.t).max(if full { i32::MIN } else { 0 }), r.r - r.l, r.b - r.t, 0x0004 | 0x0010);
        }
        if full {
            self.fullscreen(w, true);
        }
    }
    pub fn is_full(&self, w: Wid) -> bool {
        with(|s| s.wins.iter().any(|x| x.id == w && x.full.is_some())).unwrap_or(false)
    }
    pub fn raise(&mut self, w: Wid) {
        unsafe {
            let h = self.hwnd(w);
            let mut p = Placement { len: std::mem::size_of::<Placement>() as u32, flags: 0, show: 0, min: Pt::default(), max: Pt::default(), normal: Rc::default() };
            GetWindowPlacement(h, &mut p);
            if p.show == 2 {
                ShowWindow(h, 9); // era minimizată
            }
            SetForegroundWindow(h);
        }
    }
    pub fn close(&mut self, w: Wid) {
        let h = self.hwnd(w);
        with(|s| s.wins.retain(|x| x.id != w));
        unsafe { DestroyWindow(h) };
    }
    pub fn cursor(&mut self, w: Wid, c: Cursor) {
        let new = with(|s| s.wins.iter_mut().find(|x| x.id == w).map(|x| std::mem::replace(&mut x.cursor, c) != c && x.inside)).flatten().unwrap_or(false);
        if new {
            unsafe { SetCursor(system_cursor(c)) };
        }
    }
    pub fn monitors(&mut self) -> Vec<Monitor> {
        unsafe extern "system" fn each(m: H, _: H, _: *const Rc, d: isize) -> i32 {
            let v = &mut *(d as *mut Vec<Monitor>);
            let mut i: MonInfo = std::mem::zeroed();
            i.size = std::mem::size_of::<MonInfo>() as u32;
            if GetMonitorInfoW(m, &mut i) != 0 {
                // DEVMODEW are 220 de octeți: mărimea la 68, frecvența la 184
                let mut dm = [0u32; 55];
                dm[17] = 220;
                let ok = EnumDisplaySettingsW(i.dev.as_ptr(), u32::MAX, dm.as_mut_ptr() as *mut c_void) != 0;
                let hz = if ok { dm[46] as f32 } else { 60.0 };
                v.push(Monitor { x: i.mon.l, y: i.mon.t, w: i.mon.r - i.mon.l, h: i.mon.b - i.mon.t, primary: i.flags & 1 != 0, hz: if (20.0..=1000.0).contains(&hz) { hz } else { 60.0 } });
            }
            1
        }
        let mut v: Vec<Monitor> = Vec::new();
        unsafe { EnumDisplayMonitors(0, std::ptr::null(), each, &mut v as *mut _ as isize) };
        if v.is_empty() {
            v.push(Monitor { x: 0, y: 0, w: 1280, h: 720, primary: true, hz: 60.0 });
        }
        v
    }
    pub fn size(&self, w: Wid) -> (usize, usize) {
        with(|s| s.wins.iter().find(|x| x.id == w).map(|x| x.size)).flatten().unwrap_or((1, 1))
    }
    pub fn origin(&mut self, w: Wid) -> (i32, i32) {
        let mut p = Pt { x: 40, y: 40 };
        unsafe { ClientToScreen(self.hwnd(w), &mut p) };
        let mut r = Rc::default();
        unsafe { GetWindowRect(self.hwnd(w), &mut r) };
        (p.x, p.y)
    }
    pub fn copy(&mut self, s: &str) {
        let t = wide(&s.replace('\n', "\r\n"));
        unsafe {
            if OpenClipboard(0) == 0 {
                return;
            }
            EmptyClipboard();
            let g = GlobalAlloc(2, t.len() * 2);
            let p = GlobalLock(g) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len());
                GlobalUnlock(g);
                SetClipboardData(13, g);
            }
            CloseClipboard();
        }
    }
    pub fn paste(&mut self, w: Wid) {
        let mut out = None;
        unsafe {
            if OpenClipboard(0) == 0 {
                return;
            }
            let g = GetClipboardData(13);
            let p = if g != 0 { GlobalLock(g) as *const u16 } else { std::ptr::null() };
            if !p.is_null() {
                let mut n = 0;
                while *p.add(n) != 0 {
                    n += 1;
                }
                out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
                GlobalUnlock(g);
            }
            CloseClipboard();
        }
        if let Some(t) = out {
            with(|s| s.q.push_back((w, Ev::Paste(t))));
            self.waker().wake();
        }
    }
    /// Cât timp proiecția e pornită, ecranul nu se stinge.
    pub fn awake(&mut self, on: bool) {
        if on != self.awake {
            self.awake = on;
            unsafe { SetThreadExecutionState(if on { 0x8000_0003 } else { 0x8000_0000 }) };
        }
    }
    pub fn present(&mut self, w: Wid, c: &Frame, dirty: &[[i32; 4]]) {
        let h = self.hwnd(w);
        if h == 0 || c.w == 0 {
            return;
        }
        unsafe {
            let dc = GetDC(h);
            for r in dirty {
                let (x0, y0) = (r[0].max(0), r[1].max(0));
                let (x1, y1) = (r[2].min(c.w as i32), r[3].min(c.h as i32));
                if x0 >= x1 || y0 >= y1 {
                    continue;
                }
                // imaginea trimisă e doar fâșia de rânduri schimbate; înălțimea negativă = de sus în jos
                let i = BmpInfo { size: 40, w: c.w as i32, h: -(y1 - y0), planes: 1, bits: 32, comp: 0, image: 0, xppm: 0, yppm: 0, used: 0, important: 0, colors: [0; 3] };
                SetDIBitsToDevice(dc, x0, y0, (x1 - x0) as u32, (y1 - y0) as u32, x0, 0, 0, (y1 - y0) as u32, c.px[y0 as usize * c.w..].as_ptr() as *const c_void, &i, 0);
            }
            ReleaseDC(h, dc);
        }
    }
    pub fn poll(&mut self, wait: Duration) -> Result<Vec<(Wid, Ev)>, String> {
        unsafe {
            let empty = with(|s| s.q.is_empty()).unwrap_or(true);
            if empty && !wait.is_zero() {
                let ms = wait.as_micros().div_ceil(1000).min(60_000) as u32;
                MsgWaitForMultipleObjectsEx(1, &self.event, ms, 0x04FF, 4);
            }
            let mut m = Msg::default();
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        let mut out: Vec<(Wid, Ev)> = Vec::new();
        for e in with(|s| std::mem::take(&mut s.q)).unwrap_or_default() {
            if let Some(l) = out.last_mut() {
                if l.0 == e.0 && matches!((&l.1, &e.1), (Ev::Move(..), Ev::Move(..)) | (Ev::Resize(..), Ev::Resize(..)) | (Ev::Expose, Ev::Expose)) {
                    *l = e;
                    continue;
                }
            }
            out.push(e);
        }
        Ok(out)
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        self.awake(false);
    }
}
/// Mărimile din documentația Windows, verificate la compilare.
#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::size_of as z;
    assert!(z::<Msg>() == 48 && z::<WndClass>() == 80 && z::<MonInfo>() == 104 && z::<Placement>() == 44 && z::<Track>() == 24 && z::<MinMax>() == 40 && z::<BmpInfo>() == 52);
};
