//! Include interfața web (../frontend) în executabil, ca aplicația să fie un singur fișier. Pe Windows adaugă pictograma și versiunea.
#[path = "res.rs"]
mod res;
use std::{env, fs, path::Path};

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
    let mut es: Vec<_> = fs::read_dir(dir).expect("lipsește folderul frontend/").flatten().map(|e| e.path()).collect();
    es.sort();
    for p in es {
        if p.is_dir() {
            walk(&p, base, out);
        } else {
            let rel = p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
            out.push((rel, fs::canonicalize(&p).unwrap().to_string_lossy().to_string()));
        }
    }
}

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    // lângă folderul rust/ sau, când rust/ e dat singur, chiar în el
    let base = ["../frontend", "frontend"].iter().map(|p| Path::new(&here).join(p)).find(|p| p.is_dir()).expect("lipsește folderul frontend/");
    println!("cargo:rerun-if-changed={}", base.display());
    let mut files = Vec::new();
    walk(&base, &base, &mut files);
    let mut s = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (rel, abs) in &files {
        println!("cargo:rerun-if-changed={}", abs);
        s.push_str(&format!("    ({:?}, include_bytes!({:?})),\n", rel, abs));
    }
    s.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("embedded.rs"), s).unwrap();
    // `droid`: suntem pe Android (sau în testul care îl simulează)
    println!("cargo:rustc-check-cfg=cfg(droid)");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") || env::var_os("CARGO_FEATURE_DROID").is_some() {
        println!("cargo:rustc-cfg=droid");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=res.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out = Path::new(&env::var("OUT_DIR").unwrap()).join("scriptora.res.o");
        fs::write(&out, res::object(&fs::read(Path::new(&here).join("assets/icon.ico")).unwrap(), &env::var("CARGO_PKG_VERSION").unwrap(), &env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default())).unwrap();
        println!("cargo:rustc-link-arg-bin=scriptora={}", out.display());
    }
}
