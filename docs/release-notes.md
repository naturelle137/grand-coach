# Release notes: 1.1.0

Version 1.1.0 is milestone M9: Godot is the sole frontend ([roadmap](roadmap.md)).
It is published as [`v1.1.0`](https://github.com/naturelle137/grand-coach/releases/tag/v1.1.0);
the GitHub release identifies the source commit and carries the archives. The
notes of the previous release are at
[`v1.0.0`](https://github.com/naturelle137/grand-coach/blob/v1.0.0/docs/release-notes.md).

## Changes since 1.0.0

- **Godot is the default portable package.** The exported Godot app replaces
  the former frontend for all flows ([parity checklist](godot-parity.md),
  [packaging](packaging.md)).
- **egui is removed**, with its dependencies, tests and distribution paths.
  Packages of the former frontend are no longer built.
- **Shared user data.** History and recordings written by 1.0.0 open
  unchanged; older history formats migrate on the next save. Display and game
  settings are kept separately in the Godot user directory.
- **More practice at the table.** Further live questions (for example on
  Trumpf, Augen, following suit and Null), practice in fresh seeded deals and
  an observation step after unaided answers ([coach](coach.md),
  [practice catalogue](practice-catalogue.md)).

## Platforms

| Platform | Package | Verified by | Source |
|----------|---------|-------------|--------|
| x86_64 Linux | portable `.tar.gz` | Ubuntu 24.04 CI build and smoke, also in a network-less runtime container | [packaging](packaging.md#formats-and-environments) |
| x86_64 Windows 11 | portable `.zip` | Windows Server 2025 CI build and headless smoke with a program-scoped outbound firewall block | [packaging](packaging.md#formats-and-environments) |

Successful Windows CI is the Windows verification (D-36); native Windows 11
hardware, hardware acceleration and a clean OS install are not claimed. No
other platform is verified. Every release passes the
[release test plan](release-test-plan.md) on its exact source commit.

## Install, data and upgrade

Install, launch, upgrade and removal steps are in
[packaging](packaging.md#install-launch-upgrade-and-remove). In short: verify
the checksum, extract into a user-owned directory and run the executable.
History (`learning-history.json`) lives outside the installation, in
`$XDG_DATA_HOME/grand-coach` or `~/.local/share/grand-coach` on Linux and
`%APPDATA%\Grand-Coach` on Windows (`GRAND_COACH_DATA` overrides it).
Back up before upgrading. Uninstalling keeps history and recordings; delete
them separately to remove personal data.

## Release evidence

Published from commit `85d2be5cd27e0c80f19dd9a95b3c51c5e1858c81`:
[RC packages 47529825535](https://github.com/naturelle137/grand-coach/actions/runs/47529825535) built and smoked both archives;
[complete CI 47529823325](https://github.com/naturelle137/grand-coach/actions/runs/47529823325) passed `complete` on Ubuntu and
Windows, `native`, both screenshot jobs and `ci-ok`.

| Archive suffix | SHA-256 | Package smoke |
|----------------|---------|---------------|
| `x86_64-unknown-linux-gnu.tar.gz` | `65ec4a6f75d5c5693da0acfe35d245be8c6c6913779ec074ba3eaa5abb94cee4` | passed, also in the network-less container |
| `x86_64-pc-windows-msvc.zip` | `9d017ac9c79dec4cef162a2d9aeeb7e74c0752be8b8e7ed7195d5e184f872e2f` | passed with the program-scoped firewall block |

Visual coverage of the [release test plan](release-test-plan.md) sizes:

- CI renders only the 1152×648 launch scene
  ([Linux](screenshots/release-1.1.0/ci-linux-1152x648.png),
  [Windows](screenshots/release-1.1.0/ci-windows-1152x648.png)), none of the
  plan sizes.
- Local Linux captures of the same commit (pinned Godot 4.5.1 with the project
  sources and a debug extension, not the packaged binary; Xvfb, llvmpipe)
  covered 1600 × 1000, 1280 × 820 and 960 × 640 in German and English, 125 % and
  150 % scale at 960 × 640, the three card faces, held Augen, training and
  history. Inspected samples:
  [1600 × 1000](screenshots/release-1.1.0/de-1600x1000-top.png),
  [1280 × 820](screenshots/release-1.1.0/en-1280x820-top.png),
  [960 × 640](screenshots/release-1.1.0/de-960x640-hand.png),
  [150 %](screenshots/release-1.1.0/en-960x640-scale150.png),
  [held Augen](screenshots/release-1.1.0/en-augen-held.png),
  [French, four colours](screenshots/release-1.1.0/de-deck-french4.png),
  [French, two colours](screenshots/release-1.1.0/de-deck-french2.png),
  [training](screenshots/release-1.1.0/en-training.png).
- **The [D-72](decisions.md) table layout is not met.** Instead of coach left,
  table and hand in the centre and last trick, Augen and score sheet in side
  sections, the app is a single scrolling column with the coach below the
  table. The current-trick cards sit side by side, not in a trick triangle. At
  1600 × 1000 and 1280 × 820 settings fill the lower part of the first viewport
  and the own hand cards need scrolling. The
  [parity checklist](godot-parity.md#checklist) records the single column as
  functional, not pixel-exact, parity. The 1.0.0 release test plan expected the
  side layout and trick triangle; the 1.1.0 [plan](release-test-plan.md) asks
  for readable content reachable by scrolling instead.
- Windows was not rendered at the plan sizes, and no long-name case was set up
  for the captures.
- Cosmetic, not release-blocking: the seat column wrapped narrowly in the
  1152×648 bidding scene (strongest in English); at 960 × 640 with 150 % scale
  the centre needed horizontal scrolling; counts read "1 tricks" / "1 Stiche".
  All three are fixed after 1.1.0 ([#710](https://github.com/naturelle137/grand-coach/issues/710),
  [#712](https://github.com/naturelle137/grand-coach/issues/712)).

## Known limitations

- **Single-column table (1.1.0 packages).** In 1.1.0 the coach is below the
  table and at 1600 × 1000 and 1280 × 820 the own hand is not in the first
  viewport ([release evidence](#release-evidence)). `main` has since delivered
  the [D-72](decisions.md) region layout (#705,
  [parity checklist](godot-parity.md#table-layout-d-72)) and the current-trick
  triangle (#706); neither is released yet.
- **Screen readers are unverified.** The accessibility tree of the Godot app
  (localised names, roles, concealed Augen and Skat) was not checked, and
  native screen-reader behaviour on Linux and Windows is unknown. This is an
  accepted, recorded limitation ([parity checklist](godot-parity.md),
  [roadmap](roadmap.md), M9).
- **Learning is unobserved.** Human comprehension, learning efficacy and
  transfer are not established; learner research is optional and unperformed
  ([release test plan](release-test-plan.md), [validation54](validation54.md)).
- **Selected review moments are not error rates.** The learning history
  classifies selected review moments, but ordinary-game risk/error
  prevalence remains unsupported ([roadmap](roadmap.md)); live-Abstich counts
  cannot estimate it ([live Abstich](live-abstich.md)).
- **Neural engines are optional and experimental.** Classic is the default;
  a missing or incompatible model falls back to Classic. Strength ordering and
  Classic equivalence are not established
  ([learned models](learned-models.md#supported-phases-levels-and-limits),
  [AI](ai.md)).
- **No physical target-hardware measurement.** Performance figures are proxy
  or emulated-profile measurements, not physical target hardware
  ([learned models](learned-models.md#emulated-target-profile-423),
  [parity checklist](godot-parity.md)).
- **Platform evidence is CI-server evidence.** The package smoke runs the
  engine headless and plays through app actions; it is not interactive play and
  makes no GPU or Windows 11 claim. Linux packages are dynamically linked with
  a glibc 2.39 baseline ([packaging](packaging.md)).
- **Unsigned packages.** Checksums identify bytes but do not authenticate
  a release ([packaging](packaging.md)).
- **No coordination between instances.** Two simultaneous 1.1.0 instances
  share the history file and the last save wins. Builds after 1.1.0 lock the
  learning history: only the first instance saves it and a second one says so;
  recordings and settings remain uncoordinated
  ([packaging](packaging.md)).

## Zusammenfassung (DE)

Version 1.1.0 (Meilenstein M9): Godot ist die einzige Oberfläche und das
Standard-Portable-Paket; egui wurde entfernt. Verlauf und Aufzeichnungen aus
1.0.0 lassen sich weiter öffnen. Dazu kommen weitere Fragen während des Spiels
und Übungen in neuen Verteilungen. Geprüft werden Linux (Ubuntu 24.04 CI) und
Windows (Server 2025 CI); echte Windows-11-Hardware gilt nicht als
verifiziert. Installation, Datenort und Upgrade stehen in
[packaging](packaging.md). Bekannte Grenzen: In den 1.1.0-Paketen ist der Tisch
eine Scroll-Spalte (Coach unter dem Tisch, eigene Hand bei 1600 × 1000 und
1280 × 820 erst nach Scrollen). Die Bereichsaufteilung aus D-72 ist seitdem auf
`main` samt Stich-Dreieck umgesetzt, aber noch nicht veröffentlicht
([Paritätsliste](godot-parity.md#table-layout-d-72)).
Screenreader-Unterstützung ist
ungeprüft, kein Nachweis für Lernwirkung oder Transfer, ausgewählte
Review-Momente ergeben keine Fehlerhäufigkeit, neuronale Gegner optional und
experimentell mit Classic-Rückfall, keine Messung auf der Zielhardware, Pakete
unsigniert.
