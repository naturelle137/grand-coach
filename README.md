# Grand Coach

[Deutsch](#deutsch) · [English](#english)

## Deutsch

### Über das Projekt

Grand-Coach soll dir helfen, am Skattisch selbst wie ein Könner zu denken.
Im Spiel gegen zwei Computergegner begleitet dich ein interaktiver Live-Coach.
Er lenkt deinen Blick auf das, was für deinen nächsten Zug zählt. Wer konnte
Kreuz nicht bedienen? Welche Trümpfe sind noch draußen? Im Rückblick kannst
du nachvollziehen, wann dein Kreuz-Ass in Gefahr war und woran du das schon
vor dem Ausspiel erkennen konntest.

Im Training übst du ein Thema an wechselnden Blättern, etwa Trumpfführung
oder Zusammenspiel im Gegenspiel, bis du die entscheidende Situation auch am
echten Tisch selbst erkennst.
[Produktvision und Lernkonzept](docs/vision.md)

### Spielumfang

Spiele eine feste Serie oder frei, mit optionalem Kontra/Re und Wertung nach
Seeger-Fabian. Wähle die Gegnerstärke je Sitz oder einen Sondertisch:
Goldfisch, Mephisto, God Mode, Experimentell oder KI-Netz (Test). Im God Mode
siehst du auch die verdeckten Karten. Mit der offenen Anzeige siehst du an
jedem normalen Tisch alle Hände und den Skat, während Gegner und Coach nur
ihre üblichen Informationen nutzen. Der Coach nennt auf Wunsch Karte,
Reizgrenze, Drücken oder Spiel samt Grund und blickt nach dem Spiel auf deine
teuersten Entscheidungen zurück. Das Training hat elf Themen und „Meine
Fehler“; alle Übungen spielst du am Tisch. Auch Spiele vom echten Tisch
kannst du eingeben, korrigieren und auswerten lassen. Eine laufende Serie
setzt du nach dem Schließen der App fort. Oberfläche und Kartenbilder sind
umschaltbar.

Der KI-Netz-Tisch verwendet das mitgelieferte überwacht trainierte v1-Modell.
[Projektstand](docs/roadmap.md) · [Modelle und Training](docs/learned-models.md)

### Systemvoraussetzungen

Linux (Wayland oder X11) mit Vulkan bzw. OpenGL (Godot 4.5); Windows 11 ist das zweite
Zielsystem, mit Build und Headless-Tests in CI. Der interaktive Test auf Windows 11 steht aus.

Android ab Version 7.0 auf Handy und Tablet, zuerst angepasst für Galaxy S25 und
Galaxy Tab A (2016). Bisher nur im Emulator getestet, noch nicht auf echten Geräten.

### Installation

Unsignierte portable Archive für Linux und Windows stehen unter
[Releases](https://github.com/naturelle137/grand-coach/releases); Installation:
[docs/packaging.md](docs/packaging.md#install-launch-upgrade-and-remove).
Stand und bekannte Grenzen: [Release Notes](docs/release-notes.md).

**Android:**

1. Lade auf dem Gerät unter
   [Releases](https://github.com/naturelle137/grand-coach/releases) die Datei
   `grand-coach-2.0.0-android.apk` und öffne sie.
2. Fragt Android nach, erlaube dem Browser oder Dateimanager, Apps zu
   installieren.
3. Samsung blockiert die Installation? Schalte unter Einstellungen → Sicherheit
   und Datenschutz den „Automatischen Blocker“ aus, installiere und schalte ihn
   wieder ein.

Ein Update installierst du genauso über die alte Version; deine Daten bleiben.
Wenn du die App deinstallierst, werden deine Lerndaten und Aufnahmen gelöscht.

### Aus dem Quellcode bauen

Benötigt Rust (stable, ab 1.95). Im Wurzelverzeichnis:

```sh
cargo build --release
cargo test
```

Weitere Prüfungen stehen in [CONTRIBUTING.md](CONTRIBUTING.md).

### Benutzung

```sh
cargo build --release -p gui-godot   # Erweiterung für Godot
godot --path godot                   # Godot 4.5.1 (siehe docs/godot-parity.md)
```

Oder baue das portable Paket (`python3 scripts/package.py build --out dist`,
[docs/packaging.md](docs/packaging.md)).

Du spielst unten, die Gegner sitzen links und rechts. Beim Start öffnet sich
„Neue Serie“ mit den Einstellungen der ersten Serie; die Gegner warten, bis
du startest oder abbrichst. Über „Spiel → Neue Serie …“ wählst du feste Spielzahl (z. B. 36) oder freies Spiel, Kontra/Re
und den Gegnermodus; unter
„Einstellungen“ Sprache und Kartenbild. Die Entwickleroption „Seed anzeigen“
zeigt den Startwert der Serie und macht ihn in „Neue Serie …“ einstellbar
(ganze Zahl von 0 bis 18446744073709551615; gleicher Seed, gleiche Karten).
Rechts stehen der letzte Stich und die Spielliste (Seeger-Fabian). Im Hochformat
liegen Coach, Spiel und Spielstand untereinander.

### Mitwirken

Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den
[Verhaltenskodex](CODE_OF_CONDUCT.md).

### Lizenz

- **Code**: [EUPL-1.2](LICENSE). Quelldateien tragen die Kopfzeile
  `SPDX-License-Identifier: EUPL-1.2`.
- **Grafiken, Dokumentation und sonstige Inhalte** (`assets/`, `docs/`,
  Texte): [CC BY-SA 4.0](LICENSE-ASSETS).
- **Fremde Dateien und Bibliotheken** nur mit kompatibler Lizenz; Herkunft und
  Lizenz stehen in [docs/third-party.md](docs/third-party.md), Lizenztexte und
  Copyright-Hinweise der Bibliotheken in
  [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).

## English

### About

Grand-Coach aims to help you think like an expert at the Skat table. An
interactive live coach guides your attention as you play against two computer
opponents. Who failed to follow Kreuz? Which trumps are still out? In the
review you can see when your Kreuz-Ass was at risk and what you could have
known before leading it.

In training you practise one theme, such as managing trumps or working with
your partner in defence, on different deals so you can recognise the moment
for yourself at a real table.
[Product vision and teaching approach](docs/vision.md)

### Playable features

Play a fixed series or free play with optional Kontra/Re and Seeger-Fabian
scoring. Set the strength per opponent or select Goldfish, Mephisto, God
Mode, Experimental or Neural net (test). God Mode reveals the concealed
cards. The open display shows every hand and the Skat at an ordinary table,
while opponents and coach keep their usual information. On request the coach
names the card, bid limit, discard or game with the reason, and after a game it
reviews your costliest decisions. Training has eleven themes and your own
mistakes; every drill is played at the table. You can also enter a game from a
real table, correct it and have it reviewed, and resume a running series after
closing the app. Language and card faces are switchable.

The neural table uses the bundled supervised v1 model.
[Project status](docs/roadmap.md) ·
[Models and training](docs/learned-models.md)

### Requirements

Linux (Wayland or X11) with Vulkan or OpenGL (Godot 4.5); Windows 11 is the
second target platform. CI covers Windows builds and headless tests. Interactive Windows 11 testing is pending.

Android 7.0 or newer on phones and tablets, laid out first for the Galaxy S25 and
the Galaxy Tab A (2016). Tested only in emulators so far, not on real devices.

### Installation

Unsigned portable archives for Linux and Windows are on the
[releases page](https://github.com/naturelle137/grand-coach/releases); see
[installation](docs/packaging.md#install-launch-upgrade-and-remove). Status and
known limitations: [release notes](docs/release-notes.md).

**Android:**

1. On the device, download `grand-coach-2.0.0-android.apk` from the
   [releases page](https://github.com/naturelle137/grand-coach/releases) and
   open it.
2. If Android asks, allow the browser or file manager to install apps.
3. Blocked on a Samsung device? Switch off "Auto Blocker" under Settings →
   Security and privacy, install, and switch it on again.

Install an update the same way over the old version; your data stays.
Uninstalling the app deletes your learning data and recordings.

### Building from source

Requires Rust (stable, 1.95 or later). From the repository root:

```sh
cargo build --release
cargo test
```

Further checks are listed in [CONTRIBUTING.md](CONTRIBUTING.md).

### Usage

```sh
cargo build --release -p gui-godot   # Godot extension
godot --path godot                   # Godot 4.5.1 (see docs/godot-parity.md)
```

Or build the portable package (`python3 scripts/package.py build --out dist`,
[docs/packaging.md](docs/packaging.md)).

You play at the bottom; the opponents sit left and right. At launch, "New
series" opens with the settings of the first series; the opponents wait
until you start or cancel. "Game → New series …" chooses a fixed number of games (e.g. 36) or free play,
Kontra/Re and the opponents;
"Settings" switches language and card faces. The developer option "Show
seed" shows the series seed and lets "New series …" set it (a whole number
from 0 to 18446744073709551615; same seed, same cards). The right-hand side
shows the last trick and the score sheet (Seeger-Fabian). Held upright, coach,
game and score are stacked in rows.

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md).

### Licence

- **Code**: [EUPL-1.2](LICENSE). Source files carry the header
  `SPDX-License-Identifier: EUPL-1.2`.
- **Graphics, documentation and other content** (`assets/`, `docs/`, texts):
  [CC BY-SA 4.0](LICENSE-ASSETS).
- **Third-party files and libraries** only with a compatible licence; origin
  and licence are listed in [docs/third-party.md](docs/third-party.md), the
  libraries' licence texts and copyright notices in
  [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).
