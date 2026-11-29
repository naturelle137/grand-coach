#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Emulated target profile for the packaged learned-engine measurement (#423, Linux).

Applies the board-decided profile on the i9-10900K, then runs
`package-measure.py` under it: CPU affinity to physical cores 0-5 with one
thread per core (the `taskset -c 0-5` equivalent, inherited by all child
processes), GUI processes on the Intel iGPU (`DRI_PRIME`), no clock cap.
The result is always classified proxy: it is **emulated target profile on
i9-10900K, not physical target hardware**. SMT cannot be disabled without
root, so the sibling threads stay available to other host processes.

    python3 -B scripts/emulated-target.py --check
    python3 -B scripts/emulated-target.py ARCHIVE --out NEW_DIR --runs 5 --gui-delay 20

`--check` only verifies the profile (topology, render nodes) and exits.
The iGPU claim rests on /proc/PID/fdinfo of the GUI processes: the DRM client
PCI device and its render-engine time. Without that proof the record says so.
"""

import argparse
import importlib.util
import json
import os
import sys
from pathlib import Path

CORES = range(6)
IGPU = "0000:00:02.0"
MACHINE = "EMULATED TARGET PROFILE on i9-10900K (cores 0-5, no SMT siblings, Intel UHD 630); not physical target hardware"


def siblings(cpu):
    text = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list").read_text().strip()
    return {int(part) for chunk in text.split(",") for part in ([chunk] if "-" not in chunk else map(str, range(int(chunk.split("-")[0]), int(chunk.split("-")[1]) + 1)))}


def profile_errors(cores=CORES, sibling_sets=None, render_nodes=None):
    """Reasons the profile cannot be applied; empty when it is sound."""
    sets = sibling_sets if sibling_sets is not None else {c: siblings(c) for c in cores}
    nodes = render_nodes if render_nodes is not None else {p.name for p in Path("/dev/dri/by-path").glob("*-render")}
    errors = []
    for cpu in cores:
        if sets[cpu] & (set(cores) - {cpu}):
            errors.append(f"cpu{cpu} shares a core with another selected cpu: {sorted(sets[cpu])}")
    if f"pci-{IGPU}-render" not in nodes:
        errors.append(f"no render node for {IGPU}")
    return errors


def apply_profile():
    errors = profile_errors()
    if errors:
        raise SystemExit("profile not applicable: " + "; ".join(errors))
    os.sched_setaffinity(0, set(CORES))
    os.environ["DRI_PRIME"] = "pci-" + IGPU.replace(":", "_").replace(".", "_")
    return {"cpus_allowed": sorted(os.sched_getaffinity(0)),
            "thread_siblings": {c: sorted(siblings(c)) for c in CORES},
            "smt": "siblings stay online (not switchable without root); unselected siblings and other host processes may use them",
            "clock_cap": "none (cpufreq limits need root)",
            "dri_prime": os.environ["DRI_PRIME"], "igpu": IGPU}


def load_measure():
    spec = importlib.util.spec_from_file_location("package_measure", Path(__file__).with_name("package-measure.py"))
    module = importlib.util.module_from_spec(spec)
    sys.path.insert(0, str(Path(__file__).parent))
    spec.loader.exec_module(module)
    return module


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--gui-delay", type=float, default=20)
    parser.add_argument("--check", action="store_true", help="verify the profile and exit")
    args = parser.parse_args()
    profile = apply_profile()
    if args.check:
        print(json.dumps(profile, indent=2))
        return
    if not args.archive or not args.out:
        parser.error("ARCHIVE and --out are required without --check")
    out = args.out
    sys.argv = ["package-measure.py", str(args.archive), "--out", str(out), "--classification", "proxy",
                "--machine", MACHINE, "--runs", str(args.runs), "--gui-delay", str(args.gui_delay)]
    load_measure().main()
    gui = [json.loads(line) for line in (out / "gui.jsonl").read_text().splitlines()] if args.gui_delay else []
    seen = {}
    for run in gui:
        for device, ns in run["drm_render_ns_by_pdev"].items():
            seen[device] = max(ns, seen.get(device, 0))
    profile["igpu_proof"] = {"drm_render_ns_by_pdev": seen, "proven": seen.get(IGPU, 0) > 0 and set(seen) == {IGPU},
                             "method": "max drm-engine-render ns per drm-pdev in /proc/PID/fdinfo of every GUI process, polled every 0.25 s"}
    record = json.loads((out / "measurement.json").read_text())
    record["emulated_target_profile"] = profile
    record["label"] = "emulated target profile on i9-10900K, not physical target hardware"
    (out / "measurement.json").write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps(profile["igpu_proof"], indent=2))


if __name__ == "__main__":
    main()
