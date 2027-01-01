#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Build and verify the signed Android APK of the Godot frontend.
# Usage: scripts/android-export.sh [OUT_DIR]   (default: target/android-export)
# Writes the APK, its .sha256 and its .manifest.json (scripts/android_package.py).
# Needs the Rust Android targets, the Android SDK (ANDROID_HOME, build-tools
# and platform-tools), an NDK (ANDROID_NDK_HOME), a JDK (JAVA_HOME) and the
# pinned Godot 4.5.1 (GODOT, else downloaded) with its export templates
# (GODOT_CACHE as in godot-export.sh; SHA-512 verified).
#   ANDROID_ABIS   default "arm64-v8a armeabi-v7a"; add x86_64 for an emulator
#   ANDROID_BUILD  0-99, last two digits of the version code (default 99)
#   GODOT_ANDROID_KEYSTORE_RELEASE_PATH, _USER and _PASSWORD sign the APK;
#   without them a throwaway key is made and the file is named *-unofficial.apk.
# A release needs the release key, a clean checkout of the tagged commit and
# build 99; anything else is marked "development" or "unofficial" in the manifest.
set -euo pipefail

VERSION=4.5.1-stable
BASE=https://github.com/godotengine/godot-builds/releases/download/${VERSION}
EDITOR=Godot_v${VERSION}_linux.x86_64
EDITOR_SHA512=5bccbed65a94b82c7c319fdb15719ee8113a6e503976cc54e16f1c61fe95f3d74e5e40b8449b5bb89ff7f424574c20af01a4f5ef08b389e4dc338b245185b0b9
TEMPLATES=Godot_v${VERSION}_export_templates.tpz
TEMPLATES_SHA512=8a65c73541184fbcf1a7afedb37c9c15ed0f3babdaafe36ff47ccc515548ac84bc7563ba5b94c253e6085b121ac608b7e03d35dfc0b2c8c690a646a8755b57e5
API=24

: "${ANDROID_HOME:?path of the Android SDK}" "${ANDROID_NDK_HOME:?path of the NDK}" "${JAVA_HOME:?path of the JDK}"
if [ -n "${GODOT_ANDROID_KEYSTORE_RELEASE_PATH:-}" ]; then
    : "${GODOT_ANDROID_KEYSTORE_RELEASE_USER:?alias of the release key}"
    : "${GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD:?password of the release key}"
    [ -r "$GODOT_ANDROID_KEYSTORE_RELEASE_PATH" ] || { echo "release keystore not readable" >&2; exit 1; }
fi
# Only the Godot export gets the password, not the build scripts of the crates.
export -n GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD
cd "$(dirname "$0")/.."
out=${1:-target/android-export}
mkdir -p "$out"
out=$(cd "$out" && pwd)
read -ra abis <<<"${ANDROID_ABIS:-arm64-v8a armeabi-v7a}"
build=${ANDROID_BUILD:-99}
[[ $build =~ ^[0-9]{1,2}$ ]] || { echo "ANDROID_BUILD must be 0-99" >&2; exit 1; }
build=$((10#$build))
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
IFS=. read -r major minor patch <<<"${version%%-*}"
code=$((major * 1000000 + minor * 10000 + patch * 100 + build))

# The commit the app shows (crates/gui-godot/build.rs), as in scripts/package.py.
# A checkout with local changes is not that commit and says so.
commit=$(git rev-parse HEAD)
SOURCE_DATE_EPOCH=$(git show -s --format=%ct HEAD)
clean=()
GRAND_COACH_BUILD_COMMIT=development:$commit
# Earlier packages in an untracked output directory are no source change.
ignore=()
if [[ $out == "$PWD"/* ]] && [ -z "$(git ls-files -- "$out")" ]; then ignore=(":(exclude)${out#"$PWD"/}"); fi
if [ -z "$(git status --porcelain --untracked-files=normal -- . "${ignore[@]}")" ]; then
    clean=(--clean)
    GRAND_COACH_BUILD_COMMIT=$commit
fi
export SOURCE_DATE_EPOCH GRAND_COACH_BUILD_COMMIT CARGO_INCREMENTAL=0
target_dir=${CARGO_TARGET_DIR:-target}

work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
cache=${GODOT_CACHE:-$work/cache}
mkdir -p "$cache"
fetch() { # archive sha512
    if [ -f "$cache/$1" ] && echo "$2  $cache/$1" | sha512sum -c - >/dev/null 2>&1; then
        return
    fi
    curl -fsSL --retry 3 -o "$cache/$1" "$BASE/$1"
    echo "$2  $cache/$1" | sha512sum -c -
}
godot=${GODOT:-}
if [ -z "$godot" ]; then
    fetch "$EDITOR.zip" "$EDITOR_SHA512"
    unzip -q "$cache/$EDITOR.zip" -d "$work/bin"
    godot=$work/bin/$EDITOR
fi
[[ $("$godot" --version 2>/dev/null || true) == "${VERSION/-/.}"* ]] || {
    echo "Godot version does not match $VERSION" >&2
    exit 1
}
fetch "$TEMPLATES" "$TEMPLATES_SHA512"
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/xdgcache
templates=$XDG_DATA_HOME/godot/export_templates/${VERSION/-/.}
mkdir -p "$templates" "$XDG_CONFIG_HOME/godot"
unzip -q -j "$cache/$TEMPLATES" templates/version.txt templates/android_release.apk templates/android_debug.apk -d "$templates"

stage=$work/project
mkdir -p "$stage/lib" "$stage/icon" "$stage/assets/cards" "$stage/.godot"
toolchain=$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
for abi in "${abis[@]}"; do
    case $abi in
        arm64-v8a) target=aarch64-linux-android clang=aarch64-linux-android$API ;;
        armeabi-v7a) target=armv7-linux-androideabi clang=armv7a-linux-androideabi$API ;;
        x86_64) target=x86_64-linux-android clang=x86_64-linux-android$API ;;
        *) echo "Unknown ABI: $abi" >&2; exit 1 ;;
    esac
    prefix=CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$target")
    # 16 KB pages: newer 64-bit devices map libraries only with this alignment.
    env "${prefix}_LINKER=$toolchain/$clang-clang" \
        "${prefix}_RUSTFLAGS=-Clink-arg=-Wl,-z,max-page-size=16384" \
        "CC_${target//-/_}=$toolchain/$clang-clang" "AR_${target//-/_}=$toolchain/llvm-ar" \
        cargo build --locked --release -p gui-godot --target "$target"
    mkdir -p "$stage/lib/$target"
    "$toolchain/llvm-strip" --strip-unneeded -o "$stage/lib/$target/libgui_godot.so" "$target_dir/$target/release/libgui_godot.so"
done

# The editor resolves the SkatApp class from a library of its own platform.
cargo build --locked --release -p gui-godot
cp "$target_dir/release/libgui_godot.so" "$stage/lib/"

cp godot/*.gd godot/*.tscn godot/project.godot "$stage/"
cp -r assets/i18n assets/portraits assets/godot assets/models "$stage/assets/"
cp -r assets/cards/back.svg assets/cards/german assets/cards/french2 assets/cards/french4 "$stage/assets/cards/"
cp THIRD-PARTY-NOTICES LICENSE LICENSE-ASSETS "$stage/assets/"
find "$stage/assets" -name '*.svg' -exec sh -c 'for f; do mv "$f" "${f%.svg}.svgraw"; done' sh {} +
cp assets/android/*.png "$stage/icon/"
sed -e 's#res://\.\./target/\([a-z0-9_]*-linux-android[a-z]*\)/release/#res://lib/\1/#' \
    -e 's#res://\.\./target/\(debug\|release\)/#res://lib/#' godot/grand_coach.gdextension >"$stage/grand_coach.gdextension"
printf 'res://grand_coach.gdextension\n' >"$stage/.godot/extension_list.cfg"
sed -e "s/@VERSION@/$version/" -e "s#^version/code=.*#version/code=$code#" godot/export_presets.cfg >"$stage/export_presets.cfg"
for abi in arm64-v8a armeabi-v7a x86_64; do
    if [[ " ${abis[*]} " == *" $abi "* ]]; then on=true; else on=false; fi
    sed -i "s#^architectures/$abi=.*#architectures/$abi=$on#" "$stage/export_presets.cfg"
done

name=grand-coach-$version-android.apk
"$JAVA_HOME/bin/keytool" -genkeypair -keystore "$work/debug.keystore" -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Grand-Coach throwaway" 2>/dev/null
if [ -z "${GODOT_ANDROID_KEYSTORE_RELEASE_PATH:-}" ]; then
    name=grand-coach-$version-android-unofficial.apk
    export GODOT_ANDROID_KEYSTORE_RELEASE_PATH=$work/debug.keystore
    export GODOT_ANDROID_KEYSTORE_RELEASE_USER=androiddebugkey GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD=android
fi
cat >"$XDG_CONFIG_HOME/godot/editor_settings-4.5.tres" <<SETTINGS
[gd_resource type="EditorSettings" format=3]

[resource]
export/android/java_sdk_path = "$JAVA_HOME"
export/android/android_sdk_path = "$ANDROID_HOME"
export/android/debug_keystore = "$work/debug.keystore"
export/android/debug_keystore_user = "androiddebugkey"
export/android/debug_keystore_pass = "android"
SETTINGS

export GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD
run() { # log arguments...
    local log=$1
    shift
    timeout --kill-after=10 900 "$godot" --headless "$@" >"$log" 2>&1 || {
        cat "$log"
        exit 1
    }
}
run "$work/import.log" --editor --path "$stage" --import --quit
# Exported beside the target first, so a failed export never leaves an old APK as the result.
run "$work/export.log" --path "$stage" --export-release Android "$work/$name"
if [ ! -f "$work/$name" ] || grep -q 'SCRIPT ERROR\|Parse Error' "$work/import.log" "$work/export.log"; then
    cat "$work/import.log" "$work/export.log"
    echo "no usable APK exported" >&2
    exit 1
fi
export PATH=$JAVA_HOME/bin:$PATH
python3 -B scripts/android_package.py record "$work/$name" --abis "${abis[@]}" --build "$build" --commit "$commit" "${clean[@]}"
mv -f "$work/$name" "$work/$name.sha256" "$work/$name.manifest.json" "$out/"
ls -l "$out/$name"
