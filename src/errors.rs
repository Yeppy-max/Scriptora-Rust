//! Erori ale aplicației: cod HTTP, mesaj afișabil (în română) și un cod scurt pentru interfață (`pin`, `throttle`, `origin`…).
use std::fmt;

#[derive(Debug, Clone)]
pub struct AppError {
    pub status: u16,
    pub msg: String,
    pub code: &'static str,
}

pub type Res<T> = Result<T, AppError>;

impl AppError {
    pub fn new(status: u16, msg: impl Into<String>, code: &'static str) -> AppError {
        AppError { status, msg: msg.into(), code }
    }
    /// Eroare de validare a unei Biblii / cerere invalidă (400).
    pub fn bible(m: impl Into<String>) -> AppError {
        AppError::new(400, m, "")
    }
    pub fn bad(m: impl Into<String>) -> AppError {
        AppError::new(400, m, "")
    }
    pub fn not_found(m: impl Into<String>) -> AppError {
        AppError::new(404, m, "")
    }
    pub fn internal(m: impl Into<String>) -> AppError {
        AppError::new(500, m, "")
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> AppError {
        AppError::internal(format!("Eroare de fișier: {}", e))
    }
}
