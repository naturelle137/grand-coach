#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Draw the real launch scene of the exported Godot app and save it as a PNG.
# Usage: scripts/godot-capture.sh EXPORT_DIR OUT_PNG
# Not headless: the exported executable starts with `-- --smoke --capture=PNG`
# (godot/smoke.gd) and saves its viewport after a few presented frames.
# Software rendering only (the CI runners have no GPU): Linux: compatibility OpenGL on Xvfb and Mesa
# llvmpipe; Windows: the pinned Mesa llvmpipe OpenGL of
# .github/workflows/package-rc.yml, else D3D12 on WARP; Mesa is kept in a scratch copy of the executable
# so no Mesa DLL ends up in the export. Fails on a run error, a missing
# image, a wrong size or a blank image (scripts/png-check.py); nothing is
# copied or drawn as a stand-in.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
export_dir=$(cd "$1" && pwd)
mkdir -p "$(dirname "$2")"
out=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
WIDTH=1152 HEIGHT=648
MESA_URL=https://github.com/pal1000/mesa-dist-win/releases/download/26.2.6/mesa3d-26.2.6-release-mingw.7z
MESA_SHA256=da0f71d9181b672c1918f3c342f11118c687f6059a46b16502845160733cc388

work=$(mktemp -d)
trap 'pkill -TERM -P $$ 2>/dev/null && sleep 2; pkill -KILL -P $$ 2>/dev/null || true; rm -rf "$work"' EXIT
trap 'exit 130' INT TERM HUP
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/cache
rm -f "$out"
capture_ok() {
    [ "$status" -eq 0 ] &&
        ! grep -q 'SCRIPT ERROR\|SMOKE failed' "$work/run.log" &&
        grep -q '^CAPTURE ok ' "$work/run.log" &&
        python3 -B "$root/scripts/png-check.py" "$out" "$WIDTH" "$HEIGHT"
}

status=0
case "$(uname -s)" in
    Linux*)
        (cd "$export_dir" && timeout --kill-after=10 120 xvfb-run -a -s "-screen 0 ${WIDTH}x${HEIGHT}x24" \
            ./grand-coach.x86_64 --rendering-method gl_compatibility --rendering-driver opengl3 --resolution "${WIDTH}x${HEIGHT}" -- --smoke "--capture=$out") >"$work/run.log" 2>&1 || status=$?
        cat "$work/run.log"
        ;;
    MINGW*|MSYS*)
        APPDATA=$(cygpath -w "$work/data")
        export APPDATA LOCALAPPDATA=$APPDATA GALLIUM_DRIVER=llvmpipe
        curl -fsSL --retry 3 -o "$work/mesa.7z" "$MESA_URL"
        echo "$MESA_SHA256  $work/mesa.7z" | sha256sum -c -
        7z x "$work/mesa.7z" "-o$work/mesa" -y >/dev/null
        mkdir "$work/app"
        cp -r "$export_dir/." "$work/app/"  # executables and the gdext library beside them
        cp "$work/mesa/x64/opengl32.dll" "$work/mesa/x64/libgallium_wgl.dll" "$work/app/"
        # Two software renderers; the first run that draws a real image counts,
        # failures of both are printed.
        for renderer in "--rendering-method gl_compatibility --rendering-driver opengl3" "--rendering-method forward_plus --rendering-driver d3d12"; do
            status=0
            # shellcheck disable=SC2086
            (cd "$work/app" && timeout --kill-after=10 120 ./grand-coach.console.exe $renderer --resolution "${WIDTH}x${HEIGHT}" \
                -- --smoke "--capture=$(cygpath -w "$out")") >"$work/run.log" 2>&1 || status=$?
            echo "== $renderer (exit $status)"
            cat "$work/run.log"
            capture_ok && break
            rm -f "$out"
        done
        ;;
    *) echo "Unsupported platform: $(uname -s)" >&2; exit 1 ;;
esac
if ! capture_ok; then
    echo "Godot launch capture failed (exit $status)" >&2
    exit 1
fi
