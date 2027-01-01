#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Failure-oriented tests of the actual RC archive format and resource contract."""

import importlib.util
import json
import subprocess
from types import SimpleNamespace
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import package


class MeasurementTests(unittest.TestCase):
    def test_hung_gui_is_killed_and_reaped(self):
        spec = importlib.util.spec_from_file_location("package_measure", Path(__file__).with_name("package-measure.py"))
        measure = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(measure)
        # The driver reads /proc (Linux); this test also runs on Windows.
        with patch.object(measure.subprocess, "Popen") as popen, \
                patch.object(measure, "loadavg", return_value="0"), \
                patch.object(measure.time, "monotonic", side_effect=[0, 61]):
            process = popen.return_value
            process.poll.return_value = None
            with self.assertRaisesRegex(ValueError, "timed out"):
                measure.gui_run(Path("app"), {}, ".", 0)
            process.kill.assert_called_once()
            process.wait.assert_called_once()


class EmulatedTargetTests(unittest.TestCase):
    def load(self):
        spec = importlib.util.spec_from_file_location("emulated_target", Path(__file__).with_name("emulated-target.py"))
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_profile_rejects_smt_siblings_and_missing_igpu(self):
        target = self.load()
        node = {"pci-0000:00:02.0-render"}
        good = {c: {c, c + 10} for c in range(6)}
        self.assertEqual(target.profile_errors(sibling_sets=good, render_nodes=node), [])
        self.assertTrue(target.profile_errors(sibling_sets={**good, 1: {0, 1}}, render_nodes=node))
        self.assertTrue(target.profile_errors(sibling_sets=good, render_nodes={"pci-0000:03:00.0-render"}))


class PackageTests(unittest.TestCase):
    def setUp(self):
        self.files = {name: (package.ROOT / name).read_bytes() for name in (*package.LEGAL, package.GODOT_NOTICE, package.GODOT_COPYRIGHT, *package.MODELS, *package.PRE_PLAY)}
        self.files.update({"grand-coach.x86_64": b"godot executable", "INSTALL.md": b"install", "THIRD-PARTY.md": b"sources"})
        self.manifest = {"frontend": "godot", "binary": "grand-coach.x86_64", "models": [*package.MODELS, *package.PRE_PLAY],
                         "files": {k: package.digest(v) for k, v in self.files.items()}}

    def write(self, directory, files, windows=False):
        path = Path(directory) / ("test.zip" if windows else "test.tar.gz")
        path.write_bytes(package.archive_bytes(files, windows, 1700000000))
        return path

    def with_manifest(self, files):
        return {**files, "manifest.json": json.dumps(self.manifest).encode()}

    def test_both_formats_repeat_and_roundtrip_real_files(self):
        for windows in (False, True):
            files = self.with_manifest(self.files)
            self.assertEqual(package.archive_bytes(files, windows, 1700000000),
                             package.archive_bytes(dict(reversed(list(files.items()))), windows, 1700000000))
            with tempfile.TemporaryDirectory() as directory:
                path = self.write(directory, files, windows)
                self.assertEqual(package.verify(path)[1], self.files)
                snapshot = path.read_bytes()
                path.write_bytes(b"replaced")
                self.assertEqual(package.verify(path, snapshot)[1], self.files)

    def test_release_manifest_is_deterministic_and_lists_absent_checks(self):
        inner = {"channel": "release", "version": "1.0.0", "commit": "c" * 40, "rustc": "rustc 1.95.0",
                 "cargo": "cargo 1.95.0", "target": "x86_64-unknown-linux-gnu", "os": "Linux", "runner_image": {}}
        archive, data = Path("pkg.tar.gz"), b"archive bytes"
        first = package.release_manifest(archive, data, inner)
        self.assertEqual(first, package.release_manifest(archive, data, dict(reversed(list(inner.items())))))
        self.assertEqual(first["artifacts"], [{"name": "pkg.tar.gz", "sha256": package.digest(data), "bytes": 13}])
        self.assertEqual(first["checks"], {"archive-verify": "passed", "archive-reproducible": "passed",
                                           "native-smoke": "not run", "network-isolation": "not run"})
        smoke = {"archive_sha256": package.digest(data), "result": "passed", "os": "Linux",
                 "checks": ["launch"], "limitations": "none", "network_isolation": "not verified by this smoke"}
        done = package.release_manifest(archive, data, inner, smoke)
        self.assertEqual(done["checks"]["native-smoke"], "passed")
        self.assertEqual(done["checks"]["network-isolation"], "not run")
        smoke["network_isolation"] = "program-scoped outbound block"
        self.assertEqual(package.release_manifest(archive, data, inner, smoke)["checks"]["network-isolation"], "passed")
        with self.assertRaises(ValueError):
            package.release_manifest(archive, b"other", inner, smoke)

    def test_missing_notices_fail_even_with_rehashed_manifest(self):
        for missing in ("THIRD-PARTY-NOTICES", package.GODOT_NOTICE, package.GODOT_COPYRIGHT, "INSTALL.md"):
            files = dict(self.files)
            del files[missing]
            self.manifest["files"] = {k: package.digest(v) for k, v in files.items()}
            with tempfile.TemporaryDirectory() as directory:
                with self.assertRaises((ValueError, FileNotFoundError)):
                    package.verify(self.write(directory, self.with_manifest(files)))

    def test_a_package_without_the_godot_marker_is_refused(self):
        self.manifest["frontend"] = "egui"
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(ValueError, "Godot"):
                package.verify(self.write(directory, self.with_manifest(self.files)))

    def test_missing_or_mismatching_model_fails_even_with_rehashed_manifest(self):
        for name, content in ((package.MODELS[0], None), (package.MODELS[0], b"corrupt"), (package.MODELS[1], None)):
            files = dict(self.files)
            if content is None:
                del files[name]
            else:
                files[name] = content
            self.manifest["files"] = {k: package.digest(v) for k, v in files.items()}
            with tempfile.TemporaryDirectory() as directory:
                with self.assertRaises((ValueError, FileNotFoundError)):
                    package.verify(self.write(directory, self.with_manifest(files)))

    def test_incomplete_model_provenance_or_card_fails_even_with_rehashed_manifest(self):
        record = json.loads(self.files[package.MODELS[1]])
        cases = []
        for key in ("engine_commit", "source_provenance_sha256", "licence"):
            cases.append((package.MODELS[1], json.dumps({k: v for k, v in record.items() if k != key}).encode()))
        cases.append((package.MODELS[2], b"# card without sections\n"))
        for name, content in cases:
            files = {**self.files, name: content}
            self.manifest["files"] = {k: package.digest(v) for k, v in files.items()}
            with tempfile.TemporaryDirectory() as directory:
                with self.assertRaises(ValueError):
                    package.verify(self.write(directory, self.with_manifest(files)))

    def test_package_requires_engine_and_gdext_notices(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.write(directory, self.with_manifest(self.files))
            self.assertEqual(package.verify(path)[0]["frontend"], "godot")
        broken = {k: v for k, v in self.files.items() if k != package.GODOT_NOTICE}
        bad_text = {**self.files, package.GODOT_NOTICE: b"no licence here"}
        for case in (broken, bad_text):
            self.manifest["files"] = {k: package.digest(v) for k, v in case.items()}
            with tempfile.TemporaryDirectory() as directory:
                with self.assertRaises(ValueError):
                    package.verify(self.write(directory, self.with_manifest(case)))

    def test_build_refuses_a_missing_or_empty_export(self):
        with tempfile.TemporaryDirectory() as directory:
            export = Path(directory)
            with self.assertRaisesRegex(ValueError, "missing/empty Godot export"):
                package.build_godot(export, export / "out", False, "rustc", "x86_64-unknown-linux-gnu")
            (export / "grand-coach.x86_64").write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "missing/empty Godot export"):
                package.build_godot(export, export / "out", False, "rustc", "x86_64-unknown-linux-gnu")
            (export / "grand-coach.x86_64").write_bytes(b"x")
            with self.assertRaisesRegex(ValueError, "launch smoke"):
                package.build_godot(export, export / "out", False, "rustc", "x86_64-unknown-linux-gnu")
            (export / "smoke.txt").write_text("SMOKE failed\n")
            with self.assertRaisesRegex(ValueError, "launch smoke"):
                package.build_godot(export, export / "out", False, "rustc", "x86_64-unknown-linux-gnu")

    def test_windows_export_runs_under_git_bash_not_the_wsl_stub(self):
        self.assertEqual(package.bash_executable(False), "bash")
        with tempfile.TemporaryDirectory() as directory:
            git = Path(directory)
            with patch.object(package, "run", return_value=str(git / "mingw64/libexec/git-core")):
                with self.assertRaisesRegex(ValueError, "Git Bash not found"):
                    package.bash_executable(True)
                (git / "bin").mkdir()
                (git / "bin/bash.exe").write_bytes(b"x")
                self.assertEqual(package.bash_executable(True), str(git / "bin/bash.exe"))

    def test_godot_archive_marks_only_executables(self):
        files = {"grand-coach.x86_64": b"x", "LICENSE": b"y"}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "p.tar.gz"
            path.write_bytes(package.archive_bytes(files, False, 1, ("grand-coach.x86_64",)))
            with package.tarfile.open(path) as archive:
                self.assertEqual({i.name: i.mode for i in archive}, {"LICENSE": 0o644, "grand-coach.x86_64": 0o755})

    def test_changed_bytes_extra_files_and_unsafe_paths_fail(self):
        for name, content in (("grand-coach.x86_64", b"tampered"), ("extra", b"unexpected"), ("../escape", b"bad")):
            files = {**self.files, name: content}
            for windows in (False, True):
                with tempfile.TemporaryDirectory() as directory:
                    with self.assertRaises(ValueError):
                        package.verify(self.write(directory, self.with_manifest(files), windows))

    def test_stale_notices_fail(self):
        files = {**self.files, "THIRD-PARTY-NOTICES": b"stale"}
        self.manifest["files"] = {k: package.digest(v) for k, v in files.items()}
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(ValueError, "Cargo.lock"):
                package.verify(self.write(directory, self.with_manifest(files)))

    def test_runtime_identity_ignores_aslr_but_rejects_missing_libraries(self):
        with patch.object(package, "run", side_effect=[
            "libc.so.6 => /lib/libc.so.6 (0x1234)",
            "libc.so.6 => /lib/libc.so.6 (0xabcdef)",
            "libEGL.so.1 => not found",
        ]):
            first = package.linux_libraries("binary")
            self.assertEqual(first, package.linux_libraries("binary"))
            self.assertIn("/lib/libc.so.6", first)
            with self.assertRaisesRegex(ValueError, "runtime library"):
                package.linux_libraries("binary")

    def test_runner_identity_survives_windows_environment_case_normalization(self):
        expected = {"ImageOS": "win25", "ImageVersion": "20261111.1"}
        self.assertEqual(package.runner_image(expected), expected)
        self.assertEqual(package.runner_image({k.upper(): v for k, v in expected.items()}), expected)

    def test_firewall_setup_failures_remove_every_created_rule(self):
        for failure in ("second_add", "canary"):
            active = set()

            def run(command, **kwargs):
                name = next(arg[5:] for arg in command if arg.startswith("name="))
                if "add" in command:
                    if failure == "second_add" and active:
                        raise subprocess.CalledProcessError(1, command)
                    active.add(name)
                else:
                    active.remove(name)
            with self.subTest(failure=failure), tempfile.TemporaryDirectory() as directory:
                args, manifest, files = self.smoke_fixture(directory, windows=True)
                (Path(directory) / "System32").mkdir()
                (Path(directory) / "System32" / "curl.exe").write_bytes(b"curl")
                with patch.object(package.platform, "system", return_value="Windows"), \
                     patch.dict(package.os.environ, {"SystemRoot": directory}), \
                     patch.object(package.subprocess, "run", side_effect=run), \
                     patch.object(package, "canary_reaches_network", side_effect=[True, failure == "canary"]):
                    with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                        package.godot_smoke(args, manifest, files)
            self.assertEqual(active, set())

    def smoke_fixture(self, directory, windows=False):
        root = Path(directory)
        probe = "persistence-probe.exe" if windows else "persistence-probe"
        binary = "grand-coach.exe" if windows else "grand-coach.x86_64"
        archive = root / "package.zip"
        archive.write_bytes(b"archive")
        (root / probe).write_bytes(b"probe")
        args = SimpleNamespace(archive=archive, out=root / "out", windows_mesa=None, block_network=windows)
        manifest = {"binary": binary, "models": list(package.MODELS), "commit": "test"}
        files = {binary: b"app", **{name: self.files[name] for name in package.MODELS}}
        if windows:
            files["grand-coach.console.exe"] = b"console"
        return args, manifest, files

    def run_smoke(self, directory, failing=None, game_output="SMOKE ok 1 game\n", windows=False):
        args, manifest, files = self.smoke_fixture(directory, windows)
        blocked, probes, launches = [], [], []

        def block(install, programs, rules):
            blocked.extend(programs)
            rules.append("rule")

        def run(command, **kwargs):
            executable = Path(command[0])
            if executable.name.startswith("persistence-probe"):
                probes.append(command[1])
                self.assertTrue(not windows or executable in blocked)
                if command[1] == failing:
                    raise subprocess.CalledProcessError(1, command)
                if command[1] == "create":
                    Path(command[2]).write_bytes(b'{"events": []}')
                return SimpleNamespace(returncode=0)
            self.assertEqual(command[1:], ["--headless", "--", "--smoke"])
            env = kwargs["env"]
            history = Path(env["GRAND_COACH_DATA"]) / "learning-history.json"
            scenario = env.get("GRAND_COACH_SMOKE_SCENARIO")
            launches.append(scenario or "game")
            if scenario == "training":
                legacy = package.LEGACY_HISTORY
                good = failing != "legacy"
                history.write_text(json.dumps({**legacy, "format": 6, "events": legacy["events"] + ([{}] if good else [])}))
            return SimpleNamespace(stdout=game_output, returncode=1 if failing == "exit" else 0)

        with patch.object(package.platform, "platform", return_value="test"), \
             patch.object(package, "block_windows_network", side_effect=block), \
             patch.object(package, "unblock_windows_network") as cleanup, \
             patch.object(package.subprocess, "run", side_effect=run):
            package.godot_smoke(args, manifest, files)
        return args, probes, launches, cleanup

    def test_smoke_runs_every_lifecycle_stage_and_probe(self):
        with tempfile.TemporaryDirectory() as directory:
            args, probes, launches, cleanup = self.run_smoke(directory)
            self.assertEqual(launches, ["game"] * 5 + ["training"])
            for mode in ("create", "neural", "hybrid", "missing", "hybrid-missing", "format", "hybrid-format",
                         "encoder", "hybrid-encoder", "fallback", "hybrid-fallback", "check"):
                self.assertIn(mode, probes)
            smoke = json.loads((args.out / "smoke.json").read_text())
            self.assertEqual(smoke["result"], "passed")
            self.assertEqual(smoke["network_isolation"], "not verified by this smoke")
            cleanup.assert_called_once_with([])

    def test_windows_smoke_blocks_the_network_for_the_app_and_probe(self):
        with tempfile.TemporaryDirectory() as directory:
            args, probes, launches, cleanup = self.run_smoke(directory, windows=True)
            self.assertTrue(json.loads((args.out / "smoke.json").read_text())["network_isolation"].startswith("program-scoped"))
            cleanup.assert_called_once_with(["rule"])

    def test_smoke_fails_on_probe_marker_exit_script_error_or_lost_migration(self):
        cases = (("create", subprocess.CalledProcessError, "SMOKE ok x\n"), ("check", subprocess.CalledProcessError, "SMOKE ok x\n"),
                 ("fallback", subprocess.CalledProcessError, "SMOKE ok x\n"), ("legacy", ValueError, "SMOKE ok x\n"),
                 ("exit", ValueError, "SMOKE ok x\n"), (None, ValueError, "nothing\n"),
                 (None, ValueError, "SMOKE ok x\nSCRIPT ERROR\n"), (None, ValueError, "SMOKE failed: x\nSMOKE ok x\n"))
        for failing, error, output in cases:
            with self.subTest(failing=failing, output=output), tempfile.TemporaryDirectory() as directory:
                with self.assertRaises(error):
                    self.run_smoke(directory, failing, output)


if __name__ == "__main__":
    unittest.main()
