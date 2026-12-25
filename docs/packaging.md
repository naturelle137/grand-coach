# Portable packages

The workspace version is 1.2.0. Archive names include the source commit and
native target. Building a package does not create a release, tag, installer,
updater or network service and requires no administrator access. Published
packages must pass the release checks on their exact source commit.

The portable package is the Godot frontend (D-79): the exported Godot
executable with the `gui-godot` extension, the card faces, portraits and
translations in its pack, and the licences and models beside it. Packages of
the former egui frontend are no longer built or accepted by `verify`.

## Formats and environments

| Target | Package | Build environment | Runtime prerequisites |
|--------|---------|-------------------|-----------------------|
| x86_64 Linux | portable `.tar.gz`, executable `grand-coach.x86_64` | Ubuntu 24.04 CI; Fedora 44 local development | glibc compatible with the build host, libgcc, a Vulkan or OpenGL driver and a Wayland or X11 display for the window; see the manifest `ldd` output |
| x86_64 Windows | portable `.zip`, executables `grand-coach.exe` and `grand-coach.console.exe` | Windows Server 2025 CI, Rust MSVC and Visual Studio C++ Build Tools | Windows 11 x64, a graphics driver for Godot 4.5, Microsoft Visual C++ v14 x64 runtime and Windows UCRT |

Linux binaries are dynamically linked, not universal/static Linux binaries.
An Ubuntu build has a glibc 2.39 baseline; a Fedora-built artifact must not
be represented as having the Ubuntu baseline. Windows Server CI is not
interactive Windows 11. The smoke runs the engine headless, so it needs no
display or graphics driver and makes no GPU claim.

Cards (all three faces, God/Mephisto styles and backs), 24 portraits and the
de/en Fluent translations are bundled in the Godot pack (the `GODOT-LICENSE`
notice for the engine is part of the archive). The archive also carries EUPL,
CC BY-SA, dependency notices, Cargo.lock and the third-party asset inventory.
It ships the card-play model (`assets/models/card-play.gcnn`, its training
manifest and model card, D-63) and the experimental pre-play model
(`pre-play.gcnn`, `pre-play.json`, #74), checked for hash, size and licence.
Keep the `assets/models` directory beside the executable; the app searches it
first after `GRAND_COACH_MODELS`. `build` and `verify` fail unless the model
matches the SHA-256 and size in its manifest, the manifest names recipe,
engine commit, campaign, selection, supervised start, source-provenance hash
and CC-BY-SA-4.0 licence, and the model card has provenance, limits and licence
sections. Classic stays the default; a missing or corrupt model makes Neural
and Hybrid fall back to the corresponding Classic level without touching user
data. The shipped model covers card play only, so other phases (bidding, Skat,
Kontra) stay Classic. Neural levels stay experimental; no physical target
exists. Latency, RSS and package size are recorded only for an **emulated
target profile**, not physical target hardware
([results and limits](learned-models.md#emulated-target-profile-423)).

## Reproduce and inspect

Use a clean committed checkout, Python 3.11+, native Rust 1.95.0, Cargo and a
native linker (GCC on Linux; MSVC C++ Build Tools on Windows). With rustup,
set `RUSTUP_TOOLCHAIN=1.95.0`, which overrides the development pin in
`rust-toolchain.toml`. Fetch locked dependencies before disconnecting. `build` runs `scripts/godot-export.sh` (the
pinned Godot 4.5.1 and its SHA-512-verified export templates are the only
network access) with `SOURCE_DATE_EPOCH` and `GRAND_COACH_BUILD_COMMIT` set,
then packages the export.

```sh
cargo fetch --locked
python3 -B scripts/package_test.py
python3 -B scripts/package.py build --out /absolute/path/to/rc-output
python3 -B scripts/package.py verify /absolute/path/to/package.tar.gz
python3 -B scripts/package.py smoke /absolute/path/to/package.tar.gz --out /absolute/path/to/evidence
```

Use the `.zip` filename on Windows (Python launcher `py -3` is an alternative to
`python3`). `build --godot-export DIR` packages an existing
`scripts/godot-export.sh` output instead of exporting first. Fedora's native
Rust 1.99.1 can be used with `build --rust-version 1.99.1`; that is a distinct
build identity, not a reproduction of the CI binary. The build requires the
export's `smoke.txt` to show a passing launch smoke, rejects a dirty checkout,
missing/empty files and a stale notice inventory.

The manifest (`"frontend": "godot"`) pins the source commit, version, target,
Godot version, lockfile hash, exact rustc/Cargo identity, build command,
OS/runner image and per-file SHA-256 values. Linux records `ldd`. `verify`
fails without the Godot MIT licence (`assets/godot/GODOT-LICENSE.txt`) and
without the godot-rust MPL-2.0 entry in `THIRD-PARTY-NOTICES`. The adjacent
`.sha256` identifies the entire archive. The adjacent `persistence-probe`
(`.exe` on Windows) is a test helper linked to the same `skat-app` build; it
is not inside the application archive or required to play. Keep it alongside
the archive when running `smoke`. Checksums identify bytes but do not
authenticate unsigned packages.

`build` also writes `<archive>.manifest.json` next to the archive: artifact
name, SHA-256 and size, version, commit, rustc/Cargo, target/build OS and a
`checks` map (`archive-verify`, `archive-reproducible`, `native-smoke`,
`network-isolation`) where every check that did not run says `not run`. After a
smoke, `package.py manifest ARCHIVE --smoke evidence/smoke.json` rewrites it
with the smoke result, OS and limitations; it refuses a `smoke.json` of
different archive bytes. `network-isolation` is `passed` only for the Windows
program-scoped block. The file has no timestamps and is deterministic.
Linux evidence comes from a local or CI run, Windows only from CI output; a
platform without a recorded smoke is not claimed verified. This command does
not create a tag or publication.

Archive entry order, timestamps, ownership and modes are normalized. Each
build creates the archive twice and requires identical bytes from identical
payloads. Binary bytes are not claimed reproducible across hosts, compilers,
SDKs, linkers or checkout paths; the manifest makes those builds
distinguishable.

The dedicated **RC packages** workflow accepts manual dispatch on the branch
and builds both native targets. It uploads archives, checksums, the stage logs
and `smoke.json` for 14 days; it never publishes a release. Record the exact
run URL and head in the PR/handoff. Existing `ci.yml` and its complete-platform
release gate remain authoritative.

Linux CI additionally builds the pinned-base `scripts/package-runtime.Dockerfile`
and repeats the smoke with runtime libraries only, no Rust/Cargo or source
checkout, and `--network=none`. Only the archive/probe and the single Python
smoke script are mounted read-only. This catches prerequisites already
installed on build runners. It is not a clean OS installation or an
interactive desktop test.

## Install, launch, upgrade and remove

1. Verify the checksum; extract the archive into a new user-owned directory.
2. Run `./grand-coach.x86_64` on Linux or double-click `grand-coach.exe` on
   Windows. Start from any working directory. No Cargo, Python or source
   checkout is needed to play. Retain the legal files when distributing any
   copy.
3. History lives in `learning-history.json`, outside the installation:
   `$XDG_DATA_HOME/grand-coach` (absolute XDG path), otherwise
   `~/.local/share/grand-coach` on Linux; `%APPDATA%\Grand-Coach` on Windows.
   `GRAND_COACH_DATA` overrides the directory. Settings are kept in the Godot
   user directory. Recordings are saved to paths deliberately selected by the
   player. No directory means in-memory history.
4. Close all instances before upgrade. Back up the data directory and saved
   recordings; extract the new package into a separate directory and launch it
   using the same data location. The packaged commit defines the supported
   older history formats: these migrate in memory, and the next save writes
   that build's current format. Corrupt/unsupported files are preserved and
   require deliberate recovery. Do not promise backward compatibility after a
   newer build has saved a new format. The first running instance holds an
   exclusive advisory lock on `learning-history.json.lock` next to the
   history. A second instance shows a notice, reads the history for display
   and saves no learning history; it takes over only when it starts a new
   series after the first has closed. The empty lock file stays behind and
   blocks nothing by itself. Where the filesystem offers no file locking,
   instances are not coordinated (last save wins).
5. Uninstall by deleting the extracted installation and any manually created
   shortcut. This retains history and player-selected recordings. Delete those
   separately only when deliberately removing personal data.

## Automated evidence and remaining release checks

`scripts/package_test.py` checks the archive format and determinism, inventory,
tampering, extra/unsafe files, missing licences/notices/models, stale notices,
that a package without the Godot marker is refused, the build's refusal of a
missing or unsmoked export, and the smoke lifecycle below with a faked engine
(including every probe mode, failure propagation and the Windows firewall rule
cleanup).

`package.py smoke` verifies the archive hashes and extracts it. The linked
probe creates a valid history from actual training events through the existing
app API, then exercises, beside the installed models, Neural and Hybrid card
play and the fallback for missing, corrupt and format/encoder-incompatible
models. The extracted Godot executable then runs headless with `-- --smoke`
(one game played through the legal actions to its result) from the install
directory in fresh user-data directories, in these stages: install, restart,
same-build replacement (upgrade), a corrupted model, damaged-history
preservation and a format-1 history migrated and extended by a packaged
counting training (`GRAND_COACH_SMOKE_SCENARIO=training`). Every stage must
print `SMOKE ok`, no `SCRIPT ERROR`; the history must stay byte-identical across
the plain launches and valid after each. Finally the install directory is
deleted and the history must remain. On Windows, `--block-network` blocks the
installed programs with firewall rules proved by a curl canary.
`godot/tests/interaction.gd` (`scripts/godot-headless.sh`) covers the
interactive flows, including the reserved learner validation, in German and
English. The smoke makes no GPU, screenshot, interactive-input, Windows 11 or
clean-OS claim; `--windows-mesa` is accepted for the RC workflow but ignored.

Before release, agents execute the required functional, package and visual
checks in the [release test plan](release-test-plan.md), with the exact artifact
hash: valid history across restart and a supported-version upgrade, all
faces/languages, full series, coach/counting/quiz, open display,
recording/replay/post-game analysis and training. Record prerequisites,
install/uninstall results, environment, build, commands, seeds, inspected
screenshots and findings. Successful Windows CI suffices for Windows
verification; no separate Windows device, clean Windows 11 session or CEO
acceptance is a prerequisite. Keep the CI environment limits above explicit.
Learner research is optional and absent results limit comprehension, efficacy
and transfer claims, without blocking development or release. No
release/publication is authorised by these procedures.
