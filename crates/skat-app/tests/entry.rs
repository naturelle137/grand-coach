// SPDX-License-Identifier: EUPL-1.2

//! Entering a game from a real table (#794, D-84): legality per step, derived
//! hidden cards, partial entry, the review of re-entered app games and the
//! "entered" marker of the saved recording. Fixtures are the synthetic
//! recordings of `fixtures/recordings/README.md`.

use skat_app::*;
use skat_core::{Deal, Game};

fn fixture(name: &str) -> GameRecording {
    let json = match name {
        "herz" => include_str!("fixtures/recordings/herz.json"),
        "grand" => include_str!("fixtures/recordings/grand.json"),
        "null" => include_str!("fixtures/recordings/null.json"),
        _ => panic!("unknown fixture"),
    };
    serde_json::from_str(json).unwrap()
}

/// The same record as game 2: the human sits in Hinterhand and defends.
fn late(name: &str) -> GameRecording {
    let mut r = fixture(name);
    r.context.number = 2;
    r.context.dealer = PlayerId(0);
    r
}

const SMALL: Budget = Budget {
    samples: 2,
    nodes_per_task: 1_000_000,
};

fn cards(set: CardSet) -> [Card; 2] {
    let v: Vec<Card> = set.iter().collect();
    [v[0], v[1]]
}

/// What the learner remembers of a recorded game: every action of the
/// learner's seat with its cards, everything else as seen from the table.
fn steps_of(r: &GameRecording, upto: usize) -> Vec<EntryStep> {
    let learner = PlayerId::HUMAN.seat(r.context.dealer);
    let mut game = Game::from_deal(r.deal, r.rules);
    let mut steps = Vec::new();
    for &a in r.actions.iter().take(upto) {
        let seat = game.current_seat().unwrap();
        let own = seat == learner;
        let action = match a {
            Action::Bid(v) => EntryAction::Bid(v),
            Action::Hold => EntryAction::Hold,
            Action::Pass => EntryAction::Pass,
            Action::Hand => EntryAction::Hand,
            Action::TakeSkat => EntryAction::TakeSkat(own.then(|| cards(r.deal.skat()))),
            Action::Discard(c) => EntryAction::Discard(own.then(|| cards(c))),
            Action::Announce(a) => EntryAction::Announce(a),
            Action::Play(c) => EntryAction::Play(c),
            Action::Kontra => EntryAction::Kontra,
            Action::KeinKontra => EntryAction::KeinKontra,
            Action::Re => EntryAction::Re,
            Action::KeinRe => EntryAction::KeinRe,
        };
        steps.push(EntryStep { seat, action });
        game.apply(a).unwrap();
    }
    steps
}

fn start(r: &GameRecording) -> EntryGame {
    let learner = PlayerId::HUMAN.seat(r.context.dealer);
    let hand: Vec<Card> = r.deal.hand(learner).iter().collect();
    EntryGame::new(learner, &hand, r.rules.kontra_re).unwrap()
}

fn reenter(r: &GameRecording, upto: usize) -> EntryGame {
    let mut entry = start(r);
    for step in steps_of(r, upto) {
        entry
            .enter(step)
            .unwrap_or_else(|e| panic!("{step:?} refused: {e:?}"));
    }
    entry
}

fn run(coach: &mut ReplayCoach) -> ReviewSummary {
    assert!(coach.request_review());
    while let Some(job) = coach.review_job() {
        coach.finish_review(job.run(None)).unwrap();
    }
    match coach.review_status() {
        ReviewStatus::Done(s) => *s,
        other => panic!("not done: {other:?}"),
    }
}

const ALL: [&str; 3] = ["herz", "grand", "null"];

#[test]
fn entry_of_an_app_game_reproduces_the_learner_view_at_every_boundary() {
    for original in ALL
        .iter()
        .map(|n| fixture(n))
        .chain([late("herz"), late("grand")])
    {
        let learner = PlayerId::HUMAN.seat(original.context.dealer);
        let entry = reenter(&original, original.actions.len());
        let entered = entry.recording().unwrap();
        assert_eq!(entered.format, ENTERED_FORMAT);
        // Cards nobody saw (a Null game ends early) change only the Augen.
        match (entered.end, original.end) {
            (RecordingEnd::Finished(a), RecordingEnd::Finished(b)) => {
                assert_eq!((a.won, a.score), (b.won, b.score));
            }
            (a, b) => assert_eq!(a, b),
        }
        assert_eq!(entered.actions.len(), original.actions.len());
        for prefix in 0..=original.actions.len() {
            let a = original.reconstruct_privileged(prefix).unwrap();
            let b = entered.reconstruct_privileged(prefix).unwrap();
            let (mut va, mut vb) = (
                a.state.seats[learner.index()].clone(),
                b.state.seats[learner.index()].clone(),
            );
            if !entered.entered.unwrap().complete {
                // The Skat's Augen of an early-ended Null game are unseen.
                (va.result, vb.result) = (None, None);
            }
            assert_eq!(va, vb, "permitted view at {prefix}");
            let settled = |e: &&Event| !matches!(e, Event::GameFinished { .. });
            if entered.entered.unwrap().complete {
                assert_eq!(a.events, b.events);
            } else {
                assert!(
                    a.events
                        .iter()
                        .filter(settled)
                        .eq(b.events.iter().filter(settled))
                );
            }
        }
    }
}

/// The score sheet of `r` as the learner reads it off the table.
fn sheet_of(r: &GameRecording) -> Option<EntrySeries> {
    let SeriesLength::Fixed(length) = r.context.session.series else {
        return None;
    };
    let totals = if r.context.number == 1 {
        [0; 3]
    } else {
        r.context.totals?
    };
    Some(EntrySeries {
        totals,
        games_after: length - r.context.number as u16,
    })
}

fn reenter_with(r: &GameRecording, series: Option<EntrySeries>) -> GameRecording {
    let mut entry = reenter(r, r.actions.len());
    entry.set_series(series).unwrap();
    entry.recording().unwrap()
}

/// The fixture as a later game of a series, with its stored totals.
fn later(mut r: GameRecording, number: u32, totals: [i32; 3]) -> GameRecording {
    r.context.number = number;
    r.context.dealer = PlayerId(((number + 1) % 3) as u8);
    r.context.session.series = SeriesLength::Fixed(number as u16 + 2);
    r.context.totals = Some(totals);
    r
}

fn assert_same_review(app_game: &GameRecording, entered: &GameRecording) -> ReviewSummary {
    let mut app = ReplayCoach::open(app_game, SMALL).unwrap();
    let mut club = ReplayCoach::open(entered, SMALL).unwrap();
    assert_eq!(app.decisions(), club.decisions());
    let a = run(&mut app);
    let b = run(&mut club);
    // Nobody types in the game number; an entered game counts its seat's.
    let same_number = |s: &ReviewSummary| {
        let mut json = serde_json::to_string(s).unwrap();
        for number in [app_game.context.number, entered.context.number] {
            json = json.replace(&format!("\"game_number\":{number},"), "\"game_number\":0,");
        }
        json
    };
    assert_eq!(
        same_number(&a),
        same_number(&b),
        "same review from the learner's permitted view"
    );
    if app_game.context.number == entered.context.number {
        assert_eq!(app.take_review_record().unwrap().moments, {
            club.take_review_record().unwrap().moments
        });
    }
    b
}

#[test]
fn entry_review_of_a_reentered_game_equals_the_app_review() {
    for original in [
        fixture("herz"),
        fixture("null"),
        later(fixture("herz"), 4, [120, -30, 90]),
        later(fixture("herz"), 5, [40, 300, -60]),
    ] {
        let entered = reenter_with(&original, sheet_of(&original));
        let summary = assert_same_review(&original, &entered);
        assert!(!summary.single_game);
    }
}

#[test]
fn entry_without_the_score_sheet_is_reviewed_as_a_single_game() {
    // The learner gives no standing (#913): the review says so, for every seat.
    for original in [fixture("herz"), late("herz")] {
        let entered = reenter_with(&original, None);
        assert_eq!(entered.context.totals, None);
        let mut review = ReplayCoach::open(&entered, SMALL).unwrap();
        assert!(run(&mut review).single_game);
    }
}

#[test]
fn entry_series_is_kept_in_the_saved_recording_and_is_no_step() {
    let original = late("herz");
    let mut entry = reenter(&original, original.actions.len());
    let series = EntrySeries {
        totals: [-45, 210, 0],
        games_after: 0,
    };
    entry.set_series(Some(series)).unwrap();
    let recording = entry.recording().unwrap();
    assert_eq!(recording.context.totals, Some(series.totals));
    assert_eq!(recording.context.number, 2);
    assert_eq!(recording.context.session.series, SeriesLength::Fixed(2));
    let json = serde_json::to_string(&recording).unwrap();
    let opened: GameRecording = serde_json::from_str(&json).unwrap();
    assert!(opened.reconstruct_privileged(opened.actions.len()).is_ok());
    assert_eq!(opened, recording);
    entry.undo().unwrap();
    assert_eq!(
        entry.recording().unwrap().context.totals,
        Some(series.totals)
    );
    for wrong in [
        EntrySeries {
            totals: [0, 100_000, 0],
            games_after: 1,
        },
        EntrySeries {
            totals: [0; 3],
            games_after: 100,
        },
    ] {
        assert_eq!(
            entry.set_series(Some(wrong)),
            Err(EntryError::SeriesInvalid)
        );
    }
    assert_eq!(
        entry.recording().unwrap().context.totals,
        Some(series.totals)
    );
    entry.set_series(None).unwrap();
    assert_eq!(entry.recording().unwrap().context.totals, None);
}

#[test]
fn entry_derives_the_hidden_cards_once_all_tricks_are_in() {
    // Herz game, the learner declares: the opponents' hands are what they played.
    let original = fixture("herz");
    let entry = reenter(&original, original.actions.len());
    let derived = entry.derived().expect("every trick entered");
    for seat in Seat::ALL {
        if seat == PlayerId::HUMAN.seat(original.context.dealer) {
            continue;
        }
        let mut played: Vec<Card> = derived.hands[seat.index()].clone();
        played.sort();
        let mut dealt: Vec<Card> = original.deal.hand(seat).iter().collect();
        dealt.sort();
        assert_eq!(played, dealt);
    }
    // The learner defends: the unplayed pair is the declarer's discard.
    let late = late("herz");
    let entry = reenter(&late, late.actions.len());
    let derived = entry.derived().unwrap();
    let discard = late.actions.iter().find_map(|a| match a {
        Action::Discard(c) => Some(*c),
        _ => None,
    });
    let mut skat = derived.skat.clone();
    skat.sort();
    let mut expected: Vec<Card> = discard.unwrap().iter().collect();
    expected.sort();
    assert_eq!(skat, expected);
    assert!(entry.recording().unwrap().entered.unwrap().complete);
}

#[test]
fn entry_partial_game_yields_pre_play_and_entered_trick_review() {
    let original = late("herz");
    // Bidding, Hand/pickup, announcement and the first three tricks.
    let upto = original
        .actions
        .iter()
        .position(|a| matches!(a, Action::Announce(_)))
        .unwrap()
        + 1
        + 9;
    let entry = reenter(&original, upto);
    assert_eq!(entry.derived(), None, "rest unknown");
    let recording = entry.recording().unwrap();
    assert_eq!(recording.end, RecordingEnd::InProgress);
    assert_eq!(
        recording.entered,
        Some(EnteredInfo {
            bid_sequence: true,
            complete: false
        })
    );
    let mut coach = ReplayCoach::open(&recording, SMALL).unwrap();
    assert!(coach.review_unavailable().is_none());
    assert!(
        coach.decisions().iter().any(|d| d.phase == Phase::Reizen),
        "the pre-play decisions are reviewed"
    );
    assert!(coach.decisions().iter().any(|d| d.phase == Phase::Spiel));
    let summary = run(&mut coach);
    assert_eq!(summary.end, ReviewEnd::Finished);
    assert_eq!(summary.unavailable, 0);
    // No hindsight into placeholders.
    coach.set_perspective(ReplayPerspective::Hindsight);
    coach.select(Some(0));
    let job = coach.request().unwrap();
    assert_eq!(job.perspective(), ReplayPerspective::Historical);
    assert!(!job.sees_all_cards());
}

#[test]
fn entry_bid_result_only_is_marked_and_not_reviewed_as_the_learners_bids() {
    for (seat, value) in [
        (Seat::Vorhand, 18),
        (Seat::Mittelhand, 33),
        (Seat::Hinterhand, 264),
    ] {
        let hand: Vec<Card> = Deal::from_seed(3).hand(Seat::Mittelhand).iter().collect();
        let mut entry = EntryGame::new(Seat::Mittelhand, &hand, false).unwrap();
        entry.enter_bid_result(seat, value).unwrap();
        let view = entry.view();
        assert_eq!((view.declarer, view.bid), (Some(seat), value));
        assert!(view.bid_result_only);
        assert_eq!(view.phase, Phase::SkatAufnahme);
        let recording = entry.recording().unwrap();
        assert!(!recording.entered.unwrap().bid_sequence);
        let coach = ReplayCoach::open(&recording, SMALL).unwrap();
        assert!(coach.decisions().is_empty(), "bids are synthesised");
        // One undo removes the whole synthesised bidding.
        entry.undo().unwrap();
        assert_eq!(entry.view().steps, 0);
    }
    let hand: Vec<Card> = Deal::from_seed(3).hand(Seat::Vorhand).iter().collect();
    let mut entry = EntryGame::new(Seat::Vorhand, &hand, false).unwrap();
    assert!(matches!(
        entry.enter_bid_result(Seat::Vorhand, 19),
        Err(EntryError::Rule(RuleError::InvalidBidValue { value: 19 }))
    ));
    assert_eq!(entry.view().steps, 0, "refused entry changes nothing");
}

/// The learner is Mittelhand and defends; Vorhand declares a Herz game.
fn defender_entry() -> (EntryGame, Vec<Card>) {
    let r = late("herz"); // human Hinterhand
    let mut entry = start(&r);
    let steps = steps_of(&r, r.actions.len());
    let announce = steps
        .iter()
        .position(|s| matches!(s.action, EntryAction::Announce(_)))
        .unwrap();
    for s in &steps[..=announce] {
        entry.enter(*s).unwrap();
    }
    let hand = r.deal.hand(Seat::Hinterhand).iter().collect();
    (entry, hand)
}

#[test]
fn entry_checks_each_step_live() {
    let (mut entry, hand) = defender_entry();
    let view = entry.view();
    assert_eq!(view.phase, Phase::Spiel);
    assert_eq!(view.expected, Some(Seat::Vorhand));
    let other = view.playable[0];
    // Wrong seat order.
    assert_eq!(
        entry.enter(EntryStep {
            seat: Seat::Mittelhand,
            action: EntryAction::Play(other)
        }),
        Err(EntryError::WrongSeat {
            expected: Seat::Vorhand,
            found: Seat::Mittelhand
        })
    );
    // A card of the learner's own hand at another seat.
    assert_eq!(
        entry.enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::Play(hand[0])
        }),
        Err(EntryError::CardInOwnHand { card: hand[0] })
    );
    entry
        .enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::Play(other),
        })
        .unwrap();
    // A card used twice.
    assert_eq!(
        entry.enter(EntryStep {
            seat: Seat::Mittelhand,
            action: EntryAction::Play(other)
        }),
        Err(EntryError::CardUsedTwice { card: other })
    );
    // A bid after the bidding is impossible.
    assert!(matches!(
        entry.enter(EntryStep {
            seat: Seat::Mittelhand,
            action: EntryAction::Bid(20)
        }),
        Err(EntryError::Rule(RuleError::UnexpectedAction { .. }))
    ));
}

#[test]
fn entry_refuses_what_the_learner_cannot_have_played() {
    let (mut entry, _) = defender_entry();
    let r = late("herz");
    let own = r.deal.hand(Seat::Hinterhand);
    let plays: Vec<EntryStep> = steps_of(&r, r.actions.len())
        .into_iter()
        .filter(|s| matches!(s.action, EntryAction::Play(_)))
        .collect();
    let mut checked = false;
    let mut mine = CardSet::EMPTY;
    let mut seen = CardSet::EMPTY;
    for step in plays {
        let view = entry.view();
        if step.seat == Seat::Hinterhand && !checked {
            let remaining = own.difference(mine);
            if let Some(illegal) = remaining.iter().find(|c| !view.playable.contains(c)) {
                // The learner holds a card they must not play: follow suit.
                assert!(matches!(
                    entry.enter(EntryStep {
                        seat: Seat::Hinterhand,
                        action: EntryAction::Play(illegal)
                    }),
                    Err(EntryError::MustFollowSuit { .. })
                ));
                // A card the learner does not hold.
                let foreign = (0..32)
                    .filter_map(Card::from_index)
                    .find(|c| !own.contains(*c) && !seen.contains(*c))
                    .unwrap();
                assert!(matches!(
                    entry.enter(EntryStep {
                        seat: Seat::Hinterhand,
                        action: EntryAction::Play(foreign)
                    }),
                    Err(EntryError::CardNotInHand { .. })
                ));
                checked = true;
            }
        }
        if let EntryAction::Play(c) = step.action {
            seen.insert(c);
            if step.seat == Seat::Hinterhand {
                mine.insert(c);
            }
        }
        entry.enter(step).unwrap();
    }
    assert!(checked, "the game has a trick the learner must follow");
}

#[test]
fn entry_remembers_a_seat_that_showed_void() {
    // Grand (jacks only trump), learner Vorhand. Mittelhand does not follow a
    // Kreuz lead, so cannot later play Kreuz.
    let hand: Vec<Card> = [
        (Suit::Kreuz, Rank::Ass),
        (Suit::Kreuz, Rank::Zehn),
        (Suit::Pik, Rank::Ass),
        (Suit::Pik, Rank::Zehn),
        (Suit::Herz, Rank::Ass),
        (Suit::Herz, Rank::Zehn),
        (Suit::Karo, Rank::Ass),
        (Suit::Karo, Rank::Zehn),
        (Suit::Karo, Rank::Koenig),
        (Suit::Karo, Rank::Dame),
    ]
    .iter()
    .map(|&(s, r)| Card::new(s, r))
    .collect();
    let mut entry = EntryGame::new(Seat::Vorhand, &hand, false).unwrap();
    let s = |seat, action| EntryStep { seat, action };
    use EntryAction::*;
    for step in [
        s(Seat::Mittelhand, Pass),
        s(Seat::Hinterhand, Pass),
        s(Seat::Vorhand, Bid(18)),
        s(Seat::Vorhand, Hand),
        s(
            Seat::Vorhand,
            Announce(Announcement::plain(GameType::Grand)),
        ),
        s(Seat::Vorhand, Play(Card::new(Suit::Kreuz, Rank::Ass))),
        s(Seat::Mittelhand, Play(Card::new(Suit::Pik, Rank::Sieben))),
        s(Seat::Hinterhand, Play(Card::new(Suit::Kreuz, Rank::Sieben))),
        s(Seat::Vorhand, Play(Card::new(Suit::Pik, Rank::Ass))),
    ] {
        entry
            .enter(step)
            .unwrap_or_else(|e| panic!("{step:?}: {e:?}"));
    }
    assert_eq!(entry.view().expected, Some(Seat::Mittelhand));
    // Mittelhand showed void in Kreuz: Kreuz cannot appear again.
    let kreuz = Card::new(Suit::Kreuz, Rank::Acht);
    assert!(!entry.view().playable.contains(&kreuz));
    assert_eq!(
        entry.enter(s(Seat::Mittelhand, Play(kreuz))),
        Err(EntryError::ShownVoid {
            seat: Seat::Mittelhand,
            card: kreuz
        })
    );
    entry
        .enter(s(
            Seat::Mittelhand,
            Play(Card::new(Suit::Pik, Rank::Sieben)),
        ))
        .expect_err("already played");
}

#[test]
fn entry_declarer_must_name_the_skat_and_the_discard() {
    let r = fixture("herz");
    let mut entry = start(&r);
    let steps = steps_of(&r, r.actions.len());
    let take = steps
        .iter()
        .position(|s| matches!(s.action, EntryAction::TakeSkat(_)))
        .unwrap();
    for s in &steps[..take] {
        entry.enter(*s).unwrap();
    }
    assert_eq!(
        entry.enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::TakeSkat(None)
        }),
        Err(EntryError::SkatRequired)
    );
    let own = r.deal.hand(Seat::Vorhand).iter().next().unwrap();
    assert_eq!(
        entry.enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::TakeSkat(Some([own, own]))
        }),
        Err(EntryError::SkatInvalid)
    );
    entry.enter(steps[take]).unwrap();
    assert_eq!(
        entry.enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::Discard(None)
        }),
        Err(EntryError::DiscardRequired)
    );
    let view = entry.view();
    assert_eq!(view.discard_from.len(), 12);
    // An opponent's Skat is not known to the learner.
    let (mut defender, _) = {
        let late = late("herz");
        let mut e = start(&late);
        let steps = steps_of(&late, late.actions.len());
        let take = steps
            .iter()
            .position(|s| matches!(s.action, EntryAction::TakeSkat(_)))
            .unwrap();
        for s in &steps[..take] {
            e.enter(*s).unwrap();
        }
        (e, ())
    };
    let pair = [
        Card::new(Suit::Pik, Rank::Sieben),
        Card::new(Suit::Pik, Rank::Neun),
    ];
    assert_eq!(
        defender.enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::TakeSkat(Some(pair))
        }),
        Err(EntryError::SkatNotKnown)
    );
}

#[test]
fn entry_ouvert_defence_needs_the_whole_game() {
    let r = late("grand"); // Hand Ouvert grand, the learner defends
    let steps = steps_of(&r, r.actions.len());
    let announce = steps
        .iter()
        .position(|s| matches!(s.action, EntryAction::Announce(_)))
        .unwrap();
    let partial = reenter(&r, announce + 4);
    assert_eq!(
        partial.recording().unwrap_err(),
        EntryError::OuvertHandUnknown
    );
    let whole = reenter(&r, r.actions.len());
    assert!(whole.recording().unwrap().entered.unwrap().complete);
}

#[test]
fn entry_games_save_as_marked_recordings_and_reopen() {
    let original = fixture("herz");
    let recording = reenter(&original, original.actions.len())
        .recording()
        .unwrap();
    let json = serde_json::to_string(&recording).unwrap();
    assert!(json.contains("\"entered\""));
    assert!(
        !serde_json::to_string(&original)
            .unwrap()
            .contains("entered")
    );
    let dir = std::env::temp_dir().join(format!("grand-coach-entry-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("club.json");
    let _ = std::fs::remove_file(&path);
    recording.save_local_new(&path).unwrap();
    assert_eq!(
        recording.save_local_new(&path),
        Err(RecordingFileError::AlreadyExists)
    );
    let opened = GameRecording::open_local(&path).unwrap();
    assert_eq!(opened, recording);
    std::fs::remove_dir_all(&dir).unwrap();
    // An app recording carrying the marker, or an entered one without it, is refused.
    let mut forged = original.clone();
    forged.entered = recording.entered;
    assert!(forged.reconstruct_privileged(forged.actions.len()).is_err());
    let mut unmarked = recording.clone();
    unmarked.entered = None;
    assert!(
        unmarked
            .reconstruct_privileged(unmarked.actions.len())
            .is_err()
    );
}

#[test]
fn entry_moments_are_kept_apart_from_app_statistics() {
    let original = late("herz");
    let recording = reenter(&original, original.actions.len())
        .recording()
        .unwrap();
    let mut coach = ReplayCoach::open(&recording, SMALL).unwrap();
    assert!(coach.club_record().is_none(), "not before the review");
    run(&mut coach);
    let review = coach.take_review_record().unwrap();
    assert!(review.entered);
    let mut history = LearningHistory::new();
    assert_eq!(history.record_strategic(&review), Ok(true));
    assert_eq!(history.strategic_overview().reviews, 0);
    assert_eq!(history.entered_overview().reviews, 1);
    let club = coach.club_record().unwrap();
    if let Some(record) = &club.post_game {
        assert_eq!(history.record_post_game(record), Ok(true));
        assert_eq!(history.record_post_game(record), Ok(false));
    }
    for m in &club.mistakes {
        assert_eq!(history.record_mistake(m), Ok(true));
    }
    // The app game itself is not an entered review.
    let mut app = ReplayCoach::open(&original, SMALL).unwrap();
    run(&mut app);
    assert!(app.club_record().is_none());
    assert!(!app.take_review_record().unwrap().entered);
}

#[test]
fn entry_messages_exist_for_every_error() {
    let errors = [
        EntryError::HandSize { found: 3 },
        EntryError::AlreadyStarted,
        EntryError::WrongSeat {
            expected: Seat::Vorhand,
            found: Seat::Mittelhand,
        },
        EntryError::GameOver,
        EntryError::SkatRequired,
        EntryError::Inconsistent,
        EntryError::SeriesInvalid,
        EntryError::Rule(RuleError::KontraNotAllowed),
    ];
    for e in errors {
        assert!(e.message().0.starts_with("entry-error-") || e.message().0.starts_with("error-"));
    }
}

/// A deterministic random legal game of the core.
fn random_game(seed: u64, kontra_re: bool) -> GameRecording {
    let deal = Deal::from_seed(seed);
    let rules = RuleConfig { kontra_re };
    let mut game = Game::from_deal(deal, rules);
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut actions = Vec::new();
    while game.current_seat().is_some() {
        let legal = game.legal_actions();
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // Prefer passing early so most games are played.
        let pick = (state >> 33) as usize % legal.len();
        let action = if game.phase() == Phase::Reizen && !state.is_multiple_of(3) {
            *legal.last().unwrap()
        } else {
            legal[pick]
        };
        game.apply(action).unwrap();
        actions.push(action);
    }
    let mut r: GameRecording = fixture("herz");
    r.seed = seed;
    r.deal = deal;
    r.rules = rules;
    r.context.session.kontra_re = kontra_re;
    r.actions = actions;
    r.end = match game.phase() {
        Phase::Eingepasst => RecordingEnd::Eingepasst,
        _ => RecordingEnd::Finished(*game.result().unwrap()),
    };
    r
}

#[test]
fn entry_random_games_reenter_from_every_seat_and_prefix() {
    let mut played = 0;
    for seed in 0..120u64 {
        let original = random_game(seed, seed % 2 == 0);
        if original.end == RecordingEnd::Eingepasst {
            continue;
        }
        played += 1;
        for (number, dealer) in [(1, 2), (2, 0), (3, 1)] {
            let mut r = original.clone();
            r.context.number = number;
            r.context.dealer = PlayerId(dealer);
            let learner = PlayerId::HUMAN.seat(r.context.dealer);
            for upto in [r.actions.len(), r.actions.len() / 2, 3] {
                let entry = reenter(&r, upto);
                let entered = entry.recording().unwrap_or_else(|e| {
                    // Only an Ouvert defence needs the whole game.
                    assert_eq!(e, EntryError::OuvertHandUnknown, "seed {seed}");
                    entry.view();
                    GameRecording::clone(&r)
                });
                if entered.format != ENTERED_FORMAT {
                    continue;
                }
                assert_eq!(entered.actions.len(), upto);
                let a = r.reconstruct_privileged(upto).unwrap();
                let b = entered.reconstruct_privileged(upto).unwrap();
                let (mut va, mut vb) = (
                    a.state.seats[learner.index()].clone(),
                    b.state.seats[learner.index()].clone(),
                );
                (va.result, vb.result) = (None, None);
                assert_eq!(va, vb, "seed {seed} seat {learner:?} prefix {upto}");
                if upto == r.actions.len() && entry.derived().is_some() {
                    let derived = entry.derived().unwrap();
                    for seat in Seat::ALL {
                        let mut got = derived.hands[seat.index()].clone();
                        got.sort();
                        let mut dealt: Vec<Card> = if seat == learner {
                            got.clone()
                        } else {
                            r.deal.hand(seat).iter().collect()
                        };
                        dealt.sort();
                        if seat != learner && r.actions.iter().any(|a| matches!(a, Action::Hand)) {
                            assert_eq!(got, dealt, "seed {seed}");
                        }
                    }
                }
            }
        }
    }
    assert!(played > 20, "enough played games: {played}");
}

#[test]
fn entry_partial_game_offers_no_practice_deal() {
    let original = late("herz");
    let session = Session::new(SessionConfig::default());
    let partial = reenter(&original, original.actions.len() - 9)
        .recording()
        .unwrap();
    assert_eq!(
        session.start_practice(&partial).err(),
        Some(RecordingError::IncompleteEntry)
    );
    let whole = reenter(&original, original.actions.len())
        .recording()
        .unwrap();
    assert!(session.start_practice(&whole).is_ok());
}

/// Where the `n`-th card (from 0) stands in the log.
fn play_index(entry: &EntryGame, n: usize) -> usize {
    entry
        .view()
        .log
        .iter()
        .enumerate()
        .filter(|(_, s)| matches!(s.action, EntryAction::Play(_)))
        .nth(n)
        .unwrap()
        .0
}

fn played(entry: &EntryGame, n: usize) -> Card {
    match entry.view().log[play_index(entry, n)].action {
        EntryAction::Play(c) => c,
        other => panic!("not a card: {other:?}"),
    }
}

#[test]
fn entry_replacing_any_card_keeps_every_later_step() {
    for seed in 0..12 {
        let original = random_game(seed, false);
        let good = reenter(&original, original.actions.len());
        let steps = good.view().log;
        for (index, step) in steps.iter().enumerate() {
            if !matches!(step.action, EntryAction::Play(_)) {
                continue;
            }
            for card in good.view_before(index).playable.into_iter().take(4) {
                if step.action == EntryAction::Play(card) {
                    continue;
                }
                let mut entry = good.clone();
                if entry.replace(index, EntryAction::Play(card)).is_err() {
                    assert_eq!(entry, good, "a refused correction changes nothing");
                    continue;
                }
                let view = entry.view();
                let kept = view.blocked.map_or(0, |b| b.kept);
                assert_eq!(view.log.len() + kept, steps.len(), "nothing lost");
                assert_eq!(view.log[index].action, EntryAction::Play(card));
                entry.replace(index, step.action).unwrap();
                assert_eq!(entry.view(), good.view(), "seed {seed} step {index}");
            }
        }
    }
}

#[test]
fn entry_two_swapped_cards_take_two_corrections_and_match_a_correct_entry() {
    let original = fixture("grand");
    let good = reenter(&original, original.actions.len());
    let run_review = |entry: &EntryGame| {
        let mut coach = ReplayCoach::open(&entry.recording().unwrap(), SMALL).unwrap();
        run(&mut coach)
    };
    // The card of a later trick is typed where an early one belongs.
    let mut blocked_seen = 0;
    for early in 0..6 {
        for late in 6..27 {
            let (mut entry, wrong) = (good.clone(), played(&good, late));
            let index = play_index(&entry, early);
            if entry.replace(index, EntryAction::Play(wrong)).is_err() {
                continue;
            }
            let Some(block) = entry.view().blocked else {
                continue;
            };
            blocked_seen += 1;
            assert!(block.kept > 0 && block.trick.is_some() && !block.waiting);
            // Put the early card right again; the kept steps return.
            entry
                .replace(index, EntryAction::Play(played(&good, early)))
                .unwrap();
            assert_eq!(entry.view(), good.view());
            assert_eq!(entry.recording().unwrap(), good.recording().unwrap());
            if blocked_seen == 1 {
                assert_eq!(run_review(&entry), run_review(&good));
            }
        }
    }
    assert!(blocked_seen > 0, "some swap has to block a later step");
}

#[test]
fn entry_blocked_step_is_corrected_from_there() {
    // Enter a game with two cards of the own seat exchanged by mistake, then
    // type the right one at the step the screen names.
    let original = fixture("grand");
    let good = reenter(&original, original.actions.len());
    let index = play_index(&good, 0);
    let mut fixed = 0;
    for late in 3..27 {
        let mut entry = good.clone();
        let wrong = played(&good, late);
        if entry.replace(index, EntryAction::Play(wrong)).is_err() {
            continue;
        }
        let Some(block) = entry.view().blocked else {
            continue;
        };
        if block.error != (EntryError::CardUsedTwice { card: wrong }) {
            continue;
        }
        let view = entry.view();
        let step = EntryStep {
            seat: view.expected.unwrap(),
            action: EntryAction::Play(played(&good, 0)),
        };
        if entry.enter(step).is_ok() && entry.view().blocked.is_none() {
            assert_eq!(entry.view().steps, good.view().steps);
            fixed += 1;
        }
    }
    assert!(fixed > 0);
}

#[test]
fn entry_undo_takes_a_correction_back_as_a_whole() {
    let original = fixture("herz");
    let good = reenter(&original, original.actions.len());
    let announce = good
        .view()
        .log
        .iter()
        .position(|s| matches!(s.action, EntryAction::Announce(_)))
        .unwrap();
    let mut entry = good.clone();
    let null = Announcement::plain(GameType::Null);
    entry
        .replace(announce, EntryAction::Announce(null))
        .unwrap();
    assert_eq!(entry.view().announcement, Some(null));
    let kept = entry.view().blocked.map_or(0, |b| b.kept);
    assert_eq!(entry.view().steps + kept, good.view().steps);
    entry.undo().unwrap();
    assert_eq!(entry.view(), good.view());
}

#[test]
fn entry_discard_and_skat_can_be_replaced() {
    let original = fixture("herz"); // the learner declares with the Skat
    let good = reenter(&original, original.actions.len());
    let view = good.view();
    let discard = view
        .log
        .iter()
        .position(|s| matches!(s.action, EntryAction::Discard(_)))
        .unwrap();
    let from = good.view_before(discard).discard_from;
    let mut refused = 0;
    let mut kept = 0;
    for (a, &first) in from.iter().enumerate() {
        for &second in &from[a + 1..] {
            let mut entry = good.clone();
            let action = EntryAction::Discard(Some([first, second]));
            match entry.replace(discard, action) {
                Err(_) => refused += 1,
                Ok(()) => {
                    let after = entry.view();
                    let later = after.blocked.map_or(0, |b| b.kept);
                    assert_eq!(after.log.len() + later, view.log.len());
                    kept += later;
                    entry.replace(discard, view.log[discard].action).unwrap();
                    assert_eq!(entry.view(), view);
                }
            }
        }
    }
    assert_eq!(refused, 0);
    assert!(kept > 0, "discarding a played card blocks that card");
    // Turned into a Hand game, the discard is named, not dropped.
    let pickup = discard - 1;
    let mut entry = good.clone();
    entry.replace(pickup, EntryAction::Hand).unwrap();
    let block = entry.view().blocked.unwrap();
    assert!(matches!(block.action, EntryAction::Discard(_)) && !block.waiting);
    entry.remove(entry.view().log.len()).unwrap();
    assert_eq!(entry.view().hand_game, Some(true));
    assert!(
        entry
            .view()
            .log
            .iter()
            .all(|s| !matches!(s.action, EntryAction::Discard(_)))
    );
}

#[test]
fn entry_hand_card_can_be_replaced() {
    let original = late("herz");
    let good = reenter(&original, original.actions.len());
    // A card the learner never played (the rest stays unknown).
    let entry = reenter(&original, 12);
    let mut entry = entry;
    let used: CardSet = entry.view().tricks.iter().flatten().map(|p| p.1).collect();
    let old = entry
        .view()
        .hand
        .into_iter()
        .find(|&c| !used.contains(c))
        .unwrap();
    let new = CardSet::ALL
        .iter()
        .find(|&c| !good.view().hand.contains(&c) && !used.contains(c))
        .unwrap();
    let before = entry.clone();
    entry.replace_hand(old, new).unwrap();
    let view = entry.view();
    assert!(view.hand.contains(&new) && !view.hand.contains(&old));
    assert_eq!(
        view.log.len() + view.blocked.map_or(0, |b| b.kept),
        before.view().log.len()
    );
    entry.replace_hand(new, old).unwrap();
    assert_eq!(entry.view(), before.view());
    assert_eq!(
        entry.replace_hand(new, old),
        Err(EntryError::CardNotInHand { card: new })
    );
}

#[test]
fn entry_bidding_result_and_sequence_can_be_replaced_with_later_steps_kept() {
    let original = late("herz");
    let mut entry = reenter(&original, original.actions.len());
    let full = entry.view();
    let after_bidding = full.log.iter().filter(|s| {
        !matches!(
            s.action,
            EntryAction::Bid(_) | EntryAction::Hold | EntryAction::Pass
        )
    });
    let after_bidding = after_bidding.count();
    let declarer = full.declarer.unwrap();
    entry.replace_bid_result(declarer, full.bid).unwrap();
    let view = entry.view();
    assert!(view.bid_result_only && view.blocked.is_none());
    assert_eq!(view.tricks, full.tricks);
    assert_eq!(view.log.len(), view.synthesized + after_bidding);
    entry.reopen_bidding();
    let view = entry.view();
    let block = view.blocked.unwrap();
    assert!(block.waiting);
    assert_eq!(
        entry.recording(),
        Err(block.error),
        "kept steps are not dropped"
    );
    assert_eq!((view.steps, block.kept), (0, after_bidding));
    for step in full.log.iter().take(full.log.len() - after_bidding) {
        entry.enter(*step).unwrap();
    }
    assert_eq!(entry.view(), full);
}

#[test]
fn entry_bid_result_names_the_way_to_a_defenders_kontra() {
    let deal = Deal::from_seed(3);
    let hand: Vec<Card> = deal.hand(Seat::Vorhand).iter().collect();
    let mut entry = EntryGame::new(Seat::Vorhand, &hand, true).unwrap();
    // Hinterhand wins: by the result alone neither defender may say Kontra.
    entry.enter_bid_result(Seat::Hinterhand, 20).unwrap();
    assert!(entry.view().kontra_needs_sequence);
    let announce = |entry: &mut EntryGame| {
        entry
            .enter(EntryStep {
                seat: Seat::Hinterhand,
                action: EntryAction::Hand,
            })
            .unwrap();
        entry
            .enter(EntryStep {
                seat: Seat::Hinterhand,
                action: EntryAction::Announce(Announcement::plain(GameType::Grand)),
            })
            .unwrap();
    };
    announce(&mut entry);
    assert!(!entry.view().legal.contains(&EntryAction::Kontra));
    // The sequence in which Vorhand held does allow it, keeping the game.
    entry.reopen_bidding();
    for (seat, action) in [
        (Seat::Mittelhand, EntryAction::Bid(18)),
        (Seat::Vorhand, EntryAction::Hold),
        (Seat::Mittelhand, EntryAction::Pass),
        (Seat::Hinterhand, EntryAction::Bid(20)),
        (Seat::Vorhand, EntryAction::Pass),
    ] {
        entry.enter(EntryStep { seat, action }).unwrap();
    }
    let view = entry.view();
    assert!(view.blocked.is_none() && view.phase == Phase::Spiel);
    assert!(!view.kontra_needs_sequence);
    assert!(view.legal.contains(&EntryAction::Kontra));
    entry
        .enter(EntryStep {
            seat: Seat::Vorhand,
            action: EntryAction::Kontra,
        })
        .unwrap();
}

/// How the scripted learner of [`played_in_the_app`] errs.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    /// Stops bidding early or never starts; plays any legal card.
    Careless,
    /// Bids on, always picks up the Skat.
    Pickup,
    /// Bids on, plays Hand and says Kontra or Re whenever it may.
    Reckless,
}

/// A game played in the app: the live coach answers before and after every
/// move, as the frontend runs it. The recording and the post-game coach view
/// are returned.
fn played_in_the_app(seed: u64, style: Style, budget: Budget) -> (GameRecording, CoachView) {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(1),
        opponents: Opponents::Levels([Level::Easy; 2]),
        kontra_re: true,
        ..SessionConfig::default()
    });
    s.set_coach_budget(budget);
    for step in 0..80 {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        while let Some(job) = s.coach_job() {
            s.finish_coach(job.run(None)).unwrap();
        }
        let legal = view.legal_actions;
        let has = |a: Action| legal.contains(&a);
        let bid_on = style != Style::Careless && step < 8;
        let action = match view.phase {
            _ if style == Style::Reckless && has(Action::Kontra) => Action::Kontra,
            _ if style == Style::Reckless && has(Action::Re) => Action::Re,
            Phase::Reizen
                if has(Action::Pass)
                    && !bid_on
                    && (seed.is_multiple_of(3) || step > (seed % 5) as usize) =>
            {
                Action::Pass
            }
            Phase::Reizen => *legal.iter().find(|a| **a != Action::Pass).unwrap(),
            Phase::SkatAufnahme if style == Style::Reckless => Action::Hand,
            Phase::SkatAufnahme => Action::TakeSkat,
            _ => legal[(seed as usize * 7 + step * 3) % legal.len()],
        };
        s.execute(Command::Act(action)).unwrap();
    }
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
    let coach = s.view().coach;
    (s.export_current_recording_privileged().unwrap(), coach)
}

/// The acceptance of #850: the review of the re-entered game, and of the
/// saved recording, lists the items of the post-game review with the same
/// better choice and reason. One pinned deal per kind of decision.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn entry_review_lists_the_post_game_items_of_the_game_played_in_the_app() {
    let wide = Budget {
        samples: 24,
        nodes_per_task: 2_000_000,
    };
    let deep = Budget {
        samples: 8,
        nodes_per_task: 50_000_000,
    };
    let deals = [
        (60, Style::Careless, wide, Some(Phase::Reizen)),
        (1279, Style::Pickup, deep, Some(Phase::SkatAufnahme)),
        (47, Style::Careless, wide, Some(Phase::Druecken)),
        (23, Style::Careless, wide, Some(Phase::Ansage)),
        // The standing moves the advised announcement (#913).
        (17, Style::Careless, wide, Some(Phase::Ansage)),
        (1, Style::Careless, wide, Some(Phase::Spiel)),
        (13, Style::Reckless, wide, None),
    ];
    for (seed, style, budget, listed) in deals {
        let (original, coach) = played_in_the_app(seed, style, budget);
        let app = coach.post_game.expect("complete review");
        match listed {
            Some(phase) => assert!(
                app.items.iter().any(|i| i.context.phase == phase),
                "seed {seed}: no {phase:?} item in {:?}",
                app.items
            ),
            None => assert!(!coach.kontra_reviews.is_empty(), "seed {seed}: no Kontra"),
        }
        let entered = reenter_with(&original, sheet_of(&original));
        if seed == 17 {
            let series_reason = |i: &PostGameItem| matches!(&i.advice, Some(PrePlayAdvice::Declaration(a)) if a.series.is_some());
            assert!(app.items.iter().any(series_reason), "{:?}", app.items);
            let without = reenter_with(&original, None);
            let mut review = ReplayCoach::open(&without, budget).unwrap();
            let summary = run(&mut review);
            assert!(summary.single_game);
            assert_ne!(summary.review, app);
        }
        for recording in [original, entered] {
            let mut review = ReplayCoach::open(&recording, budget).unwrap();
            let summary = run(&mut review);
            assert_eq!(summary.unavailable, 0, "seed {seed}");
            assert_eq!(summary.review, app, "seed {seed} {style:?}");
            assert_eq!(summary.kontra_reviews, coach.kontra_reviews, "seed {seed}");
        }
    }
}
