//! Resursele fișierului .exe (pictogramă, versiune, manifest), scrise direct ca obiect COFF: nu e nevoie de windres sau rc.exe.

fn u16s(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()).collect()
}
fn pad4(v: &mut Vec<u8>) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
}
/// Un nod din blocul de versiune: lungime, lungimea valorii, tipul, cheia, valoarea, copiii.
fn node(key: &str, text: bool, value: &[u8], len: usize, kids: &[Vec<u8>]) -> Vec<u8> {
    let mut v = vec![0, 0];
    v.extend((len as u16).to_le_bytes());
    v.extend((text as u16).to_le_bytes());
    v.extend(u16s(key));
    pad4(&mut v);
    v.extend(value);
    for k in kids {
        pad4(&mut v);
        v.extend(k);
    }
    let n = v.len() as u16;
    v[..2].copy_from_slice(&n.to_le_bytes());
    v
}
fn version(ver: &str) -> Vec<u8> {
    let n: Vec<u32> = ver.split('.').map(|x| x.parse().unwrap_or(0)).chain([0; 4]).take(4).collect();
    let (hi, lo) = (n[0] << 16 | n[1], n[2] << 16 | n[3]);
    let fixed: Vec<u8> = [0xFEEF_04BDu32, 0x1_0000, hi, lo, hi, lo, 0x3F, 0, 0x4_0004, 1, 0, 0, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
    let s = |k: &str, v: &str| node(k, true, &u16s(v), v.encode_utf16().count() + 1, &[]);
    let table = node("041804B0", true, &[], 0, &[s("CompanyName", "Scriptora"), s("FileDescription", "Scriptora"), s("FileVersion", ver), s("InternalName", "scriptora"), s("OriginalFilename", "scriptora.exe"), s("ProductName", "Scriptora"), s("ProductVersion", ver)]);
    let tr: Vec<u8> = [0x0418u16, 0x04B0].iter().flat_map(|x| x.to_le_bytes()).collect();
    node("VS_VERSION_INFO", false, &fixed, fixed.len(), &[node("StringFileInfo", true, &[], 0, &[table]), node("VarFileInfo", true, &[], 0, &[node("Translation", false, &tr, 4, &[])])])
}
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="ro.scriptora.app" version="1.0.0.0"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
    <supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>
  </application></compatibility>
</assembly>
"#;

/// Obiectul COFF cu secțiunea .rsrc. `arch`: arhitectura țintei, cum o numește cargo.
pub fn object(ico: &[u8], ver: &str, arch: &str) -> Vec<u8> {
    let w = |i: usize| u16::from_le_bytes([ico[i], ico[i + 1]]);
    let d = |i: usize| u32::from_le_bytes([ico[i], ico[i + 1], ico[i + 2], ico[i + 3]]) as usize;
    // (tip, numere cu date)
    let (mut icons, mut group) = (Vec::new(), ico[..6].to_vec());
    for k in 0..w(4) as usize {
        let e = 6 + k * 16;
        icons.push((k as u32 + 1, ico[d(e + 12)..d(e + 12) + d(e + 8)].to_vec()));
        group.extend(&ico[e..e + 12]);
        group.extend((k as u16 + 1).to_le_bytes());
    }
    let types: Vec<(u32, Vec<(u32, Vec<u8>)>)> = vec![(3, icons), (14, vec![(1, group)]), (16, vec![(1, version(ver))]), (24, vec![(1, MANIFEST.as_bytes().to_vec())])];
    // Trei niveluri de directoare (tip, nume, limbă), apoi descrierile datelor, apoi datele.
    let count: usize = types.iter().map(|t| t.1.len()).sum();
    let l2 = 16 + 8 * types.len();
    let l3 = l2 + types.iter().map(|t| 16 + 8 * t.1.len()).sum::<usize>();
    let entries = l3 + 24 * count;
    let mut at = entries + 16 * count;
    let dir = |n: usize| { let mut v = vec![0u8; 12]; v.extend(0u16.to_le_bytes()); v.extend((n as u16).to_le_bytes()); v };
    let pair = |a: u32, b: usize| a.to_le_bytes().into_iter().chain((b as u32).to_le_bytes());
    let (mut one, mut two, mut three, mut desc, mut data, mut relocs) = (dir(types.len()), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut p2, mut k) = (l2, 0);
    for (t, items) in &types {
        one.extend(pair(*t, p2 | 0x8000_0000));
        two.extend(dir(items.len()));
        for (id, bytes) in items {
            two.extend(pair(*id, (l3 + 24 * k) | 0x8000_0000));
            three.extend(dir(1));
            three.extend(pair(0x0418, entries + 16 * k));
            relocs.push((entries + 16 * k) as u32);
            desc.extend(pair(at as u32, bytes.len()));
            desc.extend([0u8; 8]);
            data.extend(bytes);
            while data.len() % 8 != 0 {
                data.push(0);
            }
            at = entries + 16 * count + data.len();
            k += 1;
        }
        p2 += 16 + 8 * items.len();
    }
    let sect: Vec<u8> = [one, two, three, desc, data].concat();
    let (machine, rva) = match arch { "aarch64" => (0xAA64u16, 2u16), "x86" => (0x14C, 7), _ => (0x8664, 3) };
    let raw = 20 + 40;
    let rel = raw + sect.len();
    let syms = rel + relocs.len() * 10;
    let mut o = Vec::new();
    o.extend(machine.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(0u32.to_le_bytes());
    o.extend((syms as u32).to_le_bytes());
    o.extend(1u32.to_le_bytes());
    o.extend(0u32.to_le_bytes()); // fără antet opțional, fără semne
    o.extend(b".rsrc\0\0\0");
    for x in [0, 0, sect.len(), raw, rel, 0] {
        o.extend((x as u32).to_le_bytes());
    }
    o.extend((relocs.len() as u16).to_le_bytes());
    o.extend(0u16.to_le_bytes());
    o.extend(0x4030_0040u32.to_le_bytes()); // date inițializate, aliniere la 4, citire
    o.extend(sect);
    for r in relocs {
        o.extend(r.to_le_bytes());
        o.extend(0u32.to_le_bytes());
        o.extend(rva.to_le_bytes());
    }
    // simbolul secțiunii, față de care se calculează adresele
    o.extend(b".rsrc\0\0\0");
    o.extend(0u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(0u16.to_le_bytes());
    o.extend([3, 0]);
    o.extend(4u32.to_le_bytes()); // tabelul de texte, gol
    o
}
