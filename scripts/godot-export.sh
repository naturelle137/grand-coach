#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Reproducible headless native Linux or Windows export of the Godot frontend plus launch smoke.
# Usage: scripts/godot-export.sh [OUT_DIR]   (default: target/godot-export)
# Builds the release gdext library, exports godot/ with the pinned Godot 4.5.1
# and its export templates (SHA-512 verified; the only network access is the
# download of these two pinned archives, cached in GODOT_CACHE if set), starts
# the exported binary headless with `-- --smoke` (godot/smoke.gd: one game
# played to its result, then exit 0) and writes smoke.txt with the numbers.
# The numbers are proxy-host measurements (headless, no GPU, whatever machine
# runs this), not target-machine results. With NATIVE_RENDER_DIR set it then
# renders the launch scene non-headless in software and saves
# $NATIVE_RENDER_DIR/launch.png (scripts/godot-capture.sh). GODOT=/path/to/godot uses your own
# editor binary of the pinned version; templates are still downloaded.
set -euo pipefail

VERSION=4.5.1-stable
BASE=https://github.com/godotengine/godot-builds/releases/download/${VERSION}
# From ${BASE}/SHA512-SUMS.txt
case "$(uname -s)" in
    Linux*)
        platform=Linux
        editor=Godot_v${VERSION}_linux.x86_64
        editor_sha=5bccbed65a94b82c7c319fdb15719ee8113a6e503976cc54e16f1c61fe95f3d74e5e40b8449b5bb89ff7f424574c20af01a4f5ef08b389e4dc338b245185b0b9
        template=linux_release.x86_64
        library=libgui_godot.so
        executable=grand-coach.x86_64
        ;;
    MINGW*|MSYS*)
        platform=Windows
        editor=Godot_v${VERSION}_win64.exe
        editor_console=Godot_v${VERSION}_win64_console.exe
        editor_sha=ab84df90ead5a888530faaabe744a27678ef7635068883900174fae37f7fc6178d033b551d88963c7dc2466580915a582bbc79aca97c19085900655761f56a27
        template=windows_release_x86_64.exe
        library=gui_godot.dll
        executable=grand-coach.exe
        ;;
    *) echo "Unsupported platform: $(uname -s)" >&2; exit 1 ;;
esac
EDITOR_ARCHIVE=${editor}.zip
EDITOR_SHA512=$editor_sha
TEMPLATES_ARCHIVE=Godot_v${VERSION}_export_templates.tpz
TEMPLATES_SHA512=8a65c73541184fbcf1a7afedb37c9c15ed0f3babdaafe36ff47ccc515548ac84bc7563ba5b94c253e6085b121ac608b7e03d35dfc0b2c8c690a646a8755b57e5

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
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/cache
gdpid=
# Own session per Godot call where setsid exists (Linux); Git Bash on Windows has none, so run without it.
session=()
if [[ $(uname -s) != MINGW* && $(uname -s) != MSYS* ]] && command -v setsid >/dev/null 2>&1; then
    session=(setsid)
fi
cleanup() {
    trap - EXIT
    # Own session per Godot call: kill that whole group (timeout alone does not reach it).
    if [ -n "$gdpid" ]; then
        if [ ${#session[@]} -gt 0 ]; then
            kill -TERM -- "-$gdpid" 2>/dev/null && sleep 2
            kill -KILL -- "-$gdpid" 2>/dev/null || true
        else
            kill -TERM "$gdpid" 2>/dev/null && sleep 2
            kill -KILL "$gdpid" 2>/dev/null || true
        fi
    fi
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP
# Bounded Godot call (timeout --kill-after) in its own session. Run in the background and waited for, so a
# signal reaches the trap at once instead of after Godot ends.
gd() {
    local limit=$1
    shift
    "${session[@]}" timeout --kill-after=10 "$limit" "$godot" "$@" &
    gdpid=$!
    local rc=0
    wait "$gdpid" || rc=$?
    gdpid=
    return "$rc"
}
cache=${GODOT_CACHE:-$work/cache}
mkdir -p "$cache"

fetch() { # archive sha512
    if [ -f "$cache/$1" ] && echo "$2  $cache/$1" | sha512sum -c - >/dev/null 2>&1; then
        return
    fi
    curl -fsSL --retry 3 -o "$cache/$1" "$BASE/$1"
    echo "$2  $cache/$1" | sha512sum -c -
}

# Extract selected members flat, or the whole editor archive when no members are given.
extract_zip() { # archive destination [members...]
    local archive=$1 destination=$2
    shift 2
    mkdir -p "$destination"
    if command -v unzip >/dev/null 2>&1; then
        if [ "$#" -gt 0 ]; then
            unzip -q -j "$archive" "$@" -d "$destination"
        else
            unzip -q "$archive" -d "$destination"
        fi
    else
        local python=python3
        command -v "$python" >/dev/null 2>&1 || python=python
        if [ "$platform" = Windows ]; then
            archive=$(cygpath -w "$archive")
            destination=$(cygpath -w "$destination")
        fi
        "$python" -c 'import pathlib, shutil, sys, zipfile
archive, destination, *members = sys.argv[1:]
with zipfile.ZipFile(archive) as z:
    if members:
        for member in members:
            with z.open(member) as source, open(pathlib.Path(destination) / pathlib.PurePosixPath(member).name, "wb") as target:
                shutil.copyfileobj(source, target)
    else:
        z.extractall(destination)' "$archive" "$destination" "$@"
    fi
}

godot=${GODOT:-}
if [ -z "$godot" ]; then
    fetch "$EDITOR_ARCHIVE" "$EDITOR_SHA512"
    extract_zip "$cache/$EDITOR_ARCHIVE" "$work/bin"
    godot=$work/bin/${editor_console:-$editor}
    chmod +x "$godot"
fi
gd 60 --version >"$work/version.txt" 2>&1 || true
if [[ $(tr -d '\r' <"$work/version.txt") != "${VERSION/-/.}"* ]]; then
    echo "Godot version does not match $VERSION" >&2
    cat "$work/version.txt" >&2
    exit 1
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
extract_zip "$cache/$TEMPLATES_ARCHIVE" "$templates" "templates/version.txt" "templates/$template"
if [ "$platform" = Windows ]; then
    extract_zip "$cache/$TEMPLATES_ARCHIVE" "$templates" templates/windows_release_x86_64_console.exe
fi

cargo build --locked --release -p gui-godot

# Staging project: the library and the bundled assets live inside res://.
stage=$work/project
mkdir -p "$stage/lib"
cp godot/*.gd godot/*.tscn godot/project.godot godot/export_presets.cfg "$stage/"
cp -r godot/tests "$stage/tests"
cp -r assets "$stage/assets"
rm -rf "$stage/assets/models" "$stage/assets/cards/god" "$stage/assets/cards/mephisto" "$stage/assets/cards/back.svg"
find "$stage/assets" -name '*.svg' -exec sh -c 'for f; do mv "$f" "${f%.svg}.svgraw"; done' sh {} +
cp "target/release/$library" "$stage/lib/"
sed 's#res://\.\./target/\(debug\|release\)/#res://lib/#' godot/grand_coach.gdextension >"$stage/grand_coach.gdextension"

# Load the extension before the first scan to avoid Godot's headless editor shutdown race.
mkdir -p "$stage/.godot"
printf 'res://grand_coach.gdextension\n' >"$stage/.godot/extension_list.cfg"
gd 600 --headless --editor --path "$stage" --import --quit >"$work/import.log" 2>&1 || {
    cat "$work/import.log"
    exit 1
}
rm -f "$out/$executable" "$out/grand-coach.console.exe"
gd 600 --headless --path "$stage" --export-release "$platform" "$out/$executable" >"$work/export.log" 2>&1 || {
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
(cd "$out" && timeout --kill-after=10 120 "./$smoke_executable" --headless -- --smoke) >"$work/smoke.log" 2>&1 || status=$?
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

# Real launch image (non-headless, software rendering); only when requested.
if [ -n "${NATIVE_RENDER_DIR:-}" ]; then
    "$root/scripts/godot-capture.sh" "$out" "$NATIVE_RENDER_DIR/launch.png"
fi
