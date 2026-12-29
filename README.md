# Scriptora Rust

Proiectează versete din Biblie și cântări, de pe calculator (Linux, Windows) sau de pe telefon (Android). Fereastră proprie, fără browser și fără biblioteci externe.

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

## Android 7 sau mai nou

Aceeași aplicație, cu altă așezare: telefonul (sau tableta) este panoul, iar proiectorul primește doar versetul sau cântarea.

```bash
bash android/apk.sh --setup       # o singură dată: uneltele Google, cam 3 GB, în ~/Android/Sdk
bash android/apk.sh               # dist/Scriptora-Android-<versiune>.apk
bash android/apk.sh --instaleaza  # și pe telefonul legat prin cablu, cu „Depanare USB” pornită
```

Pe Arch, întâi: `sudo pacman -S rustup jdk17-openjdk unzip && rustup default stable`. Fără unelte pe calculator: pe GitHub, Actions → APK → Run workflow.

Cum ajunge pe proiector (butonul din dreapta sus):

| Cale | Ce trebuie | Ce se vede |
|---|---|---|
| Prin cablu | adaptor USB-C – HDMI și un telefon care scoate imagine prin USB-C (DisplayPort); multe modele ieftine nu pot | doar versetul |
| Fără fir | proiector, televizor sau stick cu Miracast (Smart View, Screen Mirroring) și un telefon cu Miracast; telefoanele Pixel nu îl au | doar versetul |
| În browser | un laptop sau televizor cu browser, în același Wi-Fi sau pe hotspotul telefonului; internet nu trebuie | doar versetul |
| Oglindă | orice copiază ecranul telefonului, de exemplu Chromecast | versetul pe tot ecranul telefonului |

- Pe Samsung, dacă la cablu apare DeX, alege „Oglindire ecran” (Screen mirroring) în locul lui.
- Cât timp se proiectează, butoanele de volum schimbă versetul, iar ecranul telefonului nu se stinge.
- De pe calculator pe telefon: Setări → Date → „Exportă profilul” aduce cântările, programele și setările într-un singur fișier; Biblia (.xml) se trimite separat. Pe telefon, amândouă se deschid cu Scriptora.
- Pozele HEIC și WebP merg ca fundal; fundalurile video, nu.
- Adresa „În browser” e doar de privit, dar o vede oricine din aceeași rețea cât timp e pornită.
- `scriptora --mobil` arată interfața de telefon într-o fereastră pe calculator.

## Animația de pornire

O tastă sau un clic o scurtează; ce ai scris ajunge în căutare. Se oprește din Setări → Aspect → „Animație la pornire”.

## Teste

```bash
cargo test --release && cargo check --features wincheck && cargo check --features maccheck
xvfb-run -a -s "-screen 0 1600x900x24" python3 tests/test_native.py  # aplicația, cu mouse și tastatură
xvfb-run -a -s "-screen 0 2400x900x24" python3 tests/test_native_wm.py  # două monitoare (cere gcc și libx11)
xvfb-run -a -s "-screen 0 1280x800x24" python3 tests/test_setup.py   # pornirea, instalarea, dezinstalarea
xvfb-run -a -s "-screen 0 1280x1000x24" python3 tests/test_mobil.py  # interfața de telefon
python3 tests/test_android.py                                        # partea de Android, pe un Android simulat (cere JDK 17+ și gcc)
bash pack.sh && xvfb-run -a python3 tests/test_pack.py               # AppImage
```

Pe GitHub, Actions → Emulator → Run workflow instalează APK-ul pe un Android 14 adevărat, în emulator, și îl folosește: Biblie, cântări, tastatură, al doilea ecran (`tests/emulator.py`).
