//! Android: ferestrele sunt suprafețe primite de la partea de Java (android/src), iar aceasta se cheamă cu comenzi scurte.
//! Panoul are locul 0 (ecranul telefonului), proiecția locul 1 (proiectorul). Aici stă și tot ce ține de JNI.
use super::gfx::Frame;
use super::plat::*;
use super::ui::Field;
use std::ffi::{c_char, c_void, CString};
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

// ---------------------------------------------------------------- ANativeWindow
#[repr(C)]
struct Buf {
    w: i32,
    h: i32,
    stride: i32,
    format: i32,
    bits: *mut u32,
    pad: [u32; 6],
}
#[link(name = "android")]
extern "C" {
    fn ANativeWindow_fromSurface(env: Env, surface: *mut c_void) -> *mut c_void;
    fn ANativeWindow_release(w: *mut c_void);
    fn ANativeWindow_setBuffersGeometry(w: *mut c_void, width: i32, height: i32, format: i32) -> i32;
    fn ANativeWindow_lock(w: *mut c_void, out: *mut Buf, dirty: *mut [i32; 4]) -> i32;
    fn ANativeWindow_unlockAndPost(w: *mut c_void) -> i32;
}
#[link(name = "log")]
extern "C" {
    fn __android_log_write(prio: i32, tag: *const c_char, text: *const c_char) -> i32;
}
pub fn log(s: &str) {
    if let Ok(t) = CString::new(s.replace('\0', " ")) {
        unsafe { __android_log_write(4, c"Scriptora".as_ptr(), t.as_ptr()) };
    }
}

// ---------------------------------------------------------------- JNI: doar funcțiile folosite, după numărul lor din jni.h
type Env = *mut *const [*const c_void; 235];
type Vm = *mut *const [*const c_void; 8];
type Obj = *mut c_void;
macro_rules! jni {
    ($env:expr, $n:literal, ($($t:ty),*) $(-> $r:ty)?, $($a:expr),*) => {
        (std::mem::transmute::<*const c_void, unsafe extern "system" fn(Env $(, $t)*) $(-> $r)?>((**$env)[$n]))($env $(, $a)*)
    };
}
struct Java {
    vm: Vm,
    class: Obj,
    call: *mut c_void,
}
unsafe impl Send for Java {}
unsafe impl Sync for Java {}
static JAVA: OnceLock<Java> = OnceLock::new();

/// Octeții unui `byte[]`: textele trec așa, ca UTF-8 curat.
unsafe fn bytes(env: Env, a: Obj) -> Vec<u8> {
    if a.is_null() {
        return Vec::new();
    }
    let n = jni!(env, 171, (Obj) -> i32, a).max(0);
    let mut v = vec![0u8; n as usize];
    jni!(env, 200, (Obj, i32, i32, *mut u8), a, 0, n, v.as_mut_ptr());
    v
}
unsafe fn text(env: Env, a: Obj) -> String {
    String::from_utf8_lossy(&bytes(env, a)).into_owned()
}
/// Trimite o comandă părții de Java, din orice fir. Firul se desprinde imediat: Android nu iartă un fir terminat încă legat.
fn command(s: &str) {
    let j = match JAVA.get() {
        Some(j) => j,
        None => return,
    };
    unsafe {
        let f = **j.vm;
        let mut env: Env = null_mut();
        let has = std::mem::transmute::<*const c_void, unsafe extern "system" fn(Vm, *mut Env, i32) -> i32>(f[6])(j.vm, &mut env, 0x0001_0006) == 0;
        if !has && std::mem::transmute::<*const c_void, unsafe extern "system" fn(Vm, *mut Env, *mut c_void) -> i32>(f[4])(j.vm, &mut env, null_mut()) != 0 {
            return;
        }
        let a = jni!(env, 176, (i32) -> Obj, s.len() as i32);
        if !a.is_null() {
            jni!(env, 208, (Obj, i32, i32, *const u8), a, 0, s.len() as i32, s.as_ptr());
            let args = [a];
            jni!(env, 143, (Obj, *mut c_void, *const Obj), j.class, j.call, args.as_ptr());
        }
        if jni!(env, 228, () -> u8,) != 0 {
            jni!(env, 17, (),);
        }
        if !a.is_null() {
            jni!(env, 23, (Obj), a);
        }
        if !has {
            std::mem::transmute::<*const c_void, unsafe extern "system" fn(Vm) -> i32>(f[5])(j.vm);
        }
    }
}

// ---------------------------------------------------------------- ce știm despre ecrane
enum Msg {
    Ev(Ev),
    Lost,
    Wake,
}
struct Slot {
    win: *mut c_void,
    geo: (usize, usize),
}
unsafe impl Send for Slot {}
static SLOTS: [Mutex<Slot>; 2] = [const { Mutex::new(Slot { win: null_mut(), geo: (0, 0) }) }; 2];
static BOXES: Mutex<[Option<Sender<Msg>>; 2]> = Mutex::new([None, None]);
static FIRST: Mutex<Option<Receiver<Msg>>> = Mutex::new(None);
#[derive(Clone, Copy, Default)]
struct Screens {
    scale: f32,
    phone: (i32, i32, f32),
    other: Option<(i32, i32, f32)>,
}
static SCREENS: Mutex<Screens> = Mutex::new(Screens { scale: 1.0, phone: (1080, 2340, 60.0), other: None });
static RUNNING: AtomicBool = AtomicBool::new(false);
static APP: OnceLock<Arc<crate::state::App>> = OnceLock::new();

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn send(i: usize, m: Msg) {
    if let Some(t) = &lock(&BOXES)[i] {
        let _ = t.send(m);
    }
}
/// Un proiector 4K primește o imagine de cel mult 1920 px lățime, mărită de sistem: telefonul desenează mai repede, iar textul rămâne clar.
fn cap(w: i32, h: i32) -> (i32, i32) {
    let k = (1920.0 / w.max(1) as f32).min(1200.0 / h.max(1) as f32).min(1.0);
    ((w as f32 * k).round() as i32, (h as f32 * k).round() as i32)
}

#[derive(Clone)]
pub struct Waker(Sender<Msg>);
impl Waker {
    pub fn wake(&self) {
        let _ = self.0.send(Msg::Wake);
    }
}
pub struct Display {
    who: usize,
    pub scale: f32,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    size: (usize, usize),
    /// Ce crede tastatura telefonului că este în câmp.
    field: Option<Field>,
}
impl Display {
    pub fn open() -> Result<Display, String> {
        let scale = lock(&SCREENS).scale;
        if let Some(rx) = lock(&FIRST).take() {
            let tx = lock(&BOXES)[0].clone().ok_or("pornire greșită")?;
            return Ok(Display { who: 0, scale, tx, rx, size: (0, 0), field: None });
        }
        let (tx, rx) = channel();
        lock(&BOXES)[1] = Some(tx.clone());
        Ok(Display { who: 1, scale: 1.0, tx, rx, size: (0, 0), field: None })
    }
    pub fn waker(&self) -> Waker {
        Waker(self.tx.clone())
    }
    pub fn call(&self, s: &str) {
        command(s);
    }
    pub fn window(&mut self, o: &WinOpt) -> Wid {
        self.size = if self.who == 0 { (0, 0) } else { (o.w, o.h) }; // mărimea panoului o spune suprafața
        let _ = (o.title, o.x, o.full, o.max, o.min, o.icon);
        if self.who == 1 {
            command("proiectie 1");
        }
        self.who as Wid
    }
    pub fn fullscreen(&mut self, _: Wid, _: bool) {}
    pub fn put(&mut self, _: Wid, _: (i32, i32), size: (usize, usize), _: bool) {
        self.size = size;
        command("proiectie 1"); // s-a schimbat proiectorul: fereastra lui se face din nou
        let _ = self.tx.send(Msg::Ev(Ev::Resize(size.0, size.1)));
    }
    pub fn is_full(&self, _: Wid) -> bool {
        self.who == 1
    }
    pub fn raise(&mut self, _: Wid) {}
    pub fn close(&mut self, _: Wid) {
        command("proiectie 0");
    }
    pub fn cursor(&mut self, _: Wid, _: Cursor) {}
    pub fn monitors(&mut self) -> Vec<Monitor> {
        let s = *lock(&SCREENS);
        let m = |x, (w, h, hz): (i32, i32, f32), primary| Monitor { x, y: 0, w, h, primary, hz };
        let mut v = vec![m(0, s.phone, true)];
        if let Some((w, h, hz)) = s.other {
            let (w, h) = cap(w, h);
            v.push(m(s.phone.0.max(s.phone.1), (w, h, hz), false));
        }
        v
    }
    pub fn size(&self, _: Wid) -> (usize, usize) {
        self.size
    }
    pub fn origin(&mut self, _: Wid) -> (i32, i32) {
        (0, 0)
    }
    pub fn copy(&mut self, s: &str) {
        command(&format!("copiaza\n{}", s));
    }
    pub fn paste(&mut self, _: Wid) {
        command("lipeste");
    }
    pub fn awake(&mut self, _: bool) {}
    /// Este ecranul la vedere? Cu aplicația în fundal nu se desenează nimic.
    pub fn shown(&self) -> bool {
        self.size.0 > 0 && !lock(&SLOTS[self.who]).win.is_null()
    }
    /// Ține tastatura telefonului la zi cu câmpul în care se scrie.
    pub fn ime(&mut self, f: Option<&Field>) {
        if self.field.as_ref() == f {
            return;
        }
        match f {
            None => command("tastatura 0"),
            Some(f) => {
                let u16s = |n: usize| f.text[..n].encode_utf16().count();
                let (a, b) = (u16s(f.sel.min(f.cur)), u16s(f.sel.max(f.cur)));
                let fresh = self.field.as_ref().map(|o| o.id != f.id || o.taps != f.taps).unwrap_or(true);
                command(&format!("tastatura {} {} {} {}\n{}", if fresh { 2 } else { 1 }, f.multi as u8, a, b, f.text));
            }
        }
        self.field = f.cloned();
    }
    pub fn present(&mut self, _: Wid, c: &Frame, dirty: &[[i32; 4]]) {
        let mut s = lock(&SLOTS[self.who]);
        if s.win.is_null() || dirty.is_empty() || c.w == 0 || c.h == 0 {
            return;
        }
        let mut r = dirty.iter().fold([i32::MAX, i32::MAX, 0, 0], |a, d| [a[0].min(d[0]), a[1].min(d[1]), a[2].max(d[2]), a[3].max(d[3])]);
        unsafe {
            if s.geo != (c.w, c.h) {
                ANativeWindow_setBuffersGeometry(s.win, c.w as i32, c.h as i32, 2); // RGBX
                s.geo = (c.w, c.h);
                r = [0, 0, c.w as i32, c.h as i32];
            }
            let mut b = Buf { w: 0, h: 0, stride: 0, format: 0, bits: null_mut(), pad: [0; 6] };
            // sistemul poate cere mai mult decât s-a schimbat (memoria primită e a altui cadru): `r` spune cât
            if ANativeWindow_lock(s.win, &mut b, &mut r) != 0 {
                return;
            }
            let (w, h) = ((b.w as usize).min(c.w), (b.h as usize).min(c.h));
            let (x0, y0, x1, y1) = (r[0].max(0) as usize, r[1].max(0) as usize, (r[2].max(0) as usize).min(w), (r[3].max(0) as usize).min(h));
            if x0 < x1 && !b.bits.is_null() {
                for y in y0..y1 {
                    let to = std::slice::from_raw_parts_mut(b.bits.add(y * b.stride as usize + x0), x1 - x0);
                    for (d, p) in to.iter_mut().zip(&c.px[y * c.w + x0..y * c.w + x1]) {
                        *d = 0xff00_0000 | (p & 0x0000_ff00) | (p >> 16 & 0xff) | (p & 0xff) << 16;
                    }
                }
            }
            ANativeWindow_unlockAndPost(s.win);
        }
    }
    pub fn poll(&mut self, wait: Duration) -> Result<Vec<(Wid, Ev)>, String> {
        let mut out = Vec::new();
        let mut next = self.rx.recv_timeout(wait).ok();
        while let Some(m) = next {
            match m {
                Msg::Ev(e) => {
                    match &e {
                        Ev::Resize(w, h) => self.size = (*w, *h),
                        // textul vine de la tastatură, deci ea îl știe deja
                        Ev::Ime { text, cur, sel } => if let Some(f) = &mut self.field { (f.text, f.cur, f.sel) = (text.clone(), *cur, *sel) },
                        _ => {}
                    }
                    out.push((self.who as Wid, e));
                }
                Msg::Lost => out.push((self.who as Wid, Ev::Focus(false))),
                Msg::Wake => {}
            }
            next = self.rx.try_recv().ok();
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------- ce cheamă Java (clasa Motor)
/// O greșeală de aici nu are voie să treacă în Java: ar închide aplicația fără explicații.
fn safe(f: impl FnOnce()) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err() {
        crate::storage::error("Eroare neașteptată în legătura cu Android.");
    }
}
/// Poziția în octeți a unei poziții UTF-16, cum le numără Java.
pub fn at16(s: &str, n: usize) -> usize {
    let mut k = 0;
    for (i, c) in s.char_indices() {
        if k >= n {
            return i;
        }
        k += c.len_utf16();
    }
    s.len()
}
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_porneste(env: Env, class: Obj, data: Obj, scale: f32, w: i32, h: i32, hz: f32) {
    safe(|| unsafe {
        {
            let mut s = lock(&SCREENS);
            (s.scale, s.phone) = (scale.clamp(0.75, 6.0), (w, h, hz));
        }
        if JAVA.get().is_none() {
            let mut vm: Vm = null_mut();
            jni!(env, 219, (*mut Vm) -> i32, &mut vm);
            let call = jni!(env, 113, (Obj, *const c_char, *const c_char) -> *mut c_void, class, c"cheama".as_ptr(), c"([B)V".as_ptr());
            let _ = JAVA.set(Java { vm, class: jni!(env, 21, (Obj) -> Obj, class), call });
        }
        if RUNNING.swap(true, SeqCst) {
            return; // activitatea s-a refăcut, dar motorul a rămas pornit
        }
        let dir = PathBuf::from(text(env, data));
        let (tx, rx) = channel();
        lock(&BOXES)[0] = Some(tx);
        *lock(&FIRST) = Some(rx);
        std::panic::set_hook(Box::new(|i| {
            log(&format!("panică: {}", i));
            crate::storage::error(&format!("Panică: {}", i));
        }));
        let _ = std::thread::Builder::new().name("panou".into()).stack_size(4 << 20).spawn(move || {
            std::env::set_var("SCRIPTORA_DATA", &dir);
            std::env::set_var("HOME", &dir);
            if let Err(e) = crate::phone_main(|a| drop(APP.set(a))) {
                log(&e);
                command(&format!("eroare\n{}", e));
            }
            RUNNING.store(false, SeqCst);
        });
    });
}
/// Suprafața unui ecran a apărut, s-a schimbat sau a dispărut (null). La dispariție se întoarce abia după ce nu mai desenează nimeni pe ea.
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_suprafata(env: Env, _: Obj, which: i32, surface: Obj, w: i32, h: i32) {
    safe(|| unsafe {
        let i = (which != 0) as usize;
        let new = if surface.is_null() { null_mut() } else { ANativeWindow_fromSurface(env, surface) };
        if i == 0 && !new.is_null() {
            send(0, Msg::Ev(Ev::Resize(w.max(1) as usize, h.max(1) as usize)));
        }
        {
            let mut s = lock(&SLOTS[i]);
            if !s.win.is_null() {
                ANativeWindow_release(s.win);
            }
            *s = Slot { win: new, geo: (0, 0) };
        }
        if !new.is_null() {
            send(i, Msg::Ev(Ev::Expose));
        }
    });
}
/// Ecranul legat de telefon; lățimea 0 înseamnă niciunul.
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_ecran(_: Env, _: Obj, w: i32, h: i32, hz: f32) {
    safe(|| {
        lock(&SCREENS).other = Some((w, h, hz)).filter(|_| w > 0 && h > 0);
        send(0, Msg::Wake);
    });
}
/// 0 = apăsat, 1 = mișcat, 2 = ridicat, 3 = gestul a fost luat de sistem.
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_deget(_: Env, _: Obj, what: i32, x: f32, y: f32) {
    safe(|| send(0, match what {
        0 => Msg::Ev(Ev::Down { x, y, btn: 1, mods: Mods::default(), clicks: 1 }),
        1 => Msg::Ev(Ev::Move(x, y)),
        2 => Msg::Ev(Ev::Up { x, y, btn: 1 }),
        _ => Msg::Lost,
    }));
}
/// Textul din câmp, așa cum l-a lăsat tastatura; pozițiile sunt în unități UTF-16.
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_text(env: Env, _: Obj, t: Obj, from: i32, to: i32) {
    safe(|| {
        let text = unsafe { text(env, t) };
        let (sel, cur) = (at16(&text, from.max(0) as usize), at16(&text, to.max(0) as usize));
        send(0, Msg::Ev(Ev::Ime { text, cur, sel }));
    });
}
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_tasta(env: Env, _: Obj, name: Obj, t: Obj, ctrl: u8, shift: u8) {
    safe(|| {
        let (name, text) = unsafe { (text(env, name), text(env, t)) };
        send(0, Msg::Ev(Ev::Key { name, text, mods: Mods { ctrl: ctrl != 0, shift: shift != 0, ..Default::default() } }));
    });
}
/// Fișiere alese sau deschise cu Scriptora, copiate deja în folderul ei; unul pe rând. Gol: omul a renunțat.
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_fisiere(env: Env, _: Obj, l: Obj) {
    safe(|| {
        let l = unsafe { text(env, l) };
        send(0, Msg::Ev(Ev::Drop(l.lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect())));
    });
}
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_lipit(env: Env, _: Obj, t: Obj) {
    safe(|| send(0, Msg::Ev(Ev::Paste(unsafe { text(env, t) }))));
}
/// Aplicația pleacă din față: Android o poate opri oricând, deci totul se scrie acum.
#[no_mangle]
pub extern "system" fn Java_ro_scriptora_app_Motor_salveaza(_: Env, _: Obj) {
    safe(|| if let Some(a) = APP.get() { a.flush() });
}
