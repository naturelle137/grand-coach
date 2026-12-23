#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Measure the exported Linux smoke game on an Xvfb display with Mesa lavapipe.
# Usage: scripts/godot-measure-rendered.sh [EXPORT_DIR]
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-target/godot-export}
out=$(cd "$out" && pwd)
work=$(mktemp -d)
trap 'pkill -TERM -P $$ 2>/dev/null && sleep 2; pkill -KILL -P $$ 2>/dev/null || true; rm -rf "$work"' EXIT
trap 'exit 130' INT TERM HUP
export XDG_DATA_HOME=$work/data XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/cache
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.x86_64.json}
status=0
(cd "$out" && timeout --kill-after=10 120 xvfb-run -a -s '-screen 0 1152x648x24' ./grand-coach.x86_64 --rendering-method mobile -- --smoke) >"$work/run.log" 2>&1 || status=$?
cat "$work/run.log"
if [ "$status" -ne 0 ] || grep -q 'SCRIPT ERROR\|SMOKE failed' "$work/run.log" ||
    ! grep -q '^SMOKE ok ' "$work/run.log" || ! grep -qi 'llvmpipe' "$work/run.log"; then
    echo "Rendered Godot smoke failed or lavapipe was not selected (exit $status)" >&2
    exit 1
fi
{
    echo "# proxy host: $(uname -srm), $(nproc) CPUs, Xvfb 1152x648x24, Mesa lavapipe"
    echo "# build: $(du -h "$out/grand-coach.x86_64" | cut -f1) $(sha256sum "$out/grand-coach.x86_64" | cut -d' ' -f1)"
    grep -E '^(Godot Engine|Vulkan|SMOKE ok )' "$work/run.log"
} >"$out/rendered-smoke.txt"
cat "$out/rendered-smoke.txt"
