#!/usr/bin/env bash
# APK-ul adevărat pe un Android 14 adevărat, în emulator, cu un al doilea ecran simulat. Făcut pentru GitHub Actions (.github/workflows/emulator.yml).
set -euo pipefail
cd "$(dirname "$0")/.."
SDK="${ANDROID_HOME:?}"; IMG="system-images;android-34;google_apis;x86_64"; export ANDROID_AVD_HOME="${RUNNER_TEMP:-/tmp}/avd"; mkdir -p "$ANDROID_AVD_HOME" capturi
M="$SDK/cmdline-tools/latest/bin"
[ -r /dev/kvm ] && [ -w /dev/kvm ] || sudo chmod 666 /dev/kvm
sudo apt-get install -y -qq tesseract-ocr tesseract-ocr-ron imagemagick >/dev/null
"$M/sdkmanager" --install emulator platform-tools "$IMG" >/dev/null
echo no | "$M/avdmanager" create avd -n t -k "$IMG" -d pixel_6 --force >/dev/null
"$SDK/emulator/emulator" -avd t -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect -memory 3072 > capturi/emulator.log 2>&1 &
export PATH="$SDK/platform-tools:$PATH"
timeout 420 adb wait-for-device shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done'
adb shell 'settings put global window_animation_scale 0; settings put global transition_animation_scale 0; settings put secure show_ime_with_hard_keyboard 1'
python3 tests/emulator.py
