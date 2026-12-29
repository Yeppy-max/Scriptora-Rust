//! Fereastra de setări: aceleași file și aceleași chei ca în panoul web, plus toate fonturile din calculator.
use super::dialogs::{btn, MEDIA};
use super::font::Fonts;
use super::gfx::*;
use super::icons::Icon;
use super::panel::*;
use super::prefs::{self, pretty, Macro, PANELS};
use super::theme;
use super::ui::*;
use crate::json::{parse, Json};
use crate::util::norm;

pub static TABS: &[(&str, Icon)] = &[
    ("Biblie", Icon::Book), ("Traduceri", Icon::Globe), ("Afișare", Icon::Screen), ("Fundal", Icon::Image), ("Text", Icon::Type), ("Ceas", Icon::Clock), ("Widgeturi", Icon::Puzzle), ("Scene", Icon::Layers), ("Teme", Icon::Palette), ("Aspect", Icon::Spark),
    ("Butoane", Icon::Buttons), ("Taste", Icon::Keyboard), ("Aranjare", Icon::Layout), ("Date", Icon::Data),
];
pub type Opts = &'static [(&'static str, &'static str)];
#[derive(Clone, Copy)]
pub enum Ctl {
    Sel(Opts),
    Num(Opts), // listă cu valori numerice
    Font(bool), // true: prima opțiune e „Ca textul”
    Range(f32, f32, f32),
    Check,
    Color,
    Text,
    Time,
    Media(bool), // true = font
    Upload(bool),
}
#[derive(Clone, Copy)]
pub struct Field {
    pub ui: bool, // preferință a panoului, nu a proiecției
    pub k: &'static str,
    pub l: &'static str,
    pub c: Ctl,
}
const fn s(k: &'static str, l: &'static str, c: Ctl) -> Field {
    Field { ui: false, k, l, c }
}
const fn u(k: &'static str, l: &'static str, c: Ctl) -> Field {
    Field { ui: true, k, l, c }
}
use Ctl::*;
pub const POS: Opts = &[("c", "Centru"), ("tl", "Stânga sus"), ("tr", "Dreapta sus"), ("bl", "Stânga jos"), ("br", "Dreapta jos"), ("bc", "Jos centru"), ("tc", "Sus centru")];
pub const CORN: Opts = &[("tl", "Stânga sus"), ("tr", "Dreapta sus"), ("bl", "Stânga jos"), ("br", "Dreapta jos"), ("free", "Liber (din Editor)")];
pub const ALIGN: Opts = &[("center", "Centru"), ("left", "Stânga"), ("right", "Dreapta")];
pub const VALIGN: Opts = &[("top", "Sus"), ("center", "Centru"), ("bottom", "Jos")];
pub const LABP: Opts = &[("bottom", "Sub text"), ("top", "Deasupra textului")];
pub const WEIGHT: Opts = &[("300", "Subțire"), ("400", "Normal"), ("500", "Mediu"), ("600", "Semi-aldin"), ("700", "Aldin"), ("900", "Foarte gros")];
pub const DIAL: Opts = &[("digital", "Digital"), ("analog", "Analogic")];
pub const TRANS: Opts = &[
    ("fade", "Fade"), ("slide-up", "Slide sus"), ("slide-down", "Slide jos"), ("slide-left", "Slide stânga"), ("slide-right", "Slide dreapta"), ("push-up", "Push sus"), ("push-left", "Push stânga"), ("push-right", "Push dreapta"), ("zoom-in", "Zoom in"), ("zoom-out", "Zoom out"), ("pop", "Pop elastic"),
    ("shrink", "Shrink"), ("blur", "Blur"), ("blur-zoom", "Blur + Zoom"), ("reveal-h", "Reveal oriz."), ("reveal-v", "Reveal vert."), ("cinema", "Cinema"), ("flip-x", "Flip 3D X"), ("flip-y", "Flip 3D Y"), ("tilt", "Tilt 3D"), ("rotate", "Rotate"), ("swing", "Swing"), ("drop", "Drop"), ("none", "Fără"),
];
pub static SHOW: &[Field] = &[
    s("aspect", "Raport ecran (previzualizare)", Sel(&[("16/9", "16:9"), ("16/10", "16:10"), ("4/3", "4:3"), ("21/9", "21:9")])), s("margin", "Margini ecran", Range(0.0, 20.0, 1.0)), s("align", "Aliniere text", Sel(ALIGN)), s("maxFont", "Mărime maximă font", Range(4.0, 20.0, 0.5)), s("valign", "Așezare pe verticală", Sel(VALIGN)),
    s("autoContrast", "Contrast automat (întunecă doar cât trebuie)", Check), s("idleMode", "Când nu e verset", Sel(&[("clock", "Ceas / widgeturi"), ("black", "Black screen")])), s("fade", "Durată tranziție", Range(100.0, 2000.0, 50.0)), s("obsPos", "OBS: poziția benzii", Sel(&[("bottom", "Jos"), ("top", "Sus"), ("full", "Tot ecranul")])),
    s("obsBox", "OBS: fundal sub text", Check),
];
pub static BACK: &[Field] = &[
    s("bgType", "Tip fundal", Sel(&[("solid", "Culoare"), ("gradient", "Gradient"), ("animated", "Animat"), ("media", "Imagine/video/GIF")])), s("anim", "Animație", Sel(&[("aurora", "Aurora"), ("shift", "Gradient viu"), ("stars", "Stele"), ("bokeh", "Bokeh")])), s("animSpeed", "Viteză animație", Range(0.2, 3.0, 0.1)), s("color1", "Culoare 1", Color),
    s("color2", "Culoare 2", Color), s("color3", "Culoare accent", Color), s("angle", "Unghi gradient", Range(0.0, 360.0, 5.0)), s("media", "Fișier media", Media(false)), s("media", "Încarcă fișier", Upload(false)), s("overlay", "Întunecare (overlay)", Range(0.0, 0.9, 0.05)),
];
pub static BACKI: &[Field] = &[
    s("ibgType", "Tip fundal", Sel(&[("solid", "Culoare"), ("gradient", "Gradient"), ("animated", "Animat"), ("media", "Imagine/video/GIF")])), s("ianim", "Animație", Sel(&[("aurora", "Aurora"), ("shift", "Gradient viu"), ("stars", "Stele"), ("bokeh", "Bokeh")])), s("ianimSpeed", "Viteză animație", Range(0.2, 3.0, 0.1)), s("icolor1", "Culoare 1", Color),
    s("icolor2", "Culoare 2", Color), s("icolor3", "Culoare accent", Color), s("iangle", "Unghi gradient", Range(0.0, 360.0, 5.0)), s("imedia", "Fișier media", Media(false)), s("imedia", "Încarcă fișier", Upload(false)), s("ioverlay", "Întunecare (overlay)", Range(0.0, 0.9, 0.05)),
];
pub static TEXT: &[Field] = &[
    s("fontFamily", "Font verset", Font(false)), s("fontFile", "Font propriu", Media(true)), s("fontFile", "Încarcă font (.ttf, .otf, .woff)", Upload(true)), s("fontWeight", "Grosime", Num(WEIGHT)), s("italic", "Cursiv", Check), s("upper", "Majuscule", Check), s("quotes", "Ghilimele „ ” în jurul versetului", Check), s("vnum", "Numerele versetelor la intervale", Check),
    s("lineH", "Spațiu între rânduri", Range(0.9, 2.0, 0.05)), s("letterSp", "Spațiu între litere", Range(-0.05, 0.3, 0.01)), s("textColor", "Culoare text", Color), s("shadow", "Umbră text", Range(0.0, 1.0, 0.05)), s("stroke", "Contur text", Range(0.0, 0.12, 0.005)), s("strokeColor", "Culoare contur", Color), s("showLabel", "Referință vizibilă", Check),
    s("labelPos", "Poziția referinței", Sel(LABP)), s("labelSize", "Mărime referință", Range(2.0, 12.0, 0.5)), s("labelColor", "Culoare referință", Color), s("boxOn", "Casetă în spatele textului", Check), s("boxColor", "Culoare casetă", Color), s("boxOp", "Opacitate casetă", Range(0.0, 1.0, 0.05)), s("boxRad", "Rotunjire casetă", Range(0.0, 8.0, 0.5)),
    s("boxBlur", "Estompare sub casetă", Range(0.0, 30.0, 1.0)), s("hlStyle", "Evidențierea cuvintelor", Sel(&[("mark", "Marker"), ("color", "Culoare"), ("underline", "Subliniere"), ("glow", "Strălucire")])), s("hlColor", "Culoarea evidențierii", Color), s("readWpm", "Ritmul citirii împreună", Range(40.0, 220.0, 5.0)),
];
pub static CLOCK: &[Field] = &[
    s("clockStyle", "Stil ceas", Sel(DIAL)), s("format24", "Format 24 de ore", Check), s("showSeconds", "Arată secundele", Check), s("blinkColon", "Două puncte pâlpâitoare", Check), s("clockSize", "Mărime ceas", Range(8.0, 40.0, 1.0)), s("clockColor", "Culoare ceas", Color), s("clockFont", "Font ceas", Font(true)), s("clockPos", "Poziție ceas", Sel(POS)),
    s("showDate", "Arată data", Check), s("dateStyle", "Format dată", Sel(&[("long", "Lung"), ("short", "Scurt"), ("num", "Numeric")])),
];
pub static WIDG: &[Field] = &[
    s("idleLogo", "Logo Scriptora pe ecranul de așteptare", Check), s("daily", "Versetul zilei", Check), s("feast", "Sărbători creștine", Sel(&[("off", "Fără"), ("nou", "Calendar nou (25 dec., Paște ortodox)"), ("vechi", "Calendar vechi (7 ian.)"), ("apus", "Apusean (Paște catolic/protestant)")])), s("title", "Mesaj deasupra ceasului", Text), s("titleSize", "Mărime mesaj", Range(2.0, 14.0, 1.0)),
    s("cdOn", "Numărătoare inversă", Check), s("cdTime", "Ora țintă", Time), s("cdLabel", "Etichetă", Text), s("tickOn", "Banner derulant", Check), s("tickText", "Text banner", Text), s("tickSpeed", "Viteză banner", Range(1.0, 10.0, 1.0)), s("logoOn", "Logo", Check), s("logoFile", "Fișier logo", Media(false)), s("logoFile", "Încarcă logo", Upload(false)),
    s("logoPos", "Colț logo", Sel(CORN)), s("logoSize", "Mărime logo", Range(4.0, 30.0, 1.0)),
];
static LOOK: &[(&str, &[Field])] = &[
    ("Text și densitate", &[u("fs", "Mărime text interfață", Range(11.0, 20.0, 1.0)), u("dens", "Densitate liste", Sel(&[("0.6", "Compact"), ("1", "Normal"), ("1.4", "Aerisit")]))]),
    ("Mișcare și previzualizare", &[u("anim", "Animații în panou", Sel(&[("full", "Complete"), ("less", "Discrete"), ("off", "Fără")])), u("splash", "Animație la pornire", Check), u("eco", "Previzualizare economică", Check), u("showNext", "Arată ce urmează", Check), u("showWords", "Cuvintele de pe ecran, pentru evidențiere", Check)]),
    ("Panouri", &[u("headStyle", "Antet panouri", Sel(&[("gradient", "Gradient"), ("flat", "Culoare plată"), ("none", "Fără fundal")])), u("shadow", "Umbre sub panouri", Check), u("radius", "Rotunjire colțuri", Range(0.0, 28.0, 1.0)), u("gap", "Spațiu între panouri", Range(0.0, 24.0, 1.0))]),
];
static BEHAVE: &[Field] = &[
    u("autoLive", "Deschide singură proiecția când afișez ceva", Check), u("autoProject", "Proiectează automat la căutarea referinței", Check), u("navMode", "Săgețile proiectează", Sel(&[("ifVisible", "Doar dacă e ceva pe ecran"), ("live", "Mereu"), ("never", "Niciodată (doar selectează)")])), u("clickProject", "Clic pe verset îl proiectează", Check),
    u("autoFocus", "Tastarea merge direct în căutare", Check), u("suggest", "Sugestii în timp ce scrii", Check), u("pageLen", "Împarte textele mai lungi de (0 = nu)", Range(0.0, 600.0, 20.0)),
];
static BTNS: Field = u("btnSize", "Mărimea butoanelor", Sel(&[("s", "Mici"), ("m", "Medii"), ("l", "Mari (ecran tactil)")]));
pub struct Pre {
    pub n: &'static str,
    pub anim: &'static str, // gol = fără mișcare
    pub c: [&'static str; 3],
}
pub static PRE: &[Pre] = &[
    Pre { n: "Noapte", anim: "", c: ["#0b1d3a", "#000000", ""] }, Pre { n: "Aur", anim: "", c: ["#3a2a0b", "#0c0802", ""] }, Pre { n: "Pădure", anim: "", c: ["#0f3a2a", "#030d09", ""] }, Pre { n: "Vișiniu", anim: "", c: ["#3a0f1e", "#0d0307", ""] }, Pre { n: "Negru", anim: "", c: ["#000000", "#000000", ""] },
    Pre { n: "Aurora", anim: "aurora", c: ["#050b1a", "#2a6cff", "#19c9a5"] }, Pre { n: "Stele", anim: "stars", c: ["#050816", "#0b1d3a", "#ffffff"] }, Pre { n: "Bokeh", anim: "bokeh", c: ["#1a0b2e", "#0b0b1a", "#f5c542"] }, Pre { n: "Viu", anim: "shift", c: ["#0b1d3a", "#3d1f6b", "#0f6b6b"] },
];
fn unit(k: &str) -> &'static str {
    match k.strip_prefix('i').filter(|k| ["overlay", "angle", "animSpeed"].contains(k)).unwrap_or(k) {
        "letterSp" | "stroke" => " em", "labelSize" | "boxRad" | "margin" | "maxFont" | "clockSize" | "titleSize" | "logoSize" => "%", "boxBlur" | "fs" | "radius" | "gap" => " px", "readWpm" => " cuv/min", "pageLen" => " lit.", "fade" => " ms", "animSpeed" => "×", "angle" => "°", _ => "",
    }
}
pub fn all_fields() -> Vec<(&'static str, &'static Field)> {
    let mut v: Vec<(&str, &Field)> = Vec::new();
    for (t, l) in [("Afișare", SHOW), ("Fundal", BACK), ("Text", TEXT), ("Ceas", CLOCK), ("Widgeturi", WIDG), ("Taste", BEHAVE)] {
        v.extend(l.iter().map(|f| (t, f)));
    }
    LOOK.iter().for_each(|g| v.extend(g.1.iter().map(|f| ("Aspect", f))));
    v.push(("Butoane", &BTNS));
    v
}
pub fn labels() -> Vec<(&'static str, String)> {
    all_fields().into_iter().filter(|f| !matches!(f.1.c, Upload(_))).map(|(t, f)| (t, f.l.to_string())).collect()
}

#[derive(Default)]
pub struct Drawer {
    pub find: String,
    h: f32, // înălțimea conținutului, din cadrul trecut
    tab: usize,
    edit: Option<(String, String)>, // layoutul care se redenumește
    name: String,
    share: String,
    note: String,
}
/// Locul următorului element din pagină.
struct Flow {
    x: f32,
    y: f32,
    w: f32,
    col: usize,
    cols: usize,
    top: f32,
}
impl Flow {
    fn cell(&mut self, h: f32) -> Rect {
        let g = 14.0;
        let w = (self.w - g * (self.cols as f32 - 1.0)) / self.cols as f32;
        let r = rect(self.x + self.col as f32 * (w + g), self.y, w, h);
        self.col += 1;
        if self.col == self.cols {
            self.col = 0;
            self.y += h + 10.0;
        }
        r
    }
    fn full(&mut self, h: f32) -> Rect {
        if self.col > 0 {
            self.col = 0;
            self.y += 56.0;
        }
        let r = rect(self.x, self.y, self.w, h);
        self.y += h;
        r
    }
}

impl Panel {
    pub fn toggle_drawer(&mut self) {
        if self.mob.is_some() {
            return self.open_setting(self.tab);
        }
        self.ui.swallow();
        if self.drawer.take().is_some() {
            self.capture = None;
            self.focus_search();
        } else {
            self.lib = self.eng.get("/api/bible/library", &[]);
            self.refresh_media();
            self.drawer = Some(Drawer { tab: self.tab, ..Default::default() });
            self.sug.clear();
            self.ui.focus = 0;
            self.ui.scroll_top(id("panes"));
        }
        self.ui.wake(0);
    }
    pub fn find_setting(&mut self, l: &str) {
        if self.mob.is_some() {
            return;
        }
        if self.drawer.is_none() {
            self.toggle_drawer();
        }
        if let Some(d) = &mut self.drawer {
            d.find = l.into();
        }
    }
    pub fn open_tab(&mut self, n: &str) {
        self.tab = TABS.iter().position(|t| t.0 == n).unwrap_or(0);
        if self.mob.is_some() {
            return self.open_setting(self.tab);
        }
        if self.drawer.is_none() {
            self.toggle_drawer();
        }
    }
    pub fn set_bible_msg(&mut self, m: &str, k: char) {
        self.bible_msg = (m.into(), k);
        self.ui.wake(0);
    }

    // ---------------------------------------------------------------- un rând de setare
    fn val(&self, f: &Field) -> Json {
        if f.ui { self.pf.raw.get(f.k) } else { self.sts.get(f.k) }.cloned().unwrap_or(Json::Null)
    }
    fn put(&mut self, f: &Field, v: Json) {
        if f.ui {
            return self.pref(f.k, v);
        }
        let mut kv = vec![(f.k, v)];
        // un fișier încărcat se și folosește
        if let Upload(_) = f.c {
            match f.k { "media" => kv.push(("bgType", Json::from("media"))), "imedia" => { kv.push(("ibgType", Json::from("media"))); kv.push(("idleBg", Json::Bool(true))) } "logoFile" => kv.push(("logoOn", Json::Bool(true))), _ => {} }
        }
        self.set(kv);
    }
    fn font_items(&mut self, clock: bool) -> (Vec<String>, Vec<String>) {
        let mut v: Vec<(String, String)> = Vec::new();
        if clock {
            v.push(("".into(), "Ca textul".into()));
        }
        for (a, b) in [("Georgia, serif", "Georgia"), ("system-ui, sans-serif", "Inter (al aplicației)"), ("'Times New Roman', serif", "Times"), ("Arial, sans-serif", "Arial"), ("'Courier New', monospace", "Courier")] {
            v.push((a.into(), b.into()));
        }
        for f in self.ui.fonts.families() {
            if !["Georgia", "Times New Roman", "Arial", "Courier New"].contains(&f.as_str()) {
                v.push((format!("'{}', sans-serif", f.replace('\'', "")), f));
            }
        }
        v.into_iter().unzip()
    }
    /// Un card de setare: numele la stânga, controlul la dreapta.
    pub fn field(&mut self, f: &Field, r: Rect, key: Id) {
        if !self.ui.visible(&r) {
            return;
        }
        let p = self.ui.p;
        let k = sub(sub(key, id(f.k) as usize), f.l.len());
        let hot = self.ui.hover(&r);
        let t = self.ui.ease(sub(k, 1), hot as u8 as f32, 160.0);
        self.ui.fill(&r, 12.0, mix(p.card, p.cardh, t));
        self.ui.line(&r, 12.0, 1.0, mix(p.cardb, p.ac, t));
        let v = self.val(f);
        let c = rect(r.x + 13.0, r.y, r.w - 26.0, r.h);
        let mid = |h: f32| r.y + (r.h - h) / 2.0;
        let num = match &v { Json::Num(n) => *n as f32, Json::Str(s) => s.parse().unwrap_or(0.0), _ => 0.0 };
        let mut lw = c.w;
        let cw = (c.w * 0.5).clamp(110.0, 185.0);
        match f.c {
            Check => {
                lw -= 54.0;
                let (h, _, cl) = self.ui.press(k, &r);
                let on = v.truthy();
                self.ui.switch(sub(k, 2), c.right() - 42.0, mid(24.0), on, h);
                if cl {
                    self.put(f, Json::Bool(!on));
                }
            }
            Range(a, b, st) => {
                let txt = format!("{}{}", trim(num), unit(f.k));
                let pw = (self.ui.text_w(&txt, &Fonts::inter(600), 12.0) + 14.0).max(48.0);
                let sw = (c.w * 0.32).clamp(80.0, 130.0);
                lw -= pw + sw + 14.0;
                let q = rect(c.right() - pw, mid(24.0), pw, 24.0);
                self.ui.fill(&q, 7.0, p.inp);
                self.ui.line(&q, 7.0, 1.0, p.ln);
                self.ui.text(&q, &txt, &Fonts::inter(600), 12.0, p.gd, Al::C);
                if let Some(n) = self.ui.slider(k, rect(q.x - sw - 6.0, mid(26.0), sw, 26.0), num, a, b, st) {
                    self.put(f, Json::Num(n as f64));
                }
            }
            Sel(o) | Num(o) => {
                lw -= cw + 10.0;
                let cur = o.iter().position(|x| match &v { Json::Num(n) => x.0.parse::<f64>() == Ok(*n), v => v.as_str() == Some(x.0) }).unwrap_or(usize::MAX);
                let items: Vec<String> = o.iter().map(|x| x.1.to_string()).collect();
                if let Some(i) = self.ui.select(k, rect(c.right() - cw, mid(30.0), cw, 30.0), &items, cur) {
                    self.put(f, if let Num(_) = f.c { Json::Num(o[i].0.parse().unwrap_or(0.0)) } else { Json::from(o[i].0) });
                }
            }
            Font(clock) => {
                lw -= cw + 10.0;
                let (vals, items) = self.font_items(clock);
                let s = v.as_str().unwrap_or("");
                let cur = vals.iter().position(|x| x == s).unwrap_or(usize::MAX);
                self.ui.menu_css = vals.clone();
                let picked = self.ui.select(k, rect(c.right() - cw, mid(30.0), cw, 30.0), &items, cur);
                self.ui.menu_css.clear();
                if let Some(i) = picked {
                    self.put(f, Json::from(vals[i].as_str()));
                }
            }
            Color => {
                lw -= 56.0;
                let q = rect(c.right() - 44.0, mid(28.0), 44.0, 28.0);
                let (_, _, cl) = self.ui.press(k, &r);
                let col = hex(v.as_str().unwrap_or("#000000"));
                self.ui.fill(&q, 8.0, col);
                self.ui.line(&q, 8.0, 1.0, p.elb);
                if cl {
                    let f = *f;
                    self.pick_color(q, col, move |p, c| p.put(&f, Json::from(to_hex(c))));
                }
            }
            Text | Time => {
                let tw = if let Time = f.c { 90.0 } else { cw + 20.0 };
                lw -= tw + 10.0;
                let mut s = v.as_str().unwrap_or("").to_string();
                if self.ui.input(k, rect(c.right() - tw, mid(30.0), tw, 30.0), &mut s, if let Time = f.c { "10:00" } else { "" }, 13.5) {
                    self.put(f, Json::from(s));
                }
            }
            Media(font) => {
                lw -= cw + 10.0;
                let mut items = vec![if font { "— (fontul de mai sus)".to_string() } else { "—".into() }];
                items.extend(self.media.iter().filter(|m| is_font(m) == font).cloned());
                let s = v.as_str().unwrap_or("");
                let cur = if s.is_empty() { 0 } else { items.iter().position(|x| x == s).unwrap_or(usize::MAX) };
                if let Some(i) = self.ui.select(k, rect(c.right() - cw, mid(30.0), cw, 30.0), &items, cur) {
                    self.put(f, Json::from(if i == 0 { "" } else { &items[i] }));
                }
            }
            Upload(font) => {
                let w = self.ui.btn_w("Alege fișierul…", false, 12.5);
                lw -= w + 10.0;
                if self.ui.button(k, rect(c.right() - w, mid(28.0), w, 28.0), "Alege fișierul…", None, Kind::Plain, 12.5) {
                    let f = *f;
                    self.pick(if font { "Alege un font" } else { "Alege o imagine sau un video" }, if font { &["ttf", "otf", "woff"] } else { MEDIA }, false, false, move |p, v| p.upload(v[0].clone(), move |p, n| p.put(&f, Json::from(n))));
                }
            }
        }
        // numele, pe unul sau două rânduri
        let st = Fonts::inter(400);
        let q = self.ui.para(f.l, &st, 13.5, lw, 1.25);
        if q.lines.len() > 2 {
            self.ui.tip(sub(k, 9), &r, f.l);
        }
        let n = q.lines.len().min(2);
        for (i, l) in q.lines.iter().take(2).enumerate() {
            let y = r.y + r.h / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * 16.5;
            let s = if i == 1 && q.lines.len() > 2 { &f.l[l.0..] } else { &f.l[l.0..l.1] };
            self.ui.text(&rect(c.x, y - 9.0, lw, 18.0), s, &st, 13.5, p.tx, Al::L);
        }
    }
    fn fields(&mut self, l: &[Field], f: &mut Flow, key: Id) {
        for x in l {
            let r = f.cell(46.0);
            self.field(x, r, key);
        }
        f.full(0.0);
    }
    fn sub(&mut self, f: &mut Flow, t: &str) {
        f.full(if f.y > f.top + 1.0 { 8.0 } else { 0.0 });
        let r = f.full(24.0);
        let c = self.ui.p.gd;
        self.ui.text_at(r.x, r.y + 14.0, &t.to_uppercase(), &Fonts::inter(700), 11.0, c, 0.08);
    }
    fn hint(&mut self, f: &mut Flow, t: &str) {
        let st = Fonts::inter(400);
        f.full(0.0);
        let q = self.ui.para(t, &st, 12.5, f.w, 1.45);
        let r = f.full(q.h() + 10.0);
        let c = self.ui.p.mu;
        self.ui.draw_para(r.x, r.y, r.w, t, &q, &st, 12.5, c, Al::L);
    }
    fn msg(&mut self, f: &mut Flow, t: &str, k: char) {
        let st = Fonts::inter(400);
        let p = self.ui.p;
        let q = self.ui.para(t, &st, 13.0, f.w - 24.0, 1.45);
        let r = f.full(q.h() + 20.0);
        let (bg, tx, ln) = match k { 'o' => (0xff0f3a24, 0xffc9f5dc, 0xff1f6f3f), 'e' => (0xff3a1219, 0xffffd0d6, 0xff7a2330), _ => (p.verbg, p.vert, p.cardb) };
        self.ui.fill(&r, 10.0, bg);
        self.ui.line(&r, 10.0, 1.0, ln);
        self.ui.draw_para(r.x + 12.0, r.y + 10.0, r.w, t, &q, &st, 13.0, tx, Al::L);
        f.full(10.0);
    }
    /// Rând cu nume și butoane la dreapta. Întoarce butonul apăsat.
    fn urow(&mut self, f: &mut Flow, key: Id, name: &str, tag: &str, b: &[(&str, Option<Icon>, Kind, bool)], on: bool) -> Option<usize> {
        let p = self.ui.p;
        let r = f.full(46.0);
        f.full(6.0);
        if !self.ui.visible(&r) {
            return None;
        }
        self.ui.fill(&r, 12.0, p.card);
        self.ui.line(&r, 12.0, 1.0, if on { p.ac } else { p.cardb });
        let mut x = r.right() - 10.0;
        let mut out = None;
        for (i, (l, ic, k, en)) in b.iter().enumerate().rev() {
            let w = if l.is_empty() { 30.0 } else { self.ui.btn_w(l, ic.is_some(), 12.0) };
            x -= w;
            if self.ui.button_en(sub(key, i), rect(x, r.y + 9.0, w, 28.0), l, *ic, *k, 12.0, *en) {
                out = Some(i);
            }
            x -= 6.0;
        }
        let st = Fonts::inter(600);
        let tw = if tag.is_empty() { 0.0 } else { self.ui.text_w(tag, &Fonts::inter(400), 11.5) + 10.0 };
        self.ui.text(&rect(x - tw, r.y, tw, r.h), tag, &Fonts::inter(400), 11.5, p.mu, Al::L);
        self.ui.text(&rect(r.x + 14.0, r.y, x - tw - r.x - 20.0, r.h), name, &st, 13.5, p.tx, Al::L);
        out
    }
    /// Rând de butoane obișnuite.
    fn brow(&mut self, f: &mut Flow, key: Id, b: &[(&str, Option<Icon>, Kind, bool)]) -> Option<usize> {
        let r = f.full(36.0);
        f.full(10.0);
        let mut x = r.x;
        let mut out = None;
        let mut r = r;
        for (i, (l, ic, k, en)) in b.iter().enumerate() {
            let w = self.ui.btn_w(l, ic.is_some(), 13.5).min(r.w);
            if x > r.x && x + w > r.right() {
                r = f.full(36.0); // nu mai încape: rând nou
                f.full(10.0);
                x = r.x;
            }
            if self.ui.button_en(sub(key, i), rect(x, r.y, w, 36.0), l, *ic, *k, 13.5, *en) {
                out = Some(i);
            }
            x += w + 8.0;
        }
        out
    }
    /// Etichete care se așază pe mai multe rânduri. Întoarce pe cea apăsată.
    fn chips(&mut self, f: &mut Flow, key: Id, l: &[(String, bool)]) -> Option<usize> {
        f.full(0.0);
        let (mut x, mut out) = (f.x, None);
        for (i, (n, on)) in l.iter().enumerate() {
            let w = self.ui.btn_w(n, false, 12.5);
            if x + w > f.x + f.w && x > f.x {
                x = f.x;
                f.y += 36.0;
            }
            if self.ui.button(sub(key, i), rect(x, f.y, w, 30.0), n, None, if *on { Kind::On } else { Kind::Plain }, 12.5) {
                out = Some(i);
            }
            x += w + 6.0;
        }
        f.full(if l.is_empty() { 0.0 } else { 40.0 });
        out
    }

    // ---------------------------------------------------------------- fereastra
    pub fn draw_drawer(&mut self) {
        let mut d = match self.drawer.take() {
            Some(d) => d,
            None => return,
        };
        let k = self.ui.appear(id("drawer"), 260.0);
        let all = rect(0.0, 0.0, self.ui.w, self.ui.h);
        self.ui.over_begin(all);
        let p = self.ui.p;
        self.ui.fill(&all, 0.0, alpha(0xff040812, 0.72 * k));
        let (w, h) = (980.0f32.min(all.w * 0.95), 730.0f32.min(all.h * 0.92));
        let r = rect((all.w - w) / 2.0, (all.h - h) / 2.0 + (1.0 - k) * 18.0, w, h);
        self.ui.drop_shadow(&r, 20.0, 50.0, 0xaa000000);
        self.ui.fill(&r, 20.0, p.pn);
        let head = rect(r.x, r.y, r.w, 56.0);
        self.ui.clipped(&head, |u| u.grad(&rect(r.x, r.y, r.w, 80.0), 20.0, 90.0, &[p.h1, p.h2]));
        self.ui.line(&r, 20.0, 1.0, p.ln);
        self.ui.fill(&rect(r.x, head.bottom(), r.w, 1.0), 0.0, p.ln);
        let mut close = self.ui.pressed && self.ui.hover(&all) && !r.has(self.ui.mouse.0, self.ui.mouse.1);
        self.ui.icon(Icon::Settings, r.x + 28.0, r.y + 28.0, 18.0, p.h3t);
        self.ui.text_at(r.x + 44.0, r.y + 34.0, "Setări", &Fonts::inter(700), 16.0, p.h3t, 0.0);
        let badge = if d.find.trim().is_empty() { TABS[self.tab].0.to_string() } else { "Căutare".into() };
        let bw = self.ui.text_w(&badge, &Fonts::inter(600), 11.0) + 16.0;
        self.ui.fill(&rect(r.x + 108.0, r.y + 18.0, bw, 20.0), 10.0, alpha(0xffffffff, 0.08));
        self.ui.text(&rect(r.x + 108.0, r.y + 18.0, bw, 20.0), &badge, &Fonts::inter(600), 11.0, p.gd, Al::C);
        let sw = 250.0f32.min(r.w - 420.0).max(120.0);
        let q = rect(r.right() - 142.0 - sw, r.y + 11.0, sw, 34.0);
        if self.ui.input_in(id("sfind"), q, &mut d.find, "Caută în setări…", 13.5, 17.0, 14.0) {
            self.ui.scroll_top(id("panes"));
        }
        self.ui.icon(Icon::Search, q.x + 20.0, q.y + 17.0, 14.0, p.mu);
        for (i, (ic, tip)) in [(Icon::Undo, "Anulează ultima schimbare (Ctrl+Z)"), (Icon::Redo, "Refă (Ctrl+Shift+Z)"), (Icon::Close, "Închide (Esc)")].into_iter().enumerate() {
            let q = rect(r.right() - 126.0 + i as f32 * 38.0, r.y + 12.0, 32.0, 32.0);
            if self.ui.button(sub(id("dh"), i), q, "", Some(ic), Kind::Ghost, 14.0) {
                match i { 0 => self.undo(false), 1 => self.undo(true), _ => close = true }
            }
            self.ui.tip(sub(id("dh"), i), &q, tip);
        }
        // filele
        let side = rect(r.x, head.bottom() + 1.0, 196.0, r.h - 58.0);
        self.ui.fill(&rect(side.right(), side.y, 1.0, side.h), 0.0, p.ln);
        let v = rect(side.x + 10.0, side.y + 10.0, side.w - 16.0, side.h - 20.0);
        let th = 39.0;
        let y = self.ui.scroll_begin(id("tabs"), v, TABS.len() as f32 * th);
        let at = self.ui.ease(id("tabind"), self.tab as f32, 260.0);
        if d.find.trim().is_empty() {
            self.ui.fill(&rect(v.x, y + at * th, v.w - 4.0, 36.0), 11.0, p.ac);
        }
        for (i, (n, ic)) in TABS.iter().enumerate() {
            let q = rect(v.x, y + i as f32 * th, v.w - 4.0, 36.0);
            let (h, _, c) = self.ui.press(sub(id("tab"), i), &q);
            let on = i == self.tab && d.find.trim().is_empty();
            if h && !on {
                self.ui.fill(&q, 11.0, alpha(p.tx, 0.06));
            }
            let col = if on { 0xffffffff } else if h { p.tx } else { p.mu };
            self.ui.icon(*ic, q.x + 21.0, q.y + 18.0, 16.0, col);
            self.ui.text(&rect(q.x + 40.0, q.y, q.w - 60.0, q.h), n, &Fonts::inter(if on { 600 } else { 500 }), 13.5, col, Al::L);
            if i < 10 {
                self.ui.text(&rect(q.right() - 22.0, q.y, 14.0, q.h), &((i + 1) % 10).to_string(), &Fonts::inter(400), 10.0, alpha(col, 0.45), Al::R);
            }
            if c {
                self.tab = i;
                d.find.clear();
            }
        }
        self.ui.scroll_end();
        if d.tab != self.tab {
            d.tab = self.tab;
            self.ui.scroll_top(id("panes"));
            d.edit = None;
            self.capture = None;
            self.kb_note.clear();
        }
        // conținutul
        let v = rect(side.right() + 1.0, side.y, r.right() - side.right() - 2.0, side.h - 8.0);
        let y = self.ui.scroll_begin(id("panes"), v, d.h);
        let a = self.ui.appear(sub(id("pane"), if d.find.trim().is_empty() { self.tab } else { 99 }), 220.0);
        let w = v.w - 48.0;
        let mut f = Flow { x: v.x + 24.0, y: y + 18.0 + (1.0 - a) * 10.0, w, col: 0, cols: if w > 560.0 { 2 } else { 1 }, top: y + 18.0 };
        let q = norm(d.find.trim());
        if q.is_empty() {
            self.pane(TABS[self.tab].0, &mut f, &mut d);
        } else {
            let mut last = "";
            let mut n = 0;
            for (t, x) in all_fields() {
                if norm(x.l).contains(&q) {
                    if t != last {
                        self.sub(&mut f, t);
                        last = t;
                    }
                    let c = f.cell(46.0);
                    self.field(x, c, id("find"));
                    n += 1;
                }
            }
            f.full(0.0);
            for a in prefs::ACTS.iter().filter(|a| norm(a.name).contains(&q)) {
                if n >= 0 && last != "Scurtături" {
                    self.sub(&mut f, "Scurtături");
                    last = "Scurtături";
                }
                self.kb_row(&mut f, a.id, a.name);
                n += 1;
            }
            if n == 0 {
                self.hint(&mut f, "Nimic găsit. Încearcă un alt cuvânt, de exemplu „font”, „ceas” sau „culoare”.");
            }
        }
        f.full(0.0);
        let nh = f.y - y + 24.0;
        if (nh - d.h).abs() > 0.5 {
            d.h = nh;
            self.ui.wake(0);
        }
        self.ui.scroll_end();
        self.ui.over_end();
        if close { self.capture = None; self.focus_search() } else if self.drawer.is_none() && !d.note.starts_with('!') { self.drawer = Some(d) }
    }
    /// O pagină de setări fără fereastră în jur (telefon).
    pub fn pane_page(&mut self, t: &str, v: Rect, d: &mut Drawer) {
        let y = self.ui.scroll_begin(id("mpane"), v, d.h);
        let w = v.w - 24.0;
        let mut f = Flow { x: v.x + 12.0, y: y + 8.0, w, col: 0, cols: if w > 620.0 { 2 } else { 1 }, top: y + 8.0 };
        self.pane(t, &mut f, d);
        f.full(0.0);
        let h = f.y - y + 24.0;
        if (h - d.h).abs() > 0.5 {
            d.h = h;
            self.ui.wake(0);
        }
        self.ui.scroll_end();
    }
    fn pane(&mut self, t: &str, f: &mut Flow, d: &mut Drawer) {
        match t {
            "Biblie" => self.pane_bible(f),
            "Traduceri" => self.pane_trans(f),
            "Afișare" => { self.fields(SHOW, f, id("p")); self.pane_transitions(f) }
            "Fundal" => self.pane_back(f),
            "Text" => { self.fields(TEXT, f, id("p")); if !self.sts.get("liveCss").and_then(|c| c.as_str()).unwrap_or("").trim().is_empty() { self.hint(f, "CSS-ul propriu pentru proiecție se aplică doar în varianta din browser și în OBS.") } }
            "Ceas" => self.fields(CLOCK, f, id("p")),
            "Widgeturi" => self.fields(WIDG, f, id("p")),
            "Scene" => self.pane_scenes(f, d),
            "Teme" => self.pane_themes(f, d),
            "Aspect" => self.pane_look(f),
            "Butoane" => self.pane_buttons(f),
            "Taste" => self.pane_keys(f),
            "Aranjare" => self.pane_layout(f, d),
            _ => self.pane_data(f),
        }
    }
    fn pane_bible(&mut self, f: &mut Flow) {
        let p = self.ui.p;
        let lib = self.lib.clone();
        let none = Vec::new();
        let bibles = lib.get("bibles").and_then(|b| b.as_arr()).unwrap_or(&none);
        let locked = lib.get("locked").map(|l| l.truthy()).unwrap_or(false);
        let act = bibles.iter().find(|b| b.get("active").map(|a| a.truthy()).unwrap_or(false));
        let n = |j: &Json, k: &str| j.get(k).and_then(|v| v.as_i64()).unwrap_or(0) as usize;
        self.sub(f, "Biblia instalată");
        let cur = act.or(lib.get("loaded").filter(|l| locked && l.is_obj()));
        let rows: Vec<(&str, String)> = cur.map(|c| {
            let when = c.str_or("imported", "");
            let mut v = vec![("Fișier original", c.str_or("original", &c.str_or("file", "—"))), ("Cărți", n(c, "books").to_string()), ("Capitole", thousands(n(c, "chapters"))), ("Versete", thousands(n(c, "verses")))];
            if when.len() >= 10 {
                v.push(("Importată", when[..10].split('-').rev().collect::<Vec<_>>().join(".")));
            }
            v
        }).unwrap_or_default();
        let r = f.full(if cur.is_some() { 52.0 + rows.len() as f32 * 23.0 } else { 84.0 });
        self.ui.fill(&r, 14.0, p.card);
        self.ui.line(&r, 14.0, 1.0, p.cardb);
        self.ui.text(&rect(r.x + 16.0, r.y + 12.0, r.w - 32.0, 24.0), &cur.map(|c| c.str_or("name", "")).unwrap_or("Nicio Biblie instalată".into()), &Fonts::inter(700), 17.0, p.tx, Al::L);
        for (i, (a, b)) in rows.iter().enumerate() {
            let y = r.y + 42.0 + i as f32 * 23.0;
            self.ui.text(&rect(r.x + 16.0, y, 120.0, 20.0), a, &Fonts::inter(400), 13.0, p.mu, Al::L);
            self.ui.text(&rect(r.x + 140.0, y, r.w - 156.0, 20.0), b, &Fonts::inter(500), 13.0, p.tx, Al::L);
        }
        if cur.is_none() {
            self.ui.text(&rect(r.x + 16.0, r.y + 42.0, r.w - 32.0, 20.0), "Importă o Biblie în format Zefania XML pentru a putea folosi Scriptora.", &Fonts::inter(400), 13.0, p.mu, Al::L);
        }
        f.full(12.0);
        match self.brow(f, id("bib"), &[("Importă Biblia", Some(Icon::Plus), Kind::Go, !locked), ("Elimină Biblia", Some(Icon::Trash), Kind::Stop, act.is_some() && !locked)]) {
            Some(0) => self.import_bible(),
            Some(1) => {
                let (bid, name, last) = (act.unwrap().str_or("id", ""), act.unwrap().str_or("name", ""), bibles.len() == 1);
                self.dlg("Elimină Biblia", &format!("Biblia «{}» va fi ștearsă de pe acest calculator.{}", name, if last { " Este singura Biblie instalată: aplicația va reveni la ecranul de import." } else { " Va fi activată automat următoarea Biblie instalată." }), vec![btn("Anulează", Kind::Plain), btn("Elimină", Kind::Stop)], move |p, r| {
                    if r != Some(1) {
                        return;
                    }
                    let r = p.eng.post("/api/bible/remove", &jobj! { "id" => bid });
                    if r.get("ok") == Some(&Json::Bool(false)) {
                        let e = r.str_or("error", "Nu s-a putut elimina.");
                        return p.set_bible_msg(&e, 'e');
                    }
                    p.reload_bible();
                    p.sync();
                    if p.welcome.is_some() { p.drawer = None } else { p.set_bible_msg("Biblia a fost eliminată.", 'o') }
                });
            }
            _ => {}
        }
        if locked {
            self.msg(f, "Biblia este fixată prin variabila de mediu SCRIPTORA_BIBLE (mod dezvoltare); gestionarea din aplicație este dezactivată.", 'i');
        }
        if !self.bible_msg.0.is_empty() {
            let (m, k) = self.bible_msg.clone();
            self.msg(f, &m, k);
        }
        if bibles.len() > 1 {
            self.sub(f, "Biblii instalate");
            for (i, b) in bibles.iter().enumerate() {
                let on = b.get("active").map(|a| a.truthy()).unwrap_or(false);
                let tag = format!("{} cărți · {} versete", n(b, "books"), thousands(n(b, "verses")));
                if self.urow(f, sub(id("bl"), i), &b.str_or("name", ""), &tag, &[(if on { "Activă" } else { "Activează" }, None, if on { Kind::On } else { Kind::Plain }, !on && !locked)], on).is_some() {
                    self.activate_bible(&b.str_or("id", ""));
                }
            }
        }
        self.hint(f, &format!("Format acceptat: Zefania XML (.xml), cu toate cele 66 de cărți. Biblia se păstrează în: {}", lib.str_or("dir", "")));
    }
    fn pane_trans(&mut self, f: &mut Flow) {
        self.hint(f, "Alege traducerile care apar pe ecran. Fără nicio alegere se folosește Biblia activă. Prima din listă este cea principală.");
        let lib: Vec<(String, String, bool)> = self.lib.get("bibles").and_then(|b| b.as_arr()).map(|a| a.iter().map(|b| (b.str_or("id", ""), b.str_or("name", ""), b.get("active").map(|a| a.truthy()).unwrap_or(false))).collect()).unwrap_or_default();
        let ids: Vec<String> = self.sts.get("mainBibles").and_then(|m| m.as_arr()).map(|a| a.iter().filter_map(|x| x.as_str()).filter(|x| lib.iter().any(|b| b.0 == *x)).map(|x| x.to_string()).collect()).unwrap_or_default();
        let name = |i: &str| lib.iter().find(|b| b.0 == i).map(|b| b.1.clone()).unwrap_or_default();
        let mut new: Option<Vec<String>> = None;
        if ids.is_empty() {
            let a = lib.iter().find(|b| b.2).map(|b| b.1.clone()).unwrap_or("—".into());
            self.msg(f, &format!("Pe ecran apare Biblia activă: {}", a), 'i');
        }
        for (i, x) in ids.iter().enumerate() {
            if let Some(b) = self.urow(f, sub(id("tr"), i), &format!("{}.  {}", i + 1, name(x)), "", &[("", Some(Icon::Up), Kind::Plain, i > 0), ("", Some(Icon::Down), Kind::Plain, i + 1 < ids.len()), ("Scoate", None, Kind::Stop, true)], false) {
                let mut v = ids.clone();
                match b { 0 => v.swap(i, i - 1), 1 => v.swap(i, i + 1), _ => { v.remove(i); } }
                new = Some(v);
            }
        }
        if ids.len() < 4 {
            let av: Vec<&(String, String, bool)> = lib.iter().filter(|b| !ids.contains(&b.0)).collect();
            if !av.is_empty() {
                self.sub(f, "Adaugă o traducere");
                if let Some(i) = self.chips(f, id("tradd"), &av.iter().map(|b| (format!("+ {}", b.1), false)).collect::<Vec<_>>()) {
                    let mut v = ids.clone();
                    v.push(av[i].0.clone());
                    new = Some(v);
                }
            }
        }
        if lib.len() < 2 {
            self.hint(f, "Ai o singură Biblie instalată. Importă altă traducere din fila Biblie ca să le poți afișa împreună.");
        }
        if ids.len() > 1 {
            self.sub(f, "Așezare");
            let r = f.cell(46.0);
            self.field(&s("mainMulti", "Pe ecran", Sel(&[("stack", "Una sub alta"), ("columns", "Pe coloane")])), r, id("p"));
            f.full(0.0);
        }
        if let Some(v) = new {
            self.set(vec![("mainBibles", Json::Arr(v.into_iter().map(Json::from).collect()))]);
        }
    }
    fn pane_transitions(&mut self, f: &mut Flow) {
        self.sub(f, "Stil tranziție (clic = aplică și arată)");
        let cur = self.sts.str_or("transition", "fade");
        let p = self.ui.p;
        let n = ((f.w + 7.0) / 125.0).floor().max(2.0);
        let w = (f.w - 7.0 * (n - 1.0)) / n;
        for (i, (k, l)) in TRANS.iter().enumerate() {
            let (cx, cy) = (i % n as usize, i / n as usize);
            let r = rect(f.x + cx as f32 * (w + 7.0), f.y + cy as f32 * 43.0, w, 36.0);
            let (h, _, c) = self.ui.press(sub(id("trans"), i), &r);
            let t = self.ui.ease(sub(id("transh"), i), h as u8 as f32, 140.0);
            let on = *k == cur;
            let q = rect(r.x, r.y - 2.0 * t, r.w, r.h);
            self.ui.fill(&q, 10.0, if on { p.ac } else { mix(p.inp, p.el, t) });
            self.ui.line(&q, 10.0, 1.0, if on { p.ac } else { mix(p.ln, p.gd, t) });
            self.ui.text(&q.inset(6.0), l, &Fonts::inter(if on { 600 } else { 400 }), 12.5, if on { 0xffffffff } else { p.tx }, Al::C);
            if c {
                self.set(vec![("transition", Json::from(*k))]);
                self.prev.show_transition(&mut self.ui.fonts);
                self.preview_soon();
                if let Some(s) = &self.show {
                    if self.visible() {
                        s.say(super::show::Say::Transition);
                    }
                }
            }
        }
        f.y += (TRANS.len() as f32 / n).ceil() * 43.0;
    }
    pub fn use_preset(&mut self, i: usize) {
        let (x, pre) = (&PRE[i], if self.pf.t("bgTarget") == "idle" { "i" } else { "" });
        let mut kv: Vec<(String, Json)> = vec![("bgType".into(), Json::from(if x.anim.is_empty() { "gradient" } else { "animated" })), ("angle".into(), Json::Num(160.0))];
        if !x.anim.is_empty() {
            kv.push(("anim".into(), Json::from(x.anim)));
        }
        x.c.iter().enumerate().filter(|c| !c.1.is_empty()).for_each(|(i, c)| kv.push((format!("color{}", i + 1), Json::from(*c))));
        kv.iter_mut().for_each(|k| k.0 = format!("{}{}", pre, k.0));
        if pre == "i" {
            kv.push(("idleBg".into(), Json::Bool(true)));
        }
        self.set_all(kv, true);
    }
    /// Pătrățelul unui fundal gata făcut.
    pub fn tile(&mut self, key: Id, r: Rect, i: usize) -> bool {
        let x = &PRE[i];
        let (h, _, c) = self.ui.press(key, &r);
        let t = self.ui.ease(sub(key, 1), h as u8 as f32, 150.0);
        let q = rect(r.x - t, r.y - t * 2.0, r.w + 2.0 * t, r.h + t);
        self.ui.grad(&q, 10.0, 160.0, &[hex(x.c[0]), hex(x.c[1])]);
        let g = self.ui.p.gd;
        self.ui.line(&q, 10.0, 2.0, mix(self.ui.p.ln, g, t));
        self.ui.text(&rect(q.x + 8.0, q.bottom() - 24.0, q.w - 14.0, 18.0), x.n, &Fonts::inter(600), 11.5, 0xffffffff, Al::L);
        if !x.anim.is_empty() {
            self.ui.icon(Icon::Spark, q.right() - 13.0, q.y + 13.0, 11.0, g);
        }
        c
    }
    fn pane_back(&mut self, f: &mut Flow) {
        let idle = self.pf.t("bgTarget") == "idle";
        let r = f.full(36.0);
        f.full(10.0);
        for (i, l) in ["Când se afișează un verset", "Când nu e afișat nimic"].iter().enumerate() {
            let q = rect(r.x + i as f32 * (r.w / 2.0 + 3.0), r.y, r.w / 2.0 - 3.0, r.h);
            if self.ui.button(sub(id("bgt"), i), q, l, None, if idle == (i == 1) { Kind::On } else { Kind::Plain }, 13.5) {
                self.pref("bgTarget", Json::from(if i == 1 { "idle" } else { "main" }));
            }
        }
        self.hint(f, if idle { "Fundalul de aici apare când nu e afișat niciun verset (după Esc / Ascunde), împreună cu ceasul și widgeturile." } else { "Fundalul de aici apare cât timp un verset e pe ecran. Îl poți schimba oricând, chiar în timpul afișării – se aplică imediat." });
        if idle {
            let r = f.full(46.0);
            f.full(10.0);
            self.field(&s("idleBg", "Folosește un fundal separat când nu e nimic afișat", Check), r, id("p"));
        }
        let n = ((f.w + 10.0) / 122.0).floor().max(2.0);
        let w = (f.w - 10.0 * (n - 1.0)) / n;
        for i in 0..PRE.len() {
            let r = rect(f.x + (i % n as usize) as f32 * (w + 10.0), f.y + (i / n as usize) as f32 * 74.0, w, 64.0);
            if self.tile(sub(id("pre"), i), r, i) {
                self.use_preset(i);
            }
        }
        f.full((PRE.len() as f32 / n).ceil() * 74.0 + 4.0);
        self.fields(if idle { BACKI } else { BACK }, f, id("p"));
    }
    fn pane_scenes(&mut self, f: &mut Flow, d: &mut Drawer) {
        self.hint(f, "Layoutul păstrează aranjarea panoului și pozițiile din proiecție. Scena păstrează în plus tot aspectul: culori, fundal, font, tranziție, traduceri. Primele nouă se aplică și cu Alt+1 … Alt+9.");
        if !d.note.is_empty() {
            let n = d.note.clone();
            self.msg(f, &n, 'o');
        }
        let r = f.full(36.0);
        f.full(10.0);
        let (a, b) = (self.ui.btn_w("Salvează ca layout", false, 13.5), self.ui.btn_w("Salvează ca scenă", false, 13.5));
        self.ui.input(id("layname"), rect(r.x, r.y, r.w - a - b - 16.0, 36.0), &mut d.name, "Nume (opțional)", 13.5);
        for (i, (l, w, x)) in [("Salvează ca layout", a, r.right() - a - b - 8.0), ("Salvează ca scenă", b, r.right() - b)].into_iter().enumerate() {
            if self.ui.button(sub(id("laysave"), i), rect(x, r.y, w, 36.0), l, None, Kind::Go, 13.5) {
                self.flush_ui();
                let r = self.eng.post("/api/layouts", &jobj! { "name" => d.name.clone(), "full" => i == 1 });
                self.lay_result(&r, d, if i == 1 { "Scenă salvată." } else { "Layout salvat." });
                d.name.clear();
            }
        }
        let n = self.lays.len();
        self.sub(f, &format!("Salvate ({})", n));
        if n == 0 {
            self.hint(f, "Nu ai salvat încă nimic.");
        }
        for i in 0..n {
            let (lid, name, full) = (self.lays[i].id.clone(), self.lays[i].name.clone(), self.lays[i].full);
            if let Some((e, t)) = d.edit.as_mut().filter(|e| e.0 == lid) {
                let r = f.full(46.0);
                f.full(6.0);
                self.ui.input(id("layedit"), rect(r.x, r.y + 5.0, r.w - 110.0, 36.0), t, "Nume", 13.5);
                if self.ui.button(id("layok"), rect(r.right() - 100.0, r.y + 5.0, 100.0, 36.0), "Salvează", None, Kind::Go, 13.5) || self.ui.enter == id("layedit") {
                    let r = self.eng.post("/api/layouts/rename", &jobj! { "id" => e.clone(), "name" => t.clone() });
                    d.edit = None;
                    self.lay_result(&r, d, "Nume schimbat.");
                }
                continue;
            }
            let tag = format!("{}{}", if full { "Scenă" } else { "Layout" }, if i < 9 { format!(" · Alt+{}", i + 1) } else { String::new() });
            match self.urow(f, sub(id("lay"), i), &name, &tag, &[("Aplică", None, Kind::Go, true), ("Suprascrie", None, Kind::Plain, true), ("Redenumește", None, Kind::Plain, true), ("Șterge", None, Kind::Stop, true)], lid == self.scene) {
                Some(0) => self.apply_scene(i),
                Some(1) => { self.flush_ui(); let r = self.eng.post("/api/layouts/overwrite", &jobj! { "id" => lid }); self.lay_result(&r, d, &format!("Actualizat: {}", name)) }
                Some(2) => { self.ui.set_focus(id("layedit"), true, name.len()); d.edit = Some((lid, name)) }
                Some(_) => { let r = self.eng.post("/api/layouts/delete", &jobj! { "id" => lid }); self.lay_result(&r, d, "Șters.") }
                None => {}
            }
        }
    }
    fn lay_result(&mut self, r: &Json, d: &mut Drawer, ok: &str) {
        if r.get("ok") == Some(&Json::Bool(false)) {
            let e = r.str_or("error", "Operațiune eșuată.");
            return self.fail(e);
        }
        d.note = ok.into();
        self.take_layouts(r);
        self.ui.wake(0);
    }
    fn pane_themes(&mut self, f: &mut Flow, d: &mut Drawer) {
        let p = self.ui.p;
        self.sub(f, "Teme gata făcute");
        let mut l: Vec<(String, String, Pal)> = Vec::new();
        if let Some(b) = self.pf.raw.get("custom").and_then(|c| c.get("b")).and_then(|b| b.as_arr()).filter(|b| b.len() == 6) {
            let c: Vec<super::gfx::Color> = b.iter().map(|x| hex(x.as_str().unwrap_or(""))).collect();
            l.push(("custom".into(), "Personalizată".into(), theme::derive(c.try_into().unwrap())));
        }
        l.extend(theme::THEMES.iter().map(|t| (t.id.to_string(), t.name.to_string(), t.pal())));
        let n = ((f.w + 10.0) / 145.0).floor().max(2.0);
        let w = (f.w - 10.0 * (n - 1.0)) / n;
        let cur = self.pf.t("theme").to_string();
        for (i, (t, name, q)) in l.iter().enumerate() {
            let r = rect(f.x + (i % n as usize) as f32 * (w + 10.0), f.y + (i / n as usize) as f32 * 76.0, w, 66.0);
            let (h, _, c) = self.ui.press(sub(id("thm"), i), &r);
            let e = self.ui.ease(sub(id("thmh"), i), h as u8 as f32, 150.0);
            let r = rect(r.x, r.y - 2.0 * e, r.w, r.h);
            let on = *t == cur;
            if on {
                self.ui.fill(&rect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), 14.0, p.gd);
            }
            // o miniatură a panoului: fundal, antet, un card și butonul de accent
            self.ui.fill(&r, 11.0, q.bg);
            let c1 = rect(r.x + 8.0, r.y + 8.0, r.w * 0.55, 28.0);
            self.ui.fill(&c1, 5.0, q.pn);
            self.ui.grad(&rect(c1.x, c1.y, c1.w, 9.0), 4.0, 90.0, &[q.h1, q.h2]);
            self.ui.fill(&rect(c1.x + 5.0, c1.y + 14.0, c1.w * 0.7, 3.0), 1.5, q.tx);
            self.ui.fill(&rect(c1.x + 5.0, c1.y + 20.0, c1.w * 0.45, 3.0), 1.5, q.mu);
            self.ui.fill(&rect(c1.right() + 7.0, r.y + 8.0, r.right() - c1.right() - 15.0, 12.0), 4.0, q.ac);
            self.ui.fill(&rect(c1.right() + 7.0, r.y + 24.0, r.right() - c1.right() - 15.0, 12.0), 4.0, q.gd);
            self.ui.line(&r, 11.0, 1.0, mix(p.ln, p.gd, e));
            self.ui.text(&rect(r.x + 9.0, r.bottom() - 25.0, r.w - 16.0, 20.0), name, &Fonts::inter(600), 12.0, q.tx, Al::L);
            if c {
                self.pf.raw.set("accent", Json::from(""));
                self.pref("theme", Json::from(t.as_str()));
            }
        }
        f.full((l.len() as f32 / n).ceil() * 76.0);
        self.sub(f, "Personalizează – alege-ți culorile");
        let base = self.pf.base();
        for (i, n) in ["Fundal pagină", "Panouri", "Accent", "Evidențiere (versetul pe ecran)", "Text", "Antet panouri"].iter().enumerate() {
            let r = f.cell(46.0);
            self.swatch(sub(id("cus"), i), r, n, base[i], move |p, c| {
                let mut b = p.pf.base();
                b[i] = c;
                p.pf.raw.set("custom", jobj! { "b" => Json::Arr(b.iter().map(|c| Json::from(to_hex(*c))).collect()) });
                p.pf.raw.set("accent", Json::from(""));
                p.pref("theme", Json::from("custom"));
            });
        }
        self.sub(f, "Partajare");
        let r = f.full(64.0);
        f.full(8.0);
        self.ui.area(id("tshare"), r, &mut d.share, "Exportă aici tema ta sau lipește una primită…", 12.5);
        match self.brow(f, id("tsh"), &[("Exportă tema curentă", None, Kind::Plain, true), ("Importă din text", None, Kind::Plain, true)]) {
            Some(0) => {
                d.share = jobj! { "nume" => theme::find(&cur).name, "culori" => Json::Arr(base.iter().map(|c| Json::from(to_hex(*c))).collect()) }.dump();
                self.ui.copy = Some(d.share.clone());
                self.say("Tema a fost copiată");
            }
            Some(_) => {
                let c: Vec<Json> = parse(&d.share).ok().and_then(|j| j.get("culori").or(j.get("b")).and_then(|c| c.as_arr()).cloned()).unwrap_or_default();
                let ok = c.len() == 6 && c.iter().all(|x| x.as_str().map(|s| s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or(false));
                if ok {
                    self.pf.raw.set("custom", jobj! { "b" => Json::Arr(c) });
                    self.pf.raw.set("accent", Json::from(""));
                    self.pref("theme", Json::from("custom"));
                } else {
                    self.fail("Format invalid. Exemplu: {\"culori\":[\"#0a1120\",\"#101a2f\",\"#3d8bff\",\"#f5c542\",\"#e6ebf5\",\"#1b3a76\"]}");
                }
            }
            None => {}
        }
    }
    fn swatch(&mut self, key: Id, r: Rect, l: &str, c: super::gfx::Color, set: impl Fn(&mut Panel, super::gfx::Color) + 'static) {
        let p = self.ui.p;
        let (h, _, cl) = self.ui.press(key, &r);
        let t = self.ui.ease(sub(key, 1), h as u8 as f32, 160.0);
        self.ui.fill(&r, 12.0, mix(p.card, p.cardh, t));
        self.ui.line(&r, 12.0, 1.0, mix(p.cardb, p.ac, t));
        self.ui.text(&rect(r.x + 13.0, r.y, r.w - 80.0, r.h), l, &Fonts::inter(400), 13.5, p.tx, Al::L);
        let q = rect(r.right() - 57.0, r.y + 9.0, 44.0, 28.0);
        self.ui.fill(&q, 8.0, c);
        self.ui.line(&q, 8.0, 1.0, p.elb);
        if cl {
            self.pick_color(q, c, set);
        }
    }
    fn pane_look(&mut self, f: &mut Flow) {
        for (t, l) in LOOK {
            self.sub(f, t);
            self.fields(l, f, id("p"));
        }
        self.sub(f, "Accent");
        let r = f.cell(46.0);
        let c = self.ui.p.ac;
        self.swatch(id("acc"), r, "Culoare accent (suprascrie tema)", c, |p, c| p.pref("accent", Json::from(to_hex(c))));
        let r = f.cell(46.0);
        let own = !self.pf.t("accent").is_empty();
        if self.ui.button_en(id("accr"), rect(r.x, r.y + 5.0, 190.0, 36.0), "Revino la accentul temei", None, Kind::Plain, 13.0, own) {
            self.pref("accent", Json::from(""));
        }
        f.full(0.0);
    }
    /// Numele unui buton din Control: acțiune sau macro.
    pub fn btn_name(&self, b: &str) -> Option<String> {
        match b.strip_prefix("m:") {
            Some(m) => self.pf.macros.iter().find(|x| x.id == m).map(|m| m.name.clone()),
            None => prefs::act(b).filter(|a| !a.label.is_empty()).map(|a| a.name.to_string()),
        }
    }
    fn pane_buttons(&mut self, f: &mut Flow) {
        self.hint(f, "Alege ce butoane apar în panoul Control și în ce ordine. Mărimea lor rămâne aceeași oricât de mare este panoul.");
        let r = f.full(46.0);
        f.full(12.0);
        self.field(&BTNS, r, id("p"));
        let ids: Vec<String> = self.pf.btns.iter().filter(|b| self.btn_name(b).is_some()).cloned().collect();
        let mut new = None;
        for (i, b) in ids.iter().enumerate() {
            let n = self.btn_name(b).unwrap_or_default();
            if let Some(x) = self.urow(f, sub(id("cb"), i), &n, "", &[("", Some(Icon::Up), Kind::Plain, i > 0), ("", Some(Icon::Down), Kind::Plain, i + 1 < ids.len()), ("Scoate", None, Kind::Stop, true)], false) {
                let mut v = ids.clone();
                match x { 0 => v.swap(i, i - 1), 1 => v.swap(i, i + 1), _ => { v.remove(i); } }
                new = Some(v);
            }
        }
        let rest: Vec<String> = prefs::ACTS.iter().filter(|a| !a.label.is_empty()).map(|a| a.id.to_string()).chain(self.pf.macros.iter().map(|m| format!("m:{}", m.id))).filter(|b| !ids.contains(b)).collect();
        if !rest.is_empty() {
            self.sub(f, "Adaugă");
            let l: Vec<(String, bool)> = rest.iter().map(|b| (format!("+ {}", self.btn_name(b).unwrap_or_default()), false)).collect();
            if let Some(i) = self.chips(f, id("cba"), &l) {
                let mut v = ids.clone();
                v.push(rest[i].clone());
                new = Some(v);
            }
        }
        if let Some(v) = new {
            self.pf.btns = v;
            self.save_ui();
        }
        self.pane_macros(f);
    }
    fn pane_macros(&mut self, f: &mut Flow) {
        self.sub(f, "Macro-uri");
        self.hint(f, "Un macro face mai mulți pași la o apăsare. Scrie câte un pas pe rând: „scena Slujbă”, „vers ps 23 1”, „text Titlul cântării”, „pauza 5” sau o acțiune: show, hide, next, prev, freeze, read, mem, autoplay, progNext, clock, black, live.");
        let p = self.ui.p;
        let mut ch = false;
        for i in 0..self.pf.macros.len() {
            let r = f.full(142.0);
            f.full(8.0);
            self.ui.fill(&r, 12.0, p.card);
            self.ui.line(&r, 12.0, 1.0, p.cardb);
            let mut m = self.pf.macros[i].clone();
            let k = sub(id("mac"), i);
            ch |= self.ui.input(sub(k, 1), rect(r.x + 12.0, r.y + 10.0, r.w - 330.0, 32.0), &mut m.name, "Numele", 13.5);
            let cap = format!("m:{}", m.id);
            let on = self.capture.as_deref() == Some(&cap);
            if self.ui.button(sub(k, 2), rect(r.right() - 308.0, r.y + 10.0, 130.0, 32.0), &if on { "Apasă tastele…".into() } else { pretty(&m.key) }, None, if on { Kind::On } else { Kind::Ghost }, 12.5) {
                self.capture = Some(cap.clone());
                self.ui.focus = 0;
            }
            let run = self.ui.button(sub(k, 3), rect(r.right() - 170.0, r.y + 10.0, 76.0, 32.0), "Rulează", None, Kind::Go, 12.5);
            let del = self.ui.button(sub(k, 4), rect(r.right() - 86.0, r.y + 10.0, 74.0, 32.0), "Șterge", None, Kind::Stop, 12.5);
            let mut t = m.steps.join("\n");
            if self.ui.area(sub(k, 5), rect(r.x + 12.0, r.y + 50.0, r.w - 24.0, 80.0), &mut t, "scena Slujbă\ntext Bun venit", 13.0) {
                m.steps = t.split('\n').map(|s| s.to_string()).take(40).collect();
                ch = true;
            }
            self.pf.macros[i] = m;
            if run {
                self.run_macro(i);
            }
            if del {
                self.pf.macros.remove(i);
                self.pf.btns.retain(|b| *b != cap);
                ch = true;
                break;
            }
        }
        if self.brow(f, id("macadd"), &[("Macro nou", Some(Icon::Plus), Kind::Plain, true)]).is_some() {
            let i = crate::util::rand_hex(3);
            self.pf.macros.push(Macro { id: i.clone(), name: format!("Macro {}", self.pf.macros.len() + 1), key: String::new(), steps: vec![] });
            self.pf.btns.push(format!("m:{}", i));
            ch = true;
        }
        if ch {
            self.save_ui();
        }
    }
    fn kb_row(&mut self, f: &mut Flow, a: &'static str, name: &str) {
        let on = self.capture.as_deref() == Some(a);
        let k = pretty(self.pf.kb(a));
        let def = prefs::act(a).map(|x| x.key == self.pf.kb(a)).unwrap_or(true);
        match self.urow(f, id(a), name, "", &[(if on { "Apasă tastele…" } else { &k }, None, if on { Kind::On } else { Kind::Ghost }, true), ("", Some(Icon::Undo), Kind::Plain, !def)], on) {
            Some(0) => { self.capture = Some(a.into()); self.ui.focus = 0 }
            Some(_) => { let d = prefs::act(a).map(|x| x.key).unwrap_or(""); self.pf.set_kb(a, d); self.kb_note.clear(); self.save_ui() }
            None => {}
        }
    }
    fn pane_keys(&mut self, f: &mut Flow) {
        self.sub(f, "Comportament");
        self.fields(BEHAVE, f, id("p"));
        self.sub(f, "Scurtături de taste");
        let n = if self.kb_note.is_empty() { "Clic pe o scurtătură, apoi apasă combinația dorită. Esc anulează; săgeata readuce valoarea implicită.".to_string() } else { self.kb_note.clone() };
        if self.kb_note.is_empty() { self.hint(f, &n) } else { self.msg(f, &n, 'i') }
        for a in prefs::ACTS {
            self.kb_row(f, a.id, a.name);
        }
    }
    fn pane_layout(&mut self, f: &mut Flow, d: &mut Drawer) {
        if self.brow(f, id("arrgo"), &[("Aranjează direct cu mouse-ul", Some(Icon::Move), Kind::Go, true)]).is_some() {
            self.arr = true;
            d.note = "!".into(); // închide setările
            return;
        }
        self.hint(f, "Mută, redimensionează sau ascunde fiecare panou. Înălțime 0 = automat. „½” = stă pe jumătate de lățime lângă panoul următor. O coloană fără panouri dispare.");
        let mut ch = false;
        self.sub(f, "Lățimea coloanelor");
        let flex = if self.pf.column(1).is_empty() { (0..4).find(|c| !self.pf.column(*c).is_empty()).unwrap_or(1) } else { 1 };
        let p = self.ui.p;
        for i in 0..4 {
            let r = f.cell(46.0);
            self.ui.fill(&r, 12.0, p.card);
            self.ui.line(&r, 12.0, 1.0, p.cardb);
            self.ui.text(&rect(r.x + 13.0, r.y, 130.0, r.h), &format!("Coloana {}", i + 1), &Fonts::inter(400), 13.5, p.tx, Al::L);
            let v = self.pf.cols[i];
            if i == flex {
                self.ui.text(&rect(r.x, r.y, r.w - 13.0, r.h), "cât rămâne", &Fonts::inter(400), 12.5, p.mu, Al::R);
            } else {
                self.ui.text(&rect(r.x, r.y, r.w - 13.0, r.h), &format!("{} px", v), &Fonts::inter(600), 12.0, p.gd, Al::R);
                if let Some(n) = self.ui.slider(sub(id("colw"), i), rect(r.right() - 200.0, r.y + 10.0, 130.0, 26.0), if v < 1.0 { 300.0 } else { v }, 150.0, 900.0, 10.0) {
                    self.pf.cols[i] = n;
                    ch = true;
                }
            }
        }
        self.sub(f, "Panouri");
        for (i, (pid, name)) in PANELS.iter().enumerate() {
            let r = f.full(44.0);
            f.full(6.0);
            if !self.ui.visible(&r) {
                continue;
            }
            let k = sub(id("lrow"), i);
            let mut x = self.pf.pan(pid).clone();
            self.ui.fill(&r, 10.0, p.card);
            self.ui.line(&r, 10.0, 1.0, p.cardb);
            let q = rect(r.x + 8.0, r.y + 10.0, 42.0, 24.0);
            let (h, _, c) = self.ui.press(sub(k, 1), &q);
            self.ui.switch(sub(k, 2), q.x, q.y, x.vis, h);
            if c {
                x.vis = !x.vis;
                ch = true;
            }
            self.ui.text(&rect(r.x + 60.0, r.y, r.w - 440.0, r.h), name, &Fonts::inter(600), 13.0, if x.vis { p.tx } else { p.mu }, Al::L);
            let mut rx = r.right() - 8.0;
            let vw = 44.0;
            self.ui.text(&rect(rx - vw, r.y, vw, r.h), &if x.h > 0.0 { format!("{}", x.h) } else { "auto".into() }, &Fonts::inter(500), 12.0, p.gd, Al::R);
            rx -= vw + 6.0;
            if let Some(n) = self.ui.slider(sub(k, 3), rect(rx - 96.0, r.y + 9.0, 96.0, 26.0), x.h, 0.0, 900.0, 10.0) {
                x.h = n;
                ch = true;
            }
            rx -= 102.0;
            if self.ui.button(sub(k, 4), rect(rx - 32.0, r.y + 8.0, 32.0, 28.0), "½", None, if x.half { Kind::On } else { Kind::Plain }, 12.5) {
                x.half = !x.half;
                ch = true;
            }
            self.ui.tip(sub(k, 4), &rect(rx - 32.0, r.y + 8.0, 32.0, 28.0), "Jumătate de lățime");
            rx -= 38.0;
            for (j, ic) in [Icon::Down, Icon::Up].into_iter().enumerate() {
                if self.ui.button(sub(k, 5 + j), rect(rx - 28.0, r.y + 8.0, 28.0, 28.0), "", Some(ic), Kind::Plain, 12.0) {
                    x.o += if j == 0 { 15.0 } else { -15.0 };
                    ch = true;
                }
                rx -= 32.0;
            }
            let cols: Vec<String> = (1..5).map(|c| format!("Col. {}", c)).collect();
            if let Some(c) = self.ui.select(sub(k, 7), rect(rx - 84.0, r.y + 8.0, 84.0, 28.0), &cols, x.col) {
                (x.col, x.o) = (c, 999.0);
                ch = true;
            }
            if ch {
                *self.pf.pan(pid) = x;
            }
        }
        if self.brow(f, id("layreset"), &[("Resetează aranjamentul", Some(Icon::Undo), Kind::Plain, true)]).is_some() {
            self.reset_layout();
        } else if ch {
            self.pf.renumber();
            self.save_ui();
        }
    }
    pub fn reset_layout(&mut self) {
        self.pf.cols = prefs::DEF_COLS;
        self.pf.pans = prefs::def_pans();
        self.save_ui();
    }
    fn pane_data(&mut self, f: &mut Flow) {
        self.sub(f, "Profil");
        self.hint(f, "Un singur fișier cu setări, layouturi, cântări și programe, bun și ca rezervă. Bibliile și fișierele media nu sunt incluse.");
        match self.brow(f, id("prof"), &[("Exportă profilul", Some(Icon::Data), Kind::Go, true), ("Importă un profil", None, Kind::Plain, true), ("Setări din fabrică", None, Kind::Stop, true)]) {
            Some(0) => { self.flush_ui(); let j = self.eng.get("/api/profile", &[]).dump(); self.save_as("scriptora-profil.json", j) }
            Some(1) => self.pick("Alege profilul", &["json"], false, false, |p, v| p.ask_profile(&v[0])),
            Some(_) => self.dlg("Setări din fabrică", "Aspectul panoului și al proiecției revin la valorile inițiale. Bibliile, cântările, programele și layouturile rămân.", vec![btn("Anulează", Kind::Plain), btn("Resetează", Kind::Stop)], |p, r| if r == Some(1) { p.put_profile(&jobj! { "app" => "Scriptora", "settings" => Json::obj() }, "Setările au revenit la valorile inițiale") }),
            None => {}
        }
        let n = self.media.len();
        self.sub(f, &format!("Fișiere media ({})", n));
        if n == 0 {
            self.hint(f, "Imaginile, videoclipurile și fonturile încărcate apar aici.");
        }
        for (i, m) in self.media.clone().into_iter().enumerate() {
            let used = ["media", "imedia", "logoFile", "fontFile"].iter().any(|k| self.sts.str_or(k, "") == m);
            if self.urow(f, sub(id("med"), i), &m, if used { "folosit" } else { "" }, &[("Șterge", None, Kind::Stop, true)], false).is_some() {
                self.dlg("Șterge fișierul", &format!("Ștergi „{}”?{}", m, if used { " Este folosit acum în proiecție." } else { "" }), vec![btn("Anulează", Kind::Plain), btn("Șterge", Kind::Stop)], move |p, r| if r == Some(1) {
                    p.eng.post("/api/media/remove", &jobj! { "name" => m });
                    p.refresh_media();
                });
            }
        }
        if self.mob.is_none() {
            self.pane_web(f);
        }
        self.sub(f, "Despre");
        let dir = self.info.str_or("dataDir", "");
        self.hint(f, &format!("Scriptora {} · interfață nativă în Rust · date în {}", crate::VERSION, dir));
    }
    /// Ce ține de calculator: OBS și panoul din browser.
    fn pane_web(&mut self, f: &mut Flow) {
        self.sub(f, "Streaming (OBS)");
        self.hint(f, "Adaugă în OBS o sursă „Browser” cu adresa de mai jos: apare doar versetul, pe fundal transparent, separat de ecranul sălii. Poziția și fundalul benzii se aleg în fila Afișare.");
        let a = format!("{}/live?obs=1", self.web);
        if self.urow(f, id("obs"), &a, "", &[("Copiază", None, Kind::Plain, true)], false).is_some() {
            self.ui.copy = Some(a);
            self.say("Adresa a fost copiată");
        }
        self.sub(f, "Pluginuri");
        self.hint(f, "Pluginurile și telefonul merg deocamdată doar în panoul din browser, cu aceleași date.");
        if self.brow(f, id("webp"), &[("Deschide panoul în browser", Some(Icon::Globe), Kind::Plain, true)]).is_some() {
            let app = self.eng.0.clone();
            if let Err(e) = crate::window::open(&app, "/", false, None, false) {
                self.fail(format!("{} Adresa: {}", e.msg, self.web));
            }
        }
    }
    /// Un profil ales sau deschis cu Scriptora: întâi se întreabă, fiindcă înlocuiește ce e acum.
    pub fn ask_profile(&mut self, f: &std::path::Path) {
        match std::fs::read_to_string(f).ok().and_then(|t| parse(&t).ok()).filter(|j| j.str_or("app", "") == "Scriptora") {
            Some(j) => self.dlg("Importă profilul", "Setările, layouturile, cântările și programele de acum vor fi înlocuite. Bibliile rămân neatinse.", vec![btn("Anulează", Kind::Plain), btn("Importă", Kind::Go)], move |p, r| if r == Some(1) { p.put_profile(&j, "Profil importat") }),
            None => self.fail("Fișierul nu este un profil valid"),
        }
    }
    fn put_profile(&mut self, j: &Json, msg: &str) {
        let r = self.eng.post("/api/profile", j);
        if r.get("ok") != Some(&Json::Bool(true)) {
            let e = r.str_or("error", "Import eșuat");
            return self.fail(e);
        }
        self.sync();
        self.reload_prefs();
        self.reload_stores();
        self.say(msg);
    }
}
pub fn is_font(f: &str) -> bool {
    let f = f.to_lowercase();
    [".ttf", ".otf", ".woff", ".woff2"].iter().any(|e| f.ends_with(e))
}
fn trim(n: f32) -> String {
    let s = format!("{:.3}", n);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schema_matches_defaults() {
        let d = crate::defaults::defaults();
        for f in [SHOW, BACK, BACKI, TEXT, CLOCK, WIDG].concat() {
            let v = d.get(f.k).unwrap_or_else(|| panic!("{} nu există", f.k));
            let ok = match (f.c, v) { (Check, Json::Bool(_)) | (Range(..) | Num(_), Json::Num(_)) | (Color | Text | Time | Media(_) | Upload(_) | Font(_), Json::Str(_)) => true, (Sel(o), Json::Str(s)) => o.iter().any(|x| x.0 == s), _ => false };
            assert!(ok, "{} are alt tip", f.k);
        }
        let p = prefs::Prefs::new(None);
        LOOK.iter().flat_map(|g| g.1).chain(BEHAVE).for_each(|f| assert!(p.raw.get(f.k).is_some(), "{}", f.k));
        assert_eq!((trim(0.05), trim(12.0), trim(4.5), unit("ioverlay"), unit("fade")), ("0.05".into(), "12".into(), "4.5".into(), "", " ms"));
    }
}
