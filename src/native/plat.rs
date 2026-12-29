//! Ce are nevoie aplicația de la sistem: ferestre, taste, clipboard, ecrane. x11.rs și win32.rs oferă aceeași interfață.
use std::path::PathBuf;

pub type Wid = u32;
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(droid, allow(dead_code))] // un telefon nu are rotiță și nici butonul de închidere
pub enum Ev {
    /// `name`: numele tastei, ca în scurtături („A”, „ArrowUp”, „Enter”, „F5”); `text`: ce se scrie.
    Key { name: String, text: String, mods: Mods },
    Move(f32, f32),
    Leave,
    Down { x: f32, y: f32, btn: u8, mods: Mods, clicks: u32 },
    Up { x: f32, y: f32, btn: u8 },
    Wheel { x: f32, y: f32, dx: f32, dy: f32, mods: Mods },
    Resize(usize, usize),
    Expose,
    Focus(bool),
    Close,
    Paste(String),
    /// Tastatura telefonului: textul întreg al câmpului și selecția, în octeți.
    #[cfg_attr(not(droid), allow(dead_code))]
    Ime { text: String, cur: usize, sel: usize },
    Drop(Vec<PathBuf>),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cursor {
    Arrow,
    Hand,
    Text,
    ResizeH,
    ResizeV,
    Move,
    None,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub primary: bool,
    pub hz: f32,
}
pub struct WinOpt<'a> {
    pub title: &'a str,
    pub x: Option<(i32, i32)>,
    pub w: usize,
    pub h: usize,
    pub full: bool,
    pub max: bool,
    pub min: (usize, usize),
    pub icon: Option<&'a super::gfx::Image>,
}
/// Tasta, așa cum apare în scurtături: „Ctrl+Shift+Z”.
pub fn combo(name: &str, m: Mods) -> String {
    let mut s = String::new();
    for (on, n) in [(m.ctrl, "Ctrl+"), (m.alt, "Alt+"), (m.meta, "Meta+"), (m.shift, "Shift+")] {
        if on {
            s.push_str(n);
        }
    }
    s + name
}
/// Adresele din text/uri-list, ca fișiere.
#[cfg_attr(windows, allow(dead_code))]
#[cfg_attr(any(droid, windows, target_os = "macos"), allow(dead_code))]
pub fn uris(s: &str) -> Vec<PathBuf> {
    s.lines().filter_map(|l| l.trim().strip_prefix("file://")).map(|l| { let p = l.find('/').map(|i| &l[i..]).unwrap_or(l); PathBuf::from(crate::util::percent_decode(p, false)) }).collect()
}
