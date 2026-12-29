//! Interfața nativă: fereastră proprie, desenată de Scriptora, fără browser și fără biblioteci.
pub mod app;
pub mod back;
pub mod clock;
pub mod dialogs;
pub mod editor;
pub mod engine;
pub mod font;
pub mod gfx;
pub mod icons;
pub mod img;
pub mod live;
pub mod mobil;
pub mod pack;
pub mod panel;
pub mod plat;
pub mod prefs;
pub mod settings;
pub mod setup;
pub mod show;
pub mod songs;
pub mod splash;
pub mod theme;
pub mod ui;
pub mod view;
#[cfg(any(windows, feature = "wincheck"))]
pub mod win32;
#[cfg(any(windows, feature = "wincheck"))]
pub use win32 as sys;
#[cfg(all(unix, not(target_os = "macos"), not(feature = "wincheck"), not(feature = "maccheck"), not(droid)))]
pub mod x11;
#[cfg(all(unix, not(target_os = "macos"), not(feature = "wincheck"), not(feature = "maccheck"), not(droid)))]
pub use x11 as sys;

#[cfg(any(all(target_os = "macos", not(feature = "wincheck")), feature = "maccheck"))]
pub mod stub;
#[cfg(any(all(target_os = "macos", not(feature = "wincheck")), feature = "maccheck"))]
pub use stub as sys;

#[cfg(droid)]
pub mod droid;
#[cfg(droid)]
pub use droid as sys;

/// Pe Windows, programele pornite în fundal nu deschid o fereastră neagră.
pub fn hide_console(_c: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        _c.creation_flags(0x0800_0000);
    }
}
