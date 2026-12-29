//! Ora locală, datele scrise în română, sărbătorile (Paștele calculat, nu tabelat) și versetul zilei.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Local {
    pub y: i32,
    pub m: u32, // 1..=12
    pub d: u32,
    pub wd: u32, // 0 = duminică
    pub h: u32,
    pub mi: u32,
    pub s: u32,
    pub ms: u32,
}
#[cfg(unix)]
pub fn now() -> Local {
    #[repr(C)]
    struct Tm {
        f: [i32; 9],
        rest: [u64; 6], // spațiu pentru câmpurile diferite de la un sistem la altul
    }
    extern "C" {
        fn localtime_r(t: *const i64, tm: *mut Tm) -> *mut Tm;
    }
    let ms = crate::util::now_ms();
    let (t, mut tm) = ((ms / 1000) as i64, Tm { f: [0; 9], rest: [0; 6] });
    unsafe { localtime_r(&t, &mut tm) };
    let _ = tm.rest;
    let f = tm.f;
    Local { y: f[5] + 1900, m: f[4] as u32 + 1, d: f[3] as u32, wd: f[6] as u32, h: f[2] as u32, mi: f[1] as u32, s: f[0] as u32, ms: (ms % 1000) as u32 }
}
#[cfg(windows)]
pub fn now() -> Local {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(t: *mut [u16; 8]);
    }
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(&mut t) };
    Local { y: t[0] as i32, m: t[1] as u32, wd: t[2] as u32, d: t[3] as u32, h: t[4] as u32, mi: t[5] as u32, s: t[6] as u32, ms: t[7] as u32 }
}
const DAYS: [&str; 7] = ["Duminică", "Luni", "Marți", "Miercuri", "Joi", "Vineri", "Sâmbătă"];
const MONTHS: [&str; 12] = ["Ianuarie", "Februarie", "Martie", "Aprilie", "Mai", "Iunie", "Iulie", "August", "Septembrie", "Octombrie", "Noiembrie", "Decembrie"];
impl Local {
    pub fn date(&self, style: &str) -> String {
        let (w, m) = (DAYS[self.wd as usize % 7], MONTHS[(self.m as usize - 1) % 12]);
        match style {
            "num" => format!("{:02}.{:02}.{}", self.d, self.m, self.y),
            "short" => format!("{}, {} {}", w.chars().take(if self.wd == 6 || self.wd == 0 { 3 } else { 2 + (self.wd != 1 && self.wd != 2) as usize }).collect::<String>() + ".", self.d, if self.m == 5 { "Mai".to_string() } else { m.chars().take(3).collect::<String>() + "." }),
            _ => format!("{}, {} {} {}", w, self.d, m, self.y),
        }
    }
    pub fn time(&self, h24: bool, sec: bool) -> String {
        let s = if sec { format!(":{:02}", self.s) } else { String::new() };
        if h24 {
            return format!("{:02}:{:02}{}", self.h, self.mi, s);
        }
        format!("{}:{:02}{} {}", if self.h % 12 == 0 { 12 } else { self.h % 12 }, self.mi, s, if self.h < 12 { "a.m." } else { "p.m." })
    }
    pub fn seconds(&self) -> i64 {
        (self.h * 3600 + self.mi * 60 + self.s) as i64
    }
}
/// Numărul zilei, de la 1 martie anul 0.
fn day(y: i32, m: i32, d: i32) -> i64 {
    let (y, m) = if m > 2 { (y as i64, m as i64 - 3) } else { (y as i64 - 1, m as i64 + 9) };
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + d as i64
}
/// Paștele: ortodox (socotit pe calendarul iulian) sau apusean.
fn easter(y: i32, west: bool) -> i64 {
    if west {
        let (a, b, c) = (y % 19, y / 100, y % 100);
        let (d, e, f) = (b / 4, b % 4, (b + 8) / 25);
        let g = (b - f + 1) / 3;
        let h = (19 * a + b - d - g + 15) % 30;
        let l = (32 + 2 * e + 2 * (c / 4) - h - c % 4) % 7;
        let n = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
        return day(y, n / 31, n % 31 + 1);
    }
    let d = (19 * (y % 19) + 15) % 30;
    let n = d + (2 * (y % 4) + 4 * (y % 7) - d + 34) % 7 + 114;
    day(y, n / 31, n % 31 + 1) + 13
}
/// cal: nou (25 dec., Paște ortodox) · vechi (7 ian., Paște ortodox) · apus (25 dec., Paște apusean)
pub fn feast(n: &Local, cal: &str) -> &'static str {
    if cal == "off" || cal.is_empty() {
        return "";
    }
    let k = day(n.y, n.m as i32, n.d as i32) - easter(n.y, cal == "apus");
    let x = match (cal, n.m) { ("vechi", 1) => n.d + 18, ("vechi", _) => 0, (_, 12) => n.d, _ => 0 };
    match (x, k) {
        (24, _) => "Ajunul Crăciunului",
        (25..=27, _) => "Crăciun fericit!",
        _ if (n.m, n.d) == (12, 31) || (n.m, n.d) == (1, 1) => "La mulți ani!",
        (_, -7) => "Duminica Floriilor",
        (_, -2) => "Vinerea Mare",
        (_, 0..=2) => "Hristos a înviat!",
        (_, 39) => "Înălțarea Domnului",
        (_, 49 | 50) => "Rusaliile",
        _ => "",
    }
}
const DAILY: [&str; 50] = [
    "ps 23 1", "ioan 3 16", "fil 4 13", "ps 46 1", "isa 41 10", "mat 11 28", "rom 8 28", "ps 118 24", "prov 3 5-6", "ier 29 11", "ps 27 1", "1 cor 13 13", "gal 5 22-23", "ios 1 9", "ps 121 1-2", "mat 6 33", "rom 12 2", "2 tim 1 7", "evr 11 1", "ps 34 8", "isa 40 31",
    "ioan 14 6", "fil 4 6-7", "ps 91 1", "mica 6 8", "1 petru 5 7", "ps 37 5", "rom 15 13", "efes 2 8-9", "ioan 8 12", "ps 103 1-2", "1 tes 5 16-18", "mat 5 16", "ps 19 1", "col 3 23", "ioan 15 5", "ps 100 4-5", "iacov 1 5", "1 ioan 4 19", "ps 145 18", "2 cor 5 17",
    "isa 26 3", "rom 5 8", "ps 55 22", "evr 13 8", "ioan 16 33", "ps 119 105", "mat 28 20", "efes 3 20", "ps 143 8",
];
pub fn daily(n: &Local) -> &'static str {
    let k = day(n.y, n.m as i32, n.d as i32) - day(n.y, 1, 1);
    DAILY[((k * 7 + n.y as i64) % DAILY.len() as i64) as usize]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feasts() {
        let on = |y, m, d, c| feast(&Local { y, m, d, ..Default::default() }, c);
        assert_eq!(on(2026, 4, 12, "nou"), "Hristos a înviat!"); // ortodox 2026
        assert_eq!(on(2026, 4, 5, "apus"), "Hristos a înviat!"); // apusean 2026
        assert_eq!(on(2027, 5, 2, "vechi"), "Hristos a înviat!");
        assert_eq!(on(2025, 4, 20, "apus"), "Hristos a înviat!");
        assert_eq!((on(2026, 12, 25, "nou"), on(2026, 1, 7, "vechi"), on(2026, 1, 1, "nou"), on(2026, 7, 9, "nou")), ("Crăciun fericit!", "Crăciun fericit!", "La mulți ani!", ""));
        let n = now();
        assert!(n.y >= 2024 && (1..=12).contains(&n.m) && n.h < 24);
        assert_eq!(Local { y: 2026, m: 12, d: 25, wd: 5, h: 0, mi: 5, ..Default::default() }.date("long"), "Vineri, 25 Decembrie 2026");
        assert_eq!(Local { h: 0, mi: 5, ..Default::default() }.time(false, false), "12:05 a.m.");
    }
}
