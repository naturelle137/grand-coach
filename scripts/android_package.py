#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Verify, describe and smoke-test the Android APK of scripts/android-export.sh.

Standard library only, plus aapt2, apksigner and zipalign of the SDK
(ANDROID_HOME, JAVA_HOME) and adb for the smoke.
"""

import argparse
import json
import os
from pathlib import Path
import platform
import re
import struct
import subprocess
import time
import tomllib
import zipfile

from package import GODOT_COPYRIGHT, GODOT_NOTICE, GODOT_VERSION, MODELS, PRE_PLAY, ROOT, digest, models, notices, run, runner_image

PACKAGE = "io.github.naturelle137.grandcoach"
ACTIVITY = f"{PACKAGE}/com.godot.game.GodotApp"
MIN_SDK, TARGET_SDK = 24, 35
RELEASE_ABIS = ("arm64-v8a", "armeabi-v7a")
# ELF class and machine of each ABI.
ELF = {"arm64-v8a": (2, 183), "armeabi-v7a": (1, 40), "x86_64": (2, 62)}
PAGE = 16384
# The game is offline and keeps its files in its own directory: it needs no permission.
PERMISSIONS = frozenset()
# Public certificate digest of the release key. Android updates an installed app only with the same signer.
RELEASE_SIGNER = "5cbed45c23db2d30510e3ff9c6d8d660140a3e3fdb925ce8c92d00f6b1351172"
CHECKS = ("apk-verify", "apk-reproducible", "emulator-smoke", "device-smoke")
LOG_ERRORS = ("SCRIPT ERROR", "SMOKE failed", "Parse Error", "FATAL EXCEPTION", "Fatal signal", "ANR in", "Can't open dynamic library",
              "GDExtension dynamic library not found", "Model not bundled", "Could not unpack")

SLOW = "SMOKE failed: no game result within"


def tool(name):
    """The newest final build-tools; release candidates have a suffix."""
    found = [p for p in (Path(os.environ["ANDROID_HOME"]) / "build-tools").iterdir()
             if re.fullmatch(r"\d+(\.\d+)*", p.name) and (p / name).is_file()]
    if not found:
        raise ValueError(f"no Android build-tools with {name}")
    return str(max(found, key=lambda p: [int(part) for part in p.name.split(".")]) / name)


def badging(text):
    """The identity fields of `aapt2 dump badging`."""
    def one(pattern):
        match = re.search(pattern, text, re.M)
        if not match:
            raise ValueError(f"aapt2 badging lacks {pattern}")
        return match[1]
    return {
        "package": one(r"^package: name='([^']*)'"),
        "version": one(r"^package: .*versionName='([^']*)'"),
        "version_code": int(one(r"^package: .*versionCode='(\d+)'")),
        "min_sdk": int(one(r"^(?:minSdkVersion|sdkVersion):'(\d+)'")),
        "target_sdk": int(one(r"^targetSdkVersion:'(\d+)'")),
        "abis": sorted(re.findall(r"'([^']+)'", one(r"^native-code: (.*)$"))),
        "permissions": sorted(set(re.findall(r"^uses-permission[^:]*: name='([^']*)'", text, re.M))),
        "debuggable": "application-debuggable" in text,
    }


def signer(text):
    digests = re.findall(r"certificate SHA-256 digest: ([0-9a-f]{64})", text)
    if len(set(digests)) != 1:
        raise ValueError("the APK must have exactly one signer")
    return digests[0]


def version_code(version, build):
    major, minor, patch = (int(part) for part in version.split("-")[0].split("."))
    if not (0 <= build <= 99 and minor <= 99 and patch <= 99):
        raise ValueError("version or build number does not fit the version code")
    return major * 1000000 + minor * 10000 + patch * 100 + build


def library(name, data, abi):
    """Right architecture; 64-bit segments aligned for devices with 16 KB pages."""
    bits, machine = ELF[abi]
    if data[:4] != b"\x7fELF" or data[4] != bits or struct.unpack_from("<H", data, 18)[0] != machine:
        raise ValueError(f"{name} is no {abi} library")
    if bits == 1:
        return
    offset, = struct.unpack_from("<Q", data, 32)
    size, count = struct.unpack_from("<HH", data, 54)
    loads = [struct.unpack_from("<Q", data, offset + i * size + 48)[0]
             for i in range(count) if struct.unpack_from("<I", data, offset + i * size)[0] == 1]
    if not loads or any(align < PAGE or align % PAGE for align in loads):
        raise ValueError(f"{name} is not aligned to 16 KB pages")


def bundled(root):
    """Source file -> entry of the APK, for everything the app reads from its pack."""
    names = ["LICENSE", "LICENSE-ASSETS", "THIRD-PARTY-NOTICES"]
    files = {name: f"assets/assets/{name}" for name in names}
    for name in (GODOT_NOTICE, GODOT_COPYRIGHT, *MODELS, *PRE_PLAY):
        files[name] = f"assets/{name}"
    for directory in ("assets/i18n", "assets/portraits", "assets/cards/german", "assets/cards/french2", "assets/cards/french4"):
        found = sorted(p for p in (root / directory).rglob("*") if p.suffix in (".ftl", ".svg"))
        if not found:
            raise ValueError(f"no source files in {directory}")
        for path in found:
            name = path.relative_to(root).as_posix()
            files[name] = "assets/" + re.sub(r"\.svg$", ".svgraw", name)
    files["assets/cards/back.svg"] = "assets/assets/cards/back.svgraw"
    return files


def contents(path, abis, root=ROOT):
    """Libraries of exactly these ABIs; models, texts, pictures and notices as in the checkout."""
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        if len(names) != len(set(names)):
            raise ValueError("duplicate APK entries")
        found = {name.split("/")[1] for name in names if name.startswith("lib/")}
        if found != set(abis):
            raise ValueError(f"libraries for {sorted(found)}, expected {sorted(abis)}")
        for abi in abis:
            for required in ("libgodot_android.so", "libgui_godot.so"):
                if f"lib/{abi}/{required}" not in names:
                    raise ValueError(f"missing lib/{abi}/{required}")
        for name in names:
            if name.startswith("lib/"):
                library(name, archive.read(name), name.split("/")[1])
        for source, entry in bundled(root).items():
            if entry not in names:
                raise ValueError(f"missing {entry}")
            if archive.read(entry) != (root / source).read_bytes():
                raise ValueError(f"{entry} differs from {source}")


def workspace_version():
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def verify(path, abis, build=None):
    """Identity, signature, permissions, alignment and contents; returns the facts for the manifest."""
    facts = badging(run(tool("aapt2"), "dump", "badging", str(path), stderr=subprocess.DEVNULL))
    expected = {"package": PACKAGE, "version": workspace_version(), "min_sdk": MIN_SDK, "target_sdk": TARGET_SDK,
                "abis": sorted(abis), "debuggable": False}
    for key, value in expected.items():
        if facts[key] != value:
            raise ValueError(f"{key} is {facts[key]}, expected {value}")
    actual_build = facts["version_code"] - version_code(facts["version"], 0)
    if not 0 <= actual_build <= 99 or build is not None and actual_build != build:
        raise ValueError(f"version code {facts['version_code']} does not belong to {facts['version']}")
    extra = set(facts["permissions"]) - PERMISSIONS
    if extra:
        raise ValueError(f"unexpected permissions: {sorted(extra)}")
    facts["signer_sha256"] = signer(run(tool("apksigner"), "verify", "--print-certs", "--min-sdk-version", str(MIN_SDK), str(path)))
    official = facts["signer_sha256"] == RELEASE_SIGNER
    if path.name.endswith("-unofficial.apk") == official:
        raise ValueError("the file name does not match the signer")
    subprocess.run([tool("zipalign"), "-c", "-P", "16", "4", str(path)], check=True, stdout=subprocess.DEVNULL)
    contents(path, abis)
    models(ROOT)
    notices(ROOT)
    return facts


def channel(facts, clean):
    """Only the release key, a clean commit, build 99 and both ARM ABIs make a release."""
    if facts["signer_sha256"] != RELEASE_SIGNER:
        return "unofficial"
    final = facts["version_code"] % 100 == 99 and facts["abis"] == sorted(RELEASE_ABIS)
    return "release" if clean and final else "development"


def manifest(path, data, facts, source, smoke=None):
    """Same shape as the manifest of the desktop packages (scripts/package.py): no timestamps, no host paths."""
    sha = digest(data)
    status = {name: "not run" for name in CHECKS}
    status["apk-verify"] = "passed"
    evidence = {"smoke": "not run"}
    if smoke is not None:
        if smoke.get("apk_sha256") != sha or smoke.get("result") != "passed":
            raise ValueError("smoke.json does not show a passed run of this APK")
        status["emulator-smoke" if smoke["emulator"] else "device-smoke"] = "passed"
        evidence = {"smoke": "passed", "smoke_device": smoke["device"], "smoke_checks": smoke["checks"],
                    "limitations": smoke["limitations"]}
    return {
        "schema": 1, "channel": channel(facts, source["clean"]),
        "artifacts": [{"name": path.name, "sha256": sha, "bytes": len(data)}],
        "version": facts["version"], "version_code": facts["version_code"],
        "commit": source["commit"], "clean": source["clean"], "godot": GODOT_VERSION,
        "toolchain": {"rustc": source["rustc"], "cargo": source["cargo"], "ndk": source["ndk"]},
        "platform": {"target": "android", "abis": facts["abis"], "min_sdk": facts["min_sdk"],
                     "target_sdk": facts["target_sdk"], "build_os": source["build_os"],
                     "runner_image": source["runner_image"]},
        "package": facts["package"], "permissions": facts["permissions"], "signer_sha256": facts["signer_sha256"],
        "checks": status, "evidence": evidence,
    }


def manifest_path(path):
    return path.with_name(path.name + ".manifest.json")


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")


def source_identity(commit, clean):
    ndk = (Path(os.environ["ANDROID_NDK_HOME"]) / "source.properties").read_text(encoding="utf-8")
    return {"commit": commit, "clean": clean, "rustc": run("rustc", "-Vv"), "cargo": run("cargo", "-V"),
            "ndk": re.search(r"^Pkg\.Revision *= *(\S+)", ndk, re.M)[1], "build_os": platform.platform(),
            "runner_image": runner_image(os.environ)}


def record(args):
    """Called by the export, which knows the commit it compiled in."""
    path = args.apk
    facts = verify(path, args.abis, args.build)
    data = path.read_bytes()
    result = manifest(path, data, facts, source_identity(args.commit, args.clean))
    write(manifest_path(path), result)
    path.with_name(path.name + ".sha256").write_text(f"{digest(data)}  {path.name}\n", encoding="utf-8", newline="\n")
    print(f"{path.name}: {result['channel']}, version code {facts['version_code']}, {' '.join(facts['abis'])}")


def recorded(path):
    """The manifest beside the APK, only when it describes these bytes."""
    value = json.loads(manifest_path(path).read_text(encoding="utf-8"))
    data = path.read_bytes()
    if value["artifacts"] != [{"name": path.name, "sha256": digest(data), "bytes": len(data)}]:
        raise ValueError("the manifest describes another APK")
    return value


def check(args):
    value = recorded(args.apk)
    facts = verify(args.apk, args.abis)
    if value["signer_sha256"] != facts["signer_sha256"] or value["version_code"] != facts["version_code"]:
        raise ValueError("the manifest differs from the APK")
    if value["channel"] != channel(facts, value["clean"]):
        raise ValueError("the manifest names the wrong channel")
    if args.release and (value["channel"] != "release" or value["commit"] != run("git", "rev-parse", "HEAD")):
        raise ValueError("not a release APK of this commit (key, clean checkout, build 99, both ARM ABIs)")
    print(f"{args.apk.name}: verified, {value['channel']}")


def app_log(text):
    """Lines of the last started process of the app, plus "not responding" reports about it."""
    pids = re.findall(rf"Start proc (\d+):{re.escape(PACKAGE)}/", text)
    if not pids:
        return ""
    own = re.compile(rf"^./[^(]*\( *{pids[-1]}\): |ANR in {re.escape(PACKAGE)}")
    return "\n".join(line for line in text.splitlines() if own.search(line))


def log_errors(text):
    return [line for line in text.splitlines() if any(error in line for error in LOG_ERRORS)]


class Device:
    def __init__(self, serial):
        self.adb = [str(Path(os.environ["ANDROID_HOME"]) / "platform-tools/adb"), "-s", serial]

    def __call__(self, *args, timeout=60, check=True, text=True):
        result = subprocess.run([*self.adb, *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout,
                                **({"text": True, "encoding": "utf-8", "errors": "replace"} if text else {}))
        if check and result.returncode:
            raise ValueError(f"adb {' '.join(args)} failed: {result.stdout}")
        return result.stdout

    def prop(self, name):
        return self("shell", "getprop", name).strip()

    def pid(self):
        return self("shell", "pidof", PACKAGE, check=False).strip()


def stage(device, out, name, arguments, done, limit):
    """Start the app, wait until `done(log)` and keep its log."""
    device("shell", "am", "force-stop", PACKAGE)
    device("logcat", "-c", check=False)
    device("shell", "am", "start", "-W", "-n", ACTIVITY, *arguments, timeout=120)
    deadline = time.monotonic() + limit
    raw, log, finished = "", "", False
    while not finished and time.monotonic() < deadline:
        time.sleep(2)
        raw = device("logcat", "-d", "-v", "brief")
        log = app_log(raw)
        if log_errors(log):
            break
        finished = done(log)
    (out / f"{name}.log").write_text(raw, encoding="utf-8", newline="\n")
    if log_errors(log):
        raise ValueError(f"{name}: " + "\n".join(log_errors(log)[:20]))
    if not finished:
        raise ValueError(f"{name}: not finished within {limit} s\n" + "\n".join(raw.splitlines()[-40:]))
    return log


def smoke(args):
    """Install on a device that does not have the app, play one game, then open the table as a player does."""
    args.out.mkdir(parents=True, exist_ok=True)
    device = Device(args.serial)
    if PACKAGE in device("shell", "pm", "list", "packages", PACKAGE).replace("package:", "").split():
        raise ValueError("the app is already installed there; the smoke removes it and its data, so uninstall it yourself")
    emulator = "1" in (device.prop("ro.kernel.qemu"), device.prop("ro.boot.qemu"))
    identity = {"model": device.prop("ro.product.model"), "android": device.prop("ro.build.version.release"),
                "sdk": int(device.prop("ro.build.version.sdk")), "abi": device.prop("ro.product.cpu.abi")}
    device("install", str(args.apk), timeout=300)
    try:
        play = ("--esa", "command_line_params", "--,--smoke")
        try:
            game = stage(device, args.out, "game", play, lambda log: "SMOKE ok " in log, args.timeout)
        except ValueError as error:
            # The deal is random and godot/smoke.gd allows 60 s: one more try for a slow machine, for no other reason.
            if SLOW not in str(error):
                raise
            print(f"{error}\nsecond try")
            game = stage(device, args.out, "game-2", play, lambda log: "SMOKE ok " in log, args.timeout)
        report = re.search(r"SMOKE ok .*", game)[0].strip()
        print(report)
        started = time.monotonic()
        # A normal start has no end to wait for: it must stay alive and free of errors for a while.
        stage(device, args.out, "table", [], lambda _: time.monotonic() - started > 20 and bool(device.pid()), 60)
        (args.out / "table.png").write_bytes(device("exec-out", "screencap", "-p", text=False))
        width, height = struct.unpack(">II", (args.out / "table.png").read_bytes()[16:24])
        subprocess.run(["python3", "-B", str(ROOT / "scripts/png-check.py"), str(args.out / "table.png"), str(width), str(height)], check=True)
    finally:
        device("uninstall", PACKAGE, check=False)
    write(args.out / "smoke.json", {
        "apk_sha256": digest(args.apk.read_bytes()), "result": "passed",
        "emulator": emulator, "device": {**identity, "screen": f"{width}x{height}"},
        "report": report,
        "checks": ["clean install", "one game played to its result by godot/smoke.gd",
                   "normal start stays alive for 20 s without script error, crash or blank screen"],
        "limitations": "No touch input, rotation, update over an older version or layout assessment.",
    })


def add_smoke(args):
    value = recorded(args.apk)
    evidence = json.loads(args.smoke.read_text(encoding="utf-8"))
    facts = {"version": value["version"], "version_code": value["version_code"], "abis": value["platform"]["abis"],
             "min_sdk": value["platform"]["min_sdk"], "target_sdk": value["platform"]["target_sdk"],
             "package": value["package"], "permissions": value["permissions"], "signer_sha256": value["signer_sha256"]}
    source = {"commit": value["commit"], "clean": value["clean"], **value["toolchain"],
              "build_os": value["platform"]["build_os"], "runner_image": value["platform"]["runner_image"]}
    write(manifest_path(args.apk), manifest(args.apk, args.apk.read_bytes(), facts, source, evidence))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    actions = {"record": record, "verify": check, "smoke": smoke, "manifest": add_smoke}
    parsers = {name: sub.add_parser(name) for name in actions}
    for p in parsers.values():
        p.add_argument("apk", type=Path)
    for name in ("record", "verify"):
        parsers[name].add_argument("--abis", nargs="+", default=list(RELEASE_ABIS), choices=sorted(ELF))
    parsers["record"].add_argument("--commit", required=True)
    parsers["record"].add_argument("--clean", action="store_true", help="the checkout had no local changes")
    parsers["record"].add_argument("--build", type=int, required=True)
    parsers["verify"].add_argument("--release", action="store_true", help="also require the release key and this exact commit")
    parsers["smoke"].add_argument("--serial", required=True)
    parsers["smoke"].add_argument("--out", type=Path, required=True)
    parsers["smoke"].add_argument("--timeout", type=int, default=180, help="seconds for the game")
    parsers["manifest"].add_argument("--smoke", type=Path, required=True)
    args = parser.parse_args()
    args.apk = args.apk.resolve()
    try:
        actions[args.action](args)
    except (ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f"android_package: {error}") from error


if __name__ == "__main__":
    main()
