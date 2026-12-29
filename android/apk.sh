#!/usr/bin/env bash
# Construiește aplicația de Android: dist/Scriptora-Android-<versiune>.apk. Fără Gradle și fără biblioteci.
#
#   bash android/apk.sh --setup      prima dată: descarcă de la Google uneltele în ~/Android/Sdk (cam 3 GB) și îți arată licențele, ca să le accepți tu
#   bash android/apk.sh              face aplicația pentru telefoane pe 64 de biți (toate cele din ultimii ani)
#   bash android/apk.sh --toate      și pentru telefoane vechi pe 32 de biți și pentru emulator
#   bash android/apk.sh --instaleaza o pune și pe telefonul legat prin cablu (cu „Depanare USB” pornită)
#
# Are nevoie de: rustup, JDK 17+, curl, unzip. Pe Arch: sudo pacman -S rustup jdk17-openjdk unzip && rustup default stable
#
# Cheia de semnare se face singură prima dată, în ~/.config/scriptora/. Păstreaz-o: fără ea nu mai poți actualiza aplicația peste cea instalată.
# Altă cheie: SCRIPTORA_KEYSTORE=/cale/fișier.jks SCRIPTORA_KEYPASS=parola (alias: scriptora).
set -euo pipefail
cd "$(dirname "$0")/.."
API=34; MIN=24; TOOLS=34.0.0; NDKV=27.2.12479018
SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
[ -n "$SDK" ] || for d in "$HOME/Android/Sdk" /opt/android-sdk; do [ -d "$d" ] && SDK="$d" && break; done
SDK="${SDK:-$HOME/Android/Sdk}"
case "$(uname -s)" in Darwin) OS=mac; HOST=darwin-x86_64 ;; *) OS=linux; HOST=linux-x86_64 ;; esac
die() { echo "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null || die "Lipsește $1. $2"; }
ARCH=("arm64-v8a aarch64-linux-android aarch64-linux-android"); PUNE=; GATESTE=
for a in "$@"; do case "$a" in
  -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
  --setup) GATESTE=1 ;;
  --toate) ARCH+=("armeabi-v7a armv7-linux-androideabi armv7a-linux-androideabi" "x86_64 x86_64-linux-android x86_64-linux-android") ;;
  --instaleaza) PUNE=1 ;;
  *) die "Argument necunoscut: $a" ;;
esac; done

if [ -n "$GATESTE" ]; then
  have java "Pe Arch: sudo pacman -S jdk17-openjdk"; have curl ""; have unzip "Pe Arch: sudo pacman -S unzip"
  have rustup "Pe Arch: sudo pacman -S rustup && rustup default stable (înlocuiește pachetul rust)"
  if [ ! -x "$SDK/cmdline-tools/latest/bin/sdkmanager" ]; then
    T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
    curl -fL -o "$T/t.zip" "https://dl.google.com/android/repository/commandlinetools-$OS-11076708_latest.zip"
    unzip -q "$T/t.zip" -d "$T"; mkdir -p "$SDK/cmdline-tools"; rm -rf "$SDK/cmdline-tools/latest"; mv "$T/cmdline-tools" "$SDK/cmdline-tools/latest"
  fi
  M="$SDK/cmdline-tools/latest/bin/sdkmanager"
  "$M" --sdk_root="$SDK" --licenses
  "$M" --sdk_root="$SDK" "platform-tools" "platforms;android-$API" "build-tools;$TOOLS" "ndk;$NDKV"
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  echo "Gata. Acum: bash android/apk.sh"; exit 0
fi

have cargo "Pe Arch: sudo pacman -S rustup && rustup default stable"
have javac "Pe Arch: sudo pacman -S jdk17-openjdk"; have jar "Vine cu JDK."; have keytool "Vine cu JDK."
JAR="$SDK/platforms/android-$API/android.jar"; BT="$SDK/build-tools/$TOOLS"
[ -f "$JAR" ] && [ -x "$BT/aapt2" ] || die "Nu găsesc Android SDK în $SDK. Instalează-l cu: bash android/apk.sh --setup"
NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
[ -n "$NDK" ] || NDK="$SDK/ndk/$NDKV"
[ -d "$NDK" ] || NDK=$(ls -d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -1)
CLANG="$NDK/toolchains/llvm/prebuilt/$HOST/bin"
[ -d "$CLANG" ] || die "Nu găsesc Android NDK. Instalează-l cu: bash android/apk.sh --setup"

V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); IFS=. read -r A B C <<<"$V"; CODE=$((A * 10000 + B * 100 + C))
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; mkdir -p "$W/cls" "$W/dex" dist

echo "==> 1/4  Rust (versiunea $V, cod $CODE)"
for x in "${ARCH[@]}"; do
  read -r abi target cc <<<"$x"
  [ -d "$(rustc --print sysroot)/lib/rustlib/$target" ] || die "Rust nu are partea pentru $target. Cu rustup: rustup target add $target"
  echo "    $abi"
  L=$(tr a-z- A-Z_ <<<"$target")
  # paginile de 16 KB sunt cerute de telefoanele noi
  env "CARGO_TARGET_${L}_LINKER=$CLANG/$cc$MIN-clang" cargo rustc --lib --release --target "$target" --crate-type cdylib -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-soname,libscriptora.so
  mkdir -p "$W/lib/$abi"; cp "${CARGO_TARGET_DIR:-target}/$target/release/libscriptora.so" "$W/lib/$abi/"
done
echo "==> 2/4  Resurse și Java"
"$BT/aapt2" compile --dir android/res -o "$W/res.zip"
"$BT/aapt2" link -I "$JAR" --manifest android/AndroidManifest.xml --min-sdk-version $MIN --target-sdk-version $API --version-code "$CODE" --version-name "$V" -o "$W/a.apk" "$W/res.zip"
javac -encoding UTF-8 --release 8 -Xlint:-options -cp "$JAR" -d "$W/cls" $(find android/src -name '*.java')
"$BT/d8" --release --min-api $MIN --lib "$JAR" --output "$W/dex" $(find "$W/cls" -name '*.class')
jar ufM "$W/a.apk" -C "$W/dex" classes.dex -C "$W" lib

echo "==> 3/4  Semnare"
KS="${SCRIPTORA_KEYSTORE:-$HOME/.config/scriptora/android.jks}"
if [ -n "${SCRIPTORA_KEYPASS:-}" ]; then PASS="$SCRIPTORA_KEYPASS"; else
  if [ ! -f "$KS.parola" ]; then
    [ ! -f "$KS" ] || die "Lipsește parola pentru $KS (SCRIPTORA_KEYPASS)."
    mkdir -p "$(dirname "$KS")"; (umask 077; od -An -N18 -tx1 /dev/urandom | tr -d ' \n' > "$KS.parola")
  fi
  PASS=$(cat "$KS.parola")
fi
export PASS
if [ ! -f "$KS" ]; then
  keytool -genkeypair -keystore "$KS" -storetype PKCS12 -storepass:env PASS -keypass:env PASS -alias scriptora -keyalg RSA -keysize 3072 -validity 12000 -dname "CN=Scriptora" 2>/dev/null; chmod 600 "$KS"
  echo "    Am făcut o cheie nouă: $KS (și $KS.parola). Păstrează-le pe amândouă, în afara proiectului."
fi
OUT="dist/Scriptora-Android-$V.apk"
"$BT/zipalign" -f -p 4 "$W/a.apk" "$W/b.apk"
"$BT/apksigner" sign --ks "$KS" --ks-pass env:PASS --key-pass env:PASS --ks-key-alias scriptora --out "$OUT" "$W/b.apk"
rm -f "$OUT.idsig"; "$BT/apksigner" verify "$OUT"
echo "==> 4/4  Gata"
ls -lh "$OUT"
if [ -n "$PUNE" ]; then
  "$SDK/platform-tools/adb" install -r "$OUT"
else
  echo "Trimite-l pe telefon și deschide-l acolo, sau: bash android/apk.sh --instaleaza"
fi
