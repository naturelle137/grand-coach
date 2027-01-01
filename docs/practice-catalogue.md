# Varied practice catalogue and focus sessions (#50)

**Learner view (#776, [D-83](decisions.md)).**
The training window lists six card-play themes under "Kartenspiel"
([theme drills](#card-play-theme-drills-776)) and five themes before the first
card under "Vor dem Spiel" ([pre-play drills](#pre-play-theme-drills-797)); a
chosen drill is played [on the felt](#drills-on-the-felt-870-871). The counting and mechanism
families described below remain as developer material: their buttons appear
only with the developer option; their cases, tests and the reserved validation
kit are unchanged.

`skat_app::practice_catalogue` is the unchanged source for catalogue mode in
`TrainingSession`. The session uses the existing reconstruction and shared
analysis; it adds no strategic evaluator.
All cases are revision 1, closed Hand games: no Ouvert, no known Skat.
The seed completes an explicitly anchored deal, not `Deal::from_seed(seed)`
alone. Core validates that deal and every bidding/Hand/announcement/play
in the prefix; only the historical acting `PlayerView` leaves reconstruction.
This follows `TrainingFixture::view` through `Game::apply`; it does not
broaden the recording format's seed/deal identity check to accept anchored deals.

## Independent reference specification

These expectations define the cases before assertions against shared analysis.
V/M/H mean Vorhand/Mittelhand/Hinterhand; A/10/K/Q/J/9/8/7 name ranks.
All claims below are exact facts or conditional feasibility deductions, never
model estimates or best-move judgements. Rule basis is the ISkO, with the [core interpretations](decisions.md#d-28-rule-interpretations-in-skat-core)
and `skat-core` follow/ranking rules (serving the led class). Buben are Trumpf in
Farbspiel/Grand; in Null they belong to their printed suit.

| Stable ID | Seed | Role / game / acting seat | Independent answer and reason |
| --- | --- | --- | --- |
| `remaining-trumpf.intro` | 501 | Declarer / Karo / V | 5 outside: 11 total minus own Karo 7/8/9/10/A and Kreuz J (6); no played Trumpf. |
| `remaining-trumpf.changed` | 502 | Defender / Grand / M | 1 outside: 4 minus own Kreuz/Pik J (2), minus led Herz J (1). Unknown Skat is included, no holder assigned. |
| `remaining-trumpf.boundary` | 503 | Defender / Grand / H | 0 outside: all four Buben in own hand, even though a side suit is on the table. |
| `proven-void.intro` | 504 | Defender / Herz / H | 1 other seat proven Kreuz-void: V leads Kreuz A, M plays Kreuz J (Trumpf). A printed Kreuz does not serve Kreuz here. |
| `proven-void.changed` | 505 | Declarer / Grand / H | 1 other seat proven Trumpf-void: V leads Kreuz J, M plays Herz A. H has not played; do not infer a second void. |
| `proven-void.boundary` | 506 | Defender / Null / H | 0 proven Kreuz-void: V leads Kreuz 9, M serves Kreuz J. A Bube serves its printed suit here. |
| `side-card.intro` | 507 | Declarer / Herz / V | Leading own Kreuz A allows possible Abstich by M and H. Own hand contains all seven non-Bube Kreuz, so no unseen Kreuz; unseen Trumpf can be assigned to either later defender, but need not be. |
| `side-card.changed` | 508 | Defender / Grand / M | After V's Pik 7, own Pik A allows possible Abstich by declarer H. All six other non-Bube Pik are own; three unseen Buben need not belong to H. |
| `side-card.boundary` | 509 | Declarer / Null / V | Leading Kreuz A has no Abstich: Null has no Trumpf. This does not assert that the Ass is a good Null move. |
| `side-card.certain` | 521 | Declarer / Herz / V | Added later as the family's fourth case (changed role, after the original three). V leads Kreuz A at trick 3 after two Kreuz tricks served by all: V holds Kreuz A/10/K and all seven Pik; M and H played Kreuz 8/Q and 7/9. All Kreuz is seen and no Trumpf is, so the 18 unseen cards are 7 Karo plus the 11 Trumpf. Each later defender holds 8 of them, only 7 are not Trumpf, so each holds a Trumpf in every distribution: Abstich is **certain** for M and H. Counting, not inference about who holds what. Nearby counterexamples: V holding Herz 7 for Pik 7 leaves 8 non-Trumpf unseen, so only possible; leading a King is no supported side card, so absent. |
| `partner-overtaking.intro` | 510 | Defender / Herz / M | After declarer V's Kreuz 9, own Kreuz 7 leaves possible overtaking by H: unseen Kreuz A is higher, or H can hold no Kreuz and a Trumpf. Not certain. |
| `partner-overtaking.changed` | 511 | Defender / Grand / V | H wins the first Buben trick and leads Pik 10. Own Pik 7 leaves partner M a possible Pik A or Abstich with the unseen Karo J. Not certain. |
| `partner-overtaking.boundary` | 512 | Defender / Karo / M | Declarer V leads Kreuz J; own Pik J cannot enable overtaking. No card beats the highest Trumpf. A partner void alone would not change that. |

Two additional side-card positions follow the original three without changing their identities:

| Stable ID | Independent reference |
| --- | --- |
| `side-card.trumpf-risk` | Seed 521; Grand Hand, declarer V: V leads Kreuz 10, M discards Pik 7, H follows Kreuz 8; V wins. M is proven Kreuz-void. V holds three Buben and Kreuz A; the fourth Bube is unseen and may be held by M, so an Abstich is possible, not certain. |
| `side-card.trumpf-accounted` | Seed 522; same public trick and remaining hand except V holds the fourth Bube instead of Pik 8. All four Trumpf are accounted for; no opposing Abstich is possible. Unknown Skat remains unknown. |

Both deals replay through core. The question concerns the hypothetical Kreuz A, not a recommended or guaranteed move; all legal alternatives remain available. The unknown Bube in the first case is not assigned to a holder by the learner view.

Three transfer cases follow the existing ones of their families. Each is a
changed-role case in a Pik Farbspiel; no other case of its family uses Pik as
trump. Seeds 523-525, revision 1; existing IDs, seeds, revisions and answers
are unchanged.

| Stable ID | Seed | Independent reference |
| --- | --- | --- |
| `remaining-trumpf.transfer` | 523 | Defender H, Pik: V leads Pik 10, M plays Kreuz J (Trumpf). 11 Trumpf (7 Pik, 4 Buben) minus own Herz J and Pik 7/8 (3) minus the two played (2) = 6 outside; the unknown Skat is included, no holder assigned. |
| `proven-void.transfer` | 524 | Defender H, Pik, declarer M: V leads Karo A, M plays Pik 8 (Trumpf) and so cannot serve Karo: 1 proven Karo-void. V led and cannot be inferred void. |
| `partner-overtaking.transfer` | 525 | Defender M, Pik: V leads Karo 10; own Karo 7 (with 8/9/K/Q) is under it. Partner H may hold the unseen Karo A, or hold no Karo and a Trumpf: possible, not certain. |

A Pik-Farbspiel pair completes the side-Ass practice transfer: the Grand pair
above, now with another trump suit. Both are changed-role cases (seeds 532-533,
revision 1), appended after the earlier side-card cases. Declarer V leads the
Karo Ass at trick 4. The public tricks are identical: V Karo 10 / M Herz 7 / H
Karo 8 (M is proven Karo-void); V Kreuz J / M Pik 7 / H Pik 8; V Pik J / M Pik 9
/ H Pik Q. V's seven remaining cards are Karo A, Kreuz A, Herz J, Karo J, Pik A,
Pik 10 and one last card. Of the 11 Trumpf, four defender Trumpf (Pik 7/8/9/Q)
are on the table, as are V's two led Buben; V holds Herz J, Karo J, Pik A and
Pik 10 besides.

| Stable ID | Seed | Independent reference |
| --- | --- | --- |
| `side-card.transfer-risk` | 532 | V's last card is Kreuz K, so Pik K is the one unseen Trumpf (V holds 6 of the 11 Trumpf, 4 defender Trumpf were played: 10 seen). It may be in M's hand (M holds no Karo, so M could trump the Karo Ass), in H's or in the Skat. Abstich is **possible** for M, not certain. H cannot trump: H would need no Karo, but four Karo (7/9/Q/K) are unseen, M cannot hold them and the Skat takes only two. |
| `side-card.transfer-accounted` | 533 | V's last card is Pik K, so all 11 Trumpf are seen (V 7 including Pik K, defenders 4); the unknown Skat cannot hold one. No opposing Abstich is possible: **absent**, proven by `mechanism::absence` (empty mechanism list plus proof), never by the empty list alone. |

The only difference between the two deals is V's Pik K / Kreuz K. The tests
enumerate every compatible hidden distribution (M without Karo; 792 x 36 splits
of the 16 unseen cards between M, H and the Skat). Each replays through core to
the identical view of V, so prompt and feedback cannot differ between them, and
core's legal continuations give Abstich in some but not all distributions
(`transfer-risk`) or in none (`transfer-accounted`).
The observation step is offered for both: Karo 10, Karo 8 and Herz 7 (the void
proof), the six Trumpf on the table, own hand, Trumpf count and seat order. They
follow from the same derivation for the possible and the proven absence, so the
step is not omitted; stored answers keep their meaning and the history format is
unchanged.

Two pre-play families follow, each with intro, changed and boundary cases
(seeds 526-531, revision 1). Positions are the permitted pre-play view of one
seat: no card is played, only its ten cards are known, the Skat stays unknown.
No bid or game is recommended. Hand structure asks the exact own Trumpf count or
Spitzen count of a named game, the latter from the top of its Trumpf order:
"mit" counts the unbroken run held, "ohne" the unbroken run missing, and a later
Bube never counts after a gap (ISkO 2.4). Game value asks the lowest value of a
Hand contract of a named game (Hand, or Hand Ouvert with Schneider and Schwarz
announced) that reaches the declarer's bid with every Skat, i.e. the lowest
range minimum of the contracts that reach it. Values follow ISkO 5.1: base
value (Karo 9, Grand 24) times (Spitzen + 1 + Hand 1 [+ Schneider 2, Schwarz 2,
Ouvert 1 for Hand Ouvert]); Null is fixed at 35 (Hand) and 59 (Hand Ouvert).
Schneider and Schwarz made during play are not included.
The question names these two contracts: Hand with only Schneider or Schwarz
announced is also a Hand contract and is not compared (in `game-value.changed`
Hand with Schneider announced guarantees 45). The wording was narrowed to this
set (#688); deals, prefixes, scored answers and revisions are unchanged, so
stored answers are not rescored.

| Stable ID | Seed | Seat / position | Independent answer and reason |
| --- | --- | --- | --- |
| `hand-structure.intro` | 526 | M, bidding open | Trumpf in Herz: 6. Kreuz Bube, Herz Bube, Herz A/10/K/7 (the other four cards are Kreuz A/10, Pik 9, Karo 8). |
| `hand-structure.changed` | 527 | V, answering M's 18 | Spitzen in Karo: mit 2. Kreuz and Pik Bube held, Herz Bube missing ends the run. |
| `hand-structure.boundary` | 528 | H, M passed | Spitzen in Grand: ohne 1. Pik, Herz and Karo Bube held, but Kreuz Bube missing: the run missing is 1, later Buben do not count as "mit 3". |
| `game-value.intro` | 529 | V declarer, Karo Hand, bid 18 | 36: mit 2, Karo 9 × (2 + 1 + 1). Hand Ouvert 81 also reaches, but is not the lowest. |
| `game-value.changed` | 530 | M declarer, Karo Hand, bid 30 | 72: mit 1; Hand 9 × (1 + 2) = 27 is below 30 and an unseen Pik Bube raises it only with some Skats (not reached for every Skat); Hand Ouvert 9 × (1 + 7) = 72. |
| `game-value.boundary` | 531 | H declarer, Null Hand, bid 36 | 59: Null Hand is fixed at 35 whatever the cards, below 36; Null Hand Ouvert 59. |

Two changed-role transfer cases follow the other cases of these families (seeds
546-547, revision 1): each asks in a Pik Farbspiel, a trump suit no other case
of its family uses, so practice ends with a fresh deal in another trump suit.
Existing IDs, seeds, revisions and answers are unchanged; no bid or contract is
recommended.

| Stable ID | Seed | Seat / position | Independent answer and reason |
| --- | --- | --- | --- |
| `hand-structure.transfer` | 546 | H, M bid 20, V passed | Spitzen in Pik: ohne 2. Only the Herz Bube is held, Kreuz and Pik Bube are missing: the run missing from the top is 2 (ISkO 2.4); the Herz Bube after the gap does not count as "mit". |
| `game-value.transfer` | 547 | H declarer, Pik Hand, bid 30 | 33: ohne 1 (Pik Bube held, Kreuz Bube missing), Pik 11 × (1 + 1 + 1) = 33 ≥ 30. Hand Ouvert 11 × (1 + 7) = 88 also reaches, but is not the lowest. |

The ohne 1 holds for the worst Skat, the one without the Kreuz Bube; a Skat with
it only raises the value (mit 2: 11 × 4 = 44). The test enumerates all
C(22, 2) = 231 possible Skats and finds a Hand value of at least 33 in each, 33
being the minimum, so the answer is the same for every Skat. The generic
hidden-deal test replays alternate hidden hands and Skats that complete the same
anchors: the view, prompt and feedback are identical.

A seventh family, next lead, asks the seat order of a defender who plays the
last card of a trick (seeds 534-537, revision 1). All four cases are trick 1,
V leading, H acting as defender; every played card follows the led class, so it
is legal whatever the unanchored hands hold. For a named legal hypothetical
card the learner names which seat leads the next trick and at which position
(first, second, third) the declarer then plays. Both follow exactly from the
two table cards, that card and the seat order (the winner leads; the declarer's
position counts from the winner). `skat_analysis::mechanism::next_lead` computes
it from the view alone; the typed answer is `FocusAnswer::NextLead` (leader seat
and position 1-3), a separate shape an old build refuses.

| Stable ID | Seed | Role / game / position | Independent answer and reason |
| --- | --- | --- | --- |
| `next-lead.intro` | 534 | Introduction / Herz / declarer M | V (partner) leads Karo A, M Karo 7, own Karo 9: V wins and leads; order V, M, H, so the declarer M plays **second**: the partner leads through the declarer. |
| `next-lead.changed` | 535 | Changed / Grand / declarer V | V leads Pik 10, partner M Pik A, own Pik 8: M wins and leads; order M, H, V, so the declarer V plays **third**. Same seat H, but the partner no longer leads through the declarer. |
| `next-lead.boundary` | 536 | Boundary / Grand / declarer M | V leads Herz 9, M Herz 7, own Herz 10 beats both: H keeps the lead and cannot give it up with this card (Herz 8 would give it to V); order H, V, M, so the declarer M plays **third**. |
| `next-lead.transfer` | 537 | Changed / Pik / declarer M | V leads Karo 10, M (anchored Karo-void) trumps with Pik 7, own Karo 8: M wins and leads, so the declarer plays **first**. |

The feedback states these seats only; it does not call giving up or taking
the lead better, and every legal card stays valid. The tests check the four
references by hand, replay 300 alternate deals that complete the same anchors
through core (identical view of H; core's own trick winner leads next) and
require different positions for all four cases. The hidden hands cannot change
the answer because the trick is complete after the named card. The observation
step is offered: the two table cards and the seat order name the winner; the
own hand and Trumpf count do not. Stored answers and history formats are
unchanged.

An eighth family, Null overtaking, asks the Null declarer (seeds 538-541,
revision 1, Hand games, so the Skat stays unknown) whether a defender playing
later in the trick can still take it from the named legal card, which wins
the trick so far: **possible** (some distributions of the hidden cards let a
later defender hold a higher card of the led suit), **certain** (every one
does) or **absent** (none does). In Null the suit order is 7 8 9 10 Bube Dame
König Ass, the Bube belongs to its suit, and a defender who holds no card of
the led suit must discard and cannot win. `skat_analysis::mechanism::null_overtake`
computes it from the view alone; the answer reuses the shapes `Possible`,
`Certain` and `Absent`, so stored answers need no migration. The feedback
reports this ability only: not whether a defender will take the trick and not
which card is best.

| Stable ID | Seed | Role / position | Independent answer and reason |
| --- | --- | --- | --- |
| `null-overtaking.intro` | 538 | Introduction / declarer M, second seat | V leads Karo 7, M plays Karo 9 holding Karo Dame. Unseen higher Karo: 10, Bube, König, Ass. H may hold some (**possible**) but all four can sit with V (nine cards) or in the Skat, so not certain. |
| `null-overtaking.changed` | 539 | Changed / declarer V, first seat | V leads Pik 8 holding Pik 7. Six higher Pik (9, 10, Bube, Dame, König, Ass) are unseen; the Skat holds at most two, so at least four lie with M and H: a later defender can take it in every distribution (**certain**). |
| `null-overtaking.boundary` | 540 | Boundary / declarer M, second seat | V leads Herz 8, M plays the low Herz 10 holding Dame, König and Ass. Only the Bube is higher in Null; the Zehn is no top card. H may hold it or not (**possible**). |
| `null-overtaking.transfer` | 541 | Changed / declarer V, second seat | Trick 1: V leads Kreuz 7, M discards Pik 9 (M is proven void in Kreuz), H wins with Kreuz 8 and leads Kreuz 9. V plays the Bube (or Zehn) second. Dame, König and Ass are unseen, but the only later defender is M, who cannot hold a Kreuz: **absent**. |

The tests check the four answers by hand, enumerate every compatible placement
of the led suit's unseen cards over both defenders and the Skat (respecting
the published void and hand sizes) and require the enumeration to give the same
answer, then replay 300 alternate hidden deals that complete the same anchors:
the view, prompt, feedback and accepted observations are identical, and the
real hands show a taker in every deal (certain), in no deal (absent) or in
some (possible). The observation step is offered: the accepted set is the seat
order, the led suit's table cards, the own hand and the void-proving cards,
which is what bounds the unseen cards. No efficacy claim is made.

A ninth family, Drücken (seeds 542-545, revision 1), starts at the declarer's
twelve cards after picking up the Skat, with a named legal discard of two cards
and a named Farbspiel or Grand. It asks one exact count per case:

- **Augen** the two cards put into the Skat are worth (7, 8, 9: 0; Zehn 10,
  Bube 2, Dame 3, König 4, Ass 11). They count for the declarer whatever the
  card play does (ISkO 5.7); the question says nothing about the contract.
- **Side suits left without a card**: the suits of the named game other than
  its Trumpf suit (all four in Grand) in which none of the ten remaining cards
  is a non-Bube card of that suit. Buben are Trumpf and so are the cards of the
  named Trumpf suit, so a Bube neither fills nor opens a side suit.

`skat_analysis::preplay::discard_effect` computes both from the view alone; the
answer reuses `FocusAnswer::Count`, so stored histories need no migration. The
feedback reports these two facts only: no discard and no game is recommended,
every other legal discard stays valid, and no contract is chosen. The Skat
cards are anchored in the definition (the declarer sees them), the other two
hands come from the seed and never enter the view.

| Stable ID | Seed | Role / game / acting seat | Independent answer and reason |
| --- | --- | --- | --- |
| `druecken.intro` | 542 | Introduction / Herz / V, Augen | Discard Karo 10 and Pik König: 10 + 4 = **14** Augen. |
| `druecken.changed` | 543 | Changed / Herz / M, side suits | Discard Karo 8 and Karo König from a hand with Karo only these two. Kreuz keeps Ass and Zehn, Pik keeps Ass and Neun; only Karo is left without a card: **1**. |
| `druecken.boundary` | 544 | Boundary / Herz / V, side suits | Discard Kreuz 8 and the Trumpf Herz 7. Kreuz keeps only the Bube, a Trumpf, so Kreuz has no side card: **1**. Herz is the Trumpf suit, so the discarded Herz 7 opens nothing; Pik (Ass, Zehn) and Karo (Ass, Acht) keep cards. |
| `druecken.transfer` | 545 | Changed / Grand / H, Augen | Discard Karo 10 and Karo Dame: 10 + 3 = **13** Augen, another game and seat. |

The tests check the four answers by hand, check `discard_effect` against
hand-derived discards (Bube, Trumpf suit, Null and non-discard refusals), and
replay 300 alternate hidden deals that complete the same anchors: the view,
prompt and feedback are identical and, after applying the discard through core,
the real Skat's Augen and the side suits without a card are counted from the
real hands and equal the hand-written answers. The observation step is omitted:
the named cards and the own twelve are the whole question, so no accepted set
follows from the evidence.

A tenth family, Augen balance (seeds 548-551, revision 1), starts at the last
seat of a trick in a non-Ouvert Farbspiel or Grand, with a named legal card. It
asks one exact count per case: the Augen a side still lacks after that card
completes the trick, to **61** for the declarer or to **60** or **31** for the
defenders. Counted are the Augen of the completed earlier tricks, of this trick
(won by the highest card; Augen: 7, 8, 9: 0; Zehn 10, Bube 2, Dame 3, König 4,
Ass 11) and, for the declarer, the own discarded Skat. The unknown Skat is not
counted for a defender, who does not know it; a declarer in a Hand game has no
known Skat, so that count is not exact and is not asked.

`skat_analysis::mechanism::augen_balance` computes the balance from the view
alone; the answer reuses `FocusAnswer::Count`, so stored histories need no
migration and reopen unchanged. The feedback reports the balance only: no card
is recommended, every other legal card stays valid and nothing is said about
later tricks.

| Stable ID | Seed | Role / game / acting seat | Independent answer and reason |
| --- | --- | --- | --- |
| `augen-balance.intro` | 548 | Introduction / Herz, V declarer, H defender; to 31 | V leads Kreuz 10, M plays the Ass, H trumps with Herz 7: 10 + 11 + 0 = 21 for the defenders, 31 − 21 = **10**. |
| `augen-balance.changed` | 549 | Changed / Grand, H declarer; to 61 | Discarded Karo 10 and Dame: 13. V leads Pik 7, M plays Pik 9, H wins with the Pik Ass (11): 13 + 11 = 24, 61 − 24 = **37**. |
| `augen-balance.boundary` | 550 | Boundary / Herz, V declarer, M defender; to 60 | H wins three tricks (Karo 0 + 10 + 11, Kreuz 11 + 0 + 10, Pik 11 + 4 + 3): 21 + 21 + 18 = 60 with M's Pik Dame. The defenders have exactly 60, so nothing is missing: **0**; the declarer cannot reach 61. |
| `augen-balance.transfer` | 551 | Changed / Pik, H declarer; to 61 | Another Trumpf suit, same role as the changed case with the trick lost. Discarded Herz 10 and Kreuz König: 14. V leads the Kreuz Ass, M plays Kreuz 10, H (void in Kreuz) throws Karo 8: the defenders take the 21, so the declarer stays at 14 and 61 − 14 = **47**. |

The tests check the four answers by hand and replay 300 alternate hidden deals
that complete the same anchors: the view, prompt and feedback are identical
and, after applying the card through core, the real tricks (and the real
Skat) give the same hand-written numbers. They also check that the declarer's
count of a Hand game is not offered and that non-legal cards have no balance.
The [observation step](#observation-step-534) is offered (#693). No efficacy
claim is made.

An eleventh family, higher Trumpf still out (seeds 552-555, revision 1), has
the declarer lead and name one own Trumpf. It asks one exact count per case:
how many Trumpf above that card can still be in the hands of the other two
players, from `skat_analysis::trump_standing::outstanding_higher_trump`. Higher
is in the Bube and suit order (Buben Kreuz, Pik, Herz, Karo, then in Farbspiel
the trump suit Ass, 10, König, Dame, 9, 8, 7). Unseen are the higher Trumpf that
are neither in the own hand nor in a played trick nor in the own known Skat.
With a known Skat they all lie in the two other hands. In a Hand game they may
also lie in the unknown Skat: the count asked is the most that can be in the
hands (the largest of the compatible distributions), and the feedback also
names the fewest. The answer reuses `FocusAnswer::Count`, so stored histories
need no migration and reopen unchanged. The feedback reports this evidence
only: no card is recommended and every other legal card stays valid.

| Stable ID | Seed | Role / game / acting seat | Independent answer and reason |
| --- | --- | --- | --- |
| `trumpf-standing.intro` | 552 | Introduction / Grand, V declarer, Skat known; Herz Bube | Unseen above the Herz Bube: Kreuz and Pik Bube. The Skat (Kreuz 7, Pik 7) is known, so both lie in the other hands: **2**. |
| `trumpf-standing.changed` | 553 | Changed / Herz, V declarer, Skat known; Herz 10 | V won the first trick with the Kreuz Bube over the Karo and Pik Bube. Above the Herz 10: Herz Ass (own), the four Buben (three played); only the Herz Bube is unseen: **1**. |
| `trumpf-standing.boundary` | 554 | Boundary / Grand Hand game, V declarer; Pik Bube | Only the Kreuz Bube is above, and it may lie in the unknown Skat: at most **1** in the other hands, at least 0. |
| `trumpf-standing.transfer` | 555 | Changed / Pik, H declarer, Skat known; Pik 10 | Another Trumpf suit and another seat. H won the first trick with Pik 9 and leads. Above the Pik 10: Pik Ass and Kreuz Bube (own), the Pik, Herz and Karo Bube unseen: **3**. |

The tests check the four answers by hand and replay 300 alternate hidden deals
that complete the same anchors: the view, prompt and feedback are identical
and the number of higher Trumpf in the real other two hands, counted from the
hands with the played cards removed, never leaves the hand-written range and
reaches both ends of it (0 and 1 in the boundary case, a single value in the
others). Non-Trumpf cards and non-card actions have no standing. The
[observation step](#observation-step-534) is offered: the Trumpf count, the own
hand and the played Trumpf. No efficacy claim is made.

A twelfth family, opposing Trumpf (seeds 556-559, revision 1), is the
declarer's view before a named Trumpf lead in a non-Ouvert Farbspiel or Grand
(`skat_analysis::mechanism::trumpf_left`). Every case is a Hand game of V who
won the first four tricks and leads the fifth with six cards; the Skat stays
unknown. It asks one exact count per case: the **fewest** or the **most**
opposing Trumpf that can remain in the two defenders' hands once both have
answered the lead. A defender holding Trumpf must follow with exactly one, one
holding none plays none, so the bound does not depend on the cards they pick;
every distribution that fits hand sizes, proven voids and the unknown Skat
counts. The named lead only leaves the declarer's hand. The answer reuses
`FocusAnswer::Count`, so stored histories reopen unchanged. The feedback
reports the two bounds and, when the maximum is 0, that none can remain; it
recommends no lead.

| Stable ID | Seed | Role / game | Independent answer and reason |
| --- | --- | --- | --- |
| `opposing-trumpf.intro` | 556 | Introduction / Herz; V leads Kreuz Bube; fewest | V holds five Trumpf (Kreuz and Pik Bube, Herz Ass, 10, König), so six are unseen (Herz and Karo Bube, Herz Dame, 9, 8, 7) among 14 unseen cards: M 6, H 6, Skat 2. The Skat holds at most two, so the defenders hold at least four; with 2 + 2 or 3 + 1 two remain after both follow: **2**. (The most is 5, one defender with all six.) |
| `opposing-trumpf.changed` | 557 | Changed / Grand; V leads Pik Bube; most | V led the Kreuz Bube in trick 1: M played Karo 7, so M has no Bube, and H followed with the Karo Bube. V holds the Pik Bube, so only the Herz Bube is unseen, with H or in the Skat; H would play it: **0** remain, in every distribution (the fewest is 0 too). |
| `opposing-trumpf.boundary` | 558 | Boundary / Pik; V leads Pik 9; most | M did not follow V's Pik Ass and 10 and so has no Trumpf. V holds seven of the eleven Trumpf, H played Pik 8 and 7, so only the Herz and Karo Bube are unseen. Both with H: H plays one, **1** remains. One or both in the Skat: none remains (fewest 0). The unknown Skat alone decides whether a Trumpf remains. |
| `opposing-trumpf.transfer` | 559 | Changed / Karo (not used elsewhere in the family); V leads Karo König; fewest | H did not follow Karo Ass, so H has no Trumpf. Five Trumpf are unseen (Herz and Karo Bube, Karo Dame, 9, 8); the Skat holds at most two, so M holds at least three, plays one: at least **2** remain (the most is 4). |

The tests check the four pairs of bounds by hand, enumerate every distribution
of the 14 unseen cards over M (6), H (6) and the Skat (2) that respects the
proven voids, and replay 300 alternate hidden deals that complete the same
anchors: view, prompt and feedback are identical. The
[observation step](#observation-step-534) is offered: the Trumpf count, the own
hand, the played Trumpf and the cards that prove a Trumpf void. No efficacy
claim is made.

A thirteenth family, Null defender (seeds 560-563, revision 1), is the role
change of the Null family: the acting seat is a defender of a non-Ouvert Null
Hand game who plays before the declarer
(`skat_analysis::mechanism::null_stay_under`; H is the declarer in every case,
the Skat stays unknown). It asks whether the declarer can still **stay under**,
that is play a legal card that does not take the trick: **possible** (in some
distribution that fits the view), **certain** (in every one) or **absent** (in
none). In Null the declarer must follow suit, so only the led suit's cards
matter: with no card of it, or with one that does not beat the best card on
the table, the declarer stays under. The answer reuses the Possible / Certain /
Absent `FocusAnswer`, so stored histories reopen unchanged. The feedback
reports the ability only: no card is recommended and every other legal card
stays valid.

| Stable ID | Seed | Role / position | Independent answer and reason |
| --- | --- | --- | --- |
| `null-defender.intro` | 560 | Introduction / V leads Pik 9 in trick 2, M between | Trick 1: V led Pik 10, M discarded Karo 7 (void in Pik), H followed Pik 7. V holds Pik 8 and 9; Bube, Dame, König and Ass are unseen, all higher than the 9. M cannot hold one, the Skat holds at most two, so H holds at least two of them and none stays under: **absent**. |
| `null-defender.changed` | 561 | Changed / V leads the Pik Ass in trick 1, M between | V holds Pik 8, 9 and Ass; the unseen Pik (7, 10, Bube, Dame, König) are all lower than the Ass. Whatever H holds or whatever M plays, H stays under: **certain**. |
| `null-defender.boundary` | 562 | Boundary / V leads Pik 9 in trick 2, M between | Same trick 1; V holds Pik 9, Bube and Dame. Unseen are the Pik 8, König and Ass. M is void, so H holds at least one of them. H stays under only if its Pik cards are just the 8 (König and Ass in the Skat); the 8 may equally lie in the Skat, or H may hold a higher card: **possible**. The one lower unseen card, which may be in the Skat, makes it possible rather than absent. |
| `null-defender.transfer` | 563 | Transfer / other defender M, Herz (not used above), H void | Trick 1: V led Herz 10, M followed Herz 9, H discarded Pik 7 (H is void in Herz); V led Herz 8 and M, playing second, holds Herz 7 and Dame. Whatever Herz the unseen cards are, H has none and stays under: **certain**, because of the void and not because of a high card. |

The tests check the four answers by hand, enumerate every placement of the led
suit's unseen cards over the partner, the declarer and the Skat (respecting the
published voids and hand sizes) and require the same answer, then replay 300
alternate hidden deals that complete the same anchors: view, prompt, feedback
and accepted observations are identical, and the real declarer hands stay under
in every deal (certain), in none (absent) or in some (possible). The
observation step is offered where the answer follows from the shown evidence:
the seat order, the own cards of the led suit, the led suit's table cards and the
void-proving pair (the changed case has no table card, so own hand and seat
order). No efficacy claim is made.

A fourteenth family, public reading (seeds 564-567, revision 1), is the
viewer's view before a lead in a non-Ouvert Farbspiel or Grand
(`skat_analysis::public_reading::public_following` and `sharpened_by_own_cards`).
Every case is a Hand game, so the Skat is unknown for every seat. For a named
side suit and a named seat, the question asks what the **public** cards alone
(played cards, seat order, voids shown so far, hand sizes) prove about whether
that seat can still follow: **possible**, **certain** or **absent**, over every
distribution that fits those public facts. The viewer's own hand is not an
input to the answer. The feedback reports evidence only: the suit's unplayed
cards, the public answer of all three seats and, for each seat whose answer the
viewer's own cards change, the sharper one; it recommends no card. The answer
reuses `FocusAnswer::Possible`, `Certain` and `Absent`, so stored histories
need no migration and reopen unchanged. The cases are fixed positions, so the
same case always gives the same prompt and feedback, whichever hidden cards a
seed completes.

| Stable ID | Seed | Role / game / viewer | Independent answer and reason |
| --- | --- | --- | --- |
| `public-reading.intro` | 564 | Introduction / Grand, V leads, Pik; asks M | V led Pik Ass, M discarded Karo 8 (no Pik), H played Pik 8. A proven void is public: M **absent**. Unplayed Pik: 10, König, Dame, 9, 7. V and H stay possible. V holds 10, Dame and 9, so only V itself is sharper (certain); the König and the 7 fit the Skat, so H stays possible for V too. |
| `public-reading.changed` | 565 | Changed / Herz, V leads, Karo; asks H | V led Karo Ass, M discarded Pik 8, H played Karo 7. Unplayed Karo: 10, König, Dame, 9, 8. H could hold some or none (the cards may lie with V or in the Skat): **possible**. M is absent. V holds König, Dame and 9; only the 10 and the 8 are outside V and fit the Skat, so V's own cards settle only V (certain), not H. |
| `public-reading.boundary` | 566 | Boundary / Kreuz, V leads, Pik; asks M | V led Pik Ass, M played König, H the 7. Unplayed Pik: 10, Dame, 9, 8. No void is shown, so publicly all three seats are **possible**. V holds all four: V certain, M and H absent. Only V's own hand settles M. |
| `public-reading.transfer` | 567 | Changed / Pik (not used elsewhere); M is a defender who won the trick and leads; Karo; asks H | V led Karo 7, M took it with Karo Ass, H discarded Kreuz 8 (no Karo): H **absent**. Unplayed Karo: 10, König, Dame, 9, 8. Publicly V and M stay possible; M holds all five, so M's own cards make V absent and M certain. Another game and another seat, and the evidence mixes a public proof (H) with an own-hand one (V). |

The tests check the four answers of all three seats by hand, count every
distribution of the unseen cards over V, M, H and the Skat that respects the
proven voids, once for the public answers (all unplayed cards unplaced) and
once for the viewer's own answers (the own hand fixed), and replay 300
alternate hidden deals that complete the same anchors: view, prompt and
feedback are identical, and no real hand contradicts an absent or certain
status. The
[observation step](#observation-step-534) is offered: the cards of the named
suit on the table and the led and non-following card of each trick that proves a
void in it; the own hand too where the own cards sharpen the asked seat's public
answer (the boundary case only). No efficacy claim is made.
A fifteenth family, Null suit exposure (seeds 568-571, revision 1), is the
non-Ouvert Null declarer's view before the first lead (Vorhand leads; a later
declarer lead cannot occur, because a Null declarer who wins a trick has lost)
(`skat_analysis::null_exposure::null_low_lead_exposure`). The question names
one held suit and asks whether a defender can hold an unseen card lower (Null
order 7 8 9 10 Bube Dame König Ass) than every own card of that suit:
**possible** (some compatible distributions), **certain** (every one) or
**absent** (none). Unseen excludes the own hand and the own known Skat; an
unknown Skat of a Hand game may hold any two unseen cards. The answer reuses
`FocusAnswer::{Possible, Certain, Absent}`, so stored histories reopen
unchanged. The feedback reports only the lowest own card, the unseen lower
cards and the exposure; it says nothing about the third seat's reply, later
tricks or losing the game, and recommends no card.

| Stable ID | Seed | Role / game | Independent answer and reason |
| --- | --- | --- | --- |
| `null-exposure.intro` | 568 | Introduction / Null, V declarer, Skat known (Pik Ass, Herz Ass); Karo | Lowest own Karo is the 9; Karo 7 and 8 are unseen. The Skat is known, so both lie in the defenders' hands: **certain**. |
| `null-exposure.changed` | 569 | Changed / Null, V declarer, Skat known (Karo 7, Karo 8); Karo | Lowest own Karo is the 9, and the two lower Karo are the own discard, so nothing lower is unseen: **absent**. |
| `null-exposure.boundary` | 570 | Boundary / Null Hand, V declarer; Kreuz | Lowest own Kreuz is the 8; only the Kreuz 7 is lower and it may lie in the unknown Skat or with a defender: **possible**. |
| `null-exposure.transfer` | 571 | Changed / Null Hand (an unknown Skat with a certain answer), V declarer; Pik | Another suit. Lowest own Pik is the 10; Pik 7, 8 and 9 are lower and the Skat holds at most two of them, so at least one lies with a defender: **certain**. |

The tests check the four answers by hand, enumerate every placement of the
unseen cards the view allows (every pair for an unknown Skat, none for a known
one) and replay 300 alternate hidden deals that complete the same anchors:
view, prompt and feedback are identical and the number of lower cards in the
real defender hands never leaves the enumerated range and reaches both of its
ends (0 and 1 in the boundary case). The
[observation step](#observation-step-534) is offered: the seat order and the
own hand, which holds the named suit; before the first lead no table card
exists. No efficacy claim is made.

A sixteenth family, what the last trick newly proved (seeds 572-575,
revision 1), is the view of the seat that leads after a completed trick
(`skat_analysis::trick_news::trick_news`). It asks one exact count per case: for
how many of the **other two seats** the trick proved something new, either a
void the seat had not shown before (a Trumpf or one side suit it did not follow)
or a Trumpf range (fewest and most Trumpf it can hold over every distribution
that fits the view) that moved by more than its own Trumpf play alone explains.
A seat that played a Trumpf holds one fewer by that play, which is no news. **0**
is an explicit answer: the trick proved nothing new. Every case is a Hand game
whose first trick was just completed; the viewer won it, so the unknown Skat
stays in every distribution. The earlier range is that of the position before
the trick, rebuilt from the same view; no hidden card is used, so alternate
hidden deals give the same prompt and feedback. The answer reuses
`FocusAnswer::Count`, so stored histories need no migration and reopen
unchanged. The feedback names each void and each moved range (before and after)
and recommends no card.

| Stable ID | Seed | Role / game / viewer | Independent answer and reason |
| --- | --- | --- | --- |
| `trick-news.intro` | 572 | Introduction / Herz, V declarer; V leads Kreuz Ass | M plays Kreuz 7, H plays Pik 8 and so has no Kreuz: a new void. V holds Herz Ass, 10, König and the Pik Bube, so seven Trumpf are unseen (three Buben, Herz Dame, 9, 8, 7); each of M and H can hold 0 to 7 before and after the trick (M may still keep a Kreuz, so all seven can lie with it). Only H is news: **1**. |
| `trick-news.changed` | 573 | Changed / Herz, V declarer; V leads Herz Ass | M follows with the König, H plays Kreuz 7 and so has no Trumpf. Six Trumpf are unseen (Herz Dame, 9, 8, 7, the Herz and Karo Bube) and lie with M or in the Skat (two cards at most), so M holds **4** to 6. Before the trick M could hold 0 to 7; the König alone would make it 0 to 6. H: a new void in Trumpf and 0 to 0. Both seats are news: **2**. |
| `trick-news.boundary` | 574 | Boundary / Grand, V declarer; V leads Kreuz Ass | M follows with the König, H with the 7: no void is proven. V holds the Kreuz and Pik Bube, so the Herz and Karo Bube are unseen and each of M and H can hold 0 to 2 before and after. Nothing is news: **0**. |
| `trick-news.transfer` | 575 | Changed / Karo (not used elsewhere in the family), H declarer, viewer M (a defender) | V leads the Pik Ass; M, void in Pik, wins with Karo 7 and leads; H plays Kreuz 7 and so has no Pik. All six unseen Pik lie with V or in the Skat, so V holds at least four of them and at most five of its nine cards are Trumpf (0 to 5 instead of 0 to 7). Seven Trumpf are unseen, and H's nine cards can hold at most seven non-Trumpf non-Pik cards, so H holds at least **2** Trumpf (2 to 7). H is a new void and a moved range, V a moved range: **2**. |

The tests check the four answers and the eight ranges by hand, enumerate every
distribution of the unseen cards over the two hands and the Skat that respects
the proven voids (before and after the trick), and replay 300 alternate hidden
deals that complete the same anchors: the view, prompt and feedback are
identical and the real Trumpf counts stay inside the hand-written ranges. A
position with a card on the table or without a completed trick has no news. The
[observation step](#observation-step-534) is offered: the three cards of the
last completed trick. A zero answer names nothing, so the boundary case has no
step. No efficacy claim is made.

A seventeenth family, follow suit (seeds 576-579, revision 1), is the viewer's
whole view before a lead in a non-Ouvert Farbspiel or Grand
(`skat_analysis::following::can_follow`). Every case is a Hand game, so the
Skat is unknown and counts as a place for the unseen cards. For a named side
suit and a named seat after the viewer, the question asks whether that seat can
still follow: **possible**, **certain** or **absent**, over every distribution
that fits the viewer's own hand, the earlier tricks, the voids they show, the
hand sizes and the unknown Skat. Unlike the public-reading family the own
cards are an input. The feedback reports evidence only: the cards of the suit
the viewer has not seen and the status of both other seats; it recommends no
lead and says nothing of what a seat will play. The answer reuses
`FocusAnswer::Possible`, `Certain` and `Absent`, so stored histories need no
migration and reopen unchanged. The cases are fixed positions, so the same
case always gives the same prompt and feedback, whichever hidden cards a seed
completes. The [observation step](#observation-step-534) is offered: the cards
of the named suit on the table and the led and non-following card of each trick
that proves another seat void in it. Where no such card was played the step is
omitted; the own hand and the unknown Skat alone are not named.

| Stable ID | Seed | Role / game / viewer | Independent answer and reason |
| --- | --- | --- | --- |
| `follow-suit.intro` | 576 | Introduction / Grand, V leads, Kreuz; asks H | V led Kreuz Ass, M played the 7, H discarded Herz 7 (no Kreuz): H **absent**. V holds 10, König and Dame; the 9 and the 8 are unseen and fit M or the Skat, so M is possible (it may hold both, one or neither). |
| `follow-suit.changed` | 577 | Changed / Herz, V leads, Pik; asks H | V led Pik Ass, M discarded Karo 8 (no Pik), H played the 7. V holds 10 and König; Dame, 9 and 8 are unseen. M is void and the Skat holds at most two cards, so H holds at least one: **certain**. M is absent. |
| `follow-suit.boundary` | 578 | Boundary / Kreuz, V leads, Karo; asks H | V led Karo Ass, M discarded Pik 8 (no Karo), H played the 7. V holds 10, König, Dame and 9: a single card, the 8, is unseen. Only H or the Skat can hold it: H **possible**, not certain, because of the Skat. M is absent. |
| `follow-suit.transfer` | 579 | Changed / Pik (not used elsewhere); M is a defender who won the trick and leads; Karo; asks V | V led Karo 7, M took it with Ass, H discarded Kreuz 8 (no Karo). M holds 10 and König; Dame, 9 and 8 are unseen. H is void and M's hand is known, so only V or the Skat can hold them, the Skat at most two: V **certain**. H is absent. Another game, another seat and another Trumpf suit. |

The tests check the status of both other seats by hand, count every
distribution of the unseen cards over the two other seats and the Skat that
respects the proven voids, and replay 300 alternate hidden deals that complete
the same anchors: view, prompt and feedback are identical, and no real hand
contradicts an absent or certain status. No efficacy claim is made.

An eighteenth family, partner lead (seeds 580-583, revision 1), starts at the lead
of a defender in a non-Ouvert Farbspiel or Grand after six played tricks (four
cards each), with a named legal lead. It asks one exact class per case: can the
partner take the trick from that lead, in **some** distribution of the hidden
cards consistent with the view (possible), in **every** one (certain) or in
**none** (absent). `skat_analysis::partner_takes::partner_takes` computes the
class from the leader's view alone: hand sizes, seen cards, proven voids, the
unknown two-card Skat and the forced-following rule decide each pair of later
plays. The answer reuses the Possible/Certain/Absent focus answers, so stored
histories need no migration and reopen unchanged. The feedback states the class
and that it is an ability, not what the partner will play, whether the partner
should take the trick or which lead is best; no card is recommended and every
other legal card stays valid.

| Stable ID | Seed | Role / game / seats | Independent answer and reason |
| --- | --- | --- | --- |
| `partner-lead.intro` | 580 | Introduction / Grand, H leads, V partner, M declarer | Lead Kreuz 8 (own Kreuz Dame). Unseen Kreuz: Ass and König, both higher; no void is proven. **Possible**: V holds the Ass and takes the trick; or V holds neither Kreuz nor a Bube (the four non-Kreuz, non-Bube unseen cards Herz 8, Herz Dame, Karo König, Pik 8) and cannot. Not certain. |
| `partner-lead.changed` | 581 | Changed / Karo, V leads, M partner, H declarer | Lead Karo 7, the lowest Trumpf. H did not follow Karo Dame (Kreuz König): H has no Trumpf. Unseen Trumpf: Karo 8, Karo König, Herz Bube, Karo Bube; all beat the 7. The Skat holds at most two, so M holds at least two Trumpf, must follow with one and takes the trick; H cannot beat it. **Certain**. |
| `partner-lead.boundary` | 582 | Boundary / Pik, M leads, V partner, H declarer | Lead Pik 10. H did not follow Pik König (Herz 9): H has no Trumpf. The Pik Bube is the one unseen Trumpf. If V holds it, it is V's only Trumpf, V must play it and takes the trick; if it lies in the unknown Skat nobody can beat the 10. **Possible**, and only the Skat decides: without the Bube in the Skat the class would be certain, with it absent. |
| `partner-lead.transfer` | 583 | Changed / Herz, V leads, M declarer, H partner | Lead Herz 9, a Trumpf. H did not follow Herz Bube (Kreuz König): H has no Trumpf and cannot take a Trumpf lead. Higher Trumpf (Herz König, Herz Dame, Karo Bube) are unseen, but only M or the Skat can hold them. **Absent**. Another Farbspiel and another seat order than the other cases. |

The tests check the four answers by hand and enumerate every distribution of
the unseen cards compatible with the view (hand sizes, proven voids, a
two-card Skat; 3,150 or fewer per case) against every legal pair of later
plays under the forced-following rule, for every legal lead of the position,
not only the named one. They check that the boundary class is possible only
because of the Skat (with the Pik Bube in the Skat: absent; elsewhere:
certain), replay 300 alternate hidden deals that complete the same anchors
(identical view, prompt and feedback; the real hands show the same ability)
and check that a card outside the hand, a non-play and a seat that does not
lead have no class. Two positions pin the last four cards of the seat that
proved its Trumpf void, so that no seed gives it a Trumpf. The
[observation step](#observation-step-534) is offered: the seat order, the own
hand, the led class's played and void-proving cards, the Trumpf count and every
played Trumpf. No efficacy claim is made.

A nineteenth family, Trumpf range (seeds 584-587, revision 1), starts at the
lead of a defender in a non-Ouvert Farbspiel or Grand (Hand game, so the Skat
is unknown). It asks one exact count per case, and every prompt names the seat
asked about: the **smallest** or **largest** number of Trumpf the declarer
(`mechanism::declarer_trumpf`) or the other defender
(`partner_trumpf::partner_trumpf`) can hold over every distribution of the
unseen cards that fits the view. The unseen Trumpf are the eleven (Farbspiel)
minus the own, the played ones; the two hands and the two-card Skat are
separate places, so a hand holds at most as many Trumpf as it has cards and the
others can absorb at most their cards plus the Skat. A seat that failed to
follow a Trumpf lead holds none.

The answer reuses `FocusAnswer::Count`, so stored histories need no migration
and reopen unchanged. The feedback reports the range and the public counts
(own, played, unseen, seats shown without Trumpf) only: no card is recommended
and nothing is said about the best lead. The live question of the same name
([live-abstich](live-abstich.md#how-many-trumpf-can-they-hold-668)) offers this
family after settlement.

| Stable ID | Seed | Role / game / question | Independent answer and reason |
| --- | --- | --- | --- |
| `trumpf-range.intro` | 584 | Introduction / Herz, H declarer, V leads; declarer, largest | V holds five Trumpf (Kreuz Bube, Herz Ass, 10, Dame, 7), so 11 − 5 = 6 are unseen (three Buben, Herz König, 9, 8). H has ten cards, so all six can be with the declarer: **6**. |
| `trumpf-range.changed` | 585 | Changed / Karo, M declarer, V leads after six tricks; partner (H), smallest | V won all six tricks and holds Karo Ass; played Trumpf: Kreuz Bube, Karo 8, Karo 7. Unseen: 11 − 1 − 3 = 7 (three Buben, Karo 10, König, Dame, 9). M holds four cards, the Skat two, so at most 4 + 2 = 6 sit outside H and H holds at least 7 − 6 = **1**. |
| `trumpf-range.boundary` | 586 | Boundary / Kreuz, M declarer, V leads after trick 1; declarer, smallest | V led the Kreuz Bube, M played Kreuz 7, H played Pik 7: H has no Trumpf. V holds three Trumpf (Karo Bube, Kreuz Ass, 10), two are played: 11 − 3 − 2 = 6 unseen. Only M or the Skat can hold them; the Skat takes at most two, so M holds at least 6 − 2 = **4** (and at most 6). |
| `trumpf-range.transfer` | 587 | Changed / Pik, V declarer, M leads after trick 1; partner (H), largest | A Farbspiel and role not used above. M won with the Kreuz Ass and holds no Trumpf, none is played: 11 are unseen. H has nine cards left, so H holds at most **9**, although 11 are unseen. |

Across the four cases both seats and both ends of the range are asked. The
tests check the four answers by hand, enumerate every compatible distribution
of the unseen cards independently of `skat-analysis` (a Trumpf-void seat gets no
Trumpf) and replay 300 alternate hidden deals that complete the same anchors:
the view, prompt and feedback are identical and the real declarer and partner
Trumpf counts lie inside the computed ranges. Positions whose named seat does
not hold the asked role have no range. The
[observation step](#observation-step-534) is offered: the Trumpf count, the own
hand if it holds Trumpf, the played Trumpf and the cards that prove a Trumpf
void. No efficacy claim is made.

A twentieth family, declarer trick safety (seeds 588-591, revision 1), has the
declarer in Farbspiel or Grand name one legal own card, leading or playing
second, and asks whether a later defender can still beat the trick, from
`skat_analysis::trick_safety::trick_safety`. Each case asks one aspect: any
way of beating the card, a higher card of the led class, or Stechen (a Trumpf
played by a defender who cannot follow the led class). Following the led class
is mandatory, so a defender who holds the led class cannot trump. The answer
is `Possible` (some compatible distributions), `Certain` (every one) or
`Absent` (none), reusing the existing judgement answers, so stored histories
need no migration and reopen unchanged. The feedback reports this evidence
only: the answer, the unseen higher cards of the led class and the unseen
Trumpf that could beat the card by Stechen. No card is recommended and every
other legal card stays valid. The live question of the same name
([live-abstich](live-abstich.md#can-a-later-defender-beat-the-card-656)) offers this
family after settlement.

| Stable ID | Seed | Role / game / acting seat | Asked | Independent answer and reason |
| --- | --- | --- | --- | --- |
| `trick-safety.intro` | 588 | Introduction / Grand, V declarer, Skat known; V leads Kreuz Ass | any | V holds all four Buben and the Kreuz Ass: no Kreuz card is higher and no Trumpf is outside, so no defender can beat it: **absent**. |
| `trick-safety.changed` | 589 | Changed / Herz, V declarer, Skat known; V leads Karo Ass | Stechen | V holds Karo Ass, 10, König, Dame and 9; only Karo 8 and 7 are outside. No Karo card is higher, but one defender may hold neither and then play a Herz or a Bube: **possible**. |
| `trick-safety.boundary` | 590 | Boundary / Grand Hand game, V declarer; V leads Karo Zehn | higher | All Buben are own, so only a higher Karo card matters. The Karo Ass is the one unseen beating card and may lie in the unknown Skat: **possible**. |
| `trick-safety.transfer` | 591 | Changed / Karo, M declarer, Skat known; V led Pik 7, M plays Pik Zehn | any | Another Farbspiel and another seat, second position, so only H plays later. The Pik Ass is the one higher Pik card and is in V's or H's hand; H may also be void in Pik and trump: **possible**. |

The tests check the four answers by hand and replay 300 alternate hidden deals
that complete the same anchors: the view, prompt and feedback are identical
and, from the real hands of the later defenders with the played cards removed,
an absent answer never has a beating play, and a possible answer has both
deals with and without one. Cards that do not win the trick so far and
non-card actions have no answer. The
[observation step](#observation-step-534) is offered (table row Declarer trick
safety). No efficacy claim is made.

A twenty-first family, Augen target (seeds 592-595, revision 1), is the view of
the seat that is to lead a fresh trick in a Hand game (the Skat stays
unknown). It asks whether 31, 61 or 90 Augen of a named side are **reached**,
**open** or **out of reach**, using exactly the three states of
`skat_analysis::augen_target::augen_target`. The status is a counting bound,
not a forecast: every remaining trick counts as winnable by either side and the
Skat counts for the declarer. With `won_d`/`won_f` the Augen of the declarer's
and the defenders' tricks and `s` the Skat's Augen (smallest compatible value
`s_min`), the declarer ends with at least `won_d + s_min` and at most
`120 - won_f`; the defenders with at least `won_f` and at most
`120 - won_d - s_min`. The answer reuses the stored `FocusAnswer` values
Certain (reached), Possible (open) and Absent (out of reach), so histories
reopen unchanged. The feedback reports the side's Augen so far and the smallest
and largest final total; it recommends no card. The live question of the same
name ([live-abstich](live-abstich.md#is-the-augen-target-reached-667)) offers
this family after settlement.

| Stable ID | Seed | Role / game | Independent answer and reason |
| --- | --- | --- | --- |
| `augen-target.intro` | 592 | Introduction / Grand; V (declarer) leads; declarer, 61 | V won four tricks with an Ass each (4 x 11): 44 Augen. The Skat can hold no Augen (the Kreuz 9 and Pik 9 are unseen), so the declarer ends with at least 44 and at most 120: **open**. |
| `augen-target.changed` | 593 | Changed / Grand; V leads after taking the fourth trick; declarer, 61 | M and H took three tricks with Ass and 10 (3 x 21 = 63), V took the fourth with the Karo Ass (11). The declarer can reach at most 120 - 63 = 57: **out of reach**. (The defenders have 61 reached.) |
| `augen-target.boundary` | 594 | Boundary / Grand; V leads; declarer, 61 | V holds exactly 60 Augen (25 + 25 + 10 + 0). Only the unknown Skat decides: two blanks (e.g. the unseen Kreuz 8 and Kreuz 9) leave 60, any Augen in the Skat gives 61 or more. The smallest total is 60, the largest 120: **open** because of the Skat alone. |
| `augen-target.transfer` | 595 | Changed / Karo (not used elsewhere in the family); H is a defender and leads; defenders, 31 | M took the first trick with the Pik Ass (11) over V's 7 and H's 10 (21), H took the second with the Herz Ass (11) over M's 7 and V's 8: the defenders hold 32 Augen, so 31 is **reached** whatever the Skat and the remaining tricks bring. (Their largest total is 120.) |

The tests write each case's smallest and largest total by hand, enumerate every
pair of unseen cards as the Skat (no case shows a void, so every pair is
compatible) and derive the status from all pairs independently of the
analysis, and replay 300 alternate hidden deals that complete the same anchors:
view, prompt and feedback are identical, the real final range always lies in
the bound, and both extremes of the Skat occur. A threshold other than 31, 61
or 90 has no answer. The [observation step](#observation-step-534) is offered
(#693). No efficacy claim is made.

Existing families and their IDs, seeds, revisions and persisted histories are
unchanged. These cases follow the existing ones in the catalogue order. The
answer of the value family is a separate `FocusAnswer::Value` (it can exceed a
count); an old build refuses it rather than misreading it.

Each family has an introductory worked candidate, a changed surface/seat
candidate and a boundary/counterexample; `side-card.certain` extends the side
card family; the two Grand cases extend it to six cases and is the one catalogue case whose supported answer is
certain. Existing IDs, seeds and revisions are unchanged; it adds a changed-role
case, so it is unseen-eligible only under the same complete-history rule. These are candidate roles only.
Every previously shown or retried case is practice. Sessions determine unseen
eligibility before persisting the current presentation, including an unanswered
presentation. Only changed cases in a complete, available history are eligible. Catalogue membership proves no
transfer, retention, learner efficacy or strategic certification.

## Answers, alternatives and information boundary

Counting accepts the exact integer. Mechanism questions ask about a named
hypothetical legal card, not which card is best. Feedback uses shared
`counting::derive` or `mechanism::mechanisms` and exposes their structured
provenance/conditions, with every legal action still available. No legal
alternative is discredited. In particular, all five legal Pik cards below
the led Pik 10 in `partner-overtaking.changed` leave the same overtaking
possibility; all legal Trumpf in its boundary fail to enable overtaking.
An empty mechanism result means the narrow mechanism is absent, not that a
move is safe or optimal. No reliable model comparison is requested or
fabricated; using these deductions in a live strategic lesson still requires
the existing reliable-comparison/fallback contract.

`position()` exposes the task and permitted view; `feedback()` is a separate,
explicit answer operation. The UI does not reveal feedback, counters or
preferred plans ahead of an unaided attempt. IDs, case roles and seeds are
catalogue metadata, not prompt copy. They must not be used as evidence about
hidden cards. Changing a deal, prefix, question or answer semantics requires
raising the revision. The four old `TrainingFixture` identities and two `TrainingTopic` values remain
unchanged. Format 5 of the same learning history retains typed catalogue events.

The certain case is additionally checked over all C(18,8) hidden hands of each
later defender (identical view, core-legal): every one holds a Trumpf and core lets
it trump the Ass. This certifies only that one-trick claim, not mastery, efficacy or
transfer. Tests replay prefixes and all legal alternatives through core, compare the
hand-written reference counts and mechanism conditions, reconstruct alternate
hidden deals with identical views, and check seed/revision reproduction.
Positive feasibility has concrete core-legal witness completions; negative
witnesses establish that possible does not mean certain. These checks certify
only the bounded claims above. Session, assistance/exposure and bilingual widget tests extend these unchanged
oracles. Actual learner observations remain #50/#54 work.

## Session behaviour and conservative exposure

The existing training entry offers all twenty-one families plus the original fixed
counting training. Each catalogue family presents intro, changed and boundary
in order; the side-card family continues with its five later cases, and the remaining-trumpf, proven-void and partner-overtaking families end with their transfer case; no preview shows a changed case. Tasks contain only the acting
`PlayerView` and question. Answers, explicit help and skip reveal feedback from
`PracticePosition::feedback`; no preferred move or strategic optimality is scored.
Counts require an exact integer. Mechanism responses distinguish possible,
certain and absent; an empty supported boundary result never means safe/optimal.
Unsupported counts have no score. Unknown task IDs/revisions are rejected, not
silently upgraded. Help and visible support are sticky for the opportunity.
Retry requires settlement and repeats as practice; next cycles all cases in the selected family.
Topic choice and exit retain unanswered exposure and leave the live session,
recording and series untouched.

The one `LearningHistory` writes format 8 (the format-5 `focus` transitions below are unchanged). Its `focus` transitions carry an
allocated attempt, immutable task ID/version, question, selected support,
sticky assistance, pre-presentation eligibility and presented/help/answer/skip.
Answer and skip transitions retain shared-analysis provenance; answers also
retain the submitted and expected typed responses. Mechanisms never enter
numeric deviation categories. The overview lists these observed responses
separately within the same history window. Bounds, atomic replacement,
recovery, deduplication and the attempt counter are shared with the old events.
Formats 1/2/3/4 keep all supported attempts/events/counters in order and acquire no
fabricated prior exposure; their next save writes 8. Older builds preserve the
unsupported format instead of dropping catalogue events.

Eligibility is evaluated before the current exposure is recorded and saved.
If an atomic write fails, the UI withholds any new position until persistence
works; a restart cannot then mistake an unrecorded presentation for unseen.
Only a changed task with no earlier presentation of that ID is eligible, and
only with complete exposure and available persistence. A missing file, failed
save, memory-only fallback, corrupt/unsupported history, migration or confirmed
reset disables novelty; practice remains available. Reset clears the deliberately
reset history and keeps the attempt counter, but cannot prove never-seen learning.
The app cannot know exposure in another file, an older installation, screenshots
or outside the app. Concurrent app writers are not coordinated (last save wins).
These local observations certify neither efficacy nor human transfer.

## Observation step (#534)

In the Godot frontend a catalogue session may ask, after a mechanism or
proven-void answer and before feedback, which observation supported it
(`TrainingSession::with_observation_step`; egui and reserved validation never
show it). The answer is stored and scored first, unchanged. Feedback, the
expected answer and the scored entry stay hidden until the step is settled.

Typed options (`Observation`): every card of an earlier or the current trick
(in the two Augen families also the declarer's own known Skat), the own hand, the count of Trumpf not yet seen (not in Null) and the seat
order. They come from the permitted view only: no hidden card, no answer. Skip
and help stay available; during the step Skip records an explicit skip and Help
reveals the feedback and marks the response assisted. Assistance is sticky
(help before the answer carries over).

`PracticePosition::accepted_observations` derives the accepted set from the
structured provenance of `counting::derive` / `mechanism::mechanisms` (and
`mechanism::absence` for a proven absence); several may be valid:

| Question | Accepted |
| --- | --- |
| Proven void (count above zero) | the led card and the non-following card of each void-proving trick |
| Abstich / proven absence | own hand, Trumpf count, seat order, played cards of the card's suit or Trumpf, and void-proving cards of that suit |
| Next lead | the two table cards and the seat order |
| Drücken | none: the step is omitted |
| Augen balance | every card of the tricks the asked side has won; the two table cards if the named card leaves it this trick; for the declarer the own known Skat |
| Higher Trumpf still out | Trumpf count, every played Trumpf, void-proving cards of other seats that failed to follow Trumpf; own hand if it holds Trumpf |
| Opposing Trumpf | as for higher Trumpf still out |
| Null defender | seat order, the led suit's table cards, the own hand if it holds that suit, void-proving cards of that suit |
| Public reading | the named suit's cards on the table and the led and non-following card of each trick proving a void in it; own hand if it sharpens the asked seat's answer |
| Null suit exposure | seat order, played cards of the named suit, void-proving cards of that suit, own hand (it holds the suit); no Trumpf in Null |
| Last trick news | the cards of the last completed trick; none for a zero answer |
| Follow suit | the named suit's cards on the table and the led and non-following card of each trick proving another seat void in it |
| Partner lead | seat order, own hand if it holds the led class, played and void-proving cards of that class, Trumpf count and played Trumpf (the partner or declarer may trump, or provably cannot) |
| Trumpf range | as for higher Trumpf still out |
| Declarer trick safety | as for partner lead, for the class led to the trick; a question about higher cards of a side suit only leaves Trumpf count and played Trumpf aside |
| Augen target | the tricks (and, for the declarer, the own known Skat) of the bounds that decide the status: reached, the asked side; out of reach, the other side; open, both; the own hand if it holds Augen and the status is not reached |
| Null overtaking | seat order, the led suit's table cards, the own hand if it holds that suit, void-proving cards of that suit |
| Overtaking | seat order, played cards of the led class, void-proving cards; own hand if it holds that class; Trumpf count and played Trumpf if trumping is feasible or Trumpf was led |

The two Augen families (#693) name cards, never a count. The smallest final
total is what the asked side has proven; the largest is what the other side's
tricks leave, so it rests on the unplayed Augen and thereby on the own hand.
The Skat is named only when the view knows it (the declarer's own discard);
where proven voids force Augen into an unknown Skat and that changes the status,
every played card and the own hand are accepted too. A balance in which the
asked side has won nothing and loses this trick, without a known Skat, names
nothing. Tests check the eight catalogue cases against a hand-written reference,
fresh seeds against plain rules (`augen_observation.rs`) and a deal with a
forced Skat.

The three Trumpf-bound families (#690) bound the unseen Trumpf in all other
hands alike, so the seat order is not among them; outside Null a Bube follows
Trumpf.

Where this names nothing, the step is omitted and never scored: remaining-Trumpf
counts, a zero void count, a zero last-trick news answer, Null, and an empty
overtaking result. Tests compare every catalogue case with a hand-written
reference.

The response is a separate `observations` list of the history (format 8:
attempt, task, choice or skip, whether it matched, assistance, sticky
assistance). It never changes the answer's score, eligibility or the mechanism
responses. Validation recomputes the accepted set; an entry needs a stored
answer and an offered step. Formats 1-7 migrate without loss and gain no
response. The Godot history overview lists the responses in their own line,
counts only (recorded, named, named by the analysis, without help, skipped),
without percentages, mastery or efficacy claims.

### The same step in the live questions (#546)

The Godot live questions
([live-abstich](live-abstich.md#observation-step-546)) ask the same step after
an **unaided** answer. They reuse `Observation` and the derivation above:
`PracticePosition::live` wraps the question's frozen permitted view and
candidate as the same consequence question, so `observation_options` and
`accepted_observations` are shared, not copied. The step is omitted where the
evidence is unsupported or names nothing. Responses live in their own
`live_observations` list (format 10) with their own counts per question kind.

## Starting from a review or debriefing moment

The Godot frontend offers "Practise this theme" (with a theme named: "Practise: …") on a review or debriefing
moment whose coach concept names a family (`PracticeFamily::for_concept`):
remaining Trumpf, proven void, Trumpf vulnerability (side-card
vulnerability), partner overtake (partner overtaking), hand structure and
game value. Every concept now has a family. The lookup evaluates
nothing and reads nothing of the recording. The button starts the same
catalogue session as the menu (same entry, view and exposure record, existing
assistance choice); closing it returns to the unchanged replay or series. No
learning efficacy is claimed. Godot offers both the menu entry and the moment entry for every family.

## Starting from a settled live question

After a settled live Abstich or partner-overtaking question
([live-abstich](live-abstich.md#practising-from-a-settled-question-547)) the
Godot dialogue offers the family `PracticeFamily::SideCardVulnerability` or
`PartnerOvertaking`. It is the menu's entry (same view and exposure record,
existing assistance choice); the live position is never an input and closing
returns to the unchanged live game. Withheld before settlement and for
unsupported candidates. No efficacy claim.

The separate [reserved validation](validation54.md) uses eight additional
identities outside `PRACTICE_CASES`. They never enter these public sequences.
Format 5 retains their explicit protocol/build/exposure/timestamp and verbatim
response metadata without granting novelty to migrated history.

## Adding a family (#641)

Case lists derive from one registry, `practice_catalogue/registry.rs`
(`ENTRIES`). `PRACTICE_CASES`, `PracticeCase::find`, ID, seed, family and
the authoring function of a case all come from it; indices are the case's
position in the registry, skipping only the reserved validation indices
12–19. To add a family:

1. Add a `PracticeFamily` variant (and its `match` arms the compiler asks
   for; egui keeps its own text table until it is removed).
2. Create `practice_catalogue/<family>.rs` with `pub(super) fn definition(index,
   d)` and `pub(super) const ENTRY: Entry` — family, Fluent `text_key`, the
   stable case IDs (their number is the case count), `seed_base` of the first
   case (each next case adds one), `definition: Some(definition)` and `fresh`
   (a stable task ID and generator, or `None`).
3. Add `mod <family>;` and append `<family>::ENTRY` to `ENTRIES`. Never insert
   before an existing entry: that would renumber stored cases.
4. Add `<text_key> = ...` to `assets/i18n/de.ftl` and `en.ftl`.
5. Extend `crates/skat-app/tests/fixtures/practice_registry_golden.txt`
   (`UPDATE_PRACTICE_GOLDEN=1 cargo test -p skat-app --test practice_registry`);
   the diff must only add lines for the new cases.

The adapter lists the families in registry order with their text key
(`Adapter::focus_families_json`, `focus_families()` in Godot); the family
buttons of `godot/main.gd` are built from that list, so no Godot edit is
needed. Tests fail for a family without German or English text
(`fluent_keys.rs`) or without a button (`godot/tests/interaction.gd`).

## Seeded fresh side-Ass positions (#584)

`practice_deals::side_ass_position(seed, trump)` gives practice in a fresh
deal for the side-Ass theme (`PracticeFamily::SideCardVulnerability`) without
a catalogue case. It draws the deal of `seed` (then `seed + 1` and so on, at
most 64 deals), plays it with the baseline opponent on every seat and takes
the declarer's leads of a non-Trumpf Ass in Farbspiel or Grand (no Null, no
Ouvert) whose Abstich question is supported: possible or certain by
`mechanisms`, or absent by `absence`. The seed picks one such lead of the
deal. `trump` limits the game to one Farbspiel; `None` is returned when no
deal yields a position, never a guess. The same arguments always give the
same position.

The result holds only the declarer's permitted view, the Abstich question and
the family; answer, seed and hidden cards are not stored. Tests compare the
answer with an enumeration of all compatible distributions (possible,
certain and absent occur, in several trump suits). The catalogue is
unchanged; the app offers the position as described in the next section.

## Fresh practice sessions (#587, #642, #653, #654, #655)

When the observation step is enabled, fresh positions offer it after an answer
whenever their permitted-view analysis names accepted observations. Skip and help
work as in catalogue sessions. Fresh observation responses are shown but not
stored; the answer and its score remain in the existing fresh history.

After a settled answer or skip in a catalogue session of one of twenty-one themes
(`TrainingSession::fresh_position`, adapter `start_fresh_position`), Godot
offers one fresh position of the same family. It is never forced: the
catalogue session continues unchanged without it. Reserved validation never
offers it.

| Family | Generator | Task ID |
| --- | --- | --- |
| `SideCardVulnerability` | `side_ass_position`, in a Farbspiel suit no side-Ass catalogue case uses | `fresh-side-ass` |
| `OpposingTrumpf` | `trumpf_left_position` | `fresh-opposing-trumpf` |
| `TrumpfStanding` | `trump_standing_position` | `fresh-trumpf-standing` |
| `AugenTarget` | `augen_target_position` | `fresh-augen-target` |
| `TrumpfRange` | `trumpf_range_position` | `fresh-trumpf-range` |
| `NullOvertaking` | `null_declarer_position` | `fresh-null-overtaking` |
| `PartnerOvertaking` | `partner_overtaking_position` (any Farbspiel or Grand) | `fresh-partner-overtaking` |
| `AugenBalance` | `augen_balance_position` | `fresh-augen-balance` |
| `NextLead` | `next_lead_position` | `fresh-next-lead` |
| `Druecken` | `druecken_position` | `fresh-druecken` |
| `NullDefender` | `null_stay_under_position` | `fresh-null-defender` |
| `NullExposure` | `null_exposure_position` | `fresh-null-exposure` |
| `TrickNews` | `trick_news_position` | `fresh-trick-news` |
| `FollowSuit` | `follow_suit_position` | `fresh-follow-suit` |
| `PublicReading` | `public_following_position` (not `sharpened_position`) | `fresh-public-reading` |
| `TrickSafety` | `trick_safety_position` | `fresh-trick-safety` |
| `PartnerLead` | `partner_lead_position` | `fresh-partner-lead` |
| `HandStructure` | `hand_structure_position`: a bidding decision, own Trumpf or Spitzen of a Farbspiel or Grand | `fresh-hand-structure` |
| `GameValue` | `game_value_position`: a Hand declarer's lowest value of a Farbspiel or Grand reaching the bid; only where Hand or, above Hand with Schwarz announced, Hand Ouvert is that value | `fresh-game-value` |
| `RemainingTrumpf` | `remaining_trumpf_position` | `fresh-remaining-trumpf` |
| `ProvenVoid` | `proven_void_position` | `fresh-proven-void` |

The seed is 7000 for a family's first fresh position, then 64 above the
largest seed that family has presented, so Next gives a disjoint deal window.
The side-Ass suit is the first unused one (rotated by the number of earlier
side-Ass presentations) that yields a position. The session reuses the
catalogue's commands (answer unaided or with help, skip, retry, next) and the
same exact feedback; its Retry shows the same position again. The
[observation step](#observation-step-534) follows as described at the start of
this section; the history's `observations` list holds catalogue answers only.

Answers are stored in the history's own `fresh` list (format 15 for side
Ass; format 16 for the opposing-Trumpf, higher-Trumpf, Augen-target and
Trumpf-range themes; format 17 for the Null overtaking, partner overtaking,
Augen-balance, next-lead and Drücken themes; format 19 for the Null defender,
Null exposure, trick-news and follow-suit themes; format 20 for public reading,
trick safety and partner lead; format 30 for remaining Trumpf and proven voids;
format 32 for hand structure and game value; format 33 adds the own-mistake
drill's lists ([below](#my-mistakes-drill-from-stored-card-moments-743)); older files migrate unchanged, and
format-15 entries without a family are side Ass). Each
`FreshEntry` holds the `FreshSource` (family, seed, trump suit,
`practice_deals::FRESH_REVISION`) and the catalogue's entry shape (question,
action, assistance) with the family's task ID. An entry reopens by
regenerating its position; loading refuses an unknown revision, a position
that no longer gives the stored question, a changed answer or any eligibility
flag. The revision covers all generators; a test pins the first positions of
the format-17, format-19, format-20, format-30 and format-32 themes. Fresh
entries never enter `focus`, so they are no
catalogue exposure, no unseen changed case and no catalogue denominator. If no
position is found (`LearningError::NoFreshPosition`), the window says so and
the session stays; closing it returns to the unchanged game. No efficacy or
mastery claim.

## Seeded fresh partner-overtaking positions (#600)

`practice_deals_partner::partner_overtaking_position(seed, trump)` gives
practice in a fresh deal for `PracticeFamily::PartnerOvertaking` without a
catalogue case. It draws the deal of `seed` (then `seed + 1` and so on, at
most 64 deals), plays it with the baseline opponent on every seat and takes
the moments a defender answers the declarer's lead (Farbspiel or Grand, no
Null, no Ouvert) with a legal card that does not beat it. The answer is then
proven by the exact `mechanisms`: possible or certain when it lists an
overtake by the partner behind, absent when it lists none (no unseen card of
the led class beats the lead and the partner cannot trump). The seed picks one
such decision of the deal; `trump` limits the game to one Farbspiel. `None` is
returned when no deal yields a position. The same arguments always give the
same position.

The result is the `FreshPosition` of #584: the defender's permitted view, the
overtaking question and the family; answer, seed and hidden cards are not
stored. Tests compare all three answers with an enumeration of the compatible
distributions. The app offers it in the [fresh practice session](#fresh-practice-sessions-587-642-653-654-655).

## Seeded fresh Null declarer-safety positions (#599)

`practice_deals_null::null_declarer_position(seed)` gives practice in a fresh
deal for `PracticeFamily::NullOvertaking` without a catalogue case. It draws
the deal of `seed` (then `seed + 1` and so on, at most 64 deals). The seed also
names the declarer's seat; that seat wins the bidding at the lowest bid, plays
Null Hand (not Ouvert) and every card is played by the baseline opponent. The
position is a decision of the declarer as first or second in a trick, with a
legal card that wins the trick so far and for which the exact `null_overtake`
has an answer; that card is the question. The seed picks one such card of the
deal. `None` is returned when no deal yields a position. The same seed always
gives the same position.

The result is the `FreshPosition` of #584: the declarer's permitted view, the
question and the family; answer, seed and hidden cards are not stored. Tests
compare all three answers (absent, possible, certain) with an enumeration of
the compatible distributions; for the opening lead (about 43 million
distributions) they enumerate every possible Skat, since the split of the
other 20 cards never changes who can beat the card. The app offers it in the [fresh practice session](#fresh-practice-sessions-587-642-653-654-655).

## Seeded fresh Augen balance, next-lead and Drücken positions (#615)

`practice_deals_more::{augen_balance_position, next_lead_position,
druecken_position}(seed)` give practice in a fresh deal for
`PracticeFamily::AugenBalance`, `NextLead` and `Druecken` without a catalogue
case. Each draws the deal of `seed` (then `seed + 1` and so on, at most 64
deals) and plays it with the baseline opponent on every seat. The seed picks
one moment of the deal:

- Augen balance and next lead: a seat (declarer or defender) plays the last
  card of a Farbspiel or Grand trick (no Null, no Ouvert). The question names
  one legal card; for the balance the seed also names the target (declarer to
  61, defenders to 60 or to 31) among those with an exact count (the
  declarer's count is not exact without a known own Skat).
- Drücken: the declarer's twelve-card view. The question names one legal
  discard, a game (one of four Farbspiele or Grand) and the fact (Augen of
  the discard or side suits left open). Hand games have no such view and yield
  no position. No discard or game is recommended.

A position is only returned when `augen_balance`, `next_lead` or
`discard_effect` supports the question; otherwise `None`. The same seed always
gives the same position. The result is the `FreshPosition` of #584: the
acting seat's permitted view, the question and the family; answer, seed and
hidden cards are not stored. Tests compare the answers over a fixed seed range
with independent calculations (hand-written Augen values, trick winner by seat
order, side suits left in the rest of the hand) and check that the answers,
targets, seats and games vary. The app offers it in the [fresh practice session](#fresh-practice-sessions-587-642-653-654-655).

## Seeded fresh opposing-Trumpf and higher-Trumpf positions (#635)

`practice_deals_trumpf::{trumpf_left_position, trump_standing_position}(seed)`
give practice in a fresh deal for `PracticeFamily::OpposingTrumpf` and
`TrumpfStanding` without a catalogue case. Each draws the deal of `seed` (then
`seed + 1` and so on, at most 64 deals) and plays it with the baseline
opponent on every seat. The seed picks one moment of the deal: the declarer of
a Farbspiel or Grand (no Null, no Ouvert) leads to an empty trick, and the
question names one legal own Trumpf. For the opposing family the seed also
names the bound (fewest or most Trumpf left in the defenders' hands after the
trick); for the higher-Trumpf family the question counts the higher Trumpf
that can still be in the other two hands.

A position is only returned when `trumpf_left` or `outstanding_higher_trump`
supports the question; otherwise `None`. The same seed always gives the same
position. The result is the `FreshPosition` of #584: the declarer's permitted
view, the question and the family; answer, seed and hidden cards are not
stored. Tests compare fewest and most over a fixed seed range with an
enumeration of the compatible distributions (a defender holding Trumpf keeps
one fewer after following; the higher Trumpf from a hand-written ladder) and
check that answers, bounds and games vary. The generators feed the optional
fresh practice sessions described above.

## Seeded fresh Augen-target and Trumpf-range positions (#640)

`practice_deals_ranges::{augen_target_position, trumpf_range_position}(seed)`
give practice in a fresh deal for `PracticeFamily::AugenTarget` and
`TrumpfRange` without a catalogue case. Each draws the deal of `seed` (then
`seed + 1` and so on, at most 64 deals) and plays it with the baseline
opponent on every seat. The seed picks one supported moment and question of
the deal. Augen: any seat leads a fresh trick of a non-Ouvert Farbspiel or
Grand; the question names a side and a threshold (31, 61 or 90). Trumpf
range: a defender leads an empty trick of such a game; the question names the
declarer or the other defender and the smallest or largest Trumpf count.

A position is only returned when the shared analysis (`augen_target`,
`declarer_trumpf`, `partner_trumpf`) supports the question; otherwise `None`.
The same seed always gives the same position. The result is the
`FreshPosition` of #584: the acting seat's permitted view, the question and
the family; answer, seed and hidden cards are not stored. Tests compare the
answers over a fixed seed range with independent calculations (hand-written
Augen values and the smallest Skat over the enumerated distributions; Trumpf
counts over the enumerated distributions) and check that answers, sides,
thresholds and bounds vary. The generators feed the optional fresh practice
sessions described above.

## Seeded fresh Null defender and suit-exposure positions (#636)

`practice_deals_null_more::{null_stay_under_position,
null_exposure_position}(seed)` give practice in a fresh deal for
`PracticeFamily::NullDefender` and `NullExposure` without a catalogue case.
Each draws the deal of `seed` (then `seed + 1` and so on, at most 64 deals).
The seed names the declarer's seat; that seat wins the bidding at the lowest
bid, plays Null Hand (not Ouvert, Skat unknown) and the baseline opponent
plays every card. The seed picks one moment of the deal:

- Stay under: a defender who plays before the declarer and a legal card for
  which the exact `null_stay_under` has an answer (absent, possible or
  certain; with a partner between, both reply readings).
- Suit exposure: the declarer before the lead (in Null the declarer only
  leads the first trick) and a held suit for which `null_low_lead_exposure`
  has an answer.

Otherwise `None`; the same seed always gives the same position. The result is
the `FreshPosition` of #584: the acting seat's permitted view, the question and
the family; answer, seed and hidden cards are not stored. Tests compare the
answers over a fixed seed range with an enumeration of the compatible
distributions (for the opening lead, of every possible Skat) and check that
the answers, partner positions and suits vary. The session offers both families as described above; the catalogue remains unchanged.

## Seeded fresh public-reading positions (#637)

`practice_deals_public::{public_following_position, sharpened_position}(seed)`
give practice in a fresh deal for `PracticeFamily::PublicReading` without a
catalogue case. Each draws the deal of `seed` (then `seed + 1` and so on, at
most 64 deals) and the baseline opponent plays every seat. The seed picks one
moment of the deal before a lead in a non-Ouvert Farbspiel or Grand, a side
suit and a seat:

- `public_following_position`: any seat for which `public_following` has an
  answer (absent, possible or certain).
- `sharpened_position`: only a seat whose answer the viewer's own cards (for a
  declarer, also the own discard) change, per `sharpened_by_own_cards`.

Otherwise `None`; the same seed always gives the same position. The result is
the `FreshPosition` of #584: the acting seat's permitted view, the question and
the family; answer, seed and hidden cards are not stored. Tests compare the
public and own-card answers over a fixed seed range with a plain enumeration of
every compatible distribution (Skat or discard as an unknown place) and check
that games, suits, seats and answers vary. The catalogue is unchanged; the app offers
`public_following_position` (see [fresh sessions](#fresh-practice-sessions-587-642-653-654-655)),
`sharpened_position` not yet.

## Seeded fresh trick-news and follow-suit positions (#638)

`practice_deals_reading::{trick_news_position, follow_suit_position}(seed)`
give practice in a fresh deal for `PracticeFamily::TrickNews` and
`FollowSuit` without a catalogue case. Each draws the deal of `seed` (then
`seed + 1` and so on, at most 64 deals); the baseline opponent bids and plays
every card, so any non-Ouvert Farbspiel or Grand can arise. The seed picks one
moment of the deal at which the seat to move leads a trick:

- Trick news: at least one trick is completed and the exact `trick_news` has
  an answer; the question names the number of completed tricks.
- Follow suit: a side suit and one of the two other seats for which the exact
  `can_follow` has an answer (absent, possible or certain).

Otherwise `None`; the same seed always gives the same position. The result is
the `FreshPosition` of #584: the leader's permitted view, the question and the
family; answer, seed and hidden cards are not stored. Tests compare the answers
over a fixed seed range with an enumeration of the compatible distributions
(voids from the trick cards, Trumpf ranges before and after the trick) and
check that the answers, suits and seats vary. The session offers both families as described above; the catalogue remains unchanged.

## Seeded fresh trick-safety and partner-lead positions (#639)

`practice_deals_safety::{trick_safety_position, partner_lead_position}(seed)`
give practice in a fresh deal for `PracticeFamily::TrickSafety` and
`PartnerLead` without a catalogue case. Each draws the deal of `seed` (then
`seed + 1` and so on, at most 64 deals) and the baseline opponent plays every
card. The seed picks one moment of the deal:

- Trick safety: the declarer of a non-Ouvert Farbspiel or Grand who leads or
  plays second, a legal own card and a way of beating it (any, higher card,
  Stechen) for which the exact `trick_safety` has an answer.
- Partner lead: a defender of a non-Ouvert Farbspiel or Grand who leads a
  fresh trick and a legal card for which the exact `partner_takes` has an
  answer.

Otherwise `None`; the same seed always gives the same position. The result is
the `FreshPosition` of #584: the acting seat's permitted view, the question and
the family; answer, seed and hidden cards are not stored. Tests compare the
answers over a fixed seed range with an independent enumeration of the
compatible distributions (higher card or Stechen by later defenders; every
legal pair of plays of the two later seats) and check that the answers, ways
of beating, trick positions and seats vary. The catalogue is unchanged; the app offers
both (see [fresh sessions](#fresh-practice-sessions-587-642-653-654-655)).

## Seeded fresh remaining-Trumpf and proven-void positions (#681)

`practice_deals_counting::{remaining_trumpf_position,
proven_void_position}(seed)` give practice in a fresh deal for the two
original counting families without a catalogue case. Each draws the deal of
`seed` (then `seed + 1` and so on, at most 64 deals), plays it with the
baseline opponent on every seat and takes the moments at which the seat to
play, declarer or defender, has a completed trick behind it in a non-Ouvert
Farbspiel or Grand. The seed picks one supported moment of the deal.

- Remaining Trumpf: the catalogue's question for all Trumpf of the game minus
  own Trumpf, played Trumpf and a known own Skat. Trumpf in an unknown Skat
  count, and no holder is assigned. Zero outside occurs.
- Proven voids: the catalogue's question for a named follow class; a seat
  counts only if it failed to follow that class when it was led (a Bube
  follows Trumpf, not its printed suit). The class has a proven void or, as
  the boundary with answer zero, another seat played a card of it to a trick
  led in another class, which proves nothing about it.

Both answers are the shared `counting::derive`. The same seed always gives the
same position; answer, seed and hidden cards are not stored. Tests compare the
answers over fixed seeds with `skat_analysis` counting and with a plain-code
count from the public tricks. The catalogue is unchanged; the app offers both
(see [fresh sessions](#fresh-practice-sessions-587-642-653-654-655)).

## My mistakes: drill from stored card moments (#743)

"Meine Fehler" in the training window replays the learner's own weaker card
plays. It is not a registry family: the catalogue's cases and generators are
fixed, reproducible positions, while this drill's positions are the learner's
own games. It lives in `training/mistakes.rs` beside the catalogue sessions.

- **Stored moment (format 33).** When the card debrief (#724, see
  [card debrief](coach.md#card-debrief-724)) names a better card, the adapter
  stores a `StoredMistake` in the history's `mistakes` list: the player's
  permitted `PlayerView` before the card (no other hand, no unseen Skat), the
  card played, the better card and the supported reason or none. Unclear
  comparisons, God Mode and same-deal practice store nothing. The id is a
  fingerprint of view and cards, so recording again changes nothing; at most
  `MAX_STORED_MISTAKES` (200) are kept, oldest dropped. Loading refuses a
  moment that is not the own seat's card turn, whose two cards are not both
  legal and different, or whose id does not match.
- **Entry.** The entry shows the count of stored positions only, no mastery
  claim, and is disabled with a line saying how positions arise when there are
  none.
- **Drill.** `MistakeSession` presents the exact stored view and the legal
  cards, with neither card named. Answering (or skipping) reveals the played
  card, the better card and the detector reason in the debrief's wording. A
  card other than the better one is not called wrong beyond that; the model
  compared only the better card with the one played.
- **Responses.** Each presentation is one `Training` attempt; its
  `MistakeEntry` rows (`Presented`, then `Answer { given, better, correct }`
  or `Skipped`) sit in `mistake_entries`, apart from catalogue and fresh
  entries, so they never count as catalogue exposure or as unseen transfer.
  They count what was answered; nothing here measures mastery.

The Godot interaction test loads `godot/tests/fixtures/own-mistakes-history.json`
(three moments; a Rust test keeps it equal to the generated history).

## Drills on the felt (#870, #871)

All themes and both "Meine Fehler" entries are played on the table
(`godot/drill.gd`), not read in the training window. The scene copies the
game's table nodes and fills and lays them out with the game's own functions:
felt, seats with names, positions and roles, contract line, the current trick
and the own fan. The game waits hidden and unchanged. The following is the
card drill; [the pre-play drills](#pre-play-theme-drills-797) answer with the
controls of the game.

- **Question.** The learner clicks a legal card or picks it with the keyboard.
  The last trick opens from its pile as in the game; "Bisherige Stiche" shows
  the earlier tricks on request. The declarer sees the own Skat, a defender
  against Null Ouvert the open hand.
- **Answer.** The trick is played to its end. The better card is framed in the
  hand and the coach panel says verdict and reason in at most three
  sentences. "Andere Karte zeigen" plays the own card and then the better one.
- **Continuation** (`training/continuation.rs`). The position is the permitted
  view, so the other seats' remaining cards come from one hypothetical deal
  consistent with it, played by the shared double-dummy solver; both lines use
  the same deal. Of up to eight deals the first in which the better card does
  better is shown. It is an example, labelled "zum Beispiel so" whenever a
  card from a hidden hand appears, not a prediction or evidence.

## Card-play theme drills (#776)

The learner picks a theme in a strong player's words and plays a drill of
real card decisions (`training/themes.rs`, `ThemeSession`). Like "Meine
Fehler" it is not a registry family: it asks for a card, never for a
counting or mechanism judgement.

| Theme (DE) | `CardTheme` | Debrief detectors |
| --- | --- | --- |
| Trumpf ziehen oder nicht | `DrawTrumpf` | `draw-trump`, `save-trump` |
| Schmieren | `Schmieren` | `feed-partner` |
| Durch den Alleinspieler spielen | `PlayThrough` | `lead-through` |
| Zehn blank / Stopper halten | `GuardTen` | `guard-ten` |
| Bis 61 und 90 zählen | `CountPoints` | `count-points` |
| Null spielen | `NullPlay` | all seven `null-*` |

- **Positions.** A drill has six positions. The learner's own stored moments
  of the theme's detector ids ([stored moments](#my-mistakes-drill-from-stored-card-moments-743),
  at most four, most recent first) come first; generated positions fill up the
  rest. A theme without own moments still has six generated ones.
- **Generated positions** come from `training/theme_table.json`, found offline
  by `cargo run --release -p skat-app --example theme_table -- FROM TO` with
  the shared analysis, never by a separate evaluator: a seeded deal is played
  by the deterministic baseline; at every card decision of every seat
  (Farbspiel, Grand, Null) `advise`, run with the live coach's seed and budget,
  must complete with a clear best card, which is the card the requested advice
  names (#881; cards rated as good as it are recorded as `close`), a weaker card must lose
  beyond the noise margin, and the paired continuations of the debrief
  (`sampled_divergences`, supported pattern) must give a reason of the theme.
  A clear best card whose plan in the requested recommendation
  ([#744](coach.md#requested-card-recommendation-720-744): draw Trumpf, feed
  the partner, keep the Zehn, lead through or toward the partner) names a
  theme is kept too, with the reason of the same name and the analysis' last
  card as the weaker one. From deal seed 1,000,000 on the playout varies every
  fourth card, so positions the baseline never reaches occur. An entry stores deal seed, step, both cards, the close cards and the reason;
  opening it replays the deal (no analysis, instant). The drill seed (the
  theme's presentations so far plus one) rotates through the table, so a repeat
  brings other positions and the same history the same drill. An ignored test
  re-derives every row with the analysis; the `theme_tables` example replaces
  stale ones ([theme tables](testing.md#theme-tables)).
- **Null drill (#832).** The baseline opponent hardly ever plays Null, so
  from deal seed 2,000,000 on the playout bids and announces it: a seat with
  at most three cards at risk bids, picks up (every fourth deal plays Hand),
  puts the cards at risk away and announces Null, Ouvert on even seeds. A row
  needs at most two cards as good as the better one, and "Partner keeps the
  trick" only where the weaker card would take it from them. The drill mixes
  declarer and defender, Null and Null Ouvert. Scan new rows with
  `theme_table 2000000 2000600 null-play`. The answer sentence (`NullLine`)
  words the detector reason with the cards on the table and in the played
  tricks: stay under, shed, throw away, continue the suit.
- **Answer.** Every legal card is clickable; the drill never says which. The
  feedback names the better card, the deciding cards (the better card plus the
  cards the reason rests on: the top unseen card, the ten and its ace, the
  partner's winning card, the missing Trumpf) and one reason sentence from the
  detector. A given card the analysis rates as good as the better one is said
  to be close. It shows no estimate, sample count, disclaimer or bot level.
- **Responses.** Each presentation is a `Training` attempt with `MistakeEntry`
  rows tagged with the theme (`theme`, absent in the general own-mistake drill
  and in older files). "Mein Skat" lists per theme
  "x von y zuletzt richtig" over the last ten answers (skips excluded), the
  answers latest first as ✓/✗, and a "nochmal üben" button; counts only, no
  mastery claim. The counting-era tables show only with the developer option
  (#798).

## Pre-play theme drills (#797)

Under "Vor dem Spiel" the training offers five themes for the decisions before
the first card (`training/pre_themes.rs`, `PreSession`). Each position asks the
real decision and answers like the coach; like the card themes it is not a
registry family.

| Theme (DE) | `PreTheme` | Question | Answer (`PreAnswer`) | Source of the better answer |
| --- | --- | --- | --- | --- |
| Reizen nach Blattwert | `BidLimit` | How high do you bid with this hand? | `Limit` (bid value or pass) | `BiddingAdvice::limit` ([#731](coach.md)) |
| Hand oder aufnehmen | `HandOrSkat` | Hand or pick up the Skat? | `Hand(bool)` | hand plan: best mode, gap beyond the noise margin |
| Drücken | `Discard` | Which two cards go into the Skat? | `Discard(pair)` | [discard ranking](coach.md#discard-advice-828): named pair; a pair clearly worse exists, at most three others are not clearly worse |
| Null: welches Spiel? | `Null` | Which game do you play with this hand? | `Game` | best game of the hand plan, not close, not weak; only Null-or-trump-game choices |
| Kontra | `Kontra` | Kontra (Re) or not? | `Kontra(bool)` | `skat_coach::kontra` split, confidence `Clear` |

- **Positions.** A drill has six positions: the learner's own stored moments of
  the theme first (at most four, most recent first), generated ones fill up the
  rest. "Meine Fehler" has a second entry that replays all own pre-play moments
  of every theme.
- **Own moments.** After a game with the coach on, the listed bidding, Hand and
  declaration items of the post-game review (#760), the discard items with a
  clear gap and the Kontra decisions with a clear gap are stored with the
  permitted view of the decision (`LearningHistory::pre_moments`, learning
  format 36, at most 40, idempotent per fingerprint). A bid-limit moment needs
  the advice that explains the gap (detector `bid-over-limit` or
  `bid-passed-playable`); a declaration gap is a game moment. Nothing is
  recomputed when the drill opens.
- **Generated positions** come from `training/pre_theme_table.json`, found
  offline by `cargo run --release -p skat-app --example pre_theme_table -- FROM TO`
  with the shared analysis: a seeded deal is played by the deterministic
  baseline; at each seat's first bidding view, at the Hand decision, at the
  discard and at each Kontra decision (Kontra rules on) the analysis must
  complete with a clear answer. A generated "Null" position has Null as the
  answer, or a clearly better trump game while Null still wins at least 30 %
  or the hand looks like Null (five or more 7, 8, 9); own games count only if Null was chosen or
  better. For Re positions the replay lets a defender say Kontra as soon as
  it is legal. A drill takes turns between the answers (Kontra: each role
  with yes and no; "Null": Null and a trump game) and shuffles the order by
  its seed. An entry stores deal seed, step, seat, better
  answer, close answers, deciding cards and the reason data; opening it replays
  the deal and needs no analysis, so answers appear instantly. A test
  re-derives every row with the analysis (ignored: slow).
- **Kontra rows.** The table keeps seven positions per role and answer. After
  a change to the shared analysis, run `theme_tables`: it keeps each replaced
  row's role and answer; the ignored table test catches stale answers.
- **Table.** Seats with their last call, contract line, the own fan (twelve
  cards for Drücken) and the own Skat where it is known. The controls under the
  hand are the game's: "Passe", a picker of every bid value and "Bis … reizen";
  "Hand spielen" or "Skat aufnehmen"; two cards marked in the hand and
  confirmed; the announcement picker (the six games); "Kontra"/"Re" or not.
  Keyboard focus starts at the first control.
- **Answer.** The drill never hints. Afterwards the controls stay without
  effect and the better choice is framed: the limit, Hand or the Skat, the two
  cards, the game, the call. The coach says at most three sentences in the
  words of the live advice: a verdict, what to do and one reason from the own
  cards (`PreFeedback::cards`, read from the permitted view without sampling;
  never sample counts or seeds). A neighbouring bid value is "close". For an
  own moment the answer given in that game is added when a sentence is left.
- **Responses.** Each presentation is a `Training` attempt with `MistakeEntry`
  rows tagged `pre` (`MistakeAction::PreAnswer`). "Mein Skat" lists them
  like the card themes: "x von y zuletzt richtig", the answers latest first and
  a "nochmal üben" button.
