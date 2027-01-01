# SPDX-License-Identifier: CC-BY-SA-4.0
# German user interface texts of Grand-Coach (D-32).

## Menu and settings

menu-game = Spiel
menu-new-series = Neue Serie …
menu-end-series = Serie beenden
menu-settings = Einstellungen
setting-language = Sprache
language-de = Deutsch
language-en = English
setting-deck = Kartenbild
deck-french4 = Französisch, vierfarbig (Turnierbild)
deck-french2 = Französisch, zweifarbig
deck-german = Deutsches Blatt (Altenburger Bild)
setting-developer = Entwickleroptionen
setting-developer-description = Zeigt Forschungs- und Entwicklerdetails: Startwerte, Erzeugerversionen, Validierungswerkzeuge und die erklärenden Hinweise, was Üben beweist und was nicht. Standardmäßig aus.

## New series

new-series-title = Neue Serie
series-fixed = Serie mit fester Spielzahl
series-games = Spiele
series-free = Freies Spiel
option-kontra-re = Mit Kontra und Re
option-see-all = Alle Karten sehen
option-see-all-description = Zeigt die Karten der Gegner und den Skat offen. Ausschalten, um ohne Hinsehen zu spielen.
option-open-display = Offene Anzeige: alle Hände und den Skat zeigen
option-open-display-description = Offene Anzeige: Du siehst beim Spielen alle Hände und den Skat. Die Gegner spielen weiter nur mit ihren eigenen Karten, und der Coach urteilt weiter nur aus deinen eigenen Karten wie am geschlossenen Tisch. Spielstärken, Seeds und Wertung bleiben gleich.
option-open-display-god = Im God Mode sind immer alle Karten offen.
option-open-display-mephisto = Mephisto sieht weiterhin alle Karten, mit oder ohne offene Anzeige.
status-open-display = Offene Anzeige: alle Karten
status-coach-own-view = nur deine Karten
status-coach-real-deal = alle Karten (God Mode)
coach-basis-own-view-open = Der Tisch zeigt alle Karten, doch der Coach urteilt nur aus dem, was du am geschlossenen Tisch wissen konntest.
coach-basis-real-deal = God Mode: Der Coach bewertet die Optionen im echten Blatt mit allen Karten.
series-seed = Startwert (Seed):
seed-description = Der Seed ist der Startwert des Zufallsgenerators: Derselbe Seed teilt dieselben Karten aus und lässt die Gegner gleich entscheiden, wenn du gleich spielst; so lässt sich eine Serie wiederholen. Erlaubt sind ganze Zahlen von 0 bis 18446744073709551615.
seed-invalid = Kein gültiger Seed: Gib eine ganze Zahl von 0 bis 18446744073709551615 ein.
button-start = Starten
button-cancel = Abbrechen

## Opponents

mode-levels = Gegner einzeln wählen
level-rookie = Grünschnabel
level-rookie-description = Grünschnabel: kennt die Regeln nur teilweise und vertut sich gelegentlich beim Reizen, bei der Spielwahl, beim Drücken und beim Ausspielen.
mode-goldfish = Goldfisch
mode-goldfish-description = Goldfisch: Ein zufällig bestimmter Gegner spielt stark, vergisst aber, welche Karten schon gefallen sind; der andere spielt auf Mittel.
mode-mephisto = Mephisto
mode-god = God Mode
mode-god-description = God Mode: Du siehst alle Karten, auch den Skat, und spielst gegen Mephisto. Auch der Coach sieht alle Karten; er sagt trotzdem nicht vor, sondern hilft beim Nachdenken.
mode-neural = Neural (experimentell)
mode-neural-description = Experimentelle Stufen Leicht/Mittel/Stark: gesäte Temperatur-Policy, keine gemessene Rangfolge oder Gleichstärke zu Classic. Reizen, Skat, Ansagen, Kontra und nicht unterstützte Entscheidungen verwenden die gewählte Classic-Stufe. Modell und Stufen gelten für die ganze neue Serie; ein erneuter Ladeversuch erfordert einen App-Neustart.
mode-neural-missing = Modell fehlt, ist beschädigt oder passt nicht zur Aufzeichnung: Classic übernimmt mit den gewählten Stufen (alte Neural-Tische: Stark).
opponent-left = Gegner links:
opponent-right = Gegner rechts:
level-easy = Leicht
level-medium = Mittel
level-strong = Stark
level-easy-description = Leicht: spielt nach einfachen Faustregeln und rechnet nichts voraus.
level-medium-description = Mittel: rechnet beim Kartenspiel und bei Kontra/Re einige mögliche Kartenverteilungen durch; reizt, drückt und sagt an nach Faustregeln.
level-strong-description = Stark: wie Mittel, rechnet aber viermal so viele mögliche Kartenverteilungen durch. Die stärkste Stufe; überlegt etwas länger.

## Status line

status-game = Spiel { $number } von { $total }
status-game-free = Spiel { $number }
status-dealer = Geber: { $player }
status-turn = Am Zug: { $player }
status-bid = Reizwert: { $value }
status-declarer = Alleinspieler: { $player }
status-seed = Seed { $seed }
status-levels = Gegner: { $left } (links), { $right } (rechts)
status-opponents = Gegner: { $mode }
status-waiting = { $player } überlegt …

## Players and seats

player-human = Du
player-left = Links
player-right = Rechts
seat-vorhand = Vorhand
seat-mittelhand = Mittelhand
seat-hinterhand = Hinterhand
label-declarer = Alleinspieler
label-cards-tricks = { $cards ->
        [1] 1 Karte
       *[other] { $cards } Karten
    }, { $tricks ->
        [1] 1 Stich
       *[other] { $tricks } Stiche
    }
label-open-cards = Offene Karten:
label-skat = Skat
label-own-skat = Gedrückt:

## Phases

phase-reizen = Reizen
phase-skataufnahme = Hand oder Skat aufnehmen
phase-druecken = Drücken
phase-ansage = Spielansage
phase-spiel = Kartenspiel
phase-beendet = Spiel beendet
phase-eingepasst = Eingepasst

## Cards and games

suit-kreuz = Kreuz
suit-pik = Pik
suit-herz = Herz
suit-karo = Karo
suit-eichel = Eichel
suit-laub = Laub
suit-schellen = Schellen
suit-cross = Kreuz
suit-mond = Mond
suit-stern = Stern
name-alias = { $name } ({ $alias })
rank-sieben = Sieben
rank-acht = Acht
rank-neun = Neun
rank-zehn = Zehn
rank-bube = Bube
rank-dame = Dame
rank-koenig = König
rank-ass = Ass
card-name = { $suit }-{ $rank }
game-grand = Grand
game-null = Null
game-null-ouvert = Null Ouvert
contract-hand = Hand
contract-schneider = Schneider angesagt
contract-schwarz = Schwarz angesagt
contract-ouvert = Ouvert
kontra-level-kontra = Kontra
kontra-level-re = Kontra und Re

## Bidding and actions

call-bid = { $value }
call-hold = Ja ({ $value })
call-pass = Passe
button-bid = { $value } sagen
label-jump-bid = Sprung auf:
button-jump = Springen
button-hold = Ja, { $value } halten
button-pass = Passe
button-hand = Hand spielen
button-take-skat = Skat aufnehmen
hint-discard = Wähle zwei Karten zum Drücken.
button-discard = Drücken
label-announce = Spiel ansagen:
button-announce = Ansagen
button-kontra = Kontra
button-kein-kontra = Kein Kontra
button-re = Re
button-kein-re = Kein Re
hint-play = Du bist dran: Spiel eine Karte.
button-next-game = Nächstes Spiel
coach-page-previous = Zurück
coach-page-next = Weiter

## Tricks

trick-current = Aktueller Stich
trick-last = Letzter Stich
trick-winner = { $player } sticht ({ $augen } Augen)

## Results

result-won = { $who ->
        [you] Du gewinnst
       *[other] { $player } gewinnt
    }
result-lost = { $who ->
        [you] Du verlierst
       *[other] { $player } verliert
    }
result-game = Alleinspiel: { $game }
result-augen = Augen { $declarer } : { $defenders } (Alleinspieler : Gegner)
result-tricks = Stiche des Alleinspielers: { $count }
result-spitzen-mit = mit { $count }
result-spitzen-ohne = ohne { $count }
result-level-spiel = Spiel
result-level-hand = Hand
result-level-schneider = Schneider
result-level-schneider-angesagt = angesagt
result-level-schwarz = Schwarz
result-level-schwarz-angesagt = angesagt
result-level-ouvert = Ouvert
result-calculation = { $steps }, × { $base } = { $value }
result-null-value = Fester Spielwert: { $value }
result-ueberreizt = Überreizt: gereizt { $bid }, Spielwert nur { $counted }. Gewertet wird { $value }.
result-kontra = Kontra: Die Punkte zählen doppelt.
result-re = Kontra und Re: Die Punkte zählen vierfach.
result-score = Angeschrieben: { $score }
result-score-counted = Angeschrieben: { $score } ({ $formula })
result-score-lost = Angeschrieben: { $score } (verloren zählt doppelt: { $formula })
result-points = Seeger-Fabian: { $points }
result-eingepasst-title = Eingepasst
result-eingepasst = Alle haben gepasst – das Spiel ist eingepasst.

## Score sheet and series

sheet-title = Spielliste
sheet-number = Nr.
sheet-game = Spiel
sheet-total = Summe
sheet-eingepasst = eingepasst
series-finished = Serie beendet nach { $games } Spielen
series-rank = { $rank }. { $player }: { $total } Punkte ({ $won } gewonnen, { $lost } verloren)

## Errors

error-not-your-turn = Du bist nicht am Zug.
error-no-opponent-to-move = Kein Gegner ist am Zug.
error-stale-opponent-move = Der Gegnerzug passt nicht mehr zur aktuellen Lage.
error-game-in-progress = Das laufende Spiel ist noch nicht beendet.
error-series-finished = Die Serie ist beendet. Starte eine neue Serie.
error-not-free-play = Nur eine Serie im freien Spiel kann vorzeitig beendet werden.
error-game-over = Das Spiel ist bereits beendet.
error-unexpected-action = Das ist in der Phase „{ $phase }“ nicht möglich.
error-invalid-bid-value = { $value } ist kein gültiger Reizwert.
error-bid-too-low = { $value } liegt nicht über dem Reizwert { $current }.
error-invalid-discard = Drücke genau zwei Karten aus deiner Hand.
error-invalid-announcement = Diese Kombination aus Spiel und Ansagen ist nicht erlaubt.
error-null-value-below-bid = Dieses Nullspiel ist nur { $value } wert, gereizt wurde { $bid }.
error-card-not-in-hand = { $card } ist nicht auf deiner Hand.
error-must-follow-suit = { $card } geht nicht: Du musst bedienen.
error-kontra-not-allowed = Kontra ist hier nicht erlaubt.

## Coach

menu-coach = Coach
setting-coach-level = Coach meldet sich
coach-level-off = Aus
coach-level-on-request = Auf Nachfrage
coach-level-important = Bei wichtigen Entscheidungen
coach-level-every-move = Bei jedem Zug
setting-coach-warnings = Vor schwachen Zügen warnen
setting-coach-warnings-description = Hält einen deutlich schwächeren Zug an, erklärt warum und lässt dich ihn trotzdem spielen oder neu entscheiden.
setting-coach-figures = Zahlen anzeigen
setting-coach-focus = Lernschwerpunkt
setting-coach-focus-description = Ein Thema, auf das der Coach in diesem Spiel zuerst achtet. Du wählst es selbst; der Coach stellt keine Diagnose. Es bleibt fürs nächste Spiel, bis du es änderst.
coach-focus-none = Kein Schwerpunkt
coach-focus-current = Dein Schwerpunkt: { $focus }
coach-concept-hand-structure = Eigene Buben, Trümpfe und Spitzen
coach-concept-game-value = Spielwert und Reizwert
coach-concept-proven-void = Wer nicht bedienen konnte
coach-concept-remaining-trumpf = Wo die Trümpfe sind
coach-concept-trumpf-vulnerability = Kann ein volles Blatt abgestochen werden?
coach-concept-partner-overtake = Kann der Partner übernehmen?
coach-question-compare = Prüfe jede Möglichkeit an dem, was du sicher weißt: Was ändert sie für dich und für die anderen?
coach-contrast-trick = { $winning } übernimmt derzeit { $current }; { $losing } lässt die Karte vorn. Ein Spieler folgt noch. Was bedeutet das für deinen Plan?
coach-contrast-trick-last = { $winning } übernimmt { $current }; { $losing } lässt die Karte gewinnen. Welche Seite braucht diesen Stich?
coach-contrast-points = { $more } legt { $difference } Augen mehr in diesen Stich als { $less }. Wer könnte den Stich bekommen und welche Karte möchtest du behalten?
coach-status-no-lesson = Zu dieser Entscheidung hat der Coach keine geprüfte Lektion. Hinweise gibt es auf Nachfrage.
button-coach-skip = Ausblenden
coach-moment-focus = dein Schwerpunkt
coach-moment-chosen-provisional = Du hast { $action } gewählt. Ich bin mit dem Nachrechnen nicht fertig geworden und urteile deshalb nicht.
coach-panel-title = Dein Coach
coach-title = Coach
button-coach-considerations = Was soll ich bedenken?
button-coach-situation = Wie ist die Lage?
button-coach-figures = Zahlen zeigen
coach-section-situation = Die Lage
coach-situation-forced = Nur ein Zug ist möglich.
coach-situation-one = Eine Option ist klar besser als alle anderen. Welche?
coach-situation-several = { $count } Optionen sind etwa gleich gut.
coach-situation-unclear = Die Lage lässt sich nicht sicher einschätzen.
coach-section-figures = Zahlen je Option (ohne Wertung – vergleiche selbst)
coach-note = Dein letzter Zug ({ $action }): { $note }
coach-note-good = gut.
coach-note-about-equal = etwa so gut wie der beste.
coach-note-somewhat-weaker = da ging etwas mehr.
coach-note-clearly-weaker = das war deutlich zu schwach.
coach-note-forced = es gab keine Wahl.
coach-note-uncertain = knapp oder offen – hier kann ich nicht sicher sagen, ob es besser ging.
coach-note-better = Besser: { $best }. { $reason }
coach-why-hand = Auf deiner Hand: { $jacks ->
        [0] kein Bube
        [one] ein Bube
       *[other] { $jacks } Buben
    }, { $aces ->
        [0] kein Ass
        [one] ein Ass
       *[other] { $aces } Asse
    } und { $length ->
        [one] eine Karte
       *[other] { $length } Karten
    } in { $suit }.
coach-why-card-unknown = Mit { $best } läuft das Spiel im Schnitt besser.
coach-why-discard-unknown = Mit { $best } im Skat läuft das Spiel im Schnitt besser.
coach-why-weak = Mit diesem Blatt ist jede Wahl schwach: { $cards } sind Verlierer. So kommst du im Schnitt am besten davon.
coach-why-weak-no-losers = Mit diesem Blatt ist jede Wahl schwach. So kommst du im Schnitt am besten davon.
coach-why-weak-hand = Hand, denn der Skat ändert an diesem Blatt kaum etwas.
coach-why-weak-pickup = Nicht Hand: Der Skat gibt dir zwei neue Karten, und zwei schwache darfst du drücken.
coach-why-announced-schwarz = Schwarz verlangt jeden Stich, und das ist für dieses Blatt zu viel.
coach-why-announced-schneider = Angesagter Schneider verlangt 90 Augen, und das ist für dieses Blatt zu viel.
coach-why-announced-ouvert = Offen kennen die Gegner deine Schwächen und spielen gezielt darauf.
coach-weight-some = Ein spürbarer Fehler.
coach-weight-costly = Ein teurer Fehler.
coach-weight-very = Ein sehr teurer Fehler.
coach-note-computing = der Coach bewertet ihn noch …
coach-debriefing-title = Nachbesprechung
coach-debriefing-computing = Der Coach wertet noch { $count } Entscheidungen aus …
coach-moment-trick = Stich { $trick }
coach-moment-chosen-best = Du hast { $action } gewählt. Soweit ich es sehe, war nichts besser.
coach-moment-chosen-equivalent = Du hast { $action } gewählt. { $best } wäre etwa gleich gut gewesen.
coach-moment-chosen-worse = Du hast { $action } gewählt. Etwas besser wäre { $best } gewesen.
coach-moment-chosen-weak = Du hast { $action } gewählt. Deutlich besser wäre { $best } gewesen.
coach-moment-chosen-unrated = Du hast { $action } gewählt. Ob es besser ging, kann ich hier nicht sicher sagen.
coach-moment-no-reason = Die Erklärung darunter beschreibt die Lage, nicht den Unterschied zwischen den Möglichkeiten.
coach-context-position = Damals: du in { $seat }, { $role }; Geber { $dealer }.
coach-context-bid = Reizwert bis dahin: { $value }
coach-context-no-bid = Noch kein Gebot.
coach-context-declarer = Alleinspieler: { $player }, gereizt bis { $value }
coach-context-contract = Spiel: { $game } von { $player }, gereizt bis { $value }
coach-context-kontra = Angesagt: { $level }
coach-context-own-skat = Gedrückt: { $cards }
coach-context-open = Offene Karten von { $player }: { $cards }
coach-context-hand = Deine Karten vor dem Zug:
coach-context-trick = Stich { $trick } bis dahin:
coach-context-lead = Du spielst Stich { $trick } an.
coach-context-history = Verlauf bis zu dieser Entscheidung
coach-context-calls = Reizverlauf: { $calls }
coach-context-no-calls = Reizverlauf: noch kein Gebot.
coach-context-call = { $player } { $call }
coach-context-past-trick = Stich { $trick }: { $cards } – { $winner } sticht ({ $augen } Augen)
coach-context-card = { $player } { $card }
coach-context-no-tricks = Noch kein Stich gespielt.
coach-details = Analysedetails
coach-details-comparison = Vergleich von { $action } mit { $other }:
coach-details-rating = Einschätzung zu { $action }: { $judgement }
coach-metric-label-win = Gewinnchance ({ $party })
coach-metric-label-points = Bewertungswert (erwartete Seeger-Fabian-Punkte)
coach-metric-label-points-defender = Bewertungswert (erwartete Seeger-Fabian-Punkte plus die Hälfte der verlorenen Spielpunkte des Alleinspielers)
coach-metric-label-declarer = Spielpunkte des Alleinspielers (mit Kontra/Re)
coach-metric-label-thrown-in = Chance, dass alle passen
coach-moment-trap = { $trap } wäre hier deutlich schlechter gewesen.
coach-moment-trap-loss = Unterschied: etwa { $points } Punkte.
coach-status-analysing = Der Coach rechnet …
coach-status-computing = Der Coach rechnet noch an deiner Frage …
coach-status-idle = Frag den Coach, wenn du Hilfe möchtest.
coach-status-waiting = Der Coach meldet sich bei deiner nächsten Entscheidung.
coach-unavailable-cancelled = Die Analyse wurde abgebrochen. Frag erneut.
coach-unavailable-failed = Für diese Entscheidung ist keine Analyse möglich.
coach-checking = Der Coach prüft deinen Zug: { $action }
button-coach-proceed = Trotzdem spielen
button-coach-skip-check = Ohne Prüfung spielen
button-coach-reconsider = Zurück zur Entscheidung
coach-warning-title = Bist du sicher?
coach-warning-text = { $action } ist voraussichtlich deutlich schwächer als die beste Option. Überleg noch einmal.
coach-warning-loss = Erwarteter Verlust gegenüber dem besten Zug: etwa { $points } Punkte (Seeger-Fabian).
coach-action-bid = { $value } sagen
coach-action-hold = { $value } halten
coach-action-discard = { $cards } drücken
coach-action-announce = { $game } ansagen
coach-decision-bid = Reizen: sagen oder passen
coach-decision-answer = Reizen: halten oder passen
coach-decision-pickup = Hand spielen oder Skat aufnehmen
coach-decision-discard = Drücken
coach-discard-recommend = Drück { $cards } und sage { $game } an.
coach-discard-void = Damit machst du { $suit } frei.
coach-discard-points = Damit sicherst du { $points } Augen im Skat.
coach-discard-guard = Du behältst { $ten } zusammen mit { $guard }.
coach-discard-loose-ten = Du legst die ungedeckte { $ten } in den Skat.
coach-discard-trumps = { $count ->
        [one] Du behältst deinen einzigen Trumpf auf der Hand.
       *[other] Du behältst alle { $count } Trumpf auf der Hand.
    }
coach-discard-null = Du legst { $card } ab und behältst die niedrigere Karte { $lower }.
coach-discard-no-reason = Für diesen Vorschlag ist kein überprüfbarer Kartengrund erkannt.
coach-discard-close = Genauso gut: { $cards } mit { $game }.
coach-discard-precious = { $card } gehört hier in den Skat: Jede Wahl, die solche Karten behält, ist klar schwächer.
coach-shortfall-never = Achtung, überreizt: { $game } ist nur { $value } wert, du hast { $bid } gereizt. Auch Schneider und Schwarz reichen nicht mehr.
coach-shortfall-schneider = Achtung: { $game } ist nur { $value } wert, du hast { $bid } gereizt. Das reicht nur noch, wenn du die Gegner Schneider spielst.
coach-shortfall-schwarz = Achtung: { $game } ist nur { $value } wert, du hast { $bid } gereizt. Das reicht nur noch, wenn du alle Stiche machst.
coach-shortfall-higher = { $game } wäre zwar { $value } wert, ist nach den Probespielen aber die schlechtere Wahl.
coach-shortfall-least = Den kleinsten Verlust erwartest du mit { $game }: Überreizt zählt es −{ $lost }.
coach-shortfall-best = Die beste Wahl bleibt { $game }. Ohne Schneider ist es überreizt und zählt −{ $lost }.
coach-overbid-title = Überreizt: Du hattest { $bid } gereizt, { $game } war nur { $value } wert.
coach-overbid-over = Zu weit ging der Schritt auf { $step }: Dein Blatt trug { $game } nur bis { $limit }. Besser an dieser Stelle passen.
coach-overbid-over-none = Zu weit ging der Schritt auf { $step }: Dein Blatt trug kein Spiel sicher. Besser an dieser Stelle passen.
coach-overbid-risk = Festgelegt hat dich der Schritt auf { $step }. Vor dem Skat war er vertretbar, dein Blatt trug { $game } bis { $limit }. Der Skat brachte nicht genug.
coach-overbid-risk-hand = Festgelegt hat dich der Schritt auf { $step }. Er schien vertretbar, dein Blatt trug { $game } bis { $limit }. Der ungesehene Skat brachte nicht genug.
coach-overbid-risk-chose = Festgelegt hat dich der Schritt auf { $step }. Er war vertretbar, dein Blatt trug { $game } bis { $limit }.
coach-overbid-link = Den Reizschritt in der Aufnahme zeigen
coach-discard-review = Beim Drücken wäre noch etwas anderes möglich gewesen:
coach-decision-announce = Spiel ansagen
coach-decision-card = Karte spielen
coach-decision-kontra = Kontra oder nicht
coach-decision-re = Re oder nicht
coach-role-bidder = noch ohne Rolle
coach-role-declarer = du bist Alleinspieler
coach-role-defender = du bist Gegenspieler
coach-objective-undecided = Noch kein Spiel angesagt: Jede Option wird danach bewertet, wie das folgende Spiel voraussichtlich ausgeht.
coach-objective-augen = Ziel: mindestens { $target } Augen.
coach-objective-augen-defender = Ziel: den Alleinspieler unter { $target } Augen halten.
coach-objective-all-tricks = Ziel: alle Stiche (Schwarz angesagt).
coach-objective-all-tricks-defender = Ziel: mindestens einen Stich machen (Schwarz angesagt).
coach-objective-no-trick = Ziel (Null): keinen einzigen Stich machen.
coach-objective-no-trick-defender = Ziel (Null): den Alleinspieler zu einem Stich zwingen.
coach-important = Wichtige Entscheidung: Eine naheliegende Option kostet deutlich Punkte.
coach-provisional = Vorläufig: Das Rechenbudget reichte nicht für alle Verteilungen – keine sichere Lageeinschätzung.
coach-section-facts = Was du sicher weißt
coach-section-inferred = Was wahrscheinlich ist (geschätzt, nicht sicher)
coach-section-options = Mögliche Züge (ohne Wertung)
coach-section-basis = Worauf die Schätzung beruht
coach-fact-void = { $follow ->
        [trumpf] { $player } hat keinen Trumpf mehr (nicht bedient).
       *[suit] { $player } hat { $class ->
            [Eichel] keine
            [Schellen] keine
           *[other] kein
        } { $class } mehr (nicht bedient).
    }
coach-fact-trumps-out = { $count ->
        [one] Noch 1 Trumpf bei den anderen oder im Skat.
       *[other] Noch { $count } Trümpfe bei den anderen oder im Skat.
    }
coach-fact-augen-won = Augen in Stichen: Alleinspieler { $declarer }, Gegenspieler { $defenders }.
coach-fact-augen-out = Noch { $augen } Augen bei den anderen oder im Skat.
coach-fact-skat-known = Im Skat liegen: { $cards }.
coach-fact-bid-shown = { $player } hat bis { $value } gereizt.
coach-fact-kontra-eligible = { $player } darf noch Kontra sagen.
coach-fact-trumpf-unseen = { $count } Trumpf hast du noch nicht gesehen.
coach-fact-structure = { $game }: Du hast { $count } Trumpf.
coach-fact-game-values = { $game }: mögliche Spielwerte { $value }.
coach-fact-commitment = Das Spiel muss mindestens { $value } wert sein.
coach-section-lesson = Worauf achten?
coach-section-lesson-review = Was sicher feststeht
coach-lesson-class-trumpf = Trumpf
coach-lesson-remaining-trumpf-question = Zähl nach: Welche Trumpf hast du noch nicht gesehen – und wo können sie liegen?
coach-lesson-remaining-trumpf-total = { $kind ->
        [grand] Im Grand sind nur die { $count } Buben Trumpf.
       *[suit] Im { $game }-Spiel gibt es { $count } Trumpf: die 4 Buben und die 7 { $game }-Karten.
    }
coach-lesson-remaining-trumpf-own = In deiner Hand: { $count ->
        [0] keiner.
       *[other] { $count } ({ $cards }).
    }
coach-lesson-remaining-trumpf-played = Schon gespielt: { $count ->
        [0] keiner.
       *[other] { $count } ({ $cards }).
    }
coach-lesson-remaining-trumpf-skat = In deinem gedrückten Skat: { $count } ({ $cards }). Die hält niemand auf der Hand.
coach-lesson-remaining-trumpf-revealed = Offen beim Alleinspieler: { $count } ({ $cards }).
coach-lesson-remaining-trumpf-unseen = Nicht gesehen: { $count ->
        [0] keiner. Verdeckt liegt kein Trumpf mehr.
       *[other] { $count } ({ $cards }), in einer verdeckten Hand{ $skat ->
            [unknown] {""} oder im Skat.
           *[known] . Den Skat kennst du.
        }
    }
coach-lesson-remaining-trumpf-exception = { $skat ->
        [unknown] Achtung: Wer die nicht gesehenen Trumpf hat, steht damit nicht fest. Sie können auf die verdeckten Hände verteilt sein oder im Skat liegen.
       *[known] Achtung: Trumpf im eigenen Skat sind keine Trumpf der Gegner. Wie sich die nicht gesehenen auf die verdeckten Hände verteilen, steht damit nicht fest.
    }
coach-lesson-remaining-trumpf-exception-none = Achtung: Das sagt nur etwas über Trumpf, nicht über die Fehlfarben.
coach-lesson-remaining-trumpf-transfer = Beim nächsten Trumpfstich: Wie viele Trumpf sind danach noch nicht gesehen?
coach-lesson-proven-void-question = Hat gerade jemand nicht bedient? Was weißt du dadurch sicher über seine Karten?
coach-lesson-proven-void-evidence = Stich { $trick }: { $player } hat { $card } auf { $led } gespielt, also nicht { $class } bedient. Wer bedienen kann, muss bedienen (ISkO) – { $player } hat { $follow ->
        [trumpf] keinen Trumpf
       *[suit] { $class ->
            [Eichel] keine
            [Schellen] keine
           *[other] kein
        } { $class }
    } mehr.
coach-lesson-proven-void-exception = { $case ->
        [trumpf] Das schließt nur Trumpf aus. Wer einen späteren Stich gewinnt, folgt daraus nicht.
        [null] Im Null gibt es keinen Trumpf: Wer frei ist, wirft ab. Wer einen späteren Stich nimmt, folgt daraus nicht.
       *[suit] Das schließt nur { $class } aus. Wer frei ist, darf stechen oder abwerfen – ob er das tut und wer den Stich gewinnt, folgt daraus nicht.
    }
coach-lesson-proven-void-transfer = Wenn wieder { $class } gespielt wird: Wer kann dann noch bedienen?
coach-section-lesson-mechanism = Was in diesem Stich möglich war
coach-lesson-trumpf-vulnerability-evidence = { $player } spielt in diesem Stich nach deiner Karte ({ $card }). { $certainty ->
        [certain] Sicher ist: { $player } hat { $suit ->
            [Eichel] keine
            [Schellen] keine
           *[other] kein
        } { $suit } mehr und mindestens einen Trumpf (folgt aus den gesehenen Karten und den bewiesenen Fehlfarben) – { $player } kann also stechen.
       *[possible] { $player } kann nur stechen, wenn er { $suit ->
            [Eichel] keine
            [Schellen] keine
           *[other] kein
        } { $suit } mehr und mindestens einen Trumpf hat. Beides ist möglich, nicht sicher: { $count } { $suit } und { $trumps } Trumpf hast du nicht gesehen.
    }
coach-lesson-trumpf-vulnerability-rule = Regel (ISkO): Wer bedienen kann, muss bedienen. Nur wer { $suit ->
        [Eichel] keine
        [Schellen] keine
       *[other] kein
    } { $suit } hat, darf stechen – oder stattdessen abwerfen.
coach-lesson-trumpf-vulnerability-exception = Achtung: Stechen können heißt nicht stechen werden. Ein möglicher Abstich allein zeigt nicht, dass vorher Trumpfziehen besser gewesen wäre; das Urteil über deinen Zug oben steht für sich.
coach-lesson-trumpf-vulnerability-transfer = Bevor du ein Ass oder eine Zehn einer Fehlfarbe spielst: Wer spielt nach dir, kann er in der Farbe frei sein – und hat er noch Trumpf?
coach-lesson-partner-overtake-evidence = { $declarer } hat als Alleinspieler { $best } ausgespielt; nach deiner Karte ({ $card }) nimmt sie den Stich weiterhin. { $player } spielt als Letzter.
coach-lesson-partner-overtake-ways = { $player } kann sie { $way ->
        [both] mit einer höheren Karte ({ $cards }) oder, ohne { $class }, mit einem Trumpf
        [trump] nur ohne { $class } mit einem Trumpf
       *[follow] mit einer höheren Karte ({ $cards })
    } schlagen. { $certainty ->
        [certain] Das ist sicher: Wie die verdeckten Karten auch liegen, { $player } hat eine solche Karte.
       *[possible] Das ist möglich, nicht sicher: Es hängt von Karten ab, die du nicht gesehen hast.
    }
coach-lesson-partner-overtake-rule = { $case ->
        [trumpf] Regel (ISkO): { $player } muss Trumpf bedienen, wenn er kann; nur ein höherer Trumpf gewinnt.
       *[suit] Regel (ISkO): { $player } muss { $class } bedienen, wenn er kann; dann gewinnt nur eine höhere { $class }-Karte. Ohne { $class } gewinnt jeder Trumpf.
    }
coach-lesson-partner-overtake-exception = Achtung: Schlagen können heißt nicht schlagen werden. Über spätere Stiche und darüber, welche Karte du hättest spielen sollen, sagt das nichts.
coach-lesson-partner-overtake-transfer = Wenn der Alleinspieler ausspielt und dein Partner hinter dir sitzt: Mit welchen Karten kann er die Karte des Alleinspielers noch schlagen?
coach-lesson-spitzen = { $case ->
        [mit] mit { $count }
       *[ohne] ohne { $count }
    }
coach-lesson-preplay-model = Das Urteil über deine Wahl oben ist nur eine grobe Einschätzung: Vor dem Kartenspiel lässt sich wenig sicher sagen.
coach-lesson-hand-structure-question = Für jede Farbe und für Grand: Welche Buben und wie viele Trumpf hast du – und mit oder ohne wie viele?
coach-lesson-hand-structure-game = { $game }: { $kind ->
        [grand] { $count } Buben
       *[suit] { $count } Trumpf
    } ({ $cards }), { $value }.
coach-lesson-hand-structure-discarded = Davon in deinem gedrückten Skat: { $count } ({ $cards }). Sie zählen für die Spitzen, werden aber nicht gespielt.
coach-lesson-hand-structure-range = { $case ->
        [fixed] Der unbekannte Skat kann diese Spitzen nicht ändern.
       *[range] Mit dem unbekannten Skat: { $min } bis { $max } Spitzen möglich (mit oder ohne), bis zu { $count } { $kind ->
            [grand] Buben
           *[suit] Trumpf
        }.
    }
coach-lesson-hand-structure-skat = { $skat ->
        [unknown] Der Skat ist unbekannt. Seine zwei Karten zählen für die Spitzen des Alleinspielers (auch im Handspiel), die Spitzen können sich also noch ändern.
        [held] Du hast zwölf Karten. Die Spitzen zählen alle zwölf, auch die zwei, die du drückst; gespielt werden nur die zehn, die du behältst.
       *[discarded] Die zwei gedrückten Karten zählen weiter für die Spitzen, werden aber nicht gespielt.
    }
coach-lesson-hand-structure-exception = Achtung: Diese Zählung beschreibt deine Karten. Ob ein Spiel gewonnen wird, welches Spiel du spielen, wie hoch du reizen oder was du drücken solltest, folgt daraus nicht.
coach-lesson-hand-structure-transfer = Beim nächsten Blatt: Welche Buben und wie viele Trumpf hast du für jede Farbe und für Grand – und mit oder ohne wie viele?
coach-lesson-game-value-question = Was ist jedes deiner möglichen Spiele mit deinen Karten wert – und was kann der unbekannte Skat noch ändern?
coach-lesson-game-value-bid = { $case ->
        [call] Rückblick auf die Lage vor deiner Entscheidung: Das niedrigste mögliche Reizen oder Halten band an { $value }. Bei einem höheren Reizsprung gilt dessen Wert.
       *[declarer] Gereizt ist { $value }.
    } Ein Spiel unter dem tatsächlich gereizten Wert ist überreizt und verloren (ISkO), egal wie viele Augen du bekommst.
coach-lesson-game-value-game = { $game }: { $value }
coach-lesson-game-value-entry = { $kind ->
        [plain] mit Skataufnahme
        [hand] Hand
        [ouvert] Ouvert
       *[handouvert] Hand Ouvert
    } { $value } ({ $case ->
        [reached] reicht
        [skat] nur mit passendem Skat
        [play] nur mit Schneider oder Schwarz im Spiel
       *[never] reicht nie
    })
coach-lesson-game-value-skat = { $skat ->
        [unknown] Der Skat ist unbekannt: Seine Karten zählen für die Spitzen, ein Bereich reicht also vom niedrigsten bis zum höchsten Wert, den ein Skat ergeben kann.
       *[known] Du kennst den Skat: Die Spitzen und damit diese Werte stehen fest.
    }
coach-lesson-game-value-levels = Werte ohne erspielten Schneider oder Schwarz. Jede erspielte Stufe zählt eine Stufe mehr, jede angesagte (nur Hand) zwei. Ouvert im Farbspiel oder Grand geht nur Hand mit angesagtem Schneider und Schwarz; Null hat feste Werte.
coach-lesson-game-value-kontra = Kontra und Re verdoppeln die notierten Punkte, nicht den Spielwert: Ob der Reizwert erreicht ist, ändern sie nicht.
coach-lesson-game-value-exception = Achtung: Erreicht ein Spiel den Reizwert, ist nur das Überreizen ausgeschlossen. Ob du gewinnst, folgt daraus nicht, und kein Spiel und kein Reizwert wird hier als besser genannt.
coach-lesson-game-value-transfer = Beim nächsten Reizwert: Welche deiner Spiele erreichen ihn sicher – und welche nur mit passendem Skat?
coach-reading-certain = { $card } sitzt sicher { $where }: { $because }
coach-reading-very-likely = { $card } sitzt sehr wahrscheinlich { $where }: { $because }
coach-reading-rather = { $card } sitzt eher { $where }: { $because }
coach-reading-at-player = bei { $player }
coach-reading-in-skat = im Skat
coach-reading-because-void = { $player } hat dazu nicht bedient.
coach-reading-because-bid = { $player } hat bis { $value } gereizt.
coach-reading-because-pass = { $player } hat bei { $value } gepasst.
coach-reading-because-declarer = Dafür spricht, was { $player } gereizt und angesagt hat.
coach-reading-because-kontra = Dafür spricht das Kontra der Gegner.
coach-reading-because-counting = Nach den Karten, die du siehst, bleibt kaum ein anderer Platz.
coach-reading-because-schmier = { $player } hat { $played } in den Stich des Partners geschmiert.
coach-reading-because-noschmier = { $player } hat in den Stich des Partners nur { $played } gegeben.
coach-reading-because-discard = { $player } hat { $played } abgeworfen.
coach-reading-because-throw = { $player } hat { $played } abgeworfen: { $suit } ist bei { $player } bald frei.
coach-reading-because-under = { $player } ist unter { $over } geblieben, also hat { $player } { $card } wohl nicht.
coach-reading-because-druecken = { $player } hat gedrückt, und dabei bleiben Karten meist so liegen.
coach-reading-past-certain = { $card } saß sicher { $where }: { $because }
coach-reading-past-very-likely = { $card } saß sehr wahrscheinlich { $where }: { $because }
coach-reading-mistake = Lesefehler: { $line } Darum war { $better } besser. Läge die Karte woanders, hätte { $chosen } kaum weniger gebracht.
coach-reading-mistake-again = Auch hier ein Lesefehler: Wo { $card } lag, machte { $better } besser als { $chosen }.
coach-reading-note = Das war erkennbar: { $line }
coach-judgement-best = am besten
coach-judgement-equivalent = etwa gleich gut
coach-judgement-worse = etwas schwächer
coach-judgement-weak = deutlich schwächer
coach-judgement-screened = nur grob geprüft
coach-judgement-not-evaluated = nicht bewertet
coach-party-own = deine Partei
coach-party-declarer = du als Alleinspieler
coach-party-defenders = ihr Gegenspieler
coach-metric-win = Gewinnchance ({ $party }): { $chance }
coach-metric-score = erwartete Listenpunkte (Seeger-Fabian): { $score } ± { $se }
coach-metric-game-points = erwartete Spielpunkte des Alleinspielers: { $points }
coach-reason-win-more = gewinnt öfter als { $other }
coach-reason-win-less = gewinnt seltener als { $other }
coach-reason-points-more = bringt im Schnitt mehr Punkte als { $other }
coach-reason-points-less = bringt im Schnitt weniger Punkte als { $other }
coach-reason-declarer-more = mehr Spielpunkte für den Alleinspieler als { $other }
coach-reason-declarer-less = weniger Spielpunkte für den Alleinspieler als { $other }
coach-reason-thrown-in-more = wird eher eingepasst als { $other }
coach-reason-thrown-in-less = wird seltener eingepasst als { $other }
coach-reason-same = führt zum selben Ergebnis wie { $other }
coach-reason-uncertain = Der Unterschied liegt innerhalb der Unsicherheit der Schätzung.
coach-more-options = … und { $count } weitere Optionen
coach-basis-exact = Alle möglichen Verteilungen der verdeckten Karten wurden durchgerechnet.
coach-basis-known = Berechnet mit der echten Kartenverteilung: Der Coach sieht alle Karten (God Mode).
coach-basis-sampled = Schätzung über zufällig gezogene Verteilungen der verdeckten Karten.
coach-basis-sampled-figures = Schätzung über { $finished } zufällig gezogene Verteilungen der verdeckten Karten.
coach-assumption-uniform = Annahme: Die verdeckten Karten sind gleich wahrscheinlich verteilt, soweit die Regeln es erlauben.
coach-assumption-bidding = Annahme: Die Gegner reizen nach Faustregeln; Verteilungen, die nicht zum Reizen passen, zählen weniger.
coach-assumption-kontra = Annahme: Wer Kontra sagt, hält so viele Trümpfe, wie es die Faustregeln verlangen.
coach-assumption-declarer = Annahme: Der Alleinspieler hat so stark gereizt, gedrückt und angesagt, wie es die Faustregeln tun würden.
coach-assumption-double-dummy = Annahme: Im Kartenspiel spielen alle so, als sähen sie alle Karten.
coach-assumption-policy = Annahme: Spätere Entscheidungen vor dem Kartenspiel folgen den Faustregeln.
coach-assumption-known = Keine Annahme über die verdeckten Karten: Die echte Verteilung aller Karten ist bekannt.
coach-assumption-bid-limit = Annahme: Ein Reizwert heißt „bis hierhin mitgehen“.
error-no-decision = Du hast gerade keine Entscheidung zu treffen.
error-coach-off = Der Coach ist ausgeschaltet.
error-nothing-pending = Es wartet kein angehaltener Zug.
error-action-pending = Entscheide zuerst über den angehaltenen Zug.
error-stale-coach-result = Die Analyse passt nicht mehr zur aktuellen Lage.
mode-experimental = Experimentell
mode-experimental-description = Exakte Kartensuche mit zusätzlicher Augenschranke. Der Coach zeigt beim Kartenspiel nach rund 200 ms einen Zwischenstand.
coach-preview-live = Zwischenstand aus { $finished } von { $total } Kartenverteilungen. Die Suche läuft weiter.
error-question-pending = Eine Zählfrage ist offen: Beantworte sie, überspringe sie oder schalte das Quiz zuerst aus.
error-practice-attempt = Ein Übungsversuch ist genau ein Spiel. Zurück zur Serie oder einen neuen Versuch starten.
error-no-question = Es ist keine Zählfrage offen.
menu-assist = Hilfen
setting-aid = Zählhilfe
setting-aid-description = Zeigt, was du über gespielte Karten, Trümpfe, Augen und fehlende Farben sicher wissen kannst. Verborgen, solange eine Zählfrage offen ist.
setting-quiz = Zählfragen
setting-quiz-description = Stellt nach dem dritten und dem sechsten Stich bei deiner Kartenwahl eine Zählfrage. Dein Zug wartet; du kannst antworten, überspringen oder das Quiz ausschalten.
aid-title = Zählhilfe
aid-exact = Jede Angabe ist exakt und folgt aus dem, was du gesehen hast.
aid-withheld = Verborgen, solange die Zählfrage offen ist.
aid-played = Bisher gespielt (mit dem Stich auf dem Tisch): { $count } von 32 Karten
aid-played-cards = Gespielte Karten: { $cards }
aid-trumpf = Trümpfe draußen: { $outside } von { $total } (deine { $own }, gespielt { $played })
aid-trumpf-discard = Dein eigener Drück enthielt { $discarded } Trümpfe.
aid-trumpf-skat = Den Skat kennst du nicht; ein Teil davon kann dort liegen.
aid-trumpf-null = Null hat keine Trümpfe.
aid-trumpf-later = Trümpfe: bekannt, sobald das Spiel angesagt ist.
aid-augen = Augen in Stichen: Alleinspieler { $declarer }, Gegner { $defenders }
aid-augen-later = Gewonnene Augen: bekannt, sobald der Alleinspieler feststeht.
aid-augen-outstanding = Augen weder in deiner Hand noch gespielt noch in deinem eigenen Drücken: { $count }
aid-augen-skat = Dein eigener Drück zählt { $count } Augen (nicht Teil der Stiche).
aid-voids = Nachgewiesene Fehlfarben
aid-void-line = { $player }: { $classes }
aid-void-none = Noch hat niemand eine Farbe nicht bedient.
aid-void-trumpf = Trumpf
quiz-title = Zählfrage
quiz-q-trumpf = Wie viele Trümpfe sind weder in deiner Hand noch gespielt noch in deinem eigenen Drück? Ein unbekannter Skat zählt als draußen.
quiz-q-augen-declarer = Wie viele Augen hat der Alleinspieler bisher in Stichen gewonnen?
quiz-q-augen-defenders = Wie viele Augen haben die beiden Gegner bisher zusammen in Stichen gewonnen?
quiz-q-played = Wie viele Karten der Gruppe { $class } sind bisher gespielt, einschließlich des Stichs auf dem Tisch?
quiz-class-trumpf = Trumpf
quiz-hint = Dein Zug wartet. Zählhilfe und Coach bleiben verborgen, bis du antwortest oder überspringst.
quiz-value = Deine Antwort: { $value }
quiz-minus-ten = − 10
quiz-minus-one = − 1
quiz-plus-one = + 1
quiz-plus-ten = + 10
quiz-submit = Antworten
quiz-skip = Überspringen
quiz-off = Quiz ausschalten
quiz-feedback-title = Letzte Zählfrage
quiz-correct = Richtig: { $expected }.
quiz-incorrect = Nicht ganz: Du hast { $given } geantwortet, richtig sind { $expected }.
quiz-skipped = Übersprungen. Richtig sind { $expected }.
quiz-why-trumpf = { $total } Trümpfe − { $own } in deiner Hand − { $played } gespielt − { $discarded } in deinem Drück = { $outside }.
quiz-why-trumpf-skat = Ein unbekannter Skat kann einen Teil davon enthalten.
quiz-why-augen = Diese Seite hat { $augen } Augen gewonnen, die andere { $other }.
quiz-why-played = { $played } der { $size } Karten der Gruppe { $class } sind gespielt, { $unplayed } noch nicht.

# Focused retrieval (#48)
setting-retrieval = Gezieltes Abrufen: Resttrümpfe und Fehlfarben
setting-retrieval-level = Hilfe beim gezielten Abrufen
retrieval-visible = Zählhilfe sichtbar
retrieval-request = Erst selbst zählen, auf Wunsch aufdecken
retrieval-answer = Erst antworten, dann aufdecken
retrieval-hint = Dein Zug wartet auf Antwort, Überspringen oder Ausschalten. Hilfe kannst du jederzeit zurückholen; der Versuch zählt dann als unterstützt.
retrieval-help = Hilfe einblenden
retrieval-assisted = Hilfe sichtbar – dieser Versuch ist unterstützt.
retrieval-withheld = Zählhilfe beim gezielten Abrufen verborgen. Über die Einstellungen kannst du sie wieder dauerhaft einblenden.
quiz-q-voids = Bei wie vielen anderen Spielern ist öffentlich nachgewiesen, dass sie keine Karte der Gruppe { $class } mehr haben?
quiz-why-voids = Andere Spieler, die die Gruppe { $class } nachweislich nicht bedienen konnten: { $count }. Unbekannte Hände werden nicht geraten.
retrieval-enter = Eine Zahl eingeben

# Local game recordings, deliberately separate from live play.
record-save = Spiel speichern …
record-open = Aufnahme öffnen …
record-file-help = Lokaler JSON-Spielstand (max. 1 MiB), keine Fortsetzung einer Serie. Vollständigen Dateipfad eingeben. Bestehende Dateien werden nicht überschrieben.
record-path = Dateipfad:
record-current = Aktuelles Spiel
record-completed = Abgeschlossenes Spiel { $number }
record-no-game = Kein Spiel vorhanden
record-export-warning = Die Datei enthält alle verdeckten Karten, den Skat und die Entscheidungen.
record-export-consent = Verdeckte Informationen bewusst in die Datei schreiben
record-save-file = Datei speichern
record-open-file = Datei öffnen
record-title = Aufnahme — nur lesen
record-isolation = Die laufende Serie pausiert. Hier sind keine Spielzüge möglich; Kommentare gibt es nur auf Anfrage zu einer aufgenommenen Entscheidung.
record-identity = Spiel { $number } · Seed { $seed } · Erstellt mit { $version }
record-incomplete = Unvollständige Aufnahme: endet bei einer offenen Entscheidung.
record-all-pass = Eingepasst: kein Spielvertrag und keine Stiche.
record-finished = Abgeschlossen. Null kann vor dem zehnten Stich enden; Restkarten bleiben sichtbar, wenn aufgedeckt.
record-first = Anfang
record-previous = Zurück
record-next = Weiter
record-last = Ende
record-reveal = Alle verdeckten Karten und den Skat aufdecken
record-privileged = Vollständige Information — enthält damals unbekannte Karten; keine Schlussfolgerung aus Spielersicht.
record-hands = Restkarten an dieser Stelle
record-deal = Ursprünglich ausgeteilte Karten
record-bidding = Reizverlauf
record-tricks = Abgeschlossene Stiche an dieser Stelle
record-no-tricks = Noch keine abgeschlossenen Stiche.
record-trick = Stich { $number } · Ausspiel: { $leader } · Gewonnen: { $winner }
record-current-trick = Begonnener Stich
record-close = Aufnahme schließen
record-error-json = Ungültige JSON-Datei oder fehlerhafte Datenfelder. Bitte eine andere Datei wählen.
record-error-format = Diese Aufnahmeversion wird nicht unterstützt.
record-error-engine = Diese Regel- oder Austeilversion wird nicht unterstützt.
record-error-history = Ungültige Aufnahme: Spielverlauf, Karten oder Ergebnis stimmen nicht überein.
record-error-large = Aufnahme zu groß: höchstens 1 MiB und 512 Aktionen erlaubt.
record-error-missing = Datei oder Zielordner nicht gefunden. Bitte den Pfad prüfen.
record-error-exists = Der Pfad existiert bereits und wurde nicht verändert. Bitte einen neuen Dateinamen wählen.
record-error-io = Datei konnte nicht gelesen oder vollständig geschrieben werden. Pfad und Zugriffsrechte prüfen; nach Schreibfehler einen neuen Dateinamen wählen.
record-source = Spielauswahl
record-practice-start = Dieses Blatt üben
record-practice-help = Startet einen neuen Übungsversuch vor dem Reizen: dieselben Karten, Plätze, Regeln und Gegner. Die aufgenommenen Züge werden nicht nachgespielt; du entscheidest neu. Die Serie pausiert unverändert.
record-practice-unavailable = Während eines Übungsversuchs kann kein weiterer gestartet werden.
record-practice-error = Übung nicht möglich: Die Aufnahme ist ungültig oder wird nicht unterstützt.
practice-banner = ÜBUNG · Spiel { $number } der aufgenommenen Serie · Versuch { $attempt }
practice-isolation = Zählt nicht für die Spielliste, wird nicht gespeichert und ändert die Serie nicht.
practice-return = Zurück zur Serie
practice-restart = Neuer Versuch
practice-finished = Übungsspiel beendet. Oben zurück zur Serie oder einen neuen Versuch starten.
practice-not-scored = Übung: kein Eintrag in die Spielliste. Die Spielliste der Serie bleibt unverändert.
practice-limit = Höchstzahl an Versuchen erreicht. Zurück zur Serie und die Aufnahme erneut öffnen.
replay-coach-title = Frühere Entscheidung kommentieren
replay-coach-decision = Entscheidung
replay-coach-none-selected = Keine Entscheidung gewählt
replay-coach-option = Aktion { $number } · { $when } · { $action }
replay-coach-forced-option = { $label } (einzige Möglichkeit)
replay-coach-no-decisions = Diese Aufnahme enthält noch keine Entscheidung von dir. Es gibt nichts zu kommentieren.
replay-coach-perspective-historical = Sicht: damaliger Wissensstand. Nur, was du vor diesem Zug sehen konntest; verdeckte Karten werden geschätzt.
replay-coach-perspective-hindsight = RÜCKBLICK: alle Karten bekannt. Verglichen wird im tatsächlichen Blatt, mit Karten, die du damals nicht kanntest; dein Zug kann damals trotzdem richtig gewesen sein.
replay-coach-request = Kommentar anfordern
replay-coach-retry = Erneut berechnen
replay-coach-hindsight = Rückblick: mit allen Karten vergleichen
replay-coach-historical = Zurück zum damaligen Wissensstand
replay-coach-cancel = Berechnung abbrechen
replay-coach-computing = Kommentar wird berechnet …
replay-coach-idle = Noch nicht berechnet. Der Kommentar startet erst auf Anfrage.
godot-replay-question-offer = Passende Frage stellen
godot-replay-question-title = Frage zu diesem aufgezeichneten Zug
godot-replay-question-note = Beantwortet aus dem Tisch, den du vor diesem Zug sehen konntest, nicht aus dem Ergebnis. Diese Antwort wird nicht in deinem Lernverlauf gespeichert und in keiner Wertung und keinem Nenner gezählt, weil du den Ausgang des Zuges vielleicht schon kennst.
godot-replay-question-close = Frage schließen
replay-coach-before = Der Tisch vor deinem aufgenommenen Zug
replay-coach-alternative = Verglichen mit { $action } (Einschätzung: { $judgement }).
replay-coach-forced = Du hattest nur { $action }. Ohne Alternative gibt es keinen Vergleich.
replay-coach-fallback = Zu dieser Entscheidung passt keine geprüfte Lektion. Ich kann nur vergleichen, aber keinen sicheren Grund nennen.
replay-coach-provisional = Vorläufig: Die Analyse wurde nicht vollständig. Kleine Unterschiede entscheiden hier nichts.
replay-coach-basis-known = Berechnet im tatsächlichen Blatt dieser Aufnahme: alle Karten bekannt (Rückblick).
replay-coach-comment-historical = Kommentar aus damaliger Sicht: nur deine Karten und der öffentliche Verlauf bis zu diesem Zug.
replay-coach-comment-hindsight = Rückblick-Kommentar: berechnet mit allen Karten, auch den damals verdeckten.
record-reveal-note = Aufdecken ändert nur die Anzeige, nicht die Sicht des Kommentars.
replay-review-title = Rückblick
replay-review-request = Meine Entscheidungen auswerten
replay-review-running = Werte Entscheidung { $current } von { $eligible } aus …
replay-review-cancel = Auswertung abbrechen
replay-review-continue = Auswertung fortsetzen
replay-review-single-busy = Während ein Kommentar berechnet wird, startet keine Spielauswertung.
replay-review-incomplete = Diese Aufnahme endet vor dem Spielende. Eine Auswertung des ganzen Spiels ist nicht verfügbar; einzelne Kommentare schon.
replay-review-no-decisions = Diese Aufnahme enthält keine Entscheidung von dir. Es gibt nichts auszuwerten.
replay-review-cancelled = Abgebrochen: { $analysed } von { $eligible } Entscheidungen geprüft.
replay-review-time-limit = Zeitgrenze erreicht: { $analysed } von { $eligible } Entscheidungen geprüft.
replay-review-unavailable = { $count ->
    [one] Eine Entscheidung konnte ich nicht prüfen.
   *[other] { $count } Entscheidungen konnte ich nicht prüfen.
}
replay-review-show = Am Tisch zeigen
replay-review-partial = { $analysed } von { $eligible } Entscheidungen geprüft.
replay-review-single-game = Diese Aufnahme enthält den Stand der Serie nicht. Deine Entscheidungen werden deshalb wie im Einzelspiel beurteilt.

# Explicit guided Farbspiel dialogue (#131).
guided-start = Entscheidung gemeinsam durchdenken
guided-title = Gemeinsam durchdenken
guided-orient = Wer liegt im Stich gerade vorn?
guided-check = Wer spielt in diesem Stich nach dir noch?
guided-feed-role = Du spielst Gegenpartei. Dein Partner ist { $seat }. Du spielst als Letzter zu diesem Stich; niemand folgt dir.
guided-feed-attempt = Erwäge eine beliebige erlaubte Karte, um der Gegenpartei Augen zu geben. Sie darf auch deinen Partner überholen.
guided-rule-feed-early = Dein Partner führt mit einer höchsten Karte ihrer Bedienklasse: Außerhalb deiner Hand und der gespielten Karten bleibt keine höhere dieser Klasse. Der Alleinspieler folgt noch und kann eine solche Beikarte mit einem Trumpf stechen; der Stich ist nicht gesichert.
guided-feed-early-details = Schmierregel: Kandidaten und Reihenfolge
guided-feed-early-order = Easy vergleicht ALLE erlaubten Karten: zuerst Nichttrumpf, dann MEHR Augen, beim exakten Gleichstand die LETZTE in der erlaubten Reihenfolge, ohne Rangvergleich. Das ist eine Heuristik, keine Garantie für bestes Spiel oder den Spielgewinn.
guided-rule-feed = Dein Partner liegt gerade vorn und du spielst zuletzt. Easy betrachtet ALLE erlaubten Karten: zuerst Nichttrumpf, dann MEHR Augen; bei genau gleichem Schlüssel die LETZTE Karte in der erlaubten Kartenreihenfolge, ohne Rangvergleich. Eine Karte darf den Partner überholen. Das ist eine Faustregel, ohne Garantie für optimales Spiel, Spielgewinn oder späteres Ausspiel.
guided-null-role = Nullspiel: Du bist Alleinspieler. Es gibt keinen Trumpf; Buben bedienen ihre aufgedruckte Farbe. Rangfolge: 7, 8, 9, 10, Bube, Dame, König, Ass. Du spielst als Letzter zu diesem Stich; niemand folgt dir.
guided-null-no-winners = Keine legale Karte übernimmt diesen Stich; alle lassen den bisherigen Gewinner vorn.
guided-null-winners = Karten, die diesen Stich übernehmen: { $cards }. Auch sie bleiben spielbar.
guided-null-attempt = Welche legale Karte lässt die aktuell gewinnende Karte vorn? Eine Karte einer anderen Farbe kann diesen Stich nicht gewinnen.
guided-rule-null = Du bist Alleinspieler im Null und spielst zuletzt. Easy betrachtet nur die Karten, die den aktuellen Gewinner vorn lassen, und spielt davon die ranghöchste, verglichen innerhalb der eigenen Farbe jeder Karte; bei genau gleichem Rang die LETZTE dieser Karten in der erlaubten Kartenreihenfolge. Eine Karte einer anderen Farbe gewinnt die ausgespielte Farbe nie, egal wie hoch sie ist. Jede Karte, die den Stich nehmen würde, bleibt spielbar. Das ist eine Faustregel, ohne Garantie für optimales Spiel, Spielgewinn oder späteres Ausspiel, und sie sagt nichts darüber, wer ungesehene Karten hält.
guided-null-forced-attempt = Jede legale Karte nimmt diesen Stich. Welche Karte wählt Easy nach weniger Augen und niedrigerem Null-Rang?
guided-null-middle-forced-attempt = Jede legale Karte überholt zunächst das Ausspiel. Welche Karte wählt Easy nach weniger Augen und niedrigerem Null-Rang?
guided-rule-null-middle-forced = Keine legale Karte lässt das Ausspiel vorn. Easy wählt nach weniger Augen, dann niedrigerem Null-Rang; bei genau gleichem Wert die erste in der erlaubten Reihenfolge. Der letzte Gegenspieler kann dich noch überholen. Jede legale Karte bleibt spielbar; ungesehene Karten werden nicht zugeordnet.
guided-null-middle-forced-order = Easy wählt nach weniger Augen, dann niedrigerem Null-Rang; bei genau gleichem Wert die erste Karte in der erlaubten Reihenfolge.
guided-rule-null-forced = Du bist Alleinspieler im Null und spielst zuletzt. Keine legale Karte lässt den aktuellen Gewinner vorn, du musst diesen Stich also nehmen. Easy wählt dann nach weniger Augen, dann niedrigerem Null-Rang; bei genau gleichem Wert die erste in der erlaubten Kartenreihenfolge. Jede legale Karte bleibt spielbar und nimmt den Stich; das sagt nichts über ungesehene Karten.
guided-null-proves-void = Diese Karte beweist eine Fehlfarbe in der ausgespielten Farbe zu diesem Zeitpunkt. Im Null gibt es keinen Trumpf; Buben bedienen ihre aufgedruckte Farbe.
guided-under = Welche Karte lässt den Partner vorerst vorn?
guided-fallback-attempt = Keine erlaubte Karte bleibt unter dem Partner. Welche Karte wählt Easy nach Nichttrumpf, weniger Augen und niedrigerem Rang?
guided-rule-fallback = Keine erlaubte Karte bleibt unter dem Partner. Easy nimmt ersatzweise aus allen erlaubten Karten zuerst Nichttrumpf, dann weniger Augen und niedrigeren Rang; bei gleichem Schlüssel die erste Karte. Der Alleinspieler folgt noch. Das garantiert weder den Stich noch den Spielgewinn; jede erlaubte Karte bleibt spielbar.
guided-decline-attempt = Easy nimmt den Stich jetzt nicht, solange keine Übernahme Trumpf oder höchste Karte ihrer Farbe ist. Welche Karte bleibt unter dem Alleinspieler und wird nach Nichttrumpf, weniger Augen und niedrigerem Rang gewählt?
guided-rule-decline = Der Alleinspieler liegt vorn. Easy übernimmt nur mit Trumpf, einer höchsten Karte der ausgespielten Farbe oder in der letzten Position; hier qualifiziert sich keine überholende Karte. Easy wählt daher unter den Karten, die den Alleinspieler vorn lassen, zuerst Nichttrumpf, dann weniger Augen und niedrigeren Rang; bei gleichem Schlüssel die erste Karte. Das garantiert weder den Stich noch den Spielgewinn und sagt nichts über ungesehene Karten; jede erlaubte Karte bleibt spielbar.
guided-decline-last-attempt = Keine erlaubte Karte übernimmt den Stich. Welche Karte wählt Easy nach Nichttrumpf, weniger Augen und niedrigerem Rang?
guided-rule-decline-last = Du bist Alleinspieler und spielst zuletzt. Keine erlaubte Karte übernimmt den Stich. Easy wählt zuerst Nichttrumpf, dann weniger Augen und niedrigeren Rang; bei gleichem Schlüssel die erste Karte. Jede erlaubte Karte bleibt spielbar.
guided-decline-early-attempt = Easy übernimmt diesen Ausspiel-Stich nicht, solange keine Übernahme Trumpf oder höchste Karte ihrer Farbe ist. Noch ein Spieler bedient. Welche Karte übernimmt nicht und wird nach Nichttrumpf, weniger Augen und niedrigerem Rang gewählt?
guided-rule-decline-early = Du bist Alleinspieler und der Ausspieler eines Gegners liegt vorn. Noch ein Spieler bedient. Easy übernimmt früh nur mit Trumpf oder einer höchsten Karte der ausgespielten Farbe; hier qualifiziert sich keine überholende Karte. Easy behält daher eine nicht übernehmende Karte: zuerst Nichttrumpf, dann weniger Augen und niedrigeren Rang; bei gleichem Schlüssel die erste Karte. Das garantiert weder den Stich noch den Spielgewinn und sagt nichts über ungesehene Karten; jede erlaubte Karte bleibt spielbar.
guided-win = Welche Karte übernimmt diesen Stich?
guided-act = Spiele jetzt eine beliebige legale Karte auf dem Tisch.
guided-waiting = Beobachten wir den tatsächlichen Ausgang dieses Stichs.
guided-observe = Beweist diese Karte, dass die ausgespielte Klasse nicht bedient wurde?
guided-complete = Die tatsächliche Beobachtung
guided-unsupported = Für diese Phase oder diesen Regelzweig ist kein geführter Dialog geprüft. Spiele frei weiter.
guided-unsupported-card = Kartenspiel · { $game } · { $position }: Für diese Entscheidung ist kein geführter Dialog geprüft. Kehre zum Spiel zurück und wähle eine legale Karte frei.
guided-unsupported-lead = du spielst zum Stich aus
guided-unsupported-second = du spielst als Zweite oder Zweiter zum Stich
guided-unsupported-last = du spielst als Letzte oder Letzter zum Stich
guided-unsupported-revealed = Die Hand des Alleinspielers ist aufgedeckt.
guided-wrong = Das folgt hier nicht aus der sichtbaren Lage. Versuche es erneut oder decke die Regelantwort auf.
guided-retry = Noch einmal versuchen
guided-none = Niemand mehr
guided-rule-card = Der Regelspieler spielt { $card }.
guided-rule-under = Partner führt, ein Spieler folgt, kein Meister der Bedienklasse. Easy bleibt darunter: erst Nichttrumpf, weniger Augen, niedrigerer Rang; erste exakte Bindung. Das garantiert nicht, dass der Partner den Stich behält: Der Alleinspieler danach kann überstechen oder abstechen.
guided-under-ouvert = Die Hand des Alleinspielers liegt offen. Easys Regel prüft sie für diese Wahl nicht gesondert; prüfe selbst, welche Karten noch folgen können.
guided-rule-win = Du spielst zuletzt. Easy wählt unter den gewinnenden Karten zuerst Nichttrumpf, dann den niedrigeren Rang. Das garantiert keinen Spielgewinn.
guided-candidates = Kandidaten dieses Regelzweigs: { $cards }. Alle legalen Karten bleiben spielbar.
guided-early-attempt = Welche legale Karte liegt jetzt vor der ausgespielten Karte? Ein Spieler folgt noch.
guided-rule-early = Ein Spieler folgt noch. Easy wählt unter ALLEN aktuell gewinnenden Karten zuerst Nichttrumpf, dann den niedrigeren Rang; erste exakte Bindung. Die Bedingung gilt für Easys gewählte Karte, nicht für jede Kandidatenkarte. Weder der Stich noch die strategische Qualität sind garantiert. Jede legale Karte bleibt frei.
guided-early-trumpf = Easys gewählte Karte ist Trumpf. Im Grand sind nur die vier Buben Trumpf; ihre aufgedruckte Farbe wird nie bedient. Der verbleibende Spieler kann mit einem höheren Buben überstechen.
guided-early-master = Easys gewählte Karte ist Meister ihrer Bedienklasse: Höhere Karten sind bekannt oder auf deiner Hand. Der verbleibende Spieler kann trotzdem abstechen, wenn er die Seitenfarbe nicht bedienen muss. Im Grand sind nur die vier Buben Trumpf; ihre aufgedruckte Farbe wird nie bedient.
guided-memory = Kartenwissen aufklappen
guided-memory-hide = Kartenwissen einklappen
guided-memory-counts = Eingefrorenes Wissen: eigene Karten { $own }, gespielt { $played }, ungesehen { $unseen }.
guided-known-skat = Eigener bekannter Skat: { $count } Karten.
guided-unknown-skat = Der Skat ist unbekannt. Ungesehene Karten werden keinem Besitzer zugeordnet.
guided-trumpf = Trumpf außerhalb: { $count } (weder eigene Hand, gespielt noch eigener bekannter Skat).
guided-source = Stich { $trick }: { $seat } spielt { $card }.
guided-void-yes = Ja, nicht bedient
guided-void-no = Nein, bedient
guided-proves-void = Diese Karte beweist eine Fehlfarbe in der ausgespielten Bedienklasse zu diesem Zeitpunkt. Buben gehören im Farbspiel und im Grand zu Trumpf, nie zu ihrer aufgedruckten Farbe.
guided-only-card = Diese Karte wurde bedient und ist jetzt bekannt. Daraus folgt kein Besitzer einer anderen ungesehenen Karte.
guided-winner = Tatsächlicher Stichgewinner: { $seat }.
guided-unknown = Weiß ich nicht – zeige es mir
guided-reveal = Regelantwort bewusst aufdecken
guided-return = Dialog überspringen / frei weiterspielen
guided-figures = Vergleich separat anfordern
guided-model-title = Vergleich der ursprünglichen Entscheidung – getrennt von Easy
guided-budget = Spiel { $game }, Entscheidung nach { $actions } Aktionen. Rechenaufwand: { $samples } Verteilungen, { $nodes } Schritte je Aufgabe.
guided-model-unavailable = Für diese Entscheidung liegt kein verwendbarer Vergleich vor. Die Regelantwort braucht keine Schätzung.
guided-basis-own = Grundlage: eingefrorene eigene Sicht, kein späteres Kartenwissen.
guided-consider = Karte erwägen: { $card }
guided-bid-current = Aktuelles öffentliches Gebot: { $bid }.
guided-bid-current-none = Bisher wurde nichts gereizt.
guided-bid-orient = Hörst du das aktuelle Gebot (halten), oder musst du selbst einen Wert sagen?
guided-bid-holds = Ich höre: halten
guided-bid-asks = Ich sage einen Wert
guided-bid-threshold-hold = Du entscheidest, ob du { $value } hältst. Reicht Easys Obergrenze für deine eigenen zehn Karten bis { $value }?
guided-bid-threshold-ask = Der nächste Reizwert ist { $value }. Reicht Easys Obergrenze für deine eigenen zehn Karten bis { $value }?
guided-bid-threshold-none = Über { $bid } gibt es keinen Reizwert mehr. Kann Easys Regel noch reizen?
guided-bid-within-yes = Ja, innerhalb der Obergrenze
guided-bid-within-no = Nein, über der Obergrenze
guided-bid-rule = Easys Regel: { $action }.
guided-bid-game = Kandidat aus deinen eigenen zehn Karten: { $game }, Obergrenze { $ceiling }.
guided-bid-weak = Kein Spiel erreicht die Schwellen der Regel: Obergrenze 0, Easy passt.
guided-bid-branch-suit = Farbspiel: stärkste Farbe nach Easys Stärkezählung; Wert = Grundwert × (Spitzen + 1).
guided-bid-branch-grand = Grand: mindestens zwei Buben und genug Stärke; Wert = 24 × (Spitzen + 1).
guided-bid-branch-null = Null: höchstens eine unsichere Farbe; fester Wert 23.
guided-bid-within = Wert der Entscheidung { $value } ≤ Obergrenze { $ceiling }.
guided-bid-above = Wert der Entscheidung { $value } > Obergrenze { $ceiling }.
guided-bid-no-value = Es gibt keinen höheren Reizwert; nur Passen ist möglich.
guided-bid-caveat = Die Obergrenze ist eine bedingte Faustregel aus deinen eigenen zehn Karten, kein garantierter Spielwert und kein Gewinnversprechen. Spitzen zählen nur aus deiner Hand; auf fehlende aus dem verdeckten Skat ist kein Verlass.
guided-bid-act = Wähle jetzt eine beliebige legale Reizaktion.
guided-pre-orient-pickup = Skataufnahme: Aus welchem Zweig baut Easys Regel den Kandidaten für deine eigenen zehn Karten?
guided-pre-orient-discard = Drücken: Aus welchem Zweig baut Easys Regel den Kandidaten für deine zwölf Karten?
guided-pre-grand = Grand (mindestens zwei Buben, Stärke ab 70)
guided-pre-suit = Farbspiel (stärkste Farbe ab Stärke 60)
guided-pre-null = Null (höchstens eine unsichere Farbe)
guided-pre-weak = Keine Schwelle erreicht
guided-pre-threshold-pickup = Kandidat: { $game }. Erreicht Easys Stärkezählung für deine zehn Karten die Hand-Schwelle { $threshold }?
guided-pre-hand-yes = Ja: Hand
guided-pre-hand-no = Nein: Skat aufnehmen
guided-pre-threshold-discard = Kandidat: { $game }. Nenne eine Karte, die Easy als eine der beiden zuerst drückt.
guided-pre-consider = Zum Drücken erwägen: { $card }
guided-pre-game = Kandidat: { $game }.
guided-pre-branch-grand = Zweig Grand: mindestens zwei Buben und Grand-Stärke ab 70.
guided-pre-branch-suit = Zweig Farbspiel: die stärkste Farbe erreicht Stärke 60.
guided-pre-branch-null = Zweig Null: keine Farbe erreicht 60, höchstens eine unsichere Null-Farbe.
guided-pre-branch-weak = Kein Zweig erreicht seine Schwelle: Easy rechnet mit der stärksten Farbe weiter.
guided-pre-strength-hand = Stärke { $strength } ≥ Hand-Schwelle { $threshold }: Easy spielt Hand.
guided-pre-strength-pickup = Stärke { $strength } < Hand-Schwelle { $threshold }: Easy nimmt den Skat auf.
guided-pre-strength-null = Im Null zählt die Regel keine Stärke (0): Easy nimmt den Skat immer auf.
guided-pre-strength-count = Stärkezählung: Trumpf-Buben 14 ({ $highest }-Bube 18), Trumpf-Ass und -Zehn 11, übrige Trümpfe 8; Seiten-Ass 10; Seiten-Zehn 6 mit Ass oder zwei weiteren Karten, sonst 1; leere Seitenfarbe 3 (nicht im Grand).
guided-pre-keeps = Easy behält Trümpfe, Asse und vom Ass gestützte Zehnen; sonst gehen kurze Farben und lose Zehnen zuerst.
guided-pre-keeps-null = Im Null drückt Easy die höchsten Karten zuerst.
guided-pre-keep-side = { $card }: Beikarte, Farblänge { $length }.
guided-pre-keep-null = { $card }: hohe Null-Karte.
guided-pre-keep-trumpf = { $card }: Trumpf, nur weil nichts Schwächeres übrig ist.
guided-pre-keep-ass = { $card }: Ass, nur weil nichts Schwächeres übrig ist.
guided-pre-keep-ten = { $card }: gestützte Zehn, nur weil nichts Schwächeres übrig ist.
guided-pre-tie = Gleich bewertet und ebenfalls richtig: { $cards }.
guided-pre-fallback = Easys gewünschte Aktion ist hier nicht legal; gezeigt ist die erste legale Aktion.
guided-pre-caveat-pickup = Bedingte Faustregel aus deinen eigenen zehn Karten, kein Gewinnversprechen; der verdeckte Skat bleibt unbekannt.
guided-pre-caveat-discard = Bedingte Faustregel; die gedrückten Augen zählen für dich. Kein Gewinnversprechen.
guided-pre-act-pickup = Wähle jetzt frei: Hand oder Skat aufnehmen.
guided-pre-act-discard = Wähle jetzt beliebige zwei Karten zum Drücken.
guided-unsupported-kontra = Für diese Kontra/Re-Lage ist kein geführter Dialog geprüft. Spiele frei weiter.
guided-unsupported-kontra-ouvert-round = Ouvert-Kontrarunde vor dem Aufdecken: kein geführter Dialog. Wähle frei Kontra oder Kein Kontra.
guided-unsupported-kontra-ouvert = Kontra und Re in einem Null-Ouvert-Spiel: kein geführter Dialog. Spiele frei weiter.
guided-kontra-public-kontra = Öffentlich: { $game }, bisher kein Kontra (Faktor ×1). Du verteidigst und darfst vor deiner ersten Karte Kontra sagen.
guided-kontra-public-re = Öffentlich: { $game }, ein Gegenspieler hat Kontra gesagt (Faktor ×2). Als Alleinspieler antwortest du jetzt: Re oder Kein Re.
guided-kontra-orient-kontra = Wenn du Kontra sagst: mit welchem Faktor werden die notierten Spielpunkte multipliziert?
guided-kontra-orient-re = Wenn du mit Re antwortest: mit welchem Faktor werden die notierten Spielpunkte multipliziert?
guided-kontra-factor-button = ×{ $factor }
guided-kontra-threshold-kontra = Faktor ×{ $factor }. Easy sagt Kontra mit mindestens { $threshold } Trumpf auf der eigenen Hand. Hast du mindestens { $threshold } Trumpf?
guided-kontra-threshold-re = Faktor ×{ $factor }. Easy sagt Re ab Stärke { $threshold } für die eigenen Karten (nach Skataufnahme mit den gedrückten Karten). Erreicht deine Stärke { $threshold }?
guided-kontra-threshold-kontra-grand = Faktor ×{ $factor }. Im Grand sind nur die vier Buben Trumpf. Easy sagt Kontra mit mindestens { $threshold } Trumpf auf der eigenen Hand. Hast du mindestens { $threshold } Trumpf?
guided-kontra-threshold-re-grand = Faktor ×{ $factor }. Im Grand sind nur die vier Buben Trumpf. Easy sagt Re ab Stärke { $threshold } für die eigenen Karten (nach Skataufnahme mit den gedrückten Karten). Erreicht deine Stärke { $threshold }?
guided-kontra-threshold-kontra-null = Faktor ×{ $factor }. Im Null gibt es keinen Trumpf. Easys Kontra-Regel zählt die Trümpfe auf der eigenen Hand. Liefert diese Regel eine Einschätzung eines Nullspiels?
guided-kontra-threshold-re-null = Faktor ×{ $factor }. Im Null gibt es keinen Trumpf. Easys Re-Regel vergleicht eine Stärke aus Trümpfen, Assen und Zehnen. Liefert diese Regel eine Einschätzung eines Nullspiels?
guided-kontra-applies-yes = Ja, die Regel greift im Null
guided-kontra-applies-no = Nein, die Regel greift im Null nicht
guided-kontra-yes = Ja, die Bedingung ist erfüllt
guided-kontra-no = Nein, die Bedingung ist nicht erfüllt
guided-kontra-act-kontra = Wähle jetzt frei: Kontra oder eine beliebige legale Karte. Eine Karte zu spielen heißt kein Kontra; nach deiner ersten Karte wird Kontra nicht mehr angeboten.
guided-kontra-act-re = Wähle jetzt frei: Re oder Kein Re.
guided-kontra-count-kontra-yes = Trumpf auf deiner Hand: { $count } ≥ { $threshold }: Easy sagt Kontra.
guided-kontra-count-kontra-no = Trumpf auf deiner Hand: { $count } < { $threshold }: Easy sagt kein Kontra und spielt eine Karte.
guided-kontra-card = Easys gewöhnliche Kartenregel spielt { $card }; diese Lektion erklärt nur die Kontra-Bedingung, nicht diese Karte.
guided-kontra-count-re-yes = Stärke { $count } ≥ Re-Schwelle { $threshold }: Easy sagt Re.
guided-kontra-count-re-no = Stärke { $count } < Re-Schwelle { $threshold }: Easy sagt Kein Re.
guided-kontra-count-kontra-grand = Trumpf auf deiner Hand: { $count } der vier Buben < { $threshold }: Im Grand ist Easys Kontra-Bedingung nie erfüllt, also sagt Easy kein Kontra und spielt eine Karte.
guided-kontra-count-kontra-null = Im Null gibt es keinen Trumpf, Easys Trumpfzählung liefert also keine Einschätzung: Easy sagt kein Kontra und spielt eine Karte.
guided-kontra-count-re-null = Im Null gibt es keinen Trumpf und Easys Stärke hat keinen Nullwert, die Re-Bedingung ist also nie erfüllt: Easy sagt Kein Re.
guided-kontra-ouvert-view = Im Ouvert-Spiel wird die Hand des Alleinspielers für die Verteidiger offengelegt. Easys Regel unten nutzt diese Offenlegung nicht: Sie verwendet nur die hier genannten Karten und öffentlichen Fakten, darüber hinaus wird nichts geschlossen.
guided-kontra-fact-factor = Kontra verdoppelt und Re vervierfacht die notierten Spielpunkte; beides ändert nicht, ob das Gebot erreicht wird.
guided-kontra-caveat-kontra = Fünf Trumpf sind Easys Faustregel, kein Beweis für eine gewinnende Verteidigung; der Ausgang des Spiels bleibt offen.
guided-kontra-caveat-re = Die Stärke ist Easys heuristische Punktzahl, keine Wahrscheinlichkeit und keine Skatregel; der Ausgang des Spiels bleibt offen.
guided-kontra-caveat-kontra-grand = Dass Easy im Grand nie Kontra sagt, ist eine Grenze seiner Faustregel, keine Skatregel: Kontra bleibt erlaubt, und der Ausgang des Spiels bleibt offen.
guided-kontra-caveat-null = Diese Faustregel liefert keine nullspezifische Einschätzung. Das ist ihre Grenze, keine Skatregel: Kontra und Re bleiben erlaubt, und der Ausgang des Spiels bleibt offen.
guided-kontra-waiting = Beobachten wir den tatsächlichen nächsten öffentlichen Schritt.
guided-kontra-complete = Der tatsächliche nächste Schritt
guided-kontra-reply-re = { $seat } antwortet mit Re: der Faktor ist jetzt ×{ $factor }.
guided-kontra-reply-kein-re = { $seat } antwortet mit Kein Re: der Faktor bleibt ×{ $factor }.
guided-kontra-resumed = Das Kartenspiel geht weiter: { $seat } spielt { $card }. Faktor ×{ $factor }.
guided-kontra-declined = Du hast { $card } in Stich { $trick } gespielt: kein Kontra, der Faktor bleibt ×{ $factor }. Kontra wird dir in diesem Spiel nicht mehr angeboten.
guided-ann-public-hand = Öffentlich: Gebot { $bid }, Hand – der Skat bleibt unbekannt.
guided-ann-public-pickup = Öffentlich: Gebot { $bid }, Skat aufgenommen – deine zwei gedrückten Karten kennst du.
guided-ann-orient = Ansage: Aus welchem Zweig kommt Easys bevorzugtes Spiel für deine Karten (bei aufgenommenem Skat mit deinen gedrückten Karten)?
guided-ann-threshold = Bevorzugt: { $game }. Erreicht sein einfacher Spielwert (Spitzen aus deinen bekannten Karten, bei Hand plus Hand) das Gebot { $bid }?
guided-ann-fits-yes = Ja: der Wert reicht
guided-ann-fits-no = Nein: der Wert reicht nicht
guided-ann-act = Wähle jetzt frei eine beliebige legale Ansage.
guided-ann-preferred = Bevorzugtes Spiel: { $game }.
guided-ann-skat-hand = Hand: Der Skat bleibt unbekannt und zählt nicht mit.
guided-ann-skat-known = Mitgezählt: deine gedrückten Karten { $cards }.
guided-ann-fits = Einfacher Wert { $value } ≥ Gebot { $bid }: Easy sagt das bevorzugte Spiel an.
guided-ann-short = Einfacher Wert { $value } < Gebot { $bid }: das bevorzugte Spiel reicht nicht.
guided-ann-candidates = Farbspiele und Grand, deren Wert das Gebot erreicht: { $games }.
guided-ann-candidate = { $game } { $value } (Stärke { $strength })
guided-ann-strongest = Easy nimmt davon das stärkste: { $game }.
guided-ann-tie = Gleich stark: { $games }. Easy nimmt das spätere in der Reihenfolge { $order }: { $game }.
guided-ann-no-fit = Keiner von Easys Kandidaten erreicht mit dem einfachen Wert deiner bekannten Karten das Gebot { $bid }: Easy sagt ersatzweise Grand an. Der tatsächliche Spielwert steht damit noch nicht fest, also auch nicht, ob das Spiel überreizt ist: Spitzen im unbekannten Skat und erreichte Stufen wie Schneider können ihn erhöhen.
guided-ann-ouvert = Null ohne unsichere Farbe in deinen zehn Karten: Easy spielt ouvert.
guided-ann-null-plain = Null mit { $count ->
        [one] einer unsicheren Farbe
       *[other] { $count } unsicheren Farben
    } in deinen zehn Karten: Easy spielt einfachen Null.
guided-ann-plain = Null ouvert ist hier nicht wählbar; gezeigt ist der einfache Null.
guided-ann-caveat = Bedingte Faustregel von Easy aus deinen bekannten Karten und dem öffentlichen Gebot, kein Gewinnversprechen und keine Bewertung der Ansage.
# Lernverlauf (M8-Grundlage, D-70)
learning-open = Mein Skat …
learning-title = Mein Skat
learning-memory-only = Nicht gespeichert: Es steht kein Datenordner zur Verfügung, daher gilt dieser Verlauf nur bis zum Schließen.
learning-file = Lokal gespeichert in: { $path }
learning-retention = Bleibt auf diesem Computer über Neustarts erhalten, bis du ihn zurücksetzt. Enthält Zählereignisse und begrenzte Belege zu Katalog- und Live-Abstich-Antworten, keine vollständigen Verteilungen oder Aufzeichnungen.
learning-damaged-kept = Die Datei { $path } bleibt unverändert. Neue Ereignisse gelten nur bis zum Schließen und werden nicht gespeichert, damit nichts in der Datei überschrieben wird.
learning-set-aside = Beschädigte Datei umbenennen und neuen Verlauf beginnen
learning-set-aside-done = Die bisherige Datei wurde als { $path } aufbewahrt.
learning-save-failed = Der Lernverlauf konnte nicht gespeichert werden: { $reason }
learning-error-invalid = Die Datei des Lernverlaufs ist beschädigt oder widersprüchlich.
learning-error-format = Die Datei des Lernverlaufs hat eine nicht unterstützte Formatversion (vielleicht von einer neueren Version).
learning-error-large = Die Datei des Lernverlaufs ist zu groß.
learning-error-io = Die Datei des Lernverlaufs konnte nicht gelesen oder geschrieben werden. Prüfe Ordner und Berechtigungen.
learning-descriptive = Zählungen des Beobachteten – kein Maß für Können oder Verständnis.
learning-empty = Noch keine Zählfragen beobachtet. Schalte die Zählfragen in den Einstellungen ein oder öffne das Zähltraining im Menü Spiel; diese Übersicht füllt sich, wenn du antwortest, Hilfe anforderst oder überspringst.
learning-limited = Bisher erst { $count } Frage(n) beobachtet – zu wenige für irgendeine Schlussfolgerung.
learning-observed = { $count } Fragen in { $attempts } Spielen oder Versuchen beobachtet.
learning-full = Der Lernverlauf ist voll; neue Ereignisse werden nicht aufgezeichnet. Setze ihn zurück, um wieder aufzuzeichnen.
learning-col-topic = Thema
learning-col-context = Wo
learning-col-opportunities = Gefragt
learning-col-answers = Antworten (exakt)
learning-col-unaided = Ohne Hilfe (exakt)
learning-col-help = Hilfe gezeigt
learning-col-skips = Übersprungen
learning-of-exact = { $count } ({ $exact })
learning-legend = Jede Spalte zählt ihr eigenes Ereignis. Antworten mit sichtbarer oder angeforderter Hilfe zählen nie als „ohne Hilfe“. Übungsversuche, Wiederholungen desselben Spiels und das Zähltraining mit festen Stellungen stehen getrennt von Serienspielen; keine dieser Zeilen ist eine neue, unbekannte Aufgabe.
learning-topic-trumpf = Resttrümpfe
learning-topic-voids = Nachgewiesene Fehlfarben
learning-topic-augen = Gewonnene Augen
learning-topic-played = Gespielte Karten
learning-context-series = Serie
learning-context-practice = Übung
learning-context-retry = Übungswiederholung
learning-reset = Lernverlauf zurücksetzen …
learning-reset-confirm = Den gesamten Lernverlauf endgültig löschen? Spiele, Aufnahmen und Punkte bleiben unberührt.
learning-reset-yes = Verlauf löschen
learning-reset-no = Abbrechen
learning-close = Schließen
godot-learning-locked = Eine zweite Instanz von Grand-Coach läuft bereits. Dieses Fenster speichert keinen Lernverlauf.

# Focused counting training (D-71)
training-open = Training …
training-title = TRAINING
training-banner = ZÄHLTRAINING · { $topic } · Stellung { $position } von { $count } · Durchgang { $presentation }
training-isolation = Außerhalb der Partie: Deine laufende Partie wartet unverändert. Nichts hier zählt für die Spielliste oder wird als Spiel gespeichert.
training-return = Zurück zur Partie
training-intro = Wähle ein Thema und spiele die Karte, die du für richtig hältst.
training-start-trumpf = Resttrümpfe üben
training-start-voids = Nachgewiesene Fehlfarben üben
training-note-trumpf = Farbspiel und Grand. Null hat keine Trümpfe und kommt hier nicht vor.
training-note-voids = Nur öffentlich belegt: wer eine ausgespielte Gruppe nicht bedient hat.
training-practice-only = Jede Stellung ist eine feste Übungsstellung. Wiederholungen sind Übung, keine neue Aufgabe und kein Nachweis von Können. Antworten, Hilfe und Überspringen kommen in den Lernverlauf.
training-topic = Thema:
training-question = Frage
training-result = Ergebnis
training-was-assisted = Hilfe war in diesem Durchgang sichtbar; er zählt als unterstützt.
training-retry = Noch einmal
training-next = Nächste Stellung
training-fixture-note = Feste Übungsstellung, Version { $version }. Der Lernverlauf speichert nur Stellung, Version und deine Ereignisse, keine Karten.
training-seat-you-declarer = { $seat } (du, Alleinspieler)
training-seat-you = { $seat } (du)
training-seat-declarer = { $seat } (Alleinspieler)
training-void-seats = Öffentlich nachgewiesen bei: { $seats }
training-contract = Spiel: { $game } · gereizt bis { $bid } · Alleinspieler: { $declarer }
training-role-declarer = Du sitzt in { $seat } und bist Alleinspieler.
training-role-defender = Du sitzt in { $seat } und spielst mit deinem Partner gegen den Alleinspieler in { $declarer }.
training-tricks = Bisherige Stiche
training-trick = Stich { $number }: { $leader } spielt aus, { $winner } gewinnt.
training-table = Auf dem Tisch
training-you-lead = Noch leer – du spielst aus.
training-your-turn = Du bist am Zug. Zähle, bevor du eine Karte wählst.
training-hand = Deine Hand
training-discard = Dein eigenes Drücken (dir bekannt)
training-skat-unknown = Den Skat kennst du nicht.
godot-focus-skat-own = Dein Drück: { $cards }
learning-context-training = Zähltraining
learning-context-training-repeat = Zähltraining, Wiederholung
learning-responses-title = Antworten nach beobachtetem Ergebnis
learning-col-exact = Exakt
learning-col-too-high = Zu hoch
learning-col-too-low = Zu niedrig
learning-col-unrecorded = Falsch, Wert nicht gespeichert
learning-col-skipped = Übersprungen
learning-split = { $unaided } + { $assisted }
learning-responses-legend = Jede Zelle: ohne Hilfe + mit Hilfe. „Zu hoch“ und „zu niedrig“ vergleichen deine Antwort nur mit der exakten Zahl, die mit ihr gespeichert wurde; Antworten aus früheren Versionen haben keine gespeichert, eine falsche steht daher unter „Wert nicht gespeichert“ und ihre Abweichung bleibt unbekannt. Diese Kategorien beschreiben die gegebene Antwort, nicht warum du sie gegeben hast, und sagen nichts über Können oder Spiel.
learning-compare-title = Frühere und letzte Antworten
learning-compare-sparse = { $topic }: { $count } beantwortet oder übersprungen – ein Vergleich braucht mindestens { $needed }.
learning-col-window = Antworten
learning-col-attempts = Versuche
learning-window-earlier = Früher: Nr. { $first }–{ $last }
learning-window-recent = Zuletzt: Nr. { $first }–{ $last }
learning-attempt-range = #{ $low }–#{ $high }
learning-compare-legend = Je Thema stehen die { $window } Antworten oder Überspringen vor den letzten { $window } neben den letzten { $window }, nummeriert in der Reihenfolge des Speicherns. Gemischte Orte und Hilfe werden gezeigt, nicht herausgerechnet: Ein Unterschied zwischen den Fenstern ist kein Trend, Fortschritt oder Übertrag auf neue Spiele.
learning-provenance-title = Mit jeder Frage gespeicherte Frageregeln
learning-provenance-lesson = { $family } (Version { $version }): { $count } gefragt
learning-provenance-unversioned = Gespeichert, bevor Versionen erfasst wurden: { $count } gefragt (Version unbekannt)
learning-family-quiz = Zählfragen im Spiel
learning-family-focused = Gezieltes Zählen im Spiel
learning-family-training = Zähltraining
learning-strategic-separate = Dieser Abschnitt beschreibt nur Zählantworten. Mechanismus-Antworten und ausgewählte überprüfte Spielzüge stehen getrennt.

## Opponent figures (D-72): names of both pools, shown in their language

figure-de-anna = Anna
figure-de-sabine = Sabine
figure-de-monika = Monika
figure-de-annemarie = Annemarie
figure-de-adelheid = Adelheid
figure-de-hildegard = Hildegard
figure-de-thomas = Thomas
figure-de-michael = Michael
figure-de-peter = Peter
figure-de-stefan = Stefan
figure-de-kunibert = Kunibert
figure-de-friedrich-wilhelm = Friedrich-Wilhelm
figure-en-emma = Emma
figure-en-sarah = Sarah
figure-en-linda = Linda
figure-en-elizabeth = Elizabeth
figure-en-ethel = Ethel
figure-en-mildred = Mildred
figure-en-james = James
figure-en-david = David
figure-en-tom = Tom
figure-en-oliver = Oliver
figure-en-archibald = Archibald
figure-en-bartholomew = Bartholomew

## Table layout and concealed Augen (issue #134)

opponent-strength = Spielstärke: { $level }
opponent-mode = Modus: { $mode }
opponent-portrait = Karikatur von { $player }
augen-title = Augen
augen-reveal = Augen zeigen (gedrückt halten)
augen-hidden = Verdeckt. Zum Ansehen die Schaltfläche gedrückt halten; Loslassen verdeckt sofort.
augen-none = Noch kein Stich abgeschlossen.
augen-declarer = Alleinspieler { $player }: { $augen }
augen-defence = Gegenpartei { $player }: { $augen }
augen-player = { $player }: { $augen }
augen-skat-excluded = Nur abgeschlossene Stiche; der Skat zählt nicht mit.

focus-trumpf = Fokus: Verbleibende Trümpfe
focus-void = Fokus: Nachgewiesene Fehlfarben
focus-side = Fokus: Abstich einer vollen Nebenkarte
focus-partner = Fokus: Übernehmen durch den Partner
focus-position = Stellung { $number } von { $count }
focus-unseen = Bisher in diesem App-Verlauf nicht gezeigt. Eine Antwort ohne Hilfe kann als erstmalige unbeeinflusste Antwort erfasst werden.
focus-practice = Übung. Diese Präsentation erhält keine Gutschrift als erstmalige unbeeinflusste Antwort.
godot-practise-theme = Dieses Thema üben
godot-practise-theme-named = Üben: { $theme }
focus-limits = Der Verlauf kennt nur Expositionen in dieser App-Datei. Zurücksetzen, fehlender oder unlesbarer Verlauf beweisen keine Neuheit. Daraus folgt kein Nachweis von Lernerfolg oder Transfer am Tisch.
focus-topics = Zur Themenwahl
focus-leader = { $seat } hat ausgespielt; die Karten liegen in Spielreihenfolge.
focus-question-abstich = Angenommen, du spielst die legale Karte { $card }: Ist ein Abstich dieser vollen Nebenkarte durch einen später spielenden Gegner möglich, sicher oder nicht vorhanden?
focus-question-overtake = Angenommen, du spielst die legale Karte { $card }: Kann dein später spielender Partner den Alleinspieler in diesem Stich übernehmen – möglich, sicher oder nicht vorhanden?
focus-judgement-note = Beurteile nur diesen Mechanismus. Die Frage empfiehlt keine Karte. „Möglich“ gilt für manche, „sicher“ für alle mit deiner Sicht vereinbaren Verteilungen. Andere legale Karten bleiben erlaubt.
focus-possible = Möglich, aber nicht sicher
focus-certain = Sicher
focus-absent = Dieser Mechanismus ist nicht vorhanden
focus-count = Exakte Anzahl
focus-correct = Die Antwort auf diese Frage stimmt.
focus-incorrect = Die Antwort auf diese Frage stimmt nicht mit der begrenzten Analyse überein.
focus-skipped = Übersprungen; die Rückmeldung ist jetzt sichtbar.
godot-focus-observe-title = Welche Beobachtung stützt deine Antwort?
godot-focus-observe-note = Freiwillig. Deine Antwort ist bereits gespeichert und bleibt unverändert; eine Beobachtung zu nennen oder zu überspringen ändert sie nicht. Hilfe zeigt die Rückmeldung; die Beobachtung gilt dann als unterstützt.
godot-focus-observe-card = Karte { $card } auf dem Tisch
godot-focus-observe-skat-card = Karte { $card } in deinem Skat
godot-focus-observe-hand = Meine eigene Hand
godot-focus-observe-trumpf = Die Zahl der noch nicht gesehenen Trumpf
godot-focus-observe-seats = Die Reihenfolge der Plätze im Stich
godot-focus-observed = Genannte Beobachtung: { $choice }.
godot-focus-observed-supported = Die Analyse hinter der Rückmeldung nennt diese Beobachtung unter ihren Belegen.
godot-focus-observed-other = Die Analyse hinter der Rückmeldung nennt diese Beobachtung nicht; dort sind andere genannt.
godot-focus-observation-skipped = Beobachtung übersprungen.
godot-learning-observations = Beobachtungsantworten (Katalog): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-live-observations = Beobachtungsantworten (Abstich-Frage im Spiel): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-overtake-observations = Beobachtungsantworten (Frage zum Übernehmen durch den Partner im Spiel): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
focus-unscored = Ohne Bewertung: übersprungen oder Analyse nicht ausreichend.
focus-unavailable = Stellung oder Verlauf nicht verfügbar; keine verlässliche Bewertung oder Neuheitsgutschrift.
focus-abstich-evidence = { $seat } kann nur abstechen, wenn dort keine Karte von { $suit } und mindestens ein Trumpf liegt. Ungesehen sind { $cards } Karten dieser Farbe und { $trumps } Trümpfe; ihr Besitzer ist nicht bekannt.
focus-abstich-certain-evidence = In jeder mit deiner Sicht vereinbaren Verteilung hat { $seat } keine Karte von { $suit } und mindestens einen Trumpf, kann also abstechen. Ungesehen sind { $cards } Karten dieser Farbe und { $trumps } Trümpfe; das folgt aus dem Zählen, nicht aus Wissen, wer was hält.
focus-overtake-evidence = Partner in { $seat }: { $cards } ungesehene höhere Karten der angespielten Gruppe kommen infrage. { $trumping }
focus-trumping-possible = Auch ein Abstich bei fehlender Bedienfarbe ist mit der Sicht vereinbar.
focus-no-trumping = Ein zusätzlicher Weg über Abstich ist hier nicht nachgewiesen.
focus-boundary-note = Ein fehlender Mechanismus bedeutet weder sicher noch optimal. Eine Möglichkeit sagt nicht voraus, welche Karten tatsächlich liegen oder gespielt werden.
focus-hand-structure = Fokus: Eigene Trümpfe und Spitzen
focus-game-value = Fokus: Spielwert gegen das Reizen
focus-next-lead = Fokus: Wer als Nächstes ausspielt und wo der Alleinspieler spielt
godot-focus-question-next-lead = Angenommen, du spielst die legale Karte { $card } als letzte Karte dieses Stichs: Welcher Platz spielt den nächsten Stich aus, und an welcher Stelle (erste, zweite oder dritte) spielt der Alleinspieler dann?
godot-focus-next-lead-choice = { $seat } spielt aus; der Alleinspieler spielt { $position }
godot-focus-next-lead-first = als Erster
godot-focus-next-lead-second = als Zweiter
godot-focus-next-lead-third = als Dritter
godot-focus-next-lead-result = { $seat } spielt den nächsten Stich aus; der Alleinspieler ({ $declarer }) spielt dann { $position }.
godot-focus-next-lead-note = Das folgt allein aus dem Stich und der Sitzordnung. Es sagt nichts darüber, ob Stechen oder Abgeben des Anspiels besser ist; jede andere legale Karte bleibt gültig.
godot-focus-next-lead-prompt-note = Gefragt sind nur die Plätze. Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
focus-null-overtaking = Fokus: Kann ein späterer Gegenspieler den Null-Stich noch nehmen?
godot-focus-question-null-overtake = Angenommen, du spielst als Null-Alleinspieler die legale Karte { $card } und sie gewinnt den Stich bisher: Kann ein Gegenspieler, der später in diesem Stich spielt, ihn noch nehmen – möglich, sicher oder ausgeschlossen?
godot-focus-null-overtake-prompt-note = „Möglich“ heißt: manche, „sicher“: alle mit deiner Sicht vereinbaren Verteilungen der verdeckten Karten. Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-focus-null-overtake-possible = Möglich: in manchen Verteilungen kann ein späterer Gegenspieler den Stich nehmen
godot-focus-null-overtake-certain = Sicher: in jeder Verteilung kann ein späterer Gegenspieler den Stich nehmen
godot-focus-null-overtake-absent = Ausgeschlossen: in keiner Verteilung kann ein späterer Gegenspieler den Stich nehmen
godot-focus-null-overtake-evidence = Ungesehene höhere Karten der angespielten Farbe: { $unseen }; davon könnte ein späterer Gegenspieler { $cards } halten.
godot-focus-null-overtake-note = Das sagt nur, ob ein späterer Gegenspieler den Stich nehmen kann, nicht ob er es tut und nicht, welche Karte die beste ist. Jede andere legale Karte bleibt gültig.
focus-druecken = Fokus: Was ein Drücken festlegt
godot-focus-druecken-seat = Du bist { $seat }. Du hast das Reizen gewonnen und den Skat aufgenommen; es ist noch keine Karte gedrückt.
godot-focus-question-druecken-augen = Angenommen, du spielst { $game } und drückst { $cards } in den Skat: Wie viele Augen liegen im Skat?
godot-focus-question-druecken-open = Angenommen, du spielst { $game } und drückst { $cards } in den Skat: In wie vielen Beifarben von { $game } bleibt unter deinen zehn Karten keine Karte? Buben und die Trumpffarbe zählen als Trumpf, nicht als Beifarbe.
godot-focus-druecken-note = Gefragt ist nur diese Tatsache. Die Frage empfiehlt weder ein Drücken noch ein Spiel; jedes andere legale Drücken bleibt gültig.
godot-focus-why-druecken-augen = Die beiden Karten haben { $augen } Augen; sie zählen am Ende für den Alleinspieler, egal was im Spiel geschieht.
godot-focus-why-druecken-none = Nach dem Drücken hat jede Beifarbe von { $game } noch eine Karte.
godot-focus-why-druecken-open = Nach dem Drücken haben diese Beifarben von { $game } keine Karte: { $suits }.
focus-augen-balance = Fokus: Augenbilanz nach dem letzten Stichplatz
godot-focus-question-balance-61 = Angenommen, du spielst { $card }: Wie viele Augen fehlen dem Alleinspieler danach noch bis 61? Gezählt werden die Augen der bisherigen Stiche, dieses Stichs und deines gedrückten Skats.
godot-focus-question-balance-60 = Angenommen, du spielst { $card }: Wie viele Augen fehlen den Gegenspielern danach noch bis 60? Gezählt werden nur die Augen der bisherigen Stiche und dieses Stichs; der Skat zählt für Gegenspieler nicht, weil du ihn nicht kennst.
godot-focus-question-balance-31 = Angenommen, du spielst { $card }: Wie viele Augen fehlen den Gegenspielern danach noch bis 31? Gezählt werden nur die Augen der bisherigen Stiche und dieses Stichs; der Skat zählt für Gegenspieler nicht, weil du ihn nicht kennst.
godot-focus-balance-note = Gefragt ist nur diese Bilanz. Die Frage empfiehlt keine Karte; jede andere legale Karte bleibt gültig.
godot-focus-why-balance-declarer = Der Alleinspieler hat { $augen } Augen (Skat und gewonnene Stiche, dieser Stich { $trick }); bis 61 fehlen { $lacks }.
godot-focus-why-balance-defenders = Die Gegenspieler haben { $augen } Augen aus Stichen (dieser Stich { $trick }, ohne Skat); bis { $goal } fehlen { $lacks }.
godot-focus-balance-trick-won = gewonnen
godot-focus-balance-trick-lost = verloren
focus-partner-lead = Fokus: Kann mein Partner mein Anspiel nehmen?
godot-focus-question-partner-lead = Angenommen, du spielst die legale Karte { $card } an: Kann dein Partner den Stich nehmen – möglich, sicher oder ausgeschlossen?
godot-focus-partner-lead-prompt-note = „Möglich“ heißt: manche, „sicher“: alle mit deiner Sicht vereinbaren Verteilungen der verdeckten Karten, einschließlich des unbekannten Skats. Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-focus-partner-lead-possible = Möglich: in manchen Verteilungen kann dein Partner den Stich nehmen
godot-focus-partner-lead-certain = Sicher: in jeder Verteilung kann dein Partner den Stich nehmen
godot-focus-partner-lead-absent = Ausgeschlossen: in keiner Verteilung kann dein Partner den Stich nehmen
godot-focus-partner-lead-note = Das sagt nur, ob dein Partner den Stich nehmen kann, nicht ob er es tut, ob er es soll und nicht, welches Anspiel das beste ist. Jede andere legale Karte bleibt gültig.
focus-trumpf-standing = Fokus: Höhere Trümpfe noch draußen
godot-focus-question-standing = Du bist Alleinspieler und spielst aus. Angenommen, du spielst { $card }: Wie viele höhere Trümpfe können dann noch in den Händen der beiden anderen Spieler sein? Gezählt werden die Trümpfe über { $card }, die weder auf deiner Hand liegen noch in den bisherigen Stichen oder deinem gedrückten Skat zu sehen waren.
godot-focus-standing-note = Gefragt ist nur dieser Befund. Die Frage empfiehlt keine Karte; jede andere legale Karte bleibt gültig.
godot-focus-why-standing-none = Über { $card } ist kein Trumpf mehr unbekannt.
godot-focus-why-standing-exact = Über { $card } sind noch unbekannt: { $cards }. Alle { $max } liegen in den Händen der beiden anderen Spieler.
godot-focus-why-standing-skat = Über { $card } ist noch unbekannt: { $cards }. Du kennst den Skat nicht: In den Händen der beiden anderen liegen mindestens { $min } und höchstens { $max }.
focus-trumpf-range = Fokus: Trumpf-Spanne von Alleinspieler und Partner
godot-focus-question-range-smallest = Du spielst aus. Wie viele Trumpf hat { $whose } ({ $seat }) mindestens? Gezählt wird über alle Verteilungen der unbekannten Karten, die zu dem passen, was du siehst; der Skat ist unbekannt.
godot-focus-question-range-largest = Du spielst aus. Wie viele Trumpf hat { $whose } ({ $seat }) höchstens? Gezählt wird über alle Verteilungen der unbekannten Karten, die zu dem passen, was du siehst; der Skat ist unbekannt.
godot-focus-range-declarer = der Alleinspieler
godot-focus-range-partner = dein Partner
godot-focus-range-note = Gefragt ist nur dieses Ende der Spanne. Die Frage empfiehlt keine Karte.
godot-focus-why-range = { $whose } ({ $seat }) hat mindestens { $min } und höchstens { $max } Trumpf. Du hältst { $own }, { $played } sind gespielt, { $unseen } sind unbekannt (in den beiden anderen Händen oder im Skat).
godot-focus-range-void = Öffentlich ohne Trumpf nachgewiesen: { $seats }
focus-trick-safety = Fokus: Kann ein späterer Gegenspieler meine Karte noch schlagen?
godot-focus-question-safety-any = Du bist Alleinspieler. Angenommen, du spielst { $card }: Kann ein später spielender Gegenspieler den Stich dann noch schlagen, durch eine höhere Karte der angespielten Farbe oder durch Stechen?
godot-focus-question-safety-higher = Du bist Alleinspieler. Angenommen, du spielst { $card }: Kann ein später spielender Gegenspieler den Stich dann noch mit einer höheren Karte der angespielten Farbe schlagen?
godot-focus-question-safety-trumping = Du bist Alleinspieler. Angenommen, du spielst { $card }: Kann ein später spielender Gegenspieler den Stich dann noch durch Stechen schlagen, also mit einem Trumpf, weil er die angespielte Farbe nicht bedienen kann?
godot-focus-safety-note = „Möglich“ heißt: manche, „sicher“: alle mit deiner Sicht vereinbaren Verteilungen der verdeckten Karten. Gefragt ist nur dieser Befund; die Frage empfiehlt keine Karte, jede legale Karte bleibt gültig.
godot-focus-safety-higher-unseen = Ungesehene höhere Karten der angespielten Farbe: { $cards }.
godot-focus-safety-higher-none = Keine höhere Karte der angespielten Farbe ist ungesehen.
godot-focus-safety-trumps-unseen = Ungesehene Trümpfe, die { $card } stechen könnten: { $cards }.
godot-focus-safety-trumps-none = Kein Trumpf, der { $card } stechen könnte, ist ungesehen.
godot-focus-safety-note-after = Das sagt nur, ob ein später spielender Gegenspieler den Stich schlagen kann, nicht ob er es tut und nicht, welche Karte die beste ist. Jede andere legale Karte bleibt gültig.
focus-opposing-trumpf = Fokus: Gegnerische Trümpfe nach einem Trumpfangriff
godot-focus-question-opposing-fewest = Angenommen, du spielst als Alleinspieler { $card } aus und beide Gegenspieler bedienen: Wie viele gegnerische Trümpfe bleiben danach mindestens in den Gegenspielerhänden? Gezählt wird über alle Verteilungen, die zu deiner Sicht passen.
godot-focus-question-opposing-most = Angenommen, du spielst als Alleinspieler { $card } aus und beide Gegenspieler bedienen: Wie viele gegnerische Trümpfe bleiben danach höchstens in den Gegenspielerhänden? Gezählt wird über alle Verteilungen, die zu deiner Sicht passen.
godot-focus-opposing-note = Gefragt ist nur diese Grenze. Die Frage empfiehlt keinen Angriff; jede andere legale Karte bleibt gültig.
godot-focus-why-opposing = Nach diesem Stich bleiben den Gegenspielern mindestens { $min } und höchstens { $max } Trümpfe. Ein Gegenspieler mit Trumpf bedient mit genau einem, einer ohne Trumpf mit keinem; ein unbekannter Skat nimmt seine Trümpfe aus den Gegenspielerhänden.
godot-focus-opposing-none = In keiner möglichen Verteilung bleibt ein gegnerischer Trumpf.
focus-null-exposure = Fokus: Null-Farbe und niedriger Ausspielwert
godot-focus-question-null-exposure = Du bist Alleinspieler im Null und spielst den ersten Stich aus. Betrachte deine { $suit }-Karten: Kann ein Gegner eine unbekannte { $suit }-Karte halten, die niedriger ist als jede { $suit }-Karte in deiner Hand – möglich, sicher oder ausgeschlossen? Eigene Karten und der eigene Druck sind nicht unbekannt.
godot-focus-null-exposure-possible = Möglich: Ein Gegner kann eine niedrigere Karte halten
godot-focus-null-exposure-certain = Sicher: Ein Gegner hält eine niedrigere Karte
godot-focus-null-exposure-absent = Ausgeschlossen: Kein Gegner hält eine niedrigere Karte
godot-focus-null-exposure-note = „Möglich“ heißt: manche, „sicher“: jede mit deiner Sicht vereinbare Verteilung der verdeckten Karten. Gefragt ist nur dieser Befund. Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-focus-why-null-exposure-absent = Keine { $suit }-Karte unter deiner niedrigsten, { $lowest }, ist unbekannt.
godot-focus-why-null-exposure-certain = Niedriger als deine { $lowest } und unbekannt: { $cards }. In jeder möglichen Verteilung liegt mindestens eine davon in einer Gegnerhand.
godot-focus-why-null-exposure-possible = Niedriger als deine { $lowest } und unbekannt: { $cards }. Du kennst den Skat nicht: Sie können alle dort liegen, oder ein Gegner hält eine davon.
godot-focus-null-exposure-limit = Das sagt nur, ob eine niedrigere Karte in einer Gegnerhand liegen kann, nicht wie der dritte Spieler antwortet, wie spätere Stiche laufen oder ob das Spiel verloren geht.
focus-null-defender = Fokus: Kann der Null-Alleinspieler noch unterbleiben?
godot-focus-question-null-stay = Angenommen, du spielst als Null-Gegenspieler vor dem Alleinspieler die legale Karte { $card }: Kann der Alleinspieler im selben Stich noch eine legale Karte spielen, die den Stich nicht nimmt – möglich, sicher oder ausgeschlossen?
godot-focus-null-stay-prompt-note = „Möglich“ heißt: in manchen, „sicher“: in allen mit deiner Sicht vereinbaren Verteilungen der verdeckten Karten (auch ein unbekannter Skat). Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-focus-null-stay-possible = Möglich: in manchen Verteilungen kann der Alleinspieler unterbleiben
godot-focus-null-stay-certain = Sicher: in jeder Verteilung kann der Alleinspieler unterbleiben
godot-focus-null-stay-absent = Ausgeschlossen: in keiner Verteilung kann der Alleinspieler unterbleiben
godot-focus-null-stay-between = Gezählt wird nach jeder legalen Karte deines Partners, die vor dem Alleinspieler fällt.
godot-focus-null-stay-note = Das sagt nur, ob der Alleinspieler unterbleiben kann, nicht ob er es tut und nicht, welche Karte die beste ist. Jede andere legale Karte bleibt gültig.
focus-public-reading = Fokus: Was jeder Platz beweisen kann
godot-focus-question-reading = Betrachte nur, was alle drei Plätze sehen (gespielte Karten, Sitzordnung und bisher gezeigte Fehlfarben), und nicht deine eigene Hand: Kann { $seat } { $suit } noch bedienen? Möglich, sicher oder ausgeschlossen?
godot-focus-reading-note = Gefragt ist nur dieser Befund. Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-focus-reading-possible = Möglich: In manchen Verteilungen hat { $seat } eine Karte in { $suit }
godot-focus-reading-certain = Sicher: In jeder Verteilung hat { $seat } eine Karte in { $suit }
godot-focus-reading-absent = Ausgeschlossen: In keiner Verteilung hat { $seat } eine Karte in { $suit }
godot-focus-why-reading-unplayed = In { $suit } noch nicht gespielt: { $cards }.
godot-focus-why-reading-public = Allein aus den offenen Karten: { $seat } – { $status }.
godot-focus-why-reading-sharpened = Deine eigenen Karten legen mehr fest: { $seat } – { $status }.
godot-focus-reading-status-possible = möglich, nicht sicher
godot-focus-reading-status-certain = sicher
godot-focus-reading-status-absent = ausgeschlossen
godot-focus-reading-skat = Der Skat ist für jeden Platz unbekannt und zählt als Ort für die Karten.
focus-trick-news = Fokus: Was der letzte Stich neu bewiesen hat
godot-focus-question-news = Du spielst aus. Nur mit dem, was du sehen kannst: Bei wie vielen der beiden anderen Spieler hat der gerade beendete Stich etwas Neues bewiesen, entweder eine Fehlfarbe, die sie vorher nicht gezeigt hatten, oder eine Trumpfspanne, die sich um mehr verschoben hat als durch den dort gespielten Trumpf? Antworte mit 0, wenn nichts Neues bewiesen wurde.
godot-focus-news-note = Gefragt ist nur dieser Befund. Die Frage empfiehlt keine Karte; jede andere legale Karte bleibt gültig.
godot-focus-fresh-offer = Frische Stellung in anderer Trumpffarbe
godot-focus-fresh-note = Freiwillig: Eine neue Stellung aus einem frischen Spiel mit einer Trumpffarbe, die diese Übung nicht benutzt hat. Antworte allein oder mit Hilfe; die Rückmeldung ist dieselbe genaue wie im Katalog.
godot-focus-fresh-position = Frische Stellung (Startwert { $seed }, Erzeugerfassung { $number }). Sie zählt weder als Katalog-Begegnung noch als unbekannter geänderter Fall.
godot-focus-fresh-position-learner = Frische Stellung.
godot-focus-fresh-none = Es wurde keine passende frische Stellung gefunden. Das Spiel und die Katalogübung bleiben unverändert.
godot-focus-why-news-none = Der Stich hat nichts Neues bewiesen: keine neue Fehlfarbe, und keine Trumpfspanne hat sich über den dort gespielten Trumpf hinaus verschoben.
godot-focus-why-news-void = { $seat } hat { $class } nicht bedient: Diese Hand hat davon nichts mehr.
godot-focus-why-news-range = { $seat } kann jetzt { $min } bis { $max } Trümpfe haben (vor dem Stich: { $before }).
focus-follow-suit = Fokus: Wer kann noch bedienen
godot-focus-question-follow = Bevor du ausspielst, mit deiner Hand, den bisherigen Stichen, gezeigten Fehlfarben und dem unbekannten Skat: Kann { $seat } { $suit } noch bedienen? Möglich, sicher oder ausgeschlossen?
godot-focus-follow-note = Gefragt ist nur dieser Befund. Die Frage empfiehlt keine Karte und sagt nicht, was { $seat } spielt; jede legale Karte bleibt gültig.
godot-focus-follow-possible = Möglich: In manchen Verteilungen hat { $seat } eine Karte in { $suit }
godot-focus-follow-certain = Sicher: In jeder Verteilung hat { $seat } eine Karte in { $suit }
godot-focus-follow-absent = Ausgeschlossen: In keiner Verteilung hat { $seat } eine Karte in { $suit }
godot-focus-why-follow-unseen = In { $suit } hast du nicht gesehen: { $cards }.
godot-focus-why-follow-none = In { $suit } ist keine Karte unbekannt.
godot-focus-why-follow-seat = { $seat } – { $status }.
focus-augen-target = Fokus: Erreichbare Augenziele
godot-focus-question-target-declarer = Du spielst den nächsten Stich aus. Zähle nur die Augen der abgeschlossenen Stiche und die Karten, die du siehst: Sind { $threshold } Augen für den Alleinspieler erreicht, noch offen oder außer Reichweite? Jeder weitere Stich gilt als für beide Seiten gewinnbar; ein Skat, den du nicht kennst, zählt für den Alleinspieler.
godot-focus-question-target-defenders = Du spielst den nächsten Stich aus. Zähle nur die Augen der abgeschlossenen Stiche und die Karten, die du siehst: Sind { $threshold } Augen für die Gegenspieler erreicht, noch offen oder außer Reichweite? Jeder weitere Stich gilt als für beide Seiten gewinnbar; ein Skat, den du nicht kennst, zählt für den Alleinspieler.
godot-focus-target-note = Gefragt ist nur diese Zählgrenze, nicht was wahrscheinlich ist. Die Frage empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-focus-target-reached = Erreicht: jeder passende Ausgang kommt dorthin
godot-focus-target-open = Offen: manche passenden Ausgänge kommen dorthin, andere nicht
godot-focus-target-missed = Außer Reichweite: kein passender Ausgang kommt dorthin
godot-focus-why-target-declarer = Der Alleinspieler hat bisher { $proven } Augen; die kleinste Endsumme, die zu deiner Sicht passt, ist { $min }, die größte { $max }. Ziel: { $threshold }.
godot-focus-why-target-defenders = Die Gegenspieler haben { $proven } Augen aus Stichen; die kleinste Endsumme, die zu deiner Sicht passt, ist { $min }, die größte { $max }. Ziel: { $threshold }.
godot-focus-preplay-seat = Du bist { $seat }. Es ist noch keine Karte gespielt.
godot-focus-preplay-bidding = Das Reizen läuft noch; du kennst den Skat nicht.
godot-focus-preplay-hand = Du bist Alleinspieler und spielst Hand bei einem Reizwert von { $bid }.
godot-focus-preplay-note = Gefragt ist nur diese Tatsache. Die Frage empfiehlt weder einen Reizwert noch ein Spiel.
godot-focus-question-trumpf = Wie viele deiner zehn Karten sind in { $game } Trumpf? Buben zählen als Trumpf.
godot-focus-question-spitzen = Wie viele Spitzen zählen in { $game } mit deinen zehn Karten, mit oder ohne? Die Folge von Buben und höchsten Trümpfen, die du von oben hältst oder die dir fehlt.
godot-focus-question-value = Vergleiche in { $game } nur zwei Spiele: Hand ohne Ansage und Hand Ouvert (im Farbspiel und Grand mit angesagtem Schneider und Schwarz). Welcher niedrigste Wert davon erreicht den Reizwert { $bid }, was auch immer im Skat liegt?
godot-focus-why-trumpf = { $count } Trümpfe in { $game }: { $jacks } Buben und { $others } andere Trümpfe.
godot-focus-why-spitzen-mit = Mit { $count } in { $game }: Du hältst die lückenlose Folge von { $count } von oben.
godot-focus-why-spitzen-ohne = Ohne { $count } in { $game }: Die lückenlose Folge von { $count } von oben fehlt; ein späterer Bube zählt nicht.
godot-focus-why-spitzen-skat = Der Skat ist unbekannt. Mit seinen zwei Karten kann die Zahl zwischen { $low } und { $high } liegen.
godot-focus-why-value = { $contract }: Wert { $low } bis { $high }, je nach Skat; { $reach }.
godot-focus-why-value-skat = Der niedrigste Wert gilt für jeden Skat, den du nicht ausschließen kannst. Schneider und Schwarz, die im Spiel erreicht werden, sind nicht enthalten.
godot-focus-reach-reached = erreicht den Reizwert mit jedem Skat
godot-focus-reach-skat = erreicht den Reizwert nur mit manchen Skats
godot-focus-reach-play = erreicht den Reizwert mit den angesagten Stufen nicht
godot-focus-reach-never = kann den Reizwert nie erreichen
focus-history = Katalogübungen: beobachtete Antworten
focus-unaided = Ohne sichtbare Hilfe
focus-unseen-correct = Erstmalig in dieser Datei, richtig ohne Hilfe
focus-history-row = Versuch { $attempt } · { $task } v{ $version } · { $result } · { $support } · { $exposure }
focus-visible = Analyse sichtbar
focus-request = Erst überlegen, auf Wunsch aufdecken

mechanism-title = Mechanismus-Antworten: beobachtete Muster
mechanism-limits = Nur Antworten zu bedingtem Abstich / Übernehmen des Partners. Keine strategische Beherrschung oder vermuteten Gedanken. Diese Katalogzeilen schließen normale Spiele und Üben derselben Verteilung aus; Live-Abstich-Antworten stehen im eigenen Abschnitt. Zählantworten bleiben getrennt; Kontakte außerhalb der App sind unbekannt.
mechanism-empty = In diesem Verlauf wurden keine Mechanismus-Fragen aus dem Katalog vorgelegt.
mechanism-abstich = Bedingter Abstich
mechanism-overtake = Übernehmen des Partners
mechanism-first = Erste Vorlage in dieser App-Datei
mechanism-repeat = Wiederholtes Üben in dieser App-Datei
mechanism-exposure-unknown = Frühere Kontakte unbekannt
mechanism-assisted = Hilfe verfügbar
mechanism-unaided = Ohne Hilfe
mechanism-eligible = In der App zuvor ungesehener geänderter Fall
mechanism-practice = Übung; kein Nachweis eines ungesehenen Falls
mechanism-denominators = Vorgelegt { $presented } · beantwortet { $answered } · gewertet { $scored } · übersprungen { $skipped } · unbekannt { $unknown }
mechanism-patterns = Richtig { $correct } · Sicherheit übertrieben { $overstated } · Möglichkeit verneint { $denied } · Vorliegen fälschlich behauptet { $false } · Sicherheit unterschätzt { $understated }
mechanism-unscored = Unbeantwortet { $unanswered } · nicht auswertbare Antworten { $unsupported }
mechanism-sparse = Weniger als 20 abgeschlossene Beobachtungen dieser Aufgabe im selben Kontext: noch kein Vergleich.
mechanism-earlier = Frühere 10 Abschlüsse dieser Aufgabe im selben Kontext
mechanism-recent = Neueste 10 Abschlüsse: beschreibender Vergleich, kein Nachweis eines Lerneffekts

mechanism-training = Katalogtraining
mechanism-training-repeat = Katalogtraining, wiederholte Aufgabe

# Reserved learner validation. No task answers or reserved position previews.
validation-entry = Lernvalidierung vorbereiten
validation-title = Lernvalidierung · Protokoll 1
validation-intro = Vier reservierte Aufgaben pro Sitzung. Hilfe, Wiederholungen und Vorbekanntheit werden getrennt erfasst. Überspringen, unklar und Beenden sind jederzeit erlaubt. Stoppe bei Speicherfehlern, falscher Version, fehlerhafter Stellung oder vorzeitig sichtbarer Antwort. Die Folgesitzung ist nach 7–14 Kalendertagen geplant; der tatsächliche Abstand wird aufgezeichnet.
validation-build = Build: { $build }
validation-initial = Anfangssitzung bewusst starten
validation-delayed = Folgesitzung bewusst starten
validation-prior = Hast du genau diese Stellung schon gesehen, auch außerhalb dieser App?
validation-none = Noch nie gesehen
validation-seen = Schon gesehen
validation-unknown = Unbekannt
validation-own-words = Eigene Worte (freiwillig)
validation-clarity = Verständlichkeit / unklare Begriffe (freiwillig)
validation-unclear = Aufgabe unklar
validation-save-stop = Validierung gestoppt: Die Aufgabe kann nicht zuverlässig dauerhaft gespeichert werden. Kehre zurück und melde den Fehler. Keine neue Aufgabe öffnen.
validation-exposure-note = Ein lokaler Verlauf beweist keine externe Neuheit. Unbekannte, fehlende, migrierte oder zurückgesetzte Daten begründen keine neue ungestützte Leistung. Eigene Worte und Verständlichkeit werden getrennt bewertet; dies ist kein Nachweis von Beherrschung oder Lernwirkung.
validation-complete = Diese vier Aufgaben sind abgeschlossen. Kehre zur Partie zurück. Ein weiterer Versuch ist nur Übung.
validation-counts = Aufgaben: { $opportunities }; Antworten: { $answers }; gewertet: { $scored }; richtig: { $correct }; falsch: { $wrong }; nicht unterstützt: { $unsupported }; übersprungen: { $skip }; unklar: { $unclear }; ohne Antwort: { $unanswered }.
validation-support-counts = Aufgaben mit Hilfe: { $help }; mit Unterstützung: { $assisted }; Wiederholungen: { $repeat }; Vorbekanntheit unbekannt: { $unknown }; erste ungestützte gewertete Antworten mit gemeldeter Neuheit: { $eligible }, davon richtig: { $correct }.
validation-interval = Tatsächlicher Abstand zwischen erstem Anfangs- und Folgetermin: { $seconds } Sekunden. Beide UTC-Zeitstempel stehen im lokalen Verlauf. Das bestätigt keine Einhaltung des geplanten Kalenderabstands.
validation-demo = Demonstration mit öffentlicher Übungsaufgabe – keine reservierte Stellung, kein Lernergebnis.
validation-unexpected-aid = Unerwartete weitere Hilfe gesehen – Sitzung stoppen
validation-stopped = Sitzung ohne Antwort beendet. Bitte zur Partie zurückkehren und den Grund lokal notieren. Nach unerwarteter Hilfe erst nach technischer Klärung fortsetzen.
validation-position = Aufgabe { $number } von 4
validation-first = Erste erfasste Präsentation. Nur die erste ungestützte gewertete Antwort mit ausdrücklich gemeldeter fehlender Vorbekanntheit kann berücksichtigt werden. Ein lokaler Verlauf allein belegt keine Neuheit.
validation-unclear-result = Als unklar erfasst – keine Wertung.

guided-null-middle-role = Du spielst im Null als Zweiter; ein Gegenspieler folgt noch. Buben und Zehnen bedienen ihre aufgedruckte Farbe, ohne Trumpf.
guided-rule-null-middle = Eine jetzt verlierende Karte kann den Stich für dich nicht gewinnen. Ein Überholen durch den letzten Gegenspieler wechselt nur den gewinnenden Gegenspieler; Easys Abwurf ist eine Faustregel ohne Spielgewinn-Garantie.
guided-null-middle-details = Regeldetails: Kandidaten und Gleichstand
guided-null-middle-order = Easy nimmt den höchsten Rang unter den aktuellen Verlierern; bei gleichem Rang die LETZTE Karte in erlaubter Reihenfolge. Der Rang gilt in der eigenen Farbe: Eine fremde Farbe gewinnt die ausgespielte nie.
guided-null-middle-no-winners = Keine deiner legalen Karten überholt die erste Karte.
guided-null-middle-winners = Karten, die jetzt die erste Karte überholen: { $cards }. Ein Gegenspieler folgt noch.

guided-lead-orient = Der Tisch ist leer und du spielst aus. Welche Rolle hast du?
guided-lead-declarer = Ich spiele als Alleinspieler aus
guided-lead-defender = Ich spiele als Gegenspieler aus
guided-lead-master = Welche legale Beikarte hat keinen höheren Rang außerhalb deiner Hand und gespielter Karten?
guided-lead-attempt = Welche legale Karte würdest du für Easys Steher-Ausspiel mit den meisten Augen versuchen?
guided-lead-definition = Eigene höhere Karten verhindern keinen Steher; im Grand sind Buben Trumpf, keine Beikarten zum Bedienen.
guided-lead-suit-definition = Eigene höhere Karten verhindern keinen Steher; Buben und die angesagte Farbe sind Trumpf, keine Beikarten zum Bedienen.
guided-lead-risk = Wer die Farbe nicht hat, kann stechen. Ein Farbsteher garantiert weder Stich noch Spielgewinn.
guided-rule-lead = Easy: { $card }. Meiste Augen; LETZTER exakter Gleichstand in legaler Reihenfolge (Faustregel).
guided-lead-details = Kartenbedingung und leerer Tisch
guided-lead-conservative = Bekannte gedrückte höhere Karten verhindern weiterhin einen Steher; gedrückte Buben zählen weiter als ausstehende Trümpfe. Das verrät keinen unbekannten Kartenhalter.
guided-lead-empty = Am leeren Tisch liegt jedes legale Ausspiel zunächst vorn. Das sagt keinen künftigen Sieger voraus.
guided-lead-source = Stich { $trick }: { $seat } hat das Ausspiel; noch keine Karte und kein aktueller Sieger.
guided-lead-observe = Sieh dir beide tatsächlichen Antworten an. Beweist die letzte Antwort eine Fehlfarbe in der ausgespielten Farbe?
guided-lead-candidates-risk = Kandidaten: { $cards }. Wer die Farbe nicht hat, kann stechen; kein Stich- oder Spielgewinn garantiert.
guided-lead-fixture-label = Testposition: { $case } / { $stage } (kein gewöhnlicher Spielverlauf)
guided-draw-trumpf = Welche legale Karte ist Trumpf? Im Grand sind es die vier Buben, im Farbspiel zusätzlich die Karten der Trumpffarbe.
guided-draw-trumpf-attempt = Welchen legalen Trumpf würdest du für Easys Ausspiel des höchsten Trumpfs versuchen?
guided-draw-trumpf-definition = Du spielst als Alleinspieler aus und hast Trumpf auf der Hand. Easy spielt Trumpf, wenn die Regel Trumpf außerhalb deiner Hand und der gespielten Karten zählt.
guided-draw-trumpf-risk = Das zeigt weder, dass ein Gegenspieler Trumpf hat, noch Bedienung, Stich- oder Spielausgang.
guided-rule-draw-trumpf = Easy: { $card }. Höchster Trumpf; letzter exakter Gleichstand in legaler Reihenfolge (Faustregel, kein optimales Spiel).
guided-draw-trumpf-candidates-risk = Trumpf-Kandidaten: { $cards }. Eigener Skat, nicht gesehene Karten und Gegenspieler bleiben mögliche Orte; nichts ist garantiert.
guided-draw-trumpf-conservative = Eigener und gespielter Trumpf zählt nicht mit; bekannter gedrückter Trumpf zählt weiter. Ein unbekannter Skat ist ein möglicher Ort, kein bewiesener Halter.
guided-draw-trumpf-observe = Sieh dir beide tatsächlichen Antworten an. Beweist die letzte Antwort, dass diese Hand nicht bedienen kann, was du ausgespielt hast (Trumpf oder die ausgespielte Farbe)?

# Null opening lead (#176)
guided-null-lead-candidates = Welche Karten darfst du auf den leeren Tisch ausspielen?
guided-null-lead-attempt = Welches Ausspiel steht in Easys Kostenordnung zuerst?
guided-null-lead-ranks = Null hat keine Trümpfe. Die aufgedruckte Farbe gilt auch für Buben; Rang: 7, 8, 9, 10, B, D, K, A.
guided-null-lead-limit = Dein Ziel ist, keinen Stich zu machen. Beide Antworten der Gegenspieler sind unbekannt.
guided-rule-null-lead = Easy minimiert (Trumpf, Augen, Null-Stärke) und behält beim exakten Gleichstand die ERSTE Karte der legalen Reihenfolge. Augen sind historische Sortierkosten, keine Null-Wertung oder strategischer Wert.
guided-null-lead-details = Reihenfolge und Grenzen am leeren Tisch
guided-null-lead-order = Die Stärke zählt schwächere Karten der aufgedruckten Farbe (0–7). Eine 9 ohne Augen kann vor einer 10 mit Augen einer anderen Farbe stehen: Das ist nicht immer der niedrigste aufgedruckte Rang.
guided-null-lead-empty = Jede legale Karte gilt nur wegen des leeren Tisches als derzeitiger Gewinner. Das garantiert weder einen eigenen noch einen vermiedenen Stich oder den Spielgewinn.

guided-suit-early-trumpf = Easys gewählte Karte ist Trumpf: Alle vier Buben und die angesagte Farbe sind Trumpf; ein Bube bedient nie seine aufgedruckte Farbe. Ein höherer Trumpf beim verbleibenden Spieler kann überstechen.
guided-suit-early-master = Easys gewählte Karte ist Meister ihrer Bedienklasse: Höhere Karten sind bekannt oder auf deiner Hand. Der verbleibende Spieler kann trotzdem abstechen, wenn er die Seitenfarbe nicht bedienen muss; alle Buben und die angesagte Farbe sind Trumpf.

opponent-engine = Gegner-Engine:
engine-classic = Classic

live-abstich-start = Hypothetischen Abstich bedenken
godot-overtake-start = Hypothetisches Übernehmen des Partners bedenken
godot-overtake-title = Live-Frage zum Übernehmen des Partners
live-abstich-title = Live-Abstich-Frage
live-abstich-note = Bewusst gewählte Beobachtung deiner ausdrücklichen Antwort. Die Auswahl spielt und empfiehlt keine Karte. Verschiedene Kandidaten sind getrennte hypothetische Fragen derselben Entscheidung, keine zusätzlichen Spielentscheidungen.
live-abstich-select = Wähle einen beliebigen legalen Kandidaten:
live-abstich-question = Wenn ich { $card } spiele: Kann { $player } diese Karte später im selben Stich abstechen?
live-abstich-unsupported = Für diese Auswahl oder diesen Modus gibt es keine belegte Frage. Eine leere Analyse belegt keine Abwesenheit. Das Spiel bleibt unverändert; kehre zurück oder wähle eine andere legale Karte.
live-abstich-help = Herleitung zeigen (mit Hilfe)
live-abstich-assisted = Mit aufgedeckter Hilfe (bleibt markiert)
live-abstich-return = Zum unveränderten Spiel zurück
live-abstich-history = Live-Abstich: ausdrückliche Antworten
live-abstich-selection-bias = Bewusst aufgerufen und auf positiv belegtes Risiko ausgewählt. Diese Zahlen zeigen nicht, wie häufig Risiken oder Fehler im gewöhnlichen Spiel auftreten. Keine Bewertung gewählter Karten, Strategie, Beherrschung oder Übertragung. Kandidaten derselben Entscheidung zählen als getrennte hypothetische Fragen.
live-abstich-source = Kontext: gewöhnliche Serie mit verdeckten Karten · Quelle: erlaubte Spielersicht, gemeinsame Abstich-Analyse · Frage/Beleg v1 (Abstich) und v2 (bewiesene Abwesenheit). Abwesenheit wird nur bewertet, wenn sie bewiesen ist; eine leere Analyse allein ist nie Abwesenheit. Keine Neuheitsbehauptung.
live-abstich-empty = Keine Live-Abstich-Beobachtungen im verfügbaren Verlauf. Wenige Beobachtungen belegen keinen Trend.
live-abstich-totals = Gezeigt { $presented } · beantwortet { $answered } · belegt bewertet { $scored }
live-abstich-categories = Richtig { $correct } · Sicherheit überhöht { $overstated } · Möglichkeit verneint { $denied } · Sicherheit unterschätzt { $understated }
live-abstich-remaining = Übersprungen { $skipped } · unbeantwortet { $unanswered } · unbelegt { $unsupported }
live-response-correct = Richtige Antwort
live-response-overstated = Sicherheit überhöht
live-response-denied = Möglichkeit verneint
live-response-understated = Sicherheit unterschätzt
live-response-false-presence = Gefahr überzeichnet: die Abwesenheit war hier beweisbar
godot-abstich-absent-accounted = Bewiesene Abwesenheit: Alle Trümpfe sind berücksichtigt, also kann { $seat } { $card } nicht abstechen. Das folgt aus dem Zählen der sichtbaren Karten, nicht aus Wissen, wer was hält.
godot-abstich-absent-evidence = Bewiesene Abwesenheit: In keiner mit deiner Sicht vereinbaren Verteilung kann { $seat } { $card } abstechen. Von { $trumps } ungesehenen Trümpfen könnte { $count } in der Hand von { $seat } sein, aber nie zusammen mit keiner Karte von { $suit }. Das folgt aus dem Zählen, nicht aus Wissen, wer was hält.
live-response-skipped = Übersprungen; keine Antwort bewertet
live-response-unsupported = Unbelegt; keine Antwort bewertet
live-abstich-definition = Möglich bedeutet: mindestens eine, aber nicht alle erlaubten verdeckten Verteilungen. Sicher bedeutet: alle. Beides sagt das tatsächliche Spiel nicht voraus und verrät keinen verborgenen Kartenbesitzer. Die Frage empfiehlt keine Karte.

setting-debrief-model = Experimentell: Nachbesprechung mit Modellschätzungen priorisieren
setting-debrief-model-description = Nur die Reihenfolge ändert sich. Jede Entscheidung wird klassisch geprüft. Modellschätzungen sind keine Fakten oder Fehlerbeweise. Ohne nutzbares Modell bleibt die klassische Reihenfolge aktiv.

mode-hybrid = Hybrid (experimentell)
mode-hybrid-description = Experimentelle Vorschläge werden mit Classic-Suche geprüft; Leicht prüft mit einem Sample. Bei fehlendem Modell übernimmt die gewählte Classic-Stufe. Qualität und Geschwindigkeit sind nicht gemessen.
guided-null-defender-role = Du bist Gegenspieler im Null. Der Alleinspieler liegt vorn; dein Partner spielt noch. Es gibt keinen Trumpf, auch Buben bedienen ihre Farbe.
guided-null-partner-role = Dein Partner liegt vorn; der Alleinspieler spielt noch. Im Null gibt es keinen Trumpf, auch Buben bedienen ihre Farbe.
guided-null-partner-attempt = Welche legale Karte steht zuerst, wenn du nach Augen und dann nach Nullrang aufsteigend vergleichst? Bei Gleichstand gilt die erlaubte Reihenfolge.
guided-rule-null-partner = Easy vergleicht alle legalen Karten nach Augen und dann nach Nullrang aufsteigend; bei Gleichstand nimmt es die erste. Das ist ein einfacher Rückfall, keine Garantie für den Stich oder das Spiel.
guided-rule-null-defender = Easy wählt die ranghöchste Karte, die den Alleinspieler vorerst vorn lässt; bei gleichem Rang die letzte in der erlaubten Reihenfolge. Dein Partner kann den Stich noch übernehmen. Das ist eine Faustregel ohne Spielgewinn-Garantie.

guided-null-defender-last-role = Du bist Gegenspieler im Null und spielst als Letzter. Der Alleinspieler liegt vorn. Es gibt keinen Trumpf, auch Buben bedienen ihre Farbe.
guided-rule-null-defender-last = Easy wählt die ranghöchste Karte, die den Alleinspieler vorn lässt; bei gleichem Rang die letzte in der erlaubten Reihenfolge. Das ist eine Faustregel ohne Spielgewinn-Garantie.
guided-null-defender-forced-attempt = Jede legale Karte übersticht den Alleinspieler. Welche wählt Easy nach weniger Augen und niedrigerem Null-Rang?
guided-rule-null-defender-forced-middle = Jede legale Karte übersticht den Alleinspieler zunächst. Easy wählt weniger Augen, dann den niedrigeren Null-Rang, bei Gleichstand die erste in der erlaubten Reihenfolge. Dein Partner spielt noch und kann überstechen. Jede legale Karte bleibt spielbar; der Spielausgang steht damit nicht fest.

practice-compare = Mit Original vergleichen
compare-title = Übungsversuch und Originalspiel
compare-isolation = Nur lesend und nur im Speicher: nichts wird gewertet, gespeichert oder in den Lernverlauf übernommen.
compare-no-ranking = Deine eigenen Entscheidungen nebeneinander, jeweils mit dem, was du damals sehen konntest. Das sagt nicht, welche Linie besser war; dafür dient die gewöhnliche Coach-Analyse mit Quelle und Unsicherheit.
compare-all-same = Jede eigene Entscheidung entsprach dem Originalspiel.
compare-identical = { $count ->
    [one] 1 gleiche Entscheidung (gleiche Stellung, gleiche Aktion)
   *[other] { $count } gleiche Entscheidungen (gleiche Stellung, gleiche Aktion)
}
compare-decision = Entscheidung { $number }
compare-original = Originalspiel
compare-attempt = Übungsversuch
compare-chose = Gewählt: { $action }
compare-none = An dieser Stelle gab es in dieser Linie keine Entscheidung.

guided-kontra-ouvert-before = Bei dieser Entscheidung ist die Hand des Alleinspielers verdeckt. Nach der Ouvert-Kontrarunde liegt sie für die Verteidiger offen.
guided-kontra-ouvert-question = Bewertet Easy deine Hand vor seiner Entscheidung in dieser Ouvert-Runde?
guided-kontra-ouvert-act = Wähle frei: Kontra oder Kein Kontra.
guided-kontra-ouvert-rule = Easy wählt in dieser Runde immer Kein Kontra, ohne die Hand zu bewerten. Das ist eine Grenze von Easy, keine Skatregel; der Ausgang ist offen.
guided-kontra-ouvert-declined = Du hast vor dem Aufdecken Kein Kontra gewählt.
guided-kontra-ouvert-yes = Ja
guided-kontra-ouvert-no = Nein

guided-null-defender-lead-role = Du bist Gegenspieler im Null und spielst aus. Der Alleinspieler verliert, sobald er einen Stich macht; beide Antworten sind unbekannt.
guided-null-defender-lead-limit = Beide Antworten sind unbekannt. Diese Faustregel garantiert weder den Stich noch den Spielgewinn.

guided-feed-ouvert-view = Die Hand des Alleinspielers liegt offen. Easy wählt nach deinen legalen Karten und dem aktuellen Stich; die offene Hand ändert diese Regel nicht.
guided-null-ouvert-defender-lead-role = Du bist Gegenspieler im Null Ouvert und spielst aus. Das Blatt des Alleinspielers ist sichtbar; das deines Partners bleibt verdeckt.
guided-null-ouvert-defender-lead-limit = Das sichtbare Blatt bestimmt keine der beiden Antworten. Diese Faustregel garantiert weder den Stich noch den Spielgewinn.

strategic-title = Überprüfte Spielzüge: Einordnung der ausgewählten Momente
strategic-limits = Gezählt werden nur die höchstens drei Momente, die eine Auswertung je Aufzeichnung ausgewählt hat. Das sind weder Häufigkeiten noch Fehlerquoten deines Spiels und kein Nachweis von Können oder Lerneffekt.
strategic-empty = Noch keine ausgewertete Aufzeichnung in diesem Verlauf.
strategic-reviews = { $reviews ->
    [one] 1 Auswertung
   *[other] { $reviews } Auswertungen
} (davon unvollständig { $partial }) · Momente { $moments }
strategic-counts = Momente { $total } · Gut entschieden { $good } · schwächere Wahl { $bad } · weder noch { $neutral }
strategic-sparse = Weniger als 20 Momente dieses Themas: noch kein Vergleich.
strategic-earlier = Frühere 10 Momente dieses Themas
strategic-recent = Neueste 10 Momente: beschreibender Vergleich, kein Nachweis eines Lerneffekts
guided-lead-fallback-attempt = Easy findet keine Beikarte ohne höhere unbekannte Karte und hat keinen eigenen Trumpf mehr zu ziehen. Welche legale Karte ist am niedrigsten: kein Trumpf, weniger Augen, niedrigerer Rang?
guided-lead-fallback-definition = Eine Ausspielkarte liegt zuerst vorn. Eigene höhere Karten blockieren keinen Master; diese Sicht zählt nur die eigene Hand und bereits gespielte Karten.
guided-lead-fallback-risk = Easys Wahl ist hier eine Heuristik. Sie sagt nichts über unbekannte Karten und garantiert weder den Stich noch das Spiel.
guided-rule-lead-fallback = Du spielst aus, keine legale Beikarte ist nach den gezählten Karten ein Master, und es gibt keinen Trumpf mehr zu ziehen. Easy spielt die niedrigste legale Karte aus: erst Nicht-Trumpf, dann weniger Augen und niedrigerer Rang; die erste exakte Gleichheit. Das garantiert weder den Stich noch das Spiel; jede legale Karte bleibt spielbar.
guided-lead-fallback-ouvert = Die Hand des Alleinspielers liegt offen. Easys Regel nutzt sie für dieses Ausspiel nicht; prüfe selbst, welche Karten noch bedienen können.
mode-pre-play = Gelerntes Vorspiel (experimentell)
mode-pre-play-description = Ein experimentelles Imitationsmodell von Classic Stark entscheidet Reizen, Skat, Drücken, Ansagen und Kartenspiel mit der gewählten Temperatur Leicht/Mittel/Stark. Es ist deutlich schwächer als Classic Stark. Kontra/Re folgen den Classic-Faustregeln; nicht mögliche Entscheidungen übernimmt die gewählte Classic-Stufe. Ein erneuter Ladeversuch erfordert einen App-Neustart.

godot-setting-restart-confirm = Eine neue Serie beginnen? Das laufende Spiel und der bisherige Serienstand gehen verloren.
godot-series-offer-title = Laufende Serie
godot-series-offer = Deine Serie ist noch nicht zu Ende: Du bist bei Spiel { $number } von { $games }.
godot-series-offer-free = Deine Serie ist noch nicht zu Ende: Du bist bei Spiel { $number }.
godot-series-continue = Serie fortsetzen
godot-series-new = Neue Serie
godot-series-unreadable = Die gespeicherte Serie lässt sich nicht öffnen, deshalb beginnt eine neue.
godot-settings-close = Zurück zum Tisch

guided-rule-null-defender-forced-last = Du spielst zuletzt und jede legale Karte übersticht den Alleinspieler. Easy wählt weniger Augen, dann den niedrigeren Null-Rang; bei genau gleichem Wert die erste Karte in der erlaubten Reihenfolge. Jede legale Karte bleibt spielbar. Die Faustregel garantiert keinen Spielausgang und verrät keine ungesehenen Karten.

guided-forced-early-attempt = Jede legale Karte übersticht den Ausspielenden, aber keine ist ein Trumpf oder die höchste Karte ihrer Farbe. Ein Spieler folgt noch. Welche Karte wählt Easy nach Nichttrumpf, weniger Augen und niedrigerem Rang?
guided-rule-forced-early = Jede legale Karte übersticht die aktuelle Ausspielkarte und keine ist ein Trumpf oder eine höchste Karte der angespielten Farbe; Easy hat also keinen frühen Stich zu bevorzugen. Easy wählt unter allen legalen Karten: zuerst Nichttrumpf, dann weniger Augen und niedrigerer Rang; bei genau gleichem Wert die erste. Das garantiert weder den Stich noch das Spiel und sagt nichts über ungesehene Karten; jede legale Karte bleibt spielbar.

godot-display-scale = Darstellung
godot-next-lead-start = Bedenken, wer als Nächster ausspielt
godot-next-lead-title = Live-Frage: Wer spielt als Nächster aus
godot-live-response-incorrect = Andere Plätze, als der Stich ergibt
godot-learning-next-lead = Live-Frage, wer als Nächster ausspielt ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zum Stich, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-learning-next-lead-observations = Beobachtungsantworten (Live-Frage, wer als Nächster ausspielt): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-null-overtake-start = Bedenken, ob ein Gegenspieler den Stich noch nehmen kann
godot-null-overtake-title = Live-Frage: Kann ein späterer Gegenspieler den Stich nehmen
godot-live-response-null-other = Weicht von dem ab, was die Analyse für die späteren Gegenspieler zeigt
godot-learning-null-overtake = Live-Frage, ob ein späterer Gegenspieler den Stich nehmen kann ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-learning-null-overtake-observations = Beobachtungsantworten (Live-Frage, ob ein späterer Gegenspieler den Stich nehmen kann): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-augen-start = Bedenken, wie viele Augen noch fehlen
godot-augen-title = Live-Frage: Wie viele Augen fehlen noch
godot-augen-question-declarer = Angenommen, du spielst als Alleinspieler die legale Karte { $card } als letzte Karte dieses Stichs: Wie viele Augen fehlen dir danach noch bis 61? Gezählt werden die Augen deiner bisherigen Stiche, dieses Stichs und, falls du ihn kennst, deines Skats.
godot-augen-question-defender = Angenommen, du spielst als Gegenspieler die legale Karte { $card } als letzte Karte dieses Stichs: Wie viele Augen fehlen deiner Seite danach noch bis 60? Gezählt werden nur die Augen der bisherigen Stiche und dieses Stichs; der Skat zählt nicht, weil du ihn nicht kennst.
godot-augen-prompt-note = Die Frage verlangt eine Zahl und empfiehlt keine Karte; jede legale Karte bleibt gültig.
godot-augen-amount = Fehlende Augen
godot-augen-submit = Zahl antworten
godot-augen-result-declarer = Dir fehlen noch { $lacks } Augen bis 61 (bisher { $count }, davon { $trick } Augen in diesem Stich).
godot-augen-result-defender = Deiner Seite fehlen noch { $lacks } Augen bis 60 (bisher { $count }; dieser Stich hat { $trick } Augen).
godot-augen-skat-not-counted = Der dir unbekannte Skat ist nicht mitgezählt; dem Alleinspieler fehlen höchstens so viele Augen.
godot-augen-note = Das ist nur die Zählung nach dieser Karte, keine Empfehlung und keine Aussage, ob das Spiel gewonnen wird. Jede andere legale Karte bleibt gültig.
godot-learning-augen = Live-Frage nach den fehlenden Augen ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Zählung, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-trumpf-start = Bedenken, wie viele gegnerische Trumpf bleiben können
godot-trumpf-title = Live-Frage: Wie viele gegnerische Trumpf können bleiben
godot-trumpf-question = Angenommen, du spielst als Alleinspieler den legalen Trumpf { $card } aus und beide Gegenspieler bedienen: Wie viele gegnerische Trumpf können danach höchstens und wie viele mindestens in den Händen der Gegenspieler bleiben? Gezählt wird über jede Verteilung, die zu deiner Sicht passt.
godot-trumpf-prompt-note = Die Frage verlangt zwei Zahlen und empfiehlt keinen Ausspielzug; jede legale Karte bleibt gültig. Nach einer Karte, die kein Trumpf ist, wird nicht gefragt.
godot-trumpf-min = Mindestens gegnerische Trumpf
godot-trumpf-max = Höchstens gegnerische Trumpf
godot-trumpf-submit = Mit diesen zwei Zahlen antworten
godot-trumpf-result = Nach diesem Stich können mindestens { $min } und höchstens { $max } gegnerische Trumpf bleiben.
godot-trumpf-note = Das ist nur die Zählung nach diesem Ausspiel, keine Empfehlung und keine Aussage, ob das Spiel gewonnen wird. Jede andere legale Karte bleibt gültig.
godot-live-response-trumpf-other = Weicht von den Grenzen ab, die die Analyse für deine Sicht zeigt
godot-learning-trumpf = Live-Frage nach den gegnerischen Trumpf nach einem Ausspiel ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } mit beiden Grenzen passend, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.


# Vergleich mit dem gespielten Stich (#558)
godot-compare-start = Mit dem gespielten Stich vergleichen
godot-compare-close = Vergleich schließen
godot-compare-title = Rückblick auf deine Live-Frage
godot-compare-note = Es wurde ein Stich gespielt. Was nicht geschah, widerlegt keine Möglichkeit, und was geschah, beweist keine. Das ändert keine Antwort, keine Wertung und keinen Verlaufseintrag und empfiehlt keine Karte.
godot-compare-answer = Deine Antwort: { $choice }
godot-compare-trick = Der Stich, wie er gespielt wurde: { $cards }
godot-compare-winner = Stichgewinner: { $seat }.
godot-compare-abstich-yes = { $seat } hat in diesem Stich einen Trumpf gespielt.
godot-compare-abstich-no = { $seat } hat in diesem Stich keinen Trumpf gespielt.
godot-compare-overtake-yes = { $seat } hat den Stich dem Alleinspieler abgenommen.
godot-compare-overtake-no = { $seat } hat den Stich dem Alleinspieler nicht abgenommen.
godot-compare-next-lead-yes = Der Stichgewinner spielt den nächsten Stich aus, wie das genaue Ergebnis angab.
godot-compare-next-lead-no = Der Stichgewinner weicht vom genannten genauen Ergebnis ab.
godot-compare-null-yes = Ein Gegenspieler hat den Stich genommen.
godot-compare-null-no = Kein Gegenspieler hat den Stich genommen.
godot-null-stay-start = Bedenken, ob der Alleinspieler noch unterbleiben kann
godot-null-stay-title = Live-Frage: Kann der Alleinspieler noch unterbleiben
godot-live-response-null-stay-other = Weicht von dem ab, was die Analyse für den Alleinspieler zeigt
godot-learning-null-stay = Live-Frage, ob der Null-Alleinspieler noch unterbleiben kann ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-learning-null-stay-observations = Beobachtungsantworten (Live-Frage, ob der Null-Alleinspieler noch unterbleiben kann): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-trumpf-standing-observations = Beobachtungsantworten (Live-Frage nach höheren Trumpf): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-trumpf-observations = Beobachtungsantworten (Live-Frage nach gegnerischen Trumpf nach dem eigenen Trumpfausspiel): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-trumpf-range-observations = Beobachtungsantworten (Live-Frage zur Trumpfzahl eines Mitspielers): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-public-reading-observations = Beobachtungsantworten (Live-Frage, was die offenen Karten über das Bedienen einer Fehlfarbe beweisen): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-follow-suit-observations = Beobachtungsantworten (Live-Frage, wer eine Fehlfarbe noch bedienen kann): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-trick-news-observations = Beobachtungsantworten (Live-Frage, was der letzte Stich neu bewiesen hat): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-augen-balance-observations = Beobachtungsantworten (Live-Frage zur Augenbilanz): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-learning-augen-target-observations = Beobachtungsantworten (Live-Frage zum Augen-Ziel): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-live-null-exposure-start = Bedenken, ob ein niedriges Ausspiel unterboten werden kann
godot-live-null-exposure-title = Live-Frage: Kann ein niedriges Ausspiel unterboten werden
godot-live-null-exposure-select = Wähle eine Farbe, die du hältst. Dabei wird keine Karte gespielt.
godot-live-null-exposure-question = Du bist Null-Alleinspieler und spielst aus. Betrachte deine { $suit }-Karten, die niedrigste ist { $card }: Kann ein Gegenspieler eine ungesehene { $suit }-Karte halten, die niedriger ist als jede deiner { $suit }-Karten – möglich, sicher oder ausgeschlossen?
godot-live-null-exposure-possible = Möglich: in manchen Verteilungen hält ein Gegenspieler eine niedrigere Karte
godot-live-null-exposure-certain = Sicher: in jeder Verteilung hält ein Gegenspieler eine niedrigere Karte
godot-live-null-exposure-absent = Ausgeschlossen: in keiner Verteilung hält ein Gegenspieler eine niedrigere Karte
godot-live-response-null-exposure-other = Weicht von dem ab, was die Analyse für die Gegenspieler zeigt
godot-learning-null-exposure = Live-Frage, ob ein niedriges Ausspiel unterboten werden kann ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-learning-null-exposure-observations = Beobachtungsantworten (Live-Frage, ob ein niedriges Ausspiel unterboten werden kann): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-compare-exposure-yes = Ein Gegenspieler hat in diesem Stich eine niedrigere Karte der Farbe gespielt.
godot-compare-exposure-no = Kein Gegenspieler hat in diesem Stich eine niedrigere Karte der Farbe gespielt. Das widerlegt nicht, dass einer sie halten könnte.
godot-compare-stay-yes = Der Alleinspieler ist unter dem Stich geblieben: { $seat } hat ihn nicht genommen.
godot-compare-stay-no = Der Alleinspieler hat den Stich genommen.
godot-live-reading-start = Bedenken, was die offenen Karten über eine Fehlfarbe beweisen
godot-live-reading-title = Live-Frage: Was beweisen die offenen Karten
godot-live-reading-select = Wähle unten eine Fehlfarbe und einen Platz (dein Platz: { $seat }). Es wird nichts gespielt.
godot-live-response-reading-other = Weicht davon ab, was allein die offenen Karten beweisen
godot-learning-public-reading = Live-Frage, was die offenen Karten über das Bedienen einer Fehlfarbe beweisen ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-live-follow-start = Bedenken, wer eine Fehlfarbe noch bedienen kann
godot-live-follow-title = Live-Frage: Wer kann noch bedienen
godot-live-follow-select = Wähle unten eine Fehlfarbe, die du ausspielen kannst, und einen anderen Platz. Es wird nichts gespielt.
godot-live-response-follow-other = Weicht davon ab, was alle zu deiner Sicht passenden Verteilungen zeigen
godot-live-follow-question = Bevor du ausspielst, mit allem, was deine Sicht zeigt (deine Hand, ein von dir gedrückter Skat, die bisherigen Stiche und gezeigte Fehlfarben): Kann { $seat } { $suit } noch bedienen? Möglich, sicher oder ausgeschlossen?
godot-live-follow-skat = Ein Skat, den du nicht gesehen hast, zählt als Ort für die Karten; was du selbst gedrückt hast, kennst du.
godot-learning-follow-suit = Live-Frage, wer eine Fehlfarbe noch bedienen kann ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-live-news-start = Bedenken, was der letzte Stich neu bewiesen hat
godot-live-news-title = Live-Frage: Was hat der letzte Stich neu bewiesen
godot-live-news-answer-0 = Bei keinem (0)
godot-live-news-answer-1 = Bei einem (1)
godot-live-news-answer-2 = Bei beiden (2)
godot-live-news-none = Über die beiden anderen Spieler hat der Stich nichts Neues bewiesen: keine neue Fehlfarbe, und keine Trumpfspanne hat sich über den dort gespielten Trumpf hinaus verschoben.
godot-live-response-news-other = Weicht von der Zahl der Plätze ab, über die der Stich etwas Neues bewiesen hat
godot-learning-trick-news = Live-Frage, was der letzte Stich neu bewiesen hat ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-trick-safety-start = Bedenken, ob ein späterer Gegenspieler meine Karte noch schlagen kann
godot-trick-safety-title = Live-Frage: Kann ein späterer Gegenspieler die Karte noch schlagen
godot-live-safety-possible = Möglich: in manchen Verteilungen kann ein späterer Gegenspieler die Karte schlagen
godot-live-safety-certain = Sicher: in jeder Verteilung kann ein späterer Gegenspieler die Karte schlagen
godot-live-safety-absent = Ausgeschlossen: in keiner Verteilung kann ein späterer Gegenspieler die Karte schlagen
godot-live-safety-facets = Mit einer höheren Karte der angespielten Klasse: { $higher }. Durch Stechen: { $trumping }.
godot-live-safety-facet-possible = möglich
godot-live-safety-facet-certain = sicher
godot-live-safety-facet-absent = ausgeschlossen
godot-live-response-safety-other = Weicht von dem ab, was die Analyse für die späteren Gegenspieler zeigt
godot-learning-trick-safety = Live-Frage, ob ein späterer Gegenspieler die Karte des Alleinspielers noch schlagen kann ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-learning-trick-safety-observations = Beobachtungsantworten (Live-Frage, ob ein späterer Gegenspieler die Karte des Alleinspielers noch schlagen kann): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-compare-safety-yes = Ein Gegenspieler hat den Stich genommen.
godot-compare-safety-no = Der Alleinspieler hat den Stich behalten.
godot-live-target-start = Bedenken, ob ein Augenziel erreicht ist
godot-live-target-title = Live-Frage: Augenziel erreicht, offen oder außer Reichweite
godot-live-target-select = Wähle selbst eine Seite und eine Schwelle:
godot-live-target-choice-declarer = Alleinspieler: { $threshold } Augen
godot-live-target-choice-defenders = Gegenspieler: { $threshold } Augen
godot-live-response-target-other = Weicht von dem ab, was die Zählgrenze zeigt
godot-learning-augen-target = Live-Frage nach einem Augenziel vor dem Ausspiel ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Zählgrenze, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-live-range-start = Trumpf-Spanne der anderen bedenken
godot-live-range-title = Live-Frage: Trumpf-Spanne von Alleinspieler oder Partner
godot-live-range-select = Wähle selbst, wessen Trumpf und welches Ende der Spanne:
godot-live-range-choice-declarer-smallest = Alleinspieler: mindestens
godot-live-range-choice-declarer-largest = Alleinspieler: höchstens
godot-live-range-choice-partner-smallest = Partner: mindestens
godot-live-range-choice-partner-largest = Partner: höchstens
godot-live-range-amount = Anzahl Trumpf
godot-live-response-range-other = Weicht von der exakten Anzahl über alle passenden Verteilungen ab
godot-learning-trumpf-range = Live-Frage nach der Trumpf-Spanne vor dem Ausspiel ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
coach-questions = Fragen an den Coach
godot-live-hand-value-start = Spitzen und Spielwert bestimmen
godot-live-hand-value-title = Live-Frage beim Reizen: Spitzen und Spielwert
godot-live-hand-value-intro = Bewusst gewählte Übungsfrage zu deinen eigenen zehn Karten: Spitzen und Spielwert zählst du selbst. Reizgrenze, Spiel und Hand bekommst du über „Reizempfehlung für meine Hand“.
godot-live-hand-value-select = Wähle ein Farbspiel oder Grand.
godot-live-hand-value-question = { $game }: Spielst du mit oder ohne wie viele Spitzen, und wie hoch ist der niedrigste Spielwert?
godot-live-hand-value-note = Gezählt werden nur deine eigenen Karten. Eine ununterbrochene Reihe ab der höchsten Trumpfkarte zählt; nach einer Lücke zählt kein Bube mehr. Der Spielwert ist Grundwert × (Spitzen + 1), ohne Hand, Schneider, Schwarz oder Ouvert.
godot-live-hand-value-held = Mit oder ohne
godot-live-hand-value-mit = mit
godot-live-hand-value-ohne = ohne
godot-live-hand-value-spitzen = Spitzen
godot-live-hand-value-value = Spielwert
godot-live-hand-value-submit = So antworten
godot-live-hand-value-answer = { $game }: { $held } { $spitzen }, niedrigster Spielwert { $value }.
godot-live-hand-value-skat = Der Skat ist unbekannt und nicht mitgezählt. Er kann die Spitzen und damit den Spielwert ändern.
godot-live-hand-value-correct = Spitzen und Spielwert passen zur Regel
godot-live-hand-value-other = Spitzen oder Spielwert weichen ab
godot-learning-hand-value = Live-Frage zu Spitzen und Spielwert beim Reizen ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-live-discard-start = Drücken durchrechnen
godot-live-discard-title = Live-Frage beim Drücken: Was liegt dann im Skat?
godot-live-discard-intro = Bewusst gewählte Frage zu deinen zwölf Karten. Sie drückt nichts, wählt kein Spiel und empfiehlt weder Drückkarten noch Spiel.
godot-live-discard-select = Markiere zwei Karten und wähle dann ein Farbspiel oder Grand.
godot-live-discard-question = { $game }: Angenommen, du drückst { $first } und { $second }. Wie viele Augen sind das, und wie viele Nebenfarben bleiben ohne Karte außer Buben?
godot-live-discard-note = Die Augen der gedrückten Karten zählen für dich als Alleinspieler (ISkO 5.7). Buben und die Trumpffarbe sind keine Nebenfarbe; Grand hat vier Nebenfarben.
godot-live-discard-augen-amount = Augen
godot-live-discard-open-amount = Nebenfarben ohne Karte
godot-live-discard-submit = So antworten
godot-live-discard-augen = { $game }: Die zwei Karten sind { $augen } Augen für dich.
godot-live-discard-open = Nebenfarben ohne Karte außer Buben unter den übrigen zehn: { $count } ({ $suits }).
godot-live-discard-open-none = Jede Nebenfarbe behält unter den übrigen zehn eine Karte außer Buben.
godot-live-discard-yours = Das echte Drücken und die Spielansage bleiben deine Entscheidung.
godot-live-discard-correct = Augen und Nebenfarben passen zur Analyse
godot-live-discard-other = Augen oder Nebenfarben weichen ab
godot-learning-discard = Live-Frage beim Drücken ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-live-standing-start = Höhere Trümpfe vor dem Trumpf-Anspiel zählen
godot-live-standing-title = Live-Frage: Wie viele höhere Trümpfe können noch draußen sein?
godot-live-standing-select = Nenne einen eigenen Trumpf. Dabei wird keine Karte gespielt.
godot-live-standing-question = Du bist Alleinspieler und spielst aus. Angenommen, du spielst { $card }: Wie viele höhere Trümpfe sind dann mindestens und höchstens in den Händen der beiden anderen Spieler? Gezählt werden die Trümpfe über { $card }, die weder auf deiner Hand liegen noch in den bisherigen Stichen oder deinem gedrückten Skat zu sehen waren.
godot-live-standing-min = Mindestens
godot-live-standing-max = Höchstens
godot-live-standing-submit = Mit diesen zwei Zahlen antworten
godot-live-standing-answer = Mindestens { $min }, höchstens { $max } höhere Trümpfe.
godot-live-standing-correct = Beide Zahlen passen zur Analyse
godot-live-standing-other = Die Zahlen weichen von der Analyse ab
godot-learning-trumpf-standing = Live-Frage zu höheren Trümpfen vor dem Anspiel des Alleinspielers ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-partner-lead-start = Bedenken, ob mein Partner den Stich nehmen kann
godot-partner-lead-title = Live-Frage: Kann mein Partner meinen Stich nehmen
godot-live-response-partner-lead-other = Weicht von dem ab, was die Analyse für deinen Partner zeigt
godot-learning-partner-lead = Live-Frage, ob der Partner das Anspiel nehmen kann ({ $kind }): { $presented } gestellt, { $answered } beantwortet, { $correct } passend zur Analyse, { $other } abweichend, { $skipped } übersprungen. Nur Anzahlen.
godot-learning-partner-lead-observations = Beobachtungsantworten (Live-Frage, ob der Partner das Anspiel nehmen kann): { $responses } erfasst, { $chosen } genannt ({ $matching } von der Analyse genannt), { $unaided } ohne Hilfe genannt ({ $unaided_matching } von der Analyse genannt), { $skipped } übersprungen. Nur Anzahlen; die Antworten oben bleiben unberührt.
godot-compare-partner-lead-yes = Dein Partner hat den Stich genommen.
godot-compare-partner-lead-no = Dein Partner hat den Stich nicht genommen.

godot-focus-fresh-family-offer = Frische Stellung zum gleichen Thema
godot-focus-fresh-family-note = Freiwillig: eine neue Stellung zum gleichen Thema. Antworte allein oder mit Hilfe; die Rückmeldung ist dieselbe genaue wie im Katalog.

# Requested recommendation at the declarer's Farbspiel opening lead (#720)
button-coach-plan = Spielplan
coach-plan-title = Spielplan
coach-plan-computing = Der Coach legt den Plan zurecht …
coach-plan-first = Spiel zuerst { $card }
coach-plan-now = Spiel jetzt { $card }
coach-plan-out = { $count ->
    [one] { $skat ->
        [yes] draußen oder im Skat ist noch
       *[no] draußen ist noch
    }
   *[other] { $skat ->
        [yes] draußen oder im Skat sind noch
       *[no] draußen sind noch
    }
} { $cards }
coach-plan-out-many = { $skat ->
    [yes] draußen oder im Skat
   *[no] draußen
} sind noch { $count } Trümpfe, der höchste ist { $top }
coach-plan-draw-now = damit ziehst du Trumpf ({ $out })
coach-plan-draw = danach ziehst du Trumpf ({ $out })
coach-plan-none-out = Trumpf ziehen musst du nicht, draußen ist keiner mehr
coach-plan-ruff = zieh noch keinen Trumpf, du brauchst deine, um { $suit } zu stechen ({ $out })
coach-plan-few = zieh keinen Trumpf, dafür hast du zu wenige ({ $out })
coach-plan-sure = Sichere Stiche: { $cards }.
coach-plan-sure-standing = Sichere Stiche: { $cards }; hoch, aber noch zu stechen: { $standing }.
coach-plan-standing = Sicher ist noch kein Stich; hoch, aber noch zu stechen: { $standing }.
coach-plan-no-sure = Sicher ist dir noch kein Stich.
coach-plan-losers = Verlustkarten: { $cards } – { $how }.
coach-plan-losers-cheap = gib sie billig ab
coach-plan-losers-ruff = danach stichst du { $suit }
coach-plan-losers-throw = oder wirf sie ab, wenn { $suit } gespielt wird und du nicht stechen willst
coach-plan-tens = halte { $cards } zurück, bis das Ass gefallen ist
coach-plan-no-losers = Verlustkarten hast du keine.
coach-plan-need-declarer = Bis 61 fehlen dir { $need } Augen (du hast { $own }); deine hohen Karten zählen { $high }.
coach-plan-through = { $suit } läuft durch den Alleinspieler, er muss vor deinem Partner legen
coach-plan-to-partner = in { $suit } legt dein Partner als Nächster und der Alleinspieler zuletzt
coach-plan-cash = höher ist in { $suit } keine Karte mehr im Spiel
coach-plan-trumpf = der Alleinspieler muss Trumpf bedienen, wenn er welchen hat
coach-plan-next-through = kommst du wieder ans Spiel, spiel { $suit } durch den Alleinspieler
coach-plan-next-to-partner = kommst du wieder ans Spiel, spiel { $suit } zu deinem Partner
coach-plan-short-void = Der Alleinspieler ist in { $suit } sicher blank.
coach-plan-short-certain = Der Alleinspieler ist in { $suit } sicher kurz (höchstens eine Karte).
coach-plan-short-very-likely = Der Alleinspieler ist in { $suit } sehr wahrscheinlich kurz (höchstens eine Karte).
coach-plan-short-rather = Der Alleinspieler ist in { $suit } eher kurz (höchstens eine Karte).
coach-plan-short-open = Wo der Alleinspieler kurz ist, ist noch offen.
coach-plan-need-defender = Die Verteidigung braucht 60 Augen, es fehlen noch { $need }; deine hohen Karten: { $cards }.
coach-plan-need-defender-none = Die Verteidigung braucht 60 Augen, es fehlen noch { $need }; hohe Karten hast du keine.
coach-plan-null-danger = Gefährlich ist { $suit }: { $cards }.
coach-plan-null-safe = Keine Farbe ist offen gefährlich.
coach-plan-broken = Der Plan vom Anfang gilt nicht mehr:
coach-plan-split = { $player } hat alle { $count } Trümpfe, die noch draußen sind.
coach-plan-trumped = { $card } wurde gestochen.
coach-plan-reached-declarer = Du hast schon { $own } Augen und damit gewonnen.
coach-plan-reached-defender = Die Verteidigung hat schon { $own } Augen und damit gewonnen.
coach-plan-lost-declarer = Die Gegner haben { $theirs } Augen: 61 sind für dich nicht mehr zu erreichen.
coach-plan-lost-defender = Der Alleinspieler hat { $theirs } Augen und damit gewonnen.
coach-plan-not-short = Der Alleinspieler ist in { $suit } doch nicht kurz: Gespielt hat er schon { $cards }.
coach-plan-danger-gone = { $suit } ist nicht mehr gefährlich.
button-coach-lead = Karte empfehlen
coach-lead-title = Empfehlung: Spiele { $card } aus.
coach-play-title = Empfehlung: Spiele { $card }.
coach-lead-plan-draw = Plan: erst Trumpf spielen. Trumpf auf deiner Hand: { $own }. Nicht auf deiner Hand: { $missing }.
coach-lead-draw-defenders = Diese Trümpfe liegen nicht in deinem Skat; sie sind also bei den Gegnern. Wer welchen hat, sagen die Karten nicht.
coach-lead-draw-skat = Sie sind bei den Gegnern oder im Skat; die Karten zeigen nicht, wo.
coach-lead-discarded = Gedrückte Trümpfe: { $cards }.
coach-lead-plan-cash = Plan: { $card } abziehen. Außerhalb deiner Hand schlägt keine Karte der Farbe { $suit } sie.
coach-lead-cash-outside = Noch draußen in { $suit }: { $cards }.
coach-lead-cash-trump = Ein Spieler ohne { $suit } kann sie trotzdem abstechen.
coach-lead-no-reason = Die Analyse bewertet { $card } am besten. Aus den sichtbaren Karten kann ich dafür keinen verlässlichen Grund nennen und erfinde keinen.
coach-play-keep-card = Mit { $card } behältst du { $kept } für später.
coach-play-unranked = Unsicher: Die Analyse konnte die Karten nicht bewerten. Der Vorschlag beruht auf den sichtbaren Karten.
coach-lead-clear = Das ist eine Schätzung über mögliche Verteilungen der verdeckten Karten, kein Beweis: { $card } schnitt besser ab als jede andere Karte.
coach-lead-estimate = Das ist eine Schätzung, kein Beweis.
coach-lead-close = Ebenso gut: { $cards }. Das ist eine Schätzung, kein Beweis.
coach-lead-finer = Unter den besten Karten macht es für Sieg oder Niederlage kaum einen Unterschied; nach Augen ist { $card } davon am besten. Das ist eine Schätzung, kein Beweis.
coach-lead-unseparated = Sieg oder Niederlage kann die Schätzung bei den besten Karten nicht sicher trennen; nach Augen ist { $card } davon am besten. Das ist eine Schätzung, kein Beweis.
coach-lead-provisional = Vorläufig: Das Rechenbudget reichte nicht für alle Verteilungen. Nimm die Karte als Hinweis, nicht als Ergebnis.
coach-lead-known = Gottmodus: Die Analyse kannte alle Karten. Der Grund nennt nur deine eigenen Karten.
coach-lead-undecided = Die Analyse kann diese Karten nicht verlässlich ordnen. Der Coach nennt deshalb keine.
coach-lead-through = Plan: { $suit } durchspielen. Der Alleinspieler sitzt direkt hinter dir und muss vor deinem Partner bedienen.
coach-lead-to-partner = Plan: { $suit } zum Partner spielen. Dein Partner spielt direkt nach dir, der Alleinspieler zuletzt.
coach-lead-partner-sure = Dein Partner nimmt den Stich in jeder möglichen Verteilung der verdeckten Karten.
coach-lead-top-unseen = Dein Partner kann hinter dem Alleinspieler mit { $top } übernehmen, falls er sie hat; sie ist noch nicht gefallen.
coach-lead-top-unseen-short = Dein Partner kann direkt nach dir mit { $top } übernehmen, falls er sie hat; sie ist noch nicht gefallen.
coach-lead-fork = Nicht in die Gabel spielen: { $ass } und { $ten } sind noch nicht gefallen, und der Alleinspieler spielt direkt hinter dir.
coach-play-feed = Plan: schmieren. Dein Partner liegt mit { $table } vorn; { $card } bringt die meisten Augen, ohne ihn zu überstechen.
coach-play-feed-sure = Du spielst zuletzt: der Stich gehört deinem Partner.
coach-play-feed-certain = Der Stich ist deinem Partner sicher.
coach-play-feed-open = Es spielt noch jemand nach dir; { $table } kann noch überstochen werden.
coach-play-take = Plan: den Stich mit { $card } nehmen. Es ist die billigste Karte, die { $table } schlägt.
coach-play-take-sure = Du spielst zuletzt: der Stich gehört dir.
coach-play-take-certain = Der Stich ist dir sicher.
coach-play-take-open = Es spielt noch jemand nach dir; { $card } kann noch überstochen werden.
coach-play-guard = Plan: { $ten } zu Hause halten. Das Ass der Farbe { $suit } ist noch draußen (noch draußen: { $cards }); { $card } riskiert die Zehn nicht.
coach-play-give-low = Plan: { $table } gewinnt den Stich. { $card } gibt dabei am wenigsten Augen ab.
coach-play-give-low-held = Plan: { $table } liegt vorn. { $card } legt dabei am wenigsten Augen dazu.
coach-play-keep-augen = Plan: dein Partner liegt mit { $table } vorn. { $card } gibt keine unnötigen Augen her.
coach-play-partner-only = Mit { $card } kann nur noch dein Partner den Stich holen.
coach-play-indifferent = Hier ist es egal; aus Gewohnheit die kleinste.
coach-play-trump-over-side = Trumpf, obwohl du als Gegenspieler sonst Farbe anspielst: Mit { $card } holt ihr mehr Augen als mit jeder gleich guten Farbkarte.
coach-principle-fewest-into-lost-trick = Grundsatz: In einen verlorenen Stich kommen so wenig Augen wie möglich.
coach-principle-keep-ace = Grundsatz: Das Ass behältst du, wenn die Zehn es genauso tut.
coach-principle-most-into-partner-trick = Grundsatz: In den sicheren Stich des Partners kommen die meisten Augen.
coach-principle-no-trump-lead = Grundsatz: Als Gegenspieler spielst du keinen Trumpf an, solange eine Farbkarte genauso gut ist.
coach-principle-short-through-declarer = Grundsatz: durch den Alleinspieler eine kurze Farbe.
coach-principle-long-to-partner = Grundsatz: zum Partner eine lange Farbe.
coach-principle-low-from-equals = Grundsatz: Von gleich guten Karten die niedrigste.
button-coach-kontra = Kontra empfehlen
button-coach-re = Re empfehlen
coach-kontra-title-say = Empfehlung: Kontra sagen.
coach-kontra-title-no = Empfehlung: kein Kontra.
coach-re-title-say = Empfehlung: Re sagen.
coach-re-title-no = Empfehlung: kein Re.
coach-kontra-cards-trumpf = Dein Trumpf: { $cards }.
coach-kontra-cards-heavy = Deine Asse und Zehner außerhalb des Trumpfs: { $cards }.
coach-kontra-cards-null-risk = Karten, die einen Stich nehmen müssen könnten: { $cards }.
coach-kontra-cards-null-low = Deine niedrigsten Karten, unter die der Alleinspieler nicht kommt: { $cards }.
coach-kontra-cards-strongest = Weder Trumpf noch Ass oder Zehn auf der Hand; deine stärksten Karten: { $cards }.
coach-kontra-cards-null-safe = Keine deiner Karten kann zum Stichnehmen gezwungen werden; deine höchsten: { $cards }.
coach-kontra-reading-loses = Der Alleinspieler gewinnt nur in { $percent } % der durchgerechneten Verteilungen.
coach-kontra-reading-even = Der Alleinspieler gewinnt in { $percent } % der durchgerechneten Verteilungen, es steht etwa ausgeglichen.
coach-kontra-reading-wins = Der Alleinspieler gewinnt in { $percent } % der durchgerechneten Verteilungen.
coach-kontra-reading-own-loses = Du gewinnst nur in { $percent } % der durchgerechneten Verteilungen.
coach-kontra-reading-own-even = Du gewinnst in { $percent } % der durchgerechneten Verteilungen, es steht etwa ausgeglichen.
coach-kontra-reading-own-wins = Du gewinnst in { $percent } % der durchgerechneten Verteilungen.
coach-kontra-figures = Erwartete Spielpunkte des Alleinspielers: { $with } mit { $call }, { $without } ohne.
coach-kontra-clear = Das ist eine Schätzung über mögliche Verteilungen der verdeckten Karten, kein Beweis.
coach-kontra-uncertain = Unsicher: Mit und ohne { $call } liegt innerhalb der Rechenungenauigkeit. Beides wäre kein Fehler.
coach-kontra-provisional = Vorläufig: Das Rechenbudget reichte nicht für alle Verteilungen. Nimm es als Hinweis, nicht als Ergebnis.
coach-kontra-favourite = Der Alleinspieler ist im Vorteil. Die Schätzung ist zu unsicher, um dagegen zu verdoppeln.
coach-kontra-undecided = Die Analyse kann Kontra und Re hier nicht verlässlich bewerten. Der Coach gibt deshalb keine Empfehlung.
coach-kontra-review-say = { $call } sagen wäre hier klar besser gewesen. { $reading }
coach-kontra-review-no = Kein { $call } wäre hier klar besser gewesen. { $reading }

godot-bidding-advice-start = Reizempfehlung für meine Hand
godot-bidding-advice-computing = Die Reizempfehlung wird berechnet …
godot-bidding-advice-unavailable = Die Reizempfehlung konnte nicht berechnet werden. Frage erneut an.
godot-bidding-advice-headline = { $hand ->
    [yes] Bis { $limit }, dann { $game } Hand.
   *[no] Bis { $limit }, dann { $game }.
  }
godot-bidding-advice-pass = Passe – { $reason }
godot-bidding-pass-reason = { $kind ->
    [aceless] { $trumps } Trumpf in { $game } ohne Ass
    [jackless] { $trumps } Trumpf in { $game } ohne Buben
    [few] nur { $trumps } Trumpf in { $game }
   *[losers] { $losers } Verlierer in { $game }
  }, das reicht nicht zum Spielen.
godot-bidding-pass-series = dein Stand in der Serie spricht gegen das Spielen.
godot-bidding-advice-cards = Du hast { $trumps } Trumpf, { $jacks ->
    [0] keinen Buben
    [one] 1 Buben
   *[other] { $jacks } Buben
  } und { $aces ->
    [0] kein Ass
    [one] 1 Ass
   *[other] { $aces } Asse
  }{ $leads ->
    [yes] , und du spielst aus
   *[no] {""}
  }.
godot-bidding-advice-cards-grand = Du hast { $jacks ->
    [0] keinen Buben
    [one] 1 Buben
   *[other] { $jacks } Buben
  } und { $aces ->
    [0] kein Ass
    [one] 1 Ass
   *[other] { $aces } Asse
  }{ $leads ->
    [yes] , und du spielst aus
   *[no] {""}
  }.
godot-bidding-advice-cards-null = Im Null zählen weder Spitzen noch Trumpf; entscheidend ist, ob du jede Farbe tief genug abspielen kannst.
godot-bidding-advice-losers = Verlierer: { $cards }.
godot-bidding-advice-no-losers = Du hast keinen Verlierer in den Nebenfarben.
godot-bidding-advice-losers-null = { $count ->
    [one] Gefährlich wird dir { $cards }: Die Karte kann dich zu einem Stich zwingen.
   *[other] Gefährlich werden dir { $cards }: Sie können dich zu einem Stich zwingen.
  }
godot-bidding-advice-no-losers-null = Keine deiner Karten zwingt dich in allen Farben zu einem Stich.
godot-bidding-advice-reason-hand-enough = Hand, denn der Skat bringt dir hier kaum etwas.
godot-bidding-advice-reason-hand-better = Hand, denn so spielst du es eher nach Hause als mit Skat.
godot-bidding-advice-reason-pickup-gap = Nimm den Skat auf: Er kann die Lücke in { $suit } füllen.
godot-bidding-advice-reason-pickup-helps = Nimm den Skat auf: Er hilft diesem Blatt.
godot-bidding-advice-close = Knapp: { $other } ist fast genauso gut.
godot-bidding-advice-above = Bis { $from } reicht das; darüber geht es nur noch mit { $game }.
godot-bidding-advice-partial = Die Schätzung ist nicht ganz fertig geworden und deshalb unsicherer.
godot-bidding-advice-mode-hand = Hand
godot-bidding-advice-mode-pickup = mit Skat

coach-post-game-title = Rückblick: Das hätte ein starker Spieler anders gemacht, das Teuerste zuerst.
coach-post-game-item = { $rank }. Stich { $trick }: Du hast { $chosen } gespielt, besser war { $best }. { $reason } { $weight }
coach-post-game-none = Kein klarer Fehler in deinen geprüften Entscheidungen. Wo es knapp war, führen mehrere Wege zum Ziel.
coach-post-game-unavailable = Für dieses Spiel kann ich keine Entscheidung verlässlich beurteilen.
coach-post-game-discard-item = { $rank }. Deine Wahl: { $chosen }. Besser: { $best } und { $game } ansagen. { $reason } { $weight }
coach-post-game-discard-link = { $rank }. Drücken in der Aufnahme zeigen
coach-post-game-bid-item = { $rank }. Deine Wahl: { $chosen }. Besser: { $best }. { $reason } { $weight }
coach-post-game-bid-link = { $rank }. Reizen in der Aufnahme zeigen
coach-post-game-dismiss = Rückblick schließen
coach-post-game-link = { $rank }. In der Aufnahme zeigen (Stich { $trick })
coach-post-game-pre-bid-over-limit = { $rank }. Du hast { $chosen } gereizt, aber dieses Blatt trägt { $game } nur bis { $limit }. Besser: bei { $limit } aufhören. { $weight }
coach-post-game-pre-bid-over-limit-none = { $rank }. Du hast { $chosen } gereizt, aber mit diesem Blatt passt du. Besser: passen. { $weight }
coach-post-game-pre-bid-passed-playable = { $rank }. Du hast gepasst, aber dieses Blatt trägt { $game } bis { $limit }. Besser: bis { $limit } weiterreizen. { $weight }
coach-post-game-pre-hand-missed = { $rank }. Du hast den Skat aufgenommen. Besser: { $game } als Hand spielen. { $weight }
coach-post-game-pre-hand-unneeded = { $rank }. Du hast Hand gespielt. Besser: erst den Skat aufnehmen und dann { $game } spielen. { $weight }
coach-post-game-pre-declaration-game = { $rank }. Deine Ansage: { $chosen }. Mit deinen Karten wäre { $best } besser gewesen. { $weight }
coach-post-game-pre-declaration-announcement = { $rank }. Deine Ansage: { $chosen }. Besser: { $best }, denn Schneider, Schwarz und Ouvert verändern den Einsatz. { $weight }
coach-post-game-pre-hand-link = { $rank }. Handspiel-Entscheidung in der Aufnahme zeigen
coach-post-game-pre-declaration-link = { $rank }. Ansage in der Aufnahme zeigen
godot-declaration-advice-start = Ansageempfehlung für mein Spiel
godot-declaration-advice-computing = Die Ansage wird aus Probespielen mit zufälligen Gegnerkarten berechnet …
godot-declaration-advice-unavailable = Die Ansageempfehlung konnte nicht berechnet werden. Frage erneut an.
godot-declaration-advice-headline = Sage { $game } an.
godot-declaration-advice-reason-grand = Grand: { $jacks } { $jacks ->
    [one] Bube
   *[other] Buben
  } und { $aces ->
    [one] ein stehendes Ass
   *[other] { $aces } stehende Asse
  }.
godot-declaration-advice-reason-trumps = { $game } als Trumpf: du hältst { $trumps } Trumpf, davon { $jacks ->
    [0] kein Bube
    [one] ein Bube
   *[other] { $jacks } Buben
  }.
godot-declaration-advice-reason-null-safe = Null: keine deiner Karten zwingt dich, einen Stich zu nehmen.
godot-declaration-advice-reason-null-risk = Null: { $losers } deiner Karten könnten dich zwingen, einen Stich zu nehmen.
godot-declaration-advice-value = Das Spiel ist in den Probespielen { $low } bis { $high } wert, dein Reizwert ist { $bid }.
godot-declaration-advice-value-fixed = Das Spiel ist { $value } wert, dein Reizwert ist { $bid }.
godot-declaration-advice-overbid = Überreizungsgefahr: In { $percent } % der Probespiele bleibt der Spielwert unter deinem Reizwert { $bid }, und das Spiel ist verloren.
godot-declaration-advice-no-overbid = Der Spielwert erreicht deinen Reizwert in jedem Probespiel.
godot-declaration-advice-win = Du gewinnst { $win } % der Probespiele.
godot-declaration-advice-announce = Mit { $level } gewinnst du { $win } % der Probespiele, ohne { $plain } %.
godot-declaration-advice-plain = Kein Schneider, Schwarz oder Ouvert: Mehr anzusagen lohnt sich in den Probespielen nicht.
godot-declaration-advice-weak = Das Spiel ist schwach: Auch diese Wahl gewinnt nur { $win } % der Probespiele.
godot-declaration-advice-other = Stattdessen { $game }: { $low } bis { $high } wert, gewinnt { $win } % der Probespiele.
godot-declaration-advice-other-close = Das ist knapp: { $game } ist { $low } bis { $high } wert und gewinnt { $win } %. Die Schätzung trennt beide nicht verlässlich.
godot-declaration-advice-partial = Nicht alle geplanten Probeverteilungen wurden fertig; die Zahlen sind unsicherer.
godot-series-advice-behind = Serie: Du liegst { $gap } Punkte zurück, noch { $games } { $games ->
    [one] Spiel
   *[other] Spiele
  }.
godot-series-advice-ahead = Serie: Du führst mit { $gap } Punkten, noch { $games } { $games ->
    [one] Spiel
   *[other] Spiele
  }.
godot-series-advice-level = Serie: Du liegst gleichauf, noch { $games } { $games ->
    [one] Spiel
   *[other] Spiele
  }.
godot-series-advice-risk = { $game } riskieren: Es gewinnt seltener ({ $win } % statt { $single } %), ist aber deine beste Chance auf Platz 1. Das sichere Spiel reicht dafür nicht.
godot-series-advice-safety = { $game } reicht: Es gewinnt öfter ({ $win } % statt { $single } %), und mit deinem Stand hältst du so am sichersten Platz 1.
godot-series-advice-even = { $game }: Es gewinnt etwa so oft wie die Wahl ohne Blick auf die Serie (beide { $win } %). Die Punkte für Gewinn und Verlust machen es aber zu deiner besten Chance auf Platz 1.
godot-series-advice-pass = In einem Einzelspiel würdest du reizen; mit deinem Stand hältst du Platz 1 am sichersten, wenn du passt.
godot-series-advice-bid = In einem Einzelspiel wäre Passen besser, aber dein Stand verlangt das Risiko.
godot-series-advice-chance = Deine Chance auf Platz 1: { $chance ->
    [good] gut
    [open] offen
   *[low] gering
  }.

coach-card-unclear = Stich { $trick }: Bei { $chosen } ist nicht klar, ob eine andere Karte besser war.
coach-card-better = Stich { $trick }: Statt { $chosen } wäre { $best } besser gewesen. { $reason }
coach-card-reason-unknown = Der Grund ist nicht sicher erkennbar.
coach-card-draw = Damit ziehst du meist Trumpf und gewinnst den Stich.
coach-card-save-trump = So bleibt dir meist ein Trumpf für einen späteren Stich.
coach-card-feed = Damit erhält dein Partner meist mehr Augen.
coach-card-cut = Damit stichst du meist die Fehlfarbe.
coach-card-guard = So bleibt meist die Deckung für deine { $card } erhalten.
coach-card-save-ace = Dein zurückgehaltenes { $card } gewinnt dann meist später einen Stich.
coach-card-count = Damit erreichst du meist { $target } Augen; vor dem Stich fehlten { $needed }.
coach-card-lead-through = Spiel { $card } durch den Alleinspieler (langer Weg): Er spielt in der Mitte, dein Partner dahinter kann mit { $top } übernehmen, falls er sie hat. Meist nimmt dann dein Partner den Stich.
coach-card-short-way = Spiel { $card } auf dem kurzen Weg zum Partner: Er spielt direkt nach dir und kann mit { $top } übernehmen, falls er sie hat, der Alleinspieler spielt zuletzt. Meist nimmt dann dein Partner den Stich.
coach-card-lead-into = Nicht in die Gabel spielen: { $ass } und { $ten } sind noch nicht gefallen und der Alleinspieler spielt direkt hinter deiner { $card }. Meist nimmt er dann den Stich.
coach-card-take-trick = Meist gewinnst du mit { $card } diesen Stich, statt ihn den Gegnern zu überlassen.
coach-card-partner-trick = Mit { $card } nimmt meist dein Partner den Stich statt des Alleinspielers.
coach-card-spare-augen = Der Stich geht so oder so an die Gegner; mit { $card } schenkst du ihnen meist weniger Augen.
coach-card-keep-card = Behältst du { $card }, gewinnt sie meist später noch einen Stich für dich.
coach-card-better-trick = Mit { $card } fällt dieser Stich für dich meist besser aus.
coach-card-later-trick = Mit { $card } zahlt sich der Unterschied meist in einem späteren Stich aus.
coach-card-null-avoid-trick = Mit { $card } musst du meist keinen späteren Stich nehmen.
coach-card-null-force-trick = Mit { $card } muss der Alleinspieler meist einen Stich nehmen.
coach-card-kept-win = Spielst du { $card }, holt { $own } meist später noch einen Stich; sonst { $taker ->
    [Trumpf] sticht ein Trumpf der Gegenseite { $own } ab.
    [Higher] geht { $own } an eine höhere Karte verloren.
   *[Discarded] musst du { $own } in einen Stich der Gegenseite werfen.
  }
coach-card-kept-partner = Spielst du { $card }, kommt { $own } meist später in einen Stich deines Partners; sonst { $taker ->
    [Trumpf] sticht ein Trumpf der Gegenseite { $own } ab.
    [Higher] geht { $own } an eine höhere Karte verloren.
   *[Discarded] musst du { $own } in einen Stich der Gegenseite werfen.
  }
coach-card-now-win = Jetzt gespielt holt { $card } meist den Stich; später { $taker ->
    [Trumpf] sticht sie ein Trumpf der Gegenseite ab.
    [Higher] geht sie an eine höhere Karte verloren.
   *[Discarded] musst du sie in einen Stich der Gegenseite werfen.
  }
coach-card-now-partner = Jetzt gespielt landet { $card } meist im Stich deines Partners; später { $taker ->
    [Trumpf] sticht sie ein Trumpf der Gegenseite ab.
    [Higher] geht sie an eine höhere Karte verloren.
   *[Discarded] musst du sie in einen Stich der Gegenseite werfen.
  }
coach-card-later-ruff = Mit { $card } behältst du meist { $trumpf } und stichst damit, wenn später { $suit } kommt.
coach-card-this-turn = Mit { $card } geht dieser Stich meist an deine Seite.
coach-card-this-augen = Mit { $card } holt deine Seite in diesem Stich meist mehr Augen.
coach-card-this-give = Mit { $card } gibst du in diesem Stich meist weniger Augen ab.
coach-card-null-caught = Mit { $card } bleibst du meist ohne Stich; sonst musst du mit { $own } einen nehmen.
coach-card-null-catches = Mit { $card } muss der Alleinspieler meist den Stich nehmen, in den du { $own } legst.
coach-contrast-trumps = Mit { $best } als Trumpf hast du { $better ->
    [one] einen Trumpf
   *[other] { $better } Trümpfe
  }, mit { $chosen } { $own ->
    [0] keinen
    [one] nur einen
   *[other] nur { $own }
  }.
coach-contrast-losers = In { $best } hast du { $better ->
    [0] keinen
    [one] einen
   *[other] { $better }
  } Verlierer, in { $chosen } { $own ->
    [one] einen
   *[other] { $own }
  }.
coach-contrast-suit-over-grand = Als Grand hast du { $jacks ->
    [0] keinen Buben
    [one] nur einen Buben
   *[other] nur { $jacks } Buben
  } und { $tops ->
    [0] kein stehendes Ass
    [one] ein stehendes Ass
   *[other] { $tops } stehende Asse und Zehnen
  }; mit { $best } als Trumpf stechen { $better } Karten.
coach-contrast-grand-cards = Als Grand hast du { $jacks ->
    [0] keinen Buben
    [one] einen Buben
   *[other] { $jacks } Buben
  } und { $tops ->
    [0] kein stehendes Ass
    [one] ein stehendes Ass
   *[other] { $tops } stehende Asse und Zehnen
  }; mit { $chosen } als Trumpf { $own ->
    [0] wäre keine Karte
    [one] wäre nur eine Karte
   *[other] wären nur { $own } Karten
  } Trumpf.
coach-contrast-grand-as-safe = Als Grand hast du { $jacks } Buben und { $tops } stehende Asse und Zehnen: Er gewinnt damit mindestens so oft wie { $chosen } und zählt mehr.
coach-contrast-null-safe = In { $chosen } hast du { $own ->
    [0] keinen
    [one] einen
   *[other] { $own }
  } Verlierer, im Null { $risk ->
    [0] zwingt dich keine Karte zu einem Stich.
    [one] kann dich nur { $cards } zum Stich zwingen.
   *[other] können dich nur { $cards } zum Stich zwingen.
  }
coach-contrast-null-risk = Im Null kann dich { $card } zum Stich zwingen; mit { $best } als Trumpf { $trumps ->
    [one] sticht eine Karte.
   *[other] stechen { $trumps } Karten.
  }
coach-contrast-null-risk-grand = Im Null kann dich { $card } zum Stich zwingen; als Grand hast du { $jacks ->
    [0] keinen Buben
    [one] einen Buben
   *[other] { $jacks } Buben
  } und { $tops ->
    [0] kein stehendes Ass.
    [one] ein stehendes Ass.
   *[other] { $tops } stehende Asse und Zehnen.
  }
coach-contrast-loses-less = Mit { $best } verlierst du billiger: Eine Niederlage kostet { $better } Punkte, mit { $chosen } { $own }.
coach-contrast-wins-more = { $best } gewinnt mit diesen Karten öfter als { $chosen }.
coach-contrast-points-more = { $best } bringt mit diesen Karten im Schnitt mehr Punkte als { $chosen }.

## Table header, seat roles and card state (#726)

header-no-bid = Noch kein Gebot
header-trick = Stich { $number }/10
role-declarer = Alleinspieler
role-defender = Gegenspieler
card-recommended = Empfehlung des Coachs
card-legal = spielbar
card-illegal = nicht spielbar


mistakes-entry = Meine Fehler ({ $count })
mistakes-none = Noch keine eigenen Stellungen. Nach einer Partie mit eingeschaltetem Coach und fertiger Nachbesprechung erscheinen hier Karten, für die eine bessere Karte gefunden wurde.
mistakes-intro = Meine Fehler: Spiele Stellungen aus deinen eigenen Partien nach, in denen die Nachbesprechung eine bessere Karte als die gespielte fand. Zuerst wird nach einer Karte gefragt; danach folgen die bessere Karte und der Grund.
mistakes-banner = Meine Fehler, { $number } von { $count }
mistakes-skipped = Du hast die Antwort ohne Kartenwahl aufgedeckt.
mistakes-correct = Du hast { $given } gewählt, die Karte, die die Nachbesprechung bevorzugte.
mistakes-other = Du hast { $given } gewählt; die Nachbesprechung bevorzugte { $better }.
mistakes-limits = Gezählt wird nur, was du hier geantwortet hast. Es ist ein Modellvergleich mit der damals gespielten Karte, kein Beweis, dass keine andere Karte gleich gut ist.
series-standing-gaps = Abstand zu Platz 1: { $gaps }
series-standing-games = Noch { $games } { $games ->
    [one] Spiel
   *[other] Spiele
  }.
series-decision-title = Serienentscheidungen
series-decision-note = Für den Stand der Serie gab es hier eine klar bessere Wahl.
series-decision-kind-bid = Dein Reizen
series-decision-kind-hand = Hand oder Skat aufnehmen
series-decision-kind-declaration = Deine Ansage
series-decision-risk = Spiel { $game }: { $kind } war für deinen Stand zu sicher.
series-decision-safety = Spiel { $game }: { $kind } war für deinen Stand zu riskant.
series-decision-overbid = Spiel { $game }: Du hast höher gereizt, als dein Stand es erlaubt.
series-decision-chance = Chance auf Platz 1: so { $own ->
    [good] gut
    [open] offen
   *[low] gering
  }, mit der anderen Wahl { $better ->
    [good] gut
    [open] offen
   *[low] gering
  }.
series-decision-chance-pass = Chance auf Platz 1 mit der anderen Wahl: { $better ->
    [good] gut
    [open] offen
   *[low] gering
  }.
series-mistakes-title = Wiederkehrende Fehler dieser Serie
series-mistakes-note = So oft hat die Nachbesprechung eine Entscheidung dieses Musters genannt.
series-mistake-line = { $pattern } ({ $role }): { $count }× in { $games } Spielen
series-mistake-line-open = { $pattern }: { $count }× in { $games } Spielen
series-role-declarer = als Alleinspieler
series-role-defender = in der Verteidigung
series-mistake-link = Spiel { $game } in der Aufnahme zeigen
series-mistake-drill = Diese Fehler üben ({ $count })
series-mistake-drill-all = Meine Fehler üben (alle { $count })
series-pattern-card-gap = Eine bessere Karte gab es, ohne erkennbares Muster
series-pattern-null-stay-under = Null: nicht unter die gespielte Karte gegangen
series-pattern-null-keep-guard = Null: Deckungskarte nicht behalten
series-pattern-null-shed-high = Null: höhere Karte nicht abgeworfen
series-pattern-null-partner = Null: Stich des Partners nicht beachtet
series-pattern-null-lead-short = Null: kurze Farbe nicht ausgespielt
series-pattern-draw-trump = Trumpf zu spät gezogen
series-pattern-save-trump = Trumpf zu früh ausgegeben
series-pattern-feed-partner = Dem Partner zu wenig Augen gegeben
series-pattern-guard-ten = Zehn nicht gedeckt
series-pattern-cut = Nicht gestochen
series-pattern-save-ace = Ass nicht aufgehoben
series-pattern-count-points = Augenziel verfehlt
series-pattern-lead-through = Nicht durch den Alleinspieler gespielt
series-pattern-short-way = Nicht den kurzen Weg zum Partner gespielt
series-pattern-lead-into = In die Gabel gespielt
series-pattern-take-trick = Stich nicht genommen
series-pattern-partner-trick = Dem Partner den Stich nicht überlassen
series-pattern-spare-augen = Augen an die Gegner geschenkt
series-pattern-keep-card = Karte zu früh ausgespielt
series-pattern-better-trick = Stich schlechter gespielt
series-pattern-later-trick = Karte mit späterem Nutzen verfehlt
series-pattern-null-avoid-trick = Null: späteren Stich nicht vermieden
series-pattern-null-force-trick = Null: Alleinspieler nicht zum Stich gezwungen
series-pattern-bidding-gap = Reizen: klar schwächere Entscheidung
series-pattern-bid-over-limit = Über die Reizgrenze der Hand gereizt
series-pattern-bid-passed-playable = Eine spielbare Hand gepasst
series-pattern-hand-missed = Hand nicht gespielt, obwohl besser
series-pattern-hand-unneeded = Hand gespielt, obwohl der Skat besser war
series-pattern-declaration-game = Weniger geeignetes Spiel angesagt
series-pattern-declaration-announcement = Ansage mit ungünstigem Einsatz
series-pattern-discard-gap = Drücken: klar schwächere Karten gedrückt
series-pattern-discard-void = Drücken: Farbe nicht frei gemacht
series-pattern-discard-secured-points = Drücken: zu wenig Augen gedrückt
series-pattern-discard-guarded-ten = Drücken: Zehn von ihrem Ass getrennt
series-pattern-discard-loose-ten = Drücken: Zehn ohne Ass behalten
series-pattern-discard-kept-trumps = Drücken: Trümpfe nicht behalten
series-pattern-discard-null-higher = Drücken für ein Null: höhere Karte behalten
coach-card-null-guard = So behältst du meist die { $guard } als Deckung für deine { $high }.
coach-card-null-shed = So wirst du meist die höhere Karte los und behältst die { $low }.
coach-card-null-partner = Meist gewinnt dann dein Partner diesen Stich und der Alleinspieler später einen Stich.
coach-card-null-short = Der Alleinspieler kann höchstens { $count } Karte(n) dieser Farbe haben; meist muss er einen Stich nehmen.
coach-card-null-under = Damit bleibst du unter der bereits liegenden { $higher } und nimmst diesen Stich meist nicht.
null-defence-play = Spiel { $card }.
null-defence-rank = { $rank ->
    [0] die Sieben
    [1] die Acht
    [2] die Neun
    [3] die Zehn
    [4] den Buben
    [5] die Dame
    [6] den König
   *[7] das Ass
}
null-defence-and = { $first } und { $last }
null-defence-open = Er hat in { $suit } nur { $cards }.
null-defence-open-none = Er hat { $suit ->
        [Eichel] keine
        [Schellen] keine
       *[other] kein
    } { $suit } mehr.
null-defence-word-certain = sicher
null-defence-word-verylikely = sehr wahrscheinlich
null-defence-word-rather = eher
null-defence-forced = Du hast nur diese eine Karte.
null-defence-equal = Egal welche: { $cards } liegen direkt nebeneinander.
null-defence-stay-under = Er liegt mit { $other } vorn: Bleib darunter.
null-defence-go-over = Darunter kann er nicht bleiben: Er muss darüber.
null-defence-go-over-likely = Er hat { $word } in { $suit } nur höhere Karten und muss dann darüber.
null-defence-dont-overtake = Lass { $other } deines Partners liegen, dann kommt er schwerer darunter.
null-defence-continue = Dein Partner hat { $suit } angespielt: klein weiterspielen.
null-defence-void = Deine letzte in { $suit }: Danach kannst du dort abwerfen.
null-defence-clear-high = So wirst du die höhere los; { $keep } behältst du.
null-defence-strip = Dafür muss er eine kleine in { $suit } hergeben.
null-defence-strip-likely = Dafür gibt er { $word } eine kleine in { $suit } her.
null-defence-shed-high = Die höchste geht weg, solange es nichts kostet.
null-defence-keep-low = So behältst du { $keep }, um darunter zu bleiben.
null-defence-keep-high = Dieser Stich geht nicht an ihn: { $keep } hebst du auf.
null-defence-keep-high-likely = Dieser Stich geht { $word } nicht an ihn: { $keep } hebst du auf.
null-defence-low = Deine kleinste in { $suit }: Darunter kommt er schwer.
null-defence-declarer-void = Er hat { $suit ->
        [Eichel] keine
        [Schellen] keine
       *[other] kein
    } { $suit } mehr: So wirst du die Karte los.
null-defence-declarer-void-likely = Er hat { $word } { $suit ->
        [Eichel] keine
        [Schellen] keine
       *[other] kein
    } { $suit } mehr: So wirst du die Karte los.
null-defence-holds = Richtig gespielt, ist es nicht mehr zu schlagen: dein bester Versuch.
null-defence-holds-likely = Wohl nicht mehr zu schlagen: dein bester Versuch.
null-defence-beating = Spielt ihr richtig, nimmt er noch einen Stich.
null-defence-beating-likely = Spielt ihr richtig, nimmt er wohl noch einen Stich.
null-declarer-danger = Gefährlich ist { $suit }.
null-declarer-takes-trick = Egal womit: Jede Karte nimmt diesen Stich, das Null ist verloren.
null-declarer-highest-under = Deine höchste Karte, die noch unter { $other } bleibt.
null-declarer-under = Damit bleibst du unter { $other }.
null-declarer-over = Darunter bleibst du nicht: die kleinste, vielleicht geht noch jemand darüber.
null-declarer-over-higher = Darunter bleibst du nicht: Vielleicht geht noch jemand darüber.
null-declarer-throw-risk = Wirf die gefährliche Karte ab: In { $suit } fehlen dir kleine darunter.
null-declarer-void = Deine letzte in { $suit }: Dort kann dich keiner mehr fangen.
null-declarer-discard = Die kannst du jetzt gefahrlos abwerfen.
null-declarer-lead-safe = { $suit } zuerst: Dort kannst du immer darunter bleiben.
null-declarer-lead-safe-risky = { $suit } ist sicher: zuerst spielen, { $risky } hebst du auf.
null-declarer-lead-under = { $count ->
        [0] Darunter liegt nichts mehr: Wer { $suit } hat, muss darüber.
        [1] Darunter liegt nur noch eine Karte in { $suit }.
        [2] Darunter liegen nur noch zwei Karten in { $suit }.
       *[other] Sicher ist kein Anspiel: Darunter liegen noch { $count } Karten in { $suit }.
    }
null-declarer-safe = Das Null kannst du nicht mehr verlieren.
null-declarer-safe-likely = Wohl nicht mehr zu verlieren.
null-declarer-lost = Gegen richtiges Spiel ist es verloren: dein bester Versuch.
null-declarer-lost-likely = Wohl verloren: dein bester Versuch.
coach-null-unclear = Es ist nicht klar, welche Karte hier besser ist.
training-group-Hand = Blatt und Spielwert
training-group-Trumpf = Trumpf
training-group-Reading = Gegner lesen
training-group-Defence = Verteidigung und Ausspiel
training-group-Null = Null
training-group-Augen = Augen
training-group-More = Weitere

theme-group-cards = Kartenspiel
theme-draw-trumpf = Trumpf ziehen oder nicht
theme-schmieren = Schmieren
theme-play-through = Durch den Alleinspieler spielen
theme-guard-ten = Zehn blank / Stopper halten
theme-count-points = Bis 61 und 90 zählen
theme-null-play = Null spielen
theme-null-stay-under = Bleib mit { $card } drunter: { $higher } liegt höher.
theme-null-shed-high = Weg mit { $card }, behalte { $low }: Damit kommst du später drunter.
theme-null-keep-guard = Behalte { $guard } als Deckung für { $high }.
theme-null-throw-off = Du kannst nicht bedienen: Wirf { $card } ab, sonst bleibst du später damit hängen.
theme-null-avoid = Spiel { $card }: Damit kommst du am ehesten auch durch die späteren Stiche.
theme-null-leave-partner = Lass deinem Partner den Stich: So habt ihr die bessere Chance, den Alleinspieler noch zum Stich zu bringen.
theme-null-leave-declarer = Bleib mit { $card } drunter: Dann gehört der Stich ihm.
theme-null-lead = Spiel { $card }: In { $suit } bleibt er nur mit { $below } drunter. Hat er davon keine, aber eine höhere, muss er drüber.
theme-null-lead-only-higher = Spiel { $card }: In { $suit } kann er nur noch höhere Karten haben. Bedient er, muss er drüber.
theme-null-keep-low = Spiel { $card } und behalte { $keep }: Unter { $keep } bleibt er nur mit { $below }. Spielst du { $keep } später aus und er hat davon keine, aber eine höhere, muss er drüber.
theme-null-keep-low-only-higher = Spiel { $card } und behalte { $keep }: In { $suit } kann er nur noch höhere Karten haben. Spielst du { $keep } später aus und er bedient, muss er drüber.
theme-null-force = Spiel { $card }: So hast du die beste Chance, dass er noch einen Stich nehmen muss.
theme-open-hand = Offene Karten des Alleinspielers: { $cards }
theme-banner = { $theme }, { $number } von { $count }
theme-own = Diese Stellung stammt aus einer deiner Partien.
theme-question = Welche Karte spielst du? Klick sie in deiner Hand an.
theme-correct = Richtig: { $better }.
theme-close = Mit { $given } liegst du fast gleichauf; der Coach spielt { $better }.
theme-other = Der Coach spielt { $better }, nicht { $given }.
theme-skipped = Der Coach spielt { $better }.
theme-deciding = Entscheidend: { $cards }
theme-played = In deiner Partie hast du { $card } gespielt.
theme-none = Zu diesem Thema liegt gerade keine Stellung vor.
theme-reason-draw = Zieh die Trümpfe: Du holst dir die fehlenden Trümpfe, bevor sie dir Stiche nehmen.
theme-reason-save-trump = Heb den Trumpf auf: Er gewinnt dir später einen Stich.
theme-reason-feed = Schmier: Dein Partner gewinnt den Stich, und die Augen bleiben bei euch.
theme-reason-guard = Halte die Deckung für deine { $card }, bis das Ass der Farbe gefallen ist.
theme-reason-through = Spiel { $card } durch den Alleinspieler: Dein Partner hinter ihm kann mit { $top } übernehmen, falls er sie hat.
theme-reason-count = Du brauchst { $target } Augen; vor diesem Stich fehlten dir noch { $needed }.
theme-reason-short-way = Spiel { $card } auf dem kurzen Weg: Dein Partner spielt direkt nach dir und kann mit { $top } übernehmen, der Alleinspieler spielt zuletzt.
theme-reason-save-ace = Heb dein { $card } als Stopper auf: Es gewinnt dir später einen Stich.
theme-recent = { $theme }: { $matched } von { $answered } zuletzt richtig
theme-recent-none = { $theme }: noch keine Antwort
theme-recent-latest = Zuletzt, neueste zuerst: { $marks }
drill-verdict-right = Richtig.
drill-verdict-close = Fast gleichauf.
drill-verdict-other = Nicht ganz: Du hast { $given } gewählt.
drill-bid-up-to = Bis { $value } reizen
drill-limit-picker = Höchstes Gebot
drill-end = Beenden
drill-other = Andere Karte zeigen
drill-older = Bisherige Stiche
drill-older-winner = { $who ->
    [you] an dich
   *[other] an { $player }
  }
drill-example = zum Beispiel so
drill-line-own = Deine Karte: { $card }
drill-line-better = Die bessere Karte: { $card }
drill-trick-to = { $who ->
    [you] Der Stich geht an dich, { $augen } Augen
   *[other] Der Stich geht an { $player }, { $augen } Augen
  }
drill-skat = Dein Skat: { $card }
theme-again = nochmal üben

# Training der Vorspiel-Themen (#797)
pre-group = Vor dem Spiel
pre-bid-limit = Reizen nach Blattwert
pre-hand-or-skat = Hand oder aufnehmen
pre-discard = Drücken
pre-null = Null: welches Spiel?
pre-kontra = Kontra
pre-own = Diese Stellung stammt aus einer deiner Partien.
pre-question-bid-limit = Wie hoch reizt du mit diesem Blatt? Wähle dein höchstes Gebot oder passe.
pre-question-hand = Spielst du Hand oder nimmst du den Skat auf?
pre-question-discard = Welche zwei Karten kommen in den Skat? Klick sie in deiner Hand an und bestätige.
pre-question-null = Welches Spiel spielst du mit diesem Blatt?
pre-question-kontra = Sagst du Kontra?
pre-question-re = Antwortest du mit Re?
pre-pass = Passen
pre-hand-yes = Hand
pre-hand-no = Skat aufnehmen
pre-kontra-yes = Kontra
pre-kontra-no = Kein Kontra
pre-re-yes = Re
pre-re-no = Kein Re
pre-correct = Richtig: { $better }.
pre-other = Der Coach antwortet { $better }, nicht { $given }.
pre-skipped = Der Coach antwortet { $better }.
pre-played = In deiner Partie hast du { $answer } gewählt.
pre-recent = { $theme }: { $matched } von { $answered } zuletzt richtig
pre-recent-none = { $theme }: noch keine Antwort
pre-again = nochmal üben
pre-mistakes-entry = Meine Vorspiel-Fehler ({ $count })
pre-mistakes-intro = Spiele klare Entscheidungen zu Reizen, Hand, Drücken, Spielwahl und Kontra aus deinen eigenen Partien nach. Du antwortest zuerst; danach folgen die Antwort des Coaches und der Grund.
pre-mistakes-none = Noch keine eigenen Vorspiel-Stellungen. Nach einer Partie mit eingeschaltetem Coach und fertiger Nachbesprechung erscheinen hier klare Lücken bei Reizen, Hand, Drücken, Spielwahl oder Kontra.
pre-none = Zu diesem Thema liegt gerade keine Stellung vor.


# Count line of a requested card recommendation (#769)
coach-count-win = { $who ->
    [declarer] Du hast
   *[defender] Du und dein Partner habt
} { $own } Augen. Für { $target } fehlen { $need }.
coach-count-schneider = { $who ->
    [declarer] Du hast
   *[defender] Du und dein Partner habt
} { $own } Augen und damit gewonnen. Schneider gibt es ab { $target }: es fehlen { $need }.
coach-count-save = { $who ->
    [declarer] Du hast
   *[defender] Du und dein Partner habt
} { $own } Augen; das Spiel ist nicht mehr zu gewinnen. Vor Schneider schützen { $target } Augen: es fehlen { $need }.
coach-count-free = { $who ->
    [declarer] Du hast
   *[defender] Du und dein Partner habt
} { $own } Augen: Schneider ist abgewendet.
coach-count-done = { $who ->
    [declarer] Du hast
   *[defender] Du und dein Partner habt
} { $own } Augen: Sieg und Schneider sind erreicht.
coach-count-out = Noch draußen: { $out } Augen.
coach-count-out-cards = Noch draußen: { $out } Augen, darunter { $cards }.
coach-count-secures = Mit { $card } sicherst du { $after } Augen (Stich: { $trick }): { $goal ->
    [win] die { $target } sind erreicht.
    [schneider] Schneider ({ $target }) ist erreicht.
   *[save] der Schneider ist abgewendet (ab { $target }).
}
coach-count-gains = Mit { $card } holst du den Stich ({ $trick }) und hast danach { $after } Augen.
coach-count-secures-least = { $who ->
    [declarer] Mit { $card } ist dir der Stich sicher
   *[defender] Mit { $card } bleibt der Stich sicher bei euch
}; { $who ->
    [declarer] du hast
   *[defender] ihr habt
} dann mindestens { $after } Augen: { $goal ->
    [win] die { $target } sind erreicht.
    [schneider] Schneider ({ $target }) ist erreicht.
   *[save] der Schneider ist abgewendet (ab { $target }).
}
coach-count-gains-least = { $who ->
    [declarer] Mit { $card } ist dir der Stich sicher
   *[defender] Mit { $card } bleibt der Stich sicher bei euch
}; { $who ->
    [declarer] du hast
   *[defender] ihr habt
} dann mindestens { $after } Augen.
coach-count-gives = Mit { $card } geht der Stich { $who ->
    [declarer] an die Gegner
   *[defender] an den Alleinspieler
}; es bleibt bei { $own } Augen.
coach-count-partner = Nur dein Partner kann den Stich noch holen; dann habt ihr mindestens { $if_won } Augen, sonst bleibt es bei { $own }.
coach-count-open = Gewinnt { $card } den Stich, stehst du bei mindestens { $if_won } Augen, sonst bei { $own }. Es spielt noch jemand nach dir; sicher ist das nicht.
coach-count-open-reach = Gewinnt { $card } den Stich, stehst du bei mindestens { $if_won } Augen und hast { $goal ->
    [win] die { $target }.
    [schneider] Schneider ({ $target }).
   *[save] die { $target }, also keinen Schneider.
} Sicher ist dir der Stich aber nicht.
coach-card-count-card = Mit { $card } erreichst du meist { $target } Augen; vor dem Stich fehlten { $needed }.

# Club game entry (#794): messages of the entry steps
entry-error-hand-size = Die eigene Hand braucht genau zehn verschiedene Karten ({ $count } gewählt).
entry-error-already-started = Hand und Reizen lassen sich nicht mehr ändern, sobald Schritte eingegeben sind.
entry-error-wrong-seat = Falsche Reihenfolge: Jetzt ist { $expected } dran, nicht { $found }.
entry-error-game-over = Das Spiel ist zu Ende; es passt kein weiterer Schritt.
entry-error-card-used-twice = { $card } wurde schon gespielt oder genannt.
entry-error-card-in-own-hand = { $card } liegt auf deiner Hand; ein anderer Spieler kann sie nicht gespielt haben.
entry-error-shown-void = { $seat } hat die Farbe von { $card } schon einmal nicht bedient und kann sie nicht mehr haben.
entry-error-skat-required = Als Alleinspieler nenne die beiden aufgenommenen Skat-Karten.
entry-error-skat-not-known = Nur du selbst als Alleinspieler kennst den aufgenommenen Skat.
entry-error-skat-invalid = Der Skat braucht zwei verschiedene Karten, die nicht auf deiner Hand liegen.
entry-error-discard-required = Als Alleinspieler nenne die beiden gedrückten Karten.
entry-error-discard-not-known = Nur du selbst als Alleinspieler kennst das Gedrückte; es ergibt sich aus den Stichen.
entry-error-bid-result = Dieser Reizwert passt nicht zu diesem Alleinspieler.
entry-error-nothing-to-undo = Es gibt nichts zurückzunehmen.
entry-error-inconsistent = Die Karten passen nicht zusammen: Die Stiche widersprechen sich oder den bekannten Karten.
entry-error-ouvert-hand-unknown = Bei einem Ouvert-Spiel, das du verteidigst, werden alle Karten des Alleinspielers gebraucht. Gib das ganze Spiel ein.
entry-error-series = Der Serienstand braucht Punkte von höchstens ±99999 und höchstens 99 weitere Spiele.
entry-error-recording = Aus der Eingabe lässt sich keine Aufzeichnung erstellen.

godot-entry-open = Spiel eingeben
godot-entry-title = Vereinsspiel
godot-entry-undo = Zurücknehmen
godot-entry-new = Neues Spiel
godot-entry-save = Speichern
godot-entry-review = Auswerten
godot-entry-review-partial = Rest unbekannt – auswerten
godot-entry-close = Schließen
godot-entry-series = Serienstand
godot-entry-series-title = Serienstand vor diesem Spiel
godot-entry-series-hint = Punkte nach Seeger-Fabian vom Spielzettel. Damit urteilt die Auswertung nach dem Stand der Serie, sonst wie im Einzelspiel.
godot-entry-series-games = Spiele danach
godot-entry-series-apply = Übernehmen
godot-entry-series-clear = Ohne Stand
godot-entry-series-summary = Serie { $own } : { $left } : { $right }, danach { $count ->
    [one] noch 1 Spiel
   *[other] noch { $count } Spiele
}
godot-entry-seat = Du sitzt in:
godot-entry-hand = Klicke deine zehn Karten an ({ $count }/10).
godot-entry-result = Reizergebnis
godot-entry-sequence = Reizfolge
godot-entry-declarer = Alleinspieler:
godot-entry-bid-result = Wer hat das Reizen gewonnen, und mit welchem Wert?
godot-entry-pick-declarer = Wähle zuerst den Alleinspieler.
godot-entry-bid-turn = Reizen: { $player } ist dran.
godot-entry-skat-own = Klicke die zwei aufgenommenen Skat-Karten an, oder wähle „Handspiel“.
godot-entry-skat-other = { $player }: Handspiel oder Skat aufgenommen?
godot-entry-hand-game = Handspiel
godot-entry-took-skat = Skat aufgenommen
godot-entry-discard = Klicke die zwei gedrückten Karten an.
godot-entry-announce = { $player }: Welches Spiel wurde angesagt?
godot-entry-schneider = Schneider angesagt
godot-entry-schwarz = Schwarz angesagt
godot-entry-ouvert = Ouvert
godot-entry-play = Stich { $trick }: Welche Karte? ({ $player } ist dran)
godot-entry-call = Ansage: { $player } ist dran.
godot-entry-complete = Das Spiel ist vollständig eingegeben.
godot-entry-passed-in = Alle haben gepasst – hier gibt es nichts auszuwerten.
godot-entry-skat = Skat: { $cards }
godot-entry-kept-superfluous = { $step } gibt es so nicht mehr. Streiche die Eingabe oder ändere die frühere; { $count ->
    [one] eine Eingabe ab hier bleibt gespeichert.
   *[other] { $count } Eingaben ab hier bleiben gespeichert.
}
godot-entry-play-own = Stich { $trick }: Welche Karte hast du gespielt?
godot-entry-call-own = Ansage: Du bist dran.
godot-entry-bid-turn-own = Reizen: Du bist dran.
godot-entry-change = Ändern:
godot-entry-change-hand = Hand
godot-entry-change-bidding = Reizen
godot-entry-change-skat = Skat
godot-entry-change-discard = Gedrücktes
godot-entry-change-announce = Ansage
godot-entry-remove-call = { $call } streichen
godot-entry-cancel = Abbrechen
godot-entry-fixing = Korrektur – { $prompt }
godot-entry-fix-hand = Korrektur: Welche Karte deiner Hand ist falsch?
godot-entry-fix-hand-new = Korrektur: Welche Karte hattest du statt { $card }?
godot-entry-fix-result = Korrektur: Wer hat das Reizen gewonnen, und mit welchem Wert?
godot-entry-fix-call = Korrektur: Welches Gebot ist falsch?
godot-entry-held = ja
godot-entry-enter-sequence = Reizfolge eingeben
godot-entry-step-card = Stich { $trick }: { $card }
godot-entry-kept-waiting = { $count ->
    [one] Eine spätere Eingabe ist gespeichert und kommt zurück, sobald sie passt.
   *[other] { $count } spätere Eingaben sind gespeichert und kommen zurück, sobald sie passen.
}
godot-entry-kept-broken = { $step } passt nicht mehr: { $reason } Gib ein, was wirklich war; { $count ->
    [one] eine Eingabe ab hier bleibt gespeichert.
   *[other] { $count } Eingaben ab hier bleiben gespeichert.
}
godot-entry-remove-step = Diese Eingabe streichen
godot-entry-drop-kept = Gespeicherte verwerfen ({ $count })
godot-entry-reseated = Durch die Korrektur gehören spätere Karten jetzt anderen Spielern – bitte prüfe die Stiche.
godot-entry-kontra-sequence = Fehlt die Kontra-Taste, gib unter „Ändern: Reizen“ die Reizfolge statt des Ergebnisses ein; deine Eingaben bleiben erhalten.

# Ablauf eines Stichs am Tisch (#831)
godot-setting-trick-pause = Fertiger Stich bleibt liegen
godot-trick-pause-time = Stich bleibt { $seconds ->
    [one] { $seconds } Sekunde
   *[other] { $seconds } Sekunden
}
godot-trick-pause-click = Stich bleibt bis zum Klick
godot-setting-animations = Karten bewegen
godot-trick-taken = { $who ->
    [you] Dein Stich.
   *[other] Stich an { $player }.
}
godot-trick-last-shown = { $who ->
    [you] Letzter Stich: Er ging an Dich.
   *[other] Letzter Stich: Er ging an { $player }.
}
godot-pile = { $who ->
    [you] Deine Stiche: { $count }.
   *[other] Stiche von { $player }: { $count }.
}
godot-pile-open = Letzten Stich ansehen.

# „Mein Skat“ (#867): Fortschritt aus echten Partien
progress-empty = Spiel ein paar Partien, dann steht hier, was dich am meisten kostet.
progress-unjudged = Zu deinen letzten Spielen fehlt die Nachbesprechung. Lass den Coach eingeschaltet, dann steht hier, was dich am meisten kostet.
progress-no-repeat = { $games ->
    [one] In deinem letzten Spiel wiederholt sich kein klarer Fehler.
   *[other] In deinen letzten { $games } Spielen wiederholt sich kein klarer Fehler.
}
progress-practise = Üben
progress-who-declarer = { " " }als Alleinspieler
progress-who-defender = { " " }als Gegenspieler
progress-damaged = Die Datei mit deinen Spielen ist beschädigt und bleibt unverändert. Neue Spiele werden nicht gespeichert.
progress-results = Deine Spiele
progress-compare = Die letzten 20 Spiele und die 20 davor
progress-too-few = Noch zu wenige Spiele für einen Vergleich.
progress-games = { $games ->
    [one] Dein letztes Spiel
   *[other] Deine letzten { $games } Spiele
}
progress-declarer = Als Alleinspieler gewonnen: { $won } von { $played }
progress-defender = Als Gegenspieler gewonnen: { $won } von { $played }
progress-points = Punkte je Spiel: { $points }
progress-share = Alleinspieler warst du in { $played } von { $games } Spielen
progress-before-won = davor { $won } von { $played }
progress-before-points = davor { $points }
progress-before-share = davor { $played } von { $games }
progress-better = besser geworden
progress-worse = schlechter geworden
progress-same = etwa gleich
progress-mistakes = Klare Fehler
progress-mistakes-none = Keine klaren Fehler.
progress-mistake = { $mistake }: { $count }-mal
progress-mistake-before = davor { $count }-mal
progress-rarer = seltener
progress-oftener = häufiger
progress-pattern-kontra-gap = Kontra oder Re falsch eingeschätzt
progress-club = Eingegebene Vereinsspiele
progress-club-line = { $games ->
    [one] Ein Spiel
   *[other] { $games } Spiele
}. Als Alleinspieler gewonnen: { $won } von { $played }. Als Gegenspieler gewonnen: { $defwon } von { $defplayed }.
progress-drills = Deine Übungen
progress-delete = Meine Daten löschen …
progress-delete-confirm = Alle gespeicherten Spielergebnisse und Übungen auf diesem Computer löschen? Deine gespeicherten Aufnahmen bleiben erhalten.
progress-delete-failed = Die Daten konnten nicht gelöscht werden.
progress-top-card-gap = Du spielst{ $who } zu oft eine schwächere Karte: { $count }-mal in { $games } Spielen
progress-top-null-stay-under = Du bleibst beim Null{ $who } zu oft nicht unter der gespielten Karte: { $count }-mal in { $games } Spielen
progress-top-null-keep-guard = Du gibst beim Null{ $who } zu oft deine Deckung auf: { $count }-mal in { $games } Spielen
progress-top-null-shed-high = Du behältst beim Null{ $who } zu oft hohe Karten, statt sie abzuwerfen: { $count }-mal in { $games } Spielen
progress-top-null-partner = Du übersiehst beim Null{ $who } zu oft, dass dein Partner den Stich nehmen kann: { $count }-mal in { $games } Spielen
progress-top-null-lead-short = Du spielst beim Null{ $who } zu oft nicht die kurze Farbe aus: { $count }-mal in { $games } Spielen
progress-top-null-avoid-trick = Du nimmst beim Null{ $who } zu oft Stiche, die du vermeiden kannst: { $count }-mal in { $games } Spielen
progress-top-null-force-trick = Du lässt beim Null{ $who } den Alleinspieler zu oft entkommen: { $count }-mal in { $games } Spielen
progress-top-draw-trump = Du ziehst{ $who } zu oft Trumpf zu spät: { $count }-mal in { $games } Spielen
progress-top-save-trump = Du gibst{ $who } zu oft Trumpf zu früh aus: { $count }-mal in { $games } Spielen
progress-top-feed-partner = Du schmierst{ $who } deinem Partner zu oft zu wenig: { $count }-mal in { $games } Spielen
progress-top-guard-ten = Du gibst{ $who } zu oft die Deckung deiner Zehn auf: { $count }-mal in { $games } Spielen
progress-top-cut = Du stichst{ $who } zu oft nicht, obwohl es sich lohnt: { $count }-mal in { $games } Spielen
progress-top-save-ace = Du spielst{ $who } zu oft ein Ass zu früh: { $count }-mal in { $games } Spielen
progress-top-count-points = Du verfehlst{ $who } zu oft dein Augenziel: { $count }-mal in { $games } Spielen
progress-top-lead-through = Du spielst{ $who } zu oft nicht durch den Alleinspieler: { $count }-mal in { $games } Spielen
progress-top-short-way = Du nutzt{ $who } zu oft den kurzen Weg zum Partner nicht: { $count }-mal in { $games } Spielen
progress-top-lead-into = Du spielst{ $who } zu oft in die Gabel des Alleinspielers: { $count }-mal in { $games } Spielen
progress-top-take-trick = Du lässt{ $who } zu oft einen Stich liegen: { $count }-mal in { $games } Spielen
progress-top-partner-trick = Du nimmst{ $who } deinem Partner zu oft den Stich weg: { $count }-mal in { $games } Spielen
progress-top-spare-augen = Du schenkst{ $who } den Gegnern zu oft Augen: { $count }-mal in { $games } Spielen
progress-top-keep-card = Du spielst{ $who } zu oft eine wichtige Karte zu früh: { $count }-mal in { $games } Spielen
progress-top-better-trick = Du holst{ $who } zu oft zu wenig aus einem Stich: { $count }-mal in { $games } Spielen
progress-top-later-trick = Du gibst{ $who } zu oft eine Karte her, die später mehr bringt: { $count }-mal in { $games } Spielen
progress-top-bidding-gap = Du entscheidest beim Reizen zu oft falsch: { $count }-mal in { $games } Spielen
progress-top-bid-over-limit = Du reizt zu oft höher, als deine Hand hergibt: { $count }-mal in { $games } Spielen
progress-top-bid-passed-playable = Du passt zu oft mit einer spielbaren Hand: { $count }-mal in { $games } Spielen
progress-top-hand-missed = Du nimmst zu oft den Skat auf, obwohl Hand besser ist: { $count }-mal in { $games } Spielen
progress-top-hand-unneeded = Du spielst zu oft Hand, obwohl du den Skat brauchst: { $count }-mal in { $games } Spielen
progress-top-declaration-game = Du sagst zu oft das schwächere Spiel an: { $count }-mal in { $games } Spielen
progress-top-declaration-announcement = Du wählst zu oft die falsche Ansage: { $count }-mal in { $games } Spielen
progress-top-discard-gap = Du legst zu oft die falschen Karten in den Skat: { $count }-mal in { $games } Spielen
progress-top-discard-void = Du machst beim Drücken zu oft keine Farbe frei: { $count }-mal in { $games } Spielen
progress-top-discard-secured-points = Du drückst zu oft zu wenig Augen: { $count }-mal in { $games } Spielen
progress-top-discard-guarded-ten = Du trennst beim Drücken zu oft eine Zehn von ihrem Ass: { $count }-mal in { $games } Spielen
progress-top-discard-loose-ten = Du behältst zu oft eine Zehn ohne Ass, statt sie zu drücken: { $count }-mal in { $games } Spielen
progress-top-discard-kept-trumps = Du drückst zu oft Trümpfe, statt sie zu behalten: { $count }-mal in { $games } Spielen
progress-top-discard-null-higher = Du behältst zu oft eine höhere Karte, statt sie für ein Null zu drücken: { $count }-mal in { $games } Spielen
progress-top-kontra-gap = Du liegst bei Kontra und Re zu oft daneben: { $count }-mal in { $games } Spielen
