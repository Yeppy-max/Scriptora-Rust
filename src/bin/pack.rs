//! Unealtă de împachetare (o cheamă pack.sh), fără programe din afară:
//!   pack linux scriptora IEȘIRE       executabilul, gata să pornească și pe distribuții mai vechi
//!   pack appimage scriptora IEȘIRE    același program, ca .AppImage
//! AppImage-ul e chiar aplicația, cu semnul „AI2” în antet și, după ea, un mic sistem de fișiere (pictograma și intrarea
//! de meniu) pentru programele care integrează AppImage-uri. De aceea nu are nevoie de FUSE și pornește imediat.

fn num(b: &[u8], at: usize, len: usize) -> usize {
    b[at..at + len].iter().rev().fold(0, |a, x| a << 8 | *x as usize)
}
/// Rust folosește, dacă există, câteva funcții din glibc 2.39, dar linkerul le trece ca obligatorii și programul nu mai pornește
/// pe Ubuntu 22.04 sau Debian 12. Versiunile cerute doar de simboluri „slabe” se marchează la fel. Întoarce câte au fost.
fn relax(b: &mut [u8]) -> usize {
    let (at, size, count) = (num(b, 0x28, 8), num(b, 0x3a, 2), num(b, 0x3c, 2));
    let find = |b: &[u8], ty: usize| (0..count).map(|i| at + i * size).find(|s| num(b, s + 4, 4) == ty).map(|s| (num(b, s + 0x18, 8), num(b, s + 0x20, 8)));
    let (syms, vers, need) = match (find(b, 11), find(b, 0x6fff_ffff), find(b, 0x6fff_fffe)) {
        (Some(a), Some(v), Some(n)) => (a, v, n),
        _ => return 0,
    };
    let (mut lib, mut done) = (need.0, 0);
    loop {
        let mut v = lib + num(b, lib + 8, 4);
        for _ in 0..num(b, lib + 2, 2) {
            let id = num(b, v + 6, 2) & 0x7fff;
            let mut users = (0..syms.1 / 24).filter(|i| num(b, vers.0 + i * 2, 2) & 0x7fff == id).map(|i| b[syms.0 + i * 24 + 4] >> 4).peekable();
            if users.peek().is_some() && users.all(|bind| bind == 2) {
                b[v + 4] |= 2; // VER_FLG_WEAK
                done += 1;
            }
            v += num(b, v + 12, 4);
        }
        match num(b, lib + 12, 4) {
            0 => return done,
            n => lib += n,
        }
    }
}

struct Item<'a> {
    name: &'a str,
    mode: u16,
    data: &'a [u8],
}
/// Un squashfs 4.0 necomprimat, cu un singur folder.
fn squash(items: &[Item], time: u32) -> Vec<u8> {
    const BLOCK: usize = 131_072;
    let mut o = vec![0u8; 96];
    let mut inodes: Vec<u8> = Vec::new();
    let mut names: Vec<u8> = Vec::new();
    let head = |v: &mut Vec<u8>, ty: u16, mode: u16, n: usize| {
        for x in [ty, mode, 0, 0] {
            v.extend(x.to_le_bytes());
        }
        v.extend(time.to_le_bytes());
        v.extend((n as u32).to_le_bytes());
    };
    let int = |v: &mut Vec<u8>, xs: &[usize]| xs.iter().for_each(|x| v.extend((*x as u32).to_le_bytes()));
    let mut order: Vec<&Item> = items.iter().collect();
    order.sort_by_key(|i| i.name.as_bytes());
    int(&mut names, &[order.len() - 1, 0, 1]);
    for (i, f) in order.iter().enumerate() {
        names.extend((inodes.len() as u16).to_le_bytes());
        names.extend((i as i16).to_le_bytes());
        names.extend(2u16.to_le_bytes());
        names.extend((f.name.len() as u16 - 1).to_le_bytes());
        names.extend(f.name.as_bytes());
        head(&mut inodes, 2, f.mode, i + 1);
        int(&mut inodes, &[o.len(), 0xffff_ffff, 0, f.data.len()]);
        for c in f.data.chunks(BLOCK) {
            int(&mut inodes, &[c.len() | 1 << 24]); // bloc necomprimat
        }
        o.extend(f.data);
    }
    let root = inodes.len();
    let total = order.len() + 1;
    head(&mut inodes, 1, 0o755, total);
    int(&mut inodes, &[0, 2]);
    inodes.extend((names.len() as u16 + 3).to_le_bytes());
    inodes.extend(0u16.to_le_bytes());
    int(&mut inodes, &[total + 1]);
    assert!(inodes.len() <= 8192 && names.len() <= 8192, "prea multe fișiere pentru un singur bloc de metadate");
    let meta = |o: &mut Vec<u8>, d: &[u8]| {
        let at = o.len();
        o.extend((d.len() as u16 | 0x8000).to_le_bytes());
        o.extend(d);
        at
    };
    let inode_at = meta(&mut o, &inodes);
    let dir_at = meta(&mut o, &names);
    let id = meta(&mut o, &0u32.to_le_bytes());
    let ids_at = o.len();
    o.extend((id as u64).to_le_bytes());
    let used = o.len();
    let mut s = Vec::new();
    int(&mut s, &[0x7371_7368, total, time as usize, BLOCK, 0]);
    for x in [1u16, 17, 0x0002 | 0x0001 | 0x0008 | 0x0010 | 0x0200 | 0x0800, 1, 4, 0] {
        s.extend(x.to_le_bytes());
    }
    for x in [root as u64, used as u64, ids_at as u64, u64::MAX, inode_at as u64, dir_at as u64, id as u64, u64::MAX] {
        s.extend(x.to_le_bytes());
    }
    o[..96].copy_from_slice(&s);
    while o.len() % 4096 != 0 {
        o.push(0);
    }
    o
}
fn appimage(mut exe: Vec<u8>) -> Vec<u8> {
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as u32).unwrap_or(0);
    // conținutul se caută exact după tabelul de secțiuni al programului
    let end = num(&exe, 0x28, 8) + num(&exe, 0x3a, 2) * num(&exe, 0x3c, 2);
    assert!(end >= exe.len(), "programul are deja ceva lipit la sfârșit");
    exe.resize(end, 0);
    exe[8..11].copy_from_slice(b"AI\x02");
    let icon: &[u8] = include_bytes!("../../assets/scriptora.png");
    let desktop = include_str!("../../assets/scriptora.desktop").to_string() + "X-AppImage-Version=" + env!("CARGO_PKG_VERSION") + "\n";
    exe.extend(squash(&[
        Item { name: "AppRun", mode: 0o755, data: b"#!/bin/sh\n# programul este chiar fisierul .AppImage\nexec \"${APPIMAGE:?porneste direct fisierul .AppImage}\" \"$@\"\n" },
        Item { name: "scriptora.desktop", mode: 0o644, data: desktop.as_bytes() },
        Item { name: "scriptora.png", mode: 0o644, data: icon },
        Item { name: ".DirIcon", mode: 0o644, data: icon },
    ], time));
    exe
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (what, from, to) = match &a[..] {
        [w, f, t] if w == "linux" || w == "appimage" => (w, f, t),
        _ => {
            eprintln!("pack linux|appimage EXECUTABIL IEȘIRE");
            std::process::exit(2)
        }
    };
    let mut b = std::fs::read(from).unwrap_or_else(|e| panic!("{}: {}", from, e));
    assert!(b.starts_with(b"\x7fELF\x02\x01"), "{} nu este un program Linux pe 64 de biți", from);
    relax(&mut b);
    if what == "appimage" {
        b = appimage(b);
    }
    let _ = std::fs::remove_file(to);
    std::fs::write(to, b).unwrap_or_else(|e| panic!("{}: {}", to, e));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(to, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}
