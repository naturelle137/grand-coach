# Explicit live Abstich responses (#13)

This deliberately entered question records an explicit conditional response,
never a diagnosis of a played card, loss, reasoning, strategy, mastery or
transfer. It extends the single [learning history](architecture.md#learning-history-d-70)
and keeps its denominators separate from counting and
[catalogue responses](mechanism-responses.md).

## Interaction and evidence

In an ordinary closed-display series, at a human card-play decision with more
than one legal action, the learner can select any legal hypothetical card.
Selection neither plays nor recommends it. Non-Ouvert Farbspiel and Grand use
`skat_analysis::mechanism::mechanisms` on the human's permitted `PlayerView`.
The first positive Abstich opponent in `Seat::ALL` order is the named target.
Possible means some but not all compatible hidden distributions; Certain
means all. Neither predicts actual play or identifies hidden holders.
If no Abstich is possible for any later opponent, `skat_analysis::mechanism::absence`
decides: it proves absence only when the candidate is the same full side card
and **no** compatible hidden distribution lets any later opponent trump it
(exact Hall check, never an empty mechanism list alone). The named target is
the first later opponent in `Seat::ALL` order; as defender it stays the
declarer, own and partner cards are known. The unknown Skat is a hidden place
and never assumed to hold a Trumpf. Not proven stays unsupported.

The question hides certainty, derivation, counting aid, coach results (including
late results) and replay panels until answer/help. Coach/assistance settings
remain changeable; enabling an aid during the question does not disclose it or
create a second pending quiz. Possible, Certain and Absent
are explicit answers. Shared evidence after an answer yields Correct,
OverstatedCertainty, DeniedPossibility or UnderstatedCertainty; for a proven
absence Absent is Correct and Possible or Certain is FalsePresence, shown as
"danger overstated". Help for an absence shows the facts: the unseen Trumpf and
how many of them the target could hold, or that every Trumpf is accounted for. Requested help
reveals that same evidence and permanently marks this question assisted.
Skip settles without a score or evidence reveal; return preserves an unanswered
presentation. Reopening preserves the question and its settlement/help state.
Returning restores every legal game action without changing cards, deal,
recording, scores or series. Advancing the decision invalidates old commands.

Empty analysis alone is **unsupported**, never expected Absent; only the proof
above scores absence. Illegal/stale candidates are refused. Practice,
retry, training, recording, open display, God Mode, Null, Ouvert, other phases,
forced actions and final-seat/no-later-target candidates cannot earn scores.
Unsupported modes show an explanation without creating scored observations;
unsupported legal candidates in an eligible decision are recorded separately.

## Partner overtaking (#536)

The same flow asks a second question where the learner defends: at the
second-seat decision after the declarer's lead, in an ordinary closed-display
Farbspiel or Grand, any legal hypothetical card can be judged for "can the
partner, playing last, possibly or certainly overtake the declarer's card?".
The view's `kind` (`LiveKind::Overtake`) selects the wording; entry, selection,
help, skip, return, stale-command refusal and privacy are exactly those above.
Selection neither plays nor recommends a card. Evidence is the existing
`skat_analysis::mechanism::Mechanism::Overtake` from the human's permitted view;
Possible means some, Certain all compatible distributions. There is no absence
proof for this kind: no mechanism (the card itself wins the trick, or the
partner cannot beat the declarer's card in any distribution) is **unsupported**,
never an expected Absent, and an Absent answer to supported evidence is
DeniedPossibility. The target in the identity is the partner's seat.

## Who leads next (#556)

A third question (`LiveKind::NextLead`) is asked where the learner defends and
plays **last** in the trick, in an ordinary closed-display Farbspiel or Grand:
any legal hypothetical card can be judged for "which seat leads the next
trick, and at which position does the declarer then play?". Entry, selection,
help, skip, return, stale-command refusal, privacy and the observation step
are exactly those above. The answer is `FocusAnswer::NextLead` (one seat and
one position 1-3); the three conditional answers are refused for this kind and
vice versa. The exact result is `skat_analysis::mechanism::next_lead` on the
human's permitted view: it follows from the two cards on the table, the card
and the seat order alone, never from a hidden card, so there is no Possible or
Certain. The identity's target is the declarer's seat, never the answer.
Feedback states seats only: the winner and the declarer's position, no card
recommendation and no claim whether taking or giving up the lead is better.
A different answer is `MechanismResponse::Incorrect`; it carries no mismatch
taxonomy. The last trick (one legal card), the declarer's own seat, Null,
Ouvert and every other mode are unsupported. The practice offer after
settlement is the `NextLead` family; the observation options are those of the
catalogue position (seat order and the cards on the table). egui does not ask
this question (it shows the candidate but offers no answer buttons).

## Can a later defender take the trick? (#557)

A fourth question (`LiveKind::NullOvertake`) is asked of the non-Ouvert Null
declarer at the first or second seat (a card that is not yet beaten): for any
legal hypothetical card that wins the trick so far, can a defender playing later
still take it from that card - possible, certain or absent? Entry, selection,
help, skip, return, stale-command refusal, privacy and the observation step are
those above; the answers are the three conditional ones (`Possible`, `Certain`,
`Absent`; the next-lead and count answers are refused). The exact result is
`skat_analysis::mechanism::null_overtake` on the declarer's permitted view
(`Absent` is `Overtaking::Never`); it is over every consistent distribution of
the hidden cards, never a sample. The identity's target is the first later
defender. The wording states what is asked and what is able to happen, never a
good or bad card; being able is not choosing. A card that does not win the
trick so far, the last seat, defenders, Null Ouvert and every other mode are
unsupported. The practice offer after settlement is the `NullOvertaking`
family; the observation step is offered only where the catalogue position
names observations. Godot asks it with its own start, title and response
texts; egui offers no answer buttons.

History format 12 adds the `NullOvertake` kind: its observations persist in the
same list with their own summary (`LearningHistory::live_null_overtake_summary`,
version 1; `LearningSummary::live_null_overtake` and
`null_overtake_observation_responses`) and denominators. Older files migrate
unchanged and cannot contain the kind; an Abstich or partner-overtake entry in
a Null game is refused as provenance. Godot shows one overview line per row
without percentages.

It is checked in `live_abstich_tests.rs` (first and second seat fixtures with
Possible, Certain and Absent, unsupported modes, help/skip/return/stale,
persistence and migration, and 400 seeded random Null positions against the
enumeration of every compatible distribution), in
`crates/gui-godot/tests/adapter.rs` and in `godot/tests/interaction.gd`
`null_overtake_flow` (German and English).

## Can the declarer still stay under? (#568)

A fifth question (`LiveKind::NullStay`) is asked of the non-Ouvert Null
**defender** who plays before the declarer in the trick (first seat, or second
seat behind the partner's lead): for any legal hypothetical card, can the
declarer still play a legal card that does not take the trick - possible,
certain or absent? Entry, selection, help, skip, return, stale-command refusal,
privacy and the observation step are those above; the answers are the three
conditional ones (the next-lead and count answers are refused). The exact result
is `skat_analysis::mechanism::null_stay_under` on the defender's permitted view
(`Absent` is `Staying::Never`), over every consistent distribution of the hidden
cards including an unknown Skat, never a sample. When the partner plays between
the learner's card and the declarer, `outcome` counts the declarer staying under
after every legal partner card. The identity's target is the declarer. The
wording states what is able to happen, never a good or bad card; being able is
not choosing. The declarer, a defender playing after the declarer, Null Ouvert
and every other mode are unsupported. The practice offer after settlement is the
`NullDefender` family; the observation step is offered only where the catalogue
position names observations. Godot asks it with its own start, title and
response texts; egui offers no answer buttons.

History format 13 adds the `NullStay` kind: its observations persist in the same
list with their own summary (`LearningHistory::live_null_stay_summary`;
`LearningSummary::live_null_stay` and `null_stay_observation_responses`) and
denominators. Older files migrate unchanged and cannot contain the kind; a
`NullStay` entry in a file older than format 13, or in a non-Null game, is
refused as provenance. Godot shows one overview line per row without
percentages. The look back at the played trick covers it: the question's event
occurred when the declarer did not take the trick.

It is checked in `live_abstich_tests.rs` (fixtures for each defender position,
help/skip/return/stale, unsupported modes, persistence and migration, and 400
seeded random positions against the enumeration of every compatible
distribution), in `crates/gui-godot/tests/adapter.rs` and in
`godot/tests/interaction.gd` `null_stay_flow` (German and English).

## How many Augen are still missing? (#569)

A sixth question (`LiveKind::AugenBalance`) is asked at the last seat of a
non-Ouvert Farbspiel or Grand trick, declarer or defender: for any legal
hypothetical card, how many Augen does the own side still lack to 61 (declarer)
or 60 (defender)? The answer is a number (`FocusAnswer::Count`, 0..=120; every
other answer is refused) and is scored exactly against
`skat_analysis::mechanism::augen_balance` on the acting seat's permitted view:
`Correct` or `Incorrect`, never a mismatch taxonomy. No card is recommended.
Where the declarer's Skat is unknown (a Hand game) the count excludes it
(`LiveAugen::skat_not_counted`) and the text says so.

Entry is a separate command, `Command::StartLiveAugen`, beside
`StartLiveAbstich`. At a defender's last seat `StartLiveAbstich` still opens the
question of #556 and Godot offers both entries; neither is shown automatically.
At the declarer's last seat `StartLiveAbstich` keeps opening the Abstich
question (which has no later target there). Selection, help, skip, return,
stale-command refusal and privacy are those above; the count is revealed only
after an answer or help. The
[observation step](#observation-step-546) follows an unaided answer (#693),
unless the own side has won nothing, loses this trick and no known Skat counts.
Null, Ouvert, other seats and ineligible modes are unsupported. The practice offer after settlement is the `AugenBalance`
family.

History format 14 adds the `AugenBalance` kind with its own summary
(`LearningHistory::live_augen_balance_summary`, `LearningSummary::live_augen_balance`)
and denominators; older files migrate unchanged and cannot contain the kind.
egui offers no answer buttons.

It is checked in `live_abstich_tests.rs` (`live_augen_*`: hand-summed counts,
declarer without a known Skat, unsupported modes, hidden-deal substitution,
persistence and migration), `crates/gui-godot/tests/adapter.rs` and
`godot/tests/interaction.gd` `augen_flow` (German and English).

## Can a low lead be undercut? (#658)

A seventh question (`LiveKind::NullExposure`) is asked of the non-Ouvert Null
declarer before a lead (in Null this is the first trick, as a declarer who
takes a trick has lost): for a held suit the learner picks, can a defender hold
an unseen card lower than every own card of that suit - possible, certain or
absent? Entry is a separate command, `Command::StartLiveNullExposure`, beside
`StartLiveAbstich`, which keeps asking the overtaking question of #557; Godot
offers both entries and neither is shown automatically. The candidates are one
per held suit, its lowest own card, which is the identity's card; Godot labels
them by suit. Other cards, positions and modes are not accepted (the entry then
asks the default question of the decision). Selection, help, skip, return,
stale-command refusal and privacy are those above; the answers are the three
conditional ones. The exact result is
`skat_analysis::null_exposure::null_low_lead_exposure` (#597) on the
declarer's permitted view, including an unknown Skat, never a sample. The
identity's target is the declarer. It says nothing about the third seat's reply,
later tricks or the game, and recommends no card. The
[observation step](#observation-step-546) follows an unaided answer (#692). The practice offer after
settlement is the `NullExposure` family. Recording replays do not offer it, and
egui has no entry.

History format 16 adds the kind with its own summary
(`LearningHistory::live_null_exposure_summary`,
`LearningSummary::live_null_exposure`) and denominators; older files migrate
unchanged and cannot contain the kind. Godot shows one overview line per row
without percentages. The look back at the played trick covers it: the event
occurred when a defender played a card of the suit below the card led.

It is checked in `live_abstich_tests.rs` (`live_null_exposure_*`: fixtures,
seeded Hand and Skat-taking first leads against an enumeration of every
possible Skat, help/skip/return/stale, hidden-deal substitution, comparison,
persistence and migration), `crates/gui-godot/tests/adapter.rs` and
`godot/tests/interaction.gd` `null_exposure_flow` (German and English).

## Can a later defender beat the card? (#656)

Another question (`LiveKind::TrickSafety`) is asked of the declarer at the
first or second seat of a non-Ouvert Farbspiel or Grand trick, for a legal
hypothetical card that takes the trick so far: can a defender playing later
still beat it, by a higher card of the led class or by Stechen - possible,
certain or absent? The answers are the three conditional ones; the exact result
is `skat_analysis::trick_safety::trick_safety` (`any`) on the declarer's
permitted view, over every consistent distribution of the hidden cards, never a
sample. The identity's target is the first later defender. The evidence view
also states the two mechanisms (`higher`, `trumping`). The wording says what is
asked and what can happen, never a good or bad card; being able is not choosing.
No card is recommended.

Entry is a separate command, `Command::StartLiveTrickSafety`, beside
`StartLiveAbstich`; at the declarer's first or second seat `StartLiveAbstich`
keeps opening the Abstich question and Godot offers both entries, so the learner
chooses. Selection, help, skip, return, stale-command refusal and privacy are
those above; the evidence is revealed only after an answer or help. The
[observation step](#observation-step-546) follows an unaided answer (#692). A card that
does not take the trick so far, the last seat, defenders, Null, Ouvert and every
other mode are unsupported. The practice offer after settlement is the
`TrickSafety` family. The played-trick comparison reports whether a defender
took the trick (a possibility that did not occur is not refuted).

History format 18 adds the `TrickSafety` kind with its own summary
(`LearningHistory::live_trick_safety_summary`, `LearningSummary::live_trick_safety`)
and denominators; older files migrate unchanged and cannot contain the kind.
egui offers no answer buttons.

It is checked in `live_abstich_tests.rs` (`live_trick_safety_*`: fixed Absent
and Possible cards, the choice beside Abstich, help/skip/return/stale, the
comparison, persistence and migration, and 400 seeded Farbspiel and Grand games
against the enumeration of every compatible distribution at the first and second
seat), `crates/gui-godot/tests/adapter.rs` and `godot/tests/interaction.gd`
`trick_safety_flow` (German and English; screenshots: [German](screenshots/pr-656/trick-safety-de.png), [English](screenshots/pr-656/trick-safety-en.png)).

## Is the Augen target reached? (#667)

Another question (`LiveKind::AugenTarget`) is asked of the human seat that is
to lead a trick, declarer or defender, in a non-Ouvert Farbspiel or Grand after
at least one completed trick: for a threshold of 31, 61 or 90 and a side the
learner names, is it reached, still open or out of reach? The answers reuse
`FocusAnswer` (Certain, Possible, Absent). The exact result is
`skat_analysis::augen_target::augen_target` on the permitted view: a counting
bound, not a forecast, in which every remaining trick counts as winnable by
either side and an unseen Skat counts for the declarer. After an answer or help
the evidence states the status, the side's proven Augen and the smallest and
largest final total. No card is recommended.

Entry is a separate command, `Command::StartLiveAugenTarget`, beside
`StartLiveAbstich`, which keeps opening the Abstich question at a lead; Godot
offers both, so the learner chooses. `Command::SelectLiveAugenTarget` names the
side and threshold instead of a card; each pair is its own observation, whose
identity stores them in `target`. The identity's `card` is the first legal card
and means nothing; its `opponent` is the declarer. Help, skip, return,
stale-command refusal and privacy are those above, as is the shared exclusion of
a forced card. The [observation step](#observation-step-546) follows an unaided
answer (#693), and since no card is asked about there is no look back at the played
trick. The first lead, within a trick, Null, Ouvert and every other mode have no
such question. The practice offer after settlement is the `AugenTarget` family.

History format 21 adds the `AugenTarget` kind and the `target` field with its
own summary (`LearningHistory::live_augen_target_summary`,
`LearningSummary::live_augen_target`) and denominators; older files migrate
unchanged and cannot contain the kind. egui cannot open the question.

It is checked in `live_abstich_tests.rs` (`live_augen_target_*`: the choice
beside Abstich, help/skip/return/stale and unsupported positions, hidden-deal
substitution, persistence and migration, and seeded games against the
enumeration of every compatible distribution for declarer and defenders),
`crates/gui-godot/tests/adapter.rs` and `godot/tests/interaction.gd`
`augen_target_flow` (German and English; screenshots:
[German](screenshots/pr-667/augen-target-de.png),
[English](screenshots/pr-667/augen-target-en.png)).

## How many Trumpf can they hold? (#668)

Another question (`LiveKind::TrumpfRange`) is asked of a human defender who is
to lead a trick, including the first, in a non-Ouvert Farbspiel or Grand: for
the declarer or the partner, as the learner chooses, the smallest or the
largest number of Trumpf that seat can hold. The answer is a number from 0 to
11 (`FocusAnswer::Count`). The exact range is
`skat_analysis::mechanism::declarer_trumpf` or
`skat_analysis::partner_trumpf::partner_trumpf` on the permitted view: over
every distribution of the unseen cards, with proven voids and the unknown Skat
as its own place. The response is correct or incorrect. After an answer or help
the evidence states the seat's range, the own, played and unseen Trumpf and the
seats publicly shown without Trumpf. No lead is recommended.

Entry is `Command::StartLiveTrumpfRange` beside `StartLiveAbstich`, which keeps
opening the Abstich question; Godot offers a separate button, so the learner
chooses among the questions of the decision. `Command::SelectLiveTrumpfRange`
names role and end instead of a card; each of the four pairs is its own
observation, stored in the identity's `range`. The identity's `card` is the
first legal card and means nothing; its `opponent` is the asked seat. Help,
skip, return, stale-command refusal and privacy are those above, as is the
shared exclusion of a forced card. The
[observation step](#observation-step-546) follows an unaided answer (#690),
and since no card is asked about there is no look back at the played trick.
The declarer, a position within a trick, Null, Ouvert and every other mode have
no such question. The practice offer after
settlement is the `TrumpfRange` family.

History format 23 adds the `TrumpfRange` kind and the `range` field with its
own summary (`LearningHistory::live_trumpf_range_summary`,
`LearningSummary::live_trumpf_range`) and denominators; older files migrate
unchanged and cannot contain the kind. egui cannot open the question.

It is checked in `live_abstich_tests.rs` (`live_trumpf_range_*`: the choice
beside Abstich, help/skip/return/stale and unsupported positions, hidden-deal
substitution, persistence and migration, and seeded games against the
enumeration of every compatible distribution),
`crates/gui-godot/tests/adapter.rs` and `godot/tests/interaction.gd`
`trumpf_range_flow` (German and English; screenshots:
[German](screenshots/pr-668/trumpf-range-de.png),
[English](screenshots/pr-668/trumpf-range-en.png)).

## How many opposing Trumpf can remain? (#577)

Another question (`LiveKind::TrumpfLeft`) is asked where the declarer of a
non-Ouvert Farbspiel or Grand leads a trick: for any legal hypothetical Trumpf
lead, what is the fewest and what is the most opposing Trumpf that can remain
in the defenders' hands once both have followed? The answer is two numbers
(`FocusAnswer::Bounds { min, max }`, `min <= max <= 11`; every other answer is
refused) and is scored exactly against `skat_analysis::mechanism::trumpf_left`
on the acting seat's permitted view: `Correct` only if both bounds match,
otherwise `Incorrect`; no mismatch taxonomy. No lead is recommended; a card that
is not a Trumpf is unsupported. An unknown Skat (a Hand game) is a hidden place
whose Trumpf stay out of the defenders' hands, as the analysis defines it.

Entry is a separate command, `Command::StartLiveTrumpf`, beside
`StartLiveAbstich`, which keeps opening the Abstich question at a declarer lead;
the learner chooses and nothing is shown automatically. Selection, help, skip,
return, stale-command refusal and privacy are those above; the bounds are
revealed only after an answer or help. The
[observation step](#observation-step-546) follows an unaided answer (#690).
The practice offer after settlement is the `OpposingTrumpf` family (#566). The look back at the trick (#558) offers nothing
for a count. Null, Ouvert, other seats and ineligible modes are unsupported.

History format 24 adds the `TrumpfLeft` kind with its own summary
(`LearningHistory::live_trumpf_left_summary`, `LearningSummary::live_trumpf_left`)
and denominators; older files migrate unchanged and cannot contain the kind.
egui offers no answer buttons.

It is checked in `live_abstich_tests.rs` (`live_trumpf_*`: hand-counted bounds,
unsupported seats and modes, hidden-deal substitution, persistence and
migration), `crates/gui-godot/tests/adapter.rs` and `godot/tests/interaction.gd`
`trumpf_flow` (German and English; screenshots: [German](screenshots/pr-651/trumpf-de.png), [English](screenshots/pr-651/trumpf-en.png)).

## Who can still follow? (#586)

Another question (`LiveKind::FollowSuit`) is asked of a human who is to lead a
trick, declarer or defender, the first trick included, in a non-Ouvert
Farbspiel or Grand: for a side suit among the own legal leads and a named other
seat, can that seat still follow, from the whole permitted view? The answers are
possible, certain or absent, scored against
`skat_analysis::following::can_follow`: over every distribution of the unseen
cards that fits the own hand and discard, the played cards, proven voids, hand
sizes and the unknown Skat. A Bube is Trumpf and no card of a side suit. After
an answer or help the evidence names the unseen cards of the suit and both other
seats' status. No lead is recommended. This differs from the public-reading
question (#669), which asks what the public cards alone prove.

Entry is `Command::StartLiveFollowSuit` beside `StartLiveAbstich`, which keeps
opening the Abstich question; Godot offers a separate button, so the learner
chooses among the questions of the decision.
`Command::SelectLiveFollowSuit` names suit and seat instead of a card; each
pair is its own observation. The identity's `card` is the Sieben of the suit, a
marker that is never played, and its `opponent` is the named seat. Help, skip,
return, stale-command refusal and privacy are those above, as is the shared
exclusion of a forced card. A lead without a side card, the own seat, a
position within a trick, Null, Ouvert and every other mode have no such
question. The [observation step](#observation-step-546) follows an unaided
answer (#691), and since no card is asked about there is no look back at the
played trick. The practice offer after settlement is the `FollowSuit` family
(#578).

History format 25 adds the `FollowSuit` kind with its own summary
(`LearningHistory::live_follow_suit_summary`,
`LearningSummary::live_follow_suit`) and denominators; older files migrate
unchanged and cannot contain the kind. egui cannot open the question.

It is checked in `live_abstich_tests.rs` (`live_follow_suit_*`: the choice
beside Abstich, help/skip/return/stale and unsupported positions, hidden-deal
substitution, persistence and migration, and seeded games against an
independent enumeration of every compatible distribution),
`crates/gui-godot/tests/adapter.rs` and `godot/tests/interaction.gd`
`follow_suit_flow` (German and English; screenshots:
[German](screenshots/pr-586/follow-suit-de.png),
[English](screenshots/pr-586/follow-suit-en.png)).

## How many higher Trumpf can still be out? (#666)

`LiveKind::TrumpfStanding` is asked of the declarer leading a trick of a
non-Ouvert Farbspiel or Grand. The learner names any legal own Trumpf (the only
candidates) and gives two numbers, `FocusAnswer::Bounds`: the fewest and the
most higher Trumpf that can still be in the other two hands. The exact result is
`skat_analysis::trump_standing::outstanding_higher_trump` on the declarer's
permitted view: the own discard or the unknown Skat, hand sizes and proven voids
decide. Both numbers must match; reversed bounds or more than ten are refused.
No lead is recommended. The identity's target is the declarer and is never part
of the answer.

Entry is `Command::StartLiveTrumpfStanding`, beside `StartLiveAbstich` and
`StartLiveTrickSafety`, whose questions stay available at the same decision, so
the learner chooses. Godot offers it at the declarer's lead; without a legal own
Trumpf the question opens as unsupported. Selection, help, skip, return,
stale-command refusal and privacy are those above. The
[observation step](#observation-step-546) follows an unaided answer (#690);
a count has no played-trick comparison. Defenders, a declarer who does not lead, Null, Ouvert
and every other mode are unsupported. The practice offer after settlement is the
`TrumpfStanding` family.

History format 26 adds the kind with its own summary
(`LearningHistory::live_trumpf_standing_summary`,
`LearningSummary::live_trumpf_standing`) and denominators; older files migrate
unchanged and cannot contain the kind. egui offers no entry.

It is checked in `live_abstich_tests.rs` (`live_trumpf_standing_*`: fixed
bounds with the Skat known and unknown, the choice beside Abstich,
help/skip/return/stale, hidden-deal substitution, persistence and migration, and
seeded Farbspiel and Grand leads against the enumeration of every compatible
distribution), `crates/gui-godot/tests/adapter.rs` and
`godot/tests/interaction.gd` `trumpf_standing_flow` (German and English;
screenshots: [German](screenshots/pr-666/trumpf-standing-de.png),
[English](screenshots/pr-666/trumpf-standing-en.png)).

## Can my partner take my lead? (#657)

A further question (`LiveKind::PartnerLead`) is asked where the learner
**leads** a trick as a defender in a non-Ouvert Farbspiel or Grand: for any legal
hypothetical lead, can the partner take the trick - possible, certain or
absent? The answers are the three conditional ones (`Possible`, `Certain`,
`Absent`; the count and next-lead answers are refused). The exact result is
`skat_analysis::partner_takes::partner_takes` (#596) on the defender's permitted
view, over every consistent distribution of the hidden cards including an
unknown Skat, never a sample; the declarer's and the partner's replies follow
the forced-following rule. The identity's target is the partner's seat. The
wording states what is able to happen, never whether the partner will or should
take the trick or which lead is best; no card is recommended.

Entry is a separate command, `Command::StartLivePartnerLead`, beside
`StartLiveAbstich`: at a defender's lead `StartLiveAbstich` keeps opening the
Abstich question and Godot offers both entries, so the learner chooses; neither
is shown automatically. A selected card belongs to the question it was opened
for, so the same card can be selected for both. Selection, help, skip, return,
stale-command refusal and privacy are those above; the class is revealed only
after an answer or help. The
[observation step](#observation-step-546) follows an unaided answer (#692). The declarer, other seats, Null, Ouvert and
ineligible modes are unsupported (the entry then opens the default question).
The practice offer after settlement is the `PartnerLead` family
([practice catalogue](practice-catalogue.md)).

History format 27 adds the `PartnerLead` kind with its own summary
(`LearningHistory::live_partner_lead_summary`, `LearningSummary::live_partner_lead`)
and denominators; older files migrate unchanged and cannot contain the kind. The
look back at the played trick covers it: the question's event occurred when the
partner took the trick. egui offers no answer buttons.

It is checked in `live_abstich_tests.rs` (`live_partner_lead_*`: entry beside
Abstich, evidence compared with the enumeration of every compatible
distribution on late positions and in 1,500 seeded random games, help, skip,
return, stale commands, hidden-deal substitution, persistence and migration,
and the played-trick comparison), `crates/gui-godot/tests/adapter.rs` and
`godot/tests/interaction.gd` `partner_lead_flow` (German and English;
screenshots: [German](screenshots/pr-659/partner-lead-de.png), [English](screenshots/pr-659/partner-lead-en.png)).

## What did the last trick newly prove? (#680)

`LiveKind::TrickNews` is asked of the learner about to **lead** a non-Ouvert
Farbspiel or Grand trick after at least one completed trick, declarer or
defender: for how many of the other two seats did the last trick give news - a
void it newly proved, or a Trumpf range that moved by more than the seat's own
Trumpf play? The answer is a count of 0 to 2. Answer and per-seat evidence come
from `skat_analysis::trick_news::trick_news` on the acting seat's permitted
view. An empty result (`TrickNews::is_empty`) is a valid answer 0, not a
refusal; a void proven only for the learner is no news about another seat, so
the answer is 0 then too. The wording states evidence only; no card or plan is
recommended.

Entry is `Command::StartLiveTrickNews`, beside the other entries of the same
decision, so the learner chooses; none is shown automatically. The question
names nothing, so entering it presents it: there is no selection command, and
entering again at the same decision returns to the same question. The identity
carries the first legal card as a placeholder and the declarer as its seat.
Help, skip, return, stale-command refusal and privacy are those above. The
[observation step](#observation-step-546) follows an unaided answer unless that
news is zero (#691); no card is named, so there is no look back at the played
trick. The first
trick, a card on the table, Null, Ouvert and ineligible modes are unsupported
(the entry then opens the default question). The practice offer after
settlement is the `TrickNews` family ([practice catalogue](practice-catalogue.md)).

History format 28 adds the kind with its own summary
(`LearningHistory::live_trick_news_summary`, `LearningSummary::live_trick_news`)
and denominators; older files migrate unchanged and cannot contain the kind.
egui offers no answer buttons.

It is checked in `live_abstich_tests.rs` (`live_trick_news_*`: entry, hidden
evidence, help, skip, return, stale commands and unsupported decisions, the
shared evidence in seeded random games with answers 0, 1 and 2, hidden-deal
substitution, persistence and migration), `crates/gui-godot/tests/adapter.rs`
and `godot/tests/interaction.gd` `trick_news_flow` (German and English;
screenshots: [German](screenshots/pr-680/trick-news-de.png),
[English](screenshots/pr-680/trick-news-en.png)).

## Which Spitzen and which game value at Reizen? (#676)

`LiveKind::HandValue` is a live question before card play: at the
learner's own Reizen decision (bid, hold or pass offered) of an ordinary
closed-display series. The learner picks a Farbspiel or Grand and answers its
Spitzen ("mit" or "ohne" and the number) and the lowest game value without
Hand, Schneider, Schwarz or Ouvert, as `FocusAnswer::HandValue`. All three must
match. Spitzen are those of the `hand-structure` catalogue evaluator
(`skat_analysis::preplay::structures`, `skat_core::spitzen`, ISkO 2.4: a Bube
after a gap never counts); the value is base value × (Spitzen + 1)
(`Structure::own_value`). Only the own ten cards count: the unknown Skat is
never used, and the feedback states that it can change the Spitzen and so the
value. No bid or game is recommended.

Entry is `Command::StartLiveHandValue`, a separate button beside the Reizen
dialogue, then `SelectLiveHandValue(boundary, game)`; Null is refused. The
identity names the game in `asked`; its card is the first own card and means
nothing, and its target is the viewer's own seat. Help, skip, return,
stale-command refusal and privacy are those above. No catalogue observation
names the finding, so the observation step is omitted, and there is no
played-trick comparison. In card play the entry opens the default question;
every other kind, practice, training and open display stay unsupported at
Reizen. The practice offer after settlement is the `HandStructure` family.

History format 29 adds the kind with its own summary
(`LearningHistory::live_hand_value_summary`, `LearningSummary::live_hand_value`)
and denominators; older files migrate unchanged and cannot contain the kind.
egui offers no entry.

It is checked in `live_abstich_tests.rs` (`live_hand_value_*`: hand-derived
answers for every Farbspiel and Grand on three fixed hands against the shared
evaluator, among them the catalogue case `hand-structure.boundary` with a Bube
after a gap, help/skip/return/stale, hidden-deal substitution, modes,
persistence and migration), `crates/gui-godot/tests/adapter.rs` and
`godot/tests/interaction.gd` `hand_value_flow` (German and English;
screenshots: [German](screenshots/issue-676/hand-value-de.png),
[English](screenshots/issue-676/hand-value-en.png)).

## What does a discard leave behind at Drücken? (#677)

`LiveKind::Discard` is asked at the human declarer's own Drücken decision after
picking up the Skat (never in a Hand game) of an ordinary closed-display series.
The learner marks two of the twelve own cards as a hypothetical discard, picks a
Farbspiel or Grand, and answers the Augen of the two cards (they count for the
declarer, ISkO 5.7) and the number of side suits of that game in which the other
ten cards hold no card, as `FocusAnswer::Discard`. Both must match. The facts are
those of `skat_analysis::preplay::discard_effect`, as in the Drücken catalogue
family: Buben and the Trumpf suit are no side-suit cards, Grand has four side
suits, and the feedback names the open ones. No discard and no game is
recommended; the answer chooses no contract, every discard stays legal and the
real one stays the learner's.

Entry is `Command::StartLiveDiscard`, a separate button beside the Drücken
dialogue, then `SelectLiveDiscard(boundary, game, cards)`; Null and anything but
two own cards are refused. The identity names the game in `asked` and the cards
in `discard`; its card is the first own card and means nothing, and its target is
the viewer's own seat. Each game and discard is its own opportunity. Help, skip,
return, stale-command refusal and privacy are those above; the view holds the
twelve own cards and the public bidding. No catalogue observation names the
finding, so the observation step is omitted, and there is no played-trick
comparison. At Reizen and in card play the entry opens the default question;
every other kind, practice, training and open display stay unsupported at
Drücken. The practice offer after settlement is the `Druecken` family.

History format 31 adds the kind with its own summary
(`LearningHistory::live_discard_summary`, `LearningSummary::live_discard`) and
denominators; older files migrate unchanged and cannot contain the kind. egui
offers no entry.

It is checked in `live_abstich_tests.rs` (`live_discard_*`: hand-written answers
including a Bube-only discard and Grand, all 66 discards in every Farbspiel and
Grand against the shared function, help/skip/return/stale, hidden-deal
substitution, modes, persistence and migration), `crates/gui-godot/tests/adapter.rs`
(`live_discard_feedback_equals_discard_effect_for_every_game_type`) and
`godot/tests/interaction.gd` `live_discard_flow` (German and English;
screenshots: [German](screenshots/issue-677/live-discard-de.png),
[English](screenshots/issue-677/live-discard-en.png)).

## Looking back at the played trick (#558)

Live questions end at the answer. After a **settled, supported** question
(answered, observation step closed, not skipped, not unsupported), if the
learner then plays the named card, `Session::live_compare` offers an optional
look back once that trick is complete (`LiveCompareView`; Godot's "Compare
with the played trick" button, never forced). It states the question, the
learner's answer and its category, the evidence the question had, the trick as
played (seats and cards) and its winner, and whether what the question asked
about occurred: the named seat played a Trumpf (Abstich), took the trick from
the declarer (partner overtaking), the winner is the exact next leader (next
lead), a defender took the Null declarer's trick, the Null declarer stayed under a defender's card or a defender played a lower card of the led Null suit. If any other action is
played, nothing is offered; unsettled, skipped and unsupported questions,
practice, training, God Mode, open display and recordings never create one.

The text keeps the possible/certain evidence apart from the one observed
outcome: an outcome that did not occur does not refute a possibility, and one
that occurred does not prove it. It recommends no card. The view is built
from the question's stored permitted view and the human's public completed
trick only. It lives in memory, is read-only (`live_compare` never changes the
game, recording, scores, series or learning history), opening and closing it
is Godot UI state, and the next game, a new series or a confirmed history
reset discards it. Checked in `live_abstich_tests.rs` (every kind against
independently computed tricks, occurred and not occurred, withheld cases,
unchanged state), `crates/gui-godot/tests/adapter.rs` and `godot/tests/interaction.gd`
`compare_flow` (German and English). egui shows nothing.

## Observation step (#546)

In the Godot frontend (`Session::offer_live_observation_step`; egui and
sessions that do not switch it on never show it) an **unaided** answer to
a question with an accepted set is followed, before feedback, by the optional
step of
[#534](practice-catalogue.md#observation-step-534): which observation
supported the answer. Options and the accepted set are the shared
`PracticePosition::accepted_observations` of the question's permitted view
(never a hidden card). The step is omitted when the candidate is unsupported,
the evidence names nothing or the answer was assisted.

The answer is stored and scored first and is never changed by the step;
`LiveAbstichAction::Observe` is accepted only in the open step and is refused
as stale otherwise. While the step is open the evidence and the answer's
category stay hidden. Skip records an explicit skip of the step only. Help
reveals the feedback and marks only the response assisted (the answer stays
unaided). Return preserves the open step, and advancing the decision
invalidates its commands like every other live command.

Each response is a `live_observations` entry of the history (format 10, also
for the next-lead kind since format 11:
attempt, question identity, choice or skip, whether it matched, assisted).
Loading recomputes the accepted set from the stored provenance and rejects a
response without its stored unaided answer or with a mismatching flag.
Formats up to 9 migrate unchanged and hold no responses; reset clears them.
The overview counts them per question kind
(`LearningSummary::live_observation_responses` and
`overtake_observation_responses` and `next_lead_observation_responses`: recorded, named, named by the analysis,
without help, skipped), separate from the catalogue counts and from the
answer categories. Counts only; no percentage, mastery or efficacy claim.

The three Trumpf-bound questions (#690: higher Trumpf, opposing Trumpf after a
Trumpf lead, Trumpf range) use their rows of the
[observation table](practice-catalogue.md#observation-step-534). Their
responses are counted per kind
(`LearningSummary::trumpf_standing_observation_responses`,
`trumpf_left_observation_responses`, `trumpf_range_observation_responses`) and
listed in their own overview lines; no new history format. They are checked in
`crates/gui-godot/tests/adapter.rs` (`assert_live_observation_step`) and
`godot/tests/interaction.gd` `live_step` (German and English; screenshots:
higher Trumpf [German](screenshots/pr-690/trumpf-standing-step-de.png),
[English](screenshots/pr-690/trumpf-standing-step-en.png); opposing Trumpf
[German](screenshots/pr-690/trumpf-step-de.png),
[English](screenshots/pr-690/trumpf-step-en.png); range
[German](screenshots/pr-690/trumpf-range-step-de.png),
[English](screenshots/pr-690/trumpf-range-step-en.png)).

The three suit-reading questions (#691: follow suit, public reading, last-trick
news) work the same way. Their responses are counted per kind
(`LearningSummary::follow_suit_observation_responses`,
`public_reading_observation_responses`, `trick_news_observation_responses`) and
listed in their own overview lines; no new history format. They are checked in
`crates/gui-godot/tests/adapter.rs` (`assert_live_observation_step`) and the
`follow_suit_flow`, `public_reading_flow` and `trick_news_flow` of
`godot/tests/interaction.gd` (German and English; screenshots: follow suit
[German](screenshots/pr-691/follow-suit-step-de.png),
[English](screenshots/pr-691/follow-suit-step-en.png); public reading
[German](screenshots/pr-691/public-reading-step-de.png),
[English](screenshots/pr-691/public-reading-step-en.png); last trick
[German](screenshots/pr-691/trick-news-step-de.png),
[English](screenshots/pr-691/trick-news-step-en.png)).

The two Augen questions (#693: Augen balance, Augen target) use their rows of
the same table. While the step is open the count, the bound and the answer's
category stay hidden; the options are cards and fixed kinds and carry no Augen
total, so completed-trick Augen the table conceals stay concealed. Their
responses are counted per kind
(`LearningSummary::augen_balance_observation_responses`,
`augen_target_observation_responses`) and listed in their own overview lines; no
new history format. They are checked in `crates/gui-godot/tests/adapter.rs`
(`assert_augen_observation_step`) and `godot/tests/interaction.gd` `augen_step`
(German and English; screenshots: balance
[German](screenshots/pr-693/augen-balance-step-de.png),
[English](screenshots/pr-693/augen-balance-step-en.png); target
[German](screenshots/pr-693/augen-target-step-de.png),
[English](screenshots/pr-693/augen-target-step-en.png); own Skat options in a
catalogue case [German](screenshots/pr-693/augen-balance-skat-step-de.png),
[English](screenshots/pr-693/augen-balance-skat-step-en.png)).

The three beat-or-hold questions (#692: declarer trick safety, partner lead,
Null suit exposure) use their rows of the same table, with the same Skip, Help
and assistance rules. Their responses are counted per kind
(`LearningSummary::trick_safety_observation_responses`,
`partner_lead_observation_responses`, `null_exposure_observation_responses`)
and listed in their own overview lines; no new history format. They are checked
in `crates/gui-godot/tests/adapter.rs` (`assert_live_observation_step`) and
`godot/tests/interaction.gd` `live_step` (German and English; screenshots:
trick safety [German](screenshots/pr-692/trick-safety-step-de.png),
[English](screenshots/pr-692/trick-safety-step-en.png), options
[German](screenshots/pr-692/trick-safety-options-de.png),
[English](screenshots/pr-692/trick-safety-options-en.png); partner lead
[German](screenshots/pr-692/partner-lead-step-de.png),
[English](screenshots/pr-692/partner-lead-step-en.png), options
[German](screenshots/pr-692/partner-lead-options-de.png),
[English](screenshots/pr-692/partner-lead-options-en.png); Null suit exposure
[German](screenshots/pr-692/null-exposure-step-de.png),
[English](screenshots/pr-692/null-exposure-step-en.png)).

## Practising from a settled question (#547)

Once a question is settled (answer or skip recorded and, where offered, the
observation step closed, so `LiveAbstichView::response` is shown) the Godot
dialogue offers "Practise this theme" for the matching catalogue family: side-card
vulnerability for the Abstich question, partner overtaking for the partner
question (`LiveAbstichView::practice_family`). It is withheld before
settlement, without a selection and for unsupported candidates. The button
starts the same catalogue session as the menu (same entry, existing assistance
choice and exposure record,
[practice catalogue](practice-catalogue.md#starting-from-a-settled-live-question));
no card, seat or evidence of the live position is passed. Closing returns to
the unchanged game, recording, scores and question state. No efficacy claim.

## Durable observations

History format 11 adds the next-lead `kind` and its answer: its observations
persist in the same list with their own summary
(`LearningHistory::live_next_lead_summary`, version 1; `LearningSummary::live_next_lead`,
unaided then assisted, with `MechanismCounts::incorrect`) and denominators,
never mixed into the other kinds. Older files migrate unchanged and cannot
contain the kind; stored Abstich entries at what is now a next-lead position
keep their meaning. Godot shows one overview line per row without percentages.

History format 6 adds `live_abstich` entries to the existing single file; format 9
adds the question `kind` (absent means Abstich) so partner-overtake observations
persist in the same list with their own summary
(`LearningHistory::live_overtake_summary`, version 1) and denominators, never
mixed into the Abstich counts. Formats 6–8 cannot contain it and an overtake kind
in them is refused; earlier unsupported Abstich selections at what is now an
overtake position keep their meaning. Formats
1–5 migrate losslessly with their event order and existing fields preserved.
Each opportunity uses the store's nonreused `AttemptId`, session lineage,
game/action boundary, chosen card, target (or unsupported), Abstich type and
question/evidence version 1 (Abstich) or 2 (proven absence). Different candidates are hypothetical questions at
one decision, not extra decisions. Restart/reset never reuses an attempt ID.
History completeness makes no novelty claim here.

One bounded frozen permitted `PlayerView` per candidate supplies provenance;
there are no other hands, full deal, seed or privileged recording. Version 1 entries (including earlier unsupported ones) keep their meaning and
load unchanged; version 2 is used only for proven absence, so history format 6
needs no migration. Expected
answers are not stored: new provenance and file loads recompute the shared
result, verify the target/version and reject inconsistent evidence. Monotone
updates cannot replace provenance, erase help, change a settled answer or add
repeated presentations. The same retention/file bounds, atomic save, confirmed
reset and damaged-file preservation/recovery apply. Confirmed reset also clears
in-memory questions in the active and parked series, so reopening cannot
resurrect an old answer; a new presentation starts unanswered. Immutable provenance is
validated on recording/load; cached evidence and summaries avoid per-frame
analysis. A session retains at most ten candidates for its current decision.

The separate DE/EN overview reports presented, answered, supported scored,
correct, overstated, denied, understated, skipped, unanswered and unsupported,
split by sticky assistance. Its source is the permitted view/shared analysis,
context ordinary closed series, question/evidence v1/v2. Counts are deliberately
entered **and selected for positive risk or provable absence**: they cannot estimate risk or error
prevalence in ordinary play. Unsupported selections, sparse/missing histories,
expected absence and false presence have explicit limitations. No percentage,
trend, window, strategic error classification or learning-effect claim is made.

## Verification

Who leads next is checked in `live_abstich_tests.rs`: a Hinterhand fixture
(Kreuz Hand, SK led, D7 played) with exact seats and positions, answer/help/skip/return/stale
commands, ineligible modes and the last trick as unsupported, 150 seeded
random Farbspiel and Grand positions against the trick winner computed by
core's `beats`, and persistence, own denominators, tampering and format
migration. `crates/gui-godot/tests/adapter.rs` sends the wire answer and checks
the hidden seats; `godot/tests/interaction.gd` answers it in German and English (screenshots: [German](screenshots/pr-556/next-lead-step-de.png), [English](screenshots/pr-556/next-lead-step-en.png)).

`crates/skat-app/src/live_abstich_tests.rs` extends the independent legal fixtures
in `crates/skat-analysis/tests/mechanisms.rs` through actual Session commands:
Herz Hand CA Possible (MH, never Trumpf-void HH); Kreuz pickup/HT DA/SA Certain;
Kreuz Hand with C8 C7 in unknown Skat/SA Possible; pickup/discard C8 C7 and HA
with forced Herz following unsupported. Expected categories are fixed explicitly,
not obtained from the classifier. Compatible hidden-deal substitution preserves
the prompt/evidence/category. Proven absence is checked in the same file: exhaustive random endgames compare
`absence` with enumeration of every compatible distribution (Farbspiel and Grand,
declarer and defender, both outcomes seen in each), plus a pickup/discard
fixture with all Trumpf accounted for, a counting proof with unseen Trumpf, and
a near miss with a single unseen Trumpf that stays Possible. Tests cover idempotence, sticky help, skipped and
unanswered observations, stale/invalid commands, modes, immutable provenance,
roundtrip, old formats and reset identity. Existing history IO tests cover atomic
writes and corrupt-file recovery.

Partner overtaking is checked in the same file: a Mittelhand fixture
(Kreuz Hand, SK led) with Certain evidence, answer/help/skip/return/stale commands, an
unbeatable SA lead and the ineligible modes as unsupported, random legal Farbspiel and Grand
positions against enumeration of every compatible distribution (Possible,
Certain and unsupported all seen), and persistence with its own denominators,
reopen, and format-8/legacy-file migration. `godot/tests/interaction.gd` also
answers the overtake question in German and English, including the observation step (screenshots: [Abstich DE](screenshots/pr-546/abstich-step-de.png), [EN](screenshots/pr-546/abstich-step-en.png), [overtake DE](screenshots/pr-546/overtake-step-de.png), [EN](screenshots/pr-546/overtake-step-en.png)).

The real widget flow in `crates/gui-egui/tests/live_abstich.rs` covers both
languages, candidates, answer/help/skip/unsupported/return, unchanged recording,
persisted restart and minimum window size. Godot (`godot/tests/interaction.gd`) checks the new category text in German and English. `screenshots` includes the
`live-abstich-{entry,candidate,answer,help,skip,unsupported,return,overview}-{de,en}`
scenarios and narrow answer views. These are technical checks, never learner
research or a release campaign.

## Question from a replayed decision (#576)

In the Godot recording window a recorded own card decision that supports an
existing live kind (Abstich, partner overtaking, next lead, Null overtaking)
offers that question on request. `ReplayCoach` builds it from the historical
permitted view alone (`replay_coach.rs`, `live_abstich.rs::replay_question`)
with the recorded card; bidding, Skat, forced, Ouvert and every other
unsupported decision offer nothing. Evidence and settlement are the live
ones (`LiveEvidence`, `MechanismResponse`) and stay withheld until an answer,
help or skip. The answer is neither stored in the learning history nor counted
in any denominator, because the learner may already know the outcome; the
window says so. Opening, skipping, closing and selecting another decision
leave the recording, the live series and the scores unchanged. Hidden-deal
changes with the same view change nothing, and open-display and God Mode
recordings use the same closed view. Tests: `crates/skat-app/tests/replay_question.rs`,
`replay_coach.rs` (hidden-deal substitution), `crates/gui-godot/tests/adapter.rs`
and `godot/tests/replay_question.gd` (German and English).

## What do the public cards prove? (#669)

A further question (`LiveKind::PublicReading`) is asked of the human before a
lead after at least one completed trick of a non-Ouvert Farbspiel or Grand: for
a side suit and a seat the learner names (the own seat included), can that seat
still follow - possible, certain or absent - judged from what all three seats
see? Entry is `Command::StartLivePublicReading` beside the other entries, so the
learner chooses; `Command::SelectLivePublicReading(boundary, suit, seat)` names
the question. Help, skip, return, stale-command refusal and privacy are those
above. The answer is scored against
`skat_analysis::public_reading::public_following`; the revealed evidence is the
unplayed cards of the suit, every seat's public status and the seats
`sharpened_by_own_cards` settles further. No card is recommended. The shared
analysis refuses a card on the table, so there is no question later in a trick;
Null, Ouvert, the Trumpf suit, the first trick and other modes are unsupported.
No card is named, so there is no look back at the played trick. The practice
offer after settlement is the `PublicReading` family. The
[observation step](#observation-step-546) follows an unaided answer (#691).

The stored identity card is the Sieben of the suit (a marker, never played) and
`opponent` is the named seat; each suit and seat is its own question. History
format 22 adds the kind with its own denominators
(`LearningHistory::live_public_reading_summary`,
`LearningSummary::live_public_reading`); older files migrate unchanged and
cannot contain it. Godot shows one overview line per row without percentages;
egui offers no entry.

It is checked in `live_abstich_tests.rs` (help/skip/return/stale and
unsupported modes, hidden-deal substitution, persistence and migration, and
random Farbspiel and Grand positions against the enumeration of every
compatible distribution), in `crates/gui-godot/tests/adapter.rs` and in
`godot/tests/interaction.gd` `public_reading_flow` (German and English).
