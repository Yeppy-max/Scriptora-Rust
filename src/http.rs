//! HTTP/1.1 minimal, fără dependențe: citirea cererilor, scrierea răspunsurilor (inclusiv fișiere cu Range) și multipart/form-data.
use crate::json::{self, Json};
use crate::util::{find_sub, percent_decode};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

pub const MAX_BODY: usize = 600 * 1024 * 1024;

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn q(&self, k: &str) -> Option<&str> {
        self.query.iter().find(|kv| kv.0 == k).map(|kv| kv.1.as_str())
    }
    pub fn header(&self, k: &str) -> Option<&str> {
        let kl = k.to_lowercase();
        self.headers.iter().find(|kv| kv.0 == kl).map(|kv| kv.1.as_str())
    }
    /// Corpul ca obiect JSON; orice altceva (gol, invalid, nu-obiect) devine `{}` (ca `get_json(silent=True) or {}`).
    pub fn json(&self) -> Json {
        match std::str::from_utf8(&self.body) {
            Ok(s) => match json::parse(s) {
                Ok(j) if j.is_obj() => j,
                _ => Json::obj(),
            },
            Err(_) => Json::obj(),
        }
    }
}

pub enum Body {
    Bytes(Vec<u8>),
    File { path: PathBuf, start: u64, len: u64 },
}

pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Body,
}

impl Response {
    pub fn new(status: u16, content_type: &str, body: Vec<u8>) -> Response {
        Response { status, headers: vec![("Content-Type".to_string(), content_type.to_string())], body: Body::Bytes(body) }
    }
    pub fn json(status: u16, j: &Json) -> Response {
        Response::new(status, "application/json", j.dump().into_bytes())
    }
    pub fn header(mut self, k: &str, v: &str) -> Response {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        206 => "Partial Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        413 => "Payload Too Large",
        416 => "Range Not Satisfiable",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        504 => "Gateway Timeout",
        _ => "OK",
    }
}

fn parse_target(target: &str) -> (String, Vec<(String, String)>) {
    let (p, q) = match target.find('?') {
        Some(i) => (&target[..i], &target[i + 1..]),
        None => (target, ""),
    };
    let mut query: Vec<(String, String)> = Vec::new();
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = match pair.find('=') {
            Some(i) => (&pair[..i], &pair[i + 1..]),
            None => (pair, ""),
        };
        query.push((percent_decode(k, true), percent_decode(v, true)));
    }
    (percent_decode(p, false), query)
}

pub fn read_request(stream: &mut TcpStream, max_body: impl Fn(&str, &str) -> usize) -> Result<Request, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    let mut buf: Vec<u8> = Vec::new();
    let mut tmp = [0u8; 16384];
    let head_end = loop {
        if let Some(p) = find_sub(&buf, b"\r\n\r\n") {
            break p;
        }
        if buf.len() > 65536 {
            return Err("antet prea mare".to_string());
        }
        let n = stream.read(&mut tmp).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("conexiune închisă".to_string());
        }
        buf.extend_from_slice(&tmp[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut it = first.split_whitespace();
    let method = it.next().unwrap_or("").to_uppercase();
    let target = it.next().unwrap_or("/").to_string();
    let mut headers: Vec<(String, String)> = Vec::new();
    for l in lines {
        if let Some(i) = l.find(':') {
            headers.push((l[..i].trim().to_lowercase(), l[i + 1..].trim().to_string()));
        }
    }
    let (path, query) = parse_target(&target);
    let clen: usize = headers.iter().find(|h| h.0 == "content-length").and_then(|h| h.1.parse::<usize>().ok()).unwrap_or(0);
    let key = headers.iter().find(|h| h.0 == "x-scriptora-pin").map(|h| h.1.as_str()).unwrap_or("");
    if clen > 0 && clen > max_body(&path, key) {
        return Err("corp prea mare".to_string());
    }
    if headers.iter().any(|h| h.0 == "expect" && h.1.to_lowercase().contains("100-continue")) {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let mut body: Vec<u8> = buf[head_end + 4..].to_vec();
    while body.len() < clen {
        let n = stream.read(&mut tmp).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("corp incomplet".to_string());
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(clen);
    Ok(Request { method, path, query, headers, body })
}

pub fn write_response(stream: &mut TcpStream, r: &Response) -> io::Result<()> {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
    let len: u64 = match &r.body {
        Body::Bytes(b) => b.len() as u64,
        Body::File { len, .. } => *len,
    };
    let mut head = format!("HTTP/1.1 {} {}\r\n", r.status, reason(r.status));
    for (k, v) in &r.headers {
        head.push_str(&format!("{}: {}\r\n", k, v));
    }
    head.push_str(&format!("Content-Length: {}\r\nConnection: close\r\n\r\n", len));
    stream.write_all(head.as_bytes())?;
    match &r.body {
        Body::Bytes(b) => stream.write_all(b)?,
        Body::File { path, start, len } => {
            let mut f = File::open(path)?;
            f.seek(SeekFrom::Start(*start))?;
            let mut left = *len;
            let mut buf = vec![0u8; 64 * 1024];
            while left > 0 {
                let want = std::cmp::min(left, buf.len() as u64) as usize;
                let n = f.read(&mut buf[..want])?;
                if n == 0 {
                    break;
                }
                stream.write_all(&buf[..n])?;
                left -= n as u64;
            }
        }
    }
    stream.flush()
}

pub struct Part {
    pub name: String,
    pub filename: Option<String>,
    pub data: Vec<u8>,
}

fn disp_param(line: &str, key: &str) -> Option<String> {
    let pat = format!("{}=\"", key);
    let mut from = 0usize;
    while let Some(p) = line[from..].find(&pat) {
        let abs = from + p;
        let prev_ok = abs == 0 || {
            let c = line.as_bytes()[abs - 1];
            c == b' ' || c == b';'
        };
        if prev_ok {
            let rest = &line[abs + pat.len()..];
            return rest.find('"').map(|e| rest[..e].to_string());
        }
        from = abs + pat.len();
    }
    None
}

pub fn parse_multipart(content_type: &str, body: &[u8]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let boundary = match content_type.split(';').map(|s| s.trim()).find_map(|s| s.strip_prefix("boundary=")) {
        Some(b) => b.trim_matches('"').to_string(),
        None => return parts,
    };
    let delim = format!("--{}", boundary).into_bytes();
    let next = format!("\r\n--{}", boundary).into_bytes();
    let mut pos = match find_sub(body, &delim) {
        Some(p) => p + delim.len(),
        None => return parts,
    };
    loop {
        if body[pos..].starts_with(b"\r\n") {
            pos += 2;
        } else {
            break;
        }
        let hend = match find_sub(&body[pos..], b"\r\n\r\n") {
            Some(p) => pos + p,
            None => break,
        };
        let head = String::from_utf8_lossy(&body[pos..hend]).to_string();
        let dstart = hend + 4;
        let dend = match find_sub(&body[dstart..], &next) {
            Some(p) => dstart + p,
            None => break,
        };
        let mut name = String::new();
        let mut filename: Option<String> = None;
        for line in head.lines() {
            if line.to_lowercase().starts_with("content-disposition") {
                name = disp_param(line, "name").unwrap_or_default();
                filename = disp_param(line, "filename");
            }
        }
        parts.push(Part { name, filename, data: body[dstart..dend].to_vec() });
        pos = dend + next.len();
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_ok() {
        let body = b"--XX\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a b.xml\"\r\nContent-Type: text/xml\r\n\r\n<x>\r\n1</x>\r\n--XX--\r\n";
        let parts = parse_multipart("multipart/form-data; boundary=XX", body);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "file");
        assert_eq!(parts[0].filename.as_deref(), Some("a b.xml"));
        assert_eq!(parts[0].data, b"<x>\r\n1</x>".to_vec());
    }
    #[test]
    fn target() {
        let (p, q) = parse_target("/api/lookup?q=ps%2023%201&x=a+b");
        assert_eq!(p, "/api/lookup");
        assert_eq!(q[0], ("q".to_string(), "ps 23 1".to_string()));
        assert_eq!(q[1], ("x".to_string(), "a b".to_string()));
    }
}
