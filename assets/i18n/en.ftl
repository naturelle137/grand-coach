# SPDX-License-Identifier: CC-BY-SA-4.0
# English user interface texts of Grand-Coach (D-32).

## Menu and settings

menu-game = Game
menu-new-series = New series …
menu-end-series = End series
menu-settings = Settings
setting-language = Language
language-de = Deutsch
language-en = English
setting-deck = Card faces
deck-french4 = French, four colours (tournament)
deck-french2 = French, two colours
deck-german = German suits (Altenburg pattern)
setting-developer = Developer options
setting-developer-description = Shows research and developer details: seeds, generator versions, validation tooling and the explanatory notes about what practice does and does not prove. Off by default.

## New series

new-series-title = New series
series-fixed = Series with a fixed number of games
series-games = games
series-free = Free play
option-kontra-re = With Kontra and Re
option-see-all = See all cards
option-see-all-description = Shows the opponents' cards and the Skat face up. Switch it off to play without looking.
option-open-display = Open display: show all hands and the Skat
option-open-display-description = Open display: you see every hand and the Skat while you play. The opponents keep playing with only their own cards, and the coach keeps judging only from your own cards as at a closed table. Levels, seeds and scores stay the same.
option-open-display-god = God Mode always shows every card.
option-open-display-mephisto = Mephisto still sees every card, with or without open display.
status-open-display = Open display: all cards
status-coach-own-view = your cards only
status-coach-real-deal = all cards (God Mode)
coach-basis-own-view-open = The table shows every card, but the coach judges only from what you could know at a closed table.
coach-basis-real-deal = God Mode: the coach evaluates the options in the real deal with every card.
series-seed = Seed:
seed-description = The seed is the start value of the random generator: the same seed deals the same cards and, when you play the same way, makes the opponents decide the same way, so a series can be replayed. Allowed are whole numbers from 0 to 18446744073709551615.
seed-invalid = Not a valid seed: enter a whole number from 0 to 18446744073709551615.
button-start = Start
button-cancel = Cancel

## Opponents

mode-levels = Choose each opponent
level-rookie = Rookie
level-rookie-description = Rookie: knows the rules only in part and now and then misjudges the bidding, the game choice, the discard or a card.
mode-goldfish = Goldfish
mode-goldfish-description = Goldfish: one opponent, chosen at random, plays strong but forgets which cards have been played; the other plays Medium.
mode-mephisto = Mephisto
mode-god = God Mode
mode-god-description = God Mode: you see every card, the Skat included, and play against Mephisto. The coach sees every card too; it still does not tell you the move but helps you think.
mode-neural = Neural (experimental)
mode-neural-description = Experimental Easy/Medium/Strong levels: seeded temperature policy, without measured ordering or equal strength to Classic. Bidding, Skat, announcements, Kontra and unsupported decisions use the selected Classic level. Model and levels apply to the whole new series; retrying model loading requires an app restart.
mode-neural-missing = Model missing, damaged or different from the recording: Classic uses the selected levels (legacy Neural tables: Strong).
opponent-left = Left opponent:
opponent-right = Right opponent:
level-easy = Easy
level-medium = Medium
level-strong = Strong
level-easy-description = Easy: plays by simple rules of thumb and does not calculate ahead.
level-medium-description = Medium: works through a few possible card distributions for card play and Kontra/Re; bids, discards and announces by rules of thumb.
level-strong-description = Strong: like Medium, but works through four times as many possible card distributions. The strongest level; thinks a little longer.

## Status line

status-game = Game { $number } of { $total }
status-game-free = Game { $number }
status-dealer = Dealer: { $player }
status-turn = To move: { $player }
status-bid = Bid: { $value }
status-declarer = Declarer: { $player }
status-seed = Seed { $seed }
status-levels = Opponents: { $left } (left), { $right } (right)
status-opponents = Opponents: { $mode }
status-waiting = { $player } is thinking …

## Players and seats

player-human = You
player-left = Left
player-right = Right
seat-vorhand = Forehand
seat-mittelhand = Middlehand
seat-hinterhand = Rearhand
label-declarer = declarer
label-cards-tricks = { $cards ->
        [1] 1 card
       *[other] { $cards } cards
    }, { $tricks ->
        [1] 1 trick
       *[other] { $tricks } tricks
    }
label-open-cards = Open cards:
label-skat = Skat
label-own-skat = Discarded:

## Phases

phase-reizen = Bidding
phase-skataufnahme = Hand or pick up the Skat
phase-druecken = Discarding
phase-ansage = Announcing the game
phase-spiel = Card play
phase-beendet = Game over
phase-eingepasst = Thrown in

## Cards and games

suit-kreuz = Clubs
suit-pik = Spades
suit-herz = Hearts
suit-karo = Diamonds
suit-eichel = Acorns
suit-laub = Leaves
suit-schellen = Bells
suit-cross = Crosses
suit-mond = Moons
suit-stern = Stars
name-alias = { $name } ({ $alias })
rank-sieben = Seven
rank-acht = Eight
rank-neun = Nine
rank-zehn = Ten
rank-bube = Jack
rank-dame = Queen
rank-koenig = King
rank-ass = Ace
card-name = { $rank } of { $suit }
game-grand = Grand
game-null = Null
game-null-ouvert = Null Ouvert
contract-hand = Hand
contract-schneider = Schneider announced
contract-schwarz = Schwarz announced
contract-ouvert = Ouvert
kontra-level-kontra = Kontra
kontra-level-re = Kontra and Re

## Bidding and actions

call-bid = { $value }
call-hold = Yes ({ $value })
call-pass = Pass
button-bid = Bid { $value }
label-jump-bid = Jump to:
button-jump = Jump
button-hold = Yes, hold { $value }
button-pass = Pass
button-hand = Play Hand
button-take-skat = Pick up the Skat
hint-discard = Choose two cards to discard.
button-discard = Discard
label-announce = Announce the game:
button-announce = Announce
button-kontra = Kontra
button-kein-kontra = No Kontra
button-re = Re
button-kein-re = No Re
hint-play = Your turn: play a card.
button-next-game = Next game
coach-page-previous = Previous
coach-page-next = Next

## Tricks

trick-current = Current trick
trick-last = Last trick
trick-winner = { $player } takes the trick ({ $augen } card points)

## Results

result-won = { $who ->
        [you] You win
       *[other] { $player } wins
    }
result-lost = { $who ->
        [you] You lose
       *[other] { $player } loses
    }
result-game = Game: { $game }
result-augen = Augen { $declarer } : { $defenders } (declarer : defenders)
result-tricks = Declarer's tricks: { $count }
result-spitzen-mit = with { $count }
result-spitzen-ohne = without { $count }
result-level-spiel = game
result-level-hand = Hand
result-level-schneider = Schneider
result-level-schneider-angesagt = announced
result-level-schwarz = Schwarz
result-level-schwarz-angesagt = announced
result-level-ouvert = Ouvert
result-calculation = { $steps }, × { $base } = { $value }
result-null-value = Fixed game value: { $value }
result-ueberreizt = Overbid: bid { $bid }, game worth only { $counted }. Scored as { $value }.
result-kontra = Kontra: the points count double.
result-re = Kontra and Re: the points count four times.
result-score = Written down: { $score }
result-score-counted = Written down: { $score } ({ $formula })
result-score-lost = Written down: { $score } (a loss counts double: { $formula })
result-points = Seeger-Fabian: { $points }
result-eingepasst-title = Passed in
result-eingepasst = Everybody passed – the deal is thrown in.

## Score sheet and series

sheet-title = Score sheet
sheet-number = No.
sheet-game = Game
sheet-total = Total
sheet-eingepasst = thrown in
series-finished = Series over after { $games } games
series-rank = { $rank }. { $player }: { $total } points ({ $won } won, { $lost } lost)

## Errors

error-not-your-turn = It is not your turn.
error-no-opponent-to-move = No opponent is to move.
error-stale-opponent-move = The opponent move no longer fits the current position.
error-game-in-progress = The current game is not over yet.
error-series-finished = The series is over. Start a new series.
error-not-free-play = Only a free-play series can be ended early.
error-game-over = The game is already over.
error-unexpected-action = That is not possible during “{ $phase }”.
error-invalid-bid-value = { $value } is not a valid bid.
error-bid-too-low = { $value } is not above the current bid of { $current }.
error-invalid-discard = Discard exactly two cards from your hand.
error-invalid-announcement = This combination of game and announcements is not allowed.
error-null-value-below-bid = This Null game is only worth { $value }, but the bid is { $bid }.
error-card-not-in-hand = { $card } is not in your hand.
error-must-follow-suit = You cannot play { $card }: you must follow suit.
error-kontra-not-allowed = Kontra is not allowed here.

## Coach

menu-coach = Coach
setting-coach-level = Coach speaks up
coach-level-off = Off
coach-level-on-request = On request
coach-level-important = At important decisions
coach-level-every-move = At every move
setting-coach-warnings = Warn before weak moves
setting-coach-warnings-description = Holds back a clearly weaker move, explains why and lets you play it anyway or decide again.
setting-coach-figures = Show figures
setting-coach-focus = Learning focus
setting-coach-focus-description = One topic the coach looks at first in this game. You choose it yourself; the coach makes no diagnosis. It stays for the next game until you change it.
coach-focus-none = No focus
coach-focus-current = Your focus: { $focus }
coach-concept-hand-structure = Own Jacks, trumps and Spitzen
coach-concept-game-value = Game value and bid
coach-concept-proven-void = Who could not follow suit
coach-concept-remaining-trumpf = Where the trumps are
coach-concept-trumpf-vulnerability = Can a full side card be trumped?
coach-concept-partner-overtake = Can the partner take over?
coach-question-compare = Check every option against what you know for sure: what does it change for you and for the others?
coach-contrast-trick = { $winning } currently overtakes { $current }; { $losing } leaves it ahead. One player still follows. What does that mean for your plan?
coach-contrast-trick-last = { $winning } overtakes { $current }; { $losing } leaves it to win. Which side needs this trick?
coach-contrast-points = { $more } adds { $difference } more Augen to this trick than { $less }. Who might take it, and which card would you keep?
coach-status-no-lesson = The coach has no checked lesson for this decision. Hints are available on request.
button-coach-skip = Hide
coach-moment-focus = your focus
coach-moment-chosen-provisional = You chose { $action }. I did not finish working it out, so I do not judge it.
coach-panel-title = Your coach
coach-title = Coach
button-coach-considerations = What should I consider?
button-coach-situation = What is the situation?
button-coach-figures = Show the figures
coach-section-situation = The situation
coach-situation-forced = Only one move is possible.
coach-situation-one = One option is clearly better than all others. Which one?
coach-situation-several = { $count } options are about equally good.
coach-situation-unclear = The situation cannot be judged reliably.
coach-section-figures = Figures per option (not judged – compare them yourself)
coach-note = Your last move ({ $action }): { $note }
coach-note-good = good.
coach-note-about-equal = about as good as the best.
coach-note-somewhat-weaker = there was a somewhat better choice.
coach-note-clearly-weaker = that was clearly too weak.
coach-note-forced = there was no choice.
coach-note-uncertain = close or open – I cannot say for sure whether there was anything better.
coach-note-better = Better: { $best }. { $reason }
coach-why-hand = In your hand: { $jacks ->
        [0] no Bube
        [one] one Bube
       *[other] { $jacks } Buben
    }, { $aces ->
        [0] no Ass
        [one] one Ass
       *[other] { $aces } Asse
    } and { $length ->
        [one] one card
       *[other] { $length } cards
    } in { $suit }.
coach-why-card-unknown = With { $best } the game goes better on average.
coach-why-discard-unknown = With { $best } in the Skat the game goes better on average.
coach-why-weak = Every choice is weak with this hand: { $cards } are losers. This way you come off best on average.
coach-why-weak-no-losers = Every choice is weak with this hand. This way you come off best on average.
coach-why-weak-hand = Hand, because the Skat changes little about these cards.
coach-why-weak-pickup = Not Hand: the Skat gives you two new cards, and you may discard two weak ones.
coach-why-announced-schwarz = Schwarz demands every trick, and that is too much for these cards.
coach-why-announced-schneider = Announced Schneider demands 90 card points, and that is too much for these cards.
coach-why-announced-ouvert = Playing open shows the opponents your weak spots, and they aim at them.
coach-weight-some = A noticeable mistake.
coach-weight-costly = A costly mistake.
coach-weight-very = A very costly mistake.
coach-note-computing = the coach is still judging it …
coach-debriefing-title = Debriefing
coach-debriefing-computing = The coach is still evaluating { $count } decisions …
coach-moment-trick = Trick { $trick }
coach-moment-chosen-best = You chose { $action }. As far as I can see, nothing was better.
coach-moment-chosen-equivalent = You chose { $action }. { $best } would have been about as good.
coach-moment-chosen-worse = You chose { $action }. { $best } would have been somewhat better.
coach-moment-chosen-weak = You chose { $action }. { $best } would have been clearly better.
coach-moment-chosen-unrated = You chose { $action }. I cannot say for sure whether there was anything better.
coach-moment-no-reason = The explanation below describes the position, not the difference between your options.
coach-context-position = Then: you in { $seat }, { $role }; dealer { $dealer }.
coach-context-bid = Bid so far: { $value }
coach-context-no-bid = No bid yet.
coach-context-declarer = Declarer: { $player }, bid { $value }
coach-context-contract = Game: { $game } by { $player }, bid { $value }
coach-context-kontra = Announced: { $level }
coach-context-own-skat = Discarded: { $cards }
coach-context-open = Open cards of { $player }: { $cards }
coach-context-hand = Your cards before the move:
coach-context-trick = Trick { $trick } so far:
coach-context-lead = You lead trick { $trick }.
coach-context-history = History up to this decision
coach-context-calls = Bidding so far: { $calls }
coach-context-no-calls = Bidding so far: no bid yet.
coach-context-call = { $player } { $call }
coach-context-past-trick = Trick { $trick }: { $cards } – { $winner } takes it ({ $augen } card points)
coach-context-card = { $player } { $card }
coach-context-no-tricks = No trick played yet.
coach-details = Analysis details
coach-details-comparison = Comparison of { $action } with { $other }:
coach-details-rating = Verdict on { $action }: { $judgement }
coach-metric-label-win = Winning chance ({ $party })
coach-metric-label-points = Ranking value (expected Seeger-Fabian points)
coach-metric-label-points-defender = Ranking value (expected Seeger-Fabian points plus half of the declarer's lost game points)
coach-metric-label-declarer = Declarer's game points (incl. Kontra/Re)
coach-metric-label-thrown-in = Chance that all pass
coach-moment-trap = { $trap } would have been clearly worse here.
coach-moment-trap-loss = Difference: about { $points } points.
coach-status-analysing = The coach is thinking …
coach-status-computing = The coach is still working on your question …
coach-status-idle = Ask the coach whenever you want help.
coach-status-waiting = The coach speaks up at your next decision.
coach-unavailable-cancelled = The analysis was cancelled. Ask again.
coach-unavailable-failed = No analysis is possible for this decision.
coach-checking = The coach is checking your move: { $action }
button-coach-proceed = Play it anyway
button-coach-skip-check = Play without check
button-coach-reconsider = Back to the decision
coach-warning-title = Are you sure?
coach-warning-text = { $action } is likely clearly weaker than the best option. Think again.
coach-warning-loss = Expected loss against the best move: about { $points } points (Seeger-Fabian).
coach-action-bid = Bid { $value }
coach-action-hold = Hold { $value }
coach-action-discard = Discard { $cards }
coach-action-announce = Announce { $game }
coach-decision-bid = Bidding: bid or pass
coach-decision-answer = Bidding: hold or pass
coach-decision-pickup = Play Hand or pick up the Skat
coach-decision-discard = Discarding
coach-discard-recommend = Discard { $cards } and declare { $game }.
coach-discard-void = This leaves you void in { $suit }.
coach-discard-points = This secures { $points } card points in the Skat.
coach-discard-guard = You keep { $ten } with { $guard }.
coach-discard-loose-ten = You put the unguarded { $ten } in the Skat.
coach-discard-trumps = { $count ->
        [one] You keep your only trump in your hand.
       *[other] You keep all { $count } trumps in your hand.
    }
coach-discard-null = You discard { $card } and keep the lower card { $lower }.
coach-discard-no-reason = No checkable card reason was found for this suggestion.
coach-discard-close = Just as good: { $cards } with { $game }.
coach-discard-precious = { $card } belongs in the Skat here: every choice that keeps such cards is clearly weaker.
coach-shortfall-never = Careful, overbid: { $game } is worth only { $value }, you bid { $bid }. Not even Schneider and Schwarz reach it.
coach-shortfall-schneider = Careful: { $game } is worth only { $value }, you bid { $bid }. It is enough only if you make the opponents Schneider.
coach-shortfall-schwarz = Careful: { $game } is worth only { $value }, you bid { $bid }. It is enough only if you take every trick.
coach-shortfall-higher = { $game } would be worth { $value }, but in the trial deals it is the worse choice.
coach-shortfall-least = You can expect the smallest loss with { $game }: overbid, it counts −{ $lost }.
coach-shortfall-best = { $game } is still the best choice. Without Schneider it is overbid and counts −{ $lost }.
coach-overbid-title = Overbid: you had bid { $bid }, { $game } was worth only { $value }.
coach-overbid-over = The step to { $step } went too far: your hand carried { $game } only up to { $limit }. Better to pass there.
coach-overbid-over-none = The step to { $step } went too far: your hand carried no game safely. Better to pass there.
coach-overbid-risk = The step to { $step } committed you. Before the Skat it was reasonable, your hand carried { $game } up to { $limit }. The Skat did not bring enough.
coach-overbid-risk-hand = The step to { $step } committed you. It looked reasonable, your hand carried { $game } up to { $limit }. The unseen Skat did not bring enough.
coach-overbid-risk-chose = The step to { $step } committed you. It was reasonable, your hand carried { $game } up to { $limit }.
coach-overbid-link = Show the bidding step in the recording
coach-discard-review = There was another option when discarding:
coach-decision-announce = Announce the game
coach-decision-card = Play a card
coach-decision-kontra = Kontra or not
coach-decision-re = Re or not
coach-role-bidder = no role yet
coach-role-declarer = you are the declarer
coach-role-defender = you are a defender
coach-objective-undecided = No game announced yet: each option is valued by how the following game is likely to end.
coach-objective-augen = Goal: at least { $target } Augen.
coach-objective-augen-defender = Goal: keep the declarer below { $target } Augen.
coach-objective-all-tricks = Goal: every trick (Schwarz announced).
coach-objective-all-tricks-defender = Goal: take at least one trick (Schwarz announced).
coach-objective-no-trick = Goal (Null): take no trick at all.
coach-objective-no-trick-defender = Goal (Null): force the declarer to take a trick.
coach-important = Important decision: an obvious option costs clearly.
coach-provisional = Provisional: the work budget did not cover every distribution – no reliable reading.
coach-section-facts = What you know for sure
coach-section-inferred = What is likely (estimated, not certain)
coach-section-options = Possible moves (not judged)
coach-section-basis = What the estimate rests on
coach-fact-void = { $follow ->
        [trumpf] { $player } has no trumps left (did not follow suit).
       *[suit] { $player } has no { $class } left (did not follow suit).
    }
coach-fact-trumps-out = { $count ->
        [one] 1 trump is still with the others or in the Skat.
       *[other] { $count } trumps are still with the others or in the Skat.
    }
coach-fact-augen-won = Augen in tricks: declarer { $declarer }, defenders { $defenders }.
coach-fact-augen-out = { $augen } Augen are still with the others or in the Skat.
coach-fact-skat-known = The Skat holds: { $cards }.
coach-fact-bid-shown = { $player } bid up to { $value }.
coach-fact-kontra-eligible = { $player } may still say Kontra.
coach-fact-trumpf-unseen = { $count ->
        [one] You have not seen 1 trump yet.
       *[other] You have not seen { $count } trumps yet.
    }
coach-fact-structure = { $count ->
        [one] { $game }: you hold 1 trump.
       *[other] { $game }: you hold { $count } trumps.
    }
coach-fact-game-values = { $game }: possible game values { $value }.
coach-fact-commitment = The game must be worth at least { $value }.
coach-section-lesson = What to look at
coach-section-lesson-review = What is certain
coach-lesson-class-trumpf = trumps
coach-lesson-remaining-trumpf-question = Count: which trumps have you not seen yet, and where can they be?
coach-lesson-remaining-trumpf-total = { $kind ->
        [grand] In Grand only the { $count } Jacks are trumps.
       *[suit] With { $game } as trumps there are { $count } trumps: the 4 Jacks and the 7 { $game } cards.
    }
coach-lesson-remaining-trumpf-own = In your hand: { $count ->
        [0] none.
       *[other] { $count } ({ $cards }).
    }
coach-lesson-remaining-trumpf-played = Already played: { $count ->
        [0] none.
       *[other] { $count } ({ $cards }).
    }
coach-lesson-remaining-trumpf-skat = In the Skat you discarded: { $count } ({ $cards }). Nobody holds them.
coach-lesson-remaining-trumpf-revealed = Open in the declarer's hand: { $count } ({ $cards }).
coach-lesson-remaining-trumpf-unseen = Not seen: { $count ->
        [0] none. No trump is concealed any more.
       *[other] { $count } ({ $cards }), in a concealed hand{ $skat ->
            [unknown] {""} or in the Skat.
           *[known] . You know the Skat.
        }
    }
coach-lesson-remaining-trumpf-exception = { $skat ->
        [unknown] Note: this does not tell you who holds the unseen trumps. They can be spread over the concealed hands or lie in the Skat.
       *[known] Note: trumps in your own Skat are not the opponents' trumps. How the unseen ones are spread over the concealed hands is not known from this.
    }
coach-lesson-remaining-trumpf-exception-none = Note: this only tells you about trumps, not about the side suits.
coach-lesson-remaining-trumpf-transfer = At the next trump trick: how many trumps will still be unseen after it?
coach-lesson-proven-void-question = Did someone just fail to follow suit? What do you now know for sure about their cards?
coach-lesson-proven-void-evidence = Trick { $trick }: { $player } played { $card } to { $led } and so did not follow { $class }. A player who can follow suit must (ISkO) – { $player } has no { $follow ->
        [trumpf] { $class }
       *[suit] { $class }
    } left.
coach-lesson-proven-void-exception = { $case ->
        [trumpf] This only rules out trumps. Who wins a later trick does not follow from it.
        [null] Null has no trumps: a player who is void discards. Who takes a later trick does not follow from it.
       *[suit] This only rules out { $class }. A player who is void may trump or discard – whether they do and who wins the trick does not follow from it.
    }
coach-lesson-proven-void-transfer = When { $class } is led again: who can still follow?
coach-section-lesson-mechanism = What was possible in this trick
coach-lesson-trumpf-vulnerability-evidence = { $player } plays after your { $card } in this trick. { $certainty ->
        [certain] It is certain that { $player } holds no { $suit } and at least one trump (this follows from the cards you have seen and the proven voids), so { $player } can trump it.
       *[possible] { $player } can only trump it while holding no { $suit } and at least one trump. Both are possible, not certain: you have not seen { $count } cards of { $suit } and { $trumps } trumps.
    }
coach-lesson-trumpf-vulnerability-rule = Rule (ISkO): a player who can follow suit must. Only a player without { $suit } may trump – or discard instead.
coach-lesson-trumpf-vulnerability-exception = Note: being able to trump does not mean they will. A possible trump-in alone does not show that drawing trumps first would have been better; the verdict on your move above stands on its own.
coach-lesson-trumpf-vulnerability-transfer = Before you play an Ace or a Ten of a side suit: who plays after you, can they be out of that suit, and can they still hold trumps?
coach-lesson-partner-overtake-evidence = { $declarer } led { $best } as declarer; after your { $card } it still takes the trick. { $player } plays last.
coach-lesson-partner-overtake-ways = { $player } can beat it { $way ->
        [both] with a higher card ({ $cards }) or, holding no { $class }, with a trump
        [trump] only when holding no { $class }, with a trump
       *[follow] with a higher card ({ $cards })
    }. { $certainty ->
        [certain] That is certain: whatever the concealed cards, { $player } holds such a card.
       *[possible] That is possible, not certain: it depends on cards you have not seen.
    }
coach-lesson-partner-overtake-rule = { $case ->
        [trumpf] Rule (ISkO): { $player } must follow with a trump if possible; only a higher trump wins.
       *[suit] Rule (ISkO): { $player } must follow { $class } if possible; then only a higher { $class } card wins. Without { $class }, any trump wins.
    }
coach-lesson-partner-overtake-exception = Note: being able to beat it does not mean your partner will. This says nothing about later tricks or about which card you should have played.
coach-lesson-partner-overtake-transfer = When the declarer leads and your partner sits behind you: with which cards can your partner still beat the declarer's card?
coach-lesson-spitzen = { $case ->
        [mit] with { $count }
       *[ohne] without { $count }
    }
coach-lesson-preplay-model = The verdict on your choice above is only a rough estimate: before card play little can be said for sure.
coach-lesson-hand-structure-question = For each suit and for Grand: which Jacks and how many trumps do you hold – and with or without how many?
coach-lesson-hand-structure-game = { $game }: { $kind ->
        [grand] { $count } Jacks
       *[suit] { $count } trumps
    } ({ $cards }), { $value }.
coach-lesson-hand-structure-discarded = Of these, in the Skat you discarded: { $count } ({ $cards }). They count for the matadors but cannot be played.
coach-lesson-hand-structure-range = { $case ->
        [fixed] The unknown Skat cannot change this count.
       *[range] With the unknown Skat: { $min } to { $max } matadors possible (with or without), up to { $count } { $kind ->
            [grand] Jacks
           *[suit] trumps
        }.
    }
coach-lesson-hand-structure-skat = { $skat ->
        [unknown] The Skat is unknown. Its two cards count for the declarer's matadors (also in a Hand game), so the count can still change.
        [held] You hold twelve cards. The matadors count all twelve, including the two you put away; only the ten you keep are played.
       *[discarded] The two cards you put away still count for the matadors but are not played.
    }
coach-lesson-hand-structure-exception = Note: these counts describe your cards. They do not say whether a game is won, which game to play, how high to bid or what to put away.
coach-lesson-hand-structure-transfer = With your next hand: for each suit and for Grand, which Jacks and how many trumps do you hold – and with or without how many?
coach-lesson-game-value-question = What is each of your possible games worth with your cards – and what can the unknown Skat still change?
coach-lesson-game-value-bid = { $case ->
        [call] Looking back at the position before your decision: the lowest available bid or hold committed you to { $value }. A higher jump bid commits you to its value.
       *[declarer] The bid is { $value }.
    } A game worth less than the actual bid is lost as overbid (ISkO), however many points you take.
coach-lesson-game-value-game = { $game }: { $value }
coach-lesson-game-value-entry = { $kind ->
        [plain] with pickup
        [hand] Hand
        [ouvert] Ouvert
       *[handouvert] Hand Ouvert
    } { $value } ({ $case ->
        [reached] reaches it
        [skat] only with a suitable Skat
        [play] only with Schneider or Schwarz made in play
       *[never] cannot reach it
    })
coach-lesson-game-value-skat = { $skat ->
        [unknown] The Skat is unknown: its cards count for the matadors, so a range goes from the lowest to the highest value any Skat can give.
       *[known] You know the Skat: the matadors and so these values are fixed.
    }
coach-lesson-game-value-levels = Values without Schneider or Schwarz in play. Each made in play adds one level; announced (Hand only) each adds two. Ouvert in a suit game or Grand needs Hand with Schneider and Schwarz announced; Null has fixed values.
coach-lesson-game-value-kontra = Kontra and Re double the points written down, not the game value: they do not change whether the bid is reached.
coach-lesson-game-value-exception = Note: reaching the bid only rules out losing by overbidding. It says nothing about whether you win, and no game or bid is named here as better.
coach-lesson-game-value-transfer = At the next bid value: which of your games still reach it for sure, and which only with a suitable Skat?
coach-reading-certain = The { $card } is certainly { $where }: { $because }
coach-reading-very-likely = The { $card } is very probably { $where }: { $because }
coach-reading-rather = The { $card } is more likely { $where }: { $because }
coach-reading-at-player = with { $player }
coach-reading-in-skat = in the Skat
coach-reading-because-void = { $player } did not follow suit.
coach-reading-because-bid = { $player } bid up to { $value }.
coach-reading-because-pass = { $player } passed at { $value }.
coach-reading-because-declarer = That fits what { $player } bid and announced.
coach-reading-because-kontra = That fits the opponents' Kontra.
coach-reading-because-counting = From the cards you can see, there is hardly another place for it.
coach-reading-because-schmier = { $player } fed { $played } into the partner's trick.
coach-reading-because-noschmier = { $player } put only { $played } into the partner's trick.
coach-reading-because-discard = { $player } threw off { $played }.
coach-reading-because-throw = { $player } threw off { $played }: { $player } will soon be out of { $suit }.
coach-reading-because-under = { $player } stayed under { $over }, so { $player } probably does not hold { $card }.
coach-reading-because-druecken = { $player } discarded, and that is how cards usually end up.
coach-reading-past-certain = { $card } was certainly { $where }: { $because }
coach-reading-past-very-likely = { $card } was very probably { $where }: { $because }
coach-reading-mistake = Reading mistake: { $line } That is why { $better } was better. With the card elsewhere, { $chosen } would have cost little.
coach-reading-mistake-again = Reading mistake here too: where the { $card } lay made { $better } better than { $chosen }.
coach-reading-note = You could have seen it: { $line }
coach-judgement-best = best
coach-judgement-equivalent = about as good
coach-judgement-worse = somewhat weaker
coach-judgement-weak = clearly weaker
coach-judgement-screened = only roughly checked
coach-judgement-not-evaluated = not evaluated
coach-party-own = your side
coach-party-declarer = you as declarer
coach-party-defenders = you defenders
coach-metric-win = Winning chance ({ $party }): { $chance }
coach-metric-score = expected list points (Seeger-Fabian): { $score } ± { $se }
coach-metric-game-points = expected game points of the declarer: { $points }
coach-reason-win-more = wins more often than { $other }
coach-reason-win-less = wins less often than { $other }
coach-reason-points-more = scores more points on average than { $other }
coach-reason-points-less = scores fewer points on average than { $other }
coach-reason-declarer-more = more game points for the declarer than { $other }
coach-reason-declarer-less = fewer game points for the declarer than { $other }
coach-reason-thrown-in-more = more often thrown in than { $other }
coach-reason-thrown-in-less = less often thrown in than { $other }
coach-reason-same = leads to the same result as { $other }
coach-reason-uncertain = The difference is within the uncertainty of the estimate.
coach-more-options = … and { $count } more options
coach-basis-exact = Every possible distribution of the hidden cards was worked through.
coach-basis-known = Computed in the real deal: the coach sees every card (God Mode).
coach-basis-sampled = Estimate over randomly drawn distributions of the hidden cards.
coach-basis-sampled-figures = Estimate over { $finished } randomly drawn distributions of the hidden cards.
coach-assumption-uniform = Assumption: the hidden cards are equally likely anywhere the rules allow.
coach-assumption-bidding = Assumption: the opponents bid by rules of thumb; distributions that do not fit their bidding count less.
coach-assumption-kontra = Assumption: whoever said Kontra holds as many trumps as the rules of thumb ask for.
coach-assumption-declarer = Assumption: the declarer bid, put away and announced as the rules of thumb would.
coach-assumption-double-dummy = Assumption: in card play everybody plays as if seeing every card.
coach-assumption-policy = Assumption: later decisions before card play follow the rules of thumb.
coach-assumption-known = Assumption: none about the hidden cards; the real distribution of every card is known.
coach-assumption-bid-limit = Assumption: a bid value means "go along up to here".
error-no-decision = You have no decision to take right now.
error-coach-off = The coach is switched off.
error-nothing-pending = No move is being held back.
error-action-pending = First decide about the move being held back.
error-stale-coach-result = The analysis no longer fits the current position.
mode-experimental = Experimental
mode-experimental-description = Exact card search with an additional point bound. During card play the coach shows progress after about 200 ms.
coach-preview-live = Preliminary evaluation from { $finished } of { $total } distributions. Search continues.
error-question-pending = A counting question is open: answer it, skip it or switch the quiz off first.
error-practice-attempt = A practice attempt is exactly one game. Return to the series or start a new attempt.
error-no-question = There is no open counting question.
menu-assist = Assistance
setting-aid = Counting aid
setting-aid-description = Shows what you can know for sure about the played cards, the trumps, the Augen and who could not follow suit. Hidden while a counting question is open.
setting-quiz = Counting questions
setting-quiz-description = Asks a counting question at your card-play decision after the third and the sixth trick. Your move waits; you can answer, skip or switch the quiz off.
aid-title = Counting aid
aid-exact = Every figure is exact and follows from what you have seen.
aid-withheld = Hidden while the counting question is open.
aid-played = Played so far (with the trick on the table): { $count } of 32 cards
aid-played-cards = Played cards: { $cards }
aid-trumpf = Trumpf outside: { $outside } of { $total } (yours { $own }, played { $played })
aid-trumpf-discard = Your own discard held { $discarded } Trumpf.
aid-trumpf-skat = The Skat is unknown to you; some of them may lie in it.
aid-trumpf-null = Null has no Trumpf.
aid-trumpf-later = Trumpf: known once the game is announced.
aid-augen = Augen won in tricks: declarer { $declarer }, defenders { $defenders }
aid-augen-later = Augen won: known once the declarer is known.
aid-augen-outstanding = Augen neither in your hand, nor played, nor in your own discard: { $count }
aid-augen-skat = Your own discard counts { $count } Augen (not part of the tricks).
aid-voids = Proven voids
aid-void-line = { $player }: { $classes }
aid-void-none = Nobody has failed to follow suit yet.
aid-void-trumpf = Trumpf
quiz-title = Counting question
quiz-q-trumpf = How many Trumpf are not in your hand, not played and not in your own discard? An unknown Skat counts as outside.
quiz-q-augen-declarer = How many Augen has the declarer won in tricks so far?
quiz-q-augen-defenders = How many Augen have the two defenders won in tricks so far, together?
quiz-q-played = How many { $class } cards have been played so far, including the trick on the table?
quiz-class-trumpf = Trumpf
quiz-hint = Your move waits. The counting aid and the coach stay hidden until you answer or skip.
quiz-value = Your answer: { $value }
quiz-minus-ten = − 10
quiz-minus-one = − 1
quiz-plus-one = + 1
quiz-plus-ten = + 10
quiz-submit = Answer
quiz-skip = Skip
quiz-off = Switch quiz off
quiz-feedback-title = Last counting question
quiz-correct = Correct: { $expected }.
quiz-incorrect = Not quite: you answered { $given }, the exact count is { $expected }.
quiz-skipped = Skipped. The exact count is { $expected }.
quiz-why-trumpf = { $total } Trumpf − { $own } in your hand − { $played } played − { $discarded } in your discard = { $outside }.
quiz-why-trumpf-skat = An unknown Skat may hold some of them.
quiz-why-augen = This side won { $augen } Augen, the other side { $other }.
quiz-why-played = { $played } of the { $size } { $class } cards are played, { $unplayed } are not yet.

# Focused retrieval (#48)
setting-retrieval = Focused retrieval: remaining Trumpf and proven voids
setting-retrieval-level = Support for focused retrieval
retrieval-visible = Counting aid visible
retrieval-request = Count mentally, reveal on request
retrieval-answer = Answer before reveal
retrieval-hint = Your move waits for an answer, skip or switch-off. You can always restore help; the attempt is then recorded as assisted.
retrieval-help = Show help
retrieval-assisted = Help visible – this attempt is assisted.
retrieval-withheld = Counting aid hidden for focused retrieval. Restore it permanently in settings at any time.
quiz-q-voids = How many other players are publicly proven to hold no more cards of the { $class } class?
quiz-why-voids = Other players publicly proven unable to follow the { $class } class: { $count }. Concealed hands are never guessed.
retrieval-enter = Enter a count

# Local game recordings, deliberately separate from live play.
record-save = Save game …
record-open = Open recording …
record-file-help = Local JSON game file (max. 1 MiB), not series resumption. Enter a full file path. Existing files are never overwritten.
record-path = File path:
record-current = Current game
record-completed = Completed game { $number }
record-no-game = No game available
record-export-warning = The file contains all concealed cards, the Skat and decisions.
record-export-consent = Deliberately write concealed information to the file
record-save-file = Save file
record-open-file = Open file
record-title = Recording — read only
record-isolation = The running series is paused. No game actions are available here; comments only on request for a recorded decision.
record-identity = Game { $number } · Seed { $seed } · Created with { $version }
record-incomplete = Incomplete recording: ends at an outstanding decision.
record-all-pass = All passed: no contract and no tricks.
record-finished = Completed. Null may end before the tenth trick; remaining cards appear when revealed.
record-first = First
record-previous = Previous
record-next = Next
record-last = Last
record-reveal = Reveal all concealed cards and the Skat
record-privileged = Full information — includes cards unknown at the time; no inference from a player's view.
record-hands = Remaining cards at this position
record-deal = Originally dealt cards
record-bidding = Bidding history
record-tricks = Completed tricks at this position
record-no-tricks = No completed tricks yet.
record-trick = Trick { $number } · Lead: { $leader } · Winner: { $winner }
record-current-trick = Trick in progress
record-close = Close recording
record-error-json = Invalid JSON file or malformed data fields. Please select another file.
record-error-format = This recording schema version is unsupported.
record-error-engine = This rules or dealing version is unsupported.
record-error-history = Invalid recording: legal history, cards or result do not agree.
record-error-large = Recording too large: at most 1 MiB and 512 actions allowed.
record-error-missing = File or target folder not found. Please check the path.
record-error-exists = The path already exists and was left unchanged. Please choose a new file name.
record-error-io = Could not read or fully write the file. Check path and permissions; after a write failure choose a new file name.
record-source = Game selection
record-practice-start = Practise this deal
record-practice-help = Starts a fresh practice attempt before bidding: the same cards, seats, rules and opponents. The recorded moves are not replayed; you decide anew. The series stays paused and unchanged.
record-practice-unavailable = No further attempt can start during a practice attempt.
record-practice-error = Practice unavailable: the recording is invalid or unsupported.
practice-banner = PRACTICE · Game { $number } of the recorded series · Attempt { $attempt }
practice-isolation = Not scored, not saved and does not change the series.
practice-return = Return to series
practice-restart = New attempt
practice-finished = Practice game over. Return to the series or start a new attempt above.
practice-not-scored = Practice: no score sheet entry. The series' score sheet is unchanged.
practice-limit = Maximum number of attempts reached. Return to the series and reopen the recording.
replay-coach-title = Comment on an earlier decision
replay-coach-decision = Decision
replay-coach-none-selected = No decision selected
replay-coach-option = Action { $number } · { $when } · { $action }
replay-coach-forced-option = { $label } (only option)
replay-coach-no-decisions = This recording contains no decision of yours yet. There is nothing to comment on.
replay-coach-perspective-historical = Perspective: what you knew then. Only what you could see before this move; concealed cards are estimated.
replay-coach-perspective-hindsight = HINDSIGHT: all cards known. The comparison uses the actual deal, including cards you did not know then; your move may still have been right at the time.
replay-coach-request = Request comment
replay-coach-retry = Compute again
replay-coach-hindsight = Hindsight: compare with all cards
replay-coach-historical = Back to what you knew then
replay-coach-cancel = Cancel computation
replay-coach-computing = Computing the comment …
replay-coach-idle = Not computed yet. The comment starts only on request.
godot-replay-question-offer = Ask the matching question
godot-replay-question-title = Question about this recorded move
godot-replay-question-note = Answered from the table you could see before this move, not from the outcome. This answer is not stored in your learning history and is counted in no score or denominator, because you may already know how the move turned out.
godot-replay-question-close = Close question
replay-coach-before = The table before your recorded move
replay-coach-alternative = Compared with { $action } (verdict: { $judgement }).
replay-coach-forced = You only had { $action }. Without an alternative there is no comparison.
replay-coach-fallback = No checked lesson fits this decision. I can only compare the options, without a sure reason.
replay-coach-provisional = Provisional: the analysis did not finish. Small differences decide nothing here.
replay-coach-basis-known = Computed in the actual deal of this recording: all cards known (hindsight).
replay-coach-comment-historical = Comment from your view then: only your cards and the public history up to this move.
replay-coach-comment-hindsight = Hindsight comment: computed with all cards, including those concealed then.
record-reveal-note = Revealing changes only the display, not the comment's perspective.
replay-review-title = Looking back
replay-review-request = Review my decisions
replay-review-running = Evaluating decision { $current } of { $eligible } …
replay-review-cancel = Cancel review
replay-review-continue = Continue review
replay-review-single-busy = No game review starts while a comment is being computed.
replay-review-incomplete = This recording ends before the game is over. A review of the whole game is not available; single comments are.
replay-review-no-decisions = This recording contains no decision of yours. There is nothing to review.
replay-review-cancelled = Cancelled: { $analysed } of { $eligible } decisions checked.
replay-review-time-limit = Time limit reached: { $analysed } of { $eligible } decisions checked.
replay-review-unavailable = { $count ->
    [one] One decision could not be checked.
   *[other] { $count } decisions could not be checked.
}
replay-review-show = Show at the table
replay-review-partial = { $analysed } of { $eligible } decisions checked.
replay-review-single-game = This recording does not store the series score, so your decisions are judged as for a single game.

# Explicit guided Farbspiel dialogue (#131).
guided-start = Think through this decision together
guided-title = Think it through
guided-orient = Who is currently ahead in this trick?
guided-check = Who still plays after you in this trick?
guided-feed-role = You defend. Your partner is { $seat }. You play last to this trick; nobody follows you.
guided-feed-attempt = Consider any legal card for feeding Augen to the defending party. It may also overtake your partner.
guided-rule-feed-early = Your partner is ahead with a follow-class master: no higher card of that class remains outside your hand and the played cards. The declarer still follows and may trump a side master with a Trumpf; this does not secure the trick.
guided-feed-early-details = Feeding rule: candidates and ordering
guided-feed-early-order = Easy considers ALL legal cards: nontrump first, then MORE Augen; the LAST exact tie in legal order wins, with no rank tie-break. This is a heuristic, with no guarantee of optimal play or winning the game.
guided-rule-feed = Your partner is currently ahead and you play last. Easy considers ALL legal cards: nontrump first, then MORE Augen; the LAST exact tie in legal card order wins, with no rank tie-break. A card may overtake your partner. This is a heuristic, with no guarantee of optimal play, winning the game or who leads later.
guided-null-role = Null game: you are the declarer. There is no Trumpf; Buben follow their printed suit. Rank order: 7, 8, 9, 10, Bube, Dame, König, Ass. You play last to this trick; nobody follows you.
guided-null-no-winners = No legal card takes this trick; all leave the current winner ahead.
guided-null-winners = Cards that take this trick: { $cards }. These also remain playable.
guided-null-attempt = Which legal card leaves the current winning card ahead? A card of another suit cannot win this trick.
guided-rule-null = You are the Null declarer and play last. Easy considers only the cards that leave the current winner ahead and plays the highest-ranked of them, comparing rank within each card's own suit; on an exactly equal rank, the LAST such card in legal card order. A card of another suit never wins the led suit, however high it ranks. Any card that would take the trick remains playable. This is a heuristic, with no guarantee of optimal play, winning the game or who leads later, and it says nothing about who holds unseen cards.
guided-null-forced-attempt = Every legal card takes this trick. Which card does Easy choose by fewer Augen and lower Null rank?
guided-null-middle-forced-attempt = Every legal card overtakes the lead for now. Which card does Easy choose by fewer Augen and lower Null rank?
guided-rule-null-middle-forced = No legal card leaves the lead ahead. Easy chooses fewer Augen, then lower Null rank, with the first exact tie in legal order. The last defender may still overtake you. Every legal card remains playable; unseen cards are not located.
guided-null-middle-forced-order = Easy chooses the lowest cost: fewer Augen, then lower Null rank, first exact tie in legal order.
guided-rule-null-forced = You are the Null declarer and play last. No legal card leaves the current winner ahead, so you must take this trick. Easy then chooses by fewer Augen, then lower Null rank; the first exact tie in legal order. Every legal card remains playable and takes the trick; this says nothing about unseen cards.
guided-null-proves-void = This card proves a void in the led suit at this play. In Null there is no Trumpf; Buben follow their printed suit.
guided-under = Which card leaves your partner ahead for now?
guided-fallback-attempt = No legal card stays under your partner. Which card does Easy choose by nontrump, fewer Augen and lower rank?
guided-rule-fallback = No legal card stays under your partner. As a fallback, Easy chooses from all legal cards: nontrump first, then fewer Augen and lower rank; the first exact tie. The declarer still plays. This guarantees neither the trick nor the game; every legal card remains playable.
guided-decline-attempt = Easy does not take this trick while no overtaking card is a Trumpf or the highest card of its suit. Which card stays under the declarer by nontrump, fewer Augen and lower rank?
guided-rule-decline = The declarer is ahead. Easy overtakes only with a Trumpf, a highest card of the led suit, or in the last seat; here no overtaking card qualifies. Easy therefore chooses among the cards that leave the declarer ahead: nontrump first, then fewer Augen and lower rank; the first exact tie. This guarantees neither the trick nor the game and says nothing about unseen cards; every legal card remains playable.
guided-decline-last-attempt = No legal card takes the trick. Which card does Easy choose by nontrump, fewer Augen and lower rank?
guided-rule-decline-last = You are the declarer and play last. No legal card takes the trick. Easy chooses nontrump first, then fewer Augen and lower rank; the first exact tie. Every legal card remains playable.
guided-decline-early-attempt = Easy does not overtake this lead while no overtaking card is a Trumpf or the highest card of its suit. One player still follows. Which card keeps the lead untaken by nontrump, fewer Augen and lower rank?
guided-rule-decline-early = You are the declarer and an opponent's lead is currently ahead. One player still follows. Easy overtakes early only with a Trumpf or a highest card of the led suit; here no overtaking card qualifies. Easy therefore keeps a card that does not overtake: nontrump first, then fewer Augen and lower rank; the first exact tie. This guarantees neither the trick nor the game and says nothing about unseen cards; every legal card remains playable.
guided-win = Which card takes over this trick?
guided-act = Now play any legal card on the table.
guided-waiting = Let us observe the actual outcome of this trick.
guided-observe = Does this card prove failure to follow the led class?
guided-complete = The actual observation
guided-unsupported = No guided dialogue is verified for this phase or rule branch. Continue free play.
guided-unsupported-card = Card play · { $game } · { $position }: No guided dialogue is verified for this decision. Return to play and choose any legal card.
guided-unsupported-lead = you lead to the trick
guided-unsupported-second = you play second to the trick
guided-unsupported-last = you play last to the trick
guided-unsupported-revealed = The declarer's hand is revealed.
guided-wrong = That does not follow from the visible position. Try again or reveal the worked rule answer.
guided-retry = Try again
guided-none = Nobody else
guided-rule-card = The rule player plays { $card }.
guided-rule-under = Partner leads, one player follows, no follow-class master. Easy stays underneath: nontrump, fewer Augen, lower rank; first exact tie. This does not guarantee that your partner keeps the trick: the declarer after you may overtake or trump it.
guided-under-ouvert = The declarer's hand is open. Easy's rule does not separately examine it for this choice; check for yourself which cards can still follow.
guided-rule-win = You play last. Among winning cards, Easy prefers nontrump, then lower rank. This does not guarantee winning the game.
guided-candidates = This rule branch's candidates: { $cards }. All legal cards remain playable.
guided-early-attempt = Which legal card overtakes the current lead? One player still follows.
guided-rule-early = One player still follows. Easy chooses among ALL cards currently winning: non-trumps first, then lower rank; first exact tie. The condition applies to Easy's selected card, not to every candidate. Neither the trick nor strategic quality is guaranteed. Every legal card stays free.
guided-early-trumpf = Easy's selected card is trump. In Grand only the four Jacks are trumps; they never follow their printed suit. The remaining player can overtrump with a higher Jack.
guided-early-master = Easy's selected card is a master of its follow class: higher cards are known or in your hand. The remaining player can still trump if they need not follow the side suit. In Grand only the four Jacks are trumps; they never follow their printed suit.
guided-memory = Open card memory
guided-memory-hide = Close card memory
guided-memory-counts = Frozen knowledge: own cards { $own }, played { $played }, unseen { $unseen }.
guided-known-skat = Your known Skat: { $count } cards.
guided-unknown-skat = The Skat is unknown. No holder is assigned to unseen cards.
guided-trumpf = Trumpf outside: { $count } (neither your hand, played cards nor your known Skat).
guided-source = Trick { $trick }: { $seat } plays { $card }.
guided-void-yes = Yes, failed to follow
guided-void-no = No, followed
guided-proves-void = This card proves a void in the led follow class at this play. Buben belong to Trumpf in Farbspiel and Grand, never to their printed suit.
guided-only-card = This card followed the led class and is now known. It does not establish the holder of another unseen card.
guided-winner = Actual trick winner: { $seat }.
guided-unknown = I don't know – show me
guided-reveal = Deliberately reveal the rule answer
guided-return = Skip dialogue / return to free play
guided-figures = Request a separate comparison
guided-model-title = Comparison of the original decision – separate from Easy
guided-budget = Game { $game }, decision after { $actions } actions. Effort: { $samples } distributions, { $nodes } steps per task.
guided-model-unavailable = No usable comparison is available for this decision. The rule answer needs no estimate.
guided-basis-own = Basis: frozen own view, no later card knowledge.
guided-consider = Consider card: { $card }
guided-bid-current = Current public bid: { $bid }.
guided-bid-current-none = No bid has been made yet.
guided-bid-orient = Do you answer the current bid (hold), or must you name a bid yourself?
guided-bid-holds = I answer: hold
guided-bid-asks = I name a bid
guided-bid-threshold-hold = You decide whether to hold { $value }. Does Easy's ceiling for your own ten cards reach { $value }?
guided-bid-threshold-ask = The next standard bid is { $value }. Does Easy's ceiling for your own ten cards reach { $value }?
guided-bid-threshold-none = No standard bid above { $bid } exists. Can Easy's rule still bid?
guided-bid-within-yes = Yes, within the ceiling
guided-bid-within-no = No, above the ceiling
guided-bid-rule = Easy's rule: { $action }.
guided-bid-game = Candidate from your own ten cards: { $game }, ceiling { $ceiling }.
guided-bid-weak = No game reaches the rule's thresholds: ceiling 0, so Easy passes.
guided-bid-branch-suit = Suit game: the strongest suit by Easy's strength count; value = base value × (Spitzen + 1).
guided-bid-branch-grand = Grand: at least two Buben and enough strength; value = 24 × (Spitzen + 1).
guided-bid-branch-null = Null: at most one unsafe suit; fixed value 23.
guided-bid-within = Value at stake { $value } ≤ ceiling { $ceiling }.
guided-bid-above = Value at stake { $value } > ceiling { $ceiling }.
guided-bid-no-value = No higher standard value exists; only Pass is possible.
guided-bid-caveat = The ceiling is a conditional rule of thumb from your own ten cards, not a guaranteed contract value or a promise to win. Spitzen count from your hand only; the hidden Skat cannot be relied on to supply missing ones.
guided-bid-act = Now choose any legal bidding action.
guided-pre-orient-pickup = Skat pickup: from which branch does Easy's rule build the candidate for your own ten cards?
guided-pre-orient-discard = Discard: from which branch does Easy's rule build the candidate for your twelve cards?
guided-pre-grand = Grand (at least two Buben, strength 70 or more)
guided-pre-suit = Suit game (strongest suit at strength 60 or more)
guided-pre-null = Null (at most one unsafe suit)
guided-pre-weak = No threshold reached
guided-pre-threshold-pickup = Candidate: { $game }. Does Easy's strength count for your ten cards reach the Hand threshold { $threshold }?
guided-pre-hand-yes = Yes: Hand
guided-pre-hand-no = No: pick up the Skat
guided-pre-threshold-discard = Candidate: { $game }. Name one card Easy puts away as one of its two discards.
guided-pre-consider = Consider discarding: { $card }
guided-pre-game = Candidate: { $game }.
guided-pre-branch-grand = Grand branch: at least two Buben and Grand strength of 70 or more.
guided-pre-branch-suit = Suit branch: the strongest suit reaches strength 60.
guided-pre-branch-null = Null branch: no suit reaches 60, at most one unsafe Null suit.
guided-pre-branch-weak = No branch reaches its threshold: Easy keeps counting with the strongest suit.
guided-pre-strength-hand = Strength { $strength } ≥ Hand threshold { $threshold }: Easy plays Hand.
guided-pre-strength-pickup = Strength { $strength } < Hand threshold { $threshold }: Easy picks up the Skat.
guided-pre-strength-null = In Null the rule counts no strength (0): Easy always picks up the Skat.
guided-pre-strength-count = Strength count: Trumpf Buben 14 ({ $highest } Bube 18), Trumpf Ace and Ten 11, other trumps 8; side Ace 10; side Ten 6 with its Ace or two more cards, else 1; empty side suit 3 (not in Grand).
guided-pre-keeps = Easy keeps trumps, Aces and Tens guarded by their Ace; otherwise short suits and loose Tens go first.
guided-pre-keeps-null = In Null, Easy puts away the highest cards first.
guided-pre-keep-side = { $card }: side card, suit length { $length }.
guided-pre-keep-null = { $card }: high Null card.
guided-pre-keep-trumpf = { $card }: trump, only because nothing weaker is left.
guided-pre-keep-ass = { $card }: Ace, only because nothing weaker is left.
guided-pre-keep-ten = { $card }: guarded Ten, only because nothing weaker is left.
guided-pre-tie = Ranked equally and also correct: { $cards }.
guided-pre-fallback = Easy's wanted action is not legal here; the first legal action is shown.
guided-pre-caveat-pickup = A conditional rule of thumb from your own ten cards, not a promise to win; the hidden Skat stays unknown.
guided-pre-caveat-discard = A conditional rule of thumb; the discarded Augen count for you. Not a promise to win.
guided-pre-act-pickup = Now choose freely: Hand or pick up the Skat.
guided-pre-act-discard = Now put away any two cards.
guided-unsupported-kontra = No guided dialogue is verified for this Kontra/Re position. Continue free play.
guided-unsupported-kontra-ouvert-round = Ouvert Kontra round before the reveal: no guided dialogue. Choose Kontra or No Kontra freely.
guided-unsupported-kontra-ouvert = Kontra and Re in a Null Ouvert game: no guided dialogue. Continue free play.
guided-kontra-public-kontra = Public: { $game }, no Kontra so far (factor ×1). You defend and may say Kontra before your first card.
guided-kontra-public-re = Public: { $game }, a defender said Kontra (factor ×2). As declarer you answer now: Re or No Re.
guided-kontra-orient-kontra = If you say Kontra, by which factor are the game points written down multiplied?
guided-kontra-orient-re = If you answer with Re, by which factor are the game points written down multiplied?
guided-kontra-factor-button = ×{ $factor }
guided-kontra-threshold-kontra = Factor ×{ $factor }. Easy says Kontra with at least { $threshold } Trumpf in its own hand. Do you hold at least { $threshold } Trumpf?
guided-kontra-threshold-re = Factor ×{ $factor }. Easy says Re from strength { $threshold } for its own cards (after a pickup including the discarded cards). Does your strength reach { $threshold }?
guided-kontra-threshold-kontra-grand = Factor ×{ $factor }. In Grand only the four Buben are Trumpf. Easy says Kontra with at least { $threshold } Trumpf in its own hand. Do you hold at least { $threshold } Trumpf?
guided-kontra-threshold-re-grand = Factor ×{ $factor }. In Grand only the four Buben are Trumpf. Easy says Re from strength { $threshold } for its own cards (after a pickup including the discarded cards). Does your strength reach { $threshold }?
guided-kontra-threshold-kontra-null = Factor ×{ $factor }. Null has no Trumpf. Easy's Kontra rule counts the Trumpf in its own hand. Does this rule supply an assessment of a Null game?
guided-kontra-threshold-re-null = Factor ×{ $factor }. Null has no Trumpf. Easy's Re rule compares a strength score built from Trumpf, Aces and Tens. Does this rule supply an assessment of a Null game?
guided-kontra-applies-yes = Yes, the rule applies in Null
guided-kontra-applies-no = No, the rule does not apply in Null
guided-kontra-yes = Yes, the condition holds
guided-kontra-no = No, the condition does not hold
guided-kontra-act-kontra = Now choose freely: Kontra or any legal card. Playing a card declines Kontra; after your first card Kontra is no longer offered.
guided-kontra-act-re = Now choose freely: Re or No Re.
guided-kontra-count-kontra-yes = Trumpf in your hand: { $count } ≥ { $threshold }: Easy says Kontra.
guided-kontra-count-kontra-no = Trumpf in your hand: { $count } < { $threshold }: Easy says no Kontra and plays a card.
guided-kontra-card = Easy's ordinary card rule plays { $card }; this lesson explains only the Kontra condition, not this card.
guided-kontra-count-re-yes = Strength { $count } ≥ Re threshold { $threshold }: Easy says Re.
guided-kontra-count-re-no = Strength { $count } < Re threshold { $threshold }: Easy says No Re.
guided-kontra-count-kontra-grand = Trumpf in your hand: { $count } of the four Buben < { $threshold }: in Grand Easy's Kontra condition never holds, so Easy says no Kontra and plays a card.
guided-kontra-count-kontra-null = Null has no Trumpf, so Easy's Trumpf count gives no assessment: Easy says no Kontra and plays a card.
guided-kontra-count-re-null = Null has no Trumpf and Easy's strength score has no Null value, so its Re condition never holds: Easy says No Re.
guided-kontra-ouvert-view = In an Ouvert game the declarer's hand is revealed to the defenders. Easy's rule below does not use that reveal: it uses only the cards and public facts listed here, and nothing beyond that view is inferred.
guided-kontra-fact-factor = Kontra doubles and Re quadruples the game points written down; neither changes whether the bid is reached.
guided-kontra-caveat-kontra = Five Trumpf are Easy's rule of thumb, not proof of a winning defence; the outcome of the game stays unknown.
guided-kontra-caveat-re = Strength is Easy's heuristic score, not a probability and not a rule of Skat; the outcome of the game stays unknown.
guided-kontra-caveat-kontra-grand = That Easy never says Kontra in Grand is a limit of its rule of thumb, not a rule of Skat: Kontra stays allowed, and the outcome of the game stays unknown.
guided-kontra-caveat-null = This rule of thumb supplies no Null-specific assessment. That is its limit, not a rule of Skat: Kontra and Re stay allowed, and the outcome of the game stays unknown.
guided-kontra-waiting = Let us observe the actual next public step.
guided-kontra-complete = The actual next step
guided-kontra-reply-re = { $seat } answers with Re: the factor is now ×{ $factor }.
guided-kontra-reply-kein-re = { $seat } answers with No Re: the factor stays ×{ $factor }.
guided-kontra-resumed = Card play resumes: { $seat } plays { $card }. Factor ×{ $factor }.
guided-kontra-declined = You played { $card } in trick { $trick }: no Kontra, the factor stays ×{ $factor }. Kontra is no longer offered to you in this game.
guided-ann-public-hand = Public: bid { $bid }, Hand – the Skat stays unknown.
guided-ann-public-pickup = Public: bid { $bid }, Skat picked up – you know your two discarded cards.
guided-ann-orient = Announcement: which branch supplies Easy's preferred game for your cards (after a pickup including your discarded cards)?
guided-ann-threshold = Preferred: { $game }. Does its plain game value (Spitzen from your known cards, plus Hand when playing Hand) reach the bid { $bid }?
guided-ann-fits-yes = Yes: the value is enough
guided-ann-fits-no = No: the value falls short
guided-ann-act = Now freely choose any legal announcement.
guided-ann-preferred = Preferred game: { $game }.
guided-ann-skat-hand = Hand: the Skat stays unknown and is not counted.
guided-ann-skat-known = Counted as well: your discarded cards { $cards }.
guided-ann-fits = Plain value { $value } ≥ bid { $bid }: Easy announces the preferred game.
guided-ann-short = Plain value { $value } < bid { $bid }: the preferred game falls short.
guided-ann-candidates = Suit games and Grand whose value reaches the bid: { $games }.
guided-ann-candidate = { $game } { $value } (strength { $strength })
guided-ann-strongest = Easy takes the strongest of them: { $game }.
guided-ann-tie = Equally strong: { $games }. Easy takes the later one in the order { $order }: { $game }.
guided-ann-no-fit = None of Easy's candidates reaches the bid { $bid } with the plain value of your known cards: Easy falls back to Grand. The actual game value, and so whether the game ends up overbid, is still unknown: Spitzen in an unknown Skat and earned levels such as Schneider can raise it.
guided-ann-ouvert = Null without an unsafe suit in your ten cards: Easy plays ouvert.
guided-ann-null-plain = Null with { $count ->
        [one] one unsafe suit
       *[other] { $count } unsafe suits
    } in your ten cards: Easy plays plain Null.
guided-ann-plain = Null ouvert is not available here; plain Null is shown.
guided-ann-caveat = A conditional rule of thumb of Easy from your known cards and the public bid, not a promise to win and not a rating of the announcement.
# Learning history (M8 foundation, D-70)
learning-open = My Skat …
learning-title = My Skat
learning-memory-only = Not saved: no data folder is available, so this history only lasts until the app closes.
learning-file = Saved locally in: { $path }
learning-retention = Kept on this computer across restarts until you reset it. Contains counting events and bounded catalogue/live Abstich response evidence, no full deals or recordings.
learning-damaged-kept = The file { $path } was left unchanged. New events are kept only until the app closes and are not saved, so nothing in the file is overwritten.
learning-set-aside = Rename damaged file and start a new history
learning-set-aside-done = The previous file was kept as { $path }.
learning-save-failed = Could not save the learning history: { $reason }
learning-error-invalid = The learning history file is damaged or inconsistent.
learning-error-format = The learning history file has an unsupported format version (perhaps from a newer version).
learning-error-large = The learning history file is too large.
learning-error-io = The learning history file could not be read or written. Check the folder and permissions.
learning-descriptive = Counts of what was observed – not a measure of skill or understanding.
learning-empty = No counting questions observed yet. Switch on counting questions in the settings or open counting training in the Game menu; this overview fills as you answer, ask for help or skip.
learning-limited = Only { $count } question(s) observed so far – too few for any conclusion.
learning-observed = { $count } questions observed in { $attempts } games or attempts.
learning-full = The learning history is full; new events are not recorded. Reset it to record again.
learning-col-topic = Topic
learning-col-context = Where
learning-col-opportunities = Asked
learning-col-answers = Answers (exact)
learning-col-unaided = Without help (exact)
learning-col-help = Help shown
learning-col-skips = Skipped
learning-of-exact = { $count } ({ $exact })
learning-legend = Every column counts its own event. Answers given with visible or requested help never count as “without help”. Practice attempts, retries of the same deal and counting training on fixed positions are listed separately from series games; none of these rows is a new, unseen task.
learning-topic-trumpf = Remaining Trumpf
learning-topic-voids = Proven voids
learning-topic-augen = Augen won
learning-topic-played = Cards played
learning-context-series = Series
learning-context-practice = Practice
learning-context-retry = Practice retry
learning-reset = Reset learning history …
learning-reset-confirm = Delete the whole learning history permanently? Games, recordings and scores are not affected.
learning-reset-yes = Delete history
learning-reset-no = Cancel
learning-close = Close
godot-learning-locked = Another instance of Grand-Coach is already running. This window does not save learning history.

# Focused counting training (D-71)
training-open = Training …
training-title = TRAINING
training-banner = COUNTING TRAINING · { $topic } · Position { $position } of { $count } · Round { $presentation }
training-isolation = Outside the game: your running game waits unchanged. Nothing here counts for the score sheet or is saved as a game.
training-return = Back to the game
training-intro = Choose a theme and play the card you think is right.
training-start-trumpf = Practise remaining Trumpf
training-start-voids = Practise proven voids
training-note-trumpf = Farbspiel and Grand. Null has no Trumpf and is not included.
training-note-voids = Public evidence only: who did not follow a led group.
training-practice-only = Every position is a fixed practice position. Repeats are practice, not a new task and no proof of skill. Answers, help and skips go into the learning history.
training-topic = Topic:
training-question = Question
training-result = Result
training-was-assisted = Help was visible in this round; it counts as assisted.
training-retry = Try again
training-next = Next position
training-fixture-note = Fixed practice position, version { $version }. The learning history stores only position, version and your events, no cards.
training-seat-you-declarer = { $seat } (you, declarer)
training-seat-you = { $seat } (you)
training-seat-declarer = { $seat } (declarer)
training-void-seats = Publicly proven for: { $seats }
training-contract = Game: { $game } · bid to { $bid } · declarer: { $declarer }
training-role-declarer = You sit in { $seat } and are the declarer.
training-role-defender = You sit in { $seat } and defend with your partner against the declarer in { $declarer }.
training-tricks = Tricks so far
training-trick = Trick { $number }: { $leader } leads, { $winner } wins.
training-table = On the table
training-you-lead = Still empty – you lead.
training-your-turn = It is your turn. Count before you choose a card.
training-hand = Your hand
training-discard = Your own discard (known to you)
training-skat-unknown = You do not know the Skat.
godot-focus-skat-own = Your discard: { $cards }
learning-context-training = Counting training
learning-context-training-repeat = Counting training, repeat
learning-responses-title = Answers by observed result
learning-col-exact = Exact
learning-col-too-high = Too high
learning-col-too-low = Too low
learning-col-unrecorded = Wrong, value not stored
learning-col-skipped = Skipped
learning-split = { $unaided } + { $assisted }
learning-responses-legend = Each cell: without help + with help. “Too high” and “too low” compare your answer only with the exact count stored with it; answers recorded before this version stored no exact count, so a wrong one is listed as “value not stored” and its deviation stays unknown. These categories describe the answer you gave, not why you gave it, and say nothing about skill or play.
learning-compare-title = Earlier and recent answers
learning-compare-sparse = { $topic }: { $count } answered or skipped – a comparison needs at least { $needed }.
learning-col-window = Answers
learning-col-attempts = Attempts
learning-window-earlier = Earlier: no. { $first }–{ $last }
learning-window-recent = Most recent: no. { $first }–{ $last }
learning-attempt-range = #{ $low }–#{ $high }
learning-compare-legend = Per topic, the { $window } answers or skips before the last { $window } are set beside the last { $window }, numbered in the order they were saved. Mixed places and help are shown, not corrected for: a difference between the windows is no trend, progress or transfer to new deals.
learning-provenance-title = Question rules recorded with each question
learning-provenance-lesson = { $family } (version { $version }): { $count } asked
learning-provenance-unversioned = Saved before versions were stored: { $count } asked (version unknown)
learning-family-quiz = In-game counting quiz
learning-family-focused = In-game focused counting
learning-family-training = Counting training
learning-strategic-separate = This section describes counting answers only. Mechanism responses and selected reviewed moves are separate.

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

opponent-strength = Strength: { $level }
opponent-mode = Mode: { $mode }
opponent-portrait = Caricature of { $player }
augen-title = Card points
augen-reveal = Show card points (press and hold)
augen-hidden = Hidden. Press and hold the button to look; releasing hides them at once.
augen-none = No trick completed yet.
augen-declarer = Declarer { $player }: { $augen }
augen-defence = Defenders { $player }: { $augen }
augen-player = { $player }: { $augen }
augen-skat-excluded = Completed tricks only; the Skat is not counted.

focus-trumpf = Focus: Remaining Trumpf
focus-void = Focus: Proven voids
focus-side = Focus: Trumping a full side card
focus-partner = Focus: Partner overtaking
focus-position = Position { $number } of { $count }
focus-unseen = Not previously presented in this app history. An answer without help can be recorded as a first unaided response.
focus-practice = Practice. This presentation receives no credit as a first unseen unaided response.
godot-practise-theme = Practise this theme
godot-practise-theme-named = Practise: { $theme }
focus-limits = History knows only exposure in this app file. Resetting, missing or unreadable history does not prove novelty. This is no evidence of learning efficacy or transfer at a real table.
focus-topics = Choose a topic
focus-leader = { $seat } led; cards are shown in play order.
focus-question-abstich = Suppose you play the legal card { $card }: Is a later opponent trumping this full side card possible, certain or absent?
focus-question-overtake = Suppose you play the legal card { $card }: Can your partner, playing later, overtake the declarer in this trick – possible, certain or absent?
focus-judgement-note = Judge only this mechanism. The question recommends no card. “Possible” means some, “certain” all distributions consistent with your view. Other legal cards remain valid.
focus-possible = Possible, but not certain
focus-certain = Certain
focus-absent = This mechanism is absent
focus-count = Exact count
focus-correct = The answer to this question is correct.
focus-incorrect = The answer to this question disagrees with the bounded analysis.
focus-skipped = Skipped; feedback is now visible.
godot-focus-observe-title = Which observation supported your answer?
godot-focus-observe-note = Optional. Your answer is already recorded and stays as given; naming an observation or skipping does not change it. Help shows the feedback; the observation then counts as assisted.
godot-focus-observe-card = Card { $card } on the table
godot-focus-observe-skat-card = Card { $card } in your Skat
godot-focus-observe-hand = My own hand
godot-focus-observe-trumpf = The count of Trumpf not yet seen
godot-focus-observe-seats = The order of the seats in the trick
godot-focus-observed = Observation named: { $choice }.
godot-focus-observed-supported = The analysis behind the feedback names this observation among its evidence.
godot-focus-observed-other = The analysis behind the feedback does not name this observation; others are named there.
godot-focus-observation-skipped = Observation skipped.
godot-learning-observations = Observation responses (catalogue): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-live-observations = Observation responses (live Abstich question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-overtake-observations = Observation responses (live partner-overtaking question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
focus-unscored = Unscored: skipped or insufficient analysis.
focus-unavailable = Position or history unavailable; no reliable score or novelty credit.
focus-abstich-evidence = { $seat } can trump only with no { $suit } and at least one Trumpf. There are { $cards } unseen cards of that suit and { $trumps } unseen Trumpf; their holders are unknown.
focus-abstich-certain-evidence = In every distribution consistent with your view, { $seat } holds no { $suit } and at least one Trumpf, so it can trump. There are { $cards } unseen cards of that suit and { $trumps } unseen Trumpf; this follows from counting, not from knowing who holds what.
focus-overtake-evidence = Partner in { $seat }: { $cards } unseen higher cards of the led class are feasible. { $trumping }
focus-trumping-possible = Trumping when void in the led suit is also consistent with the view.
focus-no-trumping = An additional way by trumping is not established here.
focus-boundary-note = An absent mechanism means neither safe nor optimal. A possibility does not predict which cards are actually held or played.
focus-hand-structure = Focus: Own Trumpf and Spitzen
focus-game-value = Focus: Game value against the bid
focus-next-lead = Focus: Who leads next and where the declarer plays
godot-focus-question-next-lead = Suppose you play the legal card { $card } as the last card of this trick: which seat leads the next trick, and at which position (first, second or third) does the declarer then play?
godot-focus-next-lead-choice = { $seat } leads; the declarer plays { $position }
godot-focus-next-lead-first = first
godot-focus-next-lead-second = second
godot-focus-next-lead-third = third
godot-focus-next-lead-result = { $seat } leads the next trick; the declarer ({ $declarer }) then plays { $position }.
godot-focus-next-lead-note = This follows from the trick and the seat order alone. It says nothing about whether taking or giving up the lead is better; every other legal card stays valid.
godot-focus-next-lead-prompt-note = Only the seats are asked. The question recommends no card; every legal card stays valid.
focus-null-overtaking = Focus: Can a later defender still take the Null trick?
godot-focus-question-null-overtake = Suppose you, the Null declarer, play the legal card { $card } and it wins the trick so far: can a defender playing later in this trick still take it – possible, certain or absent?
godot-focus-null-overtake-prompt-note = “Possible” means some, “certain” every distribution of the hidden cards consistent with your view. The question recommends no card; every legal card stays valid.
godot-focus-null-overtake-possible = Possible: some distributions let a later defender take the trick
godot-focus-null-overtake-certain = Certain: every distribution lets a later defender take the trick
godot-focus-null-overtake-absent = Absent: no distribution lets a later defender take the trick
godot-focus-null-overtake-evidence = Unseen higher cards of the led suit: { $unseen }; a later defender could hold { $cards } of them.
godot-focus-null-overtake-note = This states only whether a later defender is able to take the trick, not whether they will, and not which card is best. Every other legal card stays valid.
focus-druecken = Focus: What a discard fixes
godot-focus-druecken-seat = You are { $seat }. You won the bidding and picked up the Skat; no card has been discarded yet.
godot-focus-question-druecken-augen = Suppose you play { $game } and put { $cards } into the Skat: how many Augen are in the Skat?
godot-focus-question-druecken-open = Suppose you play { $game } and put { $cards } into the Skat: in how many side suits of { $game } is no card left among your ten cards? Buben and the Trumpf suit count as Trumpf, not as side suits.
godot-focus-druecken-note = Only this fact is asked. The question recommends no discard and no game; every other legal discard stays valid.
godot-focus-why-druecken-augen = The two cards are worth { $augen } Augen; they count for the declarer at the end whatever happens in play.
godot-focus-why-druecken-none = After the discard every side suit of { $game } still holds a card.
godot-focus-why-druecken-open = After the discard these side suits of { $game } hold no card: { $suits }.
focus-augen-balance = Focus: Augen balance at the last seat
godot-focus-question-balance-61 = Suppose you play { $card }: how many Augen does the declarer still lack to 61 afterwards? Counted are the Augen of earlier tricks, of this trick and of your discarded Skat.
godot-focus-question-balance-60 = Suppose you play { $card }: how many Augen do the defenders still lack to 60 afterwards? Counted are only the Augen of earlier tricks and of this trick; the Skat is not counted for a defender because you do not know it.
godot-focus-question-balance-31 = Suppose you play { $card }: how many Augen do the defenders still lack to 31 afterwards? Counted are only the Augen of earlier tricks and of this trick; the Skat is not counted for a defender because you do not know it.
godot-focus-balance-note = Only this balance is asked. The question recommends no card; every other legal card stays valid.
godot-focus-why-balance-declarer = The declarer has { $augen } Augen (Skat and won tricks, this trick { $trick }); { $lacks } are missing to 61.
godot-focus-why-balance-defenders = The defenders have { $augen } Augen from tricks (this trick { $trick }, without the Skat); { $lacks } are missing to { $goal }.
godot-focus-balance-trick-won = won
godot-focus-balance-trick-lost = lost
focus-partner-lead = Focus: Can my partner take my lead?
godot-focus-question-partner-lead = Suppose you lead the legal card { $card }: can your partner take the trick – possible, certain or absent?
godot-focus-partner-lead-prompt-note = “Possible” means some, “certain” every distribution of the hidden cards consistent with your view, including the unknown Skat. The question recommends no card; every legal card stays valid.
godot-focus-partner-lead-possible = Possible: some distributions let your partner take the trick
godot-focus-partner-lead-certain = Certain: every distribution lets your partner take the trick
godot-focus-partner-lead-absent = Absent: no distribution lets your partner take the trick
godot-focus-partner-lead-note = This states only whether your partner is able to take the trick, not whether they will, whether they should, or which lead is best. Every other legal card stays valid.
focus-trumpf-standing = Focus: higher Trumpf still out
godot-focus-question-standing = You are the declarer and lead. Suppose you play { $card }: how many higher Trumpf can still be in the hands of the other two players? Counted are the Trumpf above { $card } that are neither in your hand nor were seen in earlier tricks or your discarded Skat.
godot-focus-standing-note = Only this finding is asked. The question recommends no card; every other legal card stays valid.
godot-focus-why-standing-none = No Trumpf above { $card } is unseen.
godot-focus-why-standing-exact = Still unseen above { $card }: { $cards }. All { $max } are in the hands of the other two players.
godot-focus-why-standing-skat = Still unseen above { $card }: { $cards }. You do not know the Skat: the other two hands hold at least { $min } and at most { $max } of them.
focus-trumpf-range = Focus: Trumpf range of declarer and partner
godot-focus-question-range-smallest = You lead. How many Trumpf does { $whose } ({ $seat }) hold at least? Counted over every distribution of the unknown cards that fits what you see; the Skat is unknown.
godot-focus-question-range-largest = You lead. How many Trumpf does { $whose } ({ $seat }) hold at most? Counted over every distribution of the unknown cards that fits what you see; the Skat is unknown.
godot-focus-range-declarer = the declarer
godot-focus-range-partner = your partner
godot-focus-range-note = Only this end of the range is asked. The question recommends no card.
godot-focus-why-range = { $whose } ({ $seat }) holds at least { $min } and at most { $max } Trumpf. You hold { $own }, { $played } have been played, { $unseen } are unseen (in the two other hands or the Skat).
godot-focus-range-void = Publicly shown without Trumpf: { $seats }
focus-trick-safety = Focus: Can a later defender still beat my card?
godot-focus-question-safety-any = You are the declarer. Suppose you play { $card }: can a defender who plays later still beat the trick, with a higher card of the led class or by Stechen?
godot-focus-question-safety-higher = You are the declarer. Suppose you play { $card }: can a defender who plays later still beat the trick with a higher card of the led class?
godot-focus-question-safety-trumping = You are the declarer. Suppose you play { $card }: can a defender who plays later still beat the trick by Stechen, that is with a Trumpf because they cannot follow the led class?
godot-focus-safety-note = “Possible” means some, “certain” every distribution of the hidden cards consistent with your view. Only this finding is asked; the question recommends no card and every legal card stays valid.
godot-focus-safety-higher-unseen = Unseen higher cards of the led class: { $cards }.
godot-focus-safety-higher-none = No higher card of the led class is unseen.
godot-focus-safety-trumps-unseen = Unseen Trumpf that could beat { $card } by Stechen: { $cards }.
godot-focus-safety-trumps-none = No Trumpf that could beat { $card } by Stechen is unseen.
godot-focus-safety-note-after = This states only whether a later defender is able to beat the trick, not whether they will, and not which card is best. Every other legal card stays valid.
focus-opposing-trumpf = Focus: Opposing Trumpf after a Trumpf lead
godot-focus-question-opposing-fewest = Suppose you lead { $card } as declarer and both defenders follow: how many opposing Trumpf can remain in the defenders' hands afterwards at the fewest? Counted over every distribution that fits your view.
godot-focus-question-opposing-most = Suppose you lead { $card } as declarer and both defenders follow: how many opposing Trumpf can remain in the defenders' hands afterwards at the most? Counted over every distribution that fits your view.
godot-focus-opposing-note = Only this bound is asked. The question recommends no lead; every other legal card stays valid.
godot-focus-why-opposing = After this trick the defenders hold at least { $min } and at most { $max } Trumpf. A defender with Trumpf follows with exactly one, one without plays none; an unknown Skat takes its Trumpf out of the defenders' hands.
godot-focus-opposing-none = In no possible distribution does an opposing Trumpf remain.
focus-null-exposure = Focus: Null suit and a low lead
godot-focus-question-null-exposure = You are the Null declarer and lead the first trick. Look at your { $suit } cards: can a defender hold an unseen { $suit } card that is lower than every { $suit } card you hold – possible, certain or absent? Your own discard and cards you hold are not unseen.
godot-focus-null-exposure-possible = Possible: a defender can hold a lower card
godot-focus-null-exposure-certain = Certain: a defender holds a lower card
godot-focus-null-exposure-absent = Absent: no defender holds a lower card
godot-focus-null-exposure-note = “Possible” means some, “certain” every distribution of the hidden cards consistent with your view. Only this finding is asked. The question recommends no card; every legal card stays valid.
godot-focus-why-null-exposure-absent = No { $suit } card lower than your lowest, { $lowest }, is unseen.
godot-focus-why-null-exposure-certain = Lower than your { $lowest } and unseen: { $cards }. At least one of them lies in a defender's hand in every possible distribution.
godot-focus-why-null-exposure-possible = Lower than your { $lowest } and unseen: { $cards }. You do not know the Skat: they may all lie there, or a defender may hold one.
godot-focus-null-exposure-limit = This states only whether a lower card can be in a defender's hand, not how the third seat replies, how later tricks go or whether the game is lost.
focus-null-defender = Focus: Can the Null declarer still stay under?
godot-focus-question-null-stay = Suppose you play the legal card { $card } as a Null defender before the declarer: can the declarer still play a legal card in this trick that does not take it – possible, certain or absent?
godot-focus-null-stay-prompt-note = "Possible" means some, "certain" every distribution of the hidden cards that fits your view (an unknown Skat included). The question recommends no card; every legal card stays valid.
godot-focus-null-stay-possible = Possible: in some distributions the declarer can stay under
godot-focus-null-stay-certain = Certain: in every distribution the declarer can stay under
godot-focus-null-stay-absent = Absent: in no distribution can the declarer stay under
godot-focus-null-stay-between = Counted after every legal card of your partner that falls before the declarer.
godot-focus-null-stay-note = This only says whether the declarer can stay under, not whether they will and not which card is best. Every other legal card stays valid.
focus-public-reading = Focus: What every seat can prove
godot-focus-question-reading = Looking only at what all three seats see (played cards, the seat order and the voids shown so far) and not at your own hand: can { $seat } still follow { $suit }? Possible, certain or absent?
godot-focus-reading-note = Only this evidence is asked. The question recommends no card; every legal card stays valid.
godot-focus-reading-possible = Possible: some distributions give { $seat } a { $suit } card
godot-focus-reading-certain = Certain: every distribution gives { $seat } a { $suit } card
godot-focus-reading-absent = Absent: no distribution gives { $seat } a { $suit } card
godot-focus-why-reading-unplayed = Not yet played in { $suit }: { $cards }.
godot-focus-why-reading-public = Public cards alone: { $seat } – { $status }.
godot-focus-why-reading-sharpened = Your own cards settle more: { $seat } – { $status }.
godot-focus-reading-status-possible = possible, not certain
godot-focus-reading-status-certain = certain
godot-focus-reading-status-absent = absent
godot-focus-reading-skat = The Skat is unknown to every seat and counts as a place for the cards.
focus-trick-news = Focus: What the last trick newly proved
godot-focus-question-news = You lead. Using only what you can see: for how many of the other two players did the trick just completed prove something new, either a void they had not shown before or a Trumpf range that moved by more than the Trumpf they played in it? Answer 0 if it proved nothing new.
godot-focus-news-note = Only this finding is asked. The question recommends no card; every other legal card stays valid.
godot-focus-fresh-offer = Fresh position in another trump suit
godot-focus-fresh-note = Optional: a new position from a fresh deal in a trump suit this session did not use. Answer unaided or with help; the feedback is the same exact feedback as in the catalogue.
godot-focus-fresh-position = Fresh position (seed { $seed }, generator revision { $number }). It counts neither as catalogue exposure nor as an unseen changed case.
godot-focus-fresh-position-learner = Fresh position.
godot-focus-fresh-none = No suitable fresh position was found. The game and the catalogue session stay unchanged.
godot-focus-why-news-none = The trick proved nothing new: no new void, and no Trumpf range moved beyond the Trumpf played in it.
godot-focus-why-news-void = { $seat } did not follow { $class }: that hand now holds none of it.
godot-focus-why-news-range = { $seat } can now hold { $min } to { $max } Trumpf (before the trick: { $before }).
focus-follow-suit = Focus: Who can still follow
godot-focus-question-follow = Before you lead, using your hand, the earlier tricks, the voids shown and the unknown Skat: can { $seat } still follow { $suit }? Possible, certain or absent?
godot-focus-follow-note = Only this evidence is asked. The question recommends no card and does not say what { $seat } plays; every legal card stays valid.
godot-focus-follow-possible = Possible: some distributions give { $seat } a { $suit } card
godot-focus-follow-certain = Certain: every distribution gives { $seat } a { $suit } card
godot-focus-follow-absent = Absent: no distribution gives { $seat } a { $suit } card
godot-focus-why-follow-unseen = Unseen in { $suit }: { $cards }.
godot-focus-why-follow-none = No { $suit } card is unseen.
godot-focus-why-follow-seat = { $seat } – { $status }.
focus-augen-target = Focus: Reachable Augen targets
godot-focus-question-target-declarer = You lead the next trick. Count only the Augen of the completed tricks and the cards you can see: are { $threshold } Augen reached for the declarer, still open or out of reach? Every remaining trick counts as winnable by either side; a Skat you have not seen counts for the declarer.
godot-focus-question-target-defenders = You lead the next trick. Count only the Augen of the completed tricks and the cards you can see: are { $threshold } Augen reached for the defenders, still open or out of reach? Every remaining trick counts as winnable by either side; a Skat you have not seen counts for the declarer.
godot-focus-target-note = Only this counting bound is asked, not what is likely. The question recommends no card; every legal card stays valid.
godot-focus-target-reached = Reached: every compatible outcome gets there
godot-focus-target-open = Open: some compatible outcomes get there, some do not
godot-focus-target-missed = Out of reach: no compatible outcome gets there
godot-focus-why-target-declarer = The declarer has { $proven } Augen so far; the smallest final total that fits your view is { $min }, the largest { $max }. Goal: { $threshold }.
godot-focus-why-target-defenders = The defenders have { $proven } Augen from tricks; the smallest final total that fits your view is { $min }, the largest { $max }. Goal: { $threshold }.
godot-focus-preplay-seat = You are { $seat }. No card has been played.
godot-focus-preplay-bidding = Bidding is still open; you have not seen the Skat.
godot-focus-preplay-hand = You are the declarer and play Hand at a bid of { $bid }.
godot-focus-preplay-note = Only this fact is asked. The question recommends no bid and no game.
godot-focus-question-trumpf = How many of your ten cards are Trumpf in { $game }? Jacks count as Trumpf.
godot-focus-question-spitzen = How many Spitzen count in { $game } with your ten cards, with or without? The run of Jacks and top Trumpf you hold, or miss, from the top.
godot-focus-question-value = In { $game }, compare only two contracts: Hand with nothing announced, and Hand Ouvert (in a suit game or Grand with Schneider and Schwarz announced). What is the lowest of their values that reaches the bid of { $bid } whatever the Skat holds?
godot-focus-why-trumpf = { $count } Trumpf in { $game }: { $jacks } Jacks and { $others } other Trumpf.
godot-focus-why-spitzen-mit = With { $count } in { $game }: you hold the unbroken run of { $count } from the top.
godot-focus-why-spitzen-ohne = Without { $count } in { $game }: the unbroken run of { $count } from the top is missing; a later Jack does not count.
godot-focus-why-spitzen-skat = The Skat is unknown. With its two cards the count can lie between { $low } and { $high }.
godot-focus-why-value = { $contract }: value { $low } to { $high } depending on the Skat; { $reach }.
godot-focus-why-value-skat = The lowest value is taken over every Skat you cannot exclude. Schneider and Schwarz made during play are not included.
godot-focus-reach-reached = reaches the bid with every Skat
godot-focus-reach-skat = reaches the bid only with some Skats
godot-focus-reach-play = does not reach the bid with the announced levels
godot-focus-reach-never = can never reach the bid
focus-history = Catalogue practice: observed answers
focus-unaided = Without visible help
focus-unseen-correct = First in this file, correct without help
focus-history-row = Attempt { $attempt } · { $task } v{ $version } · { $result } · { $support } · { $exposure }
focus-visible = Analysis visible
focus-request = Think first, reveal on request

mechanism-title = Mechanism responses: observed patterns
mechanism-limits = Conditional Abstich / partner overtaking answers only. No strategic mastery or inferred thoughts. These catalogue rows exclude ordinary games and same-deal practice; live Abstich responses have their own section. Counting stays separate; outside-app exposure is unknown.
mechanism-empty = No catalogue mechanism responses presented in this history.
mechanism-abstich = Conditional Abstich
mechanism-overtake = Partner overtaking
mechanism-first = First app-local presentation
mechanism-repeat = Repeated app-local practice
mechanism-exposure-unknown = Earlier exposure unknown
mechanism-assisted = Help available
mechanism-unaided = Without help
mechanism-eligible = App-local unseen changed case
mechanism-practice = Practice; no unseen-case eligibility
mechanism-denominators = Presented { $presented } · answered { $answered } · scored { $scored } · skipped { $skipped } · unknown { $unknown }
mechanism-patterns = Correct { $correct } · certainty overstated { $overstated } · possibility denied { $denied } · false presence { $false } · certainty understated { $understated }
mechanism-unscored = Unanswered { $unanswered } · unsupported answers { $unsupported }
mechanism-sparse = Fewer than 20 settled observations in this exact task/context: no comparison yet.
mechanism-earlier = Earlier 10 settlements in this task/context
mechanism-recent = Recent 10 settlements: descriptive comparison, no learning-effect claim

mechanism-training = Catalogue training
mechanism-training-repeat = Catalogue training, repeated task

# Reserved learner validation. No task answers or reserved position previews.
validation-entry = Prepare learner validation
validation-title = Learner validation · protocol 1
validation-intro = Four reserved tasks per session. Help, repeats and prior exposure are recorded separately. Skip, unclear and exit are always allowed. Stop on failed saves, wrong versions, broken positions or premature answers. Follow-up is planned after 7–14 calendar days; the actual interval is recorded.
validation-build = Build: { $build }
validation-initial = Deliberately start initial session
validation-delayed = Deliberately start delayed session
validation-prior = Have you seen this exact position before, including outside this app?
validation-none = Never seen before
validation-seen = Seen before
validation-unknown = Unknown
validation-own-words = Own words (optional)
validation-clarity = Clarity / unclear terms (optional)
validation-unclear = Task unclear
validation-save-stop = Validation stopped: this task cannot be reliably saved to durable storage. Return and report the failure. Do not open another task.
validation-exposure-note = Local history cannot establish external novelty. Unknown, missing, migrated or reset data cannot establish new unaided performance. Own words and clarity are assessed separately; these are no mastery or efficacy claims.
validation-complete = These four tasks are settled. Return to the game. Another attempt is practice only.
validation-counts = Opportunities: { $opportunities }; answers: { $answers }; scored: { $scored }; correct: { $correct }; wrong: { $wrong }; unsupported: { $unsupported }; skipped: { $skip }; unclear: { $unclear }; unanswered: { $unanswered }.
validation-support-counts = Opportunities with help: { $help }; assisted: { $assisted }; repeats: { $repeat }; exposure unknown: { $unknown }; first unaided scored answers with reported novelty: { $eligible }, correct: { $correct }.
validation-interval = Actual interval between first initial and delayed entries: { $seconds } seconds. Both UTC timestamps are in local history. This does not assert compliance with the planned calendar interval.
validation-demo = Demonstration using a public practice task – no reserved position or learner result.
validation-unexpected-aid = Unexpected additional aid seen – stop session
validation-stopped = Session stopped without an answer. Return to the game and record the reason locally. After unexpected aid, continue only after technical triage.
validation-position = Task { $number } of 4
validation-first = First recorded presentation. Only the first unaided scored answer with an explicit report of no prior exposure can be considered. Local history alone does not establish novelty.
validation-unclear-result = Recorded as unclear – not scored.

guided-null-middle-role = You play second in Null; one defender still follows. Buben and Zehnen follow their printed suit, without Trumpf.
guided-rule-null-middle = A current loser cannot win this trick for you. An overtake by the last defender only changes the winning defender; Easy’s discard is a heuristic with no game-win guarantee.
guided-null-middle-details = Rule details: candidates and ties
guided-null-middle-order = Easy takes the highest rank among current losers; on equal rank, the LAST card in legal order. Rank is within the card’s own suit: another suit never wins the led suit.
guided-null-middle-no-winners = None of your legal cards overtakes the lead.
guided-null-middle-winners = Cards that currently overtake the lead: { $cards }. A defender still follows.

guided-lead-orient = The table is empty and you lead. What is your role?
guided-lead-declarer = I lead as declarer
guided-lead-defender = I lead as defender
guided-lead-master = Which legal side card has no higher rank outside your hand and played cards?
guided-lead-attempt = Which legal card would you try for Easy's largest-Augen master lead?
guided-lead-definition = Own higher cards do not block a master; Grand Buben are Trumpf, never side-suit followers.
guided-lead-suit-definition = Own higher cards do not block a master; Buben and the announced suit are Trumpf, never side-suit followers.
guided-lead-risk = A void follower may trump. A side master does not guarantee the trick or game.
guided-rule-lead = Easy: { $card }. Most Augen; LAST exact tie in core legal order (heuristic).
guided-lead-details = Predicate and empty-table details
guided-lead-conservative = Known discarded higher cards still block a master; discarded Buben still count as outstanding Trumpf. This does not locate an unseen card.
guided-lead-empty = At an empty table, every legal lead starts ahead. This predicts no future winner.
guided-lead-source = Trick { $trick }: { $seat } has the lead; no card or current winner yet.
guided-lead-observe = Look at both actual replies. Does the last reply prove a void in the led suit?
guided-lead-candidates-risk = Candidates: { $cards }. A void follower may trump; no trick or game win guaranteed.
guided-lead-fixture-label = Fixture component: { $case } / { $stage } (not an ordinary route)
guided-draw-trumpf = Which legal card is Trumpf? In Grand it is the four Buben; in Farbspiel the trump suit also counts.
guided-draw-trumpf-attempt = Which legal Trumpf would you try for Easy's highest-Trumpf lead?
guided-draw-trumpf-definition = You lead as declarer with Trumpf in hand. Easy leads Trumpf when the policy counts Trumpf outside your hand and the played cards.
guided-draw-trumpf-risk = This does not show that a defender holds Trumpf, nor any reply, trick or game result.
guided-rule-draw-trumpf = Easy: { $card }. Highest Trumpf; last exact tie in legal order (heuristic, not optimal play).
guided-draw-trumpf-candidates-risk = Trumpf candidates: { $cards }. Own Skat, unseen cards and defenders stay possible locations; nothing is guaranteed.
guided-draw-trumpf-conservative = Own and played Trumpf are excluded from the count; known discarded Trumpf still counts. An unknown Skat is a possible location, not a proven holder.
guided-draw-trumpf-observe = Look at both actual replies. Does the last reply prove that hand cannot follow what you led (Trumpf or the led suit)?

# Null opening lead (#176)
guided-null-lead-candidates = Which cards may you lead onto this empty table?
guided-null-lead-attempt = Which lead comes first in Easy's cost ordering?
guided-null-lead-ranks = Null has no Trumpf. Printed suits apply, including Buben; rank: 7, 8, 9, 10, J, Q, K, A.
guided-null-lead-limit = Your aim is to avoid tricks. Neither defender's reply is known.
guided-rule-null-lead = Easy minimises (Trumpf, Augen, Null power), keeping the FIRST exact tie in legal order. Augen are a legacy sorting cost, not Null scoring or strategic value.
guided-null-lead-details = Ordering and empty-table limits
guided-null-lead-order = Power counts weaker cards of the printed suit (0–7). A zero-Augen 9 can precede a positive-Augen 10 in another suit: this is not universally the lowest printed rank.
guided-null-lead-empty = Every legal lead is a current-table winner only because the table is empty. This guarantees neither taking nor avoiding the completed trick or winning the game.

guided-suit-early-trumpf = Easy’s selected card is trump: all four Jacks and the announced suit are trumps; a Jack never follows its printed suit. The remaining player may overtrump with a higher trump.
guided-suit-early-master = Easy’s selected card is a master of its follow class: higher cards are known or in your hand. The remaining player may still trump if void in the side suit; all Jacks and the announced suit are trumps.

opponent-engine = Opponent engine:
engine-classic = Classic

live-abstich-start = Consider a hypothetical Abstich
godot-overtake-start = Consider a hypothetical partner overtake
godot-overtake-title = Live partner-overtaking question
live-abstich-title = Live Abstich question
live-abstich-note = Deliberate observation of your explicit answer. Selecting a candidate does not play or recommend it. Different candidates are separate hypothetical questions at the same decision, not extra game decisions.
live-abstich-select = Choose any legal candidate:
live-abstich-question = If I play { $card }, can { $player }, acting later, trump it in this trick?
live-abstich-unsupported = No supported question for this selection or mode. Empty analysis is not evidence of absence. The game remains unchanged; return to play or select another legal card.
live-abstich-help = Reveal deduction (with help)
live-abstich-assisted = With revealed help (sticky)
live-abstich-return = Return to unchanged game
live-abstich-history = Live Abstich: explicit responses
live-abstich-selection-bias = Deliberately entered and selected for positively supported risk. These counts cannot estimate how often risks or errors occur in ordinary play. No judgement of chosen cards, strategy, mastery or transfer. Candidates at one decision count as separate hypothetical questions.
live-abstich-source = Context: ordinary closed-display series · source: permitted player view, shared Abstich analysis · question/evidence v1 (Abstich) and v2 (proven absence). Absence is scored only when proven; an empty analysis alone is never absence. No novelty claim.
live-abstich-empty = No live Abstich observations in this available history. Sparse observations support no trend.
live-abstich-totals = Presented { $presented } · answered { $answered } · supported scored { $scored }
live-abstich-categories = Correct { $correct } · overstated certainty { $overstated } · denied possibility { $denied } · understated certainty { $understated }
live-abstich-remaining = Skipped { $skipped } · unanswered { $unanswered } · unsupported { $unsupported }
live-response-correct = Correct response
live-response-overstated = Overstated certainty
live-response-denied = Denied possibility
live-response-understated = Understated certainty
live-response-false-presence = Danger overstated: absence was provable here
godot-abstich-absent-accounted = Proven absence: every Trumpf is accounted for, so { $seat } cannot trump { $card }. This follows from counting the cards you can see, not from knowing who holds what.
godot-abstich-absent-evidence = Proven absence: in no distribution consistent with your view can { $seat } trump { $card }. Of { $trumps } unseen Trumpf, { $count } could be in the hand of { $seat }, but never together with no { $suit }. This follows from counting, not from knowing who holds what.
live-response-skipped = Skipped; no answer scored
live-response-unsupported = Unsupported; no answer scored
live-abstich-definition = Possible means at least one but not all permitted hidden distributions; Certain means all. Neither predicts actual play or reveals a hidden card holder. This question recommends no card.

setting-debrief-model = Experimental: prioritize debriefing with model estimates
setting-debrief-model-description = Changes only the order. Every decision receives Classic analysis. Model estimates are not facts or proof of a mistake. Without a usable model, Classic ordering stays active.

mode-hybrid = Hybrid (experimental)
mode-hybrid-description = Experimental proposals are verified by Classic search; Easy verifies with one sample. If the model is unavailable, the selected Classic level takes over. Quality and speed are unmeasured.
guided-null-defender-role = You defend in Null. The declarer is ahead and your partner still plays. There is no Trumpf; Buben follow their printed suit.
guided-null-partner-role = Your partner is ahead; the declarer still plays. In Null there is no Trumpf; Buben follow their printed suit.
guided-null-partner-attempt = Which legal card comes first by Augen, then ascending Null rank? Break ties by legal order.
guided-rule-null-partner = Easy compares all legal cards by Augen, then by ascending Null rank, taking the first tie. This is a simple fallback, not a guarantee of the trick or game.
guided-rule-null-defender = Easy chooses the highest-ranked card that leaves the declarer ahead for now; on equal rank, the last in legal order. Your partner can still overtake. This heuristic does not guarantee winning the game.

guided-null-defender-last-role = You defend in Null and play last. The declarer is ahead. There is no Trumpf; Buben follow their printed suit.
guided-rule-null-defender-last = Easy chooses the highest-ranked card that leaves the declarer ahead, with the last equal rank in legal order. This heuristic does not guarantee winning the game.
guided-null-defender-forced-attempt = Every legal card overtakes the declarer. Which does Easy choose by fewer Augen and lower Null rank?
guided-rule-null-defender-forced-middle = Every legal card overtakes the declarer for now. Easy chooses fewer Augen, then lower Null rank, with the first exact tie in legal order. Your partner still plays and may overtake. Every legal card remains playable; this does not determine the game outcome.

practice-compare = Compare with original
compare-title = Practice attempt vs. original game
compare-isolation = Read-only and in memory only: nothing is scored, saved or added to the learning history.
compare-no-ranking = Your own decisions side by side, each from what you could see then. This does not say which line was better; for that, use the ordinary coach analysis, which shows its source and uncertainty.
compare-all-same = Every own decision matched the original game.
compare-identical = { $count ->
    [one] 1 identical decision (same position, same action)
   *[other] { $count } identical decisions (same position, same action)
}
compare-decision = Decision { $number }
compare-original = Original game
compare-attempt = Practice attempt
compare-chose = Chosen: { $action }
compare-none = No decision at this point in this line.

guided-kontra-ouvert-before = At this decision the declarer’s hand is hidden. After the Ouvert Kontra round it is open to the defenders.
guided-kontra-ouvert-question = Does Easy assess your hand before deciding in this Ouvert round?
guided-kontra-ouvert-act = Choose freely: Kontra or No Kontra.
guided-kontra-ouvert-rule = Easy always chooses No Kontra in this round without assessing the hand. This is a limitation of Easy, not a rule of Skat; the outcome is unknown.
guided-kontra-ouvert-declined = You chose No Kontra before the reveal.
guided-kontra-ouvert-yes = Yes
guided-kontra-ouvert-no = No

guided-null-defender-lead-role = You defend in Null and lead. The declarer must take a trick to lose; neither reply is known.
guided-null-defender-lead-limit = Both replies are unknown. This heuristic guarantees neither the trick nor the game.

guided-feed-ouvert-view = The declarer's hand is open. Easy chooses from your legal cards and the current trick; the open hand does not change this rule.
guided-null-ouvert-defender-lead-role = You defend in Null Ouvert and lead. The declarer's hand is visible; your partner's hand is concealed.
guided-null-ouvert-defender-lead-limit = The visible hand does not determine either reply. This heuristic guarantees neither the trick nor the game.

strategic-title = Reviewed moves: classification of the selected moments
strategic-limits = Only the at most three moments a review selected per recording are counted. They are neither frequencies nor error rates of your play and no evidence of skill or learning effect.
strategic-empty = No reviewed recording in this history yet.
strategic-reviews = { $reviews ->
    [one] 1 review
   *[other] { $reviews } reviews
} (of these incomplete { $partial }) · moments { $moments }
strategic-counts = Moments { $total } · Decided well { $good } · weaker choice { $bad } · neither { $neutral }
strategic-sparse = Fewer than 20 moments of this topic: no comparison yet.
strategic-earlier = Earlier 10 moments of this topic
strategic-recent = Latest 10 moments: descriptive comparison, no evidence of a learning effect
guided-lead-fallback-attempt = Easy finds no side-suit card without a higher unseen card and has no own Trumpf left to draw. Which legal card is lowest by nontrump, fewer Augen and lower rank?
guided-lead-fallback-definition = A lead card starts the trick ahead. Your own higher cards do not block a master; this view counts only your hand and the cards already played.
guided-lead-fallback-risk = Easy's choice here is a heuristic. It says nothing about unseen cards and guarantees neither the trick nor the game.
guided-rule-lead-fallback = You lead and no legal side-suit card is a master by the counted cards, and no Trumpf is left to draw. Easy leads the lowest legal card: nontrump first, then fewer Augen and lower rank; the first exact tie. This guarantees neither the trick nor the game; every legal card remains playable.
guided-lead-fallback-ouvert = The declarer's hand is open. Easy's rule does not use it for this lead; check for yourself which cards can still follow.
mode-pre-play = Learned pre-play (experimental)
mode-pre-play-description = Experimental imitation model of Classic Strong decides bidding, Skat, discarding, announcements and card play, with the selected Easy/Medium/Strong temperature. It is clearly weaker than Classic Strong. Kontra/Re follow the Classic rules of thumb; any decision the model cannot take uses the selected Classic level. Retrying model loading requires an app restart.

godot-setting-restart-confirm = Start a new series? The current game and series progress will be lost.
godot-series-offer-title = Running series
godot-series-offer = Your series is not finished yet: you are at game { $number } of { $games }.
godot-series-offer-free = Your series is not finished yet: you are at game { $number }.
godot-series-continue = Continue series
godot-series-new = New series
godot-series-unreadable = The stored series cannot be opened, so a new one begins.
godot-settings-close = Back to the table

guided-rule-null-defender-forced-last = You play last and every legal card overtakes the declarer. Easy chooses fewer Augen, then lower Null rank; the first exact tie in legal order. Every legal card remains playable. This heuristic does not guarantee the game outcome or locate unseen cards.

guided-forced-early-attempt = Every legal card overtakes the lead, but none is a Trumpf or the highest card of its suit. One player still follows. Which card does Easy choose by nontrump, fewer Augen and lower rank?
guided-rule-forced-early = Every legal card overtakes the current lead and none is a Trumpf or a highest card of the led suit, so Easy has no early winner to prefer. Easy chooses among all legal cards: nontrump first, then fewer Augen and lower rank; the first exact tie. This guarantees neither the trick nor the game and says nothing about unseen cards; every legal card remains playable.

godot-display-scale = Display scale
godot-next-lead-start = Consider who leads next
godot-next-lead-title = Live question: who leads next
godot-live-response-incorrect = Different seats than the trick gives
godot-learning-next-lead = Live question who leads next ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the trick, { $other } differing, { $skipped } skipped. Counts only.
godot-learning-next-lead-observations = Observation responses (live question who leads next): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-null-overtake-start = Consider whether a defender can still take the trick
godot-null-overtake-title = Live question: can a later defender take the trick
godot-live-response-null-other = Differs from what the analysis shows for the later defenders
godot-learning-null-overtake = Live question whether a later defender can take the trick ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-learning-null-overtake-observations = Observation responses (live question whether a later defender can take the trick): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-augen-start = Consider how many Augen are still missing
godot-augen-title = Live question: how many Augen are still missing
godot-augen-question-declarer = Suppose you play the legal card { $card } as the last card of this trick as declarer: how many Augen do you still lack to 61 afterwards? Counted are the Augen of your tricks so far, this trick and, if you know it, your Skat.
godot-augen-question-defender = Suppose you play the legal card { $card } as a defender as the last card of this trick: how many Augen does your side still lack to 60 afterwards? Only the Augen of the tricks so far and this trick are counted; the Skat does not count because you do not know it.
godot-augen-prompt-note = The question asks for a number and recommends no card; every legal card remains valid.
godot-augen-amount = Missing Augen
godot-augen-submit = Answer with this number
godot-augen-result-declarer = You still lack { $lacks } Augen to 61 ({ $count } so far, { $trick } of them from this trick).
godot-augen-result-defender = Your side still lacks { $lacks } Augen to 60 ({ $count } so far; this trick holds { $trick } Augen).
godot-augen-skat-not-counted = The Skat, unknown to you, is not counted; the declarer lacks at most this many Augen.
godot-augen-note = This is only the count after this card, not a recommendation and not a statement about winning the game. Every other legal card remains valid.
godot-learning-augen = Live question on the missing Augen ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the count, { $other } differing, { $skipped } skipped. Counts only.
godot-trumpf-start = Consider how many opposing Trumpf can remain
godot-trumpf-title = Live question: how many opposing Trumpf can remain
godot-trumpf-question = Suppose you lead the legal Trumpf { $card } as declarer and both defenders follow: what is the fewest and what is the most opposing Trumpf that can remain in the defenders' hands afterwards? Counted over every distribution that fits your view.
godot-trumpf-prompt-note = The question asks for two numbers and recommends no lead; every legal card remains valid. A card that is not a Trumpf is not asked about.
godot-trumpf-min = Fewest opposing Trumpf
godot-trumpf-max = Most opposing Trumpf
godot-trumpf-submit = Answer with these two numbers
godot-trumpf-result = After this trick at least { $min } and at most { $max } opposing Trumpf can remain.
godot-trumpf-note = This is only the count after this lead, not a recommendation and not a statement about winning the game. Every other legal card remains valid.
godot-live-response-trumpf-other = Differs from the bounds the analysis shows for your view
godot-learning-trumpf = Live question on the opposing Trumpf after a lead ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching both bounds, { $other } differing, { $skipped } skipped. Counts only.


# Comparison with the trick that was played (#558)
godot-compare-start = Compare with the played trick
godot-compare-close = Close the comparison
godot-compare-title = Look back at your live question
godot-compare-note = One trick was played. What did not happen does not refute a possibility, and what did happen does not prove one. This changes no answer, score or history entry and recommends no card.
godot-compare-answer = Your answer: { $choice }
godot-compare-trick = The trick as played: { $cards }
godot-compare-winner = Trick winner: { $seat }.
godot-compare-abstich-yes = { $seat } played a Trumpf in this trick.
godot-compare-abstich-no = { $seat } did not play a Trumpf in this trick.
godot-compare-overtake-yes = { $seat } took the trick from the declarer.
godot-compare-overtake-no = { $seat } did not take the trick from the declarer.
godot-compare-next-lead-yes = The trick winner leads the next trick, as the exact result stated.
godot-compare-next-lead-no = The trick winner differs from the exact result stated.
godot-compare-null-yes = A defender took the trick.
godot-compare-null-no = No defender took the trick.
godot-null-stay-start = Consider whether the declarer can still stay under
godot-null-stay-title = Live question: can the declarer still stay under
godot-live-response-null-stay-other = Differs from what the analysis shows for the declarer
godot-learning-null-stay = Live question whether the Null declarer can still stay under ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-learning-null-stay-observations = Observation responses (live question whether the Null declarer can still stay under): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-trumpf-standing-observations = Observation responses (live higher-Trumpf question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-trumpf-observations = Observation responses (live question on opposing Trumpf after the own Trumpf lead): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-trumpf-range-observations = Observation responses (live Trumpf-range question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-public-reading-observations = Observation responses (live public-reading question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-follow-suit-observations = Observation responses (live follow-suit question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-trick-news-observations = Observation responses (live last-trick question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-augen-balance-observations = Observation responses (live Augen balance question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-learning-augen-target-observations = Observation responses (live Augen target question): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-live-null-exposure-start = Consider whether a low lead can be undercut
godot-live-null-exposure-title = Live question: can a low lead be undercut
godot-live-null-exposure-select = Pick a suit you hold. This does not play a card.
godot-live-null-exposure-question = You are the Null declarer and about to lead. Look at your { $suit } cards, the lowest of which is { $card }: can a defender hold an unseen { $suit } card lower than every { $suit } card you hold – possible, certain or absent?
godot-live-null-exposure-possible = Possible: in some distributions a defender holds a lower card
godot-live-null-exposure-certain = Certain: in every distribution a defender holds a lower card
godot-live-null-exposure-absent = Absent: in no distribution does a defender hold a lower card
godot-live-response-null-exposure-other = Differs from what the analysis shows for the defenders
godot-learning-null-exposure = Live question whether a low lead can be undercut ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-learning-null-exposure-observations = Observation responses (live question whether a low lead can be undercut): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-compare-exposure-yes = A defender played a lower card of the suit in this trick.
godot-compare-exposure-no = No defender played a lower card of the suit in this trick. That does not refute that one could hold it.
godot-compare-stay-yes = The declarer stayed under: { $seat } did not take the trick.
godot-compare-stay-no = The declarer took the trick.
godot-live-reading-start = Consider what the public cards prove about a side suit
godot-live-reading-title = Live question: what do the public cards prove
godot-live-reading-select = Choose a side suit and a seat below (your seat: { $seat }). Nothing is played.
godot-live-response-reading-other = Differs from what the public cards alone prove
godot-learning-public-reading = Live question what the public cards prove about a seat following a side suit ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-live-follow-start = Consider who can still follow a side suit
godot-live-follow-title = Live question: who can still follow
godot-live-follow-select = Choose a side suit you can lead and another seat below. Nothing is played.
godot-live-response-follow-other = Differs from what every distribution fitting your view shows
godot-live-follow-question = Before you lead, using everything your view shows (your hand, a discard you made, the earlier tricks and the voids shown): can { $seat } still follow { $suit }? Possible, certain or absent?
godot-live-follow-skat = A Skat you have not seen counts as a place for the cards; a discard you made yourself is known to you.
godot-learning-follow-suit = Live question who can still follow a side suit ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-live-news-start = Consider what the last trick newly proved
godot-live-news-title = Live question: what the last trick newly proved
godot-live-news-answer-0 = Neither (0)
godot-live-news-answer-1 = One of them (1)
godot-live-news-answer-2 = Both (2)
godot-live-news-none = The trick proved nothing new about the other two players: no new void, and no Trumpf range moved beyond the Trumpf played in it.
godot-live-response-news-other = Differs from the number of seats the trick proved something new about
godot-learning-trick-news = Live question what the last trick newly proved ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-trick-safety-start = Consider whether a later defender can still beat my card
godot-trick-safety-title = Live question: can a later defender still beat the card
godot-live-safety-possible = Possible: in some distributions a later defender can beat the card
godot-live-safety-certain = Certain: in every distribution a later defender can beat the card
godot-live-safety-absent = Absent: in no distribution can a later defender beat the card
godot-live-safety-facets = By a higher card of the led class: { $higher }. By Stechen: { $trumping }.
godot-live-safety-facet-possible = possible
godot-live-safety-facet-certain = certain
godot-live-safety-facet-absent = absent
godot-live-response-safety-other = Differs from what the analysis shows for the later defenders
godot-learning-trick-safety = Live question whether a later defender can still beat the declarer's card ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-learning-trick-safety-observations = Observation responses (live question whether a later defender can still beat the declarer's card): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-compare-safety-yes = A defender took the trick.
godot-compare-safety-no = The declarer kept the trick.
godot-live-target-start = Consider whether an Augen target is reached
godot-live-target-title = Live question: Augen target reached, open or out of reach
godot-live-target-select = Choose a side and a threshold yourself:
godot-live-target-choice-declarer = Declarer: { $threshold } Augen
godot-live-target-choice-defenders = Defenders: { $threshold } Augen
godot-live-response-target-other = Differs from what the counting bound shows
godot-learning-augen-target = Live question about an Augen target before a lead ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the counting bound, { $other } differing, { $skipped } skipped. Counts only.
godot-live-range-start = Consider the others' Trumpf range
godot-live-range-title = Live question: Trumpf range of declarer or partner
godot-live-range-select = Choose whose Trumpf and which end of the range yourself:
godot-live-range-choice-declarer-smallest = Declarer: at least
godot-live-range-choice-declarer-largest = Declarer: at most
godot-live-range-choice-partner-smallest = Partner: at least
godot-live-range-choice-partner-largest = Partner: at most
godot-live-range-amount = Number of Trumpf
godot-live-response-range-other = Differs from the exact count over every fitting distribution
godot-learning-trumpf-range = Live question about a Trumpf range before a lead ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
coach-questions = Coach questions
godot-live-hand-value-start = Work out Spitzen and game value
godot-live-hand-value-title = Live question at Reizen: Spitzen and game value
godot-live-hand-value-intro = A deliberately chosen practice question about your own ten cards: you count the Spitzen and the game value yourself. For a bid limit, game and Hand, use “Bidding advice for my hand”.
godot-live-hand-value-select = Choose a Farbspiel or Grand.
godot-live-hand-value-question = { $game }: do you play with or without how many Spitzen, and what is the lowest game value?
godot-live-hand-value-note = Only your own cards count. The unbroken run from the highest Trumpf counts; after a gap no later Bube counts. The game value is base value × (Spitzen + 1), without Hand, Schneider, Schwarz or Ouvert.
godot-live-hand-value-held = With or without
godot-live-hand-value-mit = with
godot-live-hand-value-ohne = without
godot-live-hand-value-spitzen = Spitzen
godot-live-hand-value-value = Game value
godot-live-hand-value-submit = Answer this
godot-live-hand-value-answer = { $game }: { $held } { $spitzen }, lowest game value { $value }.
godot-live-hand-value-skat = The Skat is unknown and not counted. It can change the Spitzen and therefore the game value.
godot-live-hand-value-correct = Spitzen and game value match the rule
godot-live-hand-value-other = Spitzen or game value differ
godot-learning-hand-value = Live question on Spitzen and game value at Reizen ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-live-discard-start = Work through a discard
godot-live-discard-title = Live question at Drücken: what goes into the Skat?
godot-live-discard-intro = A deliberately chosen question about your twelve cards. It discards nothing, chooses no game and recommends neither a discard nor a game.
godot-live-discard-select = Mark two cards, then choose a Farbspiel or Grand.
godot-live-discard-question = { $game }: suppose you discard { $first } and { $second }. How many Augen are they, and how many side suits are left without a card other than a Bube?
godot-live-discard-note = The Augen of the discarded cards count for you as declarer (ISkO 5.7). Buben and the Trumpf suit are not a side suit; Grand has four side suits.
godot-live-discard-augen-amount = Augen
godot-live-discard-open-amount = Side suits without a card
godot-live-discard-submit = Answer this
godot-live-discard-augen = { $game }: the two cards are { $augen } Augen for you.
godot-live-discard-open = Side suits without a card other than a Bube among the other ten: { $count } ({ $suits }).
godot-live-discard-open-none = Every side suit keeps a card other than a Bube among the other ten.
godot-live-discard-yours = The real discard and the announcement remain your decision.
godot-live-discard-correct = Augen and side suits match the analysis
godot-live-discard-other = Augen or side suits differ
godot-learning-discard = Live question at Drücken ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-live-standing-start = Count higher Trumpf before a Trumpf lead
godot-live-standing-title = Live question: how many higher Trumpf can still be out?
godot-live-standing-select = Name one of your own Trumpf. This does not play a card.
godot-live-standing-question = You are the declarer and lead. Suppose you play { $card }: what are the fewest and the most higher Trumpf that can be in the hands of the other two players? Counted are the Trumpf above { $card } that are neither in your hand nor were seen in earlier tricks or your discarded Skat.
godot-live-standing-min = At least
godot-live-standing-max = At most
godot-live-standing-submit = Answer with these two numbers
godot-live-standing-answer = At least { $min }, at most { $max } higher Trumpf.
godot-live-standing-correct = Both numbers match the analysis
godot-live-standing-other = The numbers differ from the analysis
godot-learning-trumpf-standing = Live question on higher Trumpf before the declarer’s lead ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-partner-lead-start = Consider whether my partner can take the trick
godot-partner-lead-title = Live question: can my partner take my lead
godot-live-response-partner-lead-other = Differs from what the analysis shows for your partner
godot-learning-partner-lead = Live question whether the partner can take the lead ({ $kind }): { $presented } presented, { $answered } answered, { $correct } matching the analysis, { $other } differing, { $skipped } skipped. Counts only.
godot-learning-partner-lead-observations = Observation responses (live question whether the partner can take the lead): { $responses } recorded, { $chosen } named ({ $matching } named by the analysis), { $unaided } named without help ({ $unaided_matching } named by the analysis), { $skipped } skipped. Counts only; the answers above are unaffected.
godot-compare-partner-lead-yes = Your partner took the trick.
godot-compare-partner-lead-no = Your partner did not take the trick.

godot-focus-fresh-family-offer = Fresh position in the same theme
godot-focus-fresh-family-note = Optional: a fresh position in the same theme. Answer unaided or with help; the feedback is the same exact feedback as in the catalogue.

# Requested recommendation at the declarer's Farbspiel opening lead (#720)
button-coach-plan = Game plan
coach-plan-title = Game plan
coach-plan-computing = The coach is working out the plan …
coach-plan-first = Play the { $card } first
coach-plan-now = Play the { $card } now
coach-plan-out = { $count ->
    [one] { $skat ->
        [yes] still out or in the Skat is
       *[no] still out is
    }
   *[other] { $skat ->
        [yes] still out or in the Skat are
       *[no] still out are
    }
} { $cards }
coach-plan-out-many = { $skat ->
    [yes] still out or in the Skat
   *[no] still out
} are { $count } trumps, the highest is the { $top }
coach-plan-draw-now = that draws trumps ({ $out })
coach-plan-draw = then draw trumps ({ $out })
coach-plan-none-out = you need not draw trumps, none are left out
coach-plan-ruff = do not draw trumps yet, you need yours to trump { $suit } ({ $out })
coach-plan-few = do not draw trumps, you have too few for that ({ $out })
coach-plan-sure = Sure tricks: { $cards }.
coach-plan-sure-standing = Sure tricks: { $cards }; high, but can still be trumped: { $standing }.
coach-plan-standing = No trick is sure yet; high, but can still be trumped: { $standing }.
coach-plan-no-sure = No trick is sure for you yet.
coach-plan-losers = Losers: { $cards } – { $how }.
coach-plan-losers-cheap = give them away cheaply
coach-plan-losers-ruff = after that you trump { $suit }
coach-plan-losers-throw = or throw them when { $suit } is played and you do not want to trump
coach-plan-tens = hold back the { $cards } until the Ace has gone
coach-plan-no-losers = You have no losers.
coach-plan-need-declarer = You need { $need } more card points for 61 (you have { $own }); your high cards count { $high }.
coach-plan-through = { $suit } runs through the declarer, who has to play before your partner
coach-plan-to-partner = in { $suit } your partner plays next and the declarer last
coach-plan-cash = no higher card in { $suit } is left in play
coach-plan-trumpf = the declarer has to follow with a trump if they have one
coach-plan-next-through = when you lead again, play { $suit } through the declarer
coach-plan-next-to-partner = when you lead again, play { $suit } to your partner
coach-plan-short-void = The declarer is certainly void in { $suit }.
coach-plan-short-certain = The declarer is certainly short in { $suit } (at most one card).
coach-plan-short-very-likely = The declarer is very probably short in { $suit } (at most one card).
coach-plan-short-rather = The declarer is rather likely short in { $suit } (at most one card).
coach-plan-short-open = Where the declarer is short is still open.
coach-plan-need-defender = You two need 60 card points, { $need } to go; your high cards: { $cards }.
coach-plan-need-defender-none = You two need 60 card points, { $need } to go; you hold no high card.
coach-plan-null-danger = Your weak suit is { $suit }: { $cards }.
coach-plan-null-safe = No suit is openly dangerous.
coach-plan-broken = The plan from the start no longer holds:
coach-plan-split = { $player } holds all { $count } trumps still out.
coach-plan-trumped = The { $card } was trumped.
coach-plan-reached-declarer = You already have { $own } card points: you have won.
coach-plan-reached-defender = You two already have { $own } card points: you have won.
coach-plan-lost-declarer = The defenders have { $theirs } card points: you can no longer reach 61.
coach-plan-lost-defender = The declarer has { $theirs } card points and has won.
coach-plan-not-short = The declarer is not short in { $suit } after all: they have already played the { $cards }.
coach-plan-danger-gone = { $suit } is no longer dangerous.
button-coach-lead = Recommend a card
coach-lead-title = Recommendation: lead { $card }.
coach-play-title = Recommendation: play { $card }.
coach-lead-plan-draw = Plan: lead Trumpf first. Trumpf in your hand: { $own }. Not in your hand: { $missing }.
coach-lead-draw-defenders = These Trumpf are not in your Skat, so the defenders hold them. The cards do not show who holds which.
coach-lead-draw-skat = They are with the defenders or in the Skat; the cards do not show where.
coach-lead-discarded = Discarded Trumpf: { $cards }.
coach-lead-plan-cash = Plan: cash { $card }. No { $suit } card outside your hand beats it.
coach-lead-cash-outside = Still out in { $suit }: { $cards }.
coach-lead-cash-trump = A player without { $suit } can still trump it.
coach-lead-no-reason = The analysis rates { $card } best. From the visible cards I cannot give a reliable reason for it and do not invent one.
coach-play-keep-card = Playing { $card } keeps { $kept } for later.
coach-play-unranked = Uncertain: the analysis could not rank the cards. This suggestion rests on the visible cards.
coach-lead-clear = This is an estimate over possible deals of the hidden cards, not a proof: { $card } scored better than every other card.
coach-lead-estimate = This is an estimate, not a proof.
coach-lead-close = Just as good: { $cards }. This is an estimate, not a proof.
coach-lead-finer = Among the best cards it hardly matters for winning or losing; by Augen { $card } is the best of them. This is an estimate, not a proof.
coach-lead-unseparated = The estimate cannot safely separate the best cards for winning or losing; by Augen { $card } is the best of them. This is an estimate, not a proof.
coach-lead-provisional = Provisional: the work budget did not cover every distribution. Take the card as a pointer, not a result.
coach-lead-known = God Mode: the analysis knew every card. The reason cites only your own cards.
coach-lead-undecided = The analysis cannot rank these cards reliably, so the coach names none.
coach-lead-through = Plan: lead { $suit } through. The declarer sits directly behind you and must follow before your partner.
coach-lead-to-partner = Plan: lead { $suit } toward your partner. Your partner plays directly after you, the declarer last.
coach-lead-partner-sure = Your partner takes the trick in every possible distribution of the hidden cards.
coach-lead-top-unseen = Your partner can take over behind the declarer with the { $top } if they hold it; it has not been played yet.
coach-lead-top-unseen-short = Your partner can take over right after you with the { $top } if they hold it; it has not been played yet.
coach-lead-fork = Do not lead into the fork: the { $ass } and the { $ten } have not been played yet, and the declarer plays directly behind you.
coach-play-feed = Plan: feed the trick. Your partner leads with { $table }; { $card } adds the most Augen without overtaking them.
coach-play-feed-sure = You play last: the trick is your partner's.
coach-play-feed-certain = The trick is certain to be your partner's.
coach-play-feed-open = Someone still plays after you; { $table } can still be overtaken.
coach-play-take = Plan: take the trick with { $card }. It is the cheapest card that beats { $table }.
coach-play-take-sure = You play last: the trick is yours.
coach-play-take-certain = The trick is certain to be yours.
coach-play-take-open = Someone still plays after you; { $card } can still be overtaken.
coach-play-guard = Plan: keep { $ten } at home. The { $suit } Ass is still out (still out: { $cards }); { $card } does not risk the Zehn.
coach-play-give-low = Plan: { $table } wins the trick. { $card } gives away the fewest Augen.
coach-play-give-low-held = Plan: { $table } is ahead. { $card } adds the fewest Augen.
coach-play-keep-augen = Plan: your partner leads with { $table }. { $card } gives no unnecessary Augen.
coach-play-partner-only = With { $card } only your partner can still win the trick.
coach-play-indifferent = It does not matter here; by habit, the smallest.
coach-play-trump-over-side = Trumpf, although a defender usually leads a side suit: { $card } brings your side more Augen than any equally good side card.
coach-principle-fewest-into-lost-trick = Principle: a lost trick gets as few Augen as possible.
coach-principle-keep-ace = Principle: keep the Ass when the Zehn does the job as well.
coach-principle-most-into-partner-trick = Principle: the most Augen go into your partner's certain trick.
coach-principle-no-trump-lead = Principle: as a defender, do not lead Trumpf while a side card is as good.
coach-principle-short-through-declarer = Principle: lead a short suit through the declarer.
coach-principle-long-to-partner = Principle: lead a long suit to your partner.
coach-principle-low-from-equals = Principle: from equal cards, the lowest.
button-coach-kontra = Recommend Kontra
button-coach-re = Recommend Re
coach-kontra-title-say = Recommendation: say Kontra.
coach-kontra-title-no = Recommendation: no Kontra.
coach-re-title-say = Recommendation: say Re.
coach-re-title-no = Recommendation: no Re.
coach-kontra-cards-trumpf = Your Trumpf: { $cards }.
coach-kontra-cards-heavy = Your Aces and Tens outside Trumpf: { $cards }.
coach-kontra-cards-null-risk = Cards that might be forced to take a trick: { $cards }.
coach-kontra-cards-null-low = Your lowest cards, which the declarer cannot get under: { $cards }.
coach-kontra-cards-strongest = No Trumpf, Ace or Ten in your hand; your strongest cards: { $cards }.
coach-kontra-cards-null-safe = None of your cards can be forced to take a trick; your highest: { $cards }.
coach-kontra-reading-loses = The declarer wins in only { $percent } % of the distributions played out.
coach-kontra-reading-even = The declarer wins in { $percent } % of the distributions played out, about even.
coach-kontra-reading-wins = The declarer wins in { $percent } % of the distributions played out.
coach-kontra-reading-own-loses = You win in only { $percent } % of the distributions played out.
coach-kontra-reading-own-even = You win in { $percent } % of the distributions played out, about even.
coach-kontra-reading-own-wins = You win in { $percent } % of the distributions played out.
coach-kontra-figures = Expected game points of the declarer: { $with } with { $call }, { $without } without.
coach-kontra-clear = This is an estimate over possible distributions of the hidden cards, not a proof.
coach-kontra-uncertain = Uncertain: with or without { $call } is within the margin of the estimate. Neither would be a mistake.
coach-kontra-provisional = Provisional: the work budget did not cover all distributions. Take it as a hint, not a result.
coach-kontra-favourite = The declarer has the better of it. The estimate is too uncertain to double against that.
coach-kontra-undecided = The analysis cannot rate Kontra and Re reliably here, so the coach gives no recommendation.
coach-kontra-review-say = Saying { $call } would clearly have been better here. { $reading }
coach-kontra-review-no = Not saying { $call } would clearly have been better here. { $reading }

godot-bidding-advice-start = Bidding advice for my hand
godot-bidding-advice-computing = Working out the bidding advice …
godot-bidding-advice-unavailable = The bidding advice could not be worked out. Ask again.
godot-bidding-advice-headline = { $hand ->
    [yes] Bid up to { $limit }, then { $game } Hand.
   *[no] Bid up to { $limit }, then { $game }.
  }
godot-bidding-advice-pass = Pass – { $reason }
godot-bidding-pass-reason = { $kind ->
    [aceless] { $trumps } Trumpf in { $game } without an Ace
    [jackless] { $trumps } Trumpf in { $game } without a Jack
    [few] only { $trumps } Trumpf in { $game }
   *[losers] { $losers ->
      [one] 1 loser
     *[other] { $losers } losers
    } in { $game }
  }: not enough to play.
godot-bidding-pass-series = your standing in the series speaks against playing.
godot-bidding-advice-cards = You have { $trumps } Trumpf, { $jacks ->
    [0] no Jack
    [one] 1 Jack
   *[other] { $jacks } Jacks
  } and { $aces ->
    [0] no Ace
    [one] 1 Ace
   *[other] { $aces } Aces
  }{ $leads ->
    [yes] , and you lead
   *[no] {""}
  }.
godot-bidding-advice-cards-grand = You have { $jacks ->
    [0] no Jack
    [one] 1 Jack
   *[other] { $jacks } Jacks
  } and { $aces ->
    [0] no Ace
    [one] 1 Ace
   *[other] { $aces } Aces
  }{ $leads ->
    [yes] , and you lead
   *[no] {""}
  }.
godot-bidding-advice-cards-null = In Null neither Spitzen nor Trumpf count; what matters is whether you can play every suit low enough.
godot-bidding-advice-losers = Losers: { $cards }.
godot-bidding-advice-no-losers = You have no loser in the side suits.
godot-bidding-advice-losers-null = { $count ->
    [one] Dangerous for you: { $cards }. That card can force you to take a trick.
   *[other] Dangerous for you: { $cards }. They can force you to take a trick.
  }
godot-bidding-advice-no-losers-null = None of your cards forces you to take a trick in any suit.
godot-bidding-advice-reason-hand-enough = Hand, because the Skat adds little here.
godot-bidding-advice-reason-hand-better = Hand, because you bring it home more often than with the Skat.
godot-bidding-advice-reason-pickup-gap = Pick up the Skat: it can fill the gap in { $suit }.
godot-bidding-advice-reason-pickup-helps = Pick up the Skat: it helps this hand.
godot-bidding-advice-close = Close: { $other } is nearly as good.
godot-bidding-advice-above = That holds up to { $from }; above it only { $game } works.
godot-bidding-advice-partial = The estimate did not quite finish, so it is less certain.
godot-bidding-advice-mode-hand = Hand
godot-bidding-advice-mode-pickup = with the Skat

coach-post-game-title = Looking back: what a strong player would have done differently, the costliest first.
coach-post-game-item = { $rank }. Trick { $trick }: you played { $chosen }; better was { $best }. { $reason } { $weight }
coach-post-game-none = No clear mistake in the decisions I checked. Where it was close, more than one way works.
coach-post-game-unavailable = I cannot judge any decision of this game reliably.
coach-post-game-discard-item = { $rank }. Your choice: { $chosen }. Better: { $best } and declare { $game }. { $reason } { $weight }
coach-post-game-discard-link = { $rank }. Show discard in the recording
coach-post-game-bid-item = { $rank }. Your choice: { $chosen }. Better: { $best }. { $reason } { $weight }
coach-post-game-bid-link = { $rank }. Show bidding in the recording
coach-post-game-dismiss = Close review
coach-post-game-link = { $rank }. Show in the recording (trick { $trick })
coach-post-game-pre-bid-over-limit = { $rank }. You bid { $chosen }, but this hand carries { $game } only up to { $limit }. Better: stop at { $limit }. { $weight }
coach-post-game-pre-bid-over-limit-none = { $rank }. You bid { $chosen }, but with this hand you pass. Better: pass. { $weight }
coach-post-game-pre-bid-passed-playable = { $rank }. You passed, but this hand carries { $game } up to { $limit }. Better: keep bidding up to { $limit }. { $weight }
coach-post-game-pre-hand-missed = { $rank }. You picked up the Skat. Better: play { $game } as Hand. { $weight }
coach-post-game-pre-hand-unneeded = { $rank }. You played Hand. Better: pick up the Skat first, then play { $game }. { $weight }
coach-post-game-pre-declaration-game = { $rank }. You declared { $chosen }. With your cards, { $best } would have been better. { $weight }
coach-post-game-pre-declaration-announcement = { $rank }. You declared { $chosen }. Better: { $best }, because Schneider, Schwarz and Ouvert change the stake. { $weight }
coach-post-game-pre-hand-link = { $rank }. Show Hand decision in the recording
coach-post-game-pre-declaration-link = { $rank }. Show declaration in the recording
godot-declaration-advice-start = Declaration advice for my game
godot-declaration-advice-computing = Working out the declaration from trial deals with random opposing cards …
godot-declaration-advice-unavailable = The declaration advice could not be worked out. Ask again.
godot-declaration-advice-headline = Declare { $game }.
godot-declaration-advice-reason-grand = Grand: { $jacks } { $jacks ->
    [one] Bube
   *[other] Buben
  } and { $aces ->
    [one] one standing Ace
   *[other] { $aces } standing Aces
  }.
godot-declaration-advice-reason-trumps = { $game } as Trumpf: you hold { $trumps } Trumpf, { $jacks ->
    [0] no Bube
    [one] one Bube
   *[other] { $jacks } Buben
  } among them.
godot-declaration-advice-reason-null-safe = Null: none of your cards forces you to take a trick.
godot-declaration-advice-reason-null-risk = Null: { $losers } of your cards could force you to take a trick.
godot-declaration-advice-value = The game is worth { $low } to { $high } in the trial deals, your bid is { $bid }.
godot-declaration-advice-value-fixed = The game is worth { $value }, your bid is { $bid }.
godot-declaration-advice-overbid = Overbid risk: in { $percent } % of the trial deals the game value stays below your bid { $bid }, and the game is lost.
godot-declaration-advice-no-overbid = The game value reaches your bid in every trial deal.
godot-declaration-advice-win = You win { $win } % of the trial deals.
godot-declaration-advice-announce = With { $level } you win { $win } % of the trial deals, without { $plain } %.
godot-declaration-advice-plain = No Schneider, Schwarz or Ouvert: announcing more does not pay in the trial deals.
godot-declaration-advice-weak = The game is weak: even this choice wins only { $win } % of the trial deals.
godot-declaration-advice-other = Instead { $game }: worth { $low } to { $high }, wins { $win } % of the trial deals.
godot-declaration-advice-other-close = This is close: { $game } is worth { $low } to { $high } and wins { $win } %. The estimate does not separate them reliably.
godot-declaration-advice-partial = Not every planned trial distribution finished; the figures are less certain.
godot-series-advice-behind = Series: You trail by { $gap } points, { $games } { $games ->
    [one] game
   *[other] games
  } left.
godot-series-advice-ahead = Series: You lead by { $gap } points, { $games } { $games ->
    [one] game
   *[other] games
  } left.
godot-series-advice-level = Series: You are level, { $games } { $games ->
    [one] game
   *[other] games
  } left.
godot-series-advice-risk = Go for { $game }: It wins less often ({ $win }% instead of { $single }%) but is your best chance of finishing first. The safe game is not enough.
godot-series-advice-safety = { $game } is enough: It wins more often ({ $win }% instead of { $single }%), and with your standing that is the surest way to stay first.
godot-series-advice-even = { $game }: It wins about as often as the choice that ignores the series (both { $win }%). The points for winning and losing still make it your best chance of finishing first.
godot-series-advice-pass = In a single game you would bid; with your standing, passing is the surest way to finish first.
godot-series-advice-bid = In a single game passing would be better, but your standing calls for the risk.
godot-series-advice-chance = Your chance of finishing first: { $chance ->
    [good] good
    [open] open
   *[low] low
  }.

coach-card-unclear = Trick { $trick }: It is unclear whether another card was better than { $chosen }.
coach-card-better = Trick { $trick }: { $best } would have been better than { $chosen }. { $reason }
coach-card-reason-unknown = The reason is not clear.
coach-card-draw = This usually draws trump and wins the trick.
coach-card-save-trump = This usually saves you a trump for a later trick.
coach-card-feed = This usually gives your partner more card points.
coach-card-cut = This usually trumps the side suit.
coach-card-guard = This usually keeps the guard for your { $card }.
coach-card-save-ace = The { $card } you hold back then usually wins a later trick.
coach-card-count = This usually gets you to { $target } card points; { $needed } were needed before the trick.
coach-card-lead-through = Lead { $card } through the declarer (long way): he plays in the middle, your partner behind him can take over with the { $top } if they hold it. Your partner then usually takes the trick.
coach-card-short-way = Lead { $card } the short way to your partner: they play right after you and can take over with the { $top } if they hold it, the declarer plays last. Your partner then usually takes the trick.
coach-card-lead-into = Do not lead into the fork: the { $ass } and the { $ten } have not been played yet and the declarer plays directly behind your { $card }. He then usually takes the trick.
coach-card-take-trick = With { $card } you usually win this trick instead of leaving it to the opponents.
coach-card-partner-trick = With { $card } your partner usually takes the trick instead of the declarer.
coach-card-spare-augen = The opponents take the trick either way; with { $card } you usually give them fewer points.
coach-card-keep-card = If you keep { $card }, it usually wins a later trick for you.
coach-card-better-trick = With { $card } this trick usually turns out better for you.
coach-card-later-trick = With { $card } the difference usually pays off in a later trick.
coach-card-null-avoid-trick = With { $card } you usually do not have to take a later trick.
coach-card-null-force-trick = With { $card } the declarer usually has to take a trick.
coach-card-kept-win = Play { $card } and { $own } usually wins another trick later; otherwise { $taker ->
    [Trumpf] the other side ruffs { $own }.
    [Higher] { $own } is lost to a higher card.
   *[Discarded] you have to throw { $own } into a trick of the other side.
  }
coach-card-kept-partner = Play { $card } and { $own } usually goes into one of your partner's tricks later; otherwise { $taker ->
    [Trumpf] the other side ruffs it.
    [Higher] it is lost to a higher card.
   *[Discarded] you have to throw it into a trick of the other side.
  }
coach-card-now-win = Played now, { $card } usually takes the trick; later { $taker ->
    [Trumpf] the other side would ruff it.
    [Higher] it would be lost to a higher card.
   *[Discarded] you would have to throw it into a trick of the other side.
  }
coach-card-now-partner = Played now, { $card } usually lands in your partner's trick; later { $taker ->
    [Trumpf] the other side would ruff it.
    [Higher] it would be lost to a higher card.
   *[Discarded] you would have to throw it into a trick of the other side.
  }
coach-card-later-ruff = With { $card } you usually keep { $trumpf } and ruff with it when { $suit } is led later.
coach-card-this-turn = With { $card } this trick usually goes to your side.
coach-card-this-augen = With { $card } your side usually takes more Augen in this trick.
coach-card-this-give = With { $card } you usually give away fewer Augen in this trick.
coach-card-null-caught = With { $card } you usually take no trick; otherwise you have to take one with { $own }.
coach-card-null-catches = With { $card } the declarer usually has to take the trick you play { $own } into.
coach-contrast-trumps = With { $best } as Trumpf you hold { $better } Trumpf, with { $chosen } { $own ->
    [0] none
    [one] only one
   *[other] only { $own }
  }.
coach-contrast-losers = In { $best } you have { $better ->
    [0] no losers
    [one] one loser
   *[other] { $better } losers
  }, in { $chosen } { $own ->
    [one] one
   *[other] { $own }
  }.
coach-contrast-suit-over-grand = In Grand you have { $jacks ->
    [0] no Bube
    [one] only one Bube
   *[other] only { $jacks } Buben
  } and { $tops ->
    [0] no standing Ass
    [one] one standing Ass
   *[other] { $tops } standing Asse and Zehnen
  }; with { $best } as Trumpf { $better } cards can ruff.
coach-contrast-grand-cards = In Grand you have { $jacks ->
    [0] no Bube
    [one] one Bube
   *[other] { $jacks } Buben
  } and { $tops ->
    [0] no standing Ass
    [one] one standing Ass
   *[other] { $tops } standing Asse and Zehnen
  }; with { $chosen } as Trumpf { $own ->
    [0] no card is
    [one] only one card is
   *[other] only { $own } cards are
  } Trumpf.
coach-contrast-grand-as-safe = In Grand you have { $jacks } Buben and { $tops } standing Asse and Zehnen: with them it wins at least as often as { $chosen } and counts for more.
coach-contrast-null-safe = In { $chosen } you have { $own ->
    [0] no losers
    [one] one loser
   *[other] { $own } losers
  }, in Null { $risk ->
    [0] no card can force you to take a trick.
    [one] only { $cards } can force you to take a trick.
   *[other] only { $cards } can force you to take a trick.
  }
coach-contrast-null-risk = In Null { $card } can force you to take a trick; with { $best } as Trumpf { $trumps ->
    [one] one card can ruff.
   *[other] { $trumps } cards can ruff.
  }
coach-contrast-null-risk-grand = In Null { $card } can force you to take a trick; in Grand you have { $jacks ->
    [0] no Bube
    [one] one Bube
   *[other] { $jacks } Buben
  } and { $tops ->
    [0] no standing Ass.
    [one] one standing Ass.
   *[other] { $tops } standing Asse and Zehnen.
  }
coach-contrast-loses-less = { $best } is cheaper to lose: a lost game costs { $better } points, with { $chosen } { $own }.
coach-contrast-wins-more = { $best } wins more often with these cards than { $chosen }.
coach-contrast-points-more = { $best } brings more points on average with these cards than { $chosen }.

## Table header, seat roles and card state (#726)

header-no-bid = No bid yet
header-trick = Trick { $number }/10
role-declarer = Declarer
role-defender = Defender
card-recommended = recommended by the coach
card-legal = playable
card-illegal = not playable


mistakes-entry = My mistakes ({ $count })
mistakes-none = No own positions yet. After a game with the coach on and a finished debriefing, cards for which a better card was found appear here.
mistakes-intro = My mistakes: replay positions from your own games where the debriefing found a better card than the one you played. You are asked for a card first; the better card and the reason follow.
mistakes-banner = My mistakes, { $number } of { $count }
mistakes-skipped = You asked for the answer without choosing a card.
mistakes-correct = You chose { $given }, the card the debriefing preferred.
mistakes-other = You chose { $given }; the debriefing preferred { $better }.
mistakes-limits = This counts what you answered here. It is a model comparison with the card you played then, not proof that no other card is as good.
series-standing-gaps = Gap to first place: { $gaps }
series-standing-games = { $games } { $games ->
    [one] game
   *[other] games
  } left.
series-decision-title = Series decisions
series-decision-note = For the standings of the series there was a clearly better choice here.
series-decision-kind-bid = Your bidding
series-decision-kind-hand = Hand or picking up the Skat
series-decision-kind-declaration = Your announcement
series-decision-risk = Game { $game }: { $kind } was too safe for your standing.
series-decision-safety = Game { $game }: { $kind } was too risky for your standing.
series-decision-overbid = Game { $game }: You bid higher than your standing allows.
series-decision-chance = Chance of finishing first: { $own ->
    [good] good
    [open] open
   *[low] low
  } as played, { $better ->
    [good] good
    [open] open
   *[low] low
  } with the other choice.
series-decision-chance-pass = Chance of finishing first with the other choice: { $better ->
    [good] good
    [open] open
   *[low] low
  }.
series-mistakes-title = Recurring mistakes in this series
series-mistakes-note = This is how often the review named a decision of this pattern.
series-mistake-line = { $pattern } ({ $role }): { $count }× in { $games } games
series-mistake-line-open = { $pattern }: { $count }× in { $games } games
series-role-declarer = as declarer
series-role-defender = as defender
series-mistake-link = Show game { $game } in the recording
series-mistake-drill = Practise these mistakes ({ $count })
series-mistake-drill-all = Practise my mistakes (all { $count })
series-pattern-card-gap = A better card existed, without a recognisable pattern
series-pattern-null-stay-under = Null: did not stay under the card played
series-pattern-null-keep-guard = Null: guard card not kept
series-pattern-null-shed-high = Null: higher card not shed
series-pattern-null-partner = Null: partner's trick not considered
series-pattern-null-lead-short = Null: short suit not led
series-pattern-draw-trump = Trump drawn too late
series-pattern-save-trump = Trump spent too early
series-pattern-feed-partner = Partner given too few card points
series-pattern-guard-ten = Ten left unguarded
series-pattern-cut = Did not trump
series-pattern-save-ace = Ace not saved
series-pattern-count-points = Card-point target missed
series-pattern-lead-through = Not led through the declarer
series-pattern-short-way = Not led the short way to the partner
series-pattern-lead-into = Led into the fork
series-pattern-take-trick = Trick not taken
series-pattern-partner-trick = Trick not left to the partner
series-pattern-spare-augen = Points given to the opponents
series-pattern-keep-card = Card played too early
series-pattern-better-trick = Trick played worse
series-pattern-later-trick = Card with later benefit missed
series-pattern-null-avoid-trick = Null: later trick not avoided
series-pattern-null-force-trick = Null: declarer not forced to take a trick
series-pattern-bidding-gap = Bidding: clearly weaker decision
series-pattern-bid-over-limit = Bid above the limit of the hand
series-pattern-bid-passed-playable = Passed a playable hand
series-pattern-hand-missed = Hand not played although better
series-pattern-hand-unneeded = Hand played although picking up the Skat was better
series-pattern-declaration-game = Less suitable game declared
series-pattern-declaration-announcement = Announcement with an unfavourable stake
series-pattern-discard-gap = Discard: clearly weaker cards put in the Skat
series-pattern-discard-void = Discard: suit not cleared
series-pattern-discard-secured-points = Discard: too few card points put in the Skat
series-pattern-discard-guarded-ten = Discard: ten split from its ace
series-pattern-discard-loose-ten = Discard: ten without its ace kept
series-pattern-discard-kept-trumps = Discard: trumps not kept
series-pattern-discard-null-higher = Discard for Null: higher card kept
coach-card-null-guard = This usually keeps your { $guard } as a guard for your { $high }.
coach-card-null-shed = This usually sheds the higher card and keeps your { $low }.
coach-card-null-partner = Your partner then usually wins this trick and the declarer wins a later one.
coach-card-null-short = The declarer can have at most { $count } card(s) in this suit; they usually have to take a trick.
coach-card-null-under = This stays under the { $higher } already played and usually avoids taking this trick.
null-defence-play = Play { $card }.
null-defence-rank = { $rank ->
    [0] the seven
    [1] the eight
    [2] the nine
    [3] the ten
    [4] the jack
    [5] the queen
    [6] the king
   *[7] the ace
}
null-defence-and = { $first } and { $last }
null-defence-open = In { $suit } the declarer has only { $cards }.
null-defence-open-none = The declarer has no { $suit } left.
null-defence-word-certain = certainly
null-defence-word-verylikely = very likely
null-defence-word-rather = probably
null-defence-forced = This is your only card.
null-defence-equal = Any of them: { $cards } are direct neighbours.
null-defence-stay-under = { $other } is winning for the declarer: stay under it.
null-defence-go-over = The declarer cannot stay under this and has to go over.
null-defence-go-over-likely = The declarer { $word } has only higher { $suit } and has to go over.
null-defence-dont-overtake = Leave your partner's { $other } winning: it is harder to get under.
null-defence-continue = Your partner led { $suit }: carry on low.
null-defence-void = Your last in { $suit }: afterwards you can throw off there.
null-defence-clear-high = This gets rid of the higher card; you keep { $keep }.
null-defence-strip = The declarer has to give up a low one in { $suit }.
null-defence-strip-likely = The declarer { $word } gives up a low one in { $suit } for it.
null-defence-shed-high = The highest goes while it costs nothing.
null-defence-keep-low = This keeps { $keep } to stay under with.
null-defence-keep-high = This trick cannot go to the declarer: save { $keep }.
null-defence-keep-high-likely = This trick { $word } cannot go to the declarer: save { $keep }.
null-defence-low = Your lowest in { $suit }: hard to get under.
null-defence-declarer-void = The declarer has no { $suit } left: you get rid of the card.
null-defence-declarer-void-likely = The declarer { $word } has no { $suit } left: you get rid of the card.
null-defence-holds = Played correctly, it can no longer be beaten: your best try.
null-defence-holds-likely = Probably beyond beating: this is your best try.
null-defence-beating = If you both play it right, the declarer has to take a trick.
null-defence-beating-likely = If you both play it right, the declarer will likely take a trick.
null-declarer-danger = { $suit } is your weak suit.
null-declarer-takes-trick = It does not matter: every card takes this trick, the Null is lost.
null-declarer-highest-under = Your highest card that still stays under the { $other }.
null-declarer-under = This stays under the { $other }.
null-declarer-over = You cannot stay under: play the lowest, someone may still go over.
null-declarer-over-higher = You cannot stay under: someone may still go over.
null-declarer-throw-risk = Throw off the risky card: in { $suit } you lack low ones below it.
null-declarer-void = Your last in { $suit }: nobody can catch you there any more.
null-declarer-discard = You can safely throw this off now.
null-declarer-lead-safe = { $suit } first: you can always stay under there.
null-declarer-lead-safe-risky = { $suit } is safe: play it first and keep { $risky } back.
null-declarer-lead-under = { $count ->
        [0] Nothing lies below it: whoever has { $suit } must go over.
        [1] Only one { $suit } card below it is still out.
        [2] Only two { $suit } cards below it are still out.
       *[other] No lead is safe: { $count } { $suit } cards below it are still out.
    }
null-declarer-safe = You cannot lose this Null any more.
null-declarer-safe-likely = You will probably not lose this Null any more.
null-declarer-lost = Against correct play it is lost: your best try.
null-declarer-lost-likely = Probably lost: this is your best try.
coach-null-unclear = It is unclear which card is better here.
training-group-Hand = Hand and game value
training-group-Trumpf = Trumpf
training-group-Reading = Reading the opponents
training-group-Defence = Defence and leads
training-group-Null = Null
training-group-Augen = Augen
training-group-More = More

theme-group-cards = Card play
theme-draw-trumpf = Draw trumps or not
theme-schmieren = Schmieren
theme-play-through = Lead through the declarer
theme-guard-ten = Bare ten / hold the stopper
theme-count-points = Counting to 61 and 90
theme-null-play = Playing Null
theme-null-stay-under = Stay under with { $card }: { $higher } is higher.
theme-null-shed-high = Get rid of { $card } and keep { $low }: that lets you stay under later.
theme-null-keep-guard = Keep { $guard } as cover for { $high }.
theme-null-throw-off = You cannot follow suit: throw { $card } away, or it will catch you later.
theme-null-avoid = Play { $card }: that gives you the best chance of staying under in the later tricks too.
theme-null-leave-partner = Leave the trick to your partner: that gives you the better chance to make the declarer take one.
theme-null-leave-declarer = Stay under with { $card }: then the trick is the declarer's.
theme-null-lead = Play { $card }: in { $suit } only { $below } keeps the declarer under it. Holding none of those but a higher one, they have to go over.
theme-null-lead-only-higher = Play { $card }: the declarer can only have higher cards in { $suit }. If they follow suit, they have to go over.
theme-null-keep-low = Play { $card } and keep { $keep }: only { $below } keeps the declarer under it. Lead { $keep } later, and holding none of those but a higher one, they have to go over.
theme-null-keep-low-only-higher = Play { $card } and keep { $keep }: the declarer can only have higher cards in { $suit }. Lead { $keep } later, and if they follow suit, they have to go over.
theme-null-force = Play { $card }: that gives you the best chance that the declarer still has to take a trick.
theme-open-hand = The declarer's open cards: { $cards }
theme-banner = { $theme }, { $number } of { $count }
theme-own = This position comes from one of your games.
theme-question = Which card do you play? Click it in your hand.
theme-correct = Right: { $better }.
theme-close = { $given } is nearly as good; the coach plays { $better }.
theme-other = The coach plays { $better }, not { $given }.
theme-skipped = The coach plays { $better }.
theme-deciding = Deciding cards: { $cards }
theme-played = In your game you played { $card }.
theme-none = There is no position for this theme right now.
theme-reason-draw = Draw trumps: you fetch the missing trumps before they take tricks from you.
theme-reason-save-trump = Keep the trump: it wins you a trick later.
theme-reason-feed = Feed the trick: your partner wins it and the points stay with your side.
theme-reason-guard = Keep the cover for your { $card } until the ace of the suit has fallen.
theme-reason-through = Lead { $card } through the declarer: your partner behind him can take over with { $top } if he holds it.
theme-reason-count = You need { $target } points; before this trick you were still { $needed } short.
theme-reason-short-way = Lead { $card } the short way: your partner plays right after you and can take over with { $top }, and the declarer plays last.
theme-reason-save-ace = Keep your { $card } as a stopper: it wins you a trick later.
theme-recent = { $theme }: { $matched } of { $answered } recently right
theme-recent-none = { $theme }: no answer yet
theme-recent-latest = Latest first: { $marks }
drill-verdict-right = Right.
drill-verdict-close = Nearly level.
drill-verdict-other = Not quite: you chose { $given }.
drill-bid-up-to = Bid up to { $value }
drill-limit-picker = Highest bid
drill-end = End drill
drill-other = Show the other card
drill-older = Previous tricks
drill-older-winner = { $who ->
    [you] to you
   *[other] to { $player }
  }
drill-example = for example like this
drill-line-own = Your card: { $card }
drill-line-better = The better card: { $card }
drill-trick-to = { $who ->
    [you] The trick is yours, { $augen } card points
   *[other] The trick goes to { $player }, { $augen } card points
  }
drill-skat = Your Skat: { $card }
theme-again = practise again

# Pre-play theme drills (#797)
pre-group = Before play
pre-bid-limit = Bid by hand value
pre-hand-or-skat = Hand or pick up
pre-discard = Discarding
pre-null = Null: which game?
pre-kontra = Kontra
pre-own = This position comes from one of your games.
pre-question-bid-limit = How high do you bid with this hand? Choose your highest bid, or pass.
pre-question-hand = Do you play Hand or pick up the Skat?
pre-question-discard = Which two cards go into the Skat? Click them in your hand and confirm.
pre-question-null = Which game do you play with this hand?
pre-question-kontra = Do you say Kontra?
pre-question-re = Do you answer with Re?
pre-pass = Pass
pre-hand-yes = Hand
pre-hand-no = Pick up the Skat
pre-kontra-yes = Kontra
pre-kontra-no = No Kontra
pre-re-yes = Re
pre-re-no = No Re
pre-correct = Right: { $better }.
pre-other = The coach answers { $better }, not { $given }.
pre-skipped = The coach answers { $better }.
pre-played = In your game you chose { $answer }.
pre-recent = { $theme }: { $matched } of { $answered } recently right
pre-recent-none = { $theme }: no answer yet
pre-again = practise again
pre-mistakes-entry = My pre-play mistakes ({ $count })
pre-mistakes-intro = Replay clear bidding, Hand, discard, game and Kontra decisions from your own games. You answer first; the coach's answer and the reason follow.
pre-mistakes-none = No own pre-play positions yet. After a game with the coach on and a finished review, clear gaps in bidding, Hand, discarding, game choice or Kontra appear here.
pre-none = There is no position for this theme right now.


# Count line of a requested card recommendation (#769)
coach-count-win = { $who ->
    [declarer] You have
   *[defender] You and your partner have
} { $own } Augen. { $need } more are needed for { $target }.
coach-count-schneider = { $who ->
    [declarer] You have
   *[defender] You and your partner have
} { $own } Augen and have won. Schneider starts at { $target }: { $need } more are needed.
coach-count-save = { $who ->
    [declarer] You have
   *[defender] You and your partner have
} { $own } Augen; the game can no longer be won. { $target } Augen protect against Schneider: { $need } more are needed.
coach-count-free = { $who ->
    [declarer] You have
   *[defender] You and your partner have
} { $own } Augen: Schneider is avoided.
coach-count-done = { $who ->
    [declarer] You have
   *[defender] You and your partner have
} { $own } Augen: the win and Schneider are reached.
coach-count-out = Still out: { $out } Augen.
coach-count-out-cards = Still out: { $out } Augen, among them { $cards }.
coach-count-secures = With { $card } you secure { $after } Augen (trick: { $trick }): { $goal ->
    [win] the { $target } are reached.
    [schneider] Schneider ({ $target }) is reached.
   *[save] Schneider is avoided (from { $target }).
}
coach-count-gains = With { $card } you take the trick ({ $trick }) and have { $after } Augen afterwards.
coach-count-secures-least = With { $card } the trick is certain to stay with your side; you then have { $after } Augen or more: { $goal ->
    [win] the { $target } are reached.
    [schneider] Schneider ({ $target }) is reached.
   *[save] you are out of Schneider (from { $target }).
}
coach-count-gains-least = With { $card } the trick is certain to stay with your side; you then have { $after } Augen or more.
coach-count-gives = With { $card } the trick goes { $who ->
    [declarer] to the opponents
   *[defender] to the declarer
}; it stays at { $own } Augen.
coach-count-partner = Only your partner can still win the trick; then your side has at least { $if_won } Augen, otherwise it stays at { $own }.
coach-count-open = If { $card } takes the trick, you stand at { $if_won } Augen or more, otherwise at { $own }. Someone still plays after you; this is not certain.
coach-count-open-reach = If { $card } takes the trick, you stand at { $if_won } Augen or more and { $goal ->
    [win] reach the { $target }.
    [schneider] reach Schneider ({ $target }).
   *[save] reach the { $target }, so no Schneider.
} The trick is not certain yet.
coach-card-count-card = With { $card } you usually reach { $target } Augen; { $needed } were missing before the trick.

# Club game entry (#794): messages of the entry steps
entry-error-hand-size = The own hand needs exactly ten different cards ({ $count } chosen).
entry-error-already-started = The hand and the bidding cannot be changed once steps are entered.
entry-error-wrong-seat = Wrong order: it is { $expected } to act, not { $found }.
entry-error-game-over = The game is over; no further step fits.
entry-error-card-used-twice = { $card } was already played or named.
entry-error-card-in-own-hand = { $card } is in your own hand; no other player can have played it.
entry-error-shown-void = { $seat } did not follow the suit of { $card } earlier and cannot hold it now.
entry-error-skat-required = As declarer, name the two Skat cards you picked up.
entry-error-skat-not-known = Only you, as declarer, know the Skat you picked up.
entry-error-skat-invalid = The Skat needs two different cards that are not in your hand.
entry-error-discard-required = As declarer, name the two cards you discarded.
entry-error-discard-not-known = Only you, as declarer, know the discard; it follows from the tricks.
entry-error-bid-result = This bid value does not fit this declarer.
entry-error-nothing-to-undo = There is nothing to take back.
entry-error-inconsistent = The cards do not fit together: the tricks contradict each other or the known cards.
entry-error-ouvert-hand-unknown = For an Ouvert game you defend, every card of the declarer is needed. Enter the whole game.
entry-error-series = The series score needs totals of at most ±99999 and at most 99 further games.
entry-error-recording = No recording can be made from this entry.

godot-entry-open = Enter a game
godot-entry-title = Club game
godot-entry-undo = Undo
godot-entry-new = New game
godot-entry-save = Save
godot-entry-review = Review
godot-entry-review-partial = Rest unknown – review
godot-entry-close = Close
godot-entry-series = Series score
godot-entry-series-title = Series score before this game
godot-entry-series-hint = Seeger-Fabian totals from the score sheet. With them the review judges by the series standing, otherwise as a single game.
godot-entry-series-games = Games after this one
godot-entry-series-apply = Apply
godot-entry-series-clear = No score
godot-entry-series-summary = Series { $own } : { $left } : { $right }, then { $count ->
    [one] 1 more game
   *[other] { $count } more games
}
godot-entry-seat = You sit at:
godot-entry-hand = Click your ten cards ({ $count }/10).
godot-entry-result = Bidding result
godot-entry-sequence = Bid sequence
godot-entry-declarer = Declarer:
godot-entry-bid-result = Who won the bidding, and at which value?
godot-entry-pick-declarer = Choose the declarer first.
godot-entry-bid-turn = Bidding: { $player } to call.
godot-entry-skat-own = Click the two Skat cards you picked up, or choose “Hand game”.
godot-entry-skat-other = { $player }: Hand game or Skat picked up?
godot-entry-hand-game = Hand game
godot-entry-took-skat = Skat picked up
godot-entry-discard = Click the two cards you discarded.
godot-entry-announce = { $player }: which game was announced?
godot-entry-schneider = Schneider announced
godot-entry-schwarz = Schwarz announced
godot-entry-ouvert = Ouvert
godot-entry-play = Trick { $trick }: which card? ({ $player } to play)
godot-entry-call = Call: { $player } to decide.
godot-entry-complete = The whole game is entered.
godot-entry-passed-in = Everybody passed – there is nothing to review.
godot-entry-skat = Skat: { $cards }
godot-entry-kept-superfluous = { $step } no longer exists in this game. Remove the entry or change the earlier one; { $count ->
    [one] one entry from here is kept.
   *[other] { $count } entries from here are kept.
}
godot-entry-play-own = Trick { $trick }: which card did you play?
godot-entry-call-own = Call: your turn.
godot-entry-bid-turn-own = Bidding: your turn to call.
godot-entry-change = Change:
godot-entry-change-hand = Hand
godot-entry-change-bidding = Bidding
godot-entry-change-skat = Skat
godot-entry-change-discard = Discard
godot-entry-change-announce = Game
godot-entry-remove-call = Remove { $call }
godot-entry-cancel = Cancel
godot-entry-fixing = Correction – { $prompt }
godot-entry-fix-hand = Correction: which card of your hand is wrong?
godot-entry-fix-hand-new = Correction: which card did you hold instead of { $card }?
godot-entry-fix-result = Correction: who won the bidding, and at which value?
godot-entry-fix-call = Correction: which call is wrong?
godot-entry-held = yes
godot-entry-enter-sequence = Enter the bid sequence
godot-entry-step-card = Trick { $trick }: { $card }
godot-entry-kept-waiting = { $count ->
    [one] One later entry is kept and returns as soon as it fits.
   *[other] { $count } later entries are kept and return as soon as they fit.
}
godot-entry-kept-broken = { $step } no longer fits: { $reason } Enter what really happened; { $count ->
    [one] one entry from here is kept.
   *[other] { $count } entries from here are kept.
}
godot-entry-remove-step = Remove this entry
godot-entry-drop-kept = Drop the kept ones ({ $count })
godot-entry-reseated = With this correction later cards belong to other players now – please check the tricks.
godot-entry-kontra-sequence = If the Kontra button is missing, enter the bid sequence instead of the result under “Change: Bidding”; your entries are kept.

# Course of a trick at the table (#831)
godot-setting-trick-pause = A finished trick stays
godot-trick-pause-time = Trick stays { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
}
godot-trick-pause-click = Trick stays until a click
godot-setting-animations = Move the cards
godot-trick-taken = { $who ->
    [you] Your trick.
   *[other] { $player } takes the trick.
}
godot-trick-last-shown = { $who ->
    [you] Last trick: you took it.
   *[other] Last trick: { $player } took it.
}
godot-pile = { $who ->
    [you] Your tricks: { $count }.
   *[other] Tricks of { $player }: { $count }.
}
godot-pile-open = Look at the last trick.

# "My Skat" (#867): progress from real games
progress-empty = Play a few games and this shows what costs you most.
progress-unjudged = Your last games have no post-game review. Leave the coach on and this shows what costs you most.
progress-no-repeat = { $games ->
    [one] No clear mistake repeats in your last game.
   *[other] No clear mistake repeats in your last { $games } games.
}
progress-practise = Practise
progress-who-declarer = { " " }as declarer
progress-who-defender = { " " }as defender
progress-damaged = The file with your games is damaged. It is left unchanged and new games are not saved.
progress-results = Your games
progress-compare = The last 20 games and the 20 before
progress-too-few = Not enough games for a comparison yet.
progress-games = { $games ->
    [one] Your last game
   *[other] Your last { $games } games
}
progress-declarer = Won as declarer: { $won } of { $played }
progress-defender = Won as defender: { $won } of { $played }
progress-points = Points per game: { $points }
progress-share = You were declarer in { $played } of { $games } games
progress-before-won = before { $won } of { $played }
progress-before-points = before { $points }
progress-before-share = before { $played } of { $games }
progress-better = better
progress-worse = worse
progress-same = about the same
progress-mistakes = Clear mistakes
progress-mistakes-none = No clear mistakes.
progress-mistake = { $mistake }: { $count } times
progress-mistake-before = before { $count } times
progress-rarer = less often
progress-oftener = more often
progress-pattern-kontra-gap = Kontra or Re misjudged
progress-club = Entered club games
progress-club-line = { $games ->
    [one] One game
   *[other] { $games } games
}. Won as declarer: { $won } of { $played }. Won as defender: { $defwon } of { $defplayed }.
progress-drills = Your drills
progress-delete = Delete my data …
progress-delete-confirm = Delete all stored game results and drills on this computer? Your saved recordings stay.
progress-delete-failed = The data could not be deleted.
progress-top-card-gap = You too often play a weaker card{ $who }: { $count } times in { $games } games
progress-top-null-stay-under = In Null{ $who } you too often fail to stay under the card played: { $count } times in { $games } games
progress-top-null-keep-guard = In Null{ $who } you too often give up your guard: { $count } times in { $games } games
progress-top-null-shed-high = In Null{ $who } you too often keep high cards instead of throwing them off: { $count } times in { $games } games
progress-top-null-partner = In Null{ $who } you too often miss that your partner can take the trick: { $count } times in { $games } games
progress-top-null-lead-short = In Null{ $who } you too often fail to lead the short suit: { $count } times in { $games } games
progress-top-null-avoid-trick = In Null{ $who } you too often take tricks you can avoid: { $count } times in { $games } games
progress-top-null-force-trick = In Null{ $who } you too often let the declarer get away: { $count } times in { $games } games
progress-top-draw-trump = You too often draw Trumpf too late{ $who }: { $count } times in { $games } games
progress-top-save-trump = You too often spend Trumpf too early{ $who }: { $count } times in { $games } games
progress-top-feed-partner = You too often give your partner too few points{ $who }: { $count } times in { $games } games
progress-top-guard-ten = You too often give up the guard of your ten{ $who }: { $count } times in { $games } games
progress-top-cut = You too often do not trump{ $who } when it pays: { $count } times in { $games } games
progress-top-save-ace = You too often play an ace too early{ $who }: { $count } times in { $games } games
progress-top-count-points = You too often miss your point target{ $who }: { $count } times in { $games } games
progress-top-lead-through = You too often do not lead through the declarer{ $who }: { $count } times in { $games } games
progress-top-short-way = You too often miss the short way to your partner{ $who }: { $count } times in { $games } games
progress-top-lead-into = You too often lead into the declarer's fork{ $who }: { $count } times in { $games } games
progress-top-take-trick = You too often leave a trick{ $who }: { $count } times in { $games } games
progress-top-partner-trick = You too often take the trick away from your partner{ $who }: { $count } times in { $games } games
progress-top-spare-augen = You too often give the opponents card points{ $who }: { $count } times in { $games } games
progress-top-keep-card = You too often play an important card too early{ $who }: { $count } times in { $games } games
progress-top-better-trick = You too often get too little out of a trick{ $who }: { $count } times in { $games } games
progress-top-later-trick = You too often give away a card that is worth more later{ $who }: { $count } times in { $games } games
progress-top-bidding-gap = You too often decide wrongly in the bidding: { $count } times in { $games } games
progress-top-bid-over-limit = You too often bid higher than your hand is worth: { $count } times in { $games } games
progress-top-bid-passed-playable = You too often pass with a playable hand: { $count } times in { $games } games
progress-top-hand-missed = You too often pick up the Skat when Hand is better: { $count } times in { $games } games
progress-top-hand-unneeded = You too often play Hand when you need the Skat: { $count } times in { $games } games
progress-top-declaration-game = You too often announce the weaker game: { $count } times in { $games } games
progress-top-declaration-announcement = You too often choose the wrong announcement: { $count } times in { $games } games
progress-top-discard-gap = You too often put the wrong cards in the Skat: { $count } times in { $games } games
progress-top-discard-void = When discarding you too often fail to clear a suit: { $count } times in { $games } games
progress-top-discard-secured-points = You too often put too few points in the Skat: { $count } times in { $games } games
progress-top-discard-guarded-ten = When discarding you too often split a ten from its ace: { $count } times in { $games } games
progress-top-discard-loose-ten = You too often keep a ten without its ace instead of discarding it: { $count } times in { $games } games
progress-top-discard-kept-trumps = You too often discard trumps instead of keeping them: { $count } times in { $games } games
progress-top-discard-null-higher = You too often keep a higher card instead of discarding it for a Null: { $count } times in { $games } games
progress-top-kontra-gap = You too often misjudge Kontra and Re: { $count } times in { $games } games
