//! Instalarea și dezinstalarea, doar pentru utilizatorul curent (fără parolă de administrator).
//! Pe Windows același .exe este și aplicația, și instalatorul: dacă numele lui conține „Setup”, deschide fereastra de instalare.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct Plan {
    pub dir: PathBuf,
    /// Scurtătură pe desktop (doar pe Windows).
    #[cfg_attr(not(windows), allow(dead_code))]
    pub desktop: bool,
}
#[derive(Clone)]
pub struct Old {
    pub version: String,
    pub dir: PathBuf,
}
type Res<T> = Result<T, String>;

pub const EXE: &str = if cfg!(windows) { "scriptora.exe" } else { "scriptora" };

/// Fișierul pornit de om. Programele care integrează un AppImage îl pot porni dintr-o copie; atunci spun ele unde este.
fn me() -> Res<PathBuf> {
    let given = ["APPIMAGE", "TARGET_APPIMAGE"].iter().filter_map(std::env::var_os).map(PathBuf::from).find(|p| p.is_file());
    given.map(Ok).unwrap_or_else(std::env::current_exe).map_err(|e| e.to_string())
}
fn why(what: &str, p: &Path) -> impl Fn(std::io::Error) -> String {
    let s = format!("{} {}", what, p.display());
    move |e| format!("{}: {}", s, e)
}
/// Pune `bytes` în locul fișierului `to`, chiar dacă acela este un program în uz.
fn put(to: &Path, bytes: &[u8]) -> Res<()> {
    let new = to.with_extension("nou");
    std::fs::write(&new, bytes).map_err(why("Nu pot scrie", &new))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(why("Nu pot scrie", &new))?;
    }
    if std::fs::rename(&new, to).is_ok() {
        return Ok(());
    }
    // Windows nu lasă înlocuit un program pornit, dar îl lasă redenumit
    let old = to.with_extension("vechi");
    let _ = std::fs::remove_file(&old);
    let r = std::fs::rename(to, &old).and_then(|_| std::fs::rename(&new, to));
    let _ = std::fs::remove_file(&old);
    r.map_err(|e| {
        let _ = std::fs::remove_file(&new);
        why("Nu pot înlocui", to)(e)
    })
}

/// Închide Scriptora pornită, ca să poată fi înlocuită. `true`: nu mai rulează nimic.
pub fn close_running() -> bool {
    let c = crate::config::Config::from_env();
    // varianta Electron folosește aceleași date, dar e alt program: nu o deranjăm
    let up = || crate::running(c.port, &c.data.display().to_string()).as_deref() == Some("rust");
    if !up() {
        return true;
    }
    if let Ok(mut s) = TcpStream::connect_timeout(&([127, 0, 0, 1], c.port).into(), Duration::from_millis(300)) {
        let _ = s.set_read_timeout(Some(Duration::from_millis(1500)));
        let _ = write!(s, "POST /api/quit HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}", c.port);
        let _ = s.read_to_end(&mut Vec::new());
    }
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(4) {
        if !up() {
            std::thread::sleep(Duration::from_millis(250)); // procesul mai are de închis fișierul
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// Instalează acest executabil. Întoarce locul lui și dacă o versiune veche a rămas deschisă.
pub fn install(p: &Plan) -> Res<(PathBuf, bool)> {
    if !p.dir.is_absolute() {
        return Err("Scrie calea întreagă a folderului.".into());
    }
    let from = me()?;
    let bytes = std::fs::read(&from).map_err(why("Nu pot citi", &from))?;
    let still = !close_running();
    std::fs::create_dir_all(&p.dir).map_err(why("Nu pot crea folderul", &p.dir))?;
    let exe = p.dir.join(EXE);
    if std::fs::canonicalize(&from).ok() != std::fs::canonicalize(&exe).ok() || !exe.exists() {
        put(&exe, &bytes)?;
    }
    sys::register(&exe, p)?;
    Ok((exe, still))
}
/// Scoate programul și scurtăturile. Biblia, cântările și setările rămân.
pub fn remove() -> Res<()> {
    let old = installed().ok_or("Scriptora nu este instalată.")?;
    if !close_running() {
        return Err("Scriptora este încă deschisă. Închide-o și încearcă din nou.".into());
    }
    sys::unregister()?;
    sys::delete(&old.dir)
}
pub fn installed() -> Option<Old> {
    sys::installed().filter(|o| o.dir.join(EXE).is_file())
}
pub fn default_dir() -> PathBuf {
    sys::default_dir()
}
/// Există deja o scurtătură pe desktop? (la actualizare se păstrează alegerea)
pub fn on_desktop() -> bool {
    sys::on_desktop()
}
pub fn launch(exe: &Path) -> Res<()> {
    let mut c = std::process::Command::new(exe);
    for v in ["APPIMAGE", "TARGET_APPIMAGE"] {
        c.env_remove(v);
    }
    c.current_dir(exe.parent().unwrap_or(Path::new("."))).spawn().map(|_| ()).map_err(why("Nu pot porni", exe))
}

/// Linux: ~/.local/bin și meniul de aplicații.
#[cfg(all(unix, not(target_os = "macos"), not(feature = "wincheck"), not(feature = "maccheck"), not(droid)))]
mod sys {
    use super::*;
    fn home() -> PathBuf {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
    }
    fn share() -> PathBuf {
        std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()).map(Into::into).unwrap_or_else(|| home().join(".local/share"))
    }
    fn entry() -> PathBuf {
        share().join("applications/scriptora.desktop")
    }
    fn icon(px: u32) -> PathBuf {
        share().join(format!("icons/hicolor/{0}x{0}/apps/scriptora.png", px))
    }
    pub fn default_dir() -> PathBuf {
        home().join(".local/bin")
    }
    pub fn on_desktop() -> bool {
        false
    }
    pub fn register(exe: &Path, _: &Plan) -> Res<()> {
        for (px, d) in [(128, crate::files::embedded("assets/icon.png").unwrap_or_default()), (256, include_bytes!("../assets/scriptora.png") as &[u8])] {
            let p = icon(px);
            std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, d)).map_err(why("Nu pot scrie", &p))?;
        }
        // în Exec, ghilimelele și \ se scriu cu \ în față, iar % se dublează
        let q = exe.display().to_string().replace('\\', "\\\\\\\\").replace('"', "\\\\\"").replace('$', "\\\\$").replace('`', "\\\\`").replace('%', "%%");
        let s = include_str!("../assets/scriptora.desktop").replace("Exec=scriptora\n", &format!("Exec=\"{}\"\n", q)) + &format!("X-Scriptora-Version={}\nX-Scriptora-Dir={}\n", crate::VERSION, exe.parent().unwrap_or(exe).display());
        let p = entry();
        std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, s)).map_err(why("Nu pot scrie", &p))
    }
    pub fn installed() -> Option<Old> {
        let s = std::fs::read_to_string(entry()).ok()?;
        let get = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)).map(str::to_string);
        // versiunile până la 3.0 nu își scriau versiunea și folderul
        Some(Old { version: get("X-Scriptora-Version=").unwrap_or_default(), dir: get("X-Scriptora-Dir=").map(PathBuf::from).unwrap_or_else(default_dir) })
    }
    pub fn unregister() -> Res<()> {
        for p in [entry(), icon(128), icon(256)] {
            let _ = std::fs::remove_file(p);
        }
        Ok(())
    }
    pub fn delete(dir: &Path) -> Res<()> {
        let p = dir.join(EXE);
        std::fs::remove_file(&p).map_err(why("Nu pot șterge", &p))
    }
}

/// Windows: folderul programelor utilizatorului, meniul Start, „Aplicații instalate”.
#[cfg(any(windows, feature = "wincheck"))]
mod sys {
    use super::*;
    use std::os::raw::c_void;
    use std::ptr::{null, null_mut};

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const OLE: [u8; 8] = [0xC0, 0, 0, 0, 0, 0, 0, 0x46];
    static LINK: Guid = Guid(0x0002_1401, 0, 0, OLE);
    static I_LINK: Guid = Guid(0x0002_14F9, 0, 0, OLE);
    static I_FILE: Guid = Guid(0x0000_010B, 0, 0, OLE);
    /// Un obiect COM: primul câmp este tabelul lui de funcții.
    type Com = *mut *const [*const c_void; 21];

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(r: *const c_void, how: u32) -> i32;
        fn CoCreateInstance(c: *const Guid, outer: *const c_void, ctx: u32, i: *const Guid, o: *mut Com) -> i32;
    }
    #[link(name = "shell32")]
    extern "system" {
        fn SHGetFolderPathW(h: isize, id: i32, token: isize, flags: u32, path: *mut u16) -> i32;
    }
    #[link(name = "advapi32")]
    extern "system" {
        fn RegCreateKeyExW(k: isize, sub: *const u16, r: u32, class: *const u16, opt: u32, sam: u32, sec: *const c_void, out: *mut isize, disp: *mut u32) -> i32;
        fn RegSetValueExW(k: isize, name: *const u16, r: u32, ty: u32, d: *const u8, n: u32) -> i32;
        fn RegGetValueW(k: isize, sub: *const u16, name: *const u16, flags: u32, ty: *mut u32, d: *mut c_void, n: *mut u32) -> i32;
        fn RegDeleteKeyW(k: isize, sub: *const u16) -> i32;
        fn RegCloseKey(k: isize) -> i32;
    }
    const USER: isize = 0x8000_0001u32 as i32 as isize; // HKEY_CURRENT_USER
    const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ScriptoraNativ";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    fn text(p: &Path) -> String {
        p.to_string_lossy().to_string()
    }
    /// Folderele cunoscute de Windows, și când sunt mutate (OneDrive): 0x10 desktop, 0x02 meniul Start, 0x1c date locale.
    fn folder(id: i32) -> Option<PathBuf> {
        let mut b = [0u16; 260];
        let ok = unsafe { SHGetFolderPathW(0, id, 0, 0, b.as_mut_ptr()) } >= 0;
        let n = b.iter().position(|c| *c == 0).unwrap_or(0);
        (ok && n > 0).then(|| PathBuf::from(String::from_utf16_lossy(&b[..n])))
    }
    fn links() -> [Option<PathBuf>; 2] {
        [0x02, 0x10].map(|i| folder(i).map(|d| d.join("Scriptora.lnk")))
    }
    pub fn default_dir() -> PathBuf {
        // alt folder decât al variantei Electron, care stă în Programs\scriptora
        folder(0x1c).unwrap_or_else(|| PathBuf::from("C:\\")).join("Programs").join("Scriptora Nativ")
    }
    pub fn on_desktop() -> bool {
        links()[1].as_ref().map(|p| p.exists()).unwrap_or(false)
    }
    /// Scrie o scurtătură .lnk prin IShellLinkW și IPersistFile.
    fn shortcut(lnk: &Path, exe: &Path) -> Res<()> {
        let check = |r: i32| if r < 0 { Err(format!("Nu pot crea scurtătura {} (0x{:08X})", lnk.display(), r)) } else { Ok(()) };
        unsafe {
            CoInitializeEx(null(), 2);
            let mut o: Com = null_mut();
            check(CoCreateInstance(&LINK, null(), 1, &I_LINK, &mut o))?;
            type Set = unsafe extern "system" fn(Com, *const u16) -> i32;
            type Set2 = unsafe extern "system" fn(Com, *const u16, i32) -> i32;
            type Ask = unsafe extern "system" fn(Com, *const Guid, *mut Com) -> i32;
            type Free = unsafe extern "system" fn(Com) -> u32;
            let set = |i: usize, s: &str| {
                let (f, w) = (std::mem::transmute::<*const c_void, Set>((**o)[i]), wide(s));
                f(o, w.as_ptr())
            };
            let (exe_w, lnk_w) = (wide(&text(exe)), wide(&text(lnk)));
            let mut r = set(20, &text(exe)); // SetPath
            r = r.min(set(9, &text(exe.parent().unwrap_or(exe)))); // SetWorkingDirectory
            set(7, "Proiecție de versete biblice și cântări"); // SetDescription
            std::mem::transmute::<*const c_void, Set2>((**o)[17])(o, exe_w.as_ptr(), 0); // SetIconLocation
            let mut f: Com = null_mut();
            r = r.min(std::mem::transmute::<*const c_void, Ask>((**o)[0])(o, &I_FILE, &mut f)); // QueryInterface
            if r >= 0 && !f.is_null() {
                r = std::mem::transmute::<*const c_void, Set2>((**f)[6])(f, lnk_w.as_ptr(), 1); // IPersistFile::Save
                std::mem::transmute::<*const c_void, Free>((**f)[2])(f);
            }
            std::mem::transmute::<*const c_void, Free>((**o)[2])(o);
            check(r)
        }
    }
    pub fn register(exe: &Path, p: &Plan) -> Res<()> {
        let [start, desk] = links();
        if let Some(l) = start {
            let _ = std::fs::create_dir_all(l.parent().unwrap_or(&l));
            shortcut(&l, exe)?;
        }
        match desk {
            Some(l) if p.desktop => shortcut(&l, exe)?,
            Some(l) => drop(std::fs::remove_file(l)),
            None => {}
        }
        let (e, dir) = (text(exe), text(&p.dir));
        let kb = std::fs::metadata(exe).map(|m| m.len() / 1024).unwrap_or(0) as u32;
        unsafe {
            let mut k = 0;
            let r = RegCreateKeyExW(USER, wide(KEY).as_ptr(), 0, null(), 0, 0x2_0006, null(), &mut k, null_mut());
            if r != 0 {
                return Err(format!("Nu pot scrie în registru (eroarea {})", r));
            }
            for (n, v) in [("DisplayName", "Scriptora"), ("DisplayVersion", crate::VERSION), ("Publisher", "Scriptora"), ("DisplayIcon", &e), ("InstallLocation", &dir), ("UninstallString", &format!("\"{}\" --uninstall", e)), ("QuietUninstallString", &format!("\"{}\" --uninstall --silent", e))] {
                let w = wide(v);
                RegSetValueExW(k, wide(n).as_ptr(), 0, 1, w.as_ptr() as *const u8, w.len() as u32 * 2);
            }
            for (n, v) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", kb)] {
                RegSetValueExW(k, wide(n).as_ptr(), 0, 4, v.to_le_bytes().as_ptr(), 4);
            }
            RegCloseKey(k);
        }
        Ok(())
    }
    pub fn installed() -> Option<Old> {
        let get = |n: &str| {
            let (mut b, mut len) = ([0u16; 1024], 2048u32);
            let r = unsafe { RegGetValueW(USER, wide(KEY).as_ptr(), wide(n).as_ptr(), 2, null_mut(), b.as_mut_ptr() as *mut c_void, &mut len) };
            (r == 0).then(|| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]))
        };
        Some(Old { version: get("DisplayVersion")?, dir: PathBuf::from(get("InstallLocation")?) })
    }
    pub fn unregister() -> Res<()> {
        for l in links().into_iter().flatten() {
            let _ = std::fs::remove_file(l);
        }
        unsafe { RegDeleteKeyW(USER, wide(KEY).as_ptr()) };
        Ok(())
    }
    /// Un program nu se poate șterge singur cât rulează: cmd așteaptă puțin și îl șterge, apoi scoate folderul dacă a rămas gol.
    pub fn delete(dir: &Path) -> Res<()> {
        let exe = dir.join(EXE);
        let _ = std::fs::remove_file(exe.with_extension("vechi"));
        if std::fs::remove_file(&exe).is_ok() {
            let _ = std::fs::remove_dir(dir);
            return Ok(());
        }
        let mut c = std::process::Command::new("cmd");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.raw_arg(format!("/c \"ping -n 3 127.0.0.1 >nul & del /f /q \"{}\" & rmdir \"{}\"\"", exe.display(), dir.display()));
        }
        crate::native::hide_console(&mut c);
        c.current_dir(std::env::temp_dir()).spawn().map(|_| ()).map_err(why("Nu pot șterge", &exe))
    }
}

#[cfg(any(all(target_os = "macos", not(feature = "wincheck")), feature = "maccheck", droid))]
mod sys {
    use super::*;
    pub fn default_dir() -> PathBuf {
        PathBuf::from("/Applications")
    }
    pub fn on_desktop() -> bool {
        false
    }
    pub fn register(_: &Path, _: &Plan) -> Res<()> {
        Err("instalarea nu există încă pe macOS".into())
    }
    pub fn installed() -> Option<Old> {
        None
    }
    pub fn unregister() -> Res<()> {
        Ok(())
    }
    pub fn delete(_: &Path) -> Res<()> {
        Ok(())
    }
}

/// Un AppImage obișnuit își montează conținutul; Scriptora nu are nevoie, dar programele care integrează AppImage-uri pun aceste întrebări.
/// `true`: a fost o astfel de întrebare și a primit răspuns.
#[cfg(target_os = "linux")]
pub fn appimage(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some("--appimage-version") => println!("Scriptora {} (AppImage tip 2, pornește fără FUSE)", crate::VERSION),
        Some("--appimage-offset") => println!("{}", me().ok().and_then(|p| std::fs::read(p).ok()).map(|b| elf_len(&b)).unwrap_or(0)),
        Some("--appimage-extract") => {
            let d = Path::new("squashfs-root");
            let run = || -> Res<()> {
                std::fs::create_dir_all(d).map_err(why("Nu pot crea", d))?;
                let b = std::fs::read(me()?).map_err(|e| e.to_string())?;
                put(&d.join("AppRun"), &b[..elf_len(&b).min(b.len())])?;
                for (n, v) in [("scriptora.desktop", include_bytes!("../assets/scriptora.desktop") as &[u8]), ("scriptora.png", include_bytes!("../assets/scriptora.png")), (".DirIcon", include_bytes!("../assets/scriptora.png"))] {
                    std::fs::write(d.join(n), v).map_err(why("Nu pot scrie", d))?;
                }
                Ok(())
            };
            match run() {
                Ok(()) => println!("squashfs-root"),
                Err(e) => {
                    println!("{}", e);
                    std::process::exit(1)
                }
            }
        }
        _ => return false,
    }
    true
}
/// Lungimea programului propriu-zis, fără ce s-a lipit după el.
#[cfg(target_os = "linux")]
fn elf_len(b: &[u8]) -> usize {
    let n = |i: usize, l: usize| b.get(i..i + l).map(|s| s.iter().rev().fold(0usize, |a, x| a << 8 | *x as usize)).unwrap_or(0);
    n(0x28, 8) + n(0x3a, 2) * n(0x3c, 2)
}
