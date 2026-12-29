//! Elementele interfeței: butoane, câmpuri, liste, cursoare, ferestre de dialog. Fiecare cadru se descrie din nou,
//! dar se redesenează doar pătratele de 64 px al căror conținut s-a schimbat, deci o interfață în repaus nu costă nimic.
use super::font::{Fonts, Glyph, Placed, Style};
use super::gfx::*;
use super::plat::{Ev, Cursor, Mods};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub type Id = u64;
/// Numele unui element, din bucăți oarecare.
pub fn id(s: &str) -> Id {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
pub fn sub(a: Id, n: usize) -> Id {
    (a ^ (n as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_mul(0x100_0000_01b3)
}

#[derive(Clone)]
enum Cmd {
    Rect { r: Rect, rad: f32, c: Color },
    Border { r: Rect, rad: f32, t: f32, c: Color },
    Grad { r: Rect, rad: f32, deg: f32, stops: Vec<Color> },
    Glow { x: f32, y: f32, rx: f32, ry: f32, c: Color },
    Shadow { r: Rect, rad: f32, size: f32, c: Color },
    Text { x: f32, y: f32, run: Arc<Vec<(Arc<Glyph>, f32)>>, c: Color },
    Mask { m: Arc<Glyph>, x: i32, y: i32, c: Color },
    Image { im: Arc<Image>, x: i32, y: i32, o: f32 },
}
struct Item {
    clip: [i32; 4],
    b: [i32; 4],
    hash: u64,
    cmd: Cmd,
}
struct Hash(u64);
impl Hash {
    fn u(mut self, v: u64) -> Hash {
        self.0 = (self.0 ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23);
        self
    }
    fn r(self, r: &Rect) -> Hash {
        self.u((r.x.to_bits() as u64) << 32 | r.y.to_bits() as u64).u((r.w.to_bits() as u64) << 32 | r.h.to_bits() as u64)
    }
}
const CELL: i32 = 64;
/// Cât ține o apăsare lungă (ms) și cât se poate mișca degetul fără să deruleze.
const LONG: u64 = 480;
const SLOP: f32 = 9.0;

/// Un paragraf împărțit pe rânduri.
pub struct Para {
    pub lines: Vec<(usize, usize, f32)>, // început, sfârșit (octeți), lățime
    pub lh: f32,
}
impl Para {
    pub fn h(&self) -> f32 {
        self.lines.len() as f32 * self.lh
    }
}
#[derive(Default, Clone)]
pub struct Edit {
    pub cur: usize,
    pub sel: usize,
    pub off: f32,
    pub undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}
#[derive(Default, Clone, Copy)]
pub struct Scroll {
    pub y: f32,
    pub to: f32,
    pub max: f32,
    grab: Option<f32>,
}
/// Un deget pe ecran: încă nu se știe dacă apasă sau derulează.
struct Finger {
    from: (f32, f32),
    last: (f32, f32),
    at: Instant,
    what: Touch,
    trail: Vec<(Instant, f32)>,
}
#[derive(Clone, Copy, PartialEq)]
enum Touch {
    Wait,
    Pan,
    /// Glisoare, desen: mișcarea ajunge direct la element.
    Direct,
    /// A oprit o derulare sau a fost apăsare lungă: ridicarea nu mai e clic.
    Done,
}
/// Câmpul în care se scrie acum, pentru tastatura telefonului.
#[derive(Clone, PartialEq, Debug)]
pub struct Field {
    pub id: Id,
    pub text: String,
    pub cur: usize,
    pub sel: usize,
    pub multi: bool,
    /// Crește la fiecare atingere a câmpului: tastatura închisă de om se deschide din nou.
    pub taps: u32,
}
struct Anim {
    from: f32,
    to: f32,
    at: Instant,
    ms: f32,
    seen: u64,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Al {
    L,
    C,
    R,
}
/// Culorile interfeței (tema).
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Pal {
    pub bg: Color, pub pn: Color, pub ln: Color, pub ac: Color, pub gd: Color, pub tx: Color, pub mu: Color, pub inp: Color, pub el: Color, pub elh: Color, pub elb: Color, pub h1: Color, pub h2: Color, pub h3t: Color, pub card: Color, pub cardb: Color, pub cardh: Color,
    pub verbg: Color, pub vert: Color, pub glow: Color, pub mu2: Color,
    pub light: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Plain,
    Go,
    Stop,
    On,
    Ghost,
}
#[derive(Clone, Debug)]
pub struct KeyEv {
    pub name: String,
    pub text: String,
    pub mods: Mods,
    pub used: bool,
}

pub struct Ui {
    pub fonts: Fonts,
    pub scale: f32,
    pub w: f32,
    pub h: f32,
    pub p: Pal,
    pub fs: f32,
    pub rad: f32,
    pub shadow: bool,
    pub motion: f32, // 0 = fără animații, 1 = întregi
    items: Vec<Item>,
    cells: Vec<u64>,
    clip: [i32; 4],
    shapes: HashMap<(u64, u32, u32), (Arc<Vec<(Arc<Glyph>, f32)>>, f32, u64)>,
    paras: HashMap<(u64, u32, u32), (Arc<Para>, u64)>,
    icons: HashMap<(usize, u32), Arc<Glyph>>,
    anims: HashMap<Id, Anim>,
    scrolls: HashMap<Id, Scroll>,
    pub edits: HashMap<Id, Edit>,
    frame: u64,
    pub now: Instant,
    pub dt: f32,
    pub t0: Instant,
    // intrare
    pub mouse: (f32, f32),
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub right: bool,
    pub clicks: u32,
    pub mods: Mods,
    pub wheel: (f32, f32),
    /// Zona pe care a început gestul de derulare: îl ține până la o pauză, chiar dacă sub mouse ajunge altă listă.
    pub latch: Option<(Id, Instant, (f32, f32))>,
    /// Ecran tactil: degetul derulează, apăsarea scurtă e clic, cea lungă deschide alte acțiuni.
    pub touch: bool,
    finger: Option<Finger>,
    pan: f32,
    pan_from: (f32, f32),
    pan_id: Option<Id>,
    lift: Option<f32>,
    fling: Option<(Id, f32)>,
    /// Apăsare lungă, în acest cadru, la poziția `mouse`.
    pub long: bool,
    grabs: Vec<(u8, Rect, bool)>,
    /// Câmpul activ, după cum s-a desenat ultima oară.
    pub field: Option<Field>,
    typed: Option<(String, usize, usize)>,
    taps: u32,
    pub keys: Vec<KeyEv>,
    pub paste: Option<String>,
    pub window_focus: bool,
    pub active: Id,
    pub focus: Id,
    pub grab: (f32, f32),
    pub enter: Id, // câmpul în care s-a apăsat Enter
    layer: u8,
    overs: Vec<(u8, [i32; 4])>,
    stack: Vec<(Id, Rect, [i32; 4], f32, bool)>,
    blocks: Vec<(u8, Rect)>,
    old_blocks: Vec<(u8, Rect)>,
    pub cursor: Cursor,
    pub copy: Option<String>,
    pub want_paste: bool,
    tip: Option<(Id, Instant)>,
    tip_show: Option<(Rect, String)>,
    pub again: Option<Instant>, // când trebuie desenat din nou
    pub menu: Option<Menu>,
    order: Vec<Id>,
    old_order: Vec<Id>,
    last_input: Instant,
    input: bool,
    menu_keys: Vec<KeyEv>,
    pub menu_css: Vec<String>,
    /// Pentru teste: textele desenate și locul lor (SCRIPTORA_TRACE).
    pub trace: Option<Vec<(u8, Rect, String)>>,
}
/// Lista deschisă a unui selector.
pub struct Menu {
    pub owner: Id,
    pub at: Rect,
    pub items: Vec<String>,
    pub sel: usize,
    pub hot: usize,
    pub find: String,
    pub picked: Option<usize>,
    /// Pentru fonturi: familia cu care se scrie fiecare rând.
    pub css: Vec<String>,
    typed: Instant,
    born: Instant,
}

impl Ui {
    pub fn new(scale: f32) -> Ui {
        let now = Instant::now();
        Ui {
            fonts: Fonts::new(), scale, w: 0.0, h: 0.0, p: Pal::default(), fs: 14.0, rad: 14.0, shadow: true, motion: 1.0, items: Vec::new(), cells: Vec::new(), clip: [0; 4], shapes: HashMap::new(), paras: HashMap::new(), icons: HashMap::new(), anims: HashMap::new(),
            scrolls: HashMap::new(), edits: HashMap::new(), frame: 0, now, dt: 0.016, t0: now, mouse: (-1.0, -1.0), down: false, pressed: false, released: false, right: false, clicks: 0, mods: Mods::default(), wheel: (0.0, 0.0), latch: None, touch: false, finger: None, pan: 0.0, pan_from: (0.0, 0.0), pan_id: None, lift: None, fling: None, long: false, grabs: Vec::new(), field: None, typed: None, taps: 0, keys: Vec::new(), paste: None, window_focus: true,
            active: 0, focus: 0, grab: (0.0, 0.0), enter: 0, layer: 0, overs: Vec::new(), stack: Vec::new(), blocks: Vec::new(), old_blocks: Vec::new(), cursor: Cursor::Arrow, copy: None, want_paste: false, tip: None, tip_show: None, again: None, menu: None, order: Vec::new(), old_order: Vec::new(), last_input: now, input: false, menu_keys: Vec::new(), menu_css: Vec::new(), trace: std::env::var_os("SCRIPTORA_TRACE").map(|_| Vec::new()),
        }
    }
    pub fn begin(&mut self, w: usize, h: usize) {
        self.frame += 1;
        if let Some(t) = &mut self.trace {
            t.clear();
        }
        let now = Instant::now();
        self.dt = (now - self.now).as_secs_f32().clamp(0.001, 0.05);
        self.now = now;
        (self.w, self.h) = (w as f32 / self.scale, h as f32 / self.scale);
        self.items.clear();
        self.clip = [0, 0, w as i32, h as i32];
        self.layer = 0;
        self.old_blocks = std::mem::take(&mut self.blocks);
        self.old_order = std::mem::take(&mut self.order);
        self.cursor = Cursor::Arrow;
        self.again = None;
        self.enter = 0;
        self.tip_show = None;
        self.grabs.clear();
        self.field = None;
        if let Some(f) = self.finger.as_mut().filter(|f| f.what == Touch::Wait) {
            let t = f.at.elapsed().as_millis() as u64;
            if t >= LONG {
                f.what = Touch::Done;
                self.long = true;
            } else {
                self.wake(LONG + 1 - t);
            }
        }
        if self.pressed || !self.keys.is_empty() {
            self.last_input = self.now;
        }
        if self.menu.is_some() {
            self.menu_keys = std::mem::take(&mut self.keys); // cât timp e deschisă o listă, tastele sunt ale ei
        }
        self.input = self.long || self.typed.is_some() || !self.menu_keys.is_empty() || self.pressed || self.released || self.right || !self.keys.is_empty() || self.paste.is_some() || self.wheel != (0.0, 0.0);
        if self.frame % 600 == 0 {
            let f = self.frame;
            self.shapes.retain(|_, v| f - v.2 < 600);
            self.paras.retain(|_, v| f - v.1 < 600);
            self.anims.retain(|_, v| f - v.seen < 600);
        }
        if self.pressed && self.menu.as_ref().map(|m| !self.menu_rect(m).has(self.mouse.0, self.mouse.1)).unwrap_or(false) {
            self.menu = None;
            self.pressed = false;
        }
    }
    /// Încheie cadrul: întoarce dreptunghiurile de redesenat (în pixeli) și le desenează.
    pub fn end(&mut self, f: &mut Frame, all: bool) -> Vec<[i32; 4]> {
        self.draw_menu();
        self.draw_tip();
        if self.input {
            self.wake(0); // ce s-a schimbat în urma unui clic după ce fusese deja desenat
        }
        if self.released {
            self.active = 0;
        }
        if self.touch && self.finger.is_none() || self.long {
            self.mouse = (-1.0, -1.0); // degetul s-a ridicat: nimic nu mai e „sub mouse”
        }
        (self.pressed, self.released, self.right, self.clicks, self.wheel) = (false, false, false, 0, (0.0, 0.0));
        (self.long, self.pan, self.typed) = (false, 0.0, None);
        if let Some(v) = self.lift.take() {
            self.fling = self.pan_id.take().filter(|_| v.abs() > 60.0 && self.motion > 0.0).map(|i| (i, v.clamp(-6000.0, 6000.0)));
            self.wake(0);
        }
        self.keys.clear();
        self.paste = None;
        let (cw, ch) = ((f.w as i32 + CELL - 1) / CELL, (f.h as i32 + CELL - 1) / CELL);
        let mut cells = vec![0u64; (cw * ch) as usize];
        for i in &self.items {
            for y in i.b[1] / CELL..=(i.b[3] - 1) / CELL {
                for x in i.b[0] / CELL..=(i.b[2] - 1) / CELL {
                    let c = &mut cells[(y * cw + x) as usize];
                    *c = Hash(*c).u(i.hash).0;
                }
            }
        }
        let same = !all && cells.len() == self.cells.len();
        let mut dirty: Vec<[i32; 4]> = Vec::new();
        for y in 0..ch {
            let mut x = 0;
            while x < cw {
                let k = (y * cw + x) as usize;
                if same && cells[k] == self.cells[k] {
                    x += 1;
                    continue;
                }
                let s = x;
                while x < cw && !(same && cells[(y * cw + x) as usize] == self.cells[(y * cw + x) as usize]) {
                    x += 1;
                }
                let r = [s * CELL, y * CELL, (x * CELL).min(f.w as i32), ((y + 1) * CELL).min(f.h as i32)];
                match dirty.iter_mut().rev().take(cw as usize).find(|d| d[0] == r[0] && d[2] == r[2] && d[3] == r[1]) {
                    Some(d) => d[3] = r[3],
                    None => dirty.push(r),
                }
            }
        }
        self.cells = cells;
        if dirty.is_empty() {
            return dirty;
        }
        let area: i64 = dirty.iter().map(|r| (r[2] - r[0]) as i64 * (r[3] - r[1]) as i64).sum();
        let n = if area < 150_000 { 1 } else { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8) };
        let (items, dirty_) = (&self.items, &dirty);
        std::thread::scope(|s| {
            let mut bands = f.bands(n);
            let last = bands.pop();
            for mut b in bands {
                s.spawn(move || paint(&mut b, items, dirty_));
            }
            if let Some(mut b) = last {
                paint(&mut b, items, dirty_);
            }
        });
        dirty
    }
    /// Mouse-ul, tastele și focusul, așa cum vin de la sistem.
    pub fn event(&mut self, e: Ev) {
        let s = self.scale;
        if self.touch {
            match e {
                Ev::Down { x, y, btn: 1, .. } => return self.finger_down(x / s, y / s),
                Ev::Move(x, y) => return self.finger_move(x / s, y / s),
                Ev::Up { x, y, btn: 1 } => return self.finger_up(x / s, y / s),
                Ev::Leave => return,
                _ => {}
            }
        }
        match e {
            Ev::Ime { text, cur, sel } => self.typed = Some((text, cur, sel)),
            Ev::Move(x, y) => self.mouse = (x / s, y / s),
            Ev::Leave => if !self.down { self.mouse = (-1.0, -1.0) },
            Ev::Down { x, y, btn, mods, clicks } => {
                self.mouse = (x / s, y / s);
                self.mods = mods;
                if btn == 1 { (self.down, self.pressed, self.clicks) = (true, true, clicks) } else if btn == 3 { self.right = true }
            }
            Ev::Up { x, y, btn } => { self.mouse = (x / s, y / s); if btn == 1 { (self.down, self.released) = (false, true) } }
            Ev::Wheel { x, y, dx, dy, mods } => { self.mouse = (x / s, y / s); self.mods = mods; self.wheel.0 += dx; self.wheel.1 += dy }
            Ev::Key { name, text, mods } => { self.mods = mods; self.keys.push(KeyEv { name, text, mods, used: false }) }
            Ev::Paste(t) => self.paste = Some(t),
            #[cfg(droid)]
            Ev::Focus(false) => self.finger_lost(),
            Ev::Focus(f) => { self.window_focus = f; if !f { self.down = false; self.active = 0 } }
            Ev::Drop(_) | Ev::Close | Ev::Resize(..) | Ev::Expose => {}
        }
        self.wake(0);
    }
    // ---------------------------------------------------------------- degetul
    fn finger_down(&mut self, x: f32, y: f32) {
        let caught = self.fling.take().is_some();
        let top = self.blocks.iter().filter(|b| b.1.has(x, y)).map(|b| b.0).max().unwrap_or(0);
        let direct = self.grabs.iter().any(|(l, r, wide)| !wide && *l >= top && r.has(x, y));
        self.mouse = (x, y);
        self.mods = Mods::default();
        if direct {
            (self.down, self.pressed, self.clicks) = (true, true, 1);
        }
        let now = Instant::now();
        self.finger = Some(Finger { from: (x, y), last: (x, y), at: now, what: if direct { Touch::Direct } else if caught { Touch::Done } else { Touch::Wait }, trail: vec![(now, y)] });
        self.wake(0);
    }
    fn finger_move(&mut self, x: f32, y: f32) {
        let f = match &mut self.finger {
            Some(f) => f,
            None => return,
        };
        let (dx, dy) = ((x - f.from.0).abs(), (y - f.from.1).abs());
        let slop = dx.max(dy) > SLOP;
        match f.what {
            Touch::Direct => self.mouse = (x, y),
            Touch::Wait | Touch::Done if slop => {
                let top = self.blocks.iter().filter(|b| b.1.has(f.from.0, f.from.1)).map(|b| b.0).max().unwrap_or(0);
                if f.what == Touch::Wait && dx > dy && self.grabs.iter().any(|(l, r, wide)| *wide && *l >= top && r.has(f.from.0, f.from.1)) {
                    f.what = Touch::Direct;
                    self.mouse = (x, f.from.1);
                    (self.down, self.pressed, self.clicks) = (true, true, 1);
                } else {
                    f.what = Touch::Pan;
                    self.pan_from = f.from;
                    self.pan_id = None;
                    self.mouse = (-1.0, -1.0);
                }
            }
            Touch::Pan => {
                self.pan += f.last.1 - y;
                let now = Instant::now();
                f.trail.push((now, y));
                f.trail.retain(|t| now - t.0 < Duration::from_millis(100));
            }
            _ => {}
        }
        f.last = (x, y);
        self.wake(0);
    }
    fn finger_up(&mut self, x: f32, y: f32) {
        let f = match self.finger.take() {
            Some(f) => f,
            None => return,
        };
        match f.what {
            Touch::Direct => {
                self.mouse = (x, y);
                (self.down, self.released) = (false, true);
            }
            Touch::Wait => {
                self.mouse = f.from;
                (self.pressed, self.released, self.clicks) = (true, true, 1);
            }
            Touch::Pan => {
                // viteza din ultima zecime de secundă; dacă degetul s-a oprit înainte să se ridice, nu mai alunecă
                let now = Instant::now();
                let v = match f.trail.first() {
                    Some(a) if now - a.0 < Duration::from_millis(100) && now - f.trail[f.trail.len() - 1].0 < Duration::from_millis(50) => (a.1 - f.last.1) / (now - a.0).as_secs_f32().max(0.008),
                    _ => 0.0,
                };
                self.lift = Some(v);
            }
            Touch::Done => self.mouse = (-1.0, -1.0),
        }
        self.wake(0);
    }
    /// Degetul a plecat fără să se ridice (sistemul a luat gestul): nimic nu se apasă.
    #[cfg(droid)]
    pub fn finger_lost(&mut self) {
        self.finger = None;
        (self.down, self.pressed, self.active) = (false, false, 0);
        self.mouse = (-1.0, -1.0);
        self.wake(0);
    }
    /// Elementul de aici se mișcă odată cu degetul. `wide`: doar pe orizontală, ca pagina să se poată derula peste el.
    pub fn direct(&mut self, r: &Rect, wide: bool) {
        if self.touch && self.visible(r) {
            self.grabs.push((self.layer, *r, wide));
        }
    }
    pub fn panning(&self) -> bool {
        self.finger.as_ref().map(|f| f.what == Touch::Pan).unwrap_or(false)
    }
    pub fn long_on(&self, r: &Rect) -> bool {
        self.long && self.hover(r)
    }

    /// Clicul de acum a fost folosit: ce se deschide în urma lui nu îl mai vede.
    pub fn swallow(&mut self) {
        (self.pressed, self.released, self.clicks) = (false, false, 0);
        self.active = 0;
        self.wake(0);
    }
    /// Cere un cadru nou peste `ms` milisecunde (0 = cât mai repede).
    pub fn wake(&mut self, ms: u64) {
        let t = self.now + Duration::from_millis(ms);
        self.again = Some(self.again.map(|a| a.min(t)).unwrap_or(t));
    }
    // ---------------------------------------------------------------- desenare
    fn px(&self, r: &Rect) -> Rect {
        let s = self.scale;
        let (x, y) = ((r.x * s).round(), (r.y * s).round());
        rect(x, y, (r.right() * s).round() - x, (r.bottom() * s).round() - y)
    }
    fn add(&mut self, b: Rect, hash: Hash, cmd: Cmd) {
        let c = self.clip;
        let b = [(b.x.floor() as i32).max(c[0]), (b.y.floor() as i32).max(c[1]), (b.right().ceil() as i32).min(c[2]), (b.bottom().ceil() as i32).min(c[3])];
        if b[0] < b[2] && b[1] < b[3] {
            let hash = hash.u((c[0] as u64) << 48 ^ (c[1] as u64) << 32 ^ (c[2] as u64) << 16 ^ c[3] as u64).0;
            self.items.push(Item { clip: c, b, hash, cmd });
        }
    }
    pub fn fill(&mut self, r: &Rect, rad: f32, c: Color) {
        if c >> 24 > 0 && r.w > 0.0 && r.h > 0.0 {
            let (r, rad) = (self.px(r), rad * self.scale);
            self.add(r, Hash(1).r(&r).u((rad.to_bits() as u64) << 32 | c as u64), Cmd::Rect { r, rad, c });
        }
    }
    pub fn line(&mut self, r: &Rect, rad: f32, t: f32, c: Color) {
        if c >> 24 > 0 {
            let (r, rad, t) = (self.px(r), rad * self.scale, (t * self.scale).round().max(1.0));
            self.add(r, Hash(2).r(&r).u((rad.to_bits() as u64) << 32 | c as u64).u(t as u64), Cmd::Border { r, rad, t, c });
        }
    }
    pub fn grad(&mut self, r: &Rect, rad: f32, deg: f32, stops: &[Color]) {
        let (r, rad) = (self.px(r), rad * self.scale);
        let h = stops.iter().fold(Hash(3).r(&r).u((rad.to_bits() as u64) << 32 | deg.to_bits() as u64), |h, c| h.u(*c as u64));
        self.add(r, h, Cmd::Grad { r, rad, deg, stops: stops.to_vec() });
    }
    pub fn glow(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        let s = self.scale;
        let (x, y, rx, ry) = (x * s, y * s, rx * s, ry * s);
        let r = rect(x - rx, y - ry, rx * 2.0, ry * 2.0);
        self.add(r, Hash(4).r(&r).u(c as u64), Cmd::Glow { x, y, rx, ry, c });
    }
    pub fn drop_shadow(&mut self, r: &Rect, rad: f32, size: f32, c: Color) {
        let (r, rad, size) = (self.px(r), rad * self.scale, size * self.scale);
        let b = rect(r.x - size, r.y - size, r.w + 2.0 * size, r.h + 2.0 * size);
        self.add(b, Hash(5).r(&r).u((size.to_bits() as u64) << 32 | c as u64), Cmd::Shadow { r, rad, size, c });
    }
    pub fn image(&mut self, im: &Arc<Image>, x: f32, y: f32, o: f32) {
        let (x, y) = ((x * self.scale).round() as i32, (y * self.scale).round() as i32);
        let r = rect(x as f32, y as f32, im.w as f32, im.h as f32);
        self.add(r, Hash(6).r(&r).u(Arc::as_ptr(im) as u64).u(o.to_bits() as u64), Cmd::Image { im: im.clone(), x, y, o });
    }
    fn key(s: &str, st: &Style, size: f32, extra: u32) -> (u64, u32, u32) {
        (st.faces.iter().fold(id(s), |h, f| sub(h, *f)) ^ (st.slant.to_bits() as u64) << 7 ^ (st.bold.to_bits() as u64) << 3, size.to_bits(), extra)
    }
    fn run(&mut self, s: &str, st: &Style, size: f32, spacing: f32) -> (Arc<Vec<(Arc<Glyph>, f32)>>, f32) {
        let sz = size * self.scale;
        let k = Self::key(s, st, sz, spacing.to_bits());
        if let Some(r) = self.shapes.get_mut(&k) {
            r.2 = self.frame;
            return (r.0.clone(), r.1);
        }
        let (v, w) = self.fonts.shape(s, st, sz, spacing);
        let run: Vec<_> = v.iter().map(|p: &Placed| { let x = p.x.floor(); (self.fonts.mask(p.face, p.g, sz, p.x - x), x) }).collect();
        let r = (Arc::new(run), w / self.scale);
        self.shapes.insert(k, (r.0.clone(), r.1, self.frame));
        r
    }
    pub fn text_w(&mut self, s: &str, st: &Style, size: f32) -> f32 {
        // nota muzicală lipsește din multe fonturi, deci e o pictogramă
        match s.strip_prefix("♪ ") {
            Some(r) => size * 1.3 + self.run(r, st, size, 0.0).1,
            None => self.run(s, st, size, 0.0).1,
        }
    }
    /// Text pe un rând; `y` este linia de bază.
    pub fn text_at(&mut self, x: f32, y: f32, s: &str, st: &Style, size: f32, c: Color, spacing: f32) -> f32 {
        if s.is_empty() || c >> 24 == 0 {
            return 0.0;
        }
        if let Some(r) = s.strip_prefix("♪ ") {
            self.icon(super::icons::Icon::Music, x + size * 0.5, y - size * 0.34, size * 1.05, c);
            return size * 1.3 + self.text_at(x + size * 1.3, y, r, st, size, c, spacing);
        }
        let (run, w) = self.run(s, st, size, spacing);
        let (px, py) = ((x * self.scale).round(), (y * self.scale).round());
        let z = size * self.scale;
        let b = rect(px - z * 0.3, py - z * 1.2, w * self.scale + z * 0.6, z * 1.65);
        self.add(b, Hash(7).r(&b).u(Arc::as_ptr(&run) as u64).u(id(s)).u(c as u64), Cmd::Text { x: px, y: py, run, c });
        w
    }
    pub fn note(&mut self, r: &Rect, s: &str) {
        if self.trace.is_some() && self.visible(r) {
            let (c, k) = (self.clip, self.scale);
            let q = r.cut(&rect(c[0] as f32 / k, c[1] as f32 / k, (c[2] - c[0]) as f32 / k, (c[3] - c[1]) as f32 / k));
            let l = self.layer;
            if let Some(t) = &mut self.trace {
                t.push((l, q, s.to_string()));
            }
        }
    }
    /// Text centrat pe verticală într-un dreptunghi, scurtat cu „…” dacă nu încape.
    pub fn text(&mut self, r: &Rect, s: &str, st: &Style, size: f32, c: Color, al: Al) {
        self.note(r, s);
        let mut w = self.text_w(s, st, size);
        let mut cut;
        let mut s = s;
        if w > r.w + 0.5 {
            // căutare binară a celui mai lung început care încape împreună cu „…”
            let ix: Vec<usize> = s.char_indices().map(|x| x.0).collect();
            let (mut a, mut b) = (0, ix.len());
            while a < b {
                let m = (a + b + 1) / 2;
                let t = s[..ix.get(m).copied().unwrap_or(s.len())].trim_end().to_string() + "…";
                if self.text_w(&t, st, size) <= r.w { a = m } else { b = m - 1 }
            }
            cut = s[..ix.get(a).copied().unwrap_or(0)].trim_end().to_string();
            cut.push('…');
            w = self.text_w(&cut, st, size);
            s = &cut;
        }
        let x = match al { Al::L => r.x, Al::C => r.x + (r.w - w) / 2.0, Al::R => r.right() - w };
        self.text_at(x, r.y + r.h / 2.0 + size * 0.36, s, st, size, c, 0.0);
    }
    /// Împarte un text pe rânduri la lățimea dată (ținut minte între cadre).
    pub fn para(&mut self, s: &str, st: &Style, size: f32, w: f32, lh: f32) -> Arc<Para> {
        let sz = size * self.scale;
        let k = Self::key(s, st, sz, (w * self.scale) as u32 ^ (lh * 100.0) as u32 * 65536);
        if let Some(p) = self.paras.get_mut(&k) {
            p.1 = self.frame;
            return p.0.clone();
        }
        let lines = wrap(&mut self.fonts, s, st, sz, w * self.scale, 0.0).into_iter().map(|l| (l.0, l.1, l.2 / self.scale)).collect();
        let p = Arc::new(Para { lines, lh: size * lh });
        self.paras.insert(k, (p.clone(), self.frame));
        p
    }
    pub fn draw_para(&mut self, x: f32, y: f32, w: f32, s: &str, p: &Para, st: &Style, size: f32, c: Color, al: Al) {
        self.note(&rect(x, y, w, p.h()), s);
        for (i, l) in p.lines.iter().enumerate() {
            let yy = y + i as f32 * p.lh;
            if (yy + p.lh) * self.scale < self.clip[1] as f32 || yy * self.scale > self.clip[3] as f32 {
                continue;
            }
            let xx = match al { Al::L => x, Al::C => x + (w - l.2) / 2.0, Al::R => x + w - l.2 };
            self.text_at(xx, yy + p.lh / 2.0 + size * 0.36, &s[l.0..l.1], st, size, c, 0.0);
        }
    }
    /// Pictogramă din `icons.rs`, centrată.
    pub fn icon(&mut self, i: super::icons::Icon, cx: f32, cy: f32, size: f32, c: Color) {
        let sz = (size * self.scale).round().max(6.0);
        let m = self.icons.entry((i as usize, sz as u32)).or_insert_with(|| Arc::new(super::icons::render(i, sz))).clone();
        let (x, y) = ((cx * self.scale - sz / 2.0).round() as i32, (cy * self.scale - sz / 2.0).round() as i32);
        let r = rect((x + m.x) as f32, (y + m.y) as f32, m.mask.w as f32, m.mask.h as f32);
        self.add(r, Hash(8).r(&r).u(i as u64).u(c as u64), Cmd::Mask { m: m.clone(), x: x + m.x, y: y + m.y, c });
    }
    pub fn clipped<T>(&mut self, r: &Rect, f: impl FnOnce(&mut Ui) -> T) -> T {
        let old = self.clip;
        let p = self.px(r);
        self.clip = [old[0].max(p.x as i32), old[1].max(p.y as i32), old[2].min(p.right() as i32), old[3].min(p.bottom() as i32)];
        let t = f(self);
        self.clip = old;
        t
    }
    pub fn visible(&self, r: &Rect) -> bool {
        let p = self.px(r);
        p.right() > self.clip[0] as f32 && p.bottom() > self.clip[1] as f32 && p.x < self.clip[2] as f32 && p.y < self.clip[3] as f32
    }

    // ---------------------------------------------------------------- mișcare
    /// Valoare care ajunge lin la țintă.
    pub fn ease(&mut self, i: Id, to: f32, ms: f32) -> f32 {
        let (now, frame) = (self.now, self.frame);
        let ms = ms * self.motion;
        let a = self.anims.entry(i).or_insert(Anim { from: to, to, at: now, ms, seen: frame });
        if frame - a.seen > 2 {
            (a.from, a.to) = (to, to); // elementul abia a apărut
        }
        a.seen = frame;
        let val = |a: &Anim| { let t = if a.ms <= 0.0 { 1.0 } else { (now - a.at).as_secs_f32() * 1000.0 / a.ms }; if t >= 1.0 { a.to } else { a.from + (a.to - a.from) * (1.0 - (1.0 - t).powi(3)) } };
        if a.to != to {
            a.from = val(a);
            (a.to, a.at, a.ms) = (to, now, ms);
        }
        let v = val(a);
        if v != a.to {
            self.wake(0);
        }
        v
    }
    /// Pornește de la 0 prima dată când elementul apare (ferestre, liste).
    pub fn appear(&mut self, i: Id, ms: f32) -> f32 {
        let fresh = self.anims.get(&i).map(|a| self.frame - a.seen > 2).unwrap_or(true);
        if fresh {
            self.anims.insert(i, Anim { from: 0.0, to: 1.0, at: self.now, ms: ms * self.motion, seen: self.frame });
        }
        self.ease(i, 1.0, ms)
    }

    // ---------------------------------------------------------------- intrare
    /// Tot ce se desenează până la `over_end` stă deasupra și oprește clicurile spre ce e dedesubt.
    pub fn over_begin(&mut self, r: Rect) {
        self.overs.push((self.layer, self.clip));
        self.layer = self.blocks.iter().map(|b| b.0).max().unwrap_or(0) + 1;
        self.blocks.push((self.layer, r));
        self.clip = [0, 0, (self.w * self.scale).ceil() as i32, (self.h * self.scale).ceil() as i32];
    }
    pub fn over_end(&mut self) {
        if let Some(o) = self.overs.pop() {
            (self.layer, self.clip) = o;
        }
    }
    pub fn over<T>(&mut self, r: Rect, f: impl FnOnce(&mut Ui) -> T) -> T {
        self.over_begin(r);
        let t = f(self);
        self.over_end();
        t
    }
    pub fn hover(&self, r: &Rect) -> bool {
        self.at(self.mouse, r)
    }
    fn at(&self, (x, y): (f32, f32), r: &Rect) -> bool {
        let (px, py) = (x * self.scale, y * self.scale);
        r.has(x, y) && px >= self.clip[0] as f32 && py >= self.clip[1] as f32 && px < self.clip[2] as f32 && py < self.clip[3] as f32 && !self.old_blocks.iter().any(|(l, b)| *l > self.layer && b.has(x, y))
    }
    /// Comportamentul comun al lucrurilor pe care se apasă: (deasupra, ținut apăsat, clic).
    pub fn press(&mut self, i: Id, r: &Rect) -> (bool, bool, bool) {
        let h = self.hover(r) && (self.active == 0 || self.active == i);
        if h {
            self.cursor = Cursor::Hand;
            if self.pressed && self.active == 0 {
                self.active = i;
                self.grab = self.mouse;
                self.focus = 0;
            }
        }
        let held = self.active == i;
        (h, held && self.down, held && self.released && self.hover(r))
    }
    pub fn tip(&mut self, i: Id, r: &Rect, s: &str) {
        self.note(r, s);
        if s.is_empty() || !self.hover(r) || self.down || self.touch {
            if self.tip.map(|t| t.0) == Some(i) {
                self.tip = None;
            }
            return;
        }
        match self.tip {
            Some((t, at)) if t == i => {
                let d = self.now - at;
                if d >= Duration::from_millis(550) { self.tip_show = Some((*r, s.to_string())) } else { self.wake(560 - d.as_millis() as u64) }
            }
            _ => {
                self.tip = Some((i, self.now));
                self.wake(560);
            }
        }
    }
    fn draw_tip(&mut self) {
        if let Some((r, s)) = self.tip_show.take() {
            let st = Fonts::inter(400);
            let p = self.para(&s, &st, 12.5, 320.0, 1.35);
            let w = p.lines.iter().map(|l| l.2).fold(0.0, f32::max) + 18.0;
            let h = p.h() + 12.0;
            let x = (r.x + r.w / 2.0 - w / 2.0).clamp(6.0, (self.w - w - 6.0).max(6.0));
            let y = if r.bottom() + 8.0 + h < self.h { r.bottom() + 8.0 } else { r.y - h - 8.0 };
            let b = rect(x, y, w, h);
            let (bg, ln, tx) = (mix(self.p.pn, self.p.tx, 0.08), self.p.elb, self.p.tx);
            self.over(b, |u| {
                u.drop_shadow(&b, 8.0, 14.0, 0x66000000);
                u.fill(&b, 8.0, bg);
                u.line(&b, 8.0, 1.0, ln);
                u.draw_para(b.x + 9.0, b.y + 6.0, w, &s, &p, &st, 12.5, tx, Al::L);
            });
            self.blocks.pop(); // explicația nu oprește clicurile
        }
    }
    /// Tastă apăsată și încă nefolosită.
    pub fn hit(&mut self, name: &str) -> bool {
        match self.keys.iter_mut().find(|k| !k.used && k.name == name && k.mods == Mods::default()) {
            Some(k) => { k.used = true; true }
            None => false,
        }
    }

    // ---------------------------------------------------------------- elemente
    pub fn colors(&self, k: Kind) -> (Color, Color, Color, Color) {
        let p = &self.p;
        match k {
            Kind::Plain => (p.el, p.elh, p.elb, p.tx),
            Kind::Go => (0xff1f6f3f, 0xff27874d, 0xff2c9a58, 0xffffffff),
            Kind::Stop => (0xff7a2330, 0xff93293a, 0xffa8374a, 0xffffffff),
            Kind::On => (p.ac, mix(p.ac, 0xffffffff, 0.12), p.ac, 0xffffffff),
            Kind::Ghost => (alpha(p.el, 0.0), p.elh, p.elb, p.tx),
        }
    }
    /// Buton cu text și, dacă e cazul, pictogramă în față.
    pub fn button(&mut self, i: Id, r: Rect, label: &str, icon: Option<super::icons::Icon>, k: Kind, size: f32) -> bool {
        self.button_en(i, r, label, icon, k, size, true)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn button_en(&mut self, i: Id, r: Rect, label: &str, icon: Option<super::icons::Icon>, k: Kind, size: f32, on: bool) -> bool {
        if !self.visible(&r) {
            return false;
        }
        let (h, held, click) = if on { self.press(i, &r) } else { (false, false, false) };
        let t = self.ease(sub(i, 1), h as u8 as f32, 140.0);
        let d = self.ease(sub(i, 2), held as u8 as f32, 90.0);
        let (bg, hi, ln, tx) = self.colors(k);
        let b = r.inset(d * 0.02 * r.w.min(60.0));
        let rad = (self.rad * 0.6).min(r.h / 2.0);
        let bg = if bg >> 24 == 0 { alpha(hi, t) } else { mix(bg, hi, t) };
        let (bg, ln) = if on { (bg, ln) } else { (if bg >> 24 == 255 { mix(bg, self.p.pn, 0.65) } else { bg }, mix(ln, self.p.pn, 0.5)) };
        self.fill(&b, rad, bg);
        self.line(&b, rad, 1.0, ln);
        let tx = if on { tx } else { mix(tx, self.p.pn, 0.55) };
        let st = Fonts::inter(500);
        // loc puțin: întâi cade pictograma, apoi se strânge scrisul, abia la urmă se taie textul
        let (mut icon, mut size) = (icon, size);
        if !label.is_empty() {
            let w = self.text_w(label, &st, size);
            if icon.is_some() && w + size * 1.57 > r.w - 8.0 {
                icon = None;
            }
            if icon.is_none() && w > r.w - 8.0 {
                size *= ((r.w - 8.0) / w).max(0.82);
            }
        }
        let isz = size * 1.12;
        let iw = if icon.is_some() { isz + if label.is_empty() { 0.0 } else { size * 0.45 } } else { 0.0 };
        let w = if label.is_empty() { 0.0 } else { self.text_w(label, &st, size).min(r.w - 7.0 - iw) };
        let x = r.x + (r.w - w - iw) / 2.0;
        if let Some(ic) = icon {
            self.icon(ic, x + isz / 2.0, r.y + r.h / 2.0, isz, tx);
        }
        if !label.is_empty() {
            self.text(&rect(x + iw, r.y, w + 0.6, r.h), label, &st, size, tx, Al::L);
        }
        click && on
    }
    pub fn btn_w(&mut self, label: &str, icon: bool, size: f32) -> f32 {
        let st = Fonts::inter(500);
        self.text_w(label, &st, size) + size * 1.5 + if icon { size * if label.is_empty() { 0.9 } else { 1.57 } } else { 0.0 }
    }
    /// Comutator.
    pub fn switch(&mut self, i: Id, x: f32, y: f32, v: bool, hot: bool) {
        let t = self.ease(i, v as u8 as f32, 200.0);
        let r = rect(x, y, 42.0, 24.0);
        let p = self.p;
        self.fill(&r, 12.0, mix(p.inp, p.ac, t));
        self.line(&r, 12.0, 1.0, mix(if hot { p.ac } else { p.elb }, p.ac, t));
        self.fill(&rect(x + 3.0 + 18.0 * t, y + 3.0, 18.0, 18.0), 9.0, mix(0xff9aa8c7, 0xffffffff, t));
    }
    /// Cursor orizontal. Întoarce valoarea nouă cât timp se trage de el.
    pub fn slider(&mut self, i: Id, r: Rect, v: f32, min: f32, max: f32, step: f32) -> Option<f32> {
        self.direct(&r, true);
        let (h, held, click) = self.press(i, &r);
        let held = held || click && self.touch;
        let k = ((v - min) / (max - min)).clamp(0.0, 1.0);
        let p = self.p;
        let y = r.y + r.h / 2.0;
        let t = self.ease(sub(i, 1), (h || held) as u8 as f32, 140.0);
        let track = rect(r.x + 7.0, y - 2.5, r.w - 14.0, 5.0);
        self.fill(&track, 2.5, mix(p.inp, p.tx, 0.16));
        self.fill(&rect(track.x, track.y, track.w * k, 5.0), 2.5, p.ac);
        let cx = track.x + track.w * k;
        if t > 0.0 {
            self.fill(&rect(cx - 7.0 - 5.0 * t, y - 7.0 - 5.0 * t, 14.0 + 10.0 * t, 14.0 + 10.0 * t), 12.0, alpha(p.ac, 0.25 * t));
        }
        self.fill(&rect(cx - 7.0, y - 7.0, 14.0, 14.0), 7.0, mix(p.ac, 0xffffffff, 0.45));
        let mut n = None;
        if held {
            n = Some(min + ((self.mouse.0 - track.x) / track.w).clamp(0.0, 1.0) * (max - min));
        } else if h && self.wheel.1 != 0.0 && self.mods.ctrl {
            n = Some(v - self.wheel.1 * step);
            self.wheel.1 = 0.0;
        }
        n.map(|n| (min + ((n - min) / step).round() * step).clamp(min, max)).map(|n| (n * 1000.0).round() / 1000.0).filter(|n| (*n - v).abs() > step * 0.01)
    }
    /// Selector: întoarce poziția aleasă din listă.
    pub fn select(&mut self, i: Id, r: Rect, items: &[String], cur: usize) -> Option<usize> {
        let (h, _, click) = self.press(i, &r);
        let open = self.menu.as_ref().map(|m| m.owner == i).unwrap_or(false);
        let p = self.p;
        let t = self.ease(sub(i, 1), (h || open) as u8 as f32, 140.0);
        self.fill(&r, 8.0, mix(p.el, p.elh, t));
        self.line(&r, 8.0, 1.0, if open { p.ac } else { p.elb });
        let st = Fonts::inter(400);
        let s = items.get(cur).map(|s| s.as_str()).unwrap_or("—");
        self.text(&rect(r.x + 10.0, r.y, r.w - 32.0, r.h), s, &st, 13.5, p.tx, Al::L);
        self.icon(super::icons::Icon::Down, r.right() - 14.0, r.y + r.h / 2.0, 12.0, p.mu);
        if click && !open {
            self.menu = Some(Menu { owner: i, at: r, items: items.to_vec(), sel: cur, hot: cur, find: String::new(), picked: None, css: std::mem::take(&mut self.menu_css), typed: self.now, born: self.now });
            self.scrolls.remove(&sub(i, 9));
            self.wake(0);
        }
        if open {
            if let Some(m) = self.menu.as_ref().and_then(|m| m.picked) {
                self.menu = None;
                self.wake(0);
                return Some(m).filter(|m| *m != cur);
            }
            if let Some(m) = &mut self.menu {
                m.at = r;
            }
        }
        None
    }
    fn menu_rect(&self, m: &Menu) -> Rect {
        let h = (m.items.len() as f32 * 30.0 + 10.0).min(330.0).min(self.h - 20.0);
        let w = m.at.w.max(150.0);
        let y = if m.at.bottom() + 4.0 + h < self.h - 4.0 { m.at.bottom() + 4.0 } else if m.at.y - 4.0 - h > 4.0 { m.at.y - 4.0 - h } else { (self.h - h - 6.0).max(4.0) };
        rect((m.at.right() - w).max(4.0), y, w, h)
    }
    fn draw_menu(&mut self) {
        let mut m = match self.menu.take() {
            Some(m) => m,
            None => return,
        };
        let r = self.menu_rect(&m);
        let p = self.p;
        let mut close = false;
        let keys = std::mem::take(&mut self.menu_keys);
        for k in &keys {
            match k.name.as_str() {
                "Escape" | "Tab" => close = true,
                "Enter" => m.picked = Some(m.hot),
                "ArrowDown" => m.hot = (m.hot + 1).min(m.items.len().saturating_sub(1)),
                "ArrowUp" => m.hot = m.hot.saturating_sub(1),
                "Home" => m.hot = 0,
                "End" => m.hot = m.items.len().saturating_sub(1),
                _ if !k.text.is_empty() => {
                    if self.now - m.typed > Duration::from_millis(1500) {
                        m.find.clear();
                    }
                    m.typed = self.now;
                    m.find.push_str(&if k.text == " " { " ".to_string() } else { crate::util::norm(&k.text) });
                    let n: Vec<String> = m.items.iter().map(|s| crate::util::norm(s)).collect();
                    if let Some(i) = n.iter().position(|s| s.starts_with(&m.find)).or_else(|| n.iter().position(|s| s.contains(&m.find))) { m.hot = i } else { m.find.clear() }
                }
                _ => {}
            }
        }
        let k = self.appear(sub(m.owner, 7), 130.0);
        let sid = sub(m.owner, 9);
        if self.now - m.born < Duration::from_millis(30) || !keys.is_empty() {
            let s = self.scrolls.entry(sid).or_default();
            let y = m.hot as f32 * 30.0;
            s.to = s.to.clamp((y - r.h + 60.0).max(0.0), y.max(0.0));
            s.y = s.to;
        }
        self.over(r, |u| {
            u.drop_shadow(&r, 10.0, 22.0, 0x88000000);
            u.fill(&r, 10.0, alpha(p.pn, 0.4 + 0.6 * k));
            u.line(&r, 10.0, 1.0, p.elb);
            let v = r.inset(5.0);
            let n = m.items.len();
            u.scroll(sid, v, n as f32 * 30.0, |u, y| {
                let a = ((v.y - y) / 30.0).max(0.0) as usize;
                for i in a..n.min(a + 14) {
                    let q = rect(v.x, y + i as f32 * 30.0, v.w, 29.0);
                    if u.hover(&q) {
                        u.cursor = Cursor::Hand;
                        m.hot = i;
                        if u.released {
                            m.picked = Some(i);
                        }
                    }
                    let st = Fonts::inter(if i == m.sel { 600 } else { 400 });
                    if i == m.hot {
                        u.fill(&q, 7.0, if i == m.sel { p.ac } else { p.el });
                    }
                    let c = if i == m.hot && i == m.sel { 0xffffffff } else if i == m.sel { mix(p.ac, p.tx, 0.35) } else { p.tx };
                    let st = match m.css.get(i) { Some(f) if !f.is_empty() => u.fonts.style(None, f, 400, false), _ => st };
                    u.text(&rect(q.x + 9.0, q.y, q.w - 14.0, q.h), &m.items[i], &st, if m.css.is_empty() { 13.5 } else { 15.0 }, c, Al::L);
                }
            });
        });
        if m.picked.is_some() {
            self.wake(0);
        }
        if !close {
            self.menu = Some(m);
        }
    }

    // ---------------------------------------------------------------- derulare
    pub fn scroll_to(&mut self, i: Id, y0: f32, y1: f32, view: f32, center: bool) {
        let s = self.scrolls.entry(i).or_default();
        if center {
            s.to = (y0 + y1) / 2.0 - view / 2.0;
        } else if y0 < s.to {
            s.to = y0;
        } else if y1 > s.to + view {
            s.to = y1 - view;
        }
        s.max = s.max.max(s.to);
        self.wake(0);
    }
    pub fn scroll_top(&mut self, i: Id) {
        self.scrolls.insert(i, Scroll::default());
    }
    pub fn scroll_get(&self, i: Id) -> f32 {
        self.scrolls.get(&i).map(|s| s.y).unwrap_or(0.0)
    }
    /// Zonă derulabilă; întoarce poziția pe ecran a începutului conținutului. Se închide cu `scroll_end`.
    pub fn scroll_begin(&mut self, i: Id, r: Rect, content: f32) -> f32 {
        let mut s = self.scrolls.get(&i).copied().unwrap_or_default();
        s.max = (content - r.h).max(0.0);
        s.to = s.to.clamp(0.0, s.max);
        let d = s.to - s.y;
        if d.abs() < 0.5 || self.motion == 0.0 {
            s.y = s.to;
        } else {
            s.y += d * (1.0 - (-22.0 * self.dt).exp());
            self.wake(0);
        }
        if self.touch {
            if self.pan_id == Some(i) && self.pan != 0.0 {
                s.y += self.pan;
                s.to = s.y;
                self.pan = 0.0;
            }
            if let Some((_, v)) = self.fling.filter(|f| f.0 == i) {
                s.y = (s.y + v * self.dt).clamp(0.0, s.max);
                s.to = s.y;
                let v = v * (-2.4 * self.dt).exp();
                self.fling = if v.abs() < 20.0 || s.y <= 0.0 || s.y >= s.max { None } else { Some((i, v)) };
                self.wake(0);
            }
        }
        s.y = s.y.clamp(0.0, s.max);
        s.to = s.to.clamp(0.0, s.max);
        let sy = (s.y * self.scale).round() / self.scale;
        let bar = rect(r.right() - 9.0, r.y, 9.0, r.h);
        let mut hot = false;
        if s.max > 0.0 {
            let th = (r.h * r.h / content).max(28.0);
            let ty = r.y + (r.h - th) * s.y / s.max;
            let bid = sub(i, 77);
            if (self.hover(&bar) && self.active == 0 && !self.touch) || self.active == bid {
                hot = true;
                if self.pressed && self.active == 0 {
                    self.active = bid;
                    s.grab = Some(if self.mouse.1 >= ty && self.mouse.1 < ty + th { self.mouse.1 - ty } else { th / 2.0 });
                    self.pressed = false;
                }
            }
            if let (Some(g), true) = (s.grab, self.active == bid) {
                s.to = ((self.mouse.1 - g - r.y) / (r.h - th) * s.max).clamp(0.0, s.max);
                s.y = s.to;
            } else {
                s.grab = None;
            }
        }
        self.scrolls.insert(i, s);
        self.stack.push((i, r, self.clip, content, hot));
        let p = self.px(&r);
        let old = self.clip;
        self.clip = [old[0].max(p.x as i32), old[1].max(p.y as i32), old[2].min(p.right() as i32), old[3].min(p.bottom() as i32)];
        r.y - sy
    }
    /// Poate `i` să ia rotița acum? Nu, cât timp alt loc e în mijlocul unui gest.
    pub fn wheel_for(&self, i: Id) -> bool {
        match self.latch {
            Some((id, at, m)) => id == i || (self.now - at).as_millis() > 300 || (self.mouse.0 - m.0).abs() + (self.mouse.1 - m.1).abs() > 12.0,
            None => true,
        }
    }
    pub fn scroll_end(&mut self) {
        let (i, r, clip, content, hot) = match self.stack.pop() {
            Some(x) => x,
            None => return,
        };
        // rotița o ia zona cea mai din interior care mai are unde merge
        let on = self.hover(&r);
        let mut s = self.scrolls.get(&i).copied().unwrap_or_default();
        if self.wheel.1 != 0.0 && s.max > 0.0 && on && !self.mods.ctrl && self.wheel_for(i) {
            let to = (s.to + self.wheel.1 * 76.0).clamp(0.0, s.max);
            if to != s.to {
                s.to = to;
                self.wheel.1 = 0.0;
                self.latch = Some((i, self.now, self.mouse));
                self.scrolls.insert(i, s);
                self.wake(0);
            } else if self.latch.map(|l| l.0 == i && (self.now - l.1).as_millis() <= 300).unwrap_or(false) {
                // la capăt: gestul se termină aici, nu sare în altă listă
                self.latch = Some((i, self.now, self.mouse));
                self.wheel.1 = 0.0;
            }
        }
        // gestul îl ia zona cea mai din interior de sub deget, dacă are unde merge în direcția aceea
        if self.touch && self.pan != 0.0 && self.pan_id.is_none() && s.max > 0.0 && self.at(self.pan_from, &r) && (if self.pan > 0.0 { s.y < s.max } else { s.y > 0.0 }) {
            self.pan_id = Some(i);
            s.y = (s.y + self.pan).clamp(0.0, s.max);
            s.to = s.y;
            self.pan = 0.0;
            self.scrolls.insert(i, s);
            self.wake(0);
        }
        self.clip = clip;
        if s.max > 0.0 {
            let k = self.ease(sub(i, 78), if hot { 1.0 } else if on { 0.6 } else { 0.25 }, 180.0);
            let th = (r.h * r.h / content).max(28.0);
            let ty = r.y + (r.h - th) * s.y / s.max;
            let w = if hot { 6.0 } else { 4.0 };
            self.fill(&rect(r.right() - w - 1.5, ty + 2.0, w, th - 4.0), w / 2.0, alpha(self.p.mu, 0.15 + 0.6 * k));
        }
    }
    pub fn scroll<T>(&mut self, i: Id, r: Rect, content: f32, f: impl FnOnce(&mut Ui, f32) -> T) -> T {
        let y = self.scroll_begin(i, r, content);
        let t = f(self, y);
        self.scroll_end();
        t
    }

    // ---------------------------------------------------------------- câmpuri de text
    pub fn set_focus(&mut self, i: Id, all: bool, len: usize) {
        self.focus = i;
        let e = self.edits.entry(i).or_default();
        e.cur = len;
        e.sel = if all { 0 } else { len };
        self.last_input = self.now;
        self.wake(0);
    }
    /// Câmp pe un rând. Întoarce `true` când textul s-a schimbat.
    pub fn input(&mut self, i: Id, r: Rect, s: &mut String, hint: &str, size: f32) -> bool {
        let rad = if r.h > 40.0 { r.h / 2.0 } else { 8.0 };
        self.input_in(i, r, s, hint, size, rad, 0.0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn input_in(&mut self, i: Id, r: Rect, s: &mut String, hint: &str, size: f32, rad: f32, lead: f32) -> bool {
        self.order.push(i);
        let p = self.p;
        let f = self.focus == i;
        let t = self.ease(sub(i, 1), f as u8 as f32, 160.0);
        if t > 0.0 {
            let k = 3.5 * t;
            self.fill(&rect(r.x - k, r.y - k, r.w + 2.0 * k, r.h + 2.0 * k), rad + k, alpha(p.ac, 0.2 * t));
        }
        self.fill(&r, rad, p.inp);
        self.line(&r, rad, if rad > 12.0 { 2.0 } else { 1.0 }, mix(p.ln, p.ac, t));
        let px = if rad > 12.0 { 16.0 } else { 9.0 };
        let v = rect(r.x + px + lead, r.y + 1.0, r.w - 2.0 * px - lead, r.h - 2.0);
        self.edit(i, &r, v, s, hint, size, false)
    }
    /// Câmp fără chenar (paleta de comenzi).
    pub fn plain_input(&mut self, i: Id, r: Rect, s: &mut String, hint: &str, size: f32) -> bool {
        self.order.push(i);
        self.edit(i, &r, r, s, hint, size, false)
    }
    /// Apăsarea tocmai a început pe acest element.
    pub fn pressed_on(&self, i: Id) -> bool {
        self.pressed && self.active == i
    }
    pub fn area(&mut self, i: Id, r: Rect, s: &mut String, hint: &str, size: f32) -> bool {
        self.order.push(i);
        let p = self.p;
        let t = self.ease(sub(i, 1), (self.focus == i) as u8 as f32, 160.0);
        self.fill(&r, 10.0, p.inp);
        self.line(&r, 10.0, 1.0, mix(p.ln, p.ac, t));
        self.edit(i, &r, r.inset(10.0), s, hint, size, true)
    }
    #[allow(clippy::too_many_arguments)]
    fn edit(&mut self, i: Id, hit: &Rect, v: Rect, s: &mut String, hint: &str, size: f32, multi: bool) -> bool {
        let st = Fonts::inter(400);
        let p = self.p;
        let mut e = self.edits.remove(&i).unwrap_or_default();
        let fix = |s: &str, mut k: usize| { k = k.min(s.len()); while !s.is_char_boundary(k) { k -= 1 } k };
        (e.cur, e.sel) = (fix(s, e.cur), fix(s, e.sel));
        let lh = size * 1.45;
        let para = if multi { Some(self.para(s, &st, size, v.w - 8.0, 1.45)) } else { None };
        let sid = sub(i, 5);
        let over = self.hover(hit) && (self.active == 0 || self.active == i);
        if over {
            self.cursor = Cursor::Text;
        }
        // poziția din text aflată sub un punct
        let locate = |u: &mut Ui, s: &str, e: &Edit, mx: f32, my: f32| -> usize {
            let (a, b, x0) = match &para {
                Some(q) => {
                    let k = ((my - v.y + u.scroll_get(sid)) / lh).max(0.0) as usize;
                    let l = q.lines[k.min(q.lines.len() - 1)];
                    (l.0, l.1, v.x)
                }
                None => (0, s.len(), v.x - e.off),
            };
            let (g, w) = u.fonts.shape(&s[a..b], &st, size * u.scale, 0.0);
            let x = (mx - x0) * u.scale;
            for (k, q) in g.iter().enumerate() {
                let n = g.get(k + 1).map(|n| n.x).unwrap_or(w);
                if x < (q.x + n) / 2.0 {
                    return a + q.at;
                }
            }
            b
        };
        if over && self.pressed && self.active == 0 {
            self.active = i;
            self.focus = i;
            self.taps += 1;
            let k = locate(self, s, &e, self.mouse.0, self.mouse.1);
            e.cur = k;
            if !self.mods.shift {
                e.sel = k;
            }
            match self.clicks {
                2 => { e.sel = word(s, k, false); e.cur = word(s, e.sel, true) }
                3.. => { e.sel = 0; e.cur = s.len() }
                _ => {}
            }
        } else if self.active == i && self.down && self.clicks == 0 {
            let k = locate(self, s, &e, self.mouse.0, self.mouse.1);
            if (self.mouse.0 - self.grab.0).abs() > 2.0 || k != e.cur {
                e.cur = k;
            }
        } else if self.pressed && !over && self.focus == i {
            self.focus = 0;
        }
        let mut changed = false;
        let mut moved = false;
        if let Some((t, cur, sel)) = if self.focus == i { self.typed.take() } else { None } {
            moved = true;
            changed = t != *s;
            *s = t;
            (e.cur, e.sel) = (fix(s, cur), fix(s, sel));
            self.last_input = self.now;
        }
        if self.focus == i {
            let keys = std::mem::take(&mut self.keys);
            let mut out = Vec::new();
            for mut k in keys {
                if k.used {
                    out.push(k);
                    continue;
                }
                let (a, b) = (e.cur.min(e.sel), e.cur.max(e.sel));
                let prev = |s: &str, c: usize| s[..c].chars().next_back().map(|x| c - x.len_utf8()).unwrap_or(0);
                let next = |s: &str, c: usize| s[c..].chars().next().map(|x| c + x.len_utf8()).unwrap_or(s.len());
                let mut go: Option<usize> = None;
                let mut ins: Option<String> = None;
                k.used = true;
                let c = k.mods.ctrl;
                match k.name.as_str() {
                    "ArrowLeft" if !k.mods.alt => go = Some(if c { word(s, prev(s, e.cur), false) } else if a != b && !k.mods.shift { a } else { prev(s, e.cur) }),
                    "ArrowRight" if !k.mods.alt => go = Some(if c { word(s, next(s, e.cur), true) } else if a != b && !k.mods.shift { b } else { next(s, e.cur) }),
                    "Home" => go = Some(if multi && !c { s[..e.cur].rfind('\n').map(|x| x + 1).unwrap_or(0) } else { 0 }),
                    "End" => go = Some(if multi && !c { s[e.cur..].find('\n').map(|x| x + e.cur).unwrap_or(s.len()) } else { s.len() }),
                    "ArrowUp" | "ArrowDown" if multi && !c => {
                        let q = para.as_ref().unwrap();
                        let l = line_of(q, e.cur);
                        let n = if k.name == "ArrowUp" { l.checked_sub(1) } else { Some(l + 1).filter(|n| *n < q.lines.len()) };
                        go = Some(match n {
                            Some(n) => { let (g, w) = self.fonts.shape(&s[q.lines[l].0..q.lines[l].1], &st, size * self.scale, 0.0); let x = g.iter().find(|g| g.at + q.lines[l].0 >= e.cur).map(|g| g.x).unwrap_or(w) / self.scale; let y = v.y + (n as f32 + 0.5) * lh - self.scroll_get(sid); locate(self, s, &e, v.x + x, y) }
                            None => if l == 0 { 0 } else { s.len() },
                        });
                    }
                    "Backspace" => { if a == b { e.sel = if c { word(s, prev(s, e.cur), false) } else { prev(s, e.cur) } } if e.cur != e.sel { ins = Some(String::new()) } }
                    "Delete" => { if a == b { e.sel = if c { word(s, next(s, e.cur), true) } else { next(s, e.cur) } } if e.cur != e.sel { ins = Some(String::new()) } }
                    "Enter" if multi && !c => ins = Some("\n".into()),
                    "Enter" if !c && !k.mods.alt => { self.enter = i; k.used = false }
                    "A" if c => { e.sel = 0; e.cur = s.len() }
                    "C" if c => { if a != b { self.copy = Some(s[a..b].to_string()) } }
                    "X" if c => { if a != b { self.copy = Some(s[a..b].to_string()); ins = Some(String::new()) } }
                    "V" if c => self.want_paste = true,
                    "Z" if c => {
                        let (from, to) = if k.mods.shift { (&mut e.redo, &mut e.undo) } else { (&mut e.undo, &mut e.redo) };
                        if let Some(x) = from.pop() {
                            to.push((std::mem::replace(s, x.0), e.cur));
                            e.cur = fix(s, x.1);
                            e.sel = e.cur;
                            changed = true;
                        }
                    }
                    "Tab" => {
                        let o = &self.old_order;
                        if let Some(x) = o.iter().position(|x| *x == i) {
                            let n = if k.mods.shift { (x + o.len() - 1) % o.len() } else { (x + 1) % o.len() };
                            self.focus = o[n];
                            self.edits.entry(self.focus).and_modify(|e| { e.sel = 0; e.cur = usize::MAX }).or_insert(Edit { cur: usize::MAX, ..Default::default() });
                        }
                    }
                    _ if !k.text.is_empty() && !c && !k.mods.alt && !k.mods.meta => ins = Some(k.text.clone()),
                    _ => k.used = false,
                }
                if let Some(g) = go {
                    e.cur = g;
                    if !k.mods.shift {
                        e.sel = g;
                    }
                    moved = true;
                }
                if let Some(t) = ins {
                    replace(s, &mut e, &t);
                    changed = true;
                }
                out.push(k);
            }
            self.keys = out;
            if let Some(t) = self.paste.take() {
                let t = t.replace("\r\n", "\n").replace('\r', "\n");
                replace(s, &mut e, &super::font::compose(&if multi { t } else { t.split_whitespace().collect::<Vec<_>>().join(" ") }));
                changed = true;
            }
        }
        // desenarea
        let sel = (e.cur.min(e.sel), e.cur.max(e.sel));
        let focus = self.focus == i && self.window_focus;
        let blink = focus && ((self.now - self.last_input).as_millis() / 530) % 2 == 0;
        if focus {
            self.wake(530 - ((self.now - self.last_input).as_millis() % 530) as u64);
        }
        if multi {
            let q = self.para(s, &st, size, v.w - 8.0, 1.45);
            if changed || moved {
                let l = line_of(&q, e.cur) as f32 * lh;
                self.scroll_to(sid, l, l + lh, v.h, false);
            }
            if s.is_empty() {
                let hp = self.para(hint, &st, size, v.w - 8.0, 1.45);
                self.draw_para(v.x, v.y, v.w, hint, &hp, &st, size, alpha(p.mu, 0.7), Al::L);
            }
            let text = s.clone();
            self.scroll(sid, v, q.h() + 4.0, |u, y| {
                for (k, l) in q.lines.iter().enumerate() {
                    let ly = y + k as f32 * lh;
                    if focus && sel.0 != sel.1 && sel.0 <= l.1 && sel.1 > l.0 {
                        let a = u.text_w(&text[l.0..sel.0.clamp(l.0, l.1)], &st, size);
                        let b = u.text_w(&text[l.0..sel.1.clamp(l.0, l.1)], &st, size) + if sel.1 > l.1 { 5.0 } else { 0.0 };
                        u.fill(&rect(v.x + a, ly, b - a, lh), 2.0, alpha(p.ac, 0.45));
                    }
                }
                u.draw_para(v.x, y, v.w, &text, &q, &st, size, p.tx, Al::L);
                if blink {
                    let k = line_of(&q, e.cur);
                    let x = u.text_w(&text[q.lines[k].0..e.cur.clamp(q.lines[k].0, q.lines[k].1)], &st, size);
                    u.fill(&rect(v.x + x, y + k as f32 * lh + 2.0, 1.6, lh - 4.0), 0.0, p.tx);
                }
            });
        } else {
            let cx = self.text_w(&s[..e.cur], &st, size);
            if self.focus == i {
                if cx - e.off > v.w - 2.0 { e.off = cx - v.w + 2.0 }
                if cx < e.off { e.off = (cx - 30.0).max(0.0) }
            } else {
                e.off = 0.0;
            }
            let base = v.y + v.h / 2.0 + size * 0.36;
            let (off, text) = (e.off, s.clone());
            if text.is_empty() {
                self.text(&v, hint, &st, size, alpha(p.mu, 0.75), Al::L);
            }
            self.note(&v, &text);
            self.clipped(&rect(v.x - 2.0, v.y, v.w + 4.0, v.h), |u| {
                if focus && sel.0 != sel.1 {
                    let (a, b) = (u.text_w(&text[..sel.0], &st, size), u.text_w(&text[..sel.1], &st, size));
                    u.fill(&rect(v.x + a - off, v.y + v.h / 2.0 - size * 0.7, b - a, size * 1.4), 2.0, alpha(p.ac, 0.45));
                }
                u.text_at(v.x - off, base, &text, &st, size, p.tx, 0.0);
                if blink {
                    u.fill(&rect(v.x + cx - off, v.y + v.h / 2.0 - size * 0.62, 1.6, size * 1.24), 0.0, p.tx);
                }
            });
        }
        if changed {
            self.last_input = self.now;
            self.wake(0);
        }
        if self.focus == i && self.touch {
            self.field = Some(Field { id: i, text: s.clone(), cur: e.cur, sel: e.sel, multi, taps: self.taps });
        }
        self.edits.insert(i, e);
        changed
    }
}
fn replace(s: &mut String, e: &mut Edit, t: &str) {
    let (a, b) = (e.cur.min(e.sel), e.cur.max(e.sel));
    e.undo.push((s.clone(), e.cur));
    if e.undo.len() > 200 {
        e.undo.remove(0);
    }
    e.redo.clear();
    s.replace_range(a..b, t);
    e.cur = a + t.len();
    e.sel = e.cur;
}
fn word(s: &str, at: usize, right: bool) -> usize {
    let w = |c: char| c.is_alphanumeric();
    if right {
        let mut it = s[at..].char_indices().skip_while(|c| !w(c.1)).skip_while(|c| w(c.1));
        it.next().map(|c| at + c.0).unwrap_or(s.len())
    } else {
        let mut k = at;
        while let Some(c) = s[..k].chars().next_back().filter(|c| !w(*c)) { k -= c.len_utf8() }
        while let Some(c) = s[..k].chars().next_back().filter(|c| w(*c)) { k -= c.len_utf8() }
        k
    }
}
fn line_of(p: &Para, at: usize) -> usize {
    p.lines.iter().rposition(|l| at >= l.0).unwrap_or(0)
}
/// Împarte textul pe rânduri: la spații, iar cuvintele mai late decât rândul se taie. Măsurile sunt în pixeli.
pub fn wrap(f: &mut Fonts, s: &str, st: &Style, size: f32, w: f32, spacing: f32) -> Vec<(usize, usize, f32)> {
    let mut out = Vec::new();
    let mut from = 0;
    for part in s.split('\n') {
        let (g, total) = f.shape(part, st, size, spacing);
        break_line(part, &g, total, w, &mut |a, b, w| out.push((from + a, from + b, w)));
        from += part.len() + 1;
    }
    out
}
/// Rândurile unui paragraf deja așezat. Întoarce `true` dacă a trebuit tăiat un cuvânt.
pub fn break_line(part: &str, g: &[Placed], total: f32, w: f32, out: &mut dyn FnMut(usize, usize, f32)) -> bool {
    let end = |k: usize| g.get(k).map(|g| (g.at, g.x)).unwrap_or((part.len(), total));
    let bytes = part.as_bytes();
    let (mut a, mut last, mut k, mut cutw) = (0usize, None::<usize>, 0usize, false);
    while k < g.len() {
        let sp = bytes[g[k].at] == b' ';
        if sp {
            last = Some(k);
        }
        if !sp && end(k + 1).1 - g[a].x > w * 1.0001 && k > a {
            let cut = match last.filter(|l| *l > a) {
                Some(l) => l,
                None => { cutw = true; k }
            };
            out(g[a].at, end(cut).0, end(cut).1 - g[a].x);
            a = cut;
            while a < g.len() && bytes[g[a].at] == b' ' {
                a += 1;
            }
            last = None;
            k = k.max(a);
            continue;
        }
        k += 1;
    }
    if a < g.len() {
        out(g[a].at, part.len(), total - g[a].x);
    } else if g.is_empty() {
        out(0, part.len(), 0.0);
    }
    cutw
}

/// Desenează pătrat cu pătrat; ce stă sub un dreptunghi opac care acoperă tot pătratul nu se mai desenează.
fn paint(c: &mut Canvas, items: &[Item], dirty: &[[i32; 4]]) {
    let own = c.clip;
    let solid: Vec<(usize, [i32; 4], i32)> = items.iter().enumerate().filter_map(|(i, x)| match &x.cmd {
        Cmd::Rect { r, rad, c } if c >> 24 == 255 => {
            let q = [(r.x as i32).max(x.clip[0]), (r.y as i32).max(x.clip[1]), (r.right() as i32).min(x.clip[2]), (r.bottom() as i32).min(x.clip[3])];
            Some((i, q, rad.ceil() as i32)).filter(|_| q[2] - q[0] >= CELL / 2 && q[3] - q[1] >= CELL / 2)
        }
        _ => None,
    }).collect();
    for d in dirty {
        let z = [own[0].max(d[0]), own[1].max(d[1]), own[2].min(d[2]), own[3].min(d[3])];
        let mut ty = z[1];
        while ty < z[3] {
            let by = ((ty / CELL + 1) * CELL).min(z[3]);
            let mut tx = z[0];
            while tx < z[2] {
                let bx = ((tx / CELL + 1) * CELL).min(z[2]);
                let t = [tx, ty, bx, by];
                tx = bx;
                // colțurile rotunjite nu acoperă: pătratul trebuie să fie în afara lor
                let hides = |q: &[i32; 4], r: i32| t[0] >= q[0] && t[1] >= q[1] && t[2] <= q[2] && t[3] <= q[3] && ((t[0] >= q[0] + r && t[2] <= q[2] - r) || (t[1] >= q[1] + r && t[3] <= q[3] - r));
                let from = solid.iter().rev().find(|s| hides(&s.1, s.2)).map(|s| s.0).unwrap_or(0);
                for i in &items[from..] {
                    if i.b[0] < t[2] && i.b[2] > t[0] && i.b[1] < t[3] && i.b[3] > t[1] {
                        c.clip = [t[0].max(i.clip[0]), t[1].max(i.clip[1]), t[2].min(i.clip[2]), t[3].min(i.clip[3])];
                        one(c, i);
                    }
                }
            }
            ty = by;
        }
    }
    c.clip = own;
}
fn one(c: &mut Canvas, i: &Item) {
    match &i.cmd {
        Cmd::Rect { r, rad, c: k } => c.round(r, *rad, *k),
        Cmd::Border { r, rad, t, c: k } => c.border(r, *rad, *t, *k),
        Cmd::Grad { r, rad, deg, stops } => c.grad_angle(r, *rad, *deg, stops),
        Cmd::Glow { x, y, rx, ry, c: k } => c.glow(*x, *y, *rx, *ry, *k),
        Cmd::Shadow { r, rad, size, c: k } => c.shadow(r, *rad, *size, *k),
        Cmd::Image { im, x, y, o } => c.image(im, *x, *y, *o),
        Cmd::Mask { m, x, y, c: k } => c.mask(&m.mask, *x, *y, *k),
        Cmd::Text { x, y, run, c: k } => {
            let (a, b) = (c.clip[0], c.clip[2]);
            for (g, dx) in run.iter() {
                let gx = (x + dx) as i32 + g.x;
                if g.mask.w > 0 && gx < b && gx + g.mask.w as i32 > a {
                    c.mask(&g.mask, gx, *y as i32 + g.y, *k);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Redesenarea parțială trebuie să dea exact aceeași imagine ca una de la zero.
    #[test]
    fn partial_equals_full() {
        let p = super::super::theme::THEMES[0].pal();
        let scene = |u: &mut Ui, k: usize| {
            u.fill(&rect(0.0, 0.0, 600.0, 400.0), 0.0, p.bg);
            u.glow(100.0, 0.0, 400.0, 300.0, p.glow);
            let r = rect(20.0, 20.0, 400.0, 340.0);
            u.drop_shadow(&r, 14.0, 20.0, 0x66000000);
            u.fill(&r, 14.0, p.pn);
            u.line(&r, 14.0, 1.0, p.ln);
            let y = u.scroll_begin(id("s"), r.inset(10.0), 2000.0);
            for i in 0..60 {
                let q = rect(30.0, y + i as f32 * 33.0 - k as f32 * 7.0, 370.0, 30.0);
                u.fill(&q, 8.0, if i == k { p.ac } else { p.card });
                u.text(&q.inset(4.0), &format!("Rândul {} și încă ceva", i * k), &Fonts::inter(400), 14.0, p.tx, Al::L);
            }
            u.scroll_end();
            u.grad(&rect(440.0, 30.0 + k as f32, 120.0, 60.0), 10.0, 135.0, &[p.gd, p.ac]);
            u.icon(super::super::icons::Icon::Play, 500.0, 200.0, 20.0 + k as f32, p.tx);
        };
        let (mut u, mut f) = (Ui::new(1.25), Frame::new(750, 500));
        let mut rects = 0;
        for k in 0..8 {
            u.begin(750, 500);
            scene(&mut u, k);
            let d = u.end(&mut f, k == 0);
            rects += d.len();
            let (mut v, mut g) = (Ui::new(1.25), Frame::new(750, 500));
            v.begin(750, 500);
            scene(&mut v, k);
            v.end(&mut g, true);
            assert_eq!(f.px.iter().zip(&g.px).filter(|(a, b)| a != b).count(), 0, "cadrul {}", k);
        }
        u.begin(750, 500);
        scene(&mut u, 7);
        assert!(rects > 8 && u.end(&mut f, false).is_empty(), "un cadru identic nu redesenează nimic");
    }
}
