//! JSON minimal, fără dependențe: tip, parser și serializare compactă. Cheile obiectelor își păstrează ordinea de inserare.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl From<&str> for Json {
    fn from(s: &str) -> Json {
        Json::Str(s.to_string())
    }
}
impl From<String> for Json {
    fn from(s: String) -> Json {
        Json::Str(s)
    }
}
impl From<bool> for Json {
    fn from(b: bool) -> Json {
        Json::Bool(b)
    }
}
impl From<i32> for Json {
    fn from(n: i32) -> Json {
        Json::Num(n as f64)
    }
}
impl From<i64> for Json {
    fn from(n: i64) -> Json {
        Json::Num(n as f64)
    }
}
impl From<u32> for Json {
    fn from(n: u32) -> Json {
        Json::Num(n as f64)
    }
}
impl From<u64> for Json {
    fn from(n: u64) -> Json {
        Json::Num(n as f64)
    }
}
impl From<usize> for Json {
    fn from(n: usize) -> Json {
        Json::Num(n as f64)
    }
}
impl From<f64> for Json {
    fn from(n: f64) -> Json {
        Json::Num(n)
    }
}
impl From<Vec<Json>> for Json {
    fn from(v: Vec<Json>) -> Json {
        Json::Arr(v)
    }
}
impl From<Option<String>> for Json {
    fn from(o: Option<String>) -> Json {
        match o {
            Some(s) => Json::Str(s),
            None => Json::Null,
        }
    }
}

/// Construiește un obiect JSON: `jobj!{"a" => 1, "b" => "x"}`.
#[macro_export]
macro_rules! jobj {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut o = $crate::json::Json::Obj(Vec::new());
        $( o.set($k, $crate::json::Json::from($v)); )*
        o
    }};
}

impl Json {
    pub fn obj() -> Json {
        Json::Obj(Vec::new())
    }
    pub fn arr() -> Json {
        Json::Arr(Vec::new())
    }
    pub fn set(&mut self, key: &str, val: Json) {
        if let Json::Obj(v) = self {
            for kv in v.iter_mut() {
                if kv.0 == key {
                    kv.1 = val;
                    return;
                }
            }
            v.push((key.to_string(), val));
        }
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(v) = self {
            v.iter().find(|kv| kv.0 == key).map(|kv| &kv.1)
        } else {
            None
        }
    }
    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    pub fn remove(&mut self, key: &str) {
        if let Json::Obj(v) = self {
            v.retain(|kv| kv.0 != key);
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) if n.fract() == 0.0 && n.abs() < 9.0e15 => Some(*n as i64),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Arr(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_obj(&self) -> Option<&Vec<(String, Json)>> {
        match self {
            Json::Obj(v) => Some(v),
            _ => None,
        }
    }
    pub fn is_obj(&self) -> bool {
        matches!(self, Json::Obj(_))
    }
    /// Valoare text a cheii sau `default`.
    pub fn str_or(&self, key: &str, default: &str) -> String {
        match self.get(key) {
            Some(Json::Str(s)) => s.clone(),
            _ => default.to_string(),
        }
    }
    /// Adevăr în sens Python (`bool(x)`).
    pub fn truthy(&self) -> bool {
        match self {
            Json::Null => false,
            Json::Bool(b) => *b,
            Json::Num(n) => *n != 0.0,
            Json::Str(s) => !s.is_empty(),
            Json::Arr(v) => !v.is_empty(),
            Json::Obj(v) => !v.is_empty(),
        }
    }
    pub fn dump(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }
    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if n.is_finite() && n.fract() == 0.0 && n.abs() < 1.0e15 {
                    out.push_str(&format!("{}", *n as i64));
                } else if n.is_finite() {
                    out.push_str(&format!("{}", n));
                } else {
                    out.push_str("null");
                }
            }
            Json::Str(s) => write_str(s, out),
            Json::Arr(v) => {
                out.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    x.write(out);
                }
                out.push(']');
            }
            Json::Obj(v) => {
                out.push('{');
                for (i, kv) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_str(&kv.0, out);
                    out.push(':');
                    kv.1.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Parsează un text JSON. Eroarea este un mesaj scurt.
pub fn parse(s: &str) -> Result<Json, String> {
    let mut p = Parser { c: s.chars().collect(), i: 0 };
    p.ws();
    let v = p.val(0)?;
    p.ws();
    if p.i != p.c.len() {
        return Err("text în plus după valoarea JSON".to_string());
    }
    Ok(v)
}

struct Parser {
    c: Vec<char>,
    i: usize,
}

impl Parser {
    fn ws(&mut self) {
        while self.i < self.c.len() && matches!(self.c[self.i], ' ' | '\t' | '\n' | '\r') {
            self.i += 1;
        }
    }
    fn val(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 64 {
            return Err("imbricare prea adâncă".to_string());
        }
        match self.c.get(self.i).copied() {
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('"') => Ok(Json::Str(self.string()?)),
            Some('t') => self.lit("true", Json::Bool(true)),
            Some('f') => self.lit("false", Json::Bool(false)),
            Some('n') => self.lit("null", Json::Null),
            Some(_) => self.number(),
            None => Err("sfârșit neașteptat".to_string()),
        }
    }
    fn lit(&mut self, word: &str, v: Json) -> Result<Json, String> {
        let w: Vec<char> = word.chars().collect();
        if self.c.len() >= self.i + w.len() && self.c[self.i..self.i + w.len()] == w[..] {
            self.i += w.len();
            Ok(v)
        } else {
            Err("literal invalid".to_string())
        }
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        while self.i < self.c.len() && matches!(self.c[self.i], '0'..='9' | '-' | '+' | '.' | 'e' | 'E') {
            self.i += 1;
        }
        let t: String = self.c[start..self.i].iter().collect();
        t.parse::<f64>().map(Json::Num).map_err(|_| "număr invalid".to_string())
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.c.len() {
            return Err("escape \\u incomplet".to_string());
        }
        let t: String = self.c[self.i..self.i + 4].iter().collect();
        self.i += 4;
        u32::from_str_radix(&t, 16).map_err(|_| "escape \\u invalid".to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; // "
        let mut out = String::new();
        loop {
            let c = match self.c.get(self.i).copied() {
                Some(c) => c,
                None => return Err("șir neterminat".to_string()),
            };
            self.i += 1;
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = match self.c.get(self.i).copied() {
                        Some(e) => e,
                        None => return Err("escape incomplet".to_string()),
                    };
                    self.i += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) && self.c.get(self.i) == Some(&'\\') && self.c.get(self.i + 1) == Some(&'u') {
                                self.i += 2;
                                let lo = self.hex4()?;
                                cp = 0x10000 + ((cp - 0xD800) << 10) + (lo.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err("escape necunoscut".to_string()),
                    }
                }
                c => out.push(c),
            }
        }
    }
    fn array(&mut self, depth: usize) -> Result<Json, String> {
        self.i += 1; // [
        let mut v = Vec::new();
        self.ws();
        if self.c.get(self.i) == Some(&']') {
            self.i += 1;
            return Ok(Json::Arr(v));
        }
        loop {
            self.ws();
            v.push(self.val(depth + 1)?);
            self.ws();
            match self.c.get(self.i).copied() {
                Some(',') => self.i += 1,
                Some(']') => {
                    self.i += 1;
                    return Ok(Json::Arr(v));
                }
                _ => return Err("așteptam , sau ]".to_string()),
            }
        }
    }
    fn object(&mut self, depth: usize) -> Result<Json, String> {
        self.i += 1; // {
        let mut o = Json::obj();
        self.ws();
        if self.c.get(self.i) == Some(&'}') {
            self.i += 1;
            return Ok(o);
        }
        loop {
            self.ws();
            if self.c.get(self.i) != Some(&'"') {
                return Err("așteptam o cheie".to_string());
            }
            let k = self.string()?;
            self.ws();
            if self.c.get(self.i) != Some(&':') {
                return Err("așteptam :".to_string());
            }
            self.i += 1;
            self.ws();
            let v = self.val(depth + 1)?;
            o.set(&k, v);
            self.ws();
            match self.c.get(self.i).copied() {
                Some(',') => self.i += 1,
                Some('}') => {
                    self.i += 1;
                    return Ok(o);
                }
                _ => return Err("așteptam , sau }".to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let src = r#"{"a":1,"b":[true,null,"x\n\u00e9\ud83d\ude00"],"c":{"d":2.5}}"#;
        let v = parse(src).unwrap();
        assert_eq!(v.get("a").and_then(|x| x.as_i64()), Some(1));
        assert_eq!(v.get("b").and_then(|x| x.as_arr()).map(|a| a.len()), Some(3));
        let again = parse(&v.dump()).unwrap();
        assert_eq!(v, again);
    }
    #[test]
    fn order_and_set() {
        let mut o = Json::obj();
        o.set("z", Json::from(1));
        o.set("a", Json::from("x"));
        o.set("z", Json::from(2));
        assert_eq!(o.dump(), r#"{"z":2,"a":"x"}"#);
    }
    #[test]
    fn invalid() {
        assert!(parse("{").is_err());
        assert!(parse("[1,]").is_err());
        assert!(parse("{} x").is_err());
    }
}
