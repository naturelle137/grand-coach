# Product vision

Grand-Coach aims to help a player become an expert at the Skat table. Knowing
the rules gets a learner into a game. Expertise means noticing which cards and previous tricks matter for the next
decision, reading a position
from a partner's or opponent's seat, and changing a plan when a trick brings
new information. An interactive live coach and focused training sessions are
the two ways the player should be able to develop that judgement.

## Learning in a live game

From Reizen and Drücken through the last trick, the coach should help the
player find the question an experienced player would ask here. The question
changes with the contract, the role, who still has to play and what the player
has seen. A hint draws attention to one relevant detail and leaves the choice
to the player. After taking the Skat, a requested recommendation names two
cards, a game and an observable card fact. After the move, the coach can revisit the position, compare
alternatives and explain when a familiar Skat tactic works or fails.
A defender might give up the lead so their partner can lead through the
declarer on the next trick. Seeing that opportunity takes an understanding
of seat order as well as card ranks.

For example, imagine playing Hinterhand as declarer in a Herzspiel. You win
a trick and now have the lead. You hold the Kreuz-Ass. A defender failed to
follow Kreuz earlier. Before you lead again, which cards in the previous
tricks matter? The void tells you that defender can no longer follow Kreuz.
If they still hold Trumpf, they can take the Ass. If all opposing Trumpf
are accounted for, that danger has passed. The skill is recognising when
counting Trumpf changes the decision to cash a side Ass.

## Practising a theme until it transfers

The training window offers card-play themes in a strong player's words:
draw Trumpf or not, Schmieren, lead through the declarer, a bare ten or the
stopper, counting to 61 and 90. Every position asks for a card and answers
with the coach's card, the deciding cards and one reason; the learner's own
stored moments of a theme come first. "Mein Skat" shows progress from real
games: what costs the most at the moment with its drill, the last 20 games
against the 20 before, and per theme "x von y zuletzt richtig" from the
learner's drill answers, latest first, with a one-click repeat. It claims no mastery, learning efficacy or transfer;
recognising the same opportunity at a real table remains the long-term
measure.

The counting and mechanism quizzes of the guided-dialogue era and their
counting history tables are no longer part of the learner view ([D-83](decisions.md)). They
stay behind the developer option with their tests, and the deliberately
entered [reserved validation](validation54.md) keeps preparing positions and
private build-linked records for actual Initial/Delayed human sessions; it
supplies no learner results or efficacy claim.

The current [live coach](coach.md) also provides staged hints, six supported
lessons, a learning focus and a review of selected decisions.
The [roadmap](roadmap.md)
covers the next steps from guided play to independent practice.

## Playing environment

The game uses ISkO rules with optional Kontra/Re and Seeger-Fabian scoring.
It runs on Linux, Windows 11 and Android phones and tablets, with the same
opponents, coach and training everywhere. It supports fixed-length series and free play. Classic is the default opponent
engine; experimental Neural and Hybrid engines can be selected for a new series,
with independent experimental Easy/Medium/Strong controls and a visible
Classic fallback at the chosen levels if its frozen model is unavailable.
Adjacent learned-level comparisons were inconclusive; equivalence to Classic is unmeasured. The two UI languages are German
and English. Card legibility takes priority over animation.

A wide window or a device held sideways shows coach, game and game stats in
columns; held upright they are rows from top to bottom. Android is laid out first for
the Galaxy S25 and the Galaxy Tab A (2016) and installed from the release's APK
([D-87](decisions.md)). iOS, app stores, multiplayer, Ramsch and Bock are
outside the project scope.

## Architecture (guideline)

The rule engine owns legal actions and scoring. Analysis works from the
acting seat's view. Opponents choose actions and the coach explains shared
analysis results. Only explicitly privileged modes receive concealed cards.
Frontends access sessions through the plain-data `skat-app` interface.
Godot is the sole frontend; the former egui app was removed once Godot's
functional parity, shared user data and Linux/Windows packaging were verified.

See the [core architecture](architecture.md), [implementation status and next
work](roadmap.md) and [binding decisions](decisions.md).
