#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Reproducible headless native Linux or Windows export of the Godot frontend plus launch smoke.
# Usage: scripts/godot-export.sh [OUT_DIR]   (default: target/godot-export)
# Builds the release gdext library, exports godot/ with the pinned Godot 4.4.1
# and its export templates (SHA-512 verified; the only network access is the
# download of these two pinned archives, cached in GODOT_CACHE if set), starts
# the exported binary headless with `-- --smoke` (godot/smoke.gd: one game
# played to its result, then exit 0) and writes smoke.txt with the numbers.
# The numbers are proxy-host measurements (headless, no GPU, whatever machine
# runs this), not target-machine results. GODOT=/path/to/godot uses your own
# editor binary of the pinned version; templates are still downloaded.
set -euo pipefail

VERSION=4.4.1-stable
BASE=https://github.com/godotengine/godot-builds/releases/download/${VERSION}
# From ${BASE}/SHA512-SUMS.txt
case "$(uname -s)" in
    Linux*)
        platform=Linux
        editor=Godot_v${VERSION}_linux.x86_64
        editor_sha=ef4e76880a514257175544952c61191106fdef3095b909bafed9fcbeb230c3e5533920a0f3012882dd4bbde83028a67549825794e2d2c3cf76eba7918b71370e
        template=linux_release.x86_64
        library=libgui_godot.so
        executable=grand-coach.x86_64
        ;;
    MINGW*|MSYS*)
        platform=Windows
        editor=Godot_v${VERSION}_win64.exe
        editor_console=Godot_v${VERSION}_win64_console.exe
        editor_sha=266978b803f7532edc69bdd5d8c4fdced0ea97aef1224a8879616398a2559e135520e186add06b532aa92bdfeecf6ac024634024de4b3abd69f6c34e6d6d0563
        template=windows_release_x86_64.exe
        library=gui_godot.dll
        executable=grand-coach.exe
        ;;
    *) echo "Unsupported platform: $(uname -s)" >&2; exit 1 ;;
esac
EDITOR_ARCHIVE=${editor}.zip
EDITOR_SHA512=$editor_sha
TEMPLATES_ARCHIVE=Godot_v${VERSION}_export_templates.tpz
TEMPLATES_SHA512=8f461c7d6e91a0fbabfc95b1e4ca70ff1732c6f2920956a16b086ec2a85b5f7e238baf4dbce60dcc5630fae3bcb9a1fa2ae2027b92cb495c02d082705715e441

cd "$(dirname "$0")/.."
root=$PWD
out=${1:-target/godot-export}
mkdir -p "$out"
out=$(cd "$out" && pwd)
grep -q "PackedStringArray(\"${VERSION%.*}\")" godot/project.godot || {
    echo "godot/project.godot features do not match pinned Godot $VERSION" >&2
    exit 1
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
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
    fetch "$EDITOR_ARCHIVE" "$EDITOR_SHA512"
    unzip -q "$cache/$EDITOR_ARCHIVE" -d "$work/bin"
    godot=$work/bin/${editor_console:-$editor}
    chmod +x "$godot"
fi
fetch "$TEMPLATES_ARCHIVE" "$TEMPLATES_SHA512"
# Isolated user data: templates go here and the smoke never touches real settings.
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/xdgcache
if [ "$platform" = Windows ]; then
    APPDATA=$(cygpath -w "$work/data")
    export APPDATA LOCALAPPDATA=$APPDATA
fi
templates=$XDG_DATA_HOME/godot/export_templates/${VERSION/-/.}
mkdir -p "$templates"
unzip -q -j "$cache/$TEMPLATES_ARCHIVE" "templates/version.txt" "templates/$template" -d "$templates"
if [ "$platform" = Windows ]; then
    unzip -q -j "$cache/$TEMPLATES_ARCHIVE" templates/windows_release_x86_64_console.exe -d "$templates"
fi

cargo build --locked --release -p gui-godot

# Staging project: the library and the bundled assets live inside res://.
stage=$work/project
mkdir -p "$stage/lib"
cp godot/*.gd godot/*.tscn godot/project.godot godot/export_presets.cfg "$stage/"
cp -r godot/tests "$stage/tests"
cp -r assets "$stage/assets"
rm -rf "$stage/assets/models" "$stage/assets/cards/french2" "$stage/assets/cards/french4" \
    "$stage/assets/cards/god" "$stage/assets/cards/mephisto" "$stage/assets/cards/back.svg"
find "$stage/assets" -name '*.svg' -exec sh -c 'for f; do mv "$f" "${f%.svg}.svgraw"; done' sh {} +
cp "target/release/$library" "$stage/lib/"
sed 's#res://\.\./target/\(debug\|release\)/#res://lib/#' godot/grand_coach.gdextension >"$stage/grand_coach.gdextension"

"$godot" --headless --editor --path "$stage" --import --quit >"$work/import.log" 2>&1 || {
    cat "$work/import.log"
    exit 1
}
rm -f "$out/$executable" "$out/grand-coach.console.exe"
"$godot" --headless --path "$stage" --export-release "$platform" "$out/$executable" >"$work/export.log" 2>&1 || {
    cat "$work/export.log"
    exit 1
}
[ -f "$out/$executable" ] || {
    cat "$work/export.log"
    echo "export produced no executable" >&2
    exit 1
}

cp THIRD-PARTY-NOTICES "$out/"

status=0
smoke_executable=$executable
if [ "$platform" = Windows ]; then smoke_executable=grand-coach.console.exe; fi
(cd "$out" && timeout 120 "./$smoke_executable" --headless -- --smoke) >"$work/smoke.log" 2>&1 || status=$?
cat "$work/smoke.log"
if [ "$status" -ne 0 ] || grep -q 'SCRIPT ERROR\|SMOKE failed' "$work/smoke.log" ||
    ! grep -q '^SMOKE ok ' "$work/smoke.log"; then
    echo "Godot launch smoke failed (exit $status)" >&2
    exit 1
fi
{
    echo "# proxy host: $(uname -srm), $(nproc) CPUs, headless (no GPU), Godot ${VERSION}"
    echo "# binary: $(du -h "$out/$executable" | cut -f1)  commit: $(git -C "$root" rev-parse --short HEAD)"
    grep '^SMOKE ok ' "$work/smoke.log"
} >"$out/smoke.txt"
cat "$out/smoke.txt"
