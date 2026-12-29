# Scriptora, varianta Rust

Fereastră proprie, fără browser și fără biblioteci externe. Tot ce trebuie este în acest folder (panoul web, pentru `--web`, se ia din `../frontend` sau din `frontend/`).

```bash
cargo run --release          # pornește aplicația
bash pack.sh                 # dist/: Scriptora-<versiune>-x86_64.AppImage și executabilul simplu
bash pack.sh --windows       # și Scriptora-Setup-<versiune>-x64.exe, plus Scriptora-<versiune>-x64.exe fără instalare
```

Pe Arch, `pack.sh --windows` instalează singur `rustup` și `mingw-w64-gcc` (cere parola). Instalatorul se poate încerca apoi cu `wine dist/Scriptora-Setup-*.exe`.

## Linux

- `.AppImage`: `chmod +x`, apoi dublu clic. Nu are nevoie de FUSE. Cere glibc 2.34 sau mai nou (Ubuntu 22.04, Debian 12, Mint 21).
- `./scriptora --setup` deschide fereastra de instalare; `--install` instalează fără întrebări în `~/.local/bin` și în meniu; `--uninstall` scoate programul.

## Windows 10 și 11

- `Scriptora-Setup-…exe` instalează doar pentru utilizatorul curent, în `%LOCALAPPDATA%\Programs\Scriptora Nativ`, fără parolă de administrator. Se dezinstalează din „Aplicații instalate”.
- Este chiar aplicația: numele care conține „Setup” o face să deschidă instalarea. Fără fereastră: `--silent`, iar `--dir "C:\Folder"` alege locul.
- Fișierele nu sunt semnate, deci SmartScreen avertizează la prima pornire: „Mai multe informații” → „Rulează oricum”.

La actualizare și la dezinstalare, Biblia, cântările și setările rămân.

## Animația de pornire

O tastă sau un clic o scurtează; ce ai scris ajunge în căutare. Se oprește din Setări → Aspect → „Animație la pornire”.

## Teste

```bash
cargo test --release && cargo check --features wincheck && cargo check --features maccheck
xvfb-run -a -s "-screen 0 1280x800x24" python3 tests/test_setup.py   # pornirea, instalarea, dezinstalarea
bash pack.sh && xvfb-run -a python3 tests/test_pack.py               # AppImage
```
