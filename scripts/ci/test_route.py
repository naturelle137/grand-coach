#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Exercise the real shell entrypoint in disposable repositories; no Rust needed."""

import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import unittest
import unittest.mock

ROOT = Path(__file__).resolve().parents[2]


class Routing(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        # Git hooks export repository/index variables; fixtures own their state.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        shutil.copytree(ROOT / "scripts", self.repo / "scripts")
        self.write("rust-toolchain.toml", '[toolchain]\nchannel = "1.2.3"\n')
        self.git("init", "-q")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "user.name", "CI fixture")
        self.write("README.md", "before\n")
        self.write("crates/skat-core/src/lib.rs", "before\n")
        self.write("crates/skat-core/Cargo.toml", 'name = "skat-core"\n[features]\nserde = []\n')
        self.write("tools/example/Cargo.toml", 'name = "example"\n')
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        self.base = self.git("rev-parse", "HEAD").strip()

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, env=self.env, stderr=subprocess.PIPE).decode()

    def write(self, path, contents="changed\n"):
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(contents)

    def check(self, *args, env=None, ok=True):
        result = subprocess.run(
            ["bash", "scripts/check.sh", *args], cwd=self.repo,
            text=True, capture_output=True, env={**self.env, **(env or {})},
        )
        if ok:
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0, result.stdout)
        return result.stdout

    def route(self, **kwargs):
        args = ["route", "--base", self.base]
        for key, value in kwargs.items():
            args.extend(["--" + key, value])
        return dict(line.split("=", 1) for line in self.check(*args).splitlines())

    def test_docs_and_working_tree(self):
        self.write("docs/guide.md")
        self.git("add", ".")
        self.git("commit", "-qm", "docs")
        self.assertEqual(self.route()["code"], "false")
        self.write("crates/skat-core/src/lib.rs")
        self.assertEqual(self.route()["code"], "true")

    def test_representative_changes(self):
        for path in (
            "crates/skat-core/src/lib.rs", "godot/main.gd", "crates/gui-godot/src/lib.rs", "crates/skat-app/src/lib.rs",
            "Cargo.toml", "Cargo.lock", "crates/skat-core/build.rs",
            ".cargo/config.toml", "rust-toolchain.toml", "assets/model.bin",
            "scripts/helper.py", ".githooks/pre-push", ".github/workflows/other.yml",
            "unknown/path", ".github/instructions.md",
        ):
            with self.subTest(path=path):
                self.write(path)
                self.git("add", ".")
                self.git("commit", "-qm", path)
                route = self.route()
                self.assertEqual(route["code"], "true")
                if path.startswith(("godot/", "crates/gui-godot/", "crates/skat-app/", "assets/")):
                    self.assertEqual(route["gui"], "true")
                self.base = self.git("rev-parse", "HEAD").strip()

    def test_analysis_changes_run_the_slow_tests_before_merge(self):
        def regression(path):
            self.write(path, path)
            self.git("add", ".")
            self.git("commit", "-qm", path)
            route = self.route()
            self.base = self.git("rev-parse", "HEAD").strip()
            return route["regression"]

        for path in (
            "crates/skat-analysis/src/sampling.rs", "crates/skat-core/src/deal.rs",
            "crates/skat-nn/src/model.rs", "crates/skat-ai/src/baseline.rs",
            "crates/skat-coach/src/kontra.rs", "crates/skat-app/src/training.rs",
            "crates/skat-app/src/training/themes.rs",
            "crates/skat-app/src/training/theme_table.json",
            "crates/skat-app/src/training/pre_theme_table.json",
            "crates/skat-app/src/post_game.rs", "crates/skat-app/src/pre_play.rs",
            "crates/skat-app/tests/theme_drills.rs",
        ):
            with self.subTest(path=path):
                self.assertEqual(regression(path), "true")
        for path in (
            "docs/analysis.md", "godot/main.gd", "crates/gui-godot/src/lib.rs",
            "crates/skat-app/src/session.rs", "tools/nn-train/src/main.rs",
            "Cargo.lock", "assets/i18n/de.ftl",
        ):
            with self.subTest(path=path):
                self.assertEqual(regression(path), "false")
        # Unknown base: conservative. Deleting an analysis file counts.
        self.assertIn("regression=true", self.check("route", "--base", "missing"))
        self.git("rm", "-q", "crates/skat-analysis/src/sampling.rs")
        self.git("commit", "-qm", "delete")
        self.assertEqual(self.route()["regression"], "true")
        # The required result is then mandatory: a failed or skipped run is red.
        route = self.route()
        results = {"changes": {"result": "success", "outputs": route}}
        for job in ("lint", "portable", "visual", "native", "android", "msrv", "regression"):
            results[job] = {"result": "success"}
        for job in ("complete", "deep"):
            results[job] = {"result": "skipped"}
        self.check("ci-ok", env={"CI_NEEDS": json.dumps(results)})
        for result in ("failure", "skipped"):
            results["regression"] = {"result": result}
            self.check("ci-ok", env={"CI_NEEDS": json.dumps(results)}, ok=False)

    def test_android_compile_check_follows_rust_changes(self):
        for path, expected in {
            "crates/gui-godot/src/lib.rs": "true", "crates/skat-core/Cargo.toml": "true", "Cargo.lock": "true",
            "rust-toolchain.toml": "true", ".cargo/config.toml": "true", "scripts/check.sh": "true",
            ".github/workflows/ci.yml": "true", "scripts/ci/route.py": "true",
            "godot/main.gd": "false", "assets/i18n/de.ftl": "false", "scripts/helper.py": "false", "docs/guide.md": "false",
        }.items():
            with self.subTest(path=path):
                file = self.repo / path
                before = file.read_text() if file.exists() else ""
                self.write(path, before + "\n# changed\n")
                self.git("add", ".")
                self.git("commit", "-qm", path)
                self.assertEqual(self.route()["android"], expected)
                self.base = self.git("rev-parse", "HEAD").strip()
        self.assertIn("android=true", self.check("route", "--base", "missing"))
        # Deleting Rust code counts, and the selected job is then mandatory.
        self.git("rm", "-q", "crates/skat-core/src/lib.rs")
        self.git("commit", "-qm", "delete")
        route = self.route(event="pull_request")
        self.assertEqual(route["android"], "true")
        results = {"changes": {"result": "success", "outputs": route}}
        for job in ("lint", "portable", "visual", "native", "android", "msrv", "regression"):
            results[job] = {"result": "success"}
        for job in ("complete", "deep"):
            results[job] = {"result": "skipped"}
        self.check("ci-ok", env={"CI_NEEDS": json.dumps(results)})
        for result in ("failure", "cancelled", "skipped"):
            results["android"] = {"result": result}
            self.check("ci-ok", env={"CI_NEEDS": json.dumps(results)}, ok=False)
        del results["android"]
        self.check("ci-ok", env={"CI_NEEDS": json.dumps(results)}, ok=False)

    def test_deleted_and_renamed_paths(self):
        self.git("mv", "crates/skat-core/src/lib.rs", "docs-moved.md")
        self.git("commit", "-qm", "rename code to docs")
        self.assertEqual(self.route()["code"], "true")
        self.git("rm", "README.md")
        self.git("commit", "-qm", "delete docs")
        self.assertEqual(self.route()["code"], "true")
        self.base = self.git("rev-parse", "HEAD~1").strip()
        self.assertEqual(self.route()["code"], "false")

    def test_unknown_empty_and_errors(self):
        self.assertEqual(self.route()["code"], "true")
        self.assertIn("code=true", self.check("route", "--base", "missing"))
        self.check("route", "--event", "typo", ok=False)
        self.write("fake-bin/git", '#!/bin/sh\nif [ "$1" = diff ]; then exit 42; fi\nexec /usr/bin/git "$@"\n')
        (self.repo / "fake-bin/git").chmod(0o755)
        self.check("route", "--base", self.base,
                   env={"PATH": str(self.repo / "fake-bin") + ":" + os.environ["PATH"]}, ok=False)

    def test_event_ownership(self):
        # Exact workflow argument order: dispatch/schedule have no base SHA.
        for event in ("workflow_dispatch", "schedule"):
            output = self.check("route", "--base", "", "--event", event, "--schedule", "")
            self.assertIn("full=true", output)
            self.assertIn("code=true", output)
        self.write("README.md")
        for event in ("schedule", "workflow_dispatch"):
            route = self.route(event=event)
            self.assertEqual(route["full"], "true")
            self.assertEqual(route["code"], "true")
        self.assertEqual(self.route(event="schedule", schedule="23 3 * * 1")["deep"], "true")
        self.assertIn("deep=true", self.check("route", "--event", "workflow_dispatch", "--deep"))
        self.write("crates/skat-core/src/lib.rs")
        self.assertEqual(self.route(event="push")["regression"], "true")

    def test_deep_entrypoint_and_cargo_failures(self):
        self.write("fake-bin/cargo", '#!/bin/sh\nprintf "%s|%s|%s\\n" "$SKAT_RANDOM_GAMES" "$SKAT_MEPHISTO_GAMES" "$*" >> "$CI_CALLS"\n')
        (self.repo / "fake-bin/cargo").chmod(0o755)
        self.fake_rustc("1.2.3")
        calls = self.repo / "calls"
        env = {"PATH": str(self.repo / "fake-bin") + ":" + os.environ["PATH"],
               "CI_CALLS": str(calls), "SKAT_RANDOM_GAMES": "", "SKAT_MEPHISTO_GAMES": ""}
        self.check("deep", env=env)
        commands = calls.read_text().splitlines()
        self.assertEqual(len(commands), 2)
        self.assertTrue(all(c.startswith("1000000|100|") and "--release" in c for c in commands))
        self.write("fake-bin/cargo", "#!/bin/sh\nexit 42\n")
        self.check("pr", env=env, ok=False)
        self.check("complete", env=env, ok=False)
        self.check("native", env=env, ok=False)

    def fake_rustc(self, version):
        self.write("fake-bin/rustc", f'#!/bin/sh\necho "rustc {version} (abc 2000-01-01)"\n')
        (self.repo / "fake-bin/rustc").chmod(0o755)

    def test_only_the_pinned_rust_passes(self):
        self.write("fake-bin/cargo", '#!/bin/sh\necho "$*" >> "$CI_CALLS"\n')
        (self.repo / "fake-bin/cargo").chmod(0o755)
        calls = self.repo / "calls"
        env = {"PATH": str(self.repo / "fake-bin") + ":" + os.environ["PATH"], "CI_CALLS": str(calls)}
        for version in ("1.2.4", "1.2.3-beta.1", "1.2"):
            with self.subTest(version=version):
                self.fake_rustc(version)
                for tier in ("pr", "native", "android", "regression", "complete", "deep", "quick", "push"):
                    self.check(tier, env=env, ok=False)
                self.assertFalse(calls.exists(), "nothing compiles with another version")
        self.fake_rustc("1.2.3")
        self.check("native", env=env)
        self.assertTrue(calls.exists())
        # No pin, no gate. Routing needs no Rust at all.
        (self.repo / "rust-toolchain.toml").unlink()
        self.check("native", env=env, ok=False)
        self.fake_rustc("9.9.9")
        self.route()

    def test_workflows_name_no_second_version(self):
        workflows = ROOT / ".github/workflows"
        self.assertNotIn("rust-toolchain@stable", "".join(p.read_text() for p in workflows.glob("*.yml")))

    def test_required_results_fail_closed(self):
        for invalid in ("{}", "null", "invalid-json"):
            self.check("ci-ok", env={"CI_NEEDS": invalid}, ok=False)
        for event, changed in (("pull_request", "README.md"),
                               ("pull_request", "Cargo.lock"),
                               ("push", "Cargo.lock"),
                               ("workflow_dispatch", "README.md"),
                               ("schedule", "README.md")):
            with self.subTest(event=event, changed=changed):
                self.write(changed, event + changed)
                self.git("add", ".")
                self.git("commit", "-qm", "change")
                route = self.route(event=event, schedule="23 3 * * 1")
                code = route["code"] == "true"
                results = {"changes": {"result": "success", "outputs": route}}
                for job, required in {
                    "lint": True, "portable": code, "visual": code, "native": code, "msrv": code,
                    "android": route["android"] == "true",
                    "regression": route["regression"] == "true",
                    "complete": route["full"] == "true", "deep": route["deep"] == "true",
                }.items():
                    results[job] = {"result": "success" if required else "skipped"}
                self.check("ci-ok", env={"CI_NEEDS": json.dumps(results)})
                for job in results:
                    if results[job]["result"] == "success":
                        for failure in ("failure", "cancelled", "skipped", "", "neutral"):
                            bad = json.loads(json.dumps(results))
                            bad[job]["result"] = failure
                            self.check("ci-ok", env={"CI_NEEDS": json.dumps(bad)}, ok=False)
                for key, value in (("code", ""), ("full", "maybe"), ("gui", ""), ("android", "")):
                    bad = json.loads(json.dumps(results))
                    bad["changes"]["outputs"][key] = value
                    self.check("ci-ok", env={"CI_NEEDS": json.dumps(bad)}, ok=False)
                bad = json.loads(json.dumps(results))
                del bad["changes"]["outputs"]["code"]
                self.check("ci-ok", env={"CI_NEEDS": json.dumps(bad)}, ok=False)
                self.base = self.git("rev-parse", "HEAD").strip()
                # Start next route without previous code modifications.


def png(width, height, pixel):
    """A valid RGB PNG whose pixel (x, y) is pixel(x, y)."""
    import zlib
    rows = b"".join(b"\0" + b"".join(bytes(pixel(x, y)) for x in range(width)) for y in range(height))
    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


class LaunchCapture(unittest.TestCase):
    """scripts/godot-capture.sh: a launch run that succeeds without a real image must not pass."""

    GOOD = (1152, 648, lambda x, y: (x % 251, y % 241, (x + y) % 256))

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        (self.dir / "export").mkdir()
        (self.dir / "bin").mkdir()
        # No display server in the test: the fake xvfb-run drops its options and runs the command.
        fake = self.dir / "bin/xvfb-run"
        fake.write_text('#!/bin/sh\nwhile [ "$1" != ./grand-coach.x86_64 ]; do shift; done\nexec "$@"\n')
        fake.chmod(0o755)

    def capture(self, body, image=None):
        """Run the script against a fake executable; image is written to the requested path."""
        exe = self.dir / "export/grand-coach.x86_64"
        write = ""
        if image is not None:
            (self.dir / "image.png").write_bytes(image)
            write = 'for a; do case $a in --capture=*) cp "$IMAGE" "${a#--capture=}";; esac; done\n'
        exe.write_text("#!/bin/sh\n" + write + body)
        exe.chmod(0o755)
        out = self.dir / "out/launch.png"
        result = subprocess.run(
            ["bash", str(ROOT / "scripts/godot-capture.sh"), str(self.dir / "export"), str(out)],
            text=True, capture_output=True,
            env={**os.environ, "PATH": f"{self.dir / 'bin'}:{os.environ['PATH']}", "IMAGE": str(self.dir / "image.png")},
        )
        return result, out

    @unittest.skipUnless(os.uname().sysname == "Linux", "mock Windows tools on Linux")
    def test_windows_fallback_requires_a_valid_capture(self):
        # Exercise Windows orchestration without downloading Mesa or running Windows.
        for name, body in {
            "uname": "echo MINGW64_NT",
            "cygpath": 'echo "$2"',
            "curl": "exit 0",
            "sha256sum": "cat >/dev/null",
            "7z": ('for a; do case $a in -o*) dest="${a#-o}";; esac; done\n'
                   'mkdir -p "$dest/x64"; touch "$dest/x64/opengl32.dll" "$dest/x64/libgallium_wgl.dll"'),
        }.items():
            tool = self.dir / "bin" / name
            tool.write_text("#!/bin/sh\n" + body + "\n")
            tool.chmod(0o755)
        good = png(*self.GOOD)
        for first in ("exit 1", "echo 'CAPTURE ok 1152x648'", "cp \"$BAD_IMAGE\" \"$out\"; echo 'CAPTURE ok 1152x648'"):
            with self.subTest(first=first):
                exe = self.dir / "export/grand-coach.console.exe"
                exe.write_text(
                    '#!/bin/sh\nfor a; do case $a in --capture=*) out="${a#--capture=}";; esac; done\n'
                    'echo "$*" >> "$CALLS"\n'
                    'test -f ./extension.dll || exit 9\n'
                    'case "$*" in *opengl3*) ' + first + '; exit 0;; esac\n'
                    'cp "$IMAGE" "$out"; echo "CAPTURE ok 1152x648"\n')
                exe.chmod(0o755)
                (self.dir / "export/extension.dll").touch()
                calls = self.dir / "calls"
                calls.unlink(missing_ok=True)
                bad = self.dir / "bad.png"
                bad.write_bytes(png(640, 480, self.GOOD[2]))
                with unittest.mock.patch.dict(os.environ, {"CALLS": str(calls), "BAD_IMAGE": str(bad)}):
                    result, _ = self.capture("", good)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(len(calls.read_text().splitlines()), 2)
                self.assertIn("--rendering-driver d3d12", calls.read_text())
                self.assertFalse((self.dir / "export/opengl32.dll").exists())

    @unittest.skipUnless(os.uname().sysname == "Linux", "Linux branch of the script")
    def test_real_image_passes(self):
        result, out = self.capture("echo 'CAPTURE ok 1152x648'\n", png(*self.GOOD))
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertTrue(out.is_file())

    @unittest.skipUnless(os.uname().sysname == "Linux", "Linux branch of the script")
    def test_failures_do_not_pass(self):
        ok = "echo 'CAPTURE ok 1152x648'\n"
        cases = {
            "success without an image": (ok, None),
            "no capture report": ("", png(*self.GOOD)),
            "run error": (ok + "exit 3\n", png(*self.GOOD)),
            "script error": (ok + "echo 'SCRIPT ERROR: x'\n", png(*self.GOOD)),
            "wrong size": (ok, png(640, 480, self.GOOD[2])),
            "uniform image": (ok, png(1152, 648, lambda x, y: (30, 30, 30))),
            "two colours": (ok, png(1152, 648, lambda x, y: (255, 255, 255) if x < 576 else (0, 0, 0))),
            "not a PNG": (ok, b"not a png"),
        }
        for name, (body, image) in cases.items():
            with self.subTest(name):
                result, _ = self.capture(body, image)
                self.assertNotEqual(result.returncode, 0, result.stdout)


if __name__ == "__main__":
    unittest.main()
