# Release notes: 1.0.0

Published release: [`v1.0.0`](https://github.com/naturelle137/grand-coach/releases/tag/v1.0.0), built from commit `b9493495cf446c4b7e6d75b90f4290e8cc0f090d`.

The workspace version is 1.0.0. Historical candidate evidence below applies
only to the commits named. See [packaging](packaging.md) for prerequisites.

## Scope

Grand-Coach is an interactive Skat coach: full games and series against
Classic opponents, live coach and counting aid, recorded-game replay and
post-game review, and a local learning history with focused counting training
([roadmap](roadmap.md)). Optional Neural and Hybrid opponents play cards with
the shipped model ([learned models](learned-models.md#supported-phases-levels-and-limits)).

## Platforms

| Platform | Package | Evidence | Source |
|----------|---------|----------|--------|
| x86_64 Linux | portable `.tar.gz` | Ubuntu 24.04 CI build and smoke, also in a network-less runtime container | [packaging](packaging.md#formats-and-environments) |
| x86_64 Windows 11 | portable `.zip` | Windows Server 2025 CI build and smoke with a declared Mesa software OpenGL driver | [packaging](packaging.md#formats-and-environments) |

Packaged-smoke evidence for the history-format-7 candidate (commit `4875d969714a`):
[RC run 45737075480](https://github.com/naturelle137/grand-coach/actions/runs/45737075480),
Linux archive SHA-256 `8fac240e…6cdec`, Windows archive SHA-256 `b454df7b…e045`;
both smokes passed (complete series, open table, replay/review, practice,
coach/counting/quiz, training, all card faces, German and English).

Successful Windows CI is the Windows verification (D-36); native Windows 11
hardware, hardware acceleration and a clean OS install are not claimed. No
other platform is verified.

## Install, data and upgrade

Install, launch, upgrade and removal steps are in
[packaging](packaging.md#install-launch-upgrade-and-remove). In short: verify
the checksum, extract into a user-owned directory and run the executable.
History (`learning-history.json`) lives outside the installation, in
`$XDG_DATA_HOME/grand-coach` or `~/.local/share/grand-coach` on Linux and
`%APPDATA%\Grand-Coach` on Windows (`GRAND_COACH_DATA` overrides it).
Back up before upgrading; older history formats migrate on the next save.
Uninstalling keeps history and recordings; delete them separately to remove
personal data.

## Candidate evidence

Private candidate `1.0.0-rc.1`, commit `dc6b4cff0f129f11c7b6dfa67298437d771151f4`:
[RC packages run 45753362490](https://github.com/naturelle137/grand-coach/actions/runs/45753362490)
passed on Ubuntu 24.04 and Windows Server 2025. The downloaded archive hashes
were independently checked against the manifests and `smoke.json`:

| Archive | SHA-256 |
|---------|---------|
| Linux `grand-coach-1.0.0-rc.1-rc-dc6b4cff0f12-x86_64-unknown-linux-gnu.tar.gz` | `7295906d9de201f046ac424bb4d3dc257337b327003aaae3159bbf106d590a46` |
| Windows `grand-coach-1.0.0-rc.1-rc-dc6b4cff0f12-x86_64-pc-windows-msvc.zip` | `0fc3ee37d21f778a9b0e8eb6f59fe7605585c852fb1d9b88cdb33e9aa938f2f2` |

Both package smokes passed the scenarios described in
[packaging](packaging.md#automated-evidence-and-remaining-release-checks).
Linux also passed in the network-less runtime container; Windows used the
documented software driver and verified program-scoped outbound firewall
block. The build-time manifests say `native-smoke` and `network-isolation`
were not run; the separate `smoke.json` files record the subsequent results.
The checks use app commands and controllers rather than widget clicks; the
upgrade uses the same build and the migration uses a format-1 fixture.
These unsigned artifacts do not establish release readiness or publication.

[CI run 45753362744](https://github.com/naturelle137/grand-coach/actions/runs/45753362744)
on the same candidate passed `complete` on Ubuntu and Windows, native,
portable, MSRV, lint, both screenshot jobs and `ci-ok`; regression and deep
were skipped. Both screenshot inventories passed their SHA-256 checks. A
sample on each platform was inspected at the three supported sizes, including
large text, card faces, held Augen, training and debriefing. The full-suite
logs include successful widget tests for a series, variants, Live Abstich,
training and the hold-only Augen display. Package smoke limitations above
still apply. The local `scripts/check.sh push --base origin/main` and
`python3 -B scripts/package_test.py` passed; local actionlint was unavailable
and CI ran it.

Dispatched on `main` at commit `676bb65a95839fa1dbd593f34ff01ff4077891ab`
(workflow runs of 2026-11-26; later commits are not covered):

| Evidence | Result |
|----------|--------|
| [CI run 45742979009](https://github.com/naturelle137/grand-coach/actions/runs/45742979009) | `complete` suites on Ubuntu and Windows, `native`, both `screenshots` jobs, `msrv`, `portable`, `lint` and `ci-ok` succeeded; `regression` and `deep` were skipped |
| [RC packages run 45742982522](https://github.com/naturelle137/grand-coach/actions/runs/45742982522) | Ubuntu 24.04 and Windows 2025 jobs succeeded |
| Linux archive `grand-coach-0.1.0-rc-676bb65a9583-x86_64-unknown-linux-gnu.tar.gz` | SHA-256 `59a5ce7cbb24328ee31057569fe888abdc69c397c503a58fa7d8c9521ca1a69a`; `smoke.json` result `passed`, also in the clean-runtime container; network isolation not verified |
| Windows archive `grand-coach-0.1.0-rc-676bb65a9583-x86_64-pc-windows-msvc.zip` | SHA-256 `f297b396644620bd63b160ce8871a4a9a934510a209206569df8f3dc17b7c323`; `smoke.json` result `passed` with program-scoped outbound Firewall block verified by a curl canary |

The manifests were written before the smoke and still list `native-smoke` and
`network-isolation` as `not run`; the smoke results above come from the
`smoke.json` files of the same runs. The CI `complete` jobs did not run the
`regression` or `deep` tiers.

Not evidenced by these runs, and therefore unclaimed: interactive play and
widget-click flows of the packages, a clean OS or Windows 11 install,
target-hardware latency and RSS, learner comprehension, learning efficacy and
transfer, and the acceptance review of [modern egui #134](https://github.com/naturelle137/grand-coach/issues/134),
which was not assessed here. The release test plan rows on presentation,
live coach, Live Abstich, lessons/review, opponents and full game flows
remain open beyond what the smoke and the `complete`/screenshot jobs cover.

## Known limitations

- **Learning is unobserved.** Human comprehension, learning efficacy and
  transfer are not established; learner research is optional and unperformed
  ([release test plan](release-test-plan.md), [validation54](validation54.md)).
- **Selected review moments are not error rates.** The learning history
  classifies selected review moments, but ordinary-game risk/error
  prevalence remains unsupported ([roadmap](roadmap.md)); live-Abstich counts cannot estimate it
  ([live Abstich](live-abstich.md)).
- **Neural engines are optional and experimental.** Classic is the default;
  a missing or incompatible model falls back to Classic. The model covers
  card play only; strength ordering and Classic equivalence are not
  established ([learned models](learned-models.md#supported-phases-levels-and-limits),
  [AI](ai.md)).
- **No physical target-hardware measurement.** Latency, RSS and package size
  exist only for an emulated target profile on i9-10900K (cores 0-5, no clock
  cap; Neural and Hybrid decision latency measured separately, GUI figures with software rendering because iGPU rendering was not
  achieved); not physical target hardware
  ([learned models](learned-models.md#emulated-target-profile-423)).
- **Platform evidence is CI-server evidence.** Smoke checks drive app
  commands and controllers rather than clicking widgets, use short series
  where noted, and are not interactive play; Linux packages are dynamically
  linked with a glibc 2.39 baseline ([packaging](packaging.md)).
- **Unsigned packages.** Checksums identify bytes but do not authenticate
  a release ([packaging](packaging.md)).
- **No coordination between instances.** Two simultaneous instances share
  the history file and the last save wins ([packaging](packaging.md)).

## Zusammenfassung (DE)

Diese Hinweise beschreiben Version 1.0.0. Frühere Testergebnisse gelten nur
für den jeweils genannten Commit. Getestet sind Linux
(Ubuntu 24.04 CI) und Windows (Server 2025 CI mit Software-OpenGL); andere
Plattformen und echte Windows-11-Hardware gelten nicht als verifiziert.
Installation, Datenort und Upgrade stehen in [packaging](packaging.md).
Bekannte Grenzen: kein Nachweis für Lernwirkung oder Transfer, ausgewählte
Review-Momente ergeben keine Fehlerhäufigkeit, neuronale Gegner optional und
experimentell mit Classic-Rückfall, keine Messung auf der Zielhardware.
