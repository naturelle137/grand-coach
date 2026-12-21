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

The planned training mode lets the player choose a theme such as protecting
a side Ass, managing Trumpf or supporting a partner in defence. A session
can start from a moment encountered in live play. In a session on the
Kreuz-Ass, the player would first identify the void with help, then compare
two legal positions that differ in the outstanding Trumpf. In a fresh deal
with another trump suit, the player would decide unaided and explain which
observation mattered. Recognising the same opportunity at a real table is
the long-term measure of success.

The deliberately entered [guided Farbspiel dialogue](coach.md#guided-farbspiel-dialogue-131)
now lets the learner answer one question at a time, reveal Easy's actual
conditional rule move and inspect the resulting public play. Non-Ouvert Grand
now includes early overtaking in Mittelhand: distinguish a side master from
a winning Bube, then observe whether the remaining player overtakes. The revealed Grand Ouvert declarer can use the same bounded second-seat dialogue. A last-seat Grand defender, including against Grand Ouvert, can also compare all legal feeding cards and
observe the actual individual winner, including an overtake of the partner. A non-Ouvert Null declarer acting second or last can compare current losing cards by
Null rank and observe any chosen card, including an overtake. In second seat,
a current loser cannot win this trick for the declarer, although the last
defender may change which defender wins. Grand leads now distinguish a side master from a trumping-proof card and
observe both actual replies; Easy's largest-Augen lead remains a heuristic.
Farbspiel `WinEarly` (#178, including the Ouvert declarer #317) admits only the acting second seat with an exact legal action list, explains the selected current winner’s Trumpf or conservative follow-class-master condition and observes the actual third reply and individual winner. All Buben and the announced suit are Trumpf; no hidden holder or guaranteed trick is inferred. The Null opening lead (#176), including a revealed Null Ouvert hand, lets the Vorhand declarer compare every legal lead, explain the legacy Augen/Null-power cost with first exact tie, and observe both actual defender replies and individual winner, including immediate Null loss. Non-Ouvert Farbspiel now also supports a last-seat defender feeding the
partner’s current lead, comparing all legal cards by nontrump preference and
printed Augen, then observing the actual completing card and individual winner,
including overtaking the partner. Second-seat Farbspiel and Grand defenders can also compare feeding cards after a partner
follow-class master, explicitly recognise the remaining declarer’s trumping
risk and observe the actual reply. A Null defender acting second after the declarer leads can compare cards that leave the declarer ahead and observe the partner’s actual reply. After a partner's lead in non-Ouvert Null, the defender can instead inspect Easy's simple cost fallback and the declarer's actual reply. A Null Ouvert declarer acting last can use the same losing-card dialogue after the reveal. Free choice of
every legal card and an immediate return to play remain available. Early,
automatic and unaided help conceal the move; figures require a separate
request and enabled figures. This first bounded slice does not establish
learning efficacy or cover other phases/contracts.

The current [live coach](coach.md) also provides staged hints, six supported
lessons, a learning focus and a review of selected decisions. Optional focused
retrieval asks for exact counts before feedback,
with explicitly selected or restored help. It records support for the current
opportunity without claiming mastery. Focused training retains the four original counting fixtures and adds
catalogue sessions in twenty-one families with intro, changed and boundary cases, including a paired side-Ass comparison with and without outstanding Trumpf, two pre-play families (own Trumpf and Spitzen; lowest Hand game value against a bid) a next-lead family (who leads next, and where the declarer then plays, from the seat order) and a Null family (can a later defender still take the declarer's winning trick: possible, certain or absent) a Drücken family (Augen put into the Skat and side suits left without a card for a named discard) an Augen balance family (the Augen a side still lacks to 61, 60 or 31 after a named last-seat card), a higher-Trumpf family (how many Trumpf above a named own Trumpf can still be out when the declarer leads) and an opposing-Trumpf family (the fewest and most opposing Trumpf that can remain after a named Trumpf lead) a Null defender family (can the declarer still stay under after a defender's named card: possible, certain or absent) a public-reading family (what the public cards alone prove about a seat following a named side suit, and what the own cards sharpen) a Null suit-exposure family (whether a defender can hold a card below every own card of a held suit before the Null declarer's lead) a trick-news family (for how many other seats the last trick newly proved a void or moved a Trumpf range) a follow-suit family (whether a named seat can still follow a named side suit, from the whole view) a partner-lead family (whether the partner can take a defender's named lead) a Trumpf-range family (the fewest or most Trumpf the declarer or the partner can hold) a declarer trick-safety family (whether a later defender can still beat a named own card) and an Augen-target family (whether 31, 61 or 90 Augen are reached, open or out of reach). After a side-Ass (in a trump suit the catalogue did not use), opposing-Trumpf, higher-Trumpf, Augen-target, Trumpf-range, public-reading, trick-safety, partner-lead, Null declarer, partner overtaking, Augen balance, next lead, Drücken, Null defender, Null suit-exposure, trick-news, follow-suit, remaining-Trumpf, proven-void, hand-structure or game-value session Godot also offers, never forced, one fresh position of that family from a seeded deal, with its own history entries.
Learners answer counts or bounded mechanism judgements before feedback, can
request help and return to the unchanged game. The single local history records
exposure (including unanswered presentations), sticky assistance and supported
responses. Only an app-local unseen changed case with an unaided response is
eligible for that descriptive label; missing, migrated, reset or unreadable
history cannot establish novelty. Exposure outside this app file is unknown;
these checks establish no learning efficacy or observed human transfer. A deliberately entered [reserved validation](validation54.md) prepares eight
new positions and private build-linked records for actual Initial/Delayed
human sessions; it supplies no learner results or efficacy claim.
The learning overview separates [explicit mechanism-response patterns](mechanism-responses.md) from numeric counting answers, with task/context samples and descriptive earlier/recent windows; it does not diagnose ordinary-game strategy. Deliberately entered
[live Abstich questions](live-abstich.md) now record explicit conditional
responses for selected legal candidates, with separate supported-risk counts
and no inference about the chosen move or risk prevalence.
A defender who wins a Null trick can also reason through the next lead,
then compare the actual replies and winner, including in Null Ouvert.
The [roadmap](roadmap.md)
covers the next steps from guided play to independent practice.

## Playing environment

The game uses ISkO rules with optional Kontra/Re and Seeger-Fabian scoring.
It supports fixed-length series and free play. Classic is the default opponent
engine; experimental Neural and Hybrid engines can be selected for a new series,
with independent experimental Easy/Medium/Strong controls and a visible
Classic fallback at the chosen levels if its frozen model is unavailable.
Adjacent learned-level comparisons were inconclusive; equivalence to Classic is unmeasured. The two UI languages are German
and English. Card legibility takes priority over animation. Multiplayer,
mobile, Ramsch and Bock are outside the project scope.

## Architecture (guideline)

The rule engine owns legal actions and scoring. Analysis works from the
acting seat's view. Opponents choose actions and the coach explains shared
analysis results. Only explicitly privileged modes receive concealed cards.
Frontends access sessions through the plain-data `skat-app` interface.
Godot is the sole frontend; the former egui app was removed once Godot's
functional parity, shared user data and Linux/Windows packaging were verified.

See the [core architecture](architecture.md), [implementation status and next
work](roadmap.md) and [binding decisions](decisions.md).
