#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Run godot/tests/interaction.gd (DE and EN) headless with a pinned Godot.
# Usage: scripts/godot-headless.sh   (set GODOT=/path/to/godot to use your own;
# it must match the pinned version, otherwise the pinned build is downloaded
# into a temporary directory and its SHA-512 is verified first).
set -euo pipefail

VERSION=4.5.1-stable
# From https://github.com/godotengine/godot-builds/releases/download/4.5.1-stable/SHA512-SUMS.txt
SHA512=5bccbed65a94b82c7c319fdb15719ee8113a6e503976cc54e16f1c61fe95f3d74e5e40b8449b5bb89ff7f424574c20af01a4f5ef08b389e4dc338b245185b0b9
ARCHIVE=Godot_v${VERSION}_linux.x86_64.zip
URL=https://github.com/godotengine/godot-builds/releases/download/${VERSION}/${ARCHIVE}

cd "$(dirname "$0")/.."
grep -q "PackedStringArray(\"${VERSION%.*}\")" godot/project.godot || {
    echo "godot/project.godot features do not match pinned Godot $VERSION" >&2
    exit 1
}

work=$(mktemp -d)
# Own user:// per run (no shared history lock) and no Godot outliving the script.
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/cache
gdpid=
# No flow but the one that tests it is offered an earlier flow's series (#868).
export GRAND_COACH_SERIES=off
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

godot=${GODOT:-}
if [ -z "$godot" ]; then
    curl -fsSL --retry 3 -o "$work/$ARCHIVE" "$URL"
    echo "$SHA512  $work/$ARCHIVE" | sha512sum -c -
    unzip -q "$work/$ARCHIVE" -d "$work/bin"
    godot=$work/bin/Godot_v${VERSION}_linux.x86_64
    chmod +x "$godot"
fi

gd 60 --version >"$work/version.txt" 2>&1 || true
if [[ $(tr -d '\r' <"$work/version.txt") != "${VERSION/-/.}"* ]]; then
    echo "Godot version does not match $VERSION" >&2
    cat "$work/version.txt" >&2
    exit 1
fi

cargo build --locked -p gui-godot
gd 600 --headless --editor --path godot --import --quit >"$work/import.log" 2>&1 || {
    cat "$work/import.log"
    exit 1
}
status=0
gd 1800 --headless --path godot --script res://tests/interaction.gd >"$work/run.log" 2>&1 || status=$?
cat "$work/run.log"
# A failed assert prints SCRIPT ERROR but leaves the exit code at 0.
if [ "$status" -ne 0 ] || grep -q 'ERROR:' "$work/run.log" ||
    ! grep -q '^Godot interaction: German and English' "$work/run.log"; then
    echo "Godot interaction test failed (exit $status)" >&2
    exit 1
fi

# No coach text is cut and nothing pages while room is free (#830): font sizes
# differ without a display, so this runs rendered. Windows has no Xvfb.
if [[ $(uname -s) != MINGW* && $(uname -s) != MSYS* ]]; then
    command -v xvfb-run >/dev/null || {
        echo "xvfb-run is required for the rendered coach panel check" >&2
        exit 1
    }
    status=0
    GODOT_830_ONLY=1 timeout --kill-after=10 1800 env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
        xvfb-run -a -s '-screen 0 1600x1000x24' "$godot" --path godot --rendering-driver opengl3 \
        --audio-driver Dummy --script res://tests/interaction.gd >"$work/fit.log" 2>&1 || status=$?
    cat "$work/fit.log"
    if [ "$status" -ne 0 ] || grep -q 'ERROR:' "$work/fit.log" ||
        ! grep -q '^Coach answers fit: German and English' "$work/fit.log"; then
        echo "Godot rendered coach panel check failed (exit $status)" >&2
        exit 1
    fi
fi

# Closing the app while it computes exits cleanly, with no thread of it left
# (#900). Repeated because a crash at exit depends on timing; no teardown wait.
for case in opponent bidding play; do
    for free in 0 1; do
        for run in 1 2 3 4 5; do
            status=0
            QUIT_CASE=$case QUIT_FREE=$free gd 180 --headless --path godot \
                --script res://tests/quit_running.gd >"$work/quit.log" 2>&1 || status=$?
            if [ "$status" -ne 0 ] || grep -q 'ERROR:' "$work/quit.log" ||
                ! grep -q "^Quit while computing: $case" "$work/quit.log"; then
                cat "$work/quit.log"
                echo "Godot quit-while-computing check failed: $case, free=$free, run $run (exit $status)" >&2
                exit 1
            fi
        done
    done
done
echo "Quit while computing: 30 clean exits"

status=0
gd 120 --headless --path godot --script res://tests/replay_evidence.gd >"$work/replay.log" 2>&1 || status=$?
cat "$work/replay.log"
if [ "$status" -ne 0 ] || grep -q 'SCRIPT ERROR' "$work/replay.log" ||
    ! grep -q '^Replay evidence passed in German and English' "$work/replay.log"; then
    echo "Godot replay evidence test failed (exit $status)" >&2
    exit 1
fi

status=0
gd 120 --headless --path godot --script res://tests/replay_question.gd >"$work/question.log" 2>&1 || status=$?
cat "$work/question.log"
if [ "$status" -ne 0 ] || grep -q 'SCRIPT ERROR' "$work/question.log" ||
    ! grep -q '^Replay question passed in German and English' "$work/question.log"; then
    echo "Godot replay question test failed (exit $status)" >&2
    exit 1
fi

# Exercise 20 complete seeded sessions through the Godot formatter in both
# languages; the Rust test also asserts the generic prompt rate.
export GRAND_COACH_PROMPT_TRACE="$work/coach-trace.json"
cargo test --locked -p skat-app --test coach generic_prompt_rate_over_twenty_full_games -- --ignored --nocapture
status=0
timeout 120 "$godot" --headless --path godot --script res://tests/coach_text_trace.gd >"$work/coach-trace.log" 2>&1 || status=$?
cat "$work/coach-trace.log"
if [ "$status" -ne 0 ] || grep -q 'ERROR:' "$work/coach-trace.log" ||
    ! grep -q '^Coach text trace: .* decisions in German and English' "$work/coach-trace.log"; then
    echo "Godot coach text trace failed (exit $status)" >&2
    exit 1
fi

# The post-game review and the debrief notes of 20 seeded games (#812): the
# Rust test checks each decision once; the table's wording is checked here.
export GRAND_COACH_POST_GAME_TRACE="$work/post-game-trace.json"
cargo test --release --locked -p skat-app --test post_game_words -- --ignored --nocapture
status=0
timeout 120 "$godot" --headless --path godot --script res://tests/post_game_trace.gd >"$work/post-game.log" 2>&1 || status=$?
cat "$work/post-game.log"
if [ "$status" -ne 0 ] || grep -q 'ERROR:' "$work/post-game.log" ||
    ! grep -q '^Post-game trace: .* notes in German and English' "$work/post-game.log"; then
    echo "Godot post-game trace failed (exit $status)" >&2
    exit 1
fi
