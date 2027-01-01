# Release notes: 2.0.0

Grand-Coach 2.0.0 runs on Android phones and tablets as well as on Linux and
Windows: the same game, coach, training and opponents, laid out for a touch
screen. It also brings everything since 1.3.0, above all a coach who can say
"Passe", names a card in every Null and explains a plan for the whole game. It
is published as
[`v2.0.0`](https://github.com/naturelle137/grand-coach/releases/tag/v2.0.0);
the GitHub release identifies the source commit and carries the packages.
Older notes:
[1.3.0](https://github.com/naturelle137/grand-coach/blob/v1.3.0/docs/release-notes.md).

## Changes since 1.3.0

- **Android.** One APK for phones and tablets from Android 7.0, laid out first
  for the Galaxy S25 and the Galaxy Tab A (2016). All opponents of the PC are
  there, Classic and neural, and nothing needs the network. The app asks for
  no permissions.
- **Upright or sideways.** Held sideways, coach, game and game stats are columns
  as on the PC; held upright they are rows from top to bottom. A tall, narrow
  window on the PC does the same.
- **"Passe" is an answer.** The bid limit is the highest bid at which playing is
  worth more than passing; advice, drill and review agree on it.
- **A plan for the whole game.** "Spielplan" names Trumpf still out, sure
  tricks, losers and the first step, as declarer, defender or in Null.
- **A card in every Null.** The declarer now gets a card and the reason too.
- **The natural card among equals.** Where several cards are equally good, the
  coach names one and the principle behind it; advice, hint after the move and
  drills name the same card.
- **Overbid hands.** After the Skat the coach says first when the game cannot
  reach your bid, and the review names the bidding step.
- **"Mein Skat".** One page shows your progress from real games and offers the
  drill for the mistake that costs you most.
- **All drills at the table.** Bidding, Hand, discard, game choice and Kontra are
  answered with the controls of the game.
- **Reviews.** In a series they judge Hand and declaration by the standings, also
  for a club game entered with its score sheet. A review repeats no sentence and
  no longer says "no mistake" beside a better Kontra.
- **Fewer technical lines.** Assumptions behind an estimate show only with the
  developer option.
- **Opponents bid by the worth of their hand.** Easy, Medium and Strong take
  bidding, Hand, discard and announcement from the same evaluation, so they play
  Hand and Null games more often and hardly ever overbid
  ([measurements](ai.md)).
- **Repaired.** The table stays in the window after a Hand announcement, and
  closing the app while it computes exits cleanly.

## Platforms

| Platform | Package | Verified by | Source |
|----------|---------|-------------|--------|
| x86_64 Linux | portable `.tar.gz` | Ubuntu 24.04 CI build and smoke, also in a network-less runtime container | [packaging](packaging.md#formats-and-environments) |
| x86_64 Windows 11 | portable `.zip` | Windows Server 2025 CI build and headless smoke with a program-scoped outbound firewall block | [packaging](packaging.md#formats-and-environments) |
| Android 7.0 or newer, 64-bit and 32-bit ARM | signed `.apk` | emulator only, **not yet on a real device** | [packaging](packaging.md#android) |

Successful Windows CI is the Windows verification (D-36); native Windows 11
hardware, hardware acceleration and a clean OS install are not claimed. No
other platform is verified. Every release passes the
[release test plan](release-test-plan.md) on its exact source commit.

## Install, data and upgrade

**Linux and Windows:** steps are in
[packaging](packaging.md#install-launch-upgrade-and-remove). In short: verify
the checksum, extract into a user-owned directory and run the executable.
History (`learning-history.json`) lives outside the installation, in
`$XDG_DATA_HOME/grand-coach` or `~/.local/share/grand-coach` on Linux and
`%APPDATA%\Grand-Coach` on Windows (`GRAND_COACH_DATA` overrides it). The
history keeps its format; "Mein Skat" adds a second file beside it. Finish a
running series before upgrading: only the version that stored it can resume it.
Back up before upgrading. Uninstalling keeps history and recordings; delete
them separately to remove personal data.

**Android:** open the APK on the device and allow the installation
([steps](packaging.md#android)). A newer APK installs over the old one and keeps
your data. **Uninstalling deletes your learning data and recordings**; there is
no backup and no transfer between PC and Android.

## Release evidence

To be recorded from the exact release commit before publication: CI and package
runs, archive and APK checksums, and the emulator and flow checks of the
[release test plan](release-test-plan.md). Nothing is claimed here until then.

## Known limitations

- **Android is new.** It has run only in emulators, which use an x86_64 build of
  the same sources. The ARM code in the published APK, touch on real glass,
  speed, memory, battery and heat are untested.
- **Old tablets need patience.** On 32-bit Android, such as the Galaxy Tab A
  (2016), opponents of level Strong bid and announce with fewer samples than on
  the PC (as many as Medium) and can still think for several seconds; coach
  answers, which keep their full depth, can take longer still.
- **Recordings on Android stay inside the app.** Other apps cannot reach them and
  they cannot be shared or copied out.
- **Android installs by hand.** There is no store entry and no automatic update.
- **Every new series deals the same cards** unless you set another seed with the
  developer option "Show seed", and a finished series has no button for the
  next one ([#917](https://github.com/naturelle137/grand-coach/issues/917)).
- **The defender's lead rule is taught the wrong way round** ("kurzer Weg, lange
  Farbe"; [#918](https://github.com/naturelle137/grand-coach/issues/918)).
- **The coach can be wrong.** Its advice comes from sampled hidden cards, not
  from certainty.
- **Opponents are not expert players.** Series standings do not change
  how they play. Neural levels stay optional and experimental; Classic is the default
  and the fallback ([learned models](learned-models.md#supported-phases-levels-and-limits)).
- **Learning is unobserved.** Whether the coach and the training improve your
  play at a real table has not been measured
  ([release test plan](release-test-plan.md)).
- **Screen readers are unverified** ([parity checklist](godot-parity.md)).
- **No measurement on target hardware.** Performance figures are proxy or
  emulated-profile measurements
  ([learned models](learned-models.md#emulated-target-profile-423)).
- **PC platform evidence is CI-server evidence.** The package smoke runs without
  a real display and makes no GPU or Windows 11 claim. Linux packages need
  glibc 2.39 or newer ([packaging](packaging.md)).
- **Unsigned PC packages.** Checksums identify bytes but do not authenticate a
  release. The APK is signed with the project's own key.

## Zusammenfassung (DE)

Grand-Coach 2.0.0:

- Neu für Android: eine APK für Handy und Tablet ab Android 7.0, mit allen
  Gegnern vom PC, ohne Netz und ohne Berechtigungen.
- Im Querformat stehen Coach, Spiel und Spielstand nebeneinander, im Hochformat
  untereinander.
- „Passe“ ist eine Antwort; Rat, Übung und Rückblick sind sich einig.
- „Spielplan“: der Plan für das ganze Spiel vor der ersten Karte.
- Auch als Null-Alleinspieler nennt der Coach eine Karte mit Grund.
- Unter gleich guten Karten nennt er die natürliche und den Grundsatz dazu.
- Nach dem Überreizen sagt er zuerst, dass das Spiel den Reizwert nicht erreicht.
- Die Gegner reizen nach dem Wert ihres Blatts und spielen öfter Hand und Null.
- „Mein Skat“: Fortschritt aus echten Spielen, mit Übung zum teuersten Fehler.
- Alle Übungen spielst du am Tisch.
- Rückblicke beachten den Serienstand, auch bei Spielen vom echten Tisch.

Bekannte Grenzen: Android lief bisher nur im Emulator, auf echten Geräten ist es
ungeprüft; auf alten Tablets denken starke Gegner und der Coach länger nach.
Aufnahmen bleiben unter Android in der App. Wer sie deinstalliert, löscht
Lerndaten und Aufnahmen. Jede neue Serie gibt
dieselben Karten, solange du keinen anderen Seed einstellst. Die Regel „kurzer
Weg, lange Farbe“ lehrt der Coach noch verkehrt herum. Die Gegner spielen nicht
wie Könner. Der Rat beruht auf Stichproben verdeckter Karten und kann falsch
sein; ein Lernerfolg ist nicht gemessen; Screenreader sind ungeprüft; Windows
ist nur auf dem Server geprüft; die PC-Pakete sind unsigniert.
