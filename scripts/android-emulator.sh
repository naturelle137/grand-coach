#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Smoke an x86_64 APK (ANDROID_ABIS=x86_64 scripts/android-export.sh) in a fresh emulator.
# Usage: scripts/android-emulator.sh APK EVIDENCE_DIR
# Android 8.1 with the screen of the Galaxy Tab A 2016, software rendering, no
# window. Needs KVM, ANDROID_HOME with the emulator, platform-tools,
# cmdline-tools/latest and the system image below, and JAVA_HOME. ANDROID_PORT (default 5580) is
# the even emulator port. The checks are those of scripts/android_package.py smoke.
set -euo pipefail

IMAGE="system-images;android-27;default;x86_64"
: "${ANDROID_HOME:?path of the Android SDK}" "${JAVA_HOME:?path of the JDK}"
apk=$(realpath "$1")
mkdir -p "$2"
evidence=$(realpath "$2")
port=${ANDROID_PORT:-5580}
serial=emulator-$port
adb=$ANDROID_HOME/platform-tools/adb
cd "$(dirname "$0")/.."
[ -w /dev/kvm ] || { echo "no access to /dev/kvm" >&2; exit 1; }
if "$adb" devices | grep -q "^${serial}[[:space:]]"; then
    echo "$serial is already in use; set ANDROID_PORT" >&2
    exit 1
fi

work=$(mktemp -d)
emulator=
cleanup() {
    trap - EXIT
    if [ -n "$emulator" ]; then
        kill -TERM "$emulator" 2>/dev/null && sleep 5
        kill -KILL "$emulator" 2>/dev/null || true
    fi
    rm -rf "${work:?}"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

export ANDROID_SDK_ROOT=$ANDROID_HOME ANDROID_AVD_HOME=$work
echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n smoke -k "$IMAGE" >"$evidence/avd.log" 2>&1 || {
    cat "$evidence/avd.log"
    exit 1
}
printf '%s\n' hw.lcd.width=1200 hw.lcd.height=1920 hw.lcd.density=240 hw.ramSize=2048 hw.cpu.ncore=4 >>"$work/smoke.avd/config.ini"
# swangle: the plain SwiftShader GLES of emulator 37 crashed with this image.
"$ANDROID_HOME/emulator/emulator" -avd smoke -port "$port" -gpu swangle_indirect \
    -no-window -no-audio -no-boot-anim -no-snapshot -no-metrics >"$evidence/emulator.log" 2>&1 &
emulator=$!

# The adb connection can drop once more shortly after the boot property is set,
# so the system has to answer several times in a row.
booted=
answers=0
for _ in $(seq 100); do
    if ! kill -0 "$emulator" 2>/dev/null; then break; fi
    if [ "$(timeout 10 "$adb" -s "$serial" shell 'getprop sys.boot_completed; pm path android' 2>/dev/null | tr -d '\r' | head -c 10)" = "$(printf '1\npackage:')" ]; then
        answers=$((answers + 1))
    else
        answers=0
    fi
    if [ "$answers" -ge 6 ]; then
        booted=1
        break
    fi
    sleep 3
done
if [ -z "$booted" ]; then
    tail -50 "$evidence/emulator.log"
    echo "the emulator did not start" >&2
    exit 1
fi
python3 -B scripts/android_package.py smoke "$apk" --serial "$serial" --out "$evidence"
