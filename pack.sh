#!/usr/bin/env bash
# Face fișierele gata de dat mai departe, în rust/dist:
#   bash pack.sh             Linux:   Scriptora-<versiune>-x86_64.AppImage și executabilul simplu
#   bash pack.sh --windows   și Windows 10/11: Scriptora-Setup-<versiune>-x64.exe (instalator) și Scriptora-<versiune>-x64.exe (fără instalare)
# Nu descarcă nimic în afară de uneltele Rust pentru Windows. Pe Windows, în Git Bash, face direct fișierele de Windows.
set -euo pipefail
cd "$(dirname "$0")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); OUT="$PWD/dist"; mkdir -p "$OUT"
win() { cp "$1" "$OUT/Scriptora-Setup-$V-x64.exe"; cp "$1" "$OUT/Scriptora-$V-x64.exe"; } # același program: numele cu „Setup” deschide instalarea
ARCH=$(uname -m)

case "$(uname -s)" in
  Linux)
    cargo build --release
    PACK=target/release/pack
    "$PACK" linux target/release/scriptora "$OUT/scriptora"
    "$PACK" appimage target/release/scriptora "$OUT/Scriptora-$V-$ARCH.AppImage"
    ;;
  MINGW*|MSYS*) cargo build --release --bin scriptora; win target/release/scriptora.exe ;;
  *) cargo build --release --bin scriptora; cp target/release/scriptora "$OUT/" ;;
esac

if [ "${1:-}" = --windows ] && [ "$(uname -s)" = Linux ]; then
  T=x86_64-pc-windows-gnu
  if ! command -v rustup >/dev/null || ! command -v x86_64-w64-mingw32-gcc >/dev/null; then
    if command -v pacman >/dev/null; then
      echo "Instalez uneltele pentru Windows (rustup ia locul pachetului rust: la întrebare răspunde cu y)."
      sudo pacman -S --needed rustup mingw-w64-gcc
    else
      echo "Pentru Windows îți trebuie rustup (https://rustup.rs) și gcc-ul mingw-w64 (Debian/Ubuntu: sudo apt install gcc-mingw-w64-x86-64)."; exit 1
    fi
  fi
  rustup show active-toolchain >/dev/null 2>&1 || rustup default stable
  rustup target add "$T"
  cargo build --release --bin scriptora --target "$T"
  win "target/$T/release/scriptora.exe"
  echo "Încearcă instalatorul aici: wine \"dist/Scriptora-Setup-$V-x64.exe\""
fi
ls -lh "$OUT"
