//! Configurarea din mediu: `PORT`, `SCRIPTORA_DATA`, `SCRIPTORA_BIBLE`, `SCRIPTORA_FRONTEND`.
use std::env;
use std::path::PathBuf;

#[derive(Clone)]
pub struct Config {
    pub port: u16,
    pub data: PathBuf,
    /// Folderul interfeței, dacă este suprascris (dezvoltare); altfel se folosește cea inclusă în executabil.
    pub frontend: Option<PathBuf>,
    pub env_bible: Option<PathBuf>,
}

fn home() -> PathBuf {
    env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// Folderul persistent al utilizatorului (Linux `~/.local/share/Scriptora`, Windows `%APPDATA%\Scriptora`, macOS `~/Library/Application Support/Scriptora`).
pub fn data_root() -> PathBuf {
    if let Some(d) = env::var_os("SCRIPTORA_DATA") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    if cfg!(windows) {
        let base = env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Roaming"));
        return base.join("Scriptora");
    }
    if cfg!(target_os = "macos") {
        return home().join("Library").join("Application Support").join("Scriptora");
    }
    let base = env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| home().join(".local").join("share"));
    base.join("Scriptora")
}

impl Config {
    pub fn from_env() -> Config {
        let path = |k: &str| env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        Config {
            port: env::var("PORT").ok().and_then(|p| p.trim().parse::<u16>().ok()).unwrap_or(8000),
            data: data_root(),
            frontend: path("SCRIPTORA_FRONTEND"),
            env_bible: path("SCRIPTORA_BIBLE"),
        }
    }
}
