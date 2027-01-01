# Testing and verification gate

How Grand-Coach makes sure nothing with failing checks reaches `main`
(D-30). One script, `scripts/check.sh`, defines the checks; git hooks, CI
and agents only call it, so they cannot drift apart.

## Enforcement layers

| Layer | Runs | Tier | Binding? |
|-------|------|------|----------|
| Claude Code hooks (`.claude/settings.json`) | agent sessions, local and CI | – | activate the git hooks; block `--no-verify` and changing `core.hooksPath`; in CI a Stop hook keeps the agent working until everything is committed and `check.sh push` is green |
| `pre-commit` (`.githooks/`) | every commit | `quick` | local feedback; can be skipped by humans |
| `pre-push` (`.githooks/`) | every push | `push --base` | local feedback; can be skipped by humans |
| `implement-issue.yml` | after the agent, before the PR | `full --base` | red gate → draft PR with a warning |
| CI `ci.yml`, job `ci-ok` | every PR and push to `main` | `lint`; code: Ubuntu `pr`, Windows `native`, MSRV, for Rust changes also `android`; main and analysis PRs add `regression`; nightly/manual adds `complete` on both platforms | **required status check on `main`; the only hard gate** |
| CI `ci.yml`, job `deep` | weekly and on demand | `deep` | scheduled-run failure mails the maintainer |

Hooks are fast feedback, not security: anyone can skip them. Merge
protection rests on the required check `ci-ok`, which also covers the
agent in GitHub Actions, where no developer PC exists. Changes to the gate
itself (`scripts/check.sh`, `.githooks/`, workflows) are visible in review;
`implement-issue.yml` runs the gate from the base commit so the agent's
branch cannot weaken it.

Activate the git hooks once per clone (Claude Code does this automatically):

```sh
git config core.hooksPath .githooks
```

The hooks check the working tree, not exactly the staged or pushed
snapshot; CI checks the real commit.

## Rust version

CI and local development use one Rust version, the `channel` in
[`rust-toolchain.toml`](../rust-toolchain.toml). Raise it on purpose, in a
PR of its own that also fixes the new Clippy lints.

- With rustup (CI, Windows, most Linux setups) nothing to do: rustup reads
  the file; CI installs it with `rustup toolchain install`.
- The `skat-dev` toolbox has no rustup and uses Fedora's `rust` packages.
  Keep them at the pinned version. When the pin moves past them or Fedora
  moves past the pin, either raise the pin or install rustup in the toolbox
  (`sudo dnf install rustup && rustup-init`, then put `~/.cargo/bin` first
  on `PATH`).
- Every `scripts/check.sh` tier that runs Rust stops when `rustc --version`
  differs from the pin, so a green local gate means the same as a green CI.

Two jobs deliberately override the pin with `RUSTUP_TOOLCHAIN`: the MSRV job
(`rust-version` in `Cargo.toml`, D-34) and the RC packages
([packaging](packaging.md)), both at the minimum version.

## Tiers of `scripts/check.sh`

- `lint` (seconds, no compilation): whitespace, SPDX headers, rustfmt,
  markdownlint (`.markdownlint-cli2.yaml`), offline Markdown links and their
  positive/negative fixtures, shellcheck, actionlint.
- `complete` (alias `test`): clippy of the workspace with `--all-features`, clippy of
  each package with features without them, and every test including the
  slow ones (`--include-ignored`) with all features except GPU backends,
  all `--locked`.
- `android`: `cargo check` of the Godot extension for both ARM ABIs of the APK;
  needs the two Rust targets but no NDK.
- `quick` (pre-commit): `lint`, plus clippy when code files are staged.
- `push` (pre-push): `lint`; when code files changed since REV, clippy and
  the complete FAST workspace (conservative dependency closure).
- `full` (default; agents and `implement-issue.yml`): `lint` and `test`,
  for one complete platform. With `--base REV`, `push` and `full` skip compiling and testing
  when no code file changed since REV.
- `deep`: in release mode, `SKAT_RANDOM_GAMES` seeded random games
  (default 1,000,000) and `SKAT_MEPHISTO_GAMES` games with Mephisto on
  every seat (default 100).

**Slow tests.** A test that takes 2 s or more (measured alone,
`--test-threads=1`) gets `#[ignore = "slow: CI only (docs/testing.md)"]`.
Hooks and the FAST workspace skip it. Ubuntu regression (main and analysis
PRs) and the nightly, manual and RC complete suites on both platforms run
every ignored case.
No test or assertion is removed or reclassified by this change. Randomized
core tests (10,000 games) still run in FAST; ignored analysis/AI strength,
GUI full-series/variant/coach-soak cases move to those complete owners.
The ignored AI fairness, app-series async/stale-move/privileged and nn-train
fixture regeneration tests remain mandatory in Ubuntu PRs. Anything that takes minutes belongs in `deep`, with
a small default run in `complete`.

**Features.** One `cargo test --workspace` with every feature except GPU
backends covers everything: `skat-app` enables `serde` in every crate
anyway (feature unification), so a workspace run without features would
execute the same binaries. Without `serde` only derives and wire types are
missing, so the `test` tier checks that configuration with clippy per
package. If a feature ever changes behaviour, that package's tests also
run without it. GPU backends (`nn-train`'s `vulkan`) stay off in tests:
they need a GPU adapter, which the Linux runner lacks, they would make
Burn's default device a GPU in every crate (unification), and they double
the compile time. Clippy still checks them with `--all-features`; GPU
training is verified by hand (`nn-train smoke vulkan`).

## PR and platform routing

- `pr`: clippy all-target/all-feature, feature-off clippy, complete FAST
  workspace with the existing CPU test feature set, plus ignored
  `skat-ai --test fairness` privacy, `skat-app --test series` integration and
  `nn-train --test fixture` teacher-record regeneration. No package filtering. Fixed rules,
  scoring, permitted-view and coach/app regressions run before merge.
- `native`: `cargo check --workspace --all-targets --all-features` and
  per-feature-package `cargo check --all-targets` without features, then
  selected CPU tests. The Windows Godot export and launch smoke
  (`scripts/godot-export.sh`) run next to it in the `native` job. No Windows
  clippy or duplicate full portable suite in a default PR.
- `regression`: complete workspace tests including ignored tests, without
  repeating clippy, with `--no-fail-fast` so one run shows every failure.
  Locally, `scripts/check.sh regression --release` runs the same tests in
  release mode, where the search is optimised fully (the test profile stops at
  `opt-level = 1`). It is still long: one run took 1 h 55 min at host load
  40–70, 21 min of it compiling, so give it more than a 2-hour limit on a busy
  PC. Release mode drops `debug_assert!`s and overflow checks; CI keeps the
  debug run. Every main code push owns this broader Ubuntu regression
  alongside prompt FAST integration and Windows native validation. A failure
  needs immediate agent triage, not deferral to release.
- `android`: the tier above, in a job of its own when Rust code, a manifest, the
  lockfile, the toolchain or the gate itself changed, and on every nightly and
  manual run. It builds no APK; the [RC workflow](packaging.md#build-sign-and-verify) does.
- **Analysis PRs** run the same `regression` job before merge, and `ci-ok`
  requires it: a change under `crates/skat-core`, `skat-nn`,
  `skat-analysis` (with the sampler), `skat-ai`, `skat-coach`, in
  `crates/skat-app/src/training*` (the theme tables and their code),
  `post_game.rs`, `pre_play.rs`, `coach.rs`, `bidding_advice.rs` or
  `tests/theme_drills.rs`. The list is `ANALYSIS` in `scripts/ci/route.py`.
  Other PRs keep the shorter route. It adds about 45 minutes in a job of its
  own, next to `portable`. Run `scripts/check.sh regression` before pushing
  such a change.
- `route --base REV --event EVENT`: conservative classifier; `ci-ok` consumes
  `CI_NEEDS` JSON and strictly checks every mandatory job result. Python 3
  and Git are required. `lint` runs real temporary-repository routing and
  aggregation fixtures (`python3 scripts/ci/test_route.py`).

Only `.md` under `docs/` and root README/CONTRIBUTING/AGENTS/CLAUDE are
allowlisted as docs-only. Every other path (including build.rs, .cargo,
all manifests/lockfiles, toolchain, assets, scripts, hooks, workflows and
unknown files) runs complete FAST plus native. Deleted and renamed paths
are checked on both sides without rename detection; local tracked changes
count too. Empty diffs and unknown bases conservatively run code checks.
Diff/decoding/classifier errors fail the workflow, never produce docs-only.
Hooks use the same classifier; on classification errors they compile/test.

`changes` emits exactly six boolean strings. `ci-ok` rejects missing/invalid
or inconsistent routing, classification failure, and any mandatory failure,
cancellation or unexpected skip. Only documented inactive jobs may skip.
The `gui` selection covers `godot/`, `crates/gui-godot/`, `crates/skat-app/`
and `assets/`. The `screenshots` job renders the exported Godot launch scene
through `scripts/godot-capture.sh` on both platforms (CEO E31 A).
Protection and the required name `ci-ok` are unchanged.

Nightly schedules and every manual dispatch ignore diffs and run complete
suites on **both** platforms, plus PR/native/Android/MSRV checks. Dispatch CI on the
RC ref before release (`deep=true` additionally runs the deep soak). Monday's
nightly also owns weekly deep; the other six nights run complete platforms.
The deep command keeps its million-game/100-Mephisto defaults and GPU
exclusion policy. `ci-ok` also requires complete/deep results when selected.

### Exact critical and native inventory

FAST includes all non-ignored tests, including `skat-core` targets bidding,
kontra, play, scoring, variants and views; `skat-nn` encoder/model;
`skat-ai` fairness/trained_model; all `skat-coach` targets and `skat-app`
assist/coach/series (M6 count privacy included). Additionally the PR tier
runs `series::opponent_jobs_match_advance_and_reject_stale_moves` and
`series::mephisto_mode_sees_all_cards_where_configured` despite their
existing slow markers. The PR also runs ignored `skat-ai --test fairness`
cases `goldfish_is_fair_and_covers_every_phase`,
`medium_is_fair_and_covers_every_phase` and
`strong_is_fair_and_covers_every_phase`, and
`nn-train --test fixture` `fixture_regenerates_identically`: the teacher labels
with the shared analysis, so an analysis change can stale the fixture (#820).
Whole-workspace execution covers
transitive dependents.

Native Windows executes all non-ignored `skat-nn --test model` and
`skat-ai --test trained_model` cases (disk manifest/hash, legal decisions,
permitted views and fallback); `nn-train --test data` exact cases
`the_cache_returns_exactly_the_loaded_data` and
`cache_files_keep_wide_features` (temp-file roundtrips). The Windows Godot
export and launch smoke (`scripts/godot-export.sh`) run in the same job; they
do not certify a real native window.
App recording IO tests cover real temporary-directory save/reopen, capped growing
readers, malformed/unsupported/illegal/oversized files, missing/unwritable paths
and no-overwrite byte preservation. `gui-godot` adapter tests cover recording and
history interoperability, navigation, recovery and live-session isolation.
Full platform suites retain all remaining tests.

### Timing evidence

Each shared-script command prints elapsed seconds and exit status. For PR
comparisons record run/head/event, runner/toolchain, queue-start proxy,
checkout/setup, cache restore, clippy/feature passes, cargo-reported build,
test-binary durations, render and run-created-to-ci-ok separately. Restored
caches may still require rebuilding. Different scope/head/cache states are
not controlled A/B measurements; claim only observed changes, no promised
percentage. HQ223 baseline: PR 43109220476 reached ci-ok in 25:08 (Windows
critical); main 43041261025 in 10:42. Full-platform dispatch has broader
scope than a default PR and must be reported separately.

Linters missing locally are skipped with a warning; CI sets
`CHECK_STRICT=1`, where a missing linter fails. Local install (Fedora):
`sudo dnf install nodejs ShellCheck python3` (markdownlint runs via `npx`),
actionlint from its [releases](https://github.com/rhysd/actionlint/releases).

## Theme tables

`theme_table.json` and `pre_theme_table.json` (`crates/skat-app/src/training/`)
hold the shared analysis' answers, so analysis changes can stale them. The
slow tests in `skat-app/tests/theme_drills.rs` re-derive **every** row, and
fail on a stale row or one listed twice. Repair with:

```sh
cargo run --release -p skat-app --example theme_tables             # repair
cargo run --release -p skat-app --example theme_tables -- --check  # list only
```

It replaces each stale row at its place in the file, keeping theme and answer
class: first the same position with today's answer; for the rare themes
GuardTen and PlayThrough then a row of an earlier table version (`git log`);
then another position of the same deal; last, new deals (`--deals N`,
default 2000 per row). Exit status 1 means stale rows remain. Review the diff
and run the theme tests again.

## Offline Markdown links

The lint tier runs `python3 scripts/markdown-links/test_check.py` and
`python3 scripts/markdown-links/check.py`. Both need only Python 3 (3.9 or
newer) and Git; Python 3 is available in `skat-dev` and the Ubuntu CI lint
runner. The fixtures create temporary Git repositories and assert success,
exit status 1 for broken targets, and source/line/target diagnostics. They
also cover maintained hidden skills/templates and untracked scratch files.
The existing missing-linter policy applies to Python too.

The checker reads working-tree contents of **all tracked `.md` files** from
`git ls-files -z`, including templates, skills and historical documentation.
Untracked files are neither scanned nor accepted as link targets. Stage new
documentation before checking it. Targets may be tracked files or directories
containing tracked files; root-relative paths start at the repository root.
No HTTP requests are made, even for external reference definitions.

Supported syntax:

- Inline links/images, angle-bracket destinations, balanced parentheses,
  optional titles, full/collapsed/shortcut references and reference definitions.
  Reference labels are case-insensitive and whitespace-normalised; undefined
  references are plain text, as in Markdown.
- Relative paths, `..`, fragment-only links, URL-encoded paths/fragments and
  query strings (ignored for local file lookup). Paths cannot escape the repo.
- ATX (`#`) and Setext headings; lowercase GitHub-style anchors with punctuation
  removed, spaces replaced by hyphens, and duplicate suffixes `-1`, `-2`, etc.,
  including collisions with explicitly numbered headings. Inline code and
  common emphasis/link formatting are stripped when computing anchors.
- Top-level backtick/tilde fences, indented code, inline code and HTML comments
  are ignored. URI schemes and protocol-relative external links are skipped.

Boundaries: this is a repository Markdown subset, not a complete CommonMark
or GitHub renderer. Nested list/blockquote code and headings, raw HTML links
or explicit HTML anchor IDs, extension-generated anchors and complex inline
HTML/formatting are not supported. Keep maintained links/headings in the
supported syntax or extend the checker with fixtures before introducing such
constructs. Fragments in non-Markdown targets (e.g. PDF pages) are not checked.
The checker proves local target existence, not network availability or semantic
correctness. No maintained Markdown file is excluded to suppress a failure.

## Test coverage

Widget tests, walkthroughs and the screenshot gallery of the removed egui
frontend (`crates/gui-egui`, #524) are named below as the evidence they once
gave; they no longer exist. Their behaviour is covered by the `skat-app`
route, fixture and dialogue tests (`crates/skat-app/tests/fixtures/guided/`),
the `gui-godot` adapter tests and the bilingual Godot flows
(`godot/tests/interaction.gd`), see [godot-parity.md](godot-parity.md).

Fixed deals and seeded random games check legal play, settlement, replay
and seat isolation. Analysis fixtures compare against hand-computed results
and exhaustive minimax. AI arenas measure relative strength. Coach tests
cover lesson evidence, disclosure, warnings and cancelled or stale jobs.
Session and headless GUI tests play series through the public interfaces.
Model tests cover legal inference, fallbacks, shard replay, training and
checkpoint resume. The commands for [calibration](ai.md#calibration-protocol)
and [training](learned-models.md) exercise the standalone tools.

Recording tests supplement the fixed Farbspiel/Grand/Null legal-history
fixtures with file round trips, incomplete and all-pass records. Navigation
boundaries are checked against independently applied core events and seat
views. GUI checks retain the original score sheet, recording and coach view;
recording windows cannot apply moves and analyse only a requested replay comment. These checks do not
claim session resumption.

Practice tests (`skat-app/tests/practice.rs`) start attempts from a real
late-series game with a non-default dealer, reproduce the recorded game from
the same human choices (cards, seats, levels and seeds), check Goldfish, God
Mode, Mephisto and Kontra/Re configuration and visibility, complete and
abandon attempts with alternative legal choices without changing the live
view, recordings or saved file bytes, reject stale moves and coach results
across sessions and attempts, and recover from invalid/unsupported records.
GUI tests park and deliver pending live opponent and coach work, cancel and
disconnect practice work, and drive the German and English
viewer-to-practice-to-return flow through real widgets.

Replay-comment tests (`skat-app/tests/replay_coach.rs`, D-67) check the exact
pre-action view (hand, own Skat, Ouvert cards, bidding, current trick, no
later trick) against the documented fixture deal, a late-series dealer that
moves the human, the chosen action and legal alternative with role, seat and
basis, forced/cancelled/all-pass/in-progress honest status, and stale-result
rejection after every change and across identical or reopened recordings,
while the live session, its pending coach job and file bytes stay unchanged.
A `skat-app` unit test substitutes concealed cards under an identical
permitted view and gets identical historical jobs and comments; only
hindsight jobs differ. A `compile_fail` doctest keeps replay results out of
`Session::finish_coach`. `gui-egui/tests/replay_coach.rs` drives selection,
historical and hindsight requests, reveal, rapid changes, cancel/retry,
close/reopen and practice start in both languages. Latency:
`cargo run --locked --release -p skat-app --example replay_coach_latency`.

Recording review (D-69): `skat-app/tests/entry.rs` plays games in the app,
re-enters them and requires the same post-game items and Kontra/Re lines from
both recordings. `tests/replay_review.rs` checks the learning-history moments
against independent single historical comments and `skat_coach::moments`
(game order, decision/prefix/context mapping with forced decisions skipped,
legal alternative, navigation shows the cached historical comment), jobs
holding only the core-reconstructed permitted view and its view seed,
determinism and focus-only reselection, cancel/time limit/retry/budget/stale
results, hindsight kept out, all-pass and in-progress scope, and the
untouched live session and file. Its ignored production-budget case runs the
fixtures with the real limits. `gui-egui/tests/replay_review.rs` drives
request, cancel, continue, moments, navigation, hindsight, close/reopen,
practice start and a saved in-progress file in both languages. Latency and
cancellation:
`cargo run --locked --release -p skat-app --example replay_review_latency`.

### Combined M7 acceptance

`skat-app/tests/closed_evidence.rs` pins a public observation on the late
Herz fixture (the human defends in Hinterhand): the declarer's S9 on CA in
trick 3 proves a Kreuz void, taught as the proven-void lesson at the human's
trick-4 card and as that decision's review moment; at trick 2 no void exists,
and the declarer's Pik void (H9 on S8, played after the human's trick-4
card) appears only at the trick-6 lead. Trumpf counts 6/6/3 follow from the
documented deal. For every analysed card decision of all six fixture
variants (declarer and defender) the stated voids and Trumpf count equal an
independent public-trick deduction, and a void or Trumpf lesson assigns no
concealed card. Open-display recordings yield the same review jobs, seeds
and results as their closed twins. Review moments keep the D-58 role,
metric sign, noise and provisional rules as declarer and defender.

`gui-egui/tests/replay_review.rs` drives the combined flow in both languages:
the open display chosen in the new-series dialog (not God Mode), a game
played by clicks and saved, the next live game waiting, reopening, trick
navigation back and forth, an exact recorded decision reached back and
forth, its historical comment equal to the application's closed-view
comment, the whole review with every frame timed while it works, reveal and
hindsight that change neither review nor historical comment, replacement by
another open recording while a comment is requested, that recording's
proven-void lesson, and a same-deal practice attempt that keeps the open
display, deviates and returns. Live view, recordings, both files and the
score sheet stay unchanged; the live decision stays playable. The ignored
`frames_stay_responsive_while_the_production_budget_review_works` times the
frames of a production-budget review. Measured locally (test profile):
small budget 36 frames per language while the review worked, slowest about
3 ms; production budget about 350 frames, slowest about 10 ms, review about
0.8 s for 7 analysed decisions. These are fixture measurements, not latency
guarantees; whether a superseded comment was still running at a GUI
transition depends on timing, so deterministic stale-result rejection is
pinned by the application tests. These runs do not establish human comprehension
or transfer. Successful Windows CI suffices for Windows verification (D-36).

### Learning history (D-70)

`skat-app/tests/learning.rs` records the actual
retrieval events of seeded sessions, saves and reopens them, and checks the
summary, deduplication of repeated batches and reloads, distinct series,
practice and retry attempts with coinciding question IDs, help and visible
aid never counted as unaided, empty and reset histories with the kept
attempt counter, and malformed, unsupported, inconsistent and oversized
files reported, unchanged and set aside without replacing an earlier one.
`skat-app/tests/training.rs` replays the four training fixtures move by move
through the rule engine and compares them with facts frozen by hand
(seat, role, game, tricks, hand, expected count and its parts) and with
oracles over the full deal and the public tricks; it checks both roles,
Farbspiel and Grand per family, the void boundary one card earlier, Null
without a Trumpf question, the answer/help/skip/retry/next/topic contract,
deterministic replays, training attempts kept apart from series and
practice with duplicates and context mismatches refused, reset, lossless
migration of a literal format 1 file and unchanged invalid or newer files.
A unit test swaps unseen cards of one follow class between the two other
hands and requires identical views, help, feedback and events.
`skat-app/tests/learning_responses.rs` checks format 3 provenance against
hand-written expectations: exact, too high, too low, unrecorded legacy
mismatch and skips with and without help per topic and context, empty and
sparse histories, window boundaries at 19, 20 and 21 settled responses with
positions, attempt ranges and contexts, windows over interleaved attempts,
duplicates, reloads and reset, refused missing or inconsistent provenance,
literal format 1 and 2 files migrated unversioned and written back
unchanged in shape, and files with impossible provenance kept unchanged.
`skat-app/tests/learning.rs` additionally checks that real session and
training events carry their lesson revision, that only answers carry the
exact count, and that a pending question keeps its lesson when the question
set changes.
`gui-egui/tests/training.rs` runs the training through the real widgets in
both languages and returns to an identical live table.
`gui-egui/tests/learning.rs` answers and skips questions through the real
widgets, restarts on the same file, reads the window, cancels and confirms a
reset, and keeps a damaged or newer file until it is set aside, in both
languages; it reads exact category cells, window labels, the sparse note and
provenance lines of a hand-built legacy-plus-new history in de/en.
Screenshot scenarios `learning-*` show the empty, recorded,
reset-confirmation and damaged states, `learning-categories(-en, -narrow)`
a format 2 file extended by real answers and `learning-compare(-en)` the
earlier/recent windows; `training-*` show the topic choice,
both families and roles, help, retry, feedback, the boundary, the learning
history with training rows, a narrow view and the return to the live table.

## Godot checks

`scripts/godot-headless.sh [STAGE...]` runs the Godot checks on the pinned
Godot; without a stage it runs all of them. A red stage does not stop the
others, so one run names every failure, and a single stage can be repeated by
name.

| Stage | Checks | Limit per Godot run |
|-------|--------|---------------------|
| `interaction` | `godot/tests/interaction.gd`, DE and EN, headless | 30 min |
| `panel` | no coach text cut, rendered under `xvfb-run` | 30 min |
| `quit` | closing the app while it computes, 30 runs | 3 min |
| `replay` | replay evidence and replay question | 2 min |
| `coach-trace` | coach texts of 20 seeded games | 2 min |
| `post-game-trace` | post-game notes of 20 seeded games (release build of the Rust part) | 2 min |
| `visual` | every `godot/tests/*_visual.gd`, rendered under `xvfb-run` | 15 min |

`panel` and `visual` are skipped on Windows (no Xvfb). `visual` builds the
extension with `CARGO_PROFILE_DEV_OPT_LEVEL=3`: parts of the advice have a
wall-clock deadline, so a slow build answers some positions differently.

**Time limits.** `GODOT_TIME_SCALE` (a whole number) multiplies every limit,
including the waits inside the tests. Unset, it is 1 in CI and
`1 + load average / cores` elsewhere, taken anew before each run. A check
that runs into a limit prints its log and a `TIME LIMIT` line; if nothing
else failed, the script exits 124 instead of 1.

**One flow.** `GODOT_<issue>_ONLY=1 scripts/godot-headless.sh` (listed in
`interaction.gd`; `GODOT_LAYOUT_ONLY` too) runs only that flow and exits 0
when it prints `Godot flow passed`; `GODOT_830_ONLY` runs the `panel` stage.

**Exit codes of the tests.** Godot goes on after a failed `assert` and exits
0 or hangs. Every script in `godot/tests` therefore extends
`res://tests/test_case.gd` (checked by the `lint` tier), which ends the run
with exit code 1 on a failed assert, a script error or an engine error, also
when a test is started directly with `godot --script`. A script that does not
parse, or a project that was never imported (`godot --headless --path godot
--import`), ends non-zero as well. Waits use `time_limit(milliseconds)` from
the same base.

## Screenshots of the frontend

The egui screenshot gallery (`cargo run -p gui-egui --example screenshots`, D-45)
was removed with egui (#524). Frontend changes are checked in Godot:

- The [Godot checks](#godot-checks) run the bilingual interaction flows of
  `godot/tests/interaction.gd` (table, bidding, dialogues, coach, replay,
  training, learner validation, settings) on the pinned Godot; a failed assert
  fails the script. Each run (and `godot-export.sh`) uses its own
  `XDG_DATA_HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME` under its temporary
  directory, so parallel runs never share `user://`; every Godot call is bounded
  by `timeout --kill-after` in its own session and killed when the script ends.
- The same script closes the app while an opponent move, bidding advice or card
  advice is computing (`godot/tests/quit_running.gd`, five runs per case, with
  and without freeing the table first, no teardown wait): a clean exit, and on
  Linux no thread of the extension left once the table is freed. Godot unloads
  the extension at exit, so the adapter joins every analysis thread (#900).
- With a display (or `xvfb-run -a` and lavapipe), the same flows write rendered
  captures: `GODOT_DIALOGUE_SCREENSHOTS=DIR` (dialogues),
  `GODOT_LEARNING_SCREENSHOTS=DIR` (training, catalogue, history),
  `GODOT_LAYOUT_SCREENSHOTS=DIR` (table layout per size and phase) run through
  `godot --path godot --script res://tests/interaction.gd`. Agents inspect the
  captures; they support the independent review and do not replace looking at
  the change in a real window.
- `scripts/godot-measure-rendered.sh` measures a rendered Linux export.
- `scripts/godot-export.sh` with `NATIVE_RENDER_DIR` set (the `native` job) runs
  `scripts/godot-capture.sh`: the exported app starts non-headless in software
  rendering (compatibility OpenGL on Xvfb and Mesa llvmpipe on Linux; the pinned Mesa llvmpipe of
  `package-rc.yml`, then Direct3D 12 WARP if OpenGL fails, kept out of the export, on Windows), draws the launch
  scene into a fixed 1152×648 viewport, even if Windows limits the physical
  window to its runner display, and saves `$NATIVE_RENDER_DIR/launch.png`.
  `scripts/png-check.py` fails
  a missing, wrong-sized (1152x648) or blank image; `scripts/ci/test_route.py`
  tests these failures.
- `implement-issue.yml` still embeds screenshots an agent wrote to its
  screenshot directory in the PR body (orphan branch `screenshots`,
  `issue-<n>/`); its fallback exports Godot and captures the real launch scene when
  Godot, adapter, app or asset changes have no agent-provided PNG. The
  `screenshots` CI job uses this same path on Linux and Windows and retains
  `SHA256SUMS` plus artifact upload.

The old scenario names mentioned in the dialogue sections below
(`guided-*`, `table-*`, `recording*`, `replay-*`, `review-*`, `open-display-*`)
belong to that removed gallery; their routes survive as `skat-app` fixtures
(`crates/skat-app/tests/fixtures/guided/`) and Godot flows.

## Android checks

The layout is tested on the PC, the APK in an emulator (D-87):

1. `scripts/check.sh android` type-checks the extension for both ARM ABIs (no NDK
   needed). `scripts/android_package_test.py` tests the APK checks.
2. Build for the emulator with `ANDROID_ABIS=x86_64`
   ([packaging](packaging.md#build-sign-and-verify)) and install it with
   `adb install -r`. `scripts/android_package.py smoke` plays one game without touch
   (the RC workflow does this on Android 8.1 through `scripts/android-emulator.sh`).
3. Use one phone and one tablet profile: 1080 × 2340 (Galaxy S25) and
   1200 × 1920 with Android 8.1 (Galaxy Tab A 2016).
4. In both orientations, and after turning the device in every phase, play a
   series with advice, a drill, a review and the settings. Close the app and
   resume the series. Try a neural opponent: no Classic fallback notice means
   that the models were unpacked.
5. Read `adb logcat -s godot` for script errors and inspect screenshots
   (`adb exec-out screencap -p`).

An emulator runs the x86_64 library. It shows neither that the ARM libraries
work nor how fast, smooth or readable the app is on a device; record real-device
checks separately and never infer them.

## Platform verification (M2)

The desktop app has been played interactively on Linux/Wayland. CI builds
and exercises the headless GUI on Linux and Windows Server. Successful Windows
CI is sufficient Windows verification (D-36); no separate Windows device or
CEO interactive acceptance is required. This does not claim an observed
interactive Windows 11 session. Agents own functional and visual checks and
inspect actual results, including any model-assisted screenshot findings.
Platform smoke checks exercise launch, a series through to the score sheet,
languages and card faces.

## Release validation

Once release features and packages are ready, agents execute the required
functional, package and visual checks in the [release test plan](release-test-plan.md),
fix findings and repeat affected checks. Green complete CI on both platforms,
one fresh independent review and protected PR integration remain required.
Successful Windows CI suffices; no CEO Windows/manual/UAT/learner test is a
development or release gate (D-36, D-61). Human participation is considered
only for a concretely necessary test demonstrably impossible otherwise.
Optional [learner research](coach-validation.md) remains unperformed until
actual observations exist; technical fixtures prove only their tested claims,
not comprehension, learning efficacy or transfer. Missing observations do not
block progress or release. Publication authorisation is separate.

### Catalogue focus sessions (D-73)

`skat-app/tests/focus.rs` exercises independently specified count/judgement
responses across all twenty-one families (including the pre-play hand-structure and game-value families, the next-lead family, the Null overtaking family, the Drücken family, the Augen balance family the higher-Trumpf family, the opposing-Trumpf family and the Null defender family the public-reading family the Null suit-exposure family the trick-news family the follow-suit family the partner-lead family the Trumpf-range family the declarer trick-safety family and the Augen-target family, with wrong-answer and wrong-shape cases), answer-before-feedback, the possible/certain
counterexample, boundaries, unsupported counts, unknown IDs/revisions, durable
unanswered exposure, retries, sticky assistance, deduplication, reset and lossless
formats 1/2/3 migration. The original catalogue oracle and hidden-substitution
witness tests remain unchanged. `gui-egui/tests/focus.rs` exercises the actual
German/English widgets through answer/help/skip/retry/next/exit and restart;
compares live game and recording before/after, and preserves corrupt/newer files.

Screenshot scenarios `focus-count`, `focus-changed`, `focus-help`,
`focus-mechanism`, `focus-feedback`, `focus-certain`, `focus-boundary`, `focus-practice` (and
`-en`) and `focus-void(-en)-narrow` show the actual session states. The existing
Linux/Windows screenshot CI renders them and records individual PNG SHA-256
hashes alongside the gallery. These are technical checks; optional learner
observations remain uncollected, and release publication requires separate
authorisation.

## Mechanism-response evidence (#13)

`crates/skat-app/tests/mechanism_responses.rs` independently specifies the
complete possible/certain/absent answer matrix and unsupported inputs, legal
catalogue positive/negative/uncertain responses, mixed help/skip/unanswered
opportunities, repeats, dedup, restart/reset, incomplete exposure and
19/20/21-settlement windows. Counting summaries remain unchanged.
`crates/gui-egui/tests/learning.rs` asserts the actual German/English
mechanism labels, denominators, sparse fallback and window category cells.
The screenshot scenarios `mechanism-responses`, `mechanism-trends`, their
`-en` variants and `mechanism-trends-narrow` show the changed overview;
`learning-empty`/`learning-empty-en` cover its empty state. Both platform CI
galleries produce individual SHA256SUMS. The terminal owner verifies final
technical platform evidence. Human learning evidence remains unobserved
optional research, not a release gate.

## Reserved validation technical checks (#54)

`skat-app --test validation54` exercises both reserved sets without rendering
or printing their permitted views: first answers, exact equality, external
exposure, sticky help/repeats, unclear/skip/stop, actual timestamps, format 4
migration and forged versions/provenance. Catalogue unit tests use handwritten
facts, independent core positive/negative witnesses and concealed-hand/Skat
substitutions. These are technical inputs, never learner observations.

`gui-egui --test focus` drives actual de/en entry, hidden feedback, verbatim
fields, help/retry/skip/unclear/exit and durable history. The only new gallery
scenarios are `validation-entry[-en]` (no position) and `validation-form[-en]`
(the same form with an explicitly labelled **public** practice case).
Never add a reserved position to a gallery. `scripts/validation54_kit_test.py`
checks source/build mismatch, immutable task hashes, separate blank records,
withheld key and refusal to overwrite existing personal data. The same RC
packager verifies the installed executable's notices/resources and hashes.
Packaged lifecycle checks remain required technical work; successful Windows
CI suffices for Windows verification. Actual human Initial/Delayed sessions
remain optional research, unperformed until observed; this suite cannot
supply human responses or learning evidence.

## Grand WinEarly verification (#161)

`skat-coach/tests/guided_win_early.rs` preserves the frozen handwritten A–E
expectations: ten case/role combinations, 16 named winners, 58 legal completion
witnesses, equal permitted-view pairs, extra unseen substitutions and
exclusions. `skat-app` tests named `grand_win_early` cover consent, hidden
pairs/God Mode, free play, actual replies and lifecycle boundaries.
The ignored bilingual egui widget test `win_early` was removed with egui (#524).

The egui widget walkthrough of a seed-0 Grand Ouvert Hand game was removed with
egui (#524); the `skat-app` route tests keep the reveal, alternative legal card
and observed winner.

Screenshot scenarios `guided-grand-early-{orient,act,observed}` each have an
`-en` variant. Action and observation also have `-narrow` and `-en-narrow`
variants at 960x640; desktop is 1440x1000. All replay the frozen seed0 ordinary
route through real widgets, MH declarer only. Side-master and defender roles
are core/app fixture evidence, not ordinary renders. Main regression,
independent review and both-OS archive/hash/visual acceptance remain required
technical checks. Optional human research supplies no results until observed.

## Null last-seat dialogue verification (#165)

`skat-coach --test guided_null_last` ports the independently frozen #165
oracle and separately labelled addendum. App tests matching `null_last`
exercise actual new lessons, every legal fixture/ordinary completion,
privacy, consent, return and stale/reset boundaries. The ignored egui GUI suite
(`null_last`) was removed with egui (#524); the app tests keep every legal
fixture/ordinary completion.

The screenshots example includes forty `guided-null-last-*` ordinary views
and thirty-two `guided-null-fixture-*` component views. Names and evidence
boundaries are in [the walkthrough](guided-dialogue.md#null-declarer-last-to-the-current-trick-165).
The fixture JSON is checked against actual Session output; it is not the
handwritten domain oracle or ordinary-route evidence. Local inspection must
cover every new PNG without cropping, scaling or repairing source pixels.
Both full OS archives, their API digest/size, exact sets and every file hash,
merged-main regression and personal cross-platform inspection remain the
terminal delivery owner's checks.

### Null middle-seat dialogue (#169)

`null_middle_policy` (skat-analysis, default features) freezes QA1591's
corrected legal oracle; `guided_null_middle` (skat-coach) checks scope,
whole non-absent lessons and privacy. App `null_middle` tests replay every
admitted candidate/continuation, full hidden-substitution dialogue models,
ordinary seeded recording reconstruction and actual individual winners.
The ignored egui widget tests for these stages and the screenshot gallery were
removed with egui (#524); the app-emitted component model survives as
`crates/skat-app/tests/fixtures/guided/null-middle.json` only where an app test reads it, and is neither an ordinary route nor the independent oracle.

### Grand lead dialogue (#171)

`skat-analysis --test lead_master_policy` runs with default features and
literal accepted1633 expectations (3,324 next-trick, 106 terminal
continuations). `skat-coach --test guided_lead_master` covers whole lessons,
role/master answers, malformed guards and two non-absent hidden-view pairs.
App tests matching `lead_master` check all legal completions, whole dialogs
including God Mode, ordinary seed3 commands, consent, stale identities,
memory, actual replies/winners and original-decision estimates.

The ignored egui GUI suite (`lead_master`) and the screenshots example,
with their component JSON, were removed with egui (#524). Full push and configured non-GPU/include-ignored regression remain required;
local rendering does not establish both-OS archive/hash/visual acceptance.

## Null opening lead (#176)

The [bounded opening-lead dialogue](guided-dialogue.md#null-opening-lead-176)
uses the unchanged shared Null minimum-cost rule, FIRST exact tie. Only the
non-Ouvert Vorhand declarer's own first lead is admitted; Augen are legacy
sorting cost, not Null scoring. All legal leads remain available. Empty-table
candidate status never predicts either defender reply or completed winner.

Default-feature `cargo test -p skat-analysis --test null_lead_policy` checks
accepted1695's complete literal inputs/all eleven fields and all 286 first
tricks (94 immediate Null losses); `skat-coach --test guided_null_lead` and
app tests matching `null_lead` cover full non-absent lessons/dialogues, both
hidden substitutions including God Mode, legal alternatives, actual two replies,
individual winner, consent, stale/reentry/replay/reset and original estimates.
The egui widget suite that rendered ordinary widgets and labelled component
fixtures (`SKAT_NULL_LEAD_WIDGET_FIXTURES_OUT`) was removed with egui (#524); the
`skat-app` tests above and the fixtures in `crates/skat-app/tests/fixtures/guided/`
keep the checked sessions.
Source-derived `null-lead-inventory.json` joins the existing both-OS gallery.
Push gate and the configured workspace non-GPU/include-ignored suite remain
required, including nn-train and vulkan-search. Terminal owns review and final
actual-main/both-OS archive/hash/visual acceptance. No learner results follow.

## Farbspiel WinEarly verification (#178)

`cargo test --locked -p skat-analysis --test suit_win_early_policy` runs with
project default features. The cloud-owned literal module checks full legal
histories, PlayerViews, ten Knowledge fields, eleven CardRule fields,
ordered partitions/selection and all 356 third-card completions. The original
and sole supplement provenance is in the [walkthrough](guided-dialogue.md#farbspiel-winearly-178).
`skat-coach --test guided_suit_win_early` checks the 22 named complete API
inputs, full non-absent lessons, conditions and both positive hidden pairs.
App `suit_win_early` tests cover complete dialogue privacy including God Mode,
all legal choices, actual replies/winners, consent, stale/reentry/reset,
recording reconstruction and separately requested original-decision estimates.

The ignored `gui-egui --test guided_suit_win_early` drives ordinary widgets
and labelled fixture views in both languages/sizes. The screenshots example
emits `suit-win-early-inventory.json` and includes its exact names in the
existing all-scenarios inventory; both-OS CI collects these through the
existing full render job. Render only the new names for author inspection.
The minimum-size long explanation scrolls below the always reachable return.
These automated checks establish no learner or release acceptance.

## Farbspiel last-seat FeedPartner regression (#185)

`cargo test --locked -p skat-analysis --test suit_feed_partner_policy` uses the
repository lock and default features. Its accepted literal fixture checks full
legal histories/views, Knowledge, all eleven rule fields, partitions, last ties,
37 completions, four terminal paths and source-informed API mutations.
`guided_suit_feed_partner` in coach and `suit_feed_partner` in app cover strict
admission, whole non-absent lesson/dialogue equality over both hidden pairs,
God Mode privacy, original frozen estimates, consent, lifecycle and all legal
choices. Existing family regressions and Easy frozen hashes remain binding.

The ignored GUI target `guided_suit_feed_partner` exercises ordinary widgets
and labelled component views in both languages and sizes. The established
screenshots example emits the source-derived `suit-feed-partner-inventory.json`
and includes its PNGs in `all-scenarios-inventory.json`; both-OS CI runs the
example without a filter. Fixture JSON is checked against actual app sessions by
`suit_feed_partner_fixture_widget_models_match_actual_sessions`. Regenerate only
those technical models with `SKAT_SUIT_FEED_WIDGET_FIXTURES_OUT` set to their
absolute path and that test; this never changes the accepted handwritten oracle.
See the [scope and ordinary walkthrough](guided-dialogue.md#farbspiel-last-seat-feedpartner-185).

## Farbspiel LeadMaster regression (#182)

`cargo test --locked -p skat-analysis --test suit_lead_master_policy` holds five
handwritten legal deals plus an independent legal-witness oracle written from
the ISkO rank/Augen tables only (no `skat-analysis` code, no core trick
evaluator). It re-derives candidates, Easy's pick and the winner of every legal
next-trick completion (1,803 paths; the core is used only to enumerate legal
actions). Per-case counts and digests are frozen; they were calibrated from the
oracle, so they are source-informed regression guards, not CEO-independent
evidence. `guided_suit_lead_master` in coach covers admission and boundary
edits. App tests matching `suit_lead_master` drive every completion through
`Session` (waiting for both replies, individual winner), the genuine ordinary
seed 2969 route against Easy with all ten legal leads, both hidden-deal
substitutions with and without God Mode, return/stale/reset and the original
estimate contract (the same as Grand `LeadMaster`; Farbspiel `LeadMaster` has
no permitted-only estimate hold).

The ignored GUI target `guided_suit_lead_master` runs the same ordinary route
through real widgets in both languages and at 1440x1000 and 960x640. The
screenshots example emits `suit-lead-master-inventory.json` (eight stages per
language and size) and includes the PNGs in `all-scenarios-inventory.json`.
See the [scope and evidence](guided-dialogue.md#farbspiel-lead-with-a-follow-class-master-182).

## Learned engine selection (#77, increments A/B)

`skat-app` engine lifecycle tests cover Classic JSON/default compatibility,
invalid special-table combinations, frozen identity and format-2 round trips,
legacy format-1 Neural practice, model mismatch, cancelled legal fallback through
a two-game series and stale worker rejection. Existing Classic tests are retained.
Tiny fixed-model tests check temperature repeatability/legal support, Strong
greedy ties, finite-extreme masking and matching Classic fallback through a
complete seeded series. App validation rejects Neural Rookie; legacy profiles
stay readable. The calibrate parser tests inspect shared profiles without arenas.
The egui headless test switches engines and levels independently in de/en, preserves draft levels,
checks Cancel with a pending worker and checks Start cancellation/stale results.
Screenshot scenarios `neural-selection`, `neural-selection-en`, `neural-fallback`
and `neural-fallback-en` show the controls and live notice; the `-narrow` variants
also check the 960 × 640 minimum; both now include `-en-narrow`. Fallback scenarios
require a process started with an unavailable/corrupt model override. These are
technical lifecycle checks, not learned-strength or human-learning evidence.

## Explicit live Abstich observations (#13)

The [live question contract](live-abstich.md) fixes independent Possible/Certain
fixtures, positive-risk selection limits, immutable permitted-view provenance,
unanswered/skip/help semantics and the separate persisted overview. App unit
tests exercise actual Session commands and migration/reset/deduplication;
`crates/gui-egui/tests/live_abstich.rs` drives DE/EN widgets and persisted restart.
PR and native tiers explicitly retain these bounded widget tests despite their
slow-test annotation. The screenshot example includes the `live-abstich-*` entry, candidate, answer,
help, skip, unsupported, return and overview views, including narrow answers.
Compare exported live recordings before/after these interactions to check
nonmutation. No unchanged RC/gallery campaign or learner observations are implied.

## Debrief scheduling (#72)

FAST includes controlled sustained-foreground progress and FIFO-overtaking
regressions in `gui-egui`, both-lane off/reset/practice lifecycle checks, and
`skat-app --test coach` input/result equality for the independent review lane.
Existing coach cancellation/retry, new-game, stale-result, open-display,
God-Mode and hidden-deal tests retain their evidence requirements.

The old paired headless egui driver (`debrief_paced_gui_worker_probe`) was
removed with egui (#524). The paired timing now uses the `skat-app` examples
`coach_latency` (see [measurement limits](coach.md#bounded-fair-review-control-72)).
