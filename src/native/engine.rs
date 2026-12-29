//! Motorul, folosit direct din același program: aceleași rute ca prin rețea, fără rețea.
use crate::api::{self, Out};
use crate::http::Request;
use crate::json::Json;
use crate::state::App;
use std::sync::Arc;

#[derive(Clone)]
pub struct Eng(pub Arc<App>);
impl Eng {
    fn call(&self, method: &str, path: &str, q: &[(&str, &str)], body: Vec<u8>) -> Json {
        let r = Request { method: method.into(), path: path.into(), query: q.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), headers: Vec::new(), body };
        match api::route(&self.0, &r, false) {
            Ok(Out::Json(j)) => j,
            Ok(_) => Json::Null,
            Err(e) => jobj! { "ok" => false, "type" => "error", "error" => e.msg.clone(), "msg" => e.msg },
        }
    }
    pub fn get(&self, path: &str, q: &[(&str, &str)]) -> Json {
        self.call("GET", path, q, Vec::new())
    }
    pub fn post(&self, path: &str, body: &Json) -> Json {
        self.call("POST", path, &[], body.dump().into_bytes())
    }
    pub fn lookup(&self, s: &str) -> Json {
        self.get("/api/lookup", &[("q", s)])
    }
    /// Datele păstrate de panou: cântări, programe.
    pub fn store(&self, name: &str) -> Json {
        self.get(&format!("/api/store/{}", name), &[]).get("data").cloned().unwrap_or(Json::Null)
    }
    pub fn save(&self, name: &str, data: &Json) -> Result<(), String> {
        let f = self.0.lock().store_file(name);
        crate::storage::write_json(&f, data).map_err(|e| e.to_string())
    }
    pub fn media(&self) -> Vec<String> {
        self.get("/api/media", &[]).as_arr().map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default()
    }
}
