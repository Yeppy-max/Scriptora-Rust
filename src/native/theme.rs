//! Temele interfeței: aceleași ca în panoul web, derivate din șase culori.
use super::gfx::*;
use super::ui::Pal;

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub base: [&'static str; 6], // fundal, panouri, accent, evidențiere, text, antet
    full: Option<[&'static str; 21]>,
}
macro_rules! th {
    ($i:literal $n:literal $b:expr) => { Theme { id: $i, name: $n, base: $b, full: None } };
    ($i:literal $n:literal $b:expr, $f:expr) => { Theme { id: $i, name: $n, base: $b, full: Some($f) } };
}
pub static THEMES: &[Theme] = &[
    th!("noapte" "Albastru noapte" ["#0a1120", "#101a2f", "#3d8bff", "#f5c542", "#e6ebf5", "#1b3a76"], ["#0a1120", "#101a2f", "#22314f", "#3d8bff", "#f5c542", "#e6ebf5", "#8190ae", "#0a1120", "#1b2b4b", "#25396a", "#2c4170", "#1b3a76", "#14264a", "#cfe0ff", "#14213b", "#1d2d4d", "#192b4d", "#0d2a52", "#bcd7ff", "#14254a", "#b9c3d9"]),
    th!("amoled" "Negru AMOLED" ["#000000", "#0b0b0b", "#3d8bff", "#f5c542", "#eeeeee", "#1a1a1a"], ["#000000", "#0b0b0b", "#262626", "#3d8bff", "#f5c542", "#eeeeee", "#8a8a8a", "#000000", "#1a1a1a", "#2a2a2a", "#333333", "#1a1a1a", "#0b0b0b", "#dddddd", "#121212", "#222222", "#1b1b1b", "#101010", "#cfd8ff", "#111111", "#b0b0b0"]),
    th!("violet" "Violet" ["#120b22", "#1a1233", "#9b6bff", "#ffcf5c", "#eee9ff", "#4a2f9a"], ["#120b22", "#1a1233", "#3a2a66", "#9b6bff", "#ffcf5c", "#eee9ff", "#9a8fc4", "#0e0820", "#2a1f4d", "#3a2c6a", "#4a3a82", "#4a2f9a", "#2a1a5c", "#e3d8ff", "#231a45", "#33265e", "#2c2155", "#2a1a5c", "#d8c9ff", "#2a1a5c", "#c9bfe8"]),
    th!("padure" "Verde pădure" ["#08140f", "#0f2119", "#2fbf7a", "#f0c850", "#e6f3ec", "#1d6b4a"], ["#08140f", "#0f2119", "#1f4033", "#2fbf7a", "#f0c850", "#e6f3ec", "#7fa393", "#07100b", "#17342a", "#1f4a3b", "#2a5c49", "#1d6b4a", "#11402d", "#d4f5e4", "#12281f", "#1b3a2d", "#183327", "#11402d", "#bff0d8", "#0f3a28", "#a9cdbb"]),
    th!("visiniu" "Vișiniu" ["#170a0d", "#241015", "#e5484d", "#f5b942", "#f6e9ea", "#8a2a3a"], ["#170a0d", "#241015", "#4a1f2a", "#e5484d", "#f5b942", "#f6e9ea", "#b08990", "#12070a", "#3a1822", "#4e2230", "#62303e", "#8a2a3a", "#4e1621", "#ffd9de", "#2d1219", "#44202a", "#381823", "#4e1621", "#ffc9d0", "#3a1018", "#d9b4ba"]),
    th!("luminos" "Luminos" ["#edf1f8", "#ffffff", "#2f6df6", "#b7791f", "#1b2540", "#dbe7ff"], ["#edf1f8", "#ffffff", "#cdd6e6", "#2f6df6", "#b7791f", "#1b2540", "#66738f", "#f4f7fc", "#e6ecf7", "#d7e1f3", "#c3cfe6", "#dbe7ff", "#c7d8fb", "#1c3566", "#f4f7fc", "#dbe3f1", "#e9eefa", "#dbe7ff", "#1c3566", "#ffffff", "#4d5a78"]),
    th!("ardezie" "Ardezie" ["#0f1419", "#171d25", "#6aa9ff", "#e8c36a", "#dfe6ee", "#2b3a4d"]),
    th!("ocean" "Ocean" ["#06151a", "#0c2229", "#20c5d6", "#ffd166", "#e2f4f6", "#0f5766"]),
    th!("apus" "Apus" ["#1a0f0a", "#2a1810", "#ff7a3d", "#ffc857", "#fbeee4", "#8a3a1c"]),
    th!("cafea" "Cafea" ["#140e0a", "#1f1610", "#c58b55", "#e8c07a", "#f1e6da", "#5a3b24"]),
    th!("nord" "Nord" ["#242933", "#2e3440", "#88c0d0", "#ebcb8b", "#eceff4", "#434c5e"]),
    th!("dracula" "Dracula" ["#1e1f29", "#282a36", "#bd93f9", "#f1fa8c", "#f8f8f2", "#44475a"]),
    th!("solarized" "Solarized" ["#002b36", "#073642", "#268bd2", "#b58900", "#eee8d5", "#0e4a59"]),
    th!("sakura" "Sakura (luminos)" ["#fbeef2", "#ffffff", "#e0457b", "#b5651d", "#3a1f2b", "#f7cfdc"]),
    th!("sepia" "Sepia (luminos)" ["#efe6d3", "#faf4e6", "#a8602a", "#8a5a12", "#3b2f1e", "#e6d5b0"]),
    th!("contrast" "Contrast ridicat" ["#000000", "#000000", "#1ea7ff", "#ffe14d", "#ffffff", "#1a1a1a"]),
];
pub fn derive(b: [Color; 6]) -> Pal {
    let [bg, pn, ac, gd, tx, hd] = b;
    let (l, black, white) = (is_light(bg), 0xff000000, 0xffffffff);
    let h3t = if l { mix(hd, black, 0.65) } else { mix(tx, ac, 0.15) };
    let h2 = mix(hd, bg, 0.45);
    let m = |t: f32| mix(pn, tx, t);
    Pal {
        bg, pn, ln: m(0.16), ac, gd, tx, mu: mix(tx, bg, 0.45), inp: if l { mix(pn, bg, 0.4) } else { mix(bg, black, 0.25) }, el: m(0.10), elh: m(0.18), elb: m(0.24), h1: hd, h2, h3t, card: m(0.05), cardb: m(0.11), cardh: m(0.08), verbg: h2,
        vert: if l { h3t } else { mix(tx, ac, 0.3) }, glow: if l { white } else { mix(bg, ac, 0.18) }, mu2: mix(tx, bg, 0.25), light: l,
    }
}
impl Theme {
    pub fn colors(&self) -> [Color; 6] {
        self.base.map(hex)
    }
    pub fn pal(&self) -> Pal {
        match &self.full {
            Some(v) => {
                let c = v.map(hex);
                Pal { bg: c[0], pn: c[1], ln: c[2], ac: c[3], gd: c[4], tx: c[5], mu: c[6], inp: c[7], el: c[8], elh: c[9], elb: c[10], h1: c[11], h2: c[12], h3t: c[13], card: c[14], cardb: c[15], cardh: c[16], verbg: c[17], vert: c[18], glow: c[19], mu2: c[20], light: is_light(c[0]) }
            }
            None => {
                let mut p = derive(self.colors());
                if self.id == "contrast" {
                    (p.ln, p.elb) = (0xffffffff, 0xffffffff);
                }
                p
            }
        }
    }
}
pub fn find(id: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}
