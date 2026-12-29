//! Pictogramele interfeței, desenate din linii pe o grilă de 24 × 24.
use super::font::Glyph;
use super::gfx::{svg, Path};

macro_rules! icons {
    ($($n:ident $fill:literal $d:literal)*) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Icon { $($n),* }
        const DATA: &[(bool, &str)] = &[$(($fill, $d)),*];
        #[cfg(test)]
        pub const ALL: &[Icon] = &[$(Icon::$n),*];
    };
}
icons! {
    Search false "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.3 15.3L20 20"
    Command false "M9 9H6.5A2.5 2.5 0 1 1 9 6.5V17.5A2.5 2.5 0 1 1 6.5 15H17.5A2.5 2.5 0 1 1 15 17.5V6.5A2.5 2.5 0 1 1 17.5 9H9"
    Layout false "M5 4H19A1.5 1.5 0 0 1 20.5 5.5V18.5A1.5 1.5 0 0 1 19 20H5A1.5 1.5 0 0 1 3.5 18.5V5.5A1.5 1.5 0 0 1 5 4zM10 4V20M10 12H20.5"
    Settings false "M4 7H13M19 7H20M4 17H5M11 17H20M16 9.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5zM8 19.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z"
    Play true "M7 4.5L20 12L7 19.5z"
    Stop true "M7 6H17A1 1 0 0 1 18 7V17A1 1 0 0 1 17 18H7A1 1 0 0 1 6 17V7A1 1 0 0 1 7 6z"
    Up false "M6 15L12 9L18 15"
    Down false "M6 9L12 15L18 9"
    Left false "M15 6L9 12L15 18"
    Right false "M9 6L15 12L9 18"
    Snow false "M12 3V21M4.2 7.5L19.8 16.5M4.2 16.5L19.8 7.5M9.5 4.5L12 7L14.5 4.5M9.5 19.5L12 17L14.5 19.5"
    Book false "M12 6.5C10 5 7 4.5 3.5 5V18.5C7 18 10 18.5 12 20C14 18.5 17 18 20.5 18.5V5C17 4.5 14 5 12 6.5zM12 6.5V20"
    Brain false "M12 5.5A2.8 2.8 0 0 0 6.6 6.2A3.2 3.2 0 0 0 4.6 11A3.4 3.4 0 0 0 6.4 16.4A3 3 0 0 0 12 18.3zM12 5.5A2.8 2.8 0 0 1 17.4 6.2A3.2 3.2 0 0 1 19.4 11A3.4 3.4 0 0 1 17.6 16.4A3 3 0 0 1 12 18.3M8.2 11.5H12M12 14.5H15.4"
    Clock false "M12 20.5a8.5 8.5 0 1 0 0-17 8.5 8.5 0 0 0 0 17zM12 7V12L15.5 14"
    Moon false "M20 14.5A8.5 8.5 0 1 1 9.5 4A6.8 6.8 0 0 0 20 14.5z"
    Screen false "M4.5 4.5H19.5A1.5 1.5 0 0 1 21 6V15A1.5 1.5 0 0 1 19.5 16.5H4.5A1.5 1.5 0 0 1 3 15V6A1.5 1.5 0 0 1 4.5 4.5zM8.5 20.5H15.5M12 16.5V20.5"
    Plus false "M12 5V19M5 12H19"
    Close false "M6 6L18 18M18 6L6 18"
    Check false "M5 12.5L10 17.5L19 7"
    Pencil false "M4 20L5 15.5L16 4.5A2.1 2.1 0 0 1 19.5 8L8.5 19zM14 6.5L17.5 10"
    Music false "M9 18V6L20 4V16M6.5 20.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5zM17.5 18.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z"
    Trash false "M4 6.5H20M9 6.5V4H15V6.5M6 6.5L7 20.5H17L18 6.5M10 10.5V16.5M14 10.5V16.5"
    Move false "M12 3V21M3 12H21M9 6L12 3L15 6M9 18L12 21L15 18M6 9L3 12L6 15M18 9L21 12L18 15"
    Palette false "M12 3.5A8.5 8.5 0 1 0 12 20.5C14 20.5 14 18.8 13.3 17.6C12.6 16.3 13.4 15 15 15H17.5C19.3 15 20.5 13.8 20.5 12A8.5 8.5 0 0 0 12 3.5zM8 11.8V12M10.5 7.8V8M15 8.3V8.5"
    Type false "M5 7V4.5H19V7M12 4.5V19.5M9 19.5H15"
    Image false "M5 4H19A1.5 1.5 0 0 1 20.5 5.5V18.5A1.5 1.5 0 0 1 19 20H5A1.5 1.5 0 0 1 3.5 18.5V5.5A1.5 1.5 0 0 1 5 4zM4 17L9 11.5L13 16L15.5 13.5L20 18M15.5 8.4V8.6"
    Folder false "M3.5 18V6A1.5 1.5 0 0 1 5 4.5H9.5L11.5 7H19A1.5 1.5 0 0 1 20.5 8.5V18A1.5 1.5 0 0 1 19 19.5H5A1.5 1.5 0 0 1 3.5 18z"
    File false "M6 3.5H14L18.5 8V20.5H6zM13.5 3.5V8.5H18.5"
    Keyboard false "M4 6.5H20A1.5 1.5 0 0 1 21.5 8V16A1.5 1.5 0 0 1 20 17.5H4A1.5 1.5 0 0 1 2.5 16V8A1.5 1.5 0 0 1 4 6.5zM6.5 10V10.2M10 10V10.2M14 10V10.2M17.5 10V10.2M8 14H16"
    Data false "M12 9.5C16.5 9.5 20 8.2 20 6.5S16.5 3.5 12 3.5S4 4.8 4 6.5S7.5 9.5 12 9.5zM4 6.5V17.5C4 19.2 7.5 20.5 12 20.5S20 19.2 20 17.5V6.5M4 12C4 13.7 7.5 15 12 15S20 13.7 20 12"
    Globe false "M12 20.5a8.5 8.5 0 1 0 0-17 8.5 8.5 0 0 0 0 17zM3.5 12H20.5M12 3.5C9 6.5 8 9 8 12S9 17.5 12 20.5C15 17.5 16 15 16 12S15 6.5 12 3.5z"
    Spark false "M12 3.5L13.8 10.2L20.5 12L13.8 13.8L12 20.5L10.2 13.8L3.5 12L10.2 10.2z"
    Refresh false "M20 5V10H15M4 19V14H9M5.5 9A7.5 7.5 0 0 1 18.5 7.5L20 10M4 14L5.5 16.5A7.5 7.5 0 0 0 18.5 15"
    Prev false "M18 5.5L9 12L18 18.5zM6 5.5V18.5"
    Next false "M6 5.5L15 12L6 18.5zM18 5.5V18.5"
    Undo false "M8 5L4 9L8 13M4 9H14.5A5 5 0 0 1 14.5 19H9"
    Redo false "M16 5L20 9L16 13M20 9H9.5A5 5 0 0 0 9.5 19H15"
    Bolt false "M13 3L5 13.5H11.5L10.5 21L19 10H12.5z"
    Layers false "M12 3.5L21 8.5L12 13.5L3 8.5zM4 12.8L12 17.2L20 12.8M4 16.6L12 21L20 16.6"
    Buttons false "M5 5H10V10H5zM14 5H19V10H14zM5 14H10V19H5zM14 14H19V19H14z"
    Timer false "M12 21a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15zM12 9.5V13.5L14.5 15M9.5 3H14.5"
    Record true "M12 18a6 6 0 1 0 0-12 6 6 0 0 0 0 12z"
    Puzzle false "M9 4.5H14V7A2 2 0 0 0 18 7V4.5H19.5V9.5H17A2 2 0 0 0 17 13.5H19.5V19.5H14V17A2 2 0 0 0 10 17V19.5H4.5V14H7A2 2 0 0 0 7 10H4.5V4.5z"
}

pub fn path(i: Icon, size: f32) -> (Path, bool) {
    let (fill, d) = DATA[i as usize];
    let k = size / 24.0;
    (svg(d).map(|x, y| (x * k, y * k)), fill)
}
pub fn render(i: Icon, size: f32) -> Glyph {
    let (p, fill) = path(i, size);
    let (mask, x, y) = if fill { p.fill() } else { p.stroke((size / 24.0 * 1.9).max(1.25)) };
    Glyph { mask, x, y }
}
#[cfg(test)]
mod tests {
    #[test]
    fn icons_draw() {
        for i in super::ALL {
            let g = super::render(*i, 24.0);
            assert!(g.mask.w > 4 && g.mask.w < 28 && g.mask.a.iter().any(|a| *a > 200), "{:?}", i);
        }
    }
}
