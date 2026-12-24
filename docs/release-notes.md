# Release notes: 1.2.0

Grand-Coach 1.2.0 turns the coach into a teacher: it names what to do and why,
you can practise single themes, and the table looks like a Skat table. It is
published as [`v1.2.0`](https://github.com/naturelle137/grand-coach/releases/tag/v1.2.0);
the GitHub release identifies the source commit and carries the archives.
Older notes:
[1.1.0](https://github.com/naturelle137/grand-coach/blob/v1.1.0/docs/release-notes.md).

## Changes since 1.1.0

- **The coach names the choice and the reason.** Before a move, on request,
  it names the card, the bid limit, Hand or pickup, the two cards to discard,
  the game, or Kontra/Re, with the cards that decide it. In the debrief and in
  the review after a game it names the better choice and why. When no reason
  is certain it says so.
- **Card reading.** The coach says where a deciding hidden card probably sits
  and how you can know: a suit not followed, a bid, a pass or counting.
- **Training with ten themes.** Five card-play themes and five themes before
  the first card, each with real decisions and the coach's answer. "Meine
  Fehler" repeats your own weaker decisions, and the learning page shows per
  theme how your latest answers went.
- **New table in top view.** Felt and wooden rim, your hand on the table, the
  trick in the middle, contract and roles at a glance, legal cards marked.
- **Opponents** choose Hand, Null and Ouvert by the strength of their hand, so
  you meet these games now; they stay rare.
- **Series standings** are part of the advice. The score sheet shows your gap
  to first, the games left and your chance of finishing first.
- **Review a game from a real table.** Enter it card by card and get the same
  review.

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
`%APPDATA%\Grand-Coach` on Windows (`GRAND_COACH_DATA` overrides it). History
and recordings of 1.0.0 and 1.1.0 open unchanged; the next save writes the new
format, which older versions cannot read. Back up before upgrading.
Uninstalling keeps history and recordings; delete them separately to remove
personal data.

## Release evidence

Published from commit `fc5457ee9dae2a92666bc36d17f8424263075c90`:
[RC packages](https://github.com/naturelle137/grand-coach/actions/runs/51644625769) built and smoked both archives;
[complete CI](https://github.com/naturelle137/grand-coach/actions/runs/51644621217) passed `complete` on Ubuntu and
Windows, `native`, both screenshot jobs and `ci-ok`.

| Archive suffix | SHA-256 | Package smoke |
|----------------|---------|---------------|
| `x86_64-unknown-linux-gnu.tar.gz` | `6fb9ec4fdbc866ed6671eda949eb9636afc65bfa97948a67defbb53219087229` | passed, also in the network-less container |
| `x86_64-pc-windows-msvc.zip` | `ee0be9e34ea4946659d948611aa25fd42a02b6ac2a7e866cbf626a33cfe4c5b3` | passed with the program-scoped firewall block |

- **Flow check** on the installed Linux archive (Fedora, Xvfb, software
  rendering, German, a copy of existing user data): a 3-game series with advice
  requested at each own decision, debriefs, game review, one card and one
  pre-play theme, both "Meine Fehler" drills and the learning page, without an
  engine error. The installed binary also started headless on the host with the
  existing history, which stayed byte-identical.
- **Layout check** (after publication, project sources of the same commit, not
  the packaged binary): the layout flow of `godot/tests/interaction.gd` passed
  and captured German and English with all three card faces from 1600 × 1000 to
  960 × 640, up to 150 % scale. Samples:
  [960 × 640](screenshots/release-1.2.0/layout-de-960x640.png),
  [1280 × 820](screenshots/release-1.2.0/layout-en-1280x820.png).
  Windows was not rendered at these sizes and no long-name case was set up.
- Found and fixed before the tag: packaged builds lacked the card back.
  Open cosmetic defects: repeated practice buttons
  ([#836](https://github.com/naturelle137/grand-coach/issues/836)), a series
  advice line with two equal percentages
  ([#824](https://github.com/naturelle137/grand-coach/issues/824)) and "model"
  wording in the own-mistake drill
  ([#823](https://github.com/naturelle137/grand-coach/issues/823)).

## Known limitations

- **The coach can be wrong.** Its advice comes from sampled hidden cards, not
  from certainty, and it does not yet read play signals such as Schmieren or
  discards.
- **The debrief and the review still talk like an analysis tool.** They name
  "model" and "samples", show points with decimals and can list one decision
  twice ([#812](https://github.com/naturelle137/grand-coach/issues/812)).
- **The table does not show the result of a game.** Won or lost, Augen and
  value are in the score sheet
  ([#813](https://github.com/naturelle137/grand-coach/issues/813)).
- **Bid and declaration advice sit under "Questions for the coach".** Open
  that group to ask for them.
- **As a defender, card advice assumes too weak a declarer**
  ([#809](https://github.com/naturelle137/grand-coach/issues/809)).
- **Opponents are not expert players.** Classic bids by simple rules, so Null
  and Hand games are rare, and series standings do not change how opponents
  play. Neural levels stay optional and experimental; Classic is the default
  and the fallback ([learned models](learned-models.md#supported-phases-levels-and-limits)).
- **Learning is unobserved.** Whether the coach and the training improve your
  play at a real table has not been measured
  ([release test plan](release-test-plan.md)).
- **Screen readers are unverified** ([parity checklist](godot-parity.md)).
- **No measurement on target hardware.** Performance figures are proxy or
  emulated-profile measurements
  ([learned models](learned-models.md#emulated-target-profile-423)).
- **Platform evidence is CI-server evidence.** The package smoke runs without
  a real display and makes no GPU or Windows 11 claim. Linux packages need
  glibc 2.39 or newer ([packaging](packaging.md)).
- **Unsigned packages.** Checksums identify bytes but do not authenticate a
  release.

## Zusammenfassung (DE)

Grand-Coach 1.2.0:

- Der Coach nennt Karte, Reizgrenze, Hand oder Aufnehmen, Drücken, Spiel und
  Kontra/Re samt Grund und den entscheidenden Karten: vor dem Zug auf Wunsch,
  im Rückblick nach dem Spiel.
- Karten lesen: wo die entscheidende Karte wohl sitzt und woran man das
  erkennt.
- Training mit zehn Themen aus echten Entscheidungen, dazu „Meine Fehler“ und
  eine Lernseite mit den letzten Antworten je Thema.
- Neuer Tisch in der Draufsicht.
- Die Gegner sagen Hand, Null und Ouvert nach ihrem Blatt an, also häufiger
  als früher, aber weiterhin selten.
- Der Stand der Serie fließt in den Rat ein; die Spielliste zeigt den Abstand
  zum Ersten.
- Ein Spiel vom echten Tisch eingeben und auswerten lassen.

Bekannte Grenzen: Nachbesprechung und Rückblick sprechen noch von „Modell“ und
„Stichproben“ mit Dezimalzahlen; das Spielende auf dem Tisch zeigt das Ergebnis
nicht (es steht in der Spielliste); Reiz- und Ansageempfehlung liegen unter
„Fragen an den Coach“; im Gegenspiel rechnet der Coach mit einem zu schwachen
Alleinspieler. Der Rat beruht auf Stichproben verdeckter Karten und kann
falsch sein; die Gegner spielen nicht wie Könner; ein Lernerfolg ist nicht
gemessen; Screenreader sind ungeprüft; Windows ist nur auf dem Server geprüft;
die Pakete sind unsigniert.
