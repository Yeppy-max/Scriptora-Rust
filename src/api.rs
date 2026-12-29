//! Rutele API: același contract ca motorul TypeScript (docs/api.md), verificat de aceleași teste (tests/test_api.py).
use std::sync::Arc;

use crate::bible::index::{search, Hit};
use crate::bible::smart::SmartHit;
use crate::bible::{code, index_of_code, name, parse_ref, Bible};
use crate::errors::{AppError, Res};
use crate::files::safe_join;
use crate::http::{parse_multipart, Part, Request};
use crate::json::Json;
use crate::library;
use crate::phones::Phone;
use crate::state::{App, HistItem, Inner, Ref, Who, STORES};
use crate::storage;
use crate::util::{clamp_chars, secure_filename};

pub enum Out {
    Json(Json),
    Sse(Who),
}

/// Ecranul cerut pentru proiecție, dacă panoul l-a putut afla.
fn rect(b: &Json) -> crate::window::Rect {
    let n = |k: &str| b.get(k).and_then(|v| v.as_i64()).filter(|v| v.abs() < 100_000);
    Some((n("x")?, n("y")?, n("w").filter(|v| *v > 0)?, n("h").filter(|v| *v > 0)?))
}
fn terr(m: impl Into<String>) -> Json {
    jobj! { "type" => "error", "msg" => m.into() }
}
fn ok() -> Json {
    jobj! { "ok" => true }
}

fn chapter_payload(b: &Bible, book: usize, ch: i64, v: Option<i64>, to: Option<i64>) -> Json {
    let nm = name(book);
    let chs = match b.books.get(&book) {
        Some(c) => c,
        None => return terr(format!("Cartea {} nu există în fișierul încărcat.", nm)),
    };
    let vs = match u32::try_from(ch).ok().and_then(|c| chs.get(&c)).filter(|vs| !vs.is_empty()) {
        Some(vs) => vs,
        None => return terr(format!("{} nu are capitolul {}.", nm, ch)),
    };
    let (min, max) = (*vs.keys().next().unwrap() as i64, *vs.keys().next_back().unwrap() as i64);
    let target = match v {
        None => min,
        Some(-1) => max,
        Some(n) => n,
    };
    if !u32::try_from(target).map(|t| vs.contains_key(&t)).unwrap_or(false) {
        return terr(format!("{} {}:{} nu există.", nm, ch, target));
    }
    let list: Vec<Json> = vs.iter().map(|(n, t)| Json::Arr(vec![Json::from(*n), Json::from(&**t)])).collect();
    let nch = chs.keys().next_back().copied().unwrap_or(0);
    let mut o = jobj! { "type" => "ref", "book" => code(book), "bookName" => nm, "chapter" => ch, "nch" => nch, "verse" => target, "verses" => list };
    if let Some(t) = to.map(|t| t.min(max)).filter(|t| *t > target) {
        o.set("to", Json::from(t));
    }
    o
}
fn hits_json(hs: &[Hit]) -> Json {
    let one = |h: &Hit| {
        let spans: Vec<Json> = h.spans.iter().map(|s| Json::Arr(vec![Json::from(s.0), Json::from(s.1)])).collect();
        jobj! { "book" => code(h.book), "bookName" => name(h.book), "chapter" => h.ch, "verse" => h.v, "text" => &*h.text, "spans" => spans }
    };
    Json::Arr(hs.iter().map(one).collect())
}
fn smart_json(b: &Bible, hs: &[SmartHit]) -> Json {
    let one = |h: &SmartHit| {
        let e = &b.index[h.i];
        jobj! { "book" => code(e.book), "bookName" => name(e.book), "chapter" => e.ch, "verse" => e.v, "text" => &*e.text, "spans" => Json::arr(), "score" => h.score }
    };
    Json::Arr(hs.iter().map(one).collect())
}
fn lookup(bible: Option<Arc<Bible>>, q: &str) -> Json {
    let q = q.trim();
    if q.is_empty() {
        return terr("Introdu o referință sau cuvinte cheie.");
    }
    let b = match bible {
        Some(b) => b,
        None => return terr("Nu este instalată nicio Biblie. Importă una din Setări → Biblie."),
    };
    if let Some(r) = parse_ref(q) {
        return chapter_payload(&b, r.book, r.chapter, r.verse, r.to);
    }
    let exact = search(&b, q, "bible", false, false, false, 60);
    if !exact.is_empty() {
        return jobj! { "type" => "search", "results" => hits_json(&exact) };
    }
    let near = b.smart().quote(q, 20); // niciun verset nu conține toate cuvintele: caută citatul aproximativ
    if near.is_empty() {
        return terr(format!("Nicio potrivire pentru „{}”.", q));
    }
    jobj! { "type" => "smart", "results" => smart_json(&b, &near) }
}
fn layouts(st: &Inner) -> Json {
    jobj! { "ok" => true, "layouts" => st.brief() }
}
fn file_part(req: &Request) -> Option<Part> {
    parse_multipart(req.header("content-type").unwrap_or(""), &req.body).into_iter().find(|p| p.name == "file" && p.filename.as_deref().map(|f| !f.is_empty()).unwrap_or(false))
}
fn history(st: &Inner) -> Json {
    let one = |h: &HistItem| {
        let mut o = jobj! { "label" => h.label.clone(), "text" => h.text.clone() };
        if h.is_text {
            o.set("kind", Json::from("text"));
        }
        if let Some(r) = &h.rf {
            o.set("ref", r.to_json());
        }
        o
    };
    jobj! { "ok" => true, "items" => Json::Arr(st.history.iter().map(one).collect()) }
}

pub fn route(app: &Arc<App>, req: &Request, remote: bool) -> Res<Out> {
    let (m, p) = (req.method.as_str(), req.path.as_str());
    let r = if remote { lan_route(app, req, m, p) } else { local(app, req, m, p) };
    r.unwrap_or_else(|| {
        let other = if m == "GET" { "POST" } else { "GET" };
        let exists = if remote { matches!(p, "/api/info" | "/api/state" | "/api/events" | "/api/plugins" | "/api/follow" | "/api/lookup" | "/api/remote" | "/api/me" | "/api/pair" | "/api/plugins/call" | "/api/plugins/live") } else { known(p, other) };
        Err(if exists { AppError::new(405, "Metodă nepermisă.", "") } else { AppError::not_found("Nu există.") })
    })
}
/// Rutele cu o singură metodă, pentru a răspunde 405 în loc de 404.
fn known(p: &str, method: &str) -> bool {
    const GET: &[&str] = &["info", "events", "lookup", "chapter", "books", "search", "smart", "related", "bible/library", "media", "plugins", "phones"];
    const POST: &[&str] = &["bible/stage", "bible/commit", "bible/cancel", "bible/activate", "bible/remove", "history/clear", "layouts/overwrite", "layouts/rename", "layouts/delete", "layouts/apply", "upload", "media/remove", "window", "raise", "quit", "plugins/install", "plugins/enable", "plugins/remove", "plugins/safe", "plugins/ok", "plugins/reply", "plugins/push", "plugins/live", "phones/set", "phones/remove", "phones/auto"];
    p.strip_prefix("/api/").map(|r| if method == "GET" { GET.contains(&r) } else { POST.contains(&r) }).unwrap_or(false)
}

fn lan_route(app: &Arc<App>, req: &Request, m: &str, p: &str) -> Option<Res<Out>> {
    let pin = || app.lan.auth(app, req.header("x-scriptora-pin").unwrap_or(""));
    let act = |p: &Option<Phone>| if p.as_ref().map(|p| p.view).unwrap_or(false) { Err(AppError::new(403, "Acest telefon poate doar să privească.", "view")) } else { Ok(()) };
    let plug = req.q("id").unwrap_or("").to_string();
    Some(match (m, p) {
        ("GET", "/api/info") => {
            let st = app.lock();
            Ok(Out::Json(jobj! { "app" => "Scriptora", "version" => crate::VERSION, "name" => st.bible.as_ref().map(|b| b.name.clone()).unwrap_or_default(), "hasBible" => st.bible.is_some() }))
        }
        ("GET", "/api/state") => Ok(Out::Json(app.lock().payload(true))),
        ("GET", "/api/events") => {
            let k = req.q("pin").filter(|k| !k.is_empty()).and_then(|k| app.lan.auth(app, k).ok());
            Ok(Out::Sse(Who { lan: true, panel: false, live: false, trusted: k.is_some(), phone: k.flatten().map(|p| p.id) }))
        }
        ("GET", "/api/me") => pin().map(|p| Out::Json(jobj! { "ok" => true, "version" => crate::VERSION, "phone" => Phone::brief(p.as_ref()) })),
        ("POST", "/api/pair") => pin().and_then(|p| {
            let (j, mut st) = (req.json(), app.lock());
            Ok(Out::Json(match p {
                Some(p) => {
                    let name = st.phones.change(&p.id, &jobj! { "name" => j.get("name").cloned().unwrap_or(Json::Null) })?;
                    jobj! { "ok" => true, "id" => p.id, "name" => name }
                }
                None => st.phones.pair(&j.str_or("name", "")),
            }))
        }),
        ("POST", "/api/plugins/call") => pin().and_then(|p| {
            let (rid, rx) = app.lock().call(&plug, req.json().get("data").cloned().unwrap_or(Json::Null), p.as_ref())?;
            let r = rx.recv_timeout(std::time::Duration::from_secs(10));
            app.lock().end_call(&rid);
            match r {
                Ok(Ok(data)) => Ok(Out::Json(jobj! { "ok" => true, "data" => data })),
                Ok(Err(m)) => Err(AppError::new(400, clamp_chars(&m, 500), "plugin")),
                Err(_) => Err(AppError::new(504, "Panoul de pe calculator nu a răspuns la timp.", "")),
            }
        }),
        ("POST", "/api/plugins/live") => pin().and_then(|p| {
            act(&p)?;
            let n = app.lock().to_live(&plug, req.json().get("data").cloned().unwrap_or(Json::Null), p.as_ref(), true)?;
            Ok(Out::Json(jobj! { "ok" => true, "sent" => n }))
        }),
        ("GET", "/api/plugins") => Ok(Out::Json(app.lock().plugins.payload(true))),
        ("GET", "/api/follow") => {
            let mut st = app.lock();
            let base = st.payload(true);
            let b = req.q("bible").map(|x| x.to_string()).and_then(|id| library::bible_by_id(&mut st, &id));
            let t = b.zip(st.content.rf.clone()).and_then(|(b, r)| b.verses(index_of_code(&r.book)?, r.chapter, r.verse, r.to, true));
            let bibles: Vec<Json> = library::read_library(&st).bibles.iter().map(|b| jobj! { "id" => b.id.clone(), "name" => b.name.clone() }).collect();
            Ok(Out::Json(jobj! { "ok" => true, "visible" => st.content.visible, "label" => st.content.label.clone(), "text" => t.unwrap_or_else(|| base.str_or("text", "")), "bibles" => bibles }))
        }
        ("GET", "/api/lookup") => pin().map(|_| {
            let b = app.lock().bible.clone();
            Out::Json(lookup(b, req.q("q").unwrap_or("")))
        }),
        ("POST", "/api/remote") => pin().and_then(|p| {
            act(&p)?;
            let j = req.json();
            let cmd = j.str_or("cmd", "");
            if !["next", "prev", "hide", "show", "read", "mask", "black", "clock"].contains(&cmd.as_str()) {
                return Err(AppError::bad("Comandă necunoscută."));
            }
            let mut o = jobj! { "cmd" => cmd };
            if let Some(r) = Ref::from_json(j.get("ref")) {
                o.set("ref", r.to_json());
            }
            if app.lock().command(&o) == 0 {
                return Err(AppError::new(409, "Panoul de control nu este deschis pe calculator.", ""));
            }
            Ok(Out::Json(ok()))
        }),
        _ => return None,
    })
}

fn local(app: &Arc<App>, req: &Request, m: &str, p: &str) -> Option<Res<Out>> {
    let b = if m == "POST" { req.json() } else { Json::Null };
    let id = b.str_or("id", "");
    let j = |x: Json| Some(Ok(Out::Json(x)));
    let done = |r: Res<Json>| Some(r.map(Out::Json));
    let int = |k: &str| req.q(k).and_then(|x| x.trim().parse::<i64>().ok());
    if let Some(name) = p.strip_prefix("/api/store/").and_then(|n| STORES.iter().find(|s| **s == n)) {
        let file = app.lock().store_file(name);
        return match m {
            "GET" => j(jobj! { "ok" => true, "data" => storage::read_json(&file).unwrap_or(Json::Null) }),
            "POST" if req.body.len() > 64 * 1024 * 1024 => Some(Err(AppError::new(413, "Prea multe date.", ""))),
            "POST" => done(match b.get("data") {
                Some(d) => storage::write_json(&file, d).map(|_| ok()).map_err(AppError::from),
                None => Err(AppError::bad("Lipsesc datele.")),
            }),
            _ => None,
        };
    }
    match (m, p) {
        ("GET", "/api/info") => {
            let st = app.lock();
            let bb = st.bible.as_ref();
            j(jobj! {
                "app" => "Scriptora", "engine" => "rust", "version" => crate::VERSION, "name" => bb.map(|x| x.name.clone()).unwrap_or_default(), "books" => bb.map(|x| x.books.len()).unwrap_or(0),
                "verses" => bb.map(|x| x.index.len()).unwrap_or(0), "hasBible" => bb.is_some(), "clients" => st.clients.len(), "live" => st.live_count(), "dataDir" => st.paths.data.display().to_string(), "canWindow" => crate::window::available()
            })
        }
        ("GET", "/api/state") => j(app.lock().payload(false)),
        ("POST", "/api/state") => {
            let mut st = app.lock();
            st.update(&b);
            if let Some(s) = b.get("settings").filter(|s| s.is_obj()) {
                st.merge(s);
                st.save_soon();
            }
            st.broadcast();
            j(st.payload(false))
        }
        ("GET", "/api/events") => Some(Ok(Out::Sse(Who { panel: req.q("panel") == Some("1"), live: req.q("live") == Some("1"), ..Default::default() }))),

        // ---- Biblia: căutările rulează fără a bloca restul aplicației
        ("GET", "/api/lookup") => {
            let bb = app.lock().bible.clone();
            j(lookup(bb, req.q("q").unwrap_or("")))
        }
        ("GET", "/api/chapter") => {
            let bb = app.lock().bible.clone();
            let v = if req.q("verse").is_some() { int("verse") } else { Some(1) };
            j(match (req.q("book").filter(|b| !b.is_empty()), int("chapter"), v, bb) {
                (Some(bk), Some(c), Some(v), Some(bb)) => match index_of_code(bk) {
                    Some(i) => chapter_payload(&bb, i, c, Some(v), None),
                    None => terr("Cartea nu există."),
                },
                (Some(_), Some(_), Some(_), None) => terr("Nu este instalată nicio Biblie."),
                _ => terr("Cerere invalidă."),
            })
        }
        ("GET", "/api/books") => {
            let bb = app.lock().bible.clone();
            let one = |(i, chs): (&usize, &crate::bible::Chapters)| jobj! { "code" => code(*i), "name" => name(*i), "i" => *i, "chs" => chs.keys().map(|c| Json::from(*c)).collect::<Vec<Json>>() };
            j(Json::Arr(bb.iter().flat_map(|b| b.books.iter()).map(one).collect()))
        }
        ("GET", "/api/search") => {
            let bb = app.lock().bible.clone();
            let on = |k: &str| req.q(k) == Some("1");
            j(bb.map(|b| hits_json(&search(&b, req.q("q").unwrap_or("").trim(), req.q("range").unwrap_or("bible"), on("accent"), on("whole"), on("wild"), 200))).unwrap_or_else(Json::arr))
        }
        ("GET", "/api/smart") => {
            let bb = app.lock().bible.clone();
            j(bb.map(|b| smart_json(&b, &b.smart().quote(req.q("q").unwrap_or(""), 20))).unwrap_or_else(Json::arr))
        }
        ("GET", "/api/related") => {
            let bb = app.lock().bible.clone();
            let f = |b: &Arc<Bible>| {
                let (bk, c, v) = (index_of_code(req.q("book")?)?, int("chapter")?, int("verse")?);
                let i = b.index.iter().position(|e| e.book == bk && e.ch as i64 == c && e.v as i64 == v)?;
                Some(smart_json(b, &b.smart().related(i, &b.index[i].norm, 12)))
            };
            j(bb.as_ref().and_then(f).unwrap_or_else(Json::arr))
        }

        // ---- biblioteca
        ("GET", "/api/bible/library") => j(library::lib_payload(&app.lock())),
        ("POST", "/api/bible/stage") => done((|| {
            let part = file_part(req).ok_or_else(|| AppError::bad("Nu a fost trimis niciun fișier."))?;
            let mut st = app.lock();
            let (token, info) = library::stage_upload(&mut st, part.filename.as_deref().unwrap_or(""), &part.data)?;
            Ok(jobj! { "ok" => true, "token" => token, "info" => info, "hasBible" => st.bible.is_some() })
        })()),
        ("POST", "/api/bible/commit") => done((|| {
            let mut st = app.lock();
            let (e, already) = library::commit_staged(&mut st, &b.str_or("token", ""), b.get("activate").map(|x| x.truthy()).unwrap_or(false))?;
            let mut o = library::lib_payload(&st);
            o.set("entry", e.to_json());
            o.set("already", Json::Bool(already));
            Ok(o)
        })()),
        ("POST", "/api/bible/cancel") => {
            library::cancel_staged(&mut app.lock(), &b.str_or("token", ""));
            j(ok())
        }
        ("POST", "/api/bible/activate") => {
            let mut st = app.lock();
            done(library::activate_bible(&mut st, &id, true).map(|_| library::lib_payload(&st)))
        }
        ("POST", "/api/bible/remove") => {
            let mut st = app.lock();
            done(library::remove_bible(&mut st, &id).map(|_| library::lib_payload(&st)))
        }

        // ---- istoric și layouturi
        ("GET", "/api/history") => j(history(&app.lock())),
        ("POST", "/api/history") => {
            let h = HistItem { label: clamp_chars(&b.str_or("label", ""), 400), text: clamp_chars(&b.str_or("text", ""), 40_000), is_text: b.str_or("kind", "") == "text", rf: Ref::from_json(b.get("ref")) };
            if h.label.is_empty() && h.text.is_empty() {
                return Some(Err(AppError::bad("Intrare de istoric invalidă.")));
            }
            let mut st = app.lock();
            st.hist_push(h);
            j(history(&st))
        }
        ("POST", "/api/history/clear") => {
            let mut st = app.lock();
            st.history.clear();
            j(history(&st))
        }
        ("GET", "/api/layouts") => j(layouts(&app.lock())),
        ("POST", "/api/layouts") => {
            let mut st = app.lock();
            done(st.save_layout(b.get("name"), b.get("full").map(|x| x.truthy()).unwrap_or(false)).map(|id| {
                let mut o = layouts(&st);
                o.set("id", Json::from(id));
                o
            }))
        }
        ("POST", "/api/layouts/overwrite") | ("POST", "/api/layouts/rename") | ("POST", "/api/layouts/delete") => {
            let st = app.lock();
            let r = match p {
                "/api/layouts/overwrite" => st.overwrite_layout(&id),
                "/api/layouts/rename" => st.rename_layout(&id, &b.str_or("name", "")),
                _ => st.delete_layout(&id),
            };
            done(r.map(|_| layouts(&st)))
        }
        ("POST", "/api/layouts/apply") => done(app.lock().apply_layout(&id).map(|_| ok())),

        // ---- media
        ("GET", "/api/media") => {
            let dir = app.lock().paths.media.clone();
            let mut names: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
            names.sort();
            j(Json::Arr(names.into_iter().map(Json::from).collect()))
        }
        ("POST", "/api/upload") => done((|| {
            let part = file_part(req).ok_or_else(|| AppError::bad("Fișier invalid."))?;
            let name = secure_filename(part.filename.as_deref().unwrap_or(""));
            if name.is_empty() {
                return Err(AppError::bad("Fișier invalid."));
            }
            let dir = app.lock().paths.media.clone();
            std::fs::write(dir.join(&name), &part.data)?;
            Ok(jobj! { "ok" => true, "name" => name })
        })()),
        ("POST", "/api/media/remove") => done((|| {
            let dir = app.lock().paths.media.clone();
            let f = safe_join(&dir, &b.str_or("name", "")).filter(|f| f.is_file()).ok_or_else(|| AppError::not_found("Fișierul nu există."))?;
            std::fs::remove_file(f)?;
            Ok(ok())
        })()),

        // ---- pluginuri
        ("GET", "/api/plugins") => {
            let mut st = app.lock();
            st.plugins.scan();
            j(st.plugins.payload(false))
        }
        ("POST", "/api/plugins/install") | ("POST", "/api/plugins/enable") | ("POST", "/api/plugins/remove") | ("POST", "/api/plugins/safe") => done((|| {
            let mut st = app.lock();
            let on = |k: &str| b.get(k).map(|x| x.truthy()).unwrap_or(false);
            let mut new = None;
            match p {
                "/api/plugins/install" => new = Some(st.plugins.install(b.get("files"), b.get("enable") != Some(&Json::Bool(false)))?),
                "/api/plugins/enable" => st.plugins.set_enabled(&id, on("on"))?,
                "/api/plugins/remove" => st.plugins.remove(&id)?,
                _ => st.plugins.set_safe(on("on")),
            }
            st.plugins_changed();
            let mut o = st.plugins.payload(false);
            if let Some((id, updated)) = new {
                o.set("id", Json::from(id));
                o.set("updated", Json::Bool(updated));
            }
            drop(st);
            if p != "/api/plugins/install" {
                app.lan.check(app);
            }
            Ok(o)
        })()),
        ("POST", "/api/plugins/ok") => {
            app.lock().plugins.opened();
            j(ok())
        }
        ("POST", "/api/plugins/reply") => {
            let r = match b.get("error") {
                Some(Json::Str(e)) => Err(e.clone()),
                _ => Ok(b.get("data").cloned().unwrap_or(Json::Null)),
            };
            app.lock().reply(&b.str_or("rid", ""), r);
            j(ok())
        }
        ("POST", "/api/plugins/push") => done(app.lock().push(&id, b.get("data").cloned().unwrap_or(Json::Null), b.get("to").and_then(|t| t.as_str())).map(|n| jobj! { "ok" => true, "sent" => n })),
        ("POST", "/api/plugins/live") => done(app.lock().to_live(req.q("id").unwrap_or(""), b.get("data").cloned().unwrap_or(Json::Null), None, false).map(|n| jobj! { "ok" => true, "sent" => n })),
        ("GET", "/api/phones") => j(app.lock().phones_payload()),
        ("POST", "/api/phones/set") | ("POST", "/api/phones/remove") | ("POST", "/api/phones/auto") => done((|| {
            let mut st = app.lock();
            match p {
                "/api/phones/set" => drop(st.phones.change(&id, &b)?),
                "/api/phones/remove" => st.phones.remove(&id),
                _ => st.phones.set_auto(b.get("on").map(|x| x.truthy()).unwrap_or(false)),
            }
            if !id.is_empty() {
                st.drop_phone(&id);
            }
            Ok(st.phones_payload())
        })()),
        ("GET", "/api/plugins/data") | ("POST", "/api/plugins/data") => done((|| {
            let f = app.lock().plugins.data_file(req.q("id").unwrap_or(""))?;
            if m == "GET" {
                return Ok(jobj! { "ok" => true, "data" => storage::read_json(&f).unwrap_or(Json::Null) });
            }
            if req.body.len() > 16 * 1024 * 1024 {
                return Err(AppError::new(413, "Prea multe date.", ""));
            }
            storage::write_json(&f, b.get("data").ok_or_else(|| AppError::bad("Lipsesc datele."))?)?;
            Ok(ok())
        })()),

        // ---- profil, rețea, fereastra de proiecție
        ("GET", "/api/profile") => j(app.lock().export_profile()),
        ("POST", "/api/profile") => done(app.lock().import_profile(&b).map(|_| ok())),
        ("GET", "/api/lan") => j(app.lan.status(app)),
        ("POST", "/api/lan") => {
            if b.get("on").map(|x| x.truthy()).unwrap_or(false) {
                if let Err(e) = app.lan.start(app) {
                    return Some(Err(e));
                }
            } else {
                app.lan.stop(app);
            }
            j(app.lan.status(app))
        }
        // aplicația nativă, pornită a doua oară: fereastra deschisă vine în față
        ("POST", "/api/raise") => {
            let on = app.native.load(std::sync::atomic::Ordering::SeqCst);
            app.raise.store(on, std::sync::atomic::Ordering::SeqCst);
            app.poke();
            j(jobj! { "ok" => true, "native" => on })
        }
        // instalatorul înlocuiește programul: cel pornit salvează și se închide
        ("POST", "/api/quit") => {
            crate::STOP.store(true, std::sync::atomic::Ordering::SeqCst);
            app.poke();
            j(jobj! { "ok" => true })
        }
        // cu fereastra nativă deschisă, proiecția este tot cea nativă, oricine ar cere-o
        ("POST", "/api/window") if app.native.load(std::sync::atomic::Ordering::SeqCst) => {
            let (on, was) = (b.get("live").map(|x| x.truthy()).unwrap_or(false), app.lock().live_count() > 0);
            *app.ask_show.lock().unwrap_or_else(|e| e.into_inner()) = Some(on);
            app.poke();
            j(jobj! { "ok" => true, "live" => on, "closed" => was && !on })
        }
        ("POST", "/api/window") => done(crate::window::live(app, b.get("live").map(|x| x.truthy()).unwrap_or(false), rect(&b), b.get("full") != Some(&Json::Bool(false))).map(|closed| jobj! { "ok" => true, "live" => b.get("live").map(|x| x.truthy()).unwrap_or(false), "closed" => closed })),
        _ => None,
    }
}
