//! Fișiere statice ale interfeței web (opțional, pentru rularea în browser) și fundaluri media cu suport `Range` (derulare în video).
use crate::http::{Body, Response};
use crate::util::mime_for;
use std::fs;
use std::path::{Path, PathBuf};

/// Îmbină o cale relativă la un folder, refuzând orice încercare de a ieși din el.
pub fn safe_join(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut p = base.to_path_buf();
    for comp in rel.split('/') {
        if comp.is_empty() || comp == "." || comp == ".." || comp.contains('\\') || comp.contains(':') || comp.contains('\0') {
            return None;
        }
        p.push(comp);
    }
    Some(p)
}

fn err_resp(status: u16, msg: &str) -> Response {
    Response::json(status, &jobj! { "ok" => false, "error" => msg })
}

fn file_response(path: &Path, extra: &[(&str, String)], status: u16, start: u64, len: u64) -> Response {
    let mut r = Response { status, headers: vec![("Content-Type".to_string(), mime_for(path).to_string())], body: Body::File { path: path.to_path_buf(), start, len } };
    for (k, v) in extra {
        r.headers.push((k.to_string(), v.clone()));
    }
    r
}

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
pub fn embedded(name: &str) -> Option<&'static [u8]> {
    FILES.iter().find(|f| f.0 == name).map(|f| f.1)
}

/// Un fișier de pe disc, mereu în ultima lui variantă.
pub fn plain(p: &Path) -> Response {
    let len = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    file_response(p, &[("Cache-Control", "no-cache".to_string())], 200, 0, len)
}

/// Pagini și resurse ale interfeței: din folderul dat (dezvoltare) sau din executabil.
pub fn page(frontend: Option<&Path>, rel: &str) -> Response {
    if let Some(dir) = frontend {
        if let Some(p) = safe_join(dir, rel).filter(|p| p.is_file()) {
            return plain(&p);
        }
    } else if let Some((name, data)) = FILES.iter().find(|f| f.0 == rel) {
        return Response::new(200, mime_for(Path::new(name)), data.to_vec()).header("Cache-Control", "no-cache");
    }
    err_resp(404, "Resursa interfeței lipsește.")
}

fn parse_range(h: &str, size: u64) -> Option<(u64, u64)> {
    let spec = h.trim().strip_prefix("bytes=")?;
    let first = spec.split(',').next()?.trim();
    let (a, b) = first.split_once('-')?;
    if a.is_empty() {
        let n: u64 = b.parse().ok()?;
        if n == 0 || size == 0 {
            return None;
        }
        let n = n.min(size);
        return Some((size - n, size - 1));
    }
    let start: u64 = a.parse().ok()?;
    let end: u64 = if b.is_empty() { size.saturating_sub(1) } else { b.parse().ok()? };
    if start >= size || start > end {
        return None;
    }
    Some((start, end.min(size - 1)))
}

/// /media/<nume>: fundaluri încărcate; suportă `Range`.
pub fn media_file(media: &Path, range: Option<&str>, name: &str) -> Response {
    let p = match safe_join(media, name) {
        Some(p) if p.is_file() => p,
        _ => return err_resp(404, "Fișierul nu există."),
    };
    let size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    let accept = ("Accept-Ranges", "bytes".to_string());
    if let Some(h) = range {
        return match parse_range(h, size) {
            Some((s, e)) => file_response(&p, &[accept, ("Content-Range", format!("bytes {}-{}/{}", s, e, size))], 206, s, e - s + 1),
            None => Response::new(416, "text/plain; charset=utf-8", Vec::new()).header("Content-Range", &format!("bytes */{}", size)),
        };
    }
    file_response(&p, &[accept], 200, 0, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(parse_range("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(parse_range("bytes=90-", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=-10", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=100-", 100), None);
    }
    #[test]
    fn join() {
        let base = Path::new("/x");
        assert!(safe_join(base, "../etc/passwd").is_none());
        assert!(safe_join(base, "c:evil").is_none());
        assert!(safe_join(base, "css/app.css").is_some());
    }
}
