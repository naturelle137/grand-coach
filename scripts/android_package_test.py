#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Failure-oriented tests of the APK contract; no Android SDK needed."""

from pathlib import Path
import re
import struct
import tempfile
import unittest
import zipfile

import android_package as apk

BADGING = """package: name='io.github.naturelle137.grandcoach' versionCode='2000099' versionName='2.0.0' platformBuildVersionName='15'
minSdkVersion:'24'
targetSdkVersion:'35'
application: label='Grand-Coach' icon='res/icon.xml'
native-code: 'arm64-v8a' 'armeabi-v7a'
"""
SOURCE = {"commit": "c" * 40, "clean": True, "rustc": "rustc 1", "cargo": "cargo 1", "ndk": "28", "build_os": "Linux", "runner_image": {}}


def elf(abi, align=apk.PAGE):
    bits, machine = apk.ELF[abi]
    data = bytearray(64 + 56)
    data[:5] = b"\x7fELF" + bytes([bits])
    struct.pack_into("<H", data, 18, machine)
    if bits == 2:
        struct.pack_into("<Q", data, 32, 64)
        struct.pack_into("<HH", data, 54, 56, 1)
        struct.pack_into("<I", data, 64, 1)
        struct.pack_into("<Q", data, 64 + 48, align)
    return bytes(data)


class ApkTests(unittest.TestCase):
    def facts(self, **changes):
        return {**apk.badging(BADGING), "signer_sha256": apk.RELEASE_SIGNER, **changes}

    def test_badging_fields(self):
        facts = apk.badging(BADGING)
        self.assertEqual((facts["version"], facts["version_code"], facts["min_sdk"], facts["target_sdk"]), ("2.0.0", 2000099, 24, 35))
        self.assertEqual(facts["abis"], ["arm64-v8a", "armeabi-v7a"])
        self.assertEqual((facts["permissions"], facts["debuggable"]), ([], False))
        more = apk.badging(BADGING + "uses-permission: name='android.permission.INTERNET'\n"
                           "uses-permission-sdk-23: name='android.permission.CAMERA'\napplication-debuggable\n")
        self.assertEqual(more["permissions"], ["android.permission.CAMERA", "android.permission.INTERNET"])
        self.assertTrue(more["debuggable"])
        # Older build tools name the minimum differently.
        self.assertEqual(apk.badging(BADGING.replace("minSdkVersion", "sdkVersion"))["min_sdk"], 24)
        with self.assertRaises(ValueError):
            apk.badging("")

    def test_version_code_grows_with_every_release(self):
        codes = [apk.version_code(v, b) for v, b in (("2.0.0", 1), ("2.0.0", 99), ("2.0.1", 0), ("2.1.0", 0), ("3.0.0", 0))]
        self.assertEqual(codes, sorted(set(codes)))
        for version, build in (("2.0.0", 100), ("2.100.0", 0), ("2.0.100", 0)):
            with self.assertRaises(ValueError):
                apk.version_code(version, build)

    def test_one_signer(self):
        line = "Signer #1 certificate SHA-256 digest: " + "a" * 64 + "\n"
        self.assertEqual(apk.signer(line), "a" * 64)
        for bad in ("", line + line.replace("a" * 64, "b" * 64)):
            with self.assertRaises(ValueError):
                apk.signer(bad)

    def test_library_architecture_and_page_size(self):
        for abi in apk.ELF:
            apk.library("x.so", elf(abi), abi)
        apk.library("x.so", elf("arm64-v8a", 65536), "arm64-v8a")
        for data, abi in ((elf("arm64-v8a", 4096), "arm64-v8a"), (elf("x86_64"), "arm64-v8a"), (elf("armeabi-v7a"), "arm64-v8a"), (b"", "x86_64")):
            with self.assertRaises(ValueError):
                apk.library("x.so", data, abi)

    def test_contents_match_the_checkout(self):
        sources = apk.bundled(apk.ROOT)
        for name in ("assets/i18n/de.ftl", "assets/i18n/en.ftl", *apk.MODELS, *apk.PRE_PLAY, apk.GODOT_NOTICE, apk.GODOT_COPYRIGHT, "THIRD-PARTY-NOTICES"):
            self.assertIn(name, sources)
        good = {entry: (apk.ROOT / source).read_bytes() for source, entry in sources.items()}
        good.update({f"lib/{abi}/{lib}": elf(abi) for abi in apk.RELEASE_ABIS for lib in ("libgodot_android.so", "libgui_godot.so")})
        german, model = "assets/assets/i18n/de.ftl", "assets/assets/models/card-play.gcnn"
        arm32 = {name for name in good if name.startswith("lib/armeabi-v7a/")}
        cases = {
            "complete": (good, True),
            "no German": ({k: v for k, v in good.items() if k != german}, False),
            "another model": ({**good, model: b"x"}, False),
            "no 32-bit tablet": ({k: v for k, v in good.items() if k not in arm32}, False),
            "no extension": ({k: v for k, v in good.items() if k != "lib/arm64-v8a/libgui_godot.so"}, False),
            "extra ABI": ({**good, "lib/x86/libgui_godot.so": b""}, False),
        }
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "x.apk"
            for name, (files, ok) in cases.items():
                with self.subTest(name):
                    with zipfile.ZipFile(path, "w") as archive:
                        for entry, data in files.items():
                            archive.writestr(entry, data)
                    if ok:
                        apk.contents(path, apk.RELEASE_ABIS)
                    else:
                        with self.assertRaises(ValueError):
                            apk.contents(path, apk.RELEASE_ABIS)

    def test_only_a_final_clean_build_is_a_release(self):
        self.assertEqual(apk.channel(self.facts(), True), "release")
        self.assertEqual(apk.channel(self.facts(), False), "development")
        self.assertEqual(apk.channel(self.facts(version_code=2000001), True), "development")
        self.assertEqual(apk.channel(self.facts(abis=["x86_64"]), True), "development")
        self.assertEqual(apk.channel(self.facts(signer_sha256="0" * 64), True), "unofficial")

    def test_manifest_names_absent_checks_and_binds_the_smoke(self):
        path, data = Path("x.apk"), b"apk"
        plain = apk.manifest(path, data, self.facts(), SOURCE)
        self.assertEqual(plain["checks"], {"apk-verify": "passed", "apk-reproducible": "not run",
                                           "emulator-smoke": "not run", "device-smoke": "not run"})
        self.assertEqual(plain["artifacts"], [{"name": "x.apk", "sha256": apk.digest(data), "bytes": 3}])
        evidence = {"apk_sha256": apk.digest(data), "result": "passed", "emulator": True, "device": {}, "checks": [], "limitations": ""}
        checks = apk.manifest(path, data, self.facts(), SOURCE, evidence)["checks"]
        self.assertEqual((checks["emulator-smoke"], checks["device-smoke"]), ("passed", "not run"))
        for bad in ({"apk_sha256": "0" * 64}, {"result": "failed"}):
            with self.assertRaises(ValueError):
                apk.manifest(path, data, self.facts(), SOURCE, {**evidence, **bad})

    def test_log_looks_only_at_the_last_process_of_the_app(self):
        start = "I/ActivityManager( 10): Start proc {}:" + apk.PACKAGE + "/u0a59 for activity x\n"
        old = start.format(20) + "I/godot   (   20): SMOKE ok old\n"
        log = old + start.format(30) + "E/AndroidRuntime(   99): FATAL EXCEPTION: other app\nI/godot   (   30): fine\n"
        self.assertEqual(apk.app_log(log), "I/godot   (   30): fine")
        self.assertEqual(apk.log_errors(apk.app_log(log)), [])
        for line in ("E/godot   (   30): SCRIPT ERROR: x", "F/libc    (   30): Fatal signal 11", "E/ActivityManager( 10): ANR in " + apk.PACKAGE):
            self.assertEqual(apk.log_errors(apk.app_log(log + line)), [line])
        self.assertEqual(apk.app_log("I/godot   (   20): SMOKE ok old"), "")

    def test_preset_matches_the_contract(self):
        preset = (apk.ROOT / "godot/export_presets.cfg").read_text(encoding="utf-8")
        android = preset[preset.index('name="Android"'):]
        self.assertIn(f'package/unique_name="{apk.PACKAGE}"', android)
        self.assertNotRegex(android, r"(?m)^permissions/\w+=true")
        smoke = (apk.ROOT / "godot/smoke.gd").read_text(encoding="utf-8")
        self.assertTrue(re.search(r'printerr\("SMOKE failed: "', smoke) and "no game result within" in smoke)


if __name__ == "__main__":
    unittest.main()
