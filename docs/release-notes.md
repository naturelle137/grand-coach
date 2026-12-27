# Release notes: 1.3.0

Grand-Coach 1.3.0 is about the table and what the coach says at it: the game
ends and the tricks run as at a real table, the review after a game reads like a
teacher, and you can close the app in the middle of a series. It is published as
[`v1.3.0`](https://github.com/naturelle137/grand-coach/releases/tag/v1.3.0);
the GitHub release identifies the source commit and carries the archives.
Older notes:
[1.2.0](https://github.com/naturelle137/grand-coach/blob/v1.2.0/docs/release-notes.md).

## Changes since 1.2.0

- **The review talks like a teacher.** After a game and after a move it names
  the better choice and one reason from your cards, without model wording or
  decimals. Each decision is listed once, with a button to practise its theme.
- **The result is on the felt.** Won or lost, Augen of both sides, the value
  calculation, the series points and the Skat.
- **A trick runs as at a real table.** Cards move from the seat, the finished
  trick stays and goes to its winner, and you can look at the last trick again.
  How long it stays and whether cards move are settings.
- **Coach answers at a glance.** They use the free height of the panel; where
  one is still too long, a page ends only between sentences.
- **Discard advice is stable.** The same hand gets the same two cards far more
  often, equally good choices are named, and a trump or an Ass goes into the
  Skat only when a second, stricter check agrees.
- **Null.** As a defender you get a card and the reason, the coach reads cards
  in Null, and "Null spielen" is a training theme for declarer and defender.
- **Card drills are played on the felt.** You play the card at a table, see the
  trick to its end and can try another card.
- **Club games.** You can correct any card or bid you entered, and entered games
  and opened recordings get the same review as your own games.
- **A series survives closing the app.** At the next start choose "Serie
  fortsetzen" or "Neue Serie".
- **Card reading from play.** The coach also reads what was smeared, thrown off
  or held back and what the Drücken suggests, and the review names a reading
  mistake.
- **One coach panel.** All coach output is in one place, and a recommended card
  stays raised and framed in your hand.
- **As a defender,** card advice now assumes a declarer who holds what the bid
  and the game announced suggest, not a nearly random hand.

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
and recordings keep the format of 1.2.0 and open unchanged. A running series is
stored from 1.3.0 on and can only be resumed by the version that stored it.
Back up before upgrading. Uninstalling keeps history and recordings; delete
them separately to remove personal data.

## Release evidence

Published from commit `3dabb9509cbe89fce00afb8247609a4a06713539`:
[RC packages](https://github.com/naturelle137/grand-coach/actions/runs/52046456174) built and smoked both archives;
[complete CI](https://github.com/naturelle137/grand-coach/actions/runs/52046452864) passed `complete` on Ubuntu and
Windows, `native`, both screenshot jobs and `ci-ok`. Its `portable` job passed
on the second attempt: the rendered coach panel check fails intermittently
([#890](https://github.com/naturelle137/grand-coach/issues/890)).

| Archive suffix | SHA-256 | Package smoke |
|----------------|---------|---------------|
| `x86_64-unknown-linux-gnu.tar.gz` | `cd4a08413dc1b557deaa1ebb73dd3fd48dd17510558e8e92a70374ef00ef2dea` | passed, also in the network-less container |
| `x86_64-pc-windows-msvc.zip` | `40dbc6eabb01fd53b30c95890767ba11becf90f782616f82eda26e0bdfba1664` | passed with the program-scoped firewall block |

- **Flow check** on the installed Linux archive (Fedora, Xvfb, software
  rendering, German, a copy of the existing user data): a 3-game series with
  advice requested in every phase, closed in the second game and resumed after
  a restart; result on the felt, last trick and review; a club game entered,
  one slip corrected and its review read; card, Null and pre-play drills, both
  "Meine Fehler" drills and the learning page. The installed binary also
  started headless on the host with the existing history, which stayed
  byte-identical. Samples: [result](screenshots/release-1.3.0/result-de.png),
  [resume](screenshots/release-1.3.0/series-offer-de.png),
  [Null drill](screenshots/release-1.3.0/null-drill-de.png),
  [club game review](screenshots/release-1.3.0/club-game-review-de.png),
  [learning page](screenshots/release-1.3.0/learning-de.png).
- **Layout check:** the layout flow of `godot/tests/interaction.gd` passed
  rendered on the sources of the tagged commit (German and English, all three
  card faces, every layout size). The packaged binary was captured in German at
  the same sizes ([960 × 640](screenshots/release-1.3.0/layout-de-960x640.png)).
  Windows was not rendered at these sizes and no long-name case was set up.
- **Full Godot interaction run:** passed in CI; a local run under very high
  load failed in one dialogue flow and is not counted.
- Found and fixed before the tag: in the packaged app a card drill moved out of
  the window after an answer. The launch smoke now checks it.

## Known limitations

- **The coach can be wrong.** Its advice comes from sampled hidden cards, not
  from certainty.
- **Bidding advice rarely or never says "Passe"** and can name a limit for a
  weak hand ([#859](https://github.com/naturelle137/grand-coach/issues/859)).
- **After overbidding, the discard advice can name a game that cannot reach
  your bid.** The declaration advice under "Fragen an den Coach" does check
  the bid; ask it before you announce
  ([#889](https://github.com/naturelle137/grand-coach/issues/889)).
- **"Wie ist die Lage?" still lists its assumptions** about the hidden cards
  ([#888](https://github.com/naturelle137/grand-coach/issues/888)).
- **As Null declarer you usually get no card**
  ([#865](https://github.com/naturelle137/grand-coach/issues/865)).
- **Among equally good cards the coach's pick can be unnatural** and often comes
  with little reason
  ([#862](https://github.com/naturelle137/grand-coach/issues/862)).
- **In a fixed series the review of Hand and declaration ignores the standing**
  the advice used
  ([#886](https://github.com/naturelle137/grand-coach/issues/886)).
- **A review can say "Kein klarer Fehler"** and name a clearly better Kontra
  right after it ([#892](https://github.com/naturelle137/grand-coach/issues/892)).
- **A review with three long items pages** even in a large window
  ([#884](https://github.com/naturelle137/grand-coach/issues/884)).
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

Grand-Coach 1.3.0:

- Nach dem Spiel und nach dem Zug nennt der Coach die bessere Wahl und einen
  Grund, ohne Modellsprache und Kommazahlen.
- Das Spielende steht auf dem Filz: gewonnen oder verloren, Augen, Rechnung,
  Punkte und Skat.
- Der Stich läuft wie am echten Tisch; den letzten Stich kannst du ansehen.
- Antworten des Coachs auf einen Blick.
- Der Rat zum Drücken ist stabil und geprüft.
- Null: Karte und Grund im Gegenspiel, Karten lesen, Thema „Null spielen“.
- Kartenübungen spielst du auf dem Filz.
- Spiele vom echten Tisch: jede Karte und jedes Gebot korrigierbar, Rückblick
  wie nach dem eigenen Spiel.
- Karten lesen auch aus Schmieren, Abwerfen und Drücken.
- Ein Coach-Feld; die empfohlene Karte ist in der Hand markiert.
- „Serie fortsetzen“ nach dem Schließen der App.

Bekannte Grenzen: Die Reizempfehlung sagt kaum „Passe“; nach Überreizen kann der
Drücken-Rat ein zu niedriges Spiel nennen (die Ansageempfehlung prüft den
Reizwert); „Wie ist die Lage?“ zählt noch Annahmen auf; als Null-Alleinspieler
nennt der Coach meist keine Karte; unter gleich guten Karten wählt er nicht
immer die natürliche; lange Rückblicke werden geblättert; die Gegner spielen
nicht wie Könner. Der Rat beruht auf Stichproben verdeckter Karten und kann
falsch sein; ein Lernerfolg ist nicht gemessen; Screenreader sind ungeprüft;
Windows ist nur auf dem Server geprüft; die Pakete sind unsigniert.
