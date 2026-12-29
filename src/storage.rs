//! Fișiere și jurnal: scriere atomică, foldere, jurnal rotativ (`scriptora.log`).
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

struct Logger {
    path: PathBuf,
    console: bool,
    lock: Mutex<()>,
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

pub fn init_logging(data: &Path, console: bool) {
    let dir = data.join("logs");
    let _ = fs::create_dir_all(&dir);
    let _ = LOGGER.set(Logger { path: dir.join("scriptora.log"), console, lock: Mutex::new(()) });
}

fn rotate(p: &Path) {
    if let Ok(m) = fs::metadata(p) {
        if m.len() > 512 * 1024 {
            for i in (1..3).rev() {
                let from = p.with_extension(format!("log.{}", i));
                let to = p.with_extension(format!("log.{}", i + 1));
                let _ = fs::rename(&from, &to);
            }
            let _ = fs::rename(p, p.with_extension("log.1"));
        }
    }
}

pub fn log(level: &str, msg: &str) {
    let line = format!("{} {} {}\n", crate::util::now_iso(), level, msg);
    match LOGGER.get() {
        Some(l) => {
            let _g = l.lock.lock().unwrap_or_else(|e| e.into_inner());
            rotate(&l.path);
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&l.path) {
                let _ = f.write_all(line.as_bytes());
            }
            if l.console {
                eprint!("{}", line);
            }
        }
        None => eprint!("{}", line),
    }
}
pub fn info(msg: &str) {
    log("INFO", msg);
}
pub fn warn(msg: &str) {
    log("WARNING", msg);
}
pub fn error(msg: &str) {
    log("ERROR", msg);
}

/// Scriere sigură: fișier temporar în același folder, apoi înlocuire atomică.
pub fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".tmp-{}", crate::util::rand_hex(6)));
    {
        let mut f = File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

pub fn read_json(path: &Path) -> Option<crate::json::Json> {
    let text = fs::read_to_string(path).ok()?;
    crate::json::parse(text.trim_start_matches('\u{feff}')).ok()
}

pub fn write_json(path: &Path, v: &crate::json::Json) -> io::Result<()> {
    atomic_write(path, v.dump().as_bytes())
}
