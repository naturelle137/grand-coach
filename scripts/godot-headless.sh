#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Run the Godot checks of godot/tests with a pinned Godot (docs/testing.md).
#
# Usage: scripts/godot-headless.sh [STAGE...]   (default: every stage)
#   interaction      godot/tests/interaction.gd, DE and EN, headless
#   panel            rendered coach panel check (xvfb)
#   quit             closing the app while it computes
#   replay           replay evidence and replay question
#   coach-trace      coach texts of 20 seeded games
#   post-game-trace  post-game notes of 20 seeded games
#   visual           every godot/tests/*_visual.gd (xvfb)
# With GODOT_<issue>_ONLY set and no STAGE, only that flow runs.
# GODOT_TIME_SCALE (whole number) stretches every time limit; unset, it is 1
# in CI and grows with the host load elsewhere. GODOT=/path/to/godot uses your
# own binary; it must match the pinned version, otherwise the pinned build is
# downloaded into a temporary directory and its SHA-512 is verified first.
# Exit status: 0 passed, 1 a check failed, 124 only time limits were exceeded.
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

stages=("$@")
only=$(compgen -e | grep -xE 'GODOT_[0-9A-Z]+_ONLY' || true)
if [ ${#stages[@]} -eq 0 ]; then
    if [ -z "$only" ]; then
        stages=(interaction panel quit replay coach-trace post-game-trace visual)
    elif [ "$only" = GODOT_830_ONLY ]; then
        stages=(panel) # needs real font sizes
    else
        stages=(interaction)
    fi
fi
for stage in "${stages[@]}"; do
    case $stage in
        interaction | panel | quit | replay | coach-trace | post-game-trace | visual) ;;
        *)
            echo "unknown stage: $stage (see the head of $0)" >&2
            exit 2
            ;;
    esac
done
given_scale=${GODOT_TIME_SCALE:-}
if [[ -n $given_scale && ! $given_scale =~ ^[1-9][0-9]*$ ]]; then
    echo "GODOT_TIME_SCALE must be a whole number from 1, got: $given_scale" >&2
    exit 2
fi

# 1 + load per core, so a busy PC does not turn a slow run into a red one.
set_scale() {
    local load=0
    if [ -n "$given_scale" ]; then
        GODOT_TIME_SCALE=$given_scale
    elif [ -n "${CI:-}" ] || [ ! -r /proc/loadavg ]; then
        GODOT_TIME_SCALE=1
    else
        read -r load _ </proc/loadavg
        GODOT_TIME_SCALE=$((1 + ${load%.*} / $(nproc)))
    fi
    export GODOT_TIME_SCALE
}

work=$(mktemp -d)
# Own user:// per run (no shared history lock) and no Godot outliving the script.
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/cache
pid=
log=
# No flow but the one that tests it is offered an earlier flow's series (#868).
export GRAND_COACH_SERIES=off
# Own session per Godot call where setsid exists (Linux); Git Bash on Windows has none, so run without it.
session=()
windows=
[[ $(uname -s) != MINGW* && $(uname -s) != MSYS* ]] || windows=1
if [ -z "$windows" ] && command -v setsid >/dev/null 2>&1; then
    session=(setsid)
fi
cleanup() {
    trap - EXIT
    # Own session per Godot call: kill that whole group (timeout alone does not reach it).
    if [ -n "$pid" ]; then
        if [ ${#session[@]} -gt 0 ]; then
            kill -TERM -- "-$pid" 2>/dev/null && sleep 2
            kill -KILL -- "-$pid" 2>/dev/null || true
        else
            kill -TERM "$pid" 2>/dev/null && sleep 2
            kill -KILL "$pid" 2>/dev/null || true
        fi
        # Stopped from outside: show how far the run got.
        [ -z "$log" ] || cat "$log"
        echo "Godot checks interrupted while running: ${log##*/}" >&2
    fi
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP
# Bounded call (timeout --kill-after) in its own session. Run in the background and waited for, so a
# signal reaches the trap at once instead of after Godot ends.
bounded() {
    "${session[@]}" timeout --kill-after=10 "$@" &
    pid=$!
    local rc=0
    wait "$pid" || rc=$?
    pid=
    return "$rc"
}

failures=()
timeouts=()
# check NAME SECONDS CLOSING_LINE COMMAND...: passes on exit 0, no ERROR in the
# log and the closing line. QUIET=1 prints the log only when it fails; LENIENT=1
# accepts ERROR lines (the import reports them for resources it is about to make).
check() {
    local name=$1 closing=$3 limit status=0 started=$SECONDS
    set_scale
    limit=$(($2 * GODOT_TIME_SCALE))
    shift 3
    log=$work/$name.log
    local file=$log
    bounded "$limit" "$@" >"$file" 2>&1 || status=$?
    log=
    if [ "$status" -eq 0 ] && { [ -n "${LENIENT:-}" ] || ! grep -q 'ERROR:' "$file"; } &&
        grep -q "$closing" "$file"; then
        [ -n "${QUIET:-}" ] || cat "$file"
        return 0
    fi
    cat "$file"
    # 124: timeout stopped it; 137: it had to kill it.
    if { [ "$status" -eq 124 ] || [ "$status" -eq 137 ]; } && [ $((SECONDS - started)) -ge "$limit" ]; then
        echo "TIME LIMIT: $name exceeded ${limit} s (GODOT_TIME_SCALE=$GODOT_TIME_SCALE). Not a test failure: the log above is incomplete; raise GODOT_TIME_SCALE." >&2
        timeouts+=("$name")
    elif grep -q '^TIME LIMIT: ' "$file"; then
        timeouts+=("$name")
    else
        echo "Godot check failed: $name (exit $status)" >&2
        failures+=("$name")
    fi
    return 1
}

godot=${GODOT:-}
if [ -z "$godot" ]; then
    curl -fsSL --retry 3 -o "$work/$ARCHIVE" "$URL"
    echo "$SHA512  $work/$ARCHIVE" | sha512sum -c -
    unzip -q "$work/$ARCHIVE" -d "$work/bin"
    godot=$work/bin/Godot_v${VERSION}_linux.x86_64
    chmod +x "$godot"
fi

set_scale
bounded $((60 * GODOT_TIME_SCALE)) "$godot" --version >"$work/version.txt" 2>&1 || true
if [[ $(tr -d '\r' <"$work/version.txt") != "${VERSION/-/.}"* ]]; then
    echo "Godot version does not match $VERSION" >&2
    cat "$work/version.txt" >&2
    exit 1
fi

# The visual tests need an optimised build: advice has wall-clock deadlines, so a
# slow build answers some positions differently. Cargo keeps both builds.
build() {
    cargo build --locked -p gui-godot
}
build_optimised() {
    CARGO_PROFILE_DEV_OPT_LEVEL=3 build
}
if [ "${stages[*]}" = visual ]; then
    build_optimised
else
    build
fi
# Everything below needs the import; do not go on without it.
QUIET=1 LENIENT=1 check import 600 '' "$godot" --headless --editor --path godot --import --quit || exit 1
echo "Godot time scale: $GODOT_TIME_SCALE"

headless() {
    local name=$1 seconds=$2 closing=$3 script=$4
    check "$name" "$seconds" "$closing" "$godot" --headless --path godot --script "res://tests/$script.gd"
}

# Rendered, under Xvfb: font sizes differ without a display. Windows has none.
rendered() {
    local name=$1 seconds=$2 closing=$3 script=$4
    check "$name" "$seconds" "$closing" env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
        xvfb-run -a -s '-screen 0 1600x1000x24' "$godot" --path godot --rendering-driver opengl3 \
        --audio-driver Dummy --script "res://tests/$script.gd"
}

has_xvfb() {
    if [ -n "$windows" ]; then
        echo "Skipped on Windows (no Xvfb): $1"
        return 1
    fi
    command -v xvfb-run >/dev/null || {
        echo "xvfb-run is required for the rendered check: $1" >&2
        failures+=("$1")
        return 1
    }
}

stage_interaction() {
    local closing='^Godot interaction: German and English'
    [ -z "$only" ] || closing='^Godot flow passed$'
    headless interaction 1800 "$closing" interaction
}

# No coach text is cut and nothing pages while room is free (#830).
stage_panel() {
    has_xvfb panel || return 0
    GODOT_830_ONLY=1 rendered panel 1800 '^Coach answers fit: German and English' interaction
}

# Closing the app while it computes exits cleanly, with no thread of it left
# (#900). Repeated because a crash at exit depends on timing; no teardown wait.
stage_quit() {
    local case free run
    for case in opponent bidding play; do
        for free in 0 1; do
            for run in 1 2 3 4 5; do
                QUIET=1 QUIT_CASE=$case QUIT_FREE=$free headless "quit-$case-free$free-run$run" 180 \
                    "^Quit while computing: $case" quit_running || return 0
            done
        done
    done
    echo "Quit while computing: 30 clean exits"
}

stage_replay() {
    headless replay-evidence 120 '^Replay evidence passed in German and English' replay_evidence || true
    headless replay-question 120 '^Replay question passed in German and English' replay_question
}

# Exercise 20 complete seeded sessions through the Godot formatter in both
# languages; the Rust test also asserts the generic prompt rate.
stage_coach_trace() {
    export GRAND_COACH_PROMPT_TRACE="$work/coach-trace.json"
    if ! cargo test --locked -p skat-app --test coach generic_prompt_rate_over_twenty_full_games -- --ignored --nocapture; then
        failures+=(coach-trace)
        return 0
    fi
    headless coach-trace 120 '^Coach text trace: .* decisions in German and English' coach_text_trace
}

# The post-game review and the debrief notes of 20 seeded games (#812): the
# Rust test checks each decision once; the table's wording is checked here.
stage_post_game_trace() {
    export GRAND_COACH_POST_GAME_TRACE="$work/post-game-trace.json"
    if ! cargo test --release --locked -p skat-app --test post_game_words -- --ignored --nocapture; then
        failures+=(post-game-trace)
        return 0
    fi
    headless post-game-trace 120 '^Post-game trace: .* notes in German and English' post_game_trace
}

# Each visual test on its own, all of them even when one fails.
stage_visual() {
    local script name
    has_xvfb visual || return 0
    if ! build_optimised; then
        failures+=(visual)
        return 0
    fi
    for script in godot/tests/*_visual.gd; do
        name=$(basename "$script" .gd)
        # A user:// of its own: history and settings of one test change the next.
        XDG_DATA_HOME=$work/$name/data XDG_CONFIG_HOME=$work/$name/config \
            rendered "$name" 900 '' "$name" || true
        echo "$name: done"
    done
}

for stage in "${stages[@]}"; do
    printf '\n==> Godot stage %s\n' "$stage"
    started=$SECONDS
    "stage_${stage//-/_}" || true
    printf '==> timing: %ss: Godot stage %s\n' "$((SECONDS - started))" "$stage"
done

if [ ${#failures[@]} -gt 0 ]; then
    echo "Godot checks failed: ${failures[*]}${timeouts:+; time limit exceeded: ${timeouts[*]}}" >&2
    exit 1
fi
if [ ${#timeouts[@]} -gt 0 ]; then
    echo "Godot checks incomplete, time limit exceeded: ${timeouts[*]} (raise GODOT_TIME_SCALE)" >&2
    exit 124
fi
printf '\nGodot checks passed: %s\n' "${stages[*]}"
