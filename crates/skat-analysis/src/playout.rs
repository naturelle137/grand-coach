// SPDX-License-Identifier: EUPL-1.2

//! The rules-of-thumb playout of [`crate::baseline::play`] on bare card
//! sets, for comparisons that need very many games (#828).
//!
//! It is the same policy, not a second one: every seat moves as
//! [`baseline::play`](crate::baseline::play) would from its own view, and
//! the settlement is `skat-core`'s [`settle`]. No `PlayerView` is built, so
//! a game costs about a microsecond. `matches_the_rule_engine` holds the two
//! together move for move.

use skat_core::{
    Card, CardSet, Contract, GameOutcome, GameResult, GameType, KontraLevel, Seat, legal_cards,
    settle, spitzen,
};

use crate::{hand, policy};

/// The facts of one game type that the playout asks for again and again.
pub(crate) struct Table {
    game: GameType,
    trumps: CardSet,
    /// Cards of a card's follow class that it beats when led.
    power: [u8; 32],
    /// The other cards of a card's follow class that beat it when led.
    higher: [CardSet; 32],
}

impl Table {
    pub(crate) fn new(game: GameType) -> Table {
        let mut table = Table {
            game,
            trumps: game.trumps(),
            power: [0; 32],
            higher: [CardSet::EMPTY; 32],
        };
        for card in CardSet::ALL.iter() {
            table.power[usize::from(card.index())] = hand::power(game, card) as u8;
            table.higher[usize::from(card.index())] = game
                .cards_of(game.follow(card))
                .iter()
                .filter(|&other| game.beats(other, card, card))
                .collect();
        }
        table
    }

    fn is_trump(&self, card: Card) -> bool {
        self.trumps.contains(card)
    }

    fn power(&self, card: Card) -> u8 {
        self.power[usize::from(card.index())]
    }

    /// Strength of `card` in a trick led with `led`: Trumpf over the led
    /// class over the rest.
    fn rank(&self, card: Card, led: Card) -> (u8, u8) {
        let tier = if self.is_trump(card) {
            2
        } else {
            u8::from(!self.is_trump(led) && card.suit() == led.suit())
        };
        (tier, self.power(card))
    }

    fn beats(&self, card: Card, best: Card, led: Card) -> bool {
        self.rank(card, led) > self.rank(best, led)
    }
}

/// What differs between the games of one comparison.
pub(crate) struct Setup<'a> {
    pub(crate) table: &'a Table,
    /// Hands at the start of card play, ten cards each.
    pub(crate) hands: [CardSet; 3],
    pub(crate) skat: CardSet,
    pub(crate) declarer: Seat,
    pub(crate) contract: Contract,
    pub(crate) bid: u16,
    /// Defenders who may still say Kontra (all `false` without Kontra/Re).
    pub(crate) kontra_eligible: [bool; 3],
}

/// Plays `setup` to the end and settles it.
pub(crate) fn play(setup: &Setup) -> GameResult {
    let table = setup.table;
    let game = table.game;
    let declarer = setup.declarer;
    let mut hands = setup.hands;
    let mut played = CardSet::EMPTY;
    let mut leader = Seat::Vorhand;
    let mut kontra = KontraLevel::None;
    let (mut augen, mut won, mut tricks) = (setup.skat.augen(), 0u8, 0u8);
    while tricks < 10 {
        let mut cards: [Option<Card>; 3] = [None; 3];
        let mut led: Option<Card> = None;
        let mut best: Option<(Card, Seat)> = None;
        for (position, slot) in cards.iter_mut().enumerate() {
            let seat = Seat::from_index(leader.index() + position);
            let own = hands[seat.index()];
            // Kontra is offered to a defender before their first card; an
            // Ouvert game's round always declines it.
            if tricks == 0
                && kontra == KontraLevel::None
                && !setup.contract.ouvert
                && setup.kontra_eligible[seat.index()]
                && seat != declarer
                && policy::wants_kontra(game, own)
            {
                kontra = KontraLevel::Kontra;
                if policy::wants_re(game, hands[declarer.index()] | setup.skat) {
                    kontra = KontraLevel::Re;
                }
            }
            let card = choose(&Turn {
                table,
                own,
                legal: legal_cards(game, own, led),
                played,
                led,
                best,
                declarer: seat == declarer,
                declarer_seat: declarer,
                last: position == 2,
            });
            hands[seat.index()].remove(card);
            played.insert(card);
            *slot = Some(card);
            let first = *led.get_or_insert(card);
            if best.is_none_or(|(b, _)| table.beats(card, b, first)) {
                best = Some((card, seat));
            }
        }
        let (_, winner) = best.expect("three cards played");
        leader = winner;
        tricks += 1;
        if winner == declarer {
            won += 1;
            augen += cards.iter().flatten().map(|c| c.augen()).sum::<u8>();
            if game == GameType::Null {
                break;
            }
        }
    }
    settle(&GameOutcome {
        declarer,
        contract: setup.contract,
        bid: setup.bid,
        spitzen: spitzen(game, setup.hands[declarer.index()] | setup.skat),
        declarer_augen: augen,
        declarer_tricks: won,
        tricks_played: tricks,
        kontra,
    })
}

struct Turn<'a> {
    table: &'a Table,
    own: CardSet,
    legal: CardSet,
    /// Every card played so far, the current trick included.
    played: CardSet,
    led: Option<Card>,
    /// The card winning the current trick and who played it.
    best: Option<(Card, Seat)>,
    declarer: bool,
    declarer_seat: Seat,
    last: bool,
}

/// Easy's card for this turn; ties break like the iterators in `baseline`
/// (`min_by_key` keeps the first card in legal order, `max_by_key` the last).
fn choose(turn: &Turn) -> Card {
    let table = turn.table;
    let cheap = |c: &Card| (table.is_trump(*c), c.augen(), table.power(*c));
    let elsewhere = CardSet::ALL - turn.own - turn.played;
    let master = |c: Card| (elsewhere & table.higher[usize::from(c.index())]).is_empty();
    let beats_table = |c: Card| match (turn.best, turn.led) {
        (Some((best, _)), Some(led)) => table.beats(c, best, led),
        _ => true,
    };
    let fallback = || turn.legal.iter().min_by_key(cheap).expect("a legal card");

    if table.game == GameType::Null {
        let highest_loser = turn
            .legal
            .iter()
            .filter(|&c| !beats_table(c))
            .max_by_key(|&c| table.power(c));
        return match turn.led {
            Some(_) if turn.declarer || turn.best.is_some_and(|(_, s)| s == turn.declarer_seat) => {
                highest_loser.unwrap_or_else(fallback)
            }
            _ => fallback(),
        };
    }

    if turn.led.is_none() {
        let trump = turn
            .legal
            .iter()
            .filter(|&c| table.is_trump(c))
            .max_by_key(|&c| table.power(c));
        if turn.declarer
            && !(table.trumps & elsewhere).is_empty()
            && let Some(card) = trump
        {
            return card;
        }
        return turn
            .legal
            .iter()
            .filter(|&c| !table.is_trump(c) && master(c))
            .max_by_key(|&c| c.augen())
            .unwrap_or_else(fallback);
    }

    let lowest_loser = || {
        turn.legal
            .iter()
            .filter(|&c| !beats_table(c))
            .min_by_key(cheap)
    };
    if !turn.declarer && turn.best.is_some_and(|(_, s)| s != turn.declarer_seat) {
        if turn.last || turn.best.is_some_and(|(b, _)| master(b)) {
            return turn
                .legal
                .iter()
                .max_by_key(|&c| (!table.is_trump(c), c.augen()))
                .unwrap_or_else(fallback);
        }
        return lowest_loser().unwrap_or_else(fallback);
    }
    let cheapest_winner = turn
        .legal
        .iter()
        .filter(|&c| beats_table(c))
        .min_by_key(|&c| (table.is_trump(c), table.power(c)));
    match cheapest_winner {
        Some(card) if turn.last || master(card) || table.is_trump(card) => card,
        _ => lowest_loser().unwrap_or_else(fallback),
    }
}

#[cfg(test)]
mod tests {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::{Rng, SeedableRng};
    use skat_core::{Action, Deal, Game, Phase, RuleConfig, kontra_eligible};

    use super::*;
    use crate::baseline;

    #[test]
    fn matches_the_rule_engine() {
        let mut rng = ChaCha8Rng::seed_from_u64(828);
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..6000 {
            let config = RuleConfig {
                kontra_re: seed % 2 == 0,
            };
            let mut game = Game::from_deal(Deal::from_seed(seed), config);
            // Vary who declares and at which bid.
            let bidding: &[Action] = match seed % 3 {
                0 => &[Action::Bid(18), Action::Pass, Action::Pass],
                1 => &[Action::Pass, Action::Bid(18), Action::Pass],
                _ => &[
                    Action::Bid(20),
                    Action::Hold,
                    Action::Pass,
                    Action::Bid(22),
                    Action::Pass,
                ],
            };
            for &action in bidding {
                game.apply(action).unwrap();
            }
            let declarer = game.current_seat().unwrap();
            let hand = seed % 5 == 0;
            if hand {
                game.apply(Action::Hand).unwrap();
            } else {
                game.apply(Action::TakeSkat).unwrap();
                let choices = game.legal_actions();
                let pick = rng.next_u32() as usize % choices.len();
                game.apply(choices[pick]).unwrap();
            }
            assert_eq!(game.phase(), Phase::Ansage);
            let choices = game.legal_actions();
            let pick = rng.next_u32() as usize % choices.len();
            let Action::Announce(announcement) = choices[pick] else {
                panic!("announcement")
            };
            game.apply(choices[pick]).unwrap();
            let history = game.view(declarer).bidding;
            let bid = game.view(declarer).bid;
            let setup_hands = Seat::ALL.map(|s| game.view(s).hand);
            let skat = CardSet::ALL - setup_hands[0] - setup_hands[1] - setup_hands[2];
            while let Some(seat) = game.current_seat() {
                let action = baseline::play(&game.view(seat));
                game.apply(action).unwrap();
            }
            let table = Table::new(announcement.game);
            let fast = play(&Setup {
                table: &table,
                hands: setup_hands,
                skat,
                declarer,
                contract: Contract::new(announcement, hand),
                bid,
                kontra_eligible: Seat::ALL
                    .map(|s| config.kontra_re && kontra_eligible(&history, s)),
            });
            let real = *game.result().unwrap();
            assert_eq!(fast, real, "seed {seed} {announcement:?}");
            seen.insert((
                announcement.game == GameType::Null,
                real.outcome.kontra.factor(),
            ));
        }
        // Null and trump games, with and without Kontra and Re, occurred.
        assert!(seen.len() >= 4, "{seen:?}");
    }
}
