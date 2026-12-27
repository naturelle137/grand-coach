// SPDX-License-Identifier: EUPL-1.2

//! The plan for the whole game (#833) through the application interface.
//! Seeded games over both roles, Farbspiel, Grand and Null: at the first own
//! card and at later ones every named card and count is re-checked against
//! the real deal of an open table, and the first step is the advised card.

use std::collections::BTreeMap;

use skat_app::coach_model::game_plan::{Broken, PlanAdvice, PlanBody, TrumpfPlan};
use skat_app::coach_model::play::PlayAdvice;
use skat_app::{
    Action, Announcement, Budget, Card, Command, GameType, LeadState, Level, Opponents, Phase,
    PlanState, PlayerId, Rank, SeriesLength, Session, SessionConfig, Suit, TableDisplay, TableView,
};

const SMALL: Budget = Budget {
    samples: 4,
    nodes_per_task: 2_000_000,
};

/// What the human aims for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Want {
    Farbe,
    Grand,
    Null,
    Defend,
}

fn session(seed: u64) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Free,
        kontra_re: false,
        opponents: Opponents::Levels([Level::Easy; 2]),
        display: TableDisplay::Open,
        ..SessionConfig::default()
    });
    s.set_coach_budget(SMALL);
    s
}

fn answer(s: &mut Session) {
    let job = s.coach_job().expect("a coach job");
    s.finish_coach(job.run(None)).unwrap();
}

fn act(view: &TableView, want: Want, seed: u64) -> Action {
    let legal = &view.legal_actions;
    let pick = |f: &dyn Fn(&Action) -> bool| legal.iter().copied().find(|a| f(a));
    let game = match want {
        Want::Grand => GameType::Grand,
        Want::Null => GameType::Null,
        _ => GameType::Farbe(Suit::ALL[(seed % 4) as usize]),
    };
    match view.phase {
        Phase::Reizen if want == Want::Defend => pick(&|a| matches!(a, Action::Pass)),
        Phase::Reizen => pick(&|a| matches!(a, Action::Hold | Action::Bid(18)))
            .or_else(|| pick(&|a| matches!(a, Action::Pass))),
        Phase::SkatAufnahme if seed.is_multiple_of(2) => pick(&|a| matches!(a, Action::Hand)),
        Phase::SkatAufnahme => pick(&|a| matches!(a, Action::TakeSkat)),
        Phase::Ansage => Some(Action::Announce(Announcement::plain(game))),
        // Any legal card, varying with the seed.
        _ => legal
            .get((seed as usize + view.hand.len()) % legal.len().max(1))
            .copied(),
    }
    .unwrap_or(legal[0])
}

/// Every card held by the two other players, and the Skat unless the human
/// discarded it.
fn outside(view: &TableView) -> Vec<Card> {
    let open = view.open_cards.as_ref().expect("an open table");
    let mut cards: Vec<Card> = open.hands[1]
        .iter()
        .chain(&open.hands[2])
        .copied()
        .collect();
    if view.own_skat.is_none() {
        cards.extend(open.skat.iter().copied());
    }
    cards
}

/// The most cards of `own` that `out` can beat, one card each.
fn most_beaten(game: GameType, own: &[Card], out: &[Card]) -> usize {
    let Some((&higher, rest)) = out.split_first() else {
        return 0;
    };
    let mut best = most_beaten(game, own, rest);
    for (i, &c) in own.iter().enumerate() {
        if game.follow(higher) == game.follow(c) && game.beats(higher, c, c) {
            let mut left = own.to_vec();
            left.remove(i);
            best = best.max(1 + most_beaten(game, &left, rest));
        }
    }
    best
}

fn check(view: &TableView, advice: &PlanAdvice) {
    let game = view.contract.expect("a game").game;
    let at = format!("game {game:?}, hand {:?}, plan {advice:?}", view.hand);
    let out = outside(view);
    let plan = &advice.plan;
    let declarer = view.declarer == Some(PlayerId::HUMAN);
    let seat = |p: usize| view.players[p].seat;
    let decl = view.declarer.expect("a declarer").index();
    let augen = |cards: &[Card]| cards.iter().map(|c| c.augen()).sum::<u8>();
    let beaten = |card: Card| {
        out.iter()
            .any(|&o| game.follow(o) == game.follow(card) && game.beats(o, card, card))
    };
    let own = |cards: &[Card]| cards.iter().all(|c| view.hand.contains(c));
    let defenders: u8 = (0..3)
        .filter(|&p| p != decl)
        .map(|p| view.trick_augen[p])
        .sum();
    if let Some(first) = plan.first {
        assert!(view.legal_actions.contains(&Action::Play(first)), "{at}");
    }
    match &plan.body {
        PlanBody::Declarer(d) => {
            assert!(declarer && game != GameType::Null, "{at}");
            let mut trumps: Vec<Card> = out.iter().copied().filter(|&c| game.is_trump(c)).collect();
            trumps.sort();
            let mut named = d.trumpf_out.clone();
            named.sort();
            assert_eq!(named, trumps, "{at}");
            assert_eq!(d.skat_unknown, view.own_skat.is_none(), "{at}");
            assert_eq!(d.trumpf == TrumpfPlan::NoneOut, trumps.is_empty(), "{at}");
            if plan.first.is_some_and(|c| game.is_trump(c)) && !trumps.is_empty() {
                assert_eq!(d.trumpf, TrumpfPlan::Draw, "{at}");
            }
            assert!(
                own(&d.sure) && own(&d.standing) && own(&d.losers) && own(&d.held_tens),
                "{at}"
            );
            for &c in &d.sure {
                assert!(game.is_trump(c) && !beaten(c), "{c:?} {at}");
            }
            for &c in &d.standing {
                assert!(!game.is_trump(c) && !beaten(c), "{c:?} {at}");
            }
            for &c in d.losers.iter().chain(&d.held_tens) {
                assert!(!game.is_trump(c) && beaten(c), "{c:?} {at}");
            }
            // Each higher card outside takes at most one own card of its suit.
            for suit in Suit::ALL {
                let of = |c: &Card| !game.is_trump(*c) && c.suit() == suit;
                let mut own: Vec<Card> = view.hand.iter().copied().filter(of).collect();
                own.retain(|c| c.rank() != Rank::Zehn);
                let listed: Vec<Card> = d.losers.iter().copied().filter(of).collect();
                let outside: Vec<Card> = out.iter().copied().filter(of).collect();
                let most = most_beaten(game, &own, &outside);
                assert_eq!(listed.len(), most, "{suit:?} {at}");
                let higher = outside
                    .iter()
                    .filter(|&&o| own.iter().any(|&c| game.beats(o, c, c)));
                assert!(listed.len() <= higher.count(), "{suit:?} {at}");
            }
            // Every own Zehn below an Ace still outside is held back.
            for &c in view.hand.iter().filter(|&&c| !game.is_trump(c)) {
                if c.rank() == Rank::Zehn && beaten(c) && plan.first != Some(c) {
                    assert!(d.held_tens.contains(&c), "{c:?} {at}");
                }
            }
            let skat = view.own_skat.as_deref().map_or(0, augen);
            assert_eq!(d.own, view.trick_augen[decl] + skat, "{at}");
            assert_eq!(d.need, 61u8.saturating_sub(d.own), "{at}");
            assert_eq!(d.high_augen, augen(&d.sure) + augen(&d.standing), "{at}");
        }
        PlanBody::Defender(d) => {
            assert!(!declarer && game != GameType::Null, "{at}");
            assert_eq!(d.own, defenders, "{at}");
            assert_eq!(d.need, 60u8.saturating_sub(defenders), "{at}");
            assert!(own(&d.high), "{at}");
            for &c in &d.high {
                assert!(!beaten(c), "{c:?} {at}");
            }
            if let Some(short) = d.short.filter(|s| s.void) {
                let open = view.open_cards.as_ref().unwrap();
                assert!(
                    open.hands[decl]
                        .iter()
                        .all(|&c| game.is_trump(c) || c.suit() != short.suit),
                    "{at}"
                );
            }
            if let Some(o) = d.opening
                && o.now
            {
                let first = plan.first.expect("an advised lead");
                assert_eq!(
                    o.suit,
                    (!game.is_trump(first)).then(|| first.suit()),
                    "{at}"
                );
            }
        }
        PlanBody::Null(n) => {
            assert!(declarer && game == GameType::Null, "{at}");
            assert!(own(&n.cards), "{at}");
            assert!(n.cards.iter().all(|c| Some(c.suit()) == n.danger), "{at}");
            assert_eq!(
                plan.first,
                advice.null.map(|a| a.card).or(plan.first),
                "{at}"
            );
        }
    }
    for broken in &plan.broken {
        match broken {
            Broken::TrumpfSplit { holder, count } => {
                let p = (0..3).find(|&p| seat(p) == *holder).unwrap();
                let held = view.open_cards.as_ref().unwrap().hands[p]
                    .iter()
                    .filter(|&&c| game.is_trump(c))
                    .count();
                assert_eq!(held, usize::from(*count), "{at}");
            }
            Broken::Reached { own } => assert!(*own >= if declarer { 61 } else { 60 }, "{at}"),
            Broken::Lost { theirs } => assert!(*theirs >= if declarer { 60 } else { 61 }, "{at}"),
            Broken::NotShort { suit, cards } => {
                assert!(
                    cards.len() > 1 && cards.iter().all(|c| c.suit() == *suit),
                    "{at}"
                );
            }
            Broken::Trumped { card } => assert!(!view.hand.contains(card), "{at}"),
            Broken::DangerGone { .. } => assert_eq!(game, GameType::Null, "{at}"),
        }
    }
}

/// Plays one game; checks the plan at each own card. Returns the number of
/// first-card and later plans and the kinds of broken lines.
fn play(seed: u64, want: Want, seen: &mut BTreeMap<String, usize>) -> (usize, usize) {
    let mut s = session(seed);
    let (mut first, mut later) = (0, 0);
    for _ in 0..600 {
        s.run_opponents();
        let v = s.view();
        if v.series_finished || v.can_next_game {
            break;
        }
        if v.legal_actions.is_empty() {
            continue;
        }
        if v.phase == Phase::Spiel {
            let game = v.contract.unwrap().game;
            let declaring = v.declarer == Some(PlayerId::HUMAN);
            let fits = match want {
                Want::Farbe => declaring && matches!(game, GameType::Farbe(_)),
                Want::Grand => declaring && game == GameType::Grand,
                Want::Null => declaring && game == GameType::Null,
                Want::Defend => !declaring && game != GameType::Null,
            };
            if !fits {
                break;
            }
            assert!(v.coach.plan_available, "no plan offered at an own card");
            s.execute(Command::RequestGamePlan).unwrap();
            let lead = v.coach.lead_available;
            if lead {
                s.execute(Command::RequestLead).unwrap();
            }
            answer(&mut s);
            let v = s.view();
            let PlanState::Ready(advice) = &v.coach.plan else {
                panic!("no plan: {:?}", v.coach.plan);
            };
            assert_eq!(advice.plan.opening, v.tricks_played == 0);
            if advice.plan.opening {
                assert!(advice.plan.broken.is_empty());
                first += 1;
            } else {
                later += 1;
            }
            // The first step is the card the card advice names.
            if lead && let LeadState::Ready(card) = &v.coach.lead {
                match card.as_ref() {
                    PlayAdvice::Recommended(r) => assert_eq!(advice.plan.first, Some(r.card)),
                    PlayAdvice::Undecided => assert_eq!(advice.plan.first, None),
                }
            }
            check(&v, advice);
            for b in &advice.plan.broken {
                let name = format!("{b:?}");
                let kind = name.split([' ', '{']).next().unwrap().to_string();
                *seen.entry(kind).or_default() += 1;
            }
        }
        let v = s.view();
        // A Null below the bid is refused: that deal is not used.
        if s.execute(Command::Act(act(&v, want, seed))).is_err() {
            break;
        }
    }
    (first, later)
}

#[test]
fn every_named_card_and_count_holds_on_forty_seeded_positions() {
    let mut seen = BTreeMap::new();
    let mut openings = BTreeMap::new();
    let mut later = 0;
    for want in [Want::Farbe, Want::Grand, Want::Null, Want::Defend] {
        let mut found = 0;
        for seed in 0..300 {
            let (first, more) = play(seed, want, &mut seen);
            found += first;
            later += more;
            if found == 12 {
                break;
            }
        }
        openings.insert(want, found);
    }
    println!("openings {openings:?}, later {later}, broken {seen:?}");
    assert!(openings.values().all(|&n| n == 12), "{openings:?}");
    assert!(later >= 100, "{later}");
    assert!(seen.len() >= 3, "too few broken plans seen: {seen:?}");
}
