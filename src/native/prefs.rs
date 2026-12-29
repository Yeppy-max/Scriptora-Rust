//! Preferințele panoului (setarea `ui`): aceeași formă ca în panoul web, deci se potrivesc între variante.
use super::gfx::{hex, Color};
use super::icons::Icon;
use super::theme;
use super::ui::{Kind, Pal};
use crate::json::{parse, Json};

pub const PANELS: [(&str, &str); 11] = [("ref", "Referință"), ("ctl", "Control"), ("brw", "Versete (Browser)"), ("rel", "Versete înrudite"), ("mon", "Monitor"), ("thm", "Teme și fundaluri"), ("srch", "Căutare"), ("hist", "Istoric"), ("prog", "Program"), ("txt", "Cântări și anunțuri"), ("auto", "AutoPlay")];
pub const GROW: [&str; 5] = ["ref", "brw", "thm", "prog", "txt"];
pub struct Act {
    pub id: &'static str,
    pub name: &'static str,
    pub key: &'static str,
    pub label: &'static str, // gol: fără buton în Control
    pub icon: Icon,
    pub kind: Kind,
}
const fn a(id: &'static str, name: &'static str, key: &'static str, label: &'static str, icon: Icon, kind: Kind) -> Act {
    Act { id, name, key, label, icon, kind }
}
use Kind::*;
pub static ACTS: &[Act] = &[
    a("focusSearch", "Focalizează bara de căutare", "Ctrl+K", "", Icon::Search, Plain),
    a("search", "Caută referința (în bara de căutare)", "Enter", "", Icon::Search, Plain),
    a("show", "Afișează (proiectează) selecția", "Ctrl+Enter", "Proiectează", Icon::Play, Go),
    a("hide", "Anulează prezentarea (ascunde)", "Escape", "Ascunde", Icon::Stop, Stop),
    a("prev", "Verset anterior", "ArrowUp", "Anterior", Icon::Up, Plain),
    a("next", "Verset următor", "ArrowDown", "Următor", Icon::Down, Plain),
    a("prevChap", "Capitol anterior", "PageUp", "Capitol", Icon::Left, Plain),
    a("nextChap", "Capitol următor", "PageDown", "Capitol", Icon::Right, Plain),
    a("extUp", "Selectează și versetul de deasupra", "Shift+ArrowUp", "", Icon::Up, Plain),
    a("extDown", "Selectează și versetul următor", "Shift+ArrowDown", "", Icon::Down, Plain),
    a("freeze", "Freeze", "F6", "Freeze", Icon::Snow, Plain),
    a("resync", "Resincronizare proiecție", "F5", "Resync", Icon::Refresh, Plain),
    a("settings", "Deschide / închide setările", "F10", "", Icon::Settings, Plain),
    a("read", "Citire împreună", "F7", "Citire", Icon::Book, Plain),
    a("mem", "Mod memorare (ascunde cuvinte)", "F8", "Memorare", Icon::Brain, Plain),
    a("progPrev", "Programul: elementul anterior", "Ctrl+ArrowUp", "Program", Icon::Prev, Plain),
    a("progNext", "Programul: elementul următor", "Ctrl+ArrowDown", "Program", Icon::Next, Plain),
    a("autoplay", "AutoPlay: pornește / oprește", "F9", "Play", Icon::Timer, Plain),
    a("addProg", "Adaugă selecția în program", "Ctrl+D", "Program", Icon::Plus, Plain),
    a("clock", "Ecran: ceas", "", "Ceas", Icon::Clock, Plain),
    a("black", "Ecran: negru", "Ctrl+B", "Negru", Icon::Moon, Plain),
    a("live", "Pornește / oprește fereastra de proiecție", "", "Proiecție", Icon::Screen, Plain),
    a("editor", "Editor vizual", "Ctrl+E", "Editor", Icon::Move, Plain),
    a("palette", "Paleta de comenzi", "Ctrl+P", "", Icon::Command, Plain),
    a("undo", "Anulează schimbarea de setări", "Ctrl+Z", "", Icon::Undo, Plain),
    a("redo", "Refă schimbarea de setări", "Ctrl+Shift+Z", "", Icon::Redo, Plain),
];
pub fn act(id: &str) -> Option<&'static Act> {
    ACTS.iter().find(|a| a.id == id)
}
/// Tasta, scrisă ca pentru oameni.
pub fn pretty(c: &str) -> String {
    if c.is_empty() {
        return "—".into();
    }
    c.replace("ArrowUp", "↑").replace("ArrowDown", "↓").replace("ArrowLeft", "←").replace("ArrowRight", "→").replace("Escape", "Esc")
}
#[derive(Clone, Debug, PartialEq)]
pub struct Pan {
    pub id: String,
    pub col: usize,
    pub o: f32,
    pub h: f32,
    pub vis: bool,
    pub half: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Macro {
    pub id: String,
    pub name: String,
    pub key: String,
    pub steps: Vec<String>,
}
#[derive(Clone)]
pub struct Prefs {
    pub raw: Json,
    pub cols: [f32; 4],
    pub pans: Vec<Pan>,
    pub macros: Vec<Macro>,
    pub btns: Vec<String>,
}
fn def() -> Json {
    let mut j = parse(
        r##"{"theme":"noapte","custom":null,"bgTarget":"main","accent":"","radius":14,"gap":10,"fs":14,"ff":"","dens":"1","headStyle":"gradient","shadow":true,"anim":"full","splash":true,"autoProject":false,"autoLive":true,"navMode":"ifVisible","clickProject":true,"autoFocus":true,"suggest":true,"pageLen":0,"eco":true,"showNext":true,"showWords":true,"btns":["prev","next","freeze","hide","show","read","mem"],"btnSize":"m","macros":[],"kb":{},"apDur":8,"apLoop":true,"apShuf":false}"##,
    )
    .unwrap();
    let mut kb = Json::obj();
    ACTS.iter().for_each(|a| kb.set(a.id, Json::from(a.key)));
    j.set("kb", kb);
    j
}
const DEF_PANS: [(usize, f32, f32, bool); 11] = [(0, 0.0, 0.0, false), (0, 10.0, 0.0, false), (1, 0.0, 0.0, false), (1, 10.0, 160.0, false), (2, 0.0, 0.0, false), (2, 10.0, 0.0, false), (2, 20.0, 240.0, true), (2, 30.0, 240.0, true), (3, 0.0, 0.0, false), (3, 10.0, 0.0, false), (3, 20.0, 0.0, false)];
pub const DEF_COLS: [f32; 4] = [240.0, 0.0, 470.0, 280.0];
pub fn def_pans() -> Vec<Pan> {
    PANELS.iter().zip(DEF_PANS).map(|(p, (col, o, h, half))| Pan { id: p.0.into(), col, o, h, vis: true, half }).collect()
}
impl Prefs {
    pub fn new(u: Option<&Json>) -> Prefs {
        let mut raw = def();
        let empty = Vec::new();
        for (k, v) in u.and_then(|u| u.as_obj()).unwrap_or(&empty) {
            if k == "kb" {
                let mut kb = raw.get("kb").cloned().unwrap_or(Json::obj());
                v.as_obj().unwrap_or(&empty).iter().for_each(|(k, v)| kb.set(k, v.clone()));
                raw.set("kb", kb);
            } else {
                raw.set(k, v.clone());
            }
        }
        let num = |j: Option<&Json>| match j { Some(Json::Num(n)) => Some(*n as f32), Some(Json::Bool(b)) => Some(*b as u8 as f32), _ => None };
        let l = raw.get("layout");
        let mut cols = DEF_COLS;
        if let Some(c) = l.and_then(|l| l.get("cols")).and_then(|c| c.as_arr()).filter(|c| c.len() == 4) {
            for i in 0..4 {
                cols[i] = num(c.get(i)).unwrap_or(cols[i]);
            }
        }
        let mut pans = def_pans();
        for p in &mut pans {
            if let Some(s) = l.and_then(|l| l.get("p")).and_then(|x| x.get(&p.id)) {
                let g = |k: &str, d: f32| num(s.get(k)).unwrap_or(d);
                (p.col, p.o, p.h, p.vis, p.half) = ((g("col", p.col as f32) as usize).min(3), g("o", p.o), g("h", p.h).clamp(0.0, 2000.0), g("vis", 1.0) != 0.0, g("half", p.half as u8 as f32) != 0.0);
            }
        }
        let strs = |j: Option<&Json>| -> Vec<String> { j.and_then(|a| a.as_arr()).map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default() };
        let macros = raw.get("macros").and_then(|m| m.as_arr()).map(|m| m.iter().map(|m| Macro { id: m.str_or("id", ""), name: m.str_or("name", "Macro"), key: m.str_or("key", ""), steps: strs(m.get("steps")) }).filter(|m| !m.id.is_empty()).collect()).unwrap_or_default();
        let btns = strs(raw.get("btns"));
        Prefs { raw, cols, pans, macros, btns }
    }
    pub fn t(&self, k: &str) -> &str {
        self.raw.get(k).and_then(|v| v.as_str()).unwrap_or("")
    }
    pub fn n(&self, k: &str) -> f32 {
        match self.raw.get(k) { Some(Json::Num(n)) => *n as f32, Some(Json::Str(s)) => s.parse().unwrap_or(0.0), _ => 0.0 }
    }
    pub fn on(&self, k: &str) -> bool {
        self.raw.get(k).map(|v| v.truthy()).unwrap_or(false)
    }
    pub fn kb(&self, a: &str) -> &str {
        self.raw.get("kb").and_then(|k| k.get(a)).and_then(|v| v.as_str()).unwrap_or("")
    }
    pub fn set_kb(&mut self, a: &str, c: &str) {
        let mut kb = self.raw.get("kb").cloned().unwrap_or(Json::obj());
        kb.set(a, Json::from(c));
        self.raw.set("kb", kb);
    }
    /// Scrie înapoi în forma păstrată ce s-a schimbat în structurile tipizate.
    pub fn pack(&mut self) {
        let mut l = self.raw.get("layout").cloned().filter(|l| l.is_obj()).unwrap_or(Json::obj());
        l.set("cols", Json::Arr(self.cols.iter().map(|c| Json::Num(*c as f64)).collect()));
        let mut p = l.get("p").cloned().filter(|p| p.is_obj()).unwrap_or(Json::obj());
        for x in &self.pans {
            p.set(&x.id, jobj! { "col" => x.col, "o" => Json::Num(x.o as f64), "h" => Json::Num(x.h.round() as f64), "vis" => x.vis as usize, "half" => x.half as usize });
        }
        l.set("p", p);
        self.raw.set("layout", l);
        self.raw.set("btns", Json::Arr(self.btns.iter().map(|b| Json::from(b.as_str())).collect()));
        self.raw.set("macros", Json::Arr(self.macros.iter().map(|m| jobj! { "id" => m.id.clone(), "name" => m.name.clone(), "key" => m.key.clone(), "steps" => Json::Arr(m.steps.iter().map(|s| Json::from(s.as_str())).collect()) }).collect()));
    }
    pub fn pan(&mut self, id: &str) -> &mut Pan {
        let i = self.pans.iter().position(|p| p.id == id).unwrap_or(0);
        &mut self.pans[i]
    }
    /// Panourile vizibile ale unei coloane, în ordine.
    pub fn column(&self, c: usize) -> Vec<&Pan> {
        let mut v: Vec<&Pan> = self.pans.iter().filter(|p| p.vis && p.col == c).collect();
        v.sort_by(|a, b| a.o.total_cmp(&b.o));
        v
    }
    pub fn renumber(&mut self) {
        for c in 0..4 {
            let mut ix: Vec<usize> = (0..self.pans.len()).filter(|i| self.pans[*i].col == c).collect();
            ix.sort_by(|a, b| self.pans[*a].o.total_cmp(&self.pans[*b].o));
            ix.into_iter().enumerate().for_each(|(k, i)| self.pans[i].o = k as f32 * 10.0);
        }
    }
    pub fn base(&self) -> [Color; 6] {
        let c: Vec<Color> = self.raw.get("custom").and_then(|c| c.get("b")).and_then(|b| b.as_arr()).map(|b| b.iter().filter_map(|x| x.as_str()).map(hex).collect()).unwrap_or_default();
        match c.try_into() {
            Ok(c) if self.t("theme") == "custom" => c,
            _ => theme::find(self.t("theme")).colors(),
        }
    }
    pub fn pal(&self) -> Pal {
        let mut p = if self.t("theme") == "custom" && self.raw.get("custom").map(|c| c.is_obj()).unwrap_or(false) { theme::derive(self.base()) } else { theme::find(self.t("theme")).pal() };
        if !self.t("accent").is_empty() {
            p.ac = hex(self.t("accent"));
        }
        p
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_and_pack() {
        let u = parse(r##"{"theme":"violet","kb":{"freeze":"F2"},"layout":{"cols":[200,0,400,300],"p":{"hist":{"col":3,"o":5,"h":0,"vis":0,"half":0},"alt":{"col":1}}},"macros":[{"id":"x","name":"M","key":"","steps":["scena A"]}],"strain":7}"##).unwrap();
        let mut p = Prefs::new(Some(&u));
        assert_eq!((p.kb("freeze"), p.kb("show"), p.cols[0], p.t("theme"), p.on("autoLive")), ("F2", "Ctrl+Enter", 200.0, "violet", true));
        assert!(!p.pan("hist").vis && p.column(2).len() == 3 && p.macros[0].steps == ["scena A"]);
        p.pan("hist").vis = true;
        p.pack();
        let q = Prefs::new(Some(&p.raw));
        assert_eq!((q.pans, q.cols, q.macros), (p.pans.clone(), p.cols, p.macros.clone()));
        assert!(q.raw.get("strain").is_some() && q.raw.get("layout").unwrap().get("p").unwrap().get("alt").is_some());
        assert!(theme::THEMES.iter().all(|t| t.pal().tx >> 24 == 255));
    }
}
