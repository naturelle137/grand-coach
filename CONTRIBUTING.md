# Contributing to Grand-Coach

Thanks for your interest in contributing!

## Before you start

- Read the [Code of Conduct](CODE_OF_CONDUCT.md). It applies to all
  participation.
- Get an overview: [docs/vision.md](docs/vision.md) (goals and architecture),
  [docs/roadmap.md](docs/roadmap.md) (where the project stands) and
  [docs/decisions.md](docs/decisions.md) (what has already been decided).
- For larger changes, please open an issue first so we can discuss the idea.

## Language

The repository language is English (code, comments, commits, docs, PRs).
Skat terms stay German; see the [glossary](docs/glossary.md).

## Development setup

Install Rust via [rustup](https://rustup.rs) and a native linker. rustup takes
the version pinned in `rust-toolchain.toml`, with `rustfmt` and `clippy`
([Rust version](docs/testing.md#rust-version); the minimum supported is 1.95).
Alternatively, in a Fedora Distrobox, install the distribution packages
(verified on Fedora 44 with Rust 1.99.1). `scripts/check.sh` requires exactly the
pinned version. The second line adds the
libraries the game window needs at runtime (EGL/OpenGL and Wayland):

```sh
sudo dnf install -y rust cargo rustfmt clippy gcc
sudo dnf install -y mesa-libEGL mesa-libGL libwayland-egl libxkbcommon
```

On Windows 11, install Rust with rustup and the Visual Studio C++ Build
Tools (MSVC linker); the Windows build is checked in CI but has not yet
been tried interactively (see [docs/testing.md](docs/testing.md#platform-verification-m2)).

Start the game (Godot 4.5.1 with the `gui-godot` extension, verified on
Linux; `scripts/godot-headless.sh` downloads the pinned editor):

```sh
cargo build --locked --release -p gui-godot
godot --headless --editor --path godot --import --quit   # first use only
godot --path godot
```

With "Settings → Show seed" the status line shows the series seed;
`GRAND_COACH_SEED=<n>` starts that series again and turns the option on. The card faces in `assets/cards/` are generated; after
changing `tools/cardgen`, run `cargo run --locked -p cardgen` and commit
the result (a test compares them). The opponent portraits in
`assets/portraits/` work the same way with `cargo run --locked -p
portraitgen` (D-72). After every `Cargo.lock` change, run
`cargo fetch --locked` and `cargo run --locked -p notices` and commit
`THIRD-PARTY-NOTICES` (a test checks that it lists every crate).

All checks are bundled in
one script; activate the git hooks once per clone so it runs automatically
(`quick` before each commit, `push` with the complete FAST workspace
on code changes before each push):

```sh
git config core.hooksPath .githooks
scripts/check.sh          # full platform gate
scripts/check.sh pr       # Ubuntu PR regression and clippy/features
scripts/check.sh native   # native compile/IO/model/GUI/render smoke
scripts/check.sh android  # type check of the extension for the APK's ARM ABIs
scripts/check.sh complete # complete platform suite, including ignored tests
scripts/check.sh regression --release # all tests and every failure, fast build
```

With a comparison base, docs-only changes are linted
(including markdownlint and offline Markdown links/fixtures). Tests taking 2 s or more are marked
`#[ignore = "slow: CI only (docs/testing.md)"]`; the hooks skip them, main Ubuntu regression, nightly/manual complete suites
on both platforms and `scripts/check.sh` run them. Ubuntu PRs run the whole
FAST workspace plus deterministic app integration; Windows PRs compile all
targets/features and run selected native tests with a required render smoke.
Docs-only routing uses an explicit allowlist; shared and unknown files select
all FAST/native coverage. `scripts/check.sh test` remains an alias for `complete`. For the linters locally:
`sudo dnf install nodejs ShellCheck python3`; missing ones are skipped with a
warning. CI runs the same gate on every pull request; its check `ci-ok`
must pass before a PR can be merged. Details: [docs/testing.md](docs/testing.md).

Use `cargo fetch --locked` to download the locked dependencies in advance.
Build and test commands can then use `--locked --offline`, for example
`cargo test --locked --offline --all-features -- --include-ignored`. The test suite includes
10,000 seeded games and their deterministic replays, complete seeded
series through `skat-app` and headless GUI tests that play series by
clicks. The latency and estimation quality of the analysis are measured
by hand (see [docs/analysis.md](docs/analysis.md)):

```sh
cargo run --locked --release -p skat-analysis --example bench
```

The strength levels of the opponents are calibrated and timed by hand
(see [docs/ai.md](docs/ai.md)):

```sh
cargo run --locked --release -p skat-ai --example calibrate -- validation medium strong 200 10 0
cargo run --locked --release -p skat-ai --example latency
```

Many players are ranked by role (declarer, defender, mixed pairs) with the
[role tournament](docs/ai.md#role-tournament):

```sh
cargo run --locked --release -p skat-ai --example tournament -- CONFIG OUT.tsv tuning 2000 20 0
```

For the shipped model, v2 status and commands to generate data, verify
shards, train, probe and refine models, see [offline learned models](docs/learned-models.md).
For the Phase 2 seed audit, bounded pilot and HQ evaluation entrypoints,
see [the evaluation protocol](docs/phase2-evaluation.md). Analysis regression
fixtures run with `python3 -m unittest discover -s scripts/phase2 -p 'test_*.py'`.

For docs-only changes run `scripts/check.sh full --base origin/main`.
The lint tier checks tracked Markdown file/heading links offline. Run it alone
with `python3 scripts/markdown-links/check.py`, or its regression fixtures with
`python3 scripts/markdown-links/test_check.py` (Python 3 standard library and Git).
See [supported syntax and boundaries](docs/testing.md#offline-markdown-links).

The coach latency per human decision is measured by hand through
`skat-app` (see [docs/coach.md](docs/coach.md#latency)):

```sh
cargo run --locked --release -p skat-app --example coach_latency
```

The Godot checks run `scripts/godot-headless.sh [STAGE...]` (bilingual
interaction flows of `godot/tests/interaction.gd`, rendered and visual tests;
[stages and time limits](docs/testing.md#godot-checks); rendered captures with
`GODOT_DIALOGUE_SCREENSHOTS=DIR`, `GODOT_LEARNING_SCREENSHOTS=DIR`, see
[docs/testing.md](docs/testing.md#screenshots-of-the-frontend)), then
`scripts/godot-export.sh` (native export and launch smoke) and
`python3 scripts/package_test.py` for the portable package.

The Android APK needs the Rust targets `aarch64-linux-android` and
`armv7-linux-androideabi`, the Android SDK and NDK and a JDK; build it with
`scripts/android-export.sh OUT_DIR`
([build and signing](docs/packaging.md#build-sign-and-verify),
[checks](docs/testing.md#android-checks)).

New Rust
dependencies must have an [allowed licence](#allowed-third-party-licences)
and be listed in [docs/third-party.md](docs/third-party.md).

## Private reserved learner kit

Technical agents prepare the [#54 preregistration](docs/validation54.md) from
the exact clean source commit named by a verified native RC. Inside `skat-dev`,
prepare a **new private directory**, never the public repo or `docs/uat`:

```sh
python3 -B scripts/validation54-kit.py --archive PATH --out NEW_PRIVATE_DIR
python3 -B -m unittest discover -s scripts -p 'validation54_kit_test.py'
```

The builder verifies the package/source identity and immutable position hashes,
installs the native payload, binds a blank record to its executable SHA and
writes a launcher that opens confirmation only (`GRAND_COACH_VALIDATION=1`).
The learner needs no developer tools. Existing records are never overwritten;
a missing history stays exposure-incomplete. The key and reserved views are
excluded from the learner kit. The terminal owner verifies actual launch and
accepts/sends only finished learner-facing files. Human Initial/Delayed sessions
are optional research, not development or release gates. Agents own technical
and visual release checks; successful Windows CI suffices without a separate
Windows device or CEO acceptance (D-36, D-51, D-61).

## Branching

- `main` is the only long-lived branch.
- Work on a feature branch created from `main`, e.g. `feat/bidding-values`
  or `fix/null-ouvert-scoring`.
- Changes reach `main` only through a pull request; no direct pushes.

## Commit messages

We use [Conventional Commits](https://www.conventionalcommits.org/):
`type(scope): description`, scope optional.

| Type | Use for |
|------|---------|
| `feat` | a new feature |
| `fix` | a bug fix |
| `docs` | documentation only |
| `style` | formatting, no logic change |
| `refactor` | code change that neither fixes a bug nor adds a feature |
| `test` | adding or correcting tests |
| `chore` | build, tooling, dependencies, repository maintenance |

Example: `docs: add roadmap with milestones`

## Pull requests

- Keep PRs small and focused; review your own diff first.
- Describe what changes and why; reference issues where they exist.
- If a change affects a decision, the vision or the roadmap, update the
  matching file in `docs/` in the same PR.

Each PR receives one independent review in a fresh session from any
provider. Record the provider, reviewed commit, evidence and verdict in the
PR. Named blocking findings get one fix round; the CTO agent verifies them
and green required CI and merges; the CEO is not a technical reviewer. See D-27 and
[AGENTS.md](AGENTS.md#review-and-delivery-ownership).

## Automated implementation (Claude)

Maintainers can let Claude implement a single issue (D-27): Actions →
"Implement issue" → enter the issue number, or
`gh workflow run implement-issue.yml -f issue=<n>`. Claude works on the
branch `claude/issue-<n>` and opens a regular PR to `main`, which is reviewed
like any other PR. The procedure is the skill
`.claude/skills/implement-issue/SKILL.md`; the workflow ticks the issue's
checklist items the agent verified as done and accepts no other change to
the issue text (D-29). It runs the full gate before opening the PR (draft if
red) and starts CI for it (D-30). Requires the repository secret `CLAUDE_CODE_OAUTH_TOKEN`
(created with `claude setup-token`). Optional secret `PR_CREATION_TOKEN`:
a maintainer's fine-grained token (repository access to this repository,
permission "Pull requests: Read and write") that opens the PR, so it
triggers CI directly; without it the PR comes from `github-actions` and the
workflow dispatches CI itself.

## Licences

By contributing you agree that code is licensed under the EUPL-1.2 and other
content under CC BY-SA 4.0; see the licence section of the
[README](README.md#licence) for the details, including SPDX headers and
third-party files.

### Allowed third-party licences

Third-party code, libraries, fonts and content may enter the repository or
the build only under these licences (SPDX identifiers, D-42). Record them in
[docs/third-party.md](docs/third-party.md) first.

- **Code and libraries (crates, copied code)**: MIT, MIT-0, Apache-2.0
  (also `WITH LLVM-exception`), BSD-2-Clause, BSD-3-Clause, ISC, Zlib,
  BSL-1.0, Unicode-3.0, Unicode-DFS-2016, Unlicense, 0BSD, CC0-1.0 and
  MPL-2.0 (changed MPL files stay MPL-2.0).
- **Fonts**: OFL-1.1, Bitstream-Vera, Ubuntu-font-1.0 (unchanged only) and the code
  licences above.
- **Graphics, sounds, texts**: public domain, CC0-1.0, CC-BY-3.0,
  CC-BY-4.0, CC-BY-SA-4.0 and the permissive code licences above.
- **Multiple licences** (`A OR B`): allowed if one option is on the list;
  for `A AND B` every part must be. Note the chosen option if it is not
  obvious.
- **Development tools** that are only run, never shipped or copied (linters,
  CI actions): any OSI-approved licence, GPL included.

Not allowed: GPL, AGPL or LGPL only (no allowed alternative), SSPL, BUSL and
other source-available licences, NC and ND licences, proprietary files and
files of unclear origin. Anything not listed needs the maintainer's approval
and a new D entry in [docs/decisions.md](docs/decisions.md).

Every binary or package handed out must ship
[THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) next to the program (D-43).

## Debriefing backlog diagnostic

For paired CPU measurements of Classic FIFO and optional learned review ordering:

```sh
cargo run --locked --release -p skat-app --example coach_latency -- --fast-play 6 20000
```

This verified bounded diagnostic uses 24 samples and 20,000 nodes per task.
Omit the final argument for the interactive node budget. The trace, timing
boundaries and measured limits are documented in [the coach guide](docs/coach.md#fast-play-measurement).

For the verified bounded fair-worker control at the interactive budget:

```sh
cargo run --locked --release -p skat-app --example coach_latency -- --review-play fair 5 6 100000000
```

Use `cancel` for the historical baseline and `COACH_TRACE_ROUNDS=2` for the
same seeds repeated in-process. See the [paired scheduling protocol](docs/coach.md#bounded-fair-review-control-72)
for the real-driver headless comparison, contention and timing limits.
