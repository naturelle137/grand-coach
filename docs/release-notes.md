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
