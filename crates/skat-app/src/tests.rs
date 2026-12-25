// SPDX-License-Identifier: EUPL-1.2

//! Information boundary of the human's view, checked against the full game
//! state that only the session itself holds.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_core::{CardSet, Seat};

use crate::{Command, Level, Opponents, PlayerId, SeriesLength, Session, SessionConfig, TableView};

/// Every card the view shows.
fn shown_cards(view: &TableView) -> CardSet {
    let mut shown: CardSet = view.hand.iter().copied().collect();
    shown |= view.own_skat.iter().flatten().copied().collect();
    shown |= view.declarer_cards.iter().flatten().copied().collect();
    shown |= view.current_trick.iter().map(|p| p.card).collect();
    if let Some(trick) = &view.last_trick {
        shown |= trick.cards.iter().map(|p| p.card).collect();
    }
    shown
}

/// Cards the human may not see right now: the opponents' hands (except the
/// revealed cards of an Ouvert declarer) and the Skat unless the human
/// discarded it.
fn hidden_cards(session: &Session) -> CardSet {
    let omniscient = session.game.omniscient_view();
    let human = PlayerId::HUMAN.seat(session.dealer);
    let mut hidden = CardSet::EMPTY;
    for seat in Seat::ALL.into_iter().filter(|&s| s != human) {
        let revealed = session.game.is_revealed() && session.game.declarer() == Some(seat);
        if !revealed {
            hidden |= omniscient.hands[seat.index()];
        }
    }
    let human_discarded = omniscient.seats[human.index()].own_skat.is_some();
    if !human_discarded {
        hidden |= omniscient.skat;
    }
    hidden
}

#[test]
fn human_view_never_shows_hidden_cards() {
    // Whole series with opponents that decide by the rules of thumb: the test
    // is about what the human sees, not about the hand evaluation (#777).
    crate::session::RULES_PREPLAY.set(true);
    let mut checked = 0;
    for seed in 0..30 {
        let mut session = Session::new(SessionConfig {
            seed,
            series: SeriesLength::Fixed(12),
            kontra_re: true,
            opponents: Opponents::Levels([Level::Easy; 2]),
            ..SessionConfig::default()
        });
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        while !session.view().series_finished {
            let view = session.view();
            assert!(shown_cards(&view).is_disjoint(hidden_cards(&session)));
            assert_eq!(view.hand.len(), usize::from(view.players[0].cards));
            checked += 1;
            let command = if view.opponent_to_move {
                Command::AdvanceOpponent
            } else if view.legal_actions.is_empty() {
                Command::NextGame
            } else {
                let i = rng.next_u32() as usize % view.legal_actions.len().min(6);
                Command::Act(view.legal_actions[i])
            };
            session.execute(command).unwrap();
        }
    }
    assert!(checked > 5000);
}

// Snapshots of own decisions (issue #47).

mod snapshots {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::{Rng, SeedableRng};
    use skat_ai::Budget;
    use skat_core::{Action, Announcement, CardSet, Deal, Game, GameType, Phase, RuleConfig, Seat};

    use crate::coach::{CoachResult, DecisionKey};
    use crate::{
        CoachLevel, CoachSettings, Command, DecisionContext, Level, Opponents, PlayerId,
        SeriesLength, Session, SessionConfig,
    };

    /// The human sits in Vorhand: player 2 deals the first game.
    const DEALER: PlayerId = PlayerId(2);
    const HUMAN: Seat = Seat::Vorhand;
    const KONTRA_RE: RuleConfig = RuleConfig { kontra_re: true };

    /// Every card a snapshot shows.
    fn shown(c: &DecisionContext) -> CardSet {
        let mut shown: CardSet = c.hand.iter().copied().collect();
        shown |= c.own_skat.iter().flatten().copied().collect();
        shown |= c.declarer_cards.iter().flatten().copied().collect();
        shown |= c.current_trick.iter().map(|p| p.card).collect();
        for t in &c.tricks {
            shown |= t.cards.iter().map(|p| p.card).collect();
        }
        shown
    }

    /// Cards the human may not see in `game` right now.
    fn hidden(game: &Game) -> CardSet {
        let all = game.omniscient_view();
        let mut hidden = CardSet::EMPTY;
        for seat in Seat::ALL.into_iter().filter(|&s| s != HUMAN) {
            if !(game.is_revealed() && game.declarer() == Some(seat)) {
                hidden |= all.hands[seat.index()];
            }
        }
        if all.seats[HUMAN.index()].own_skat.is_none() {
            hidden |= all.skat;
        }
        hidden
    }

    /// The snapshot of the human's decision `actions` in `game`.
    fn snapshot(game: &Game, actions: usize, action: Action) -> DecisionContext {
        let key = DecisionKey {
            lineage: 0,
            number: 1,
            actions,
        };
        DecisionContext::new(key, DEALER, &game.view(HUMAN), action)
    }

    /// Plays `deal` with `choose` and returns the snapshot of every human
    /// decision with the game before it, after checking that it shows no
    /// card hidden then.
    fn play(
        deal: Deal,
        mut choose: impl FnMut(&Game) -> Action,
    ) -> (Vec<Action>, Vec<(usize, Game, DecisionContext)>) {
        let mut game = Game::from_deal(deal, KONTRA_RE);
        let (mut actions, mut decisions) = (Vec::new(), Vec::new());
        while let Some(seat) = game.current_seat() {
            let action = choose(&game);
            if seat == HUMAN {
                let c = snapshot(&game, actions.len(), action);
                assert!(shown(&c).is_disjoint(hidden(&game)), "{c:?}");
                decisions.push((actions.len(), game.clone(), c));
            }
            game.apply(action).unwrap();
            actions.push(action);
        }
        (actions, decisions)
    }

    /// First legal action that is not a pass for `bidder`; every other
    /// seat passes in the bidding. Then `announce` if legal, else the
    /// first legal action.
    fn scripted(bidder: Seat, announce: Announcement) -> impl FnMut(&Game) -> Action {
        move |game: &Game| {
            let legal = game.legal_actions();
            let seat = game.current_seat().unwrap();
            match game.phase() {
                Phase::Reizen if seat == bidder => {
                    *legal.iter().find(|a| **a != Action::Pass).unwrap()
                }
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme => Action::TakeSkat,
                Phase::Ansage if legal.contains(&Action::Announce(announce)) => {
                    Action::Announce(announce)
                }
                _ => legal[0],
            }
        }
    }

    #[test]
    fn own_skat_shows_only_once_discarded() {
        let deal = Deal::from_seed(5);
        let grand = Announcement::plain(GameType::Grand);
        let (actions, decisions) = play(deal, scripted(HUMAN, grand));
        let discard = actions
            .iter()
            .find_map(|a| match a {
                Action::Discard(cards) => Some(*cards),
                _ => None,
            })
            .expect("the human discards");
        let mut phases = Vec::new();
        for (_, game, c) in &decisions {
            phases.push(c.phase);
            if c.phase != Phase::Reizen {
                assert_eq!(c.declarer, Some(PlayerId::HUMAN));
            }
            match c.phase {
                Phase::Reizen | Phase::SkatAufnahme => {
                    assert_eq!((c.hand.len(), &c.own_skat), (10, &None));
                }
                // The picked-up Skat is in the hand, not yet "own Skat".
                Phase::Druecken => assert_eq!((c.hand.len(), &c.own_skat), (12, &None)),
                _ => {
                    let skat: Vec<_> = c.own_skat.clone().expect("known after Drücken");
                    assert_eq!(skat.into_iter().collect::<CardSet>(), discard);
                    assert_eq!(c.hand.len(), 10 - c.tricks.len());
                }
            }
            assert_eq!(
                c.hand.iter().copied().collect::<CardSet>(),
                game.view(HUMAN).hand
            );
        }
        for phase in [Phase::Druecken, Phase::Ansage, Phase::Spiel] {
            assert!(phases.contains(&phase), "{phases:?}");
        }
    }

    #[test]
    fn ouvert_cards_show_only_once_revealed_and_as_they_lay() {
        let null_ouvert = Announcement {
            game: GameType::Null,
            schneider: false,
            schwarz: false,
            ouvert: true,
        };
        let mut checked = (0, 0);
        for seed in 0..10 {
            // The human holds once, so it may say Kontra before the reveal.
            let mut declarer = scripted(Seat::Mittelhand, null_ouvert);
            let (_, decisions) = play(Deal::from_seed(seed), |game| {
                if game.phase() == Phase::Reizen && game.current_seat() == Some(HUMAN) {
                    if game.bid() < 20 && game.legal_actions().contains(&Action::Hold) {
                        return Action::Hold;
                    }
                    return Action::Pass;
                }
                declarer(game)
            });
            for (_, game, c) in &decisions {
                assert_eq!(c.own_skat, None, "a defender never sees the Skat");
                if game.is_revealed() {
                    let open = game.omniscient_view().hands[Seat::Mittelhand.index()];
                    let shown: CardSet = c.declarer_cards.clone().unwrap().into_iter().collect();
                    assert_eq!(shown, open, "the open cards of that moment");
                    checked.1 += 1;
                } else {
                    assert_eq!(c.declarer_cards, None);
                    if c.contract.is_some_and(|k| k.ouvert) {
                        // Kontra before the reveal.
                        assert_eq!(c.phase, Phase::Spiel);
                        checked.0 += 1;
                    }
                }
            }
        }
        assert!(checked.0 > 0 && checked.1 > 0, "{checked:?}");
    }

    /// Swaps cards `a` and `b` between the places of the deal.
    fn swapped(deal: Deal, a: skat_core::Card, b: skat_core::Card) -> Deal {
        let swap = |set: CardSet| {
            let mut out = set;
            if set.contains(a) != set.contains(b) {
                for c in [a, b] {
                    if out.contains(c) {
                        out.remove(c);
                    } else {
                        out.insert(c);
                    }
                }
            }
            out
        };
        Deal::new(Seat::ALL.map(|s| swap(deal.hand(s))), swap(deal.skat())).unwrap()
    }

    #[test]
    fn concealed_cards_do_not_change_the_snapshot() {
        let mut substituted = 0;
        for seed in 0..12 {
            let deal = Deal::from_seed(seed);
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let (actions, decisions) = play(deal, |game| {
                let legal = game.legal_actions();
                legal[rng.next_u32() as usize % legal.len().min(4)]
            });
            for (at, game, c) in decisions {
                // Pairs of concealed cards dealt to different places: two
                // opponents' hands, or a hand and the Skat.
                let all = game.omniscient_view();
                let concealed: Vec<_> = hidden(&game).iter().collect();
                for (i, &a) in concealed.iter().enumerate() {
                    for &b in &concealed[i + 1..] {
                        let place = |card| {
                            Seat::ALL
                                .into_iter()
                                .position(|s| deal.hand(s).contains(card))
                        };
                        if place(a) == place(b) {
                            continue;
                        }
                        let other = swapped(deal, a, b);
                        let mut replay = Game::from_deal(other, KONTRA_RE);
                        // The same public history must stay legal.
                        if !actions[..at].iter().all(|&x| replay.apply(x).is_ok()) {
                            continue;
                        }
                        assert_ne!(replay.omniscient_view(), all, "the hidden deal differs");
                        let again = snapshot(&replay, at, c.action);
                        assert_eq!(again, c);
                        assert_eq!(
                            serde_json::to_string(&again).unwrap(),
                            serde_json::to_string(&c).unwrap()
                        );
                        substituted += 1;
                        break;
                    }
                }
            }
        }
        assert!(substituted > 50, "{substituted}");
    }

    #[test]
    fn snapshots_round_trip_through_serde() {
        let (_, decisions) = play(Deal::from_seed(3), |game| game.legal_actions()[0]);
        assert!(!decisions.is_empty());
        for (_, _, c) in decisions {
            let json = serde_json::to_string(&c).unwrap();
            assert_eq!(serde_json::from_str::<DecisionContext>(&json).unwrap(), c);
        }
    }

    /// Plays to the human's next decision, opponents included.
    /// `false` once the game is over.
    fn to_human(s: &mut Session) -> bool {
        s.run_opponents();
        !s.view().legal_actions.is_empty()
    }

    #[test]
    fn failed_reviews_keep_no_snapshot_and_a_new_game_drops_them_all() {
        let mut s = Session::new(SessionConfig {
            seed: 4,
            series: SeriesLength::Fixed(3),
            kontra_re: false,
            opponents: Opponents::Levels([Level::Easy; 2]),
            ..SessionConfig::default()
        });
        s.set_coach_budget(Budget {
            samples: 2,
            nodes_per_task: 20_000,
        });
        s.execute(Command::SetCoach(CoachSettings {
            level: CoachLevel::EveryMove,
            ..CoachSettings::default()
        }))
        .unwrap();
        // Two own decisions played before their analyses finished.
        let mut held = Vec::new();
        while held.len() < 2 && to_human(&mut s) {
            let view = s.view();
            let job = s.coach_job().unwrap();
            assert!(!job.is_review());
            let action = view.legal_actions[0];
            held.push((job, action, view));
            s.execute(Command::Act(action)).unwrap();
        }
        assert_eq!(held.len(), 2);
        assert_eq!(s.coach.queue_len(), 2);
        // The first fails, the second finishes: only the second keeps a
        // review, with its own snapshot.
        s.finish_coach(CoachResult::failed(&held[0].0)).unwrap();
        s.finish_coach(held[1].0.run(None)).unwrap();
        assert_eq!(s.coach.queue_len(), 0);
        let reviewed: Vec<_> = s.coach.reviews.iter().map(|r| &*r.context).collect();
        let (_, action, view) = &held[1];
        match reviewed.as_slice() {
            [c] => {
                assert_eq!((c.action, &c.hand, c.bid), (*action, &view.hand, view.bid));
                assert_eq!(c.game_number, view.game_number);
            }
            other => panic!("one review expected: {other:?}"),
        }
        // Finish the game and move on: nothing of it is kept.
        while to_human(&mut s) {
            let action = s.view().legal_actions[0];
            s.execute(Command::Act(action)).unwrap();
        }
        let decisions = s.coach.reviews.len() + s.coach.queue_len();
        assert!(decisions >= 1);
        s.execute(Command::NextGame).unwrap();
        assert_eq!((s.coach.reviews.len(), s.coach.queue_len()), (0, 0));
        assert_eq!(s.view().coach.debriefing, None);
    }
}

// God Mode (D-62): the human and the coach see every card.

mod god_mode {
    use skat_ai::Budget;
    use skat_coach::advise_known;
    use skat_core::{CardSet, Seat};

    use crate::sort::sort_hand;
    use crate::{
        CoachLevel, CoachSettings, Command, Level, Opponents, PlayerId, SeriesLength, Session,
        SessionConfig, TableView,
    };

    /// Cheap: early decisions may stay incomplete, which is enough to
    /// compare the coach with a direct analysis.
    pub(super) const SMALL: Budget = Budget {
        samples: 2,
        nodes_per_task: 20_000,
    };

    fn session(opponents: Opponents) -> Session {
        Session::new(SessionConfig {
            seed: 3,
            series: SeriesLength::Fixed(1),
            kontra_re: false,
            opponents,
            ..SessionConfig::default()
        })
    }

    /// The open cards of `view` are exactly the real deal of `session`.
    pub(super) fn check_open_cards(session: &Session, view: &TableView) {
        let open = view.open_cards.as_ref().expect("God Mode shows every card");
        let all = session.game.omniscient_view();
        let game = view.contract.map(|c| c.game);
        for p in PlayerId::ALL {
            let seat = p.seat(session.dealer);
            assert_eq!(
                open.hands[p.index()],
                sort_hand(all.hands[seat.index()], game)
            );
            assert_eq!(
                open.hands[p.index()].len(),
                usize::from(view.players[p.index()].cards)
            );
        }
        assert_eq!(open.hands[0], view.hand);
        assert_eq!(open.skat, sort_hand(all.skat, game));
    }

    #[test]
    fn only_god_mode_shows_every_card() {
        for opponents in [
            Opponents::Levels([Level::Easy; 2]),
            Opponents::Goldfish,
            Opponents::Mephisto,
        ] {
            assert_eq!(session(opponents).view().open_cards, None, "{opponents:?}");
        }
        let session = session(Opponents::GodMode);
        let view = session.view();
        check_open_cards(&session, &view);
        let open = view.open_cards.unwrap();
        let mut every = CardSet::EMPTY;
        for cards in open.hands.iter().chain([&open.skat]) {
            every |= cards.iter().copied().collect();
        }
        assert_eq!(every.len(), 32);
        assert_eq!(open.skat.len(), 2);
    }

    /// Plays the current game out: the human passes where possible, takes the
    /// first legal action otherwise.
    fn pass_out(session: &mut Session) {
        for _ in 0..200 {
            let view = session.view();
            if view.opponent_to_move {
                session.execute(Command::AdvanceOpponent).unwrap();
            } else if let Some(&first) = view.legal_actions.first() {
                let pass = view.legal_actions.contains(&skat_core::Action::Pass);
                session
                    .execute(Command::Act(if pass {
                        skat_core::Action::Pass
                    } else {
                        first
                    }))
                    .unwrap();
            } else {
                return;
            }
            assert_eq!(
                session.view().end_skat.is_some(),
                session.view().acting.is_none(),
                "the Skat is turned up exactly when the game is over"
            );
        }
        panic!("the game did not end");
    }

    /// The end of a played and of a passed-in game: the Skat of the real deal
    /// and the figures of the result (#813).
    #[test]
    fn game_end_turns_up_the_skat_and_splits_the_augen() {
        let (mut played, mut passed) = (false, false);
        for seed in 0..200 {
            let mut session = Session::new(SessionConfig {
                seed,
                series: SeriesLength::Free,
                kontra_re: false,
                opponents: Opponents::Levels([Level::Easy; 2]),
                ..SessionConfig::default()
            });
            assert_eq!(session.view().end_skat, None);
            pass_out(&mut session);
            let view = session.view();
            let skat = session.game.omniscient_view().skat;
            let game = view.contract.map(|c| c.game);
            assert_eq!(view.end_skat, Some(sort_hand(skat, game)));
            match view.result {
                Some(result) => {
                    played = true;
                    let augen = result.result.outcome.declarer_augen;
                    assert_eq!(result.defender_augen, 120 - augen);
                    assert_eq!(result.kontra_factor, 1);
                    assert_eq!(result.calculation, result.result.calculation());
                }
                None => {
                    passed = true;
                    assert_eq!(view.phase, skat_core::Phase::Eingepasst);
                }
            }
            if played && passed {
                return;
            }
        }
        panic!("no played or passed-in deal: {played} {passed}");
    }

    #[test]
    fn god_mode_opponents_are_mephisto() {
        assert!(Opponents::GodMode.mephisto() && Opponents::Mephisto.mephisto());
        assert!(Opponents::GodMode.god_mode() && !Opponents::Mephisto.god_mode());
        assert!(!Opponents::Goldfish.mephisto());
        // Before card play Mephisto decides for both opponents.
        let session = session(Opponents::GodMode);
        let job = session.opponent_job().expect("Mittelhand bids first");
        assert!(job.sees_all_cards());
        assert_eq!(job.level(), None);
    }

    /// In God Mode the coach evaluates the options in the real deal
    /// (`advise_known`); against Mephisto it keeps the human's view.
    #[test]
    fn god_mode_coach_sees_every_card() {
        for (opponents, sees_all) in [(Opponents::Mephisto, false), (Opponents::GodMode, true)] {
            let mut session = session(opponents);
            session.set_coach_budget(SMALL);
            session
                .execute(Command::SetCoach(CoachSettings {
                    level: CoachLevel::EveryMove,
                    ..CoachSettings::default()
                }))
                .unwrap();
            session.run_opponents();
            let view = session.view();
            assert!(!view.legal_actions.is_empty(), "the human decides");
            let job = session.coach_job().expect("the coach analyses every move");
            assert_eq!(job.sees_all_cards(), sees_all, "{opponents:?}");
            if sees_all {
                check_open_cards(&session, &view);
                let human = session.game.view(PlayerId::HUMAN.seat(session.dealer));
                let all = session.game.omniscient_view();
                assert_eq!(human.seat, Seat::Vorhand);
                let expected = advise_known(&human, &all, SMALL, None).expect("explained");
                let result = job.run(None);
                assert_eq!(result.explanation(), Some(&expected));
            }
        }
    }
}

// Open display (D-68): every card on the human's table, while the opponents
// and the live coach keep their ordinary permitted information.

mod open_display {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::{Rng, SeedableRng};
    use skat_ai::Budget;
    use skat_core::{Action, Event, Phase};

    use super::god_mode::{SMALL, check_open_cards};
    use crate::{
        AppError, AppEvent, CoachBasis, CoachLevel, CoachSettings, Command, Level, Opponents,
        PlayerId, SeriesLength, Session, SessionConfig, TableDisplay,
    };

    const TINY: Budget = Budget {
        samples: 1,
        nodes_per_task: 2_000,
    };

    fn config(opponents: Opponents, seed: u64, games: u16, display: TableDisplay) -> SessionConfig {
        SessionConfig {
            seed,
            series: SeriesLength::Fixed(games),
            kontra_re: true,
            opponents,
            display,
            ..SessionConfig::default()
        }
    }

    fn coached(config: SessionConfig) -> Session {
        let mut session = Session::new(config);
        session.set_coach_budget(SMALL);
        session
            .execute(Command::SetCoach(CoachSettings {
                level: CoachLevel::EveryMove,
                ..CoachSettings::default()
            }))
            .unwrap();
        session
    }

    /// What the lockstep runs covered.
    #[derive(Debug, Default)]
    struct Seen {
        dealers: [bool; 3],
        hand: bool,
        druecken_by_opponent: bool,
        druecken_by_human: bool,
        ouvert: bool,
        eingepasst: bool,
        finished: bool,
        coach_runs: usize,
        opponent_moves: usize,
    }

    /// The two views are equal except for the explicit display payload,
    /// which shows exactly the real deal; the coach basis stays closed.
    fn same_but_display(closed: &Session, open: &Session) {
        let closed_view = closed.view();
        let mut open_view = open.view();
        assert_eq!(closed_view.open_cards, None);
        assert_eq!(closed_view.coach_basis, CoachBasis::OwnView);
        assert_eq!(open_view.coach_basis, CoachBasis::OwnView);
        check_open_cards(open, &open_view);
        assert_eq!(open_view.config.display, TableDisplay::Open);
        open_view.open_cards = None;
        open_view.config.display = TableDisplay::Closed;
        assert_eq!(closed_view, open_view);
    }

    /// The human's choice: random among the legal actions, bids favoured
    /// so that games are played; a passive human always passes in the
    /// bidding (to reach thrown-in deals).
    fn choose(session: &Session, rng: &mut ChaCha8Rng, passive: bool) -> Action {
        let view = session.view();
        let legal = &view.legal_actions;
        if passive && legal.contains(&Action::Pass) {
            return Action::Pass;
        }
        let mut options = legal.clone();
        if view.phase == Phase::Reizen
            && let Some(&bid) = legal.iter().find(|a| matches!(a, Action::Bid(_)))
        {
            options.push(bid);
        }
        options[rng.next_u32() as usize % options.len()]
    }

    /// Plays a closed and an open session in lockstep: same deals, same
    /// human actions, and at every step the same opponent and coach inputs,
    /// moves, results, events and scores.
    fn lockstep(
        opponents: Opponents,
        seed: u64,
        games: u16,
        passive: bool,
        coach_runs: usize,
        seen: &mut Seen,
    ) {
        let mut closed = coached(config(opponents, seed, games, TableDisplay::Closed));
        let mut open = coached(config(opponents, seed, games, TableDisplay::Open));
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x0BE7);
        let mut runs = 0;
        loop {
            same_but_display(&closed, &open);
            let closed_view = closed.view();
            seen.dealers[closed_view.dealer.index()] = true;
            if closed_view.series_finished {
                break;
            }
            // The live coach: identical input and result, never the real
            // deal.
            let closed_job = closed.coach_job();
            let open_job = open.coach_job();
            assert_eq!(
                closed_job.as_ref().map(|j| j.analysis_input()),
                open_job.as_ref().map(|j| j.analysis_input())
            );
            if let (Some(closed_job), Some(open_job)) = (closed_job, open_job) {
                assert!(!open_job.sees_all_cards());
                if runs < coach_runs {
                    runs += 1;
                    seen.coach_runs += 1;
                    let closed_result = closed_job.run(None);
                    let open_result = open_job.run(None);
                    assert_eq!(closed_result.explanation(), open_result.explanation());
                    assert_eq!(
                        closed.finish_coach(closed_result),
                        open.finish_coach(open_result)
                    );
                    continue;
                }
            }
            let (closed_events, open_events) = if closed.opponent_to_move() {
                let closed_job = closed.opponent_job().unwrap();
                let open_job = open.opponent_job().unwrap();
                assert_eq!(closed_job.decision_input(), open_job.decision_input());
                assert_eq!(closed_job.level(), open_job.level());
                assert_eq!(closed_job.sees_all_cards(), open_job.sees_all_cards());
                // Only Mephisto sees every card, never because of the
                // display.
                assert!(opponents.mephisto() || !open_job.sees_all_cards());
                seen.opponent_moves += 1;
                (
                    closed.finish_opponent(closed_job.run(None)),
                    open.finish_opponent(open_job.run(None)),
                )
            } else if closed_view.acting == Some(PlayerId::HUMAN) {
                let action = choose(&closed, &mut rng, passive);
                (
                    closed.execute(Command::Act(action)),
                    open.execute(Command::Act(action)),
                )
            } else {
                (
                    closed.execute(Command::NextGame),
                    open.execute(Command::NextGame),
                )
            };
            assert_eq!(closed_events, open_events);
            for event in closed_events.unwrap() {
                let AppEvent::Game { event, player } = event else {
                    continue;
                };
                match event {
                    Event::HandChosen { .. } => seen.hand = true,
                    Event::Discarded { .. } if player == Some(PlayerId::HUMAN) => {
                        seen.druecken_by_human = true;
                    }
                    Event::Discarded { .. } => {
                        // The discarded Skat stays hidden from the
                        // ordinary view; only the display shows it.
                        let view = closed.view();
                        assert_eq!(view.own_skat, None);
                        let shown = open.view().open_cards.unwrap();
                        assert_eq!(shown.skat.len(), 2);
                        for card in &shown.skat {
                            assert!(!view.hand.contains(card));
                        }
                        seen.druecken_by_opponent = true;
                    }
                    Event::Announced { contract, .. } if contract.ouvert => seen.ouvert = true,
                    Event::Eingepasst => seen.eingepasst = true,
                    Event::GameFinished { .. } => seen.finished = true,
                    _ => {}
                }
            }
        }
        assert_eq!(closed.sheet(), open.sheet());
        assert_eq!(closed.series_result(), open.series_result());
    }

    /// Open display alone changes nothing but the display payload: ordinary
    /// levels and Goldfish over several deals with every dealer, bidding,
    /// Hand, Drücken, Ouvert, finished and thrown-in games.
    #[test]
    fn open_display_changes_only_the_display() {
        crate::session::RULES_PREPLAY.set(true);
        let mut seen = Seen::default();
        for seed in 0..6 {
            lockstep(
                Opponents::Levels([Level::Rookie, Level::Easy]),
                seed,
                4,
                seed % 2 == 1,
                1,
                &mut seen,
            );
        }
        lockstep(Opponents::Goldfish, 11, 1, false, 2, &mut seen);
        assert_eq!(seen.dealers, [true; 3]);
        assert!(
            seen.hand && seen.ouvert && seen.eingepasst && seen.finished,
            "{seen:?}"
        );
        assert!(
            seen.druecken_by_opponent && seen.druecken_by_human,
            "{seen:?}"
        );
        assert!(seen.coach_runs >= 8 && seen.opponent_moves > 100);
    }

    /// The same with the stronger and other opponent modes: open display
    /// is compatible with them and never grants or removes privilege.
    #[test]
    #[ignore = "slow: CI only (docs/testing.md)"]
    fn open_display_changes_only_the_display_in_every_ordinary_mode() {
        let mut seen = Seen::default();
        for (opponents, seed) in [
            (Opponents::Levels([Level::Medium, Level::Strong]), 3),
            (Opponents::Goldfish, 5),
            (Opponents::Mephisto, 7),
            (Opponents::Neural, 9),
        ] {
            lockstep(opponents, seed, 3, seed == 7, 4, &mut seen);
        }
        assert_eq!(seen.dealers, [true; 3]);
    }

    /// God Mode stays privileged and distinguishable: every card on the
    /// table and the real deal for the coach, whatever the display field
    /// says; an open display alone never gives the coach the real deal.
    #[test]
    fn god_mode_and_open_display_are_distinct() {
        for display in [TableDisplay::Closed, TableDisplay::Open] {
            let mut god = coached(config(Opponents::GodMode, 3, 1, display));
            god.run_opponents();
            let view = god.view();
            assert!(view.open_cards.is_some());
            assert_eq!(view.coach_basis, CoachBasis::RealDeal);
            assert!(god.coach_job().unwrap().sees_all_cards());
        }
        let mut open = coached(config(
            Opponents::Levels([Level::Easy; 2]),
            3,
            1,
            TableDisplay::Open,
        ));
        open.run_opponents();
        assert_eq!(open.view().coach_basis, CoachBasis::OwnView);
        assert!(!open.coach_job().unwrap().sees_all_cards());
        let config = config(Opponents::Mephisto, 3, 1, TableDisplay::Open);
        assert!(config.shows_all_cards());
        assert_eq!(config.coach_basis(), CoachBasis::OwnView);
        assert!(!SessionConfig::default().shows_all_cards());
    }

    /// Results of another session never enter the live coach, even at an
    /// equal position: a privileged God Mode result, a twin closed series
    /// and an earlier series with the same seed are all rejected; pending
    /// jobs of a replaced session are therefore harmless.
    #[test]
    fn foreign_and_privileged_results_never_enter_an_open_series() {
        // Seed 1 reaches the human's first decision at the same position in
        // God Mode and against ordinary opponents (asserted below), so only
        // the session identity can reject the foreign results.
        let seed = 1;
        let ordinary = Opponents::Levels([Level::Easy; 2]);
        let mut god = coached(config(Opponents::GodMode, seed, 1, TableDisplay::Closed));
        let mut twin = coached(config(ordinary, seed, 1, TableDisplay::Closed));
        let mut open = coached(config(ordinary, seed, 1, TableDisplay::Open));
        for session in [&mut god, &mut twin, &mut open] {
            // Only acceptance matters here, not the content.
            session.set_coach_budget(TINY);
            session.run_opponents();
        }
        let god_job = god.coach_job().expect("the human decides");
        let twin_job = twin.coach_job().expect("the human decides");
        let open_job = open.coach_job().expect("the human decides");
        assert_eq!(god_job.position(), open_job.position());
        assert!(god_job.sees_all_cards() && !open_job.sees_all_cards());
        assert_eq!(twin_job.analysis_input(), open_job.analysis_input());
        for foreign in [god_job.run(None), twin_job.run(None)] {
            assert_eq!(open.finish_coach(foreign), Err(AppError::StaleCoachResult));
            assert!(open.coach_result().is_none());
        }
        // A new series with the same seed replaces this one: the old
        // session's pending job is stale there too.
        let mut replaced = coached(config(ordinary, seed, 1, TableDisplay::Open));
        replaced.set_coach_budget(TINY);
        replaced.run_opponents();
        let own = open_job.run(None);
        assert_eq!(
            replaced.finish_coach(own.clone()),
            Err(AppError::StaleCoachResult)
        );
        assert!(replaced.coach_result().is_none());
        assert_eq!(open.finish_coach(own), Ok(Vec::new()));
        assert!(open.coach_result().is_some());
    }
}
