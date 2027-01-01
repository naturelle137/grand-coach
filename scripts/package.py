#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Build, verify and smoke-test portable archives using only the standard library."""

import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
LEGAL = ("LICENSE", "LICENSE-ASSETS", "THIRD-PARTY-NOTICES", "Cargo.lock")
# Shipped beside the executable, where the app looks for `assets/models` (D-63).
PRE_PLAY = ("assets/models/pre-play.gcnn", "assets/models/pre-play.json")
# Godot frontend (#523): MIT licence text of the engine bundled in every exported binary.
GODOT_NOTICE = "assets/godot/GODOT-LICENSE.txt"
# Notices of the components inside the engine (its COPYRIGHT.txt).
GODOT_COPYRIGHT = "assets/godot/GODOT-COPYRIGHT.txt"
GODOT_VERSION = "4.5.1-stable"
MODELS = ("assets/models/card-play.gcnn", "assets/models/card-play.json", "assets/models/card-play.md")
# Format 1 as written by the earlier PR #133 build; the old events must survive a save.
LEGACY_HISTORY = {"format": 1, "next_attempt": 4,
                  "attempts": [{"id": 2, "kind": "Series"}],
                  "events": [{"attempt": 2, "event": {
                      "id": {"series": 7, "game": 1, "trick": 3}, "question": "TrumpfOutside",
                      "action": "Opportunity", "assistance": "AnswerBeforeReveal", "assisted": False}},
                      {"attempt": 2, "event": {
                          "id": {"series": 7, "game": 1, "trick": 3}, "question": "TrumpfOutside",
                          "action": {"Skip": {"disabled": False}}, "assistance": "AnswerBeforeReveal", "assisted": False}}]}


def run(*args, cwd=ROOT, **kwargs):
    return subprocess.check_output(args, cwd=cwd, text=True, encoding="utf-8", **kwargs).strip()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def runner_image(env):
    # A plain copy of Windows os.environ has upper-case keys.
    values = {key.upper(): value for key, value in env.items()}
    return {key: values.get(key.upper(), "") for key in ("ImageOS", "ImageVersion")}


def models(root):
    """Require the model, its training manifest and card; the recorded hash must match."""
    data = {name: (root / name).read_bytes() for name in MODELS}
    if not all(data.values()):
        raise ValueError("missing/empty model file")
    recorded = json.loads(data[MODELS[1]])
    if recorded["model_sha256"] != digest(data[MODELS[0]]) or recorded["model_bytes"] != len(data[MODELS[0]]):
        raise ValueError("model differs from its training manifest")
    for key in ("recipe", "engine_commit", "campaign", "selection", "supervised_start", "source_provenance_sha256"):
        if not recorded.get(key):
            raise ValueError(f"training manifest lacks {key}")
    if recorded.get("licence") != "CC-BY-SA-4.0":
        raise ValueError("training manifest licence is not CC-BY-SA-4.0")
    card = data[MODELS[2]].decode("utf-8")
    if "## Recipe and provenance" not in card or "## Evidence and limits" not in card or "CC BY-SA 4.0" not in card:
        raise ValueError("model card lacks provenance, limits or licence")
    pre = {name: (root / name).read_bytes() for name in PRE_PLAY}
    if not all(pre.values()):
        raise ValueError("missing/empty pre-play model file")
    recorded = json.loads(pre[PRE_PLAY[1]])
    if recorded["model_sha256"] != digest(pre[PRE_PLAY[0]]) or recorded["model_bytes"] != len(pre[PRE_PLAY[0]]):
        raise ValueError("pre-play model differs from its manifest")
    if recorded.get("licence") != "CC-BY-SA-4.0":
        raise ValueError("pre-play manifest licence is not CC-BY-SA-4.0")
    return [*MODELS, *PRE_PLAY]


def notices(root):
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    expected = {f"{p['name']} {p['version']}" for p in lock["package"] if "source" in p}
    text = (root / "THIRD-PARTY-NOTICES").read_text(encoding="utf-8")
    actual = set(re.findall(r"^== (.+) ==$", text, re.M))
    actual = {s for s in actual if not s.startswith("Appendix")}
    if expected != actual:
        raise ValueError("THIRD-PARTY-NOTICES does not match Cargo.lock")


def godot_notices(root, files):
    """The Godot engine (MIT) and godot-rust (MPL-2.0, via Cargo.lock) notices ship with the Godot package."""
    text = (root / GODOT_NOTICE).read_text(encoding="utf-8")
    if "Godot Engine contributors" not in text or "Permission is hereby granted, free of charge" not in text:
        raise ValueError("Godot MIT licence notice is incomplete")
    lines = (root / "THIRD-PARTY-NOTICES").read_text(encoding="utf-8").splitlines()
    if not any(line.startswith("- godot ") and "(MPL-2.0)" in line for line in lines):
        raise ValueError("godot-rust MPL-2.0 notice missing from THIRD-PARTY-NOTICES")


def linux_libraries(binary):
    libraries = run("ldd", str(binary))
    if "not found" in libraries:
        raise ValueError("missing native runtime library")
    # ASLR addresses vary per invocation; retain names/paths, not addresses.
    return re.sub(r" \(0x[0-9a-f]+\)", "", libraries)


def archive_bytes(files, windows, epoch, executables=("grand-coach",)):
    """Stable ordering, modes, owners and timestamps, independent of staging paths."""
    output = io.BytesIO()
    if windows:
        with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
            for name, data in sorted(files.items()):
                info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                info.compress_type = zipfile.ZIP_DEFLATED
                archive.writestr(info, data)
    else:
        with gzip.GzipFile(fileobj=output, mode="wb", filename="", mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w", format=tarfile.USTAR_FORMAT) as archive:
                for name, data in sorted(files.items()):
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    info.mode = 0o755 if name in executables else 0o644
                    info.mtime = epoch
                    archive.addfile(info, io.BytesIO(data))
    return output.getvalue()


def read_archive(path, data=None):
    files = {}
    source = io.BytesIO(data) if data is not None else path
    if path.suffix == ".zip":
        with zipfile.ZipFile(source) as archive:
            entries = [(i.filename, archive.read(i)) for i in archive.infolist()]
    else:
        with tarfile.open(fileobj=source, mode="r:gz") if data is not None else tarfile.open(path, "r:gz") as archive:
            entries = []
            for entry in archive:
                if not entry.isfile():
                    raise ValueError("archive must contain regular files only")
                entries.append((entry.name, archive.extractfile(entry).read()))
    for name, data in entries:
        p = PurePosixPath(name)
        if p.is_absolute() or ".." in p.parts or "\\" in name or ":" in name or name in files:
            raise ValueError(f"unsafe/duplicate archive entry: {name}")
        files[name] = data
    return files


def verify(path, data=None):
    files = read_archive(path, data)
    manifest = json.loads(files.pop("manifest.json"))
    expected = manifest["files"]
    if {name: digest(data) for name, data in files.items()} != expected:
        raise ValueError("archive contents/hashes differ from manifest")
    if manifest.get("frontend") != "godot":
        raise ValueError("not a Godot package (the egui package is no longer supported)")
    # The Godot export embeds cards, portraits and translations in its pack.
    required = {*LEGAL, "INSTALL.md", "THIRD-PARTY.md", GODOT_NOTICE, GODOT_COPYRIGHT, manifest["binary"], *manifest["models"]}
    if not required <= files.keys() or not all(files[name] for name in required):
        raise ValueError("missing/empty required package files")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve()
        for name, data in files.items():
            dest = root / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        if models(root) != manifest["models"]:
            raise ValueError("incomplete model inventory")
        notices(root)
        godot_notices(root, files)
    return manifest, files


def build_godot(export, out, windows, identity, target):
    """Package the output of scripts/godot-export.sh; the engine binary is built there."""
    names = ["grand-coach.exe", "grand-coach.console.exe"] if windows else ["grand-coach.x86_64"]
    exported = {}
    for name in names:
        if not (export / name).is_file() or not (export / name).read_bytes():
            raise ValueError(f"missing/empty Godot export file: {export / name}")
        exported[name] = (export / name).read_bytes()
    # Native extension libraries the export placed beside the executable are shipped as they are.
    for extra in sorted(export.glob("*.so")) + sorted(export.glob("*.dll")) + sorted(export.glob("*.pck")):
        exported[extra.name] = extra.read_bytes()
    smoke = (export / "smoke.txt")
    if not smoke.is_file() or "SMOKE ok" not in smoke.read_text(encoding="utf-8"):
        raise ValueError("Godot export has no passing launch smoke (smoke.txt)")
    shipped = models(ROOT)
    notices(ROOT)
    sha = run("git", "rev-parse", "HEAD")
    epoch = int(run("git", "show", "-s", "--format=%ct", "HEAD"))
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    files = dict(exported)
    for name in (*LEGAL, GODOT_NOTICE, GODOT_COPYRIGHT, *shipped):
        files[name] = (ROOT / name).read_bytes()
    files["INSTALL.md"] = (ROOT / "docs/packaging.md").read_bytes().replace(
        b"(release-test-plan.md)",
        f"(https://github.com/naturelle137/grand-coach/blob/{sha}/docs/release-test-plan.md)".encode())
    files["THIRD-PARTY.md"] = (ROOT / "docs/third-party.md").read_bytes()
    binary = names[0]
    manifest = {
        "schema": 1, "channel": "release", "version": version, "frontend": "godot",
        "godot": GODOT_VERSION, "commit": sha, "source_date_epoch": epoch, "target": target,
        "binary": binary, "rustc": identity, "cargo": run("cargo", "-V"),
        "os": platform.platform(), "python": platform.python_version(),
        "build_command": ["scripts/godot-export.sh"], "features": "default", "models": shipped,
        "runner_image": runner_image(os.environ),
        "files": {name: digest(data) for name, data in sorted(files.items())},
    }
    if not windows:
        manifest["runtime_libraries"] = linux_libraries(export / binary)
    files["manifest.json"] = (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode()
    out.mkdir(parents=True, exist_ok=True)
    build_probe(out, windows)
    path = out / f"grand-coach-{version}-{sha[:12]}-{target}{'.zip' if windows else '.tar.gz'}"
    executables = tuple(name for name in files if name.endswith((".x86_64", ".exe", ".so")))
    data = archive_bytes(files, windows, epoch, executables)
    path.write_bytes(data)
    if data != archive_bytes(files, windows, epoch, executables):
        raise ValueError("archive reproducibility check failed")
    verify(path)
    path.with_name(path.name + ".sha256").write_text(f"{digest(data)}  {path.name}\n", encoding="utf-8", newline="\n")
    print(write_release_manifest(path).resolve())
    print(path.resolve())


def build_probe(out, windows):
    """Link the RC test helper against the same `skat-app` build (never part of the archive)."""
    compiled = subprocess.run(["cargo", "build", "--locked", "--offline", "--release", "-p", "skat-app",
                               "--message-format=json-render-diagnostics"],
                              cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True, encoding="utf-8")
    artifacts = [json.loads(line) for line in compiled.stdout.splitlines() if line.startswith("{")]
    app_lib = next(Path(name) for a in artifacts if a.get("reason") == "compiler-artifact" and a["target"]["name"] == "skat_app" for name in a["filenames"] if name.endswith(".rlib"))
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    if not target_dir.is_absolute():
        target_dir = ROOT / target_dir
    subprocess.run(["rustc", "--edition=2024", "--crate-name", "package_persistence",
                    str(ROOT / "scripts/package-persistence.rs"), "--extern", f"skat_app={app_lib}",
                    "-L", f"dependency={app_lib.parent}", "-L", f"dependency={target_dir / 'release/deps'}",
                    "-o", str(out / ("persistence-probe.exe" if windows else "persistence-probe"))], check=True, cwd=ROOT)


def bash_executable(windows):
    """Windows searches System32 before PATH, so a bare "bash" is the WSL stub there; use Git's."""
    if not windows:
        return "bash"
    # <Git>/mingw64/libexec/git-core -> <Git>/bin/bash.exe
    bash = Path(run("git", "--exec-path")).parents[2] / "bin" / "bash.exe"
    if not bash.is_file():
        raise ValueError(f"Git Bash not found: {bash}")
    return str(bash)


def build(args):
    if run("git", "status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("build requires a clean committed worktree")
    identity = run("rustc", "-Vv")
    if identity.splitlines()[0].split()[1] != args.rust_version:
        raise ValueError(f"rustc must be {args.rust_version}; got {identity}")
    target = next(line.split(": ", 1)[1] for line in identity.splitlines() if line.startswith("host: "))
    if target not in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"):
        raise ValueError(f"unsupported native target: {target}")
    windows = target.endswith("msvc")
    if args.godot_export is not None:
        return build_godot(args.godot_export, args.out, windows, identity, target)
    sha = run("git", "rev-parse", "HEAD")
    env = dict(os.environ, SOURCE_DATE_EPOCH=run("git", "show", "-s", "--format=%ct", "HEAD"),
               CARGO_INCREMENTAL="0", GRAND_COACH_BUILD_COMMIT=sha)
    with tempfile.TemporaryDirectory(prefix="grand-coach-export-") as directory:
        export = Path(directory) / "export"
        # Forward slashes: the script applies POSIX path tools to both arguments.
        subprocess.run([bash_executable(windows), (ROOT / "scripts/godot-export.sh").as_posix(), export.as_posix()],
                       cwd=ROOT, env=env, check=True)
        build_godot(export, args.out, windows, identity, target)


# Checks a package run can record, in manifest order. Absent ones are "not run".
CHECKS = ("archive-verify", "archive-reproducible", "native-smoke", "network-isolation")


def release_manifest(archive, data, inner, smoke=None):
    """Plain, deterministic release manifest: no timestamps, no host paths.

    `inner` is the archive's own manifest.json; `smoke` the parsed smoke.json
    or None. Platform evidence is claimed only for a smoke of these exact bytes.
    """
    sha = digest(data)
    status = {name: "not run" for name in CHECKS}
    # verify() and the double archive build run before an archive is published.
    status["archive-verify"] = status["archive-reproducible"] = "passed"
    evidence = {"smoke": "not run"}
    if smoke is not None:
        if smoke.get("archive_sha256") != sha or smoke.get("result") != "passed":
            raise ValueError("smoke.json does not show a passed run of this archive")
        status["native-smoke"] = "passed"
        evidence = {"smoke": "passed", "smoke_os": smoke["os"], "smoke_checks": smoke["checks"],
                    "limitations": smoke["limitations"]}
        if str(smoke.get("network_isolation", "")).startswith("program-scoped"):
            status["network-isolation"] = "passed"
    return {
        "schema": 1, "channel": inner["channel"],
        "artifacts": [{"name": archive.name, "sha256": sha, "bytes": len(data)}],
        "version": inner["version"], "commit": inner["commit"],
        "toolchain": {"rustc": inner["rustc"], "cargo": inner["cargo"]},
        "platform": {"target": inner["target"], "build_os": inner["os"],
                     "runner_image": inner["runner_image"]},
        "checks": status, "evidence": evidence,
    }


def write_release_manifest(archive, smoke_path=None):
    data = archive.read_bytes()
    inner = verify(archive, data)[0]
    smoke = json.loads(smoke_path.read_text(encoding="utf-8")) if smoke_path else None
    out = archive.with_name(archive.name + ".manifest.json")
    out.write_text(json.dumps(release_manifest(archive, data, inner, smoke), indent=2, sort_keys=True) + "\n",
                   encoding="utf-8", newline="\n")
    return out


CANARY_URL = "https://github.com/"


def canary_reaches_network(canary):
    result = subprocess.run([str(canary), "--silent", "--head", "--max-time", "15", "--output", os.devnull, CANARY_URL],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
    return result.returncode == 0


def block_windows_network(install, programs, names):
    """Block outbound traffic of the installed programs and prove the block with a canary.

    A copy of curl.exe in the install directory must reach the network before
    and fail after the rules exist, so the rules (not a dead network) caused it.
    """
    if platform.system() != "Windows":
        raise ValueError("--block-network is Windows-only; Linux uses a --network=none container")
    canary = install / "network-canary.exe"
    shutil.copy2(Path(os.environ["SystemRoot"]) / "System32" / "curl.exe", canary)
    if not canary_reaches_network(canary):
        raise ValueError("network canary cannot reach the network before blocking; no isolation evidence possible")
    for index, program in enumerate([canary, *programs]):
        name = f"grand-coach-smoke-block-{os.getpid()}-{index}"
        subprocess.run(["netsh", "advfirewall", "firewall", "add", "rule", f"name={name}", "dir=out", "action=block",
                        f"program={program}", "enable=yes", "profile=any"], check=True)
        names.append(name)
    if canary_reaches_network(canary):
        raise ValueError("network canary still reaches the network after blocking")


def unblock_windows_network(names):
    for name in names:
        subprocess.run(["netsh", "advfirewall", "firewall", "delete", "rule", f"name={name}"], stdout=subprocess.DEVNULL)


def probe_run(probe, mode, *extra, cwd=None, env=None):
    subprocess.run([str(probe), mode, *extra], cwd=cwd, env=env, check=True, timeout=90)


def model_checks(install, root, manifest, probe):
    """Learned engines through the package's own model files: load, missing, incompatible, corrupt."""
    probe_env = dict(os.environ)
    probe_env.pop("GRAND_COACH_MODELS", None)
    for mode in ("neural", "hybrid"):
        probe_run(probe, mode, cwd=root, env=probe_env)
    model = install / manifest["models"][0]
    model_manifest = install / manifest["models"][1]
    original_model = model.read_bytes()
    original_manifest = model_manifest.read_bytes()
    model.unlink()
    for mode in ("missing", "hybrid-missing"):
        probe_run(probe, mode, cwd=root, env=probe_env)
    model.write_bytes(original_model)
    for mode, offset in (("format", 4), ("encoder", 6)):
        incompatible = bytearray(original_model)
        incompatible[offset:offset + 2] = b"\xff\xff"
        model.write_bytes(incompatible)
        metadata = json.loads(original_manifest)
        metadata["model_sha256"] = digest(incompatible)
        model_manifest.write_text(json.dumps(metadata), encoding="utf-8")
        for probe_mode in (mode, "hybrid-" + mode):
            probe_run(probe, probe_mode, cwd=root, env=probe_env)
    model.write_bytes(original_model)
    model_manifest.write_bytes(original_manifest)


def godot_smoke(args, manifest, files):
    """Extract the Godot package and run its lifecycle headless (`-- --smoke`, godot/smoke.gd).

    Stages: install, restart, same-build upgrade, corrupt model, damaged history and a
    legacy-history migration by a packaged counting training; the learned-engine and
    history checks use the persistence probe linked against the same `skat-app`.
    """
    args.out.mkdir(parents=True, exist_ok=True)
    windows = manifest["binary"].endswith(".exe")
    rules = []
    try:
        with tempfile.TemporaryDirectory(prefix="grand-coach-godot-") as directory:
            root = Path(directory).resolve()
            install = root / "install"
            for name, data in files.items():
                (install / name).parent.mkdir(parents=True, exist_ok=True)
                (install / name).write_bytes(data)
            data_dir = root / "user-data"
            data_dir.mkdir()
            history = data_dir / "learning-history.json"
            probe_name = "persistence-probe.exe" if windows else "persistence-probe"
            probe = (args.archive.parent / probe_name).resolve()
            installed_probe = install / probe_name
            shutil.copy2(probe, installed_probe)
            installed_probe.chmod(0o755)
            binary = install / ("grand-coach.console.exe" if windows else manifest["binary"])
            binary.chmod(0o755)
            if args.block_network:
                block_windows_network(install, [binary, installed_probe], rules)
            subprocess.run([str(installed_probe), "create", str(history)], check=True)
            model_checks(install, root, manifest, installed_probe)
            valid = history.read_bytes()
            # Fresh user data, so the smoke never touches real settings or history.
            env = dict(os.environ, HOME=str(root / "home"), XDG_DATA_HOME=str(root / "data"),
                       XDG_CONFIG_HOME=str(root / "config"), XDG_CACHE_HOME=str(root / "cache"),
                       GRAND_COACH_DATA=str(data_dir), GRAND_COACH_SEED="13")
            env.pop("GRAND_COACH_MODELS", None)
            env.pop("GRAND_COACH_VALIDATION", None)
            if windows:
                env.update(APPDATA=str(root / "data"), LOCALAPPDATA=str(root / "data"))
            stages = ("install", "restart", "upgrade", "corrupt-model", "damaged-history", "legacy-training")
            preserved = valid
            shots = {}
            for stage in stages:
                scenario = "training" if stage == "legacy-training" else ""
                if stage == "upgrade":
                    binary.unlink()
                    binary.write_bytes(files[binary.name])
                    binary.chmod(0o755)
                if stage == "corrupt-model":
                    model = install / manifest["models"][0]
                    model.write_bytes(b"corrupt" + model.read_bytes()[7:])
                    for mode in ("fallback", "hybrid-fallback"):
                        probe_run(installed_probe, mode, cwd=root)
                if stage == "damaged-history":
                    preserved = b"packaging smoke: preserve damaged history\n"
                    history.write_bytes(preserved)
                if stage == "legacy-training":
                    history.write_bytes(json.dumps(LEGACY_HISTORY).encode())
                run_env = dict(env, GRAND_COACH_SMOKE_SCENARIO=scenario) if scenario else env
                log = subprocess.run([str(binary), "--headless", "--", "--smoke"], cwd=install, env=run_env, timeout=120,
                                     stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
                (args.out / f"{stage}.log").write_text(log.stdout, encoding="utf-8", newline="\n")
                print(log.stdout[-8192:])
                if log.returncode or "SCRIPT ERROR" in log.stdout or "SMOKE failed" in log.stdout or "SMOKE ok " not in log.stdout:
                    raise ValueError(f"Godot package smoke failed in stage {stage} (exit {log.returncode})")
                shots[stage] = digest(log.stdout.encode())
                if scenario:
                    migrated = json.loads(history.read_bytes())
                    if (migrated["format"] <= 1 or migrated["attempts"][:1] != LEGACY_HISTORY["attempts"]
                            or migrated["events"][:2] != LEGACY_HISTORY["events"] or len(migrated["events"]) <= 2):
                        raise ValueError("packaged training failed to preserve and extend legacy history")
                elif history.read_bytes() != preserved:
                    raise ValueError(f"packaged launch changed user history in stage {stage}")
                if stage not in ("damaged-history", "legacy-training"):
                    subprocess.run([str(installed_probe), "check", str(history)], check=True)
            shutil.rmtree(install)
            if not history.read_bytes():
                raise ValueError("uninstall removed user data")
    finally:
        unblock_windows_network(rules)
    (args.out / "smoke.json").write_text(json.dumps({
        "commit": manifest["commit"], "archive_sha256": digest(args.archive.read_bytes()),
        "os": platform.platform(), "result": "passed",
        "network_isolation": ("program-scoped outbound Windows Firewall block on the installed application and probe, verified by a curl canary that reached the network before and failed after" if args.block_network else "not verified by this smoke"),
        "valid_history_sha256": digest(valid), "probe_sha256": digest(probe.read_bytes()),
        "stage_log_sha256": shots,
        "checks": ["archive resources/hashes/notices incl. Godot MIT and godot-rust MPL-2.0",
                   "extracted Godot executable launched headless with `-- --smoke`: one game played to its result",
                   "valid-history restart, same-build replacement upgrade and damaged-history preservation",
                   "same-build app API exercises Neural and Hybrid card play, and missing, corrupt and incompatible format/encoder model fallback with valid history",
                   "format-1 history migrated and extended by a packaged counting training", "uninstall retains data"],
        "limitations": "Headless Godot launch only: no GPU rendering, screenshots or GUI interaction (godot/tests/interaction.gd "
                       "covers the interaction flows); model and history checks use a linked app API probe; the migration uses "
                       "a format-1 fixture, not an executable from the earlier build; no clean OS or Windows 11 claim.",
    }, indent=2) + "\n", encoding="utf-8", newline="\n")


def smoke(args):
    manifest, files = verify(args.archive)
    godot_smoke(args, manifest, files)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    b = sub.add_parser("build")
    b.add_argument("--out", type=Path, required=True)
    b.add_argument("--rust-version", default="1.95.0")
    b.add_argument("--godot-export", type=Path, help="existing scripts/godot-export.sh output directory; without it the export is made first")
    v = sub.add_parser("verify")
    v.add_argument("archive", type=Path)
    m = sub.add_parser("manifest")
    m.add_argument("archive", type=Path)
    m.add_argument("--smoke", type=Path, help="smoke.json of this archive; without it the smoke is listed as not run")
    s = sub.add_parser("smoke")
    s.add_argument("archive", type=Path)
    s.add_argument("--out", type=Path, required=True)
    s.add_argument("--windows-mesa", type=Path, help="accepted for compatibility with the RC workflow; the headless Godot smoke needs no software OpenGL")
    s.add_argument("--block-network", action="store_true", help="Windows only: block outbound traffic of the installed programs and verify it with a canary")
    args = parser.parse_args()
    if args.action == "build":
        build(args)
    elif args.action == "verify":
        print(json.dumps(verify(args.archive)[0], indent=2))
    elif args.action == "manifest":
        print(write_release_manifest(args.archive, args.smoke).resolve())
    else:
        smoke(args)


if __name__ == "__main__":
    main()
