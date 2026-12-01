// SPDX-License-Identifier: EUPL-1.2

//! Exact card-play mechanisms of one trick (#44, `docs/coach.md`).
//!
//! Two narrow deductions about the trick in progress after the deciding
//! seat's card, from its [`PlayerView`] only:
//!
//! - [`Abstich`]: an opponent who plays later in this trick can trump the
//!   seat's full side card (Ass or Zehn) that currently wins the trick. It
//!   can only if it holds no card of the led side suit **and** at least one
//!   Trumpf (follow-suit rule, ISkO). Farbspiel and Grand.
//! - [`Overtake`]: a defender plays second to the declarer's lead without
//!   taking the trick; the partner, who plays last, can legally beat the
//!   declarer's card: with a higher card of the led class, or, holding no
//!   card of a led side suit, with a Trumpf. Farbspiel and Grand.
//!
//! Null has its own exact question, [`null_overtake`]: whether a later
//! defender can take the trick from the declarer's winning card. It is not a
//! [`Mechanism`] and leaves [`mechanisms`] and [`absence`] unchanged.
//!
//! "Possible" means at least one distribution of the hidden cards that
//! satisfies every hard constraint of the view (sizes, seen cards, proven
//! voids; [`crate::sampling`]) meets the condition, "certain" means every
//! one does. Neither says the seat *will* play that way, which card is
//! better to play, or anything about later tricks. A remaining Trumpf
//! count alone proves no Abstich for a seat, and a void alone does not
//! prove that the partner wins: both conditions are checked jointly.
//!
//! Feasibility is decided exactly, without enumerating distributions:
//! hidden cards go to at most three places (two hands and an unknown Skat)
//! with fixed sizes, so a distribution exists if and only if, for every
//! set of places, the cards that may only go there fit into them (Hall's
//! condition).

use skat_core::{Action, Card, CardSet, Follow, GameType, Phase, PlayerView, Rank, Seat};

use crate::sampling::{Place, Slot, constraints};
use crate::trick::TrickState;

/// Proven Augen after a legal last-seat card completes the trick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AugenBalance {
    /// Augen in the completed trick.
    pub trick_augen: u8,
    /// Whether the declarer's side wins the trick.
    pub declarer_wins: bool,
    /// Proven declarer Augen, including the own known discard when available.
    pub declarer_augen: u8,
    /// Whether the declarer total excludes the unknown Skat.
    pub declarer_lower_bound: bool,
    /// Augen won by the defenders.
    pub defenders_augen: u8,
    /// Augen to 61 from the proven total; an upper bound if the Skat is unknown.
    pub declarer_to_61: u8,
    /// Augen still needed by the defenders to reach 60.
    pub defenders_to_60: u8,
    /// Augen still needed by the defenders to reach 31.
    pub defenders_to_31: u8,
}

/// Count only the acting seat's known Augen after `card` completes a trick.
/// No inference is made about the unknown Skat or the best move.
pub fn augen_balance(view: &PlayerView, card: Card) -> Option<AugenBalance> {
    let position = Position::of(view, card)?;
    let contract = view.contract?;
    if contract.ouvert
        || view.current_seat != Some(view.seat)
        || view.current_trick.cards[2].is_some()
        || position.before.len() != 2
        || Seat::from_index(position.leader.index() + 2) != view.seat
    {
        return None;
    }
    let state = TrickState::of(position.game, &view.current_trick);
    let winner = if state.beaten_by(position.game, card) {
        view.seat
    } else {
        state.best_seat?
    };
    let trick_augen = position.before.iter().map(|c| c.augen()).sum::<u8>() + card.augen();
    let declarer_wins = winner == position.declarer;
    let known_skat = if view.seat == position.declarer && !contract.hand {
        view.own_skat
    } else {
        None
    };
    let mut declarer_augen = known_skat.map_or(0, CardSet::augen);
    let mut defenders_augen = 0;
    for trick in &view.tricks {
        if trick.winner == position.declarer {
            declarer_augen += trick.augen();
        } else {
            defenders_augen += trick.augen();
        }
    }
    if declarer_wins {
        declarer_augen += trick_augen;
    } else {
        defenders_augen += trick_augen;
    }
    Some(AugenBalance {
        trick_augen,
        declarer_wins,
        declarer_augen,
        declarer_lower_bound: known_skat.is_none(),
        defenders_augen,
        declarer_to_61: 61u8.saturating_sub(declarer_augen),
        defenders_to_60: 60u8.saturating_sub(defenders_augen),
        defenders_to_31: 31u8.saturating_sub(defenders_augen),
    })
}

/// How sure a mechanism is, over the hidden distributions consistent with
/// the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Certainty {
    /// At least one consistent distribution meets the condition, not all.
    Possible,
    /// Every consistent distribution meets it.
    Certain,
}

/// The kind of a [`Mechanism`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MechanismKind {
    /// [`Mechanism::Abstich`].
    Abstich,
    /// [`Mechanism::Overtake`].
    Overtake,
}

/// An opponent who plays later in this trick can trump the seat's side
/// card ([`Mechanism::Abstich`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Abstich {
    /// The opponent; it plays after the deciding seat in this trick.
    pub seat: Seat,
    /// The deciding seat's card: Ass or Zehn of the led side suit, winning
    /// the trick so far.
    pub card: Card,
    /// Whether `seat` can trump: possible or certain.
    pub certainty: Certainty,
    /// Cards of the led side suit the deciding seat has not seen.
    pub suit_unseen: CardSet,
    /// Trumpf the deciding seat has not seen.
    pub trumpf_unseen: CardSet,
}

/// Proof that no later opponent can trump the seat's side card: the
/// complement of [`Abstich`], see [`absence`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Absence {
    /// The first later opponent in seat order; every later opponent is
    /// proven unable to trump.
    pub seat: Seat,
    /// The deciding seat's card.
    pub card: Card,
    /// Cards of the led side suit the deciding seat has not seen.
    pub suit_unseen: CardSet,
    /// Trumpf the deciding seat has not seen (empty: all accounted for).
    pub trumpf_unseen: CardSet,
    /// Unseen cards `seat` may hold in some consistent distribution.
    pub possible: CardSet,
}

/// The partner, playing last, can beat the declarer's card
/// ([`Mechanism::Overtake`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Overtake {
    /// The partner (a defender) who plays last in this trick.
    pub partner: Seat,
    /// The declarer, who led.
    pub declarer: Seat,
    /// The declarer's led card, still winning after the deciding seat's
    /// card.
    pub best: Card,
    /// Its class: Trumpf or the led side suit.
    pub led: Follow,
    /// The deciding seat's card.
    pub card: Card,
    /// Whether the partner can beat `best`: possible or certain.
    pub certainty: Certainty,
    /// Unseen cards of the led class that beat `best` and that the partner
    /// may hold.
    pub higher: CardSet,
    /// A side suit was led and the partner may hold none of it and a
    /// Trumpf.
    pub trumping: bool,
}

/// An exact mechanism of the trick after the deciding seat's card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Mechanism {
    /// See [`Abstich`].
    Abstich(Abstich),
    /// See [`Overtake`].
    Overtake(Overtake),
}

impl Mechanism {
    /// Its kind.
    pub fn kind(&self) -> MechanismKind {
        match self {
            Mechanism::Abstich(_) => MechanismKind::Abstich,
            Mechanism::Overtake(_) => MechanismKind::Overtake,
        }
    }
}

/// The mechanisms of the trick in progress after `view.seat` plays
/// `action`, from the view only. Empty for other actions, outside card play,
/// in Null, when neither mechanism's position applies, or when the view is
/// inconsistent.
pub fn mechanisms(view: &PlayerView, action: Action) -> Vec<Mechanism> {
    let Action::Play(card) = action else {
        return Vec::new();
    };
    let Some(position) = Position::of(view, card) else {
        return Vec::new();
    };
    let candidates = position.abstich_seats(view);
    let overtake = position.overtake(view);
    if candidates.is_empty() && overtake.is_none() {
        return Vec::new();
    }
    let Some(places) = Places::of(view) else {
        return Vec::new();
    };
    let mut out: Vec<Mechanism> = candidates
        .into_iter()
        .filter_map(|seat| position.abstich(&places, seat))
        .map(Mechanism::Abstich)
        .collect();
    if let Some((partner, declarer, best)) = overtake {
        out.extend(
            position
                .overtake_by(&places, partner, declarer, best)
                .map(Mechanism::Overtake),
        );
    }
    out
}

/// Whether `view.seat` playing `card` is a full side card that wins the
/// trick so far and **no** later opponent can trump it in any distribution
/// consistent with the view. Anything not proven (other positions, an
/// inconsistent view, any opponent that can trump) is `None`; an empty
/// [`mechanisms`] list alone proves nothing. The unknown Skat is a hidden
/// place, never assumed to hold a Trumpf.
pub fn absence(view: &PlayerView, card: Card) -> Option<Absence> {
    let position = Position::of(view, card)?;
    let seat = position
        .abstich_seats(view)
        .into_iter()
        .min_by_key(|s| s.index())?;
    let places = Places::of(view)?;
    let candidates = position.abstich_seats(view);
    if candidates
        .into_iter()
        .any(|s| position.abstich(&places, s).is_some())
    {
        return None;
    }
    let suit = position.game.cards_of(position.game.follow(card));
    Some(Absence {
        seat,
        card,
        suit_unseen: suit & places.unseen,
        trumpf_unseen: position.game.trumps() & places.unseen,
        possible: places
            .unseen
            .iter()
            .filter(|&c| places.feasible(seat, CardSet::EMPTY, Some(CardSet::single(c))))
            .collect(),
    })
}

/// How far a later defender's chance to take the trick reaches over the
/// hidden distributions ([`NullOvertake`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Overtaking {
    /// No consistent distribution lets a later defender take the trick.
    Never,
    /// Some consistent distributions do, not all.
    Possible,
    /// Every consistent distribution does.
    Certain,
}

/// Whether a later defender can take the trick from the Null declarer's
/// winning card ([`null_overtake`]). This is the defenders' ability to win
/// the trick with a legal play, not their choice to do so.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NullOvertake {
    /// The declarer's card, winning the trick so far.
    pub card: Card,
    /// The defenders who play after it, in seat order (one or two).
    pub later: Vec<Seat>,
    /// The result over every consistent distribution.
    pub outcome: Overtaking,
    /// Unseen cards of the led suit that beat `card` in Null order.
    pub higher_unseen: CardSet,
    /// Those a later defender may hold in some consistent distribution.
    pub higher_possible: CardSet,
}

/// For the Null declarer's view, whether a defender playing later in this
/// trick can take it from `card`, which wins the trick so far, in every,
/// some or no hidden distribution consistent with the view.
///
/// Null order (7 to Ass, Buben between Zehn and Dame, in their suit) and
/// forced following decide it: a later defender can take the trick if and
/// only if it holds a card of the led suit above `card`; with none of the
/// suit it must discard and cannot win. The question is exact (Hall's
/// condition over both later hands and an unknown Skat), without sampling
/// or evaluation.
///
/// `None` (refused): other game types, other seats' views (a defender's
/// Ouvert view included), actions that are not legal plays, a card that
/// does not win the trick so far, no later defender (declarer last), or an
/// inconsistent view. Ouvert is otherwise handled: the declarer's own view
/// does not show the defenders' hands.
pub fn null_overtake(view: &PlayerView, card: Card) -> Option<NullOvertake> {
    let game = view.contract.map(|c| c.game)?;
    if game != GameType::Null
        || view.phase != Phase::Spiel
        || view.declarer != Some(view.seat)
        || !view.hand.contains(card)
        || !view.legal_actions.contains(&Action::Play(card))
    {
        return None;
    }
    let before = view.current_trick.cards.iter().flatten().count();
    let leader = if before == 0 {
        view.seat
    } else {
        view.current_trick.leader?
    };
    let later: Vec<Seat> = (before + 1..3)
        .map(|i| Seat::from_index(leader.index() + i))
        .collect();
    if later.is_empty() || !TrickState::of(game, &view.current_trick).beaten_by(game, card) {
        return None;
    }
    let places = Places::of(view)?;
    let led = view
        .current_trick
        .cards
        .iter()
        .flatten()
        .next()
        .copied()
        .unwrap_or(card);
    let class = game.cards_of(game.follow(led));
    let beats: CardSet = class.iter().filter(|&c| game.beats(c, card, led)).collect();
    let higher_unseen = beats & places.unseen;
    let higher_possible: CardSet = higher_unseen
        .iter()
        .filter(|&c| {
            later
                .iter()
                .any(|&s| places.feasible(s, CardSet::EMPTY, Some(CardSet::single(c))))
        })
        .collect();
    let outcome = if higher_possible.is_empty() {
        Overtaking::Never
    } else if places.feasible_without(&later, beats) {
        Overtaking::Possible
    } else {
        Overtaking::Certain
    };
    Some(NullOvertake {
        card,
        later,
        outcome,
        higher_unseen,
        higher_possible,
    })
}

/// How far the Null declarer's chance to stay under reaches over the hidden
/// distributions ([`NullStayUnder`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Staying {
    /// No consistent distribution lets the declarer stay under.
    Never,
    /// Some consistent distributions do, not all.
    Possible,
    /// Every consistent distribution does.
    Certain,
}

/// Whether the Null declarer, still to play, can legally avoid taking the
/// trick ([`null_stay_under`]). This is the declarer's ability, not their
/// choice.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NullStayUnder {
    /// The defender's card.
    pub card: Card,
    /// The declarer, who plays after it.
    pub declarer: Seat,
    /// Whether the partner plays between `card` and the declarer.
    pub partner_between: bool,
    /// The declarer can stay under whatever legal card the partner plays
    /// between (equal to `outcome_some_reply` without a partner between).
    pub outcome: Staying,
    /// The declarer can stay under after at least one legal partner card.
    pub outcome_some_reply: Staying,
}

/// For a Null defender's view, whether the declarer, who plays later in this
/// trick, can legally play a card that does not win the trick against the
/// cards then on the table, in every, some or no hidden distribution
/// consistent with the view.
///
/// In Null (no Trumpf) only a card of the led suit can win, and following is
/// forced: the declarer can stay under if and only if it holds no card of
/// the led suit (any discard is legal) or one that does not beat the best
/// led-suit card on the table. The question is exact: the unseen cards of the
/// led suit are assigned to the hidden places (the hands and an unknown Skat)
/// in every way the hard constraints of `sampling` allow, and the rest is
/// decided by Hall's condition. Null Ouvert uses the visible declarer hand.
///
/// "On the table" means at the declarer's turn. If the partner plays
/// between (the viewer leads and the declarer is third), the partner's
/// legal replies are enumerated per distribution: `outcome` needs the
/// declarer to stay under after every legal reply, `outcome_some_reply`
/// after at least one. Without a partner between both are the same, and
/// the result concerns the cards already on the table. Later tricks and the
/// choice of the declarer are not covered.
///
/// `None` (refused): other game types, the declarer's own view, a declarer
/// who has already played in this trick, cards that are not legal plays,
/// or an inconsistent view.
pub fn null_stay_under(view: &PlayerView, card: Card) -> Option<NullStayUnder> {
    let game = view.contract.map(|c| c.game)?;
    let declarer = view.declarer?;
    if game != GameType::Null
        || view.phase != Phase::Spiel
        || declarer == view.seat
        || !view.hand.contains(card)
        || !view.legal_actions.contains(&Action::Play(card))
    {
        return None;
    }
    let before: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    let leader = if before.is_empty() {
        view.seat
    } else {
        view.current_trick.leader?
    };
    let declarer_position = (declarer.index() + 3 - leader.index()) % 3;
    if declarer_position <= before.len() {
        return None;
    }
    let partner_between = declarer_position == 2 && before.is_empty();
    let partner = [
        Seat::from_index(1),
        Seat::from_index(2),
        Seat::from_index(0),
    ]
    .into_iter()
    .find(|&p| p != view.seat && p != declarer)?;
    let places = Places::of(view)?;
    let led = before.first().copied().unwrap_or(card);
    let class = game.cards_of(game.follow(led));
    let best = before
        .iter()
        .chain([&card])
        .fold(led, |b, &c| if game.beats(c, b, led) { c } else { b });
    let stays = |hand: CardSet, best: Card| {
        hand.is_empty() || hand.iter().any(|c| !game.beats(c, best, led))
    };
    let unseen_led: Vec<Card> = (class & places.unseen).iter().collect();
    let slot_of = |p: Seat| places.slots.iter().position(|s| s.place == Place::Seat(p));
    let (declarer_slot, partner_slot) = (slot_of(declarer), slot_of(partner));
    // Tally: consistent distributions, those where the declarer stays under
    // after every / after some legal partner card.
    let mut tally = [0usize; 3];
    let mut visit = |assigned: &[CardSet]| {
        let slots: Vec<Slot> = places
            .slots
            .iter()
            .zip(assigned)
            .map(|(s, &a)| Slot {
                allowed: (s.allowed - class) | a,
                ..*s
            })
            .collect();
        if !hall(&slots, places.unseen) {
            return;
        }
        let holds = |p: Seat, slot: Option<usize>| {
            (places.known[p.index()] & class) | slot.map_or(CardSet::EMPTY, |i| assigned[i])
        };
        let declarer_hand = holds(declarer, declarer_slot);
        let (every, some) = if partner_between {
            let partner_hand = holds(partner, partner_slot);
            let after = |reply: Option<Card>| {
                let b = reply.map_or(best, |r| if game.beats(r, best, led) { r } else { best });
                stays(declarer_hand, b)
            };
            if partner_hand.is_empty() {
                let v = after(None);
                (v, v)
            } else {
                (
                    partner_hand.iter().all(|r| after(Some(r))),
                    partner_hand.iter().any(|r| after(Some(r))),
                )
            }
        } else {
            let v = stays(declarer_hand, best);
            (v, v)
        };
        tally[0] += 1;
        tally[1] += usize::from(every);
        tally[2] += usize::from(some);
    };
    assign_cards(
        &unseen_led,
        &places.slots,
        &mut vec![CardSet::EMPTY; places.slots.len()],
        &mut visit,
    );
    let [total, every, some] = tally;
    let staying = |n: usize| match n {
        0 => Staying::Never,
        n if n == total => Staying::Certain,
        _ => Staying::Possible,
    };
    // `hall` held for the view, so at least one distribution exists.
    (total > 0).then(|| NullStayUnder {
        card,
        declarer,
        partner_between,
        outcome: staying(every),
        outcome_some_reply: staying(some),
    })
}

/// Every way to place `cards` into the allowed places (ignoring sizes, which
/// the caller's Hall check enforces), calling `visit` with the cards per slot.
fn assign_cards(
    cards: &[Card],
    slots: &[Slot],
    assigned: &mut Vec<CardSet>,
    visit: &mut impl FnMut(&[CardSet]),
) {
    let Some((&card, rest)) = cards.split_first() else {
        return visit(assigned);
    };
    for (i, slot) in slots.iter().enumerate() {
        if slot.allowed.contains(card) && assigned[i].len() < usize::from(slot.size) {
            assigned[i].insert(card);
            assign_cards(rest, slots, assigned, visit);
            assigned[i].remove(card);
        }
    }
}

/// The trick in progress and the card about to be played.
struct Position {
    game: GameType,
    declarer: Seat,
    seat: Seat,
    card: Card,
    leader: Seat,
    /// Cards already in the trick, in play order.
    before: Vec<Card>,
}

impl Position {
    fn of(view: &PlayerView, card: Card) -> Option<Position> {
        let game = view.contract.map(|c| c.game)?;
        if view.phase != Phase::Spiel
            || game == GameType::Null
            || !view.hand.contains(card)
            || !view.legal_actions.contains(&Action::Play(card))
        {
            return None;
        }
        let before: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
        let leader = if before.is_empty() {
            view.seat
        } else {
            view.current_trick.leader?
        };
        Some(Position {
            game,
            declarer: view.declarer?,
            seat: view.seat,
            card,
            leader,
            before,
        })
    }

    /// The seats that play after the deciding seat in this trick.
    fn after(&self) -> impl Iterator<Item = Seat> + '_ {
        (self.before.len() + 1..3).map(|i| Seat::from_index(self.leader.index() + i))
    }

    fn opponent(&self, other: Seat) -> bool {
        other != self.seat && (self.seat == self.declarer || other == self.declarer)
    }

    /// Opponents playing later whose Abstich is worth checking: the card is
    /// the Ass or Zehn of the led side suit and wins the trick so far.
    fn abstich_seats(&self, view: &PlayerView) -> Vec<Seat> {
        let Follow::Farbe(_) = self.game.follow(self.card) else {
            return Vec::new();
        };
        let led = self.before.first().copied().unwrap_or(self.card);
        let winning =
            TrickState::of(self.game, &view.current_trick).beaten_by(self.game, self.card);
        if !matches!(self.card.rank(), Rank::Ass | Rank::Zehn)
            || self.game.follow(led) != self.game.follow(self.card)
            || !winning
        {
            return Vec::new();
        }
        self.after().filter(|&s| self.opponent(s)).collect()
    }

    fn abstich(&self, places: &Places, seat: Seat) -> Option<Abstich> {
        let suit = self.game.cards_of(self.game.follow(self.card));
        let trumps = self.game.trumps();
        let possible = places.feasible(seat, suit, Some(trumps));
        if !possible {
            return None;
        }
        let certain = !places.feasible(seat, CardSet::EMPTY, Some(suit))
            && !places.feasible(seat, trumps, None);
        Some(Abstich {
            seat,
            card: self.card,
            certainty: certainty(certain),
            suit_unseen: suit & places.unseen,
            trumpf_unseen: trumps & places.unseen,
        })
    }

    /// `(partner, declarer, declarer's card)` if a defender plays second to
    /// the declarer's lead and the declarer's card still wins after it.
    fn overtake(&self, view: &PlayerView) -> Option<(Seat, Seat, Card)> {
        let &[best] = self.before.as_slice() else {
            return None;
        };
        if self.seat == self.declarer || self.leader != self.declarer {
            return None;
        }
        let partner = self.after().next()?;
        let still_best =
            !TrickState::of(self.game, &view.current_trick).beaten_by(self.game, self.card);
        (partner != self.declarer && still_best).then_some((partner, self.declarer, best))
    }

    fn overtake_by(
        &self,
        places: &Places,
        partner: Seat,
        declarer: Seat,
        best: Card,
    ) -> Option<Overtake> {
        let class = self.game.follow(best);
        let follow = self.game.cards_of(class);
        let trumps = self.game.trumps();
        let beats = follow
            .iter()
            .filter(|&c| self.game.beats(c, best, best))
            .collect::<CardSet>();
        let higher: CardSet = (beats & places.unseen)
            .iter()
            .filter(|&c| places.feasible(partner, CardSet::EMPTY, Some(CardSet::single(c))))
            .collect();
        let side = matches!(class, Follow::Farbe(_));
        let trumping = side && places.feasible(partner, follow, Some(trumps));
        if higher.is_empty() && !trumping {
            return None;
        }
        // Cannot beat: holds the led class but nothing higher, or (side
        // suit) holds neither the led suit nor Trumpf.
        let lower = follow - beats;
        let cannot = places.feasible(partner, beats, Some(lower))
            || (side && places.feasible(partner, follow | trumps, None))
            || (!side && places.feasible(partner, beats, None));
        Some(Overtake {
            partner,
            declarer,
            best,
            led: class,
            card: self.card,
            certainty: certainty(!cannot),
            higher,
            trumping,
        })
    }
}

fn certainty(certain: bool) -> Certainty {
    if certain {
        Certainty::Certain
    } else {
        Certainty::Possible
    }
}

/// The hidden places of a view, for exact feasibility questions.
pub(crate) struct Places {
    slots: Vec<Slot>,
    known: [CardSet; 3],
    pub(crate) unseen: CardSet,
}

impl Places {
    /// The places of `view`; `None` if the view admits no distribution.
    pub(crate) fn of(view: &PlayerView) -> Option<Places> {
        let (known, unseen, slots) = constraints(view).ok()?;
        hall(&slots, unseen).then_some(Places {
            slots,
            known: known.hands,
            unseen,
        })
    }

    /// The places as an outside observer sees them: only played cards, hand
    /// sizes and proven voids are used; no hand and no discard is known, so
    /// the Skat is an unknown place for every seat. `None` for Ouvert, outside
    /// card play, or if no distribution fits.
    pub(crate) fn public(view: &PlayerView) -> Option<Places> {
        let contract = view.contract?;
        if contract.ouvert || view.phase != Phase::Spiel {
            return None;
        }
        let mut played = CardSet::EMPTY;
        for trick in &view.tricks {
            for card in trick.cards {
                played.insert(card);
            }
        }
        for card in view.current_trick.cards.into_iter().flatten() {
            played.insert(card);
        }
        let unseen = CardSet::ALL - played;
        let voids = view.proven_voids();
        let mut slots: Vec<Slot> = Seat::ALL
            .into_iter()
            .map(|seat| Slot {
                place: Place::Seat(seat),
                size: view.hand_sizes[seat.index()],
                allowed: unseen - voids[seat.index()],
            })
            .collect();
        slots.push(Slot {
            place: Place::Skat,
            size: 2,
            allowed: unseen,
        });
        hall(&slots, unseen).then_some(Places {
            slots,
            known: [CardSet::EMPTY; 3],
            unseen,
        })
    }

    /// Whether some consistent distribution gives `seat` no card of
    /// `forbid` and, if `require` is given, at least one card of it.
    pub(crate) fn feasible(&self, seat: Seat, forbid: CardSet, require: Option<CardSet>) -> bool {
        let known = self.known[seat.index()];
        if !(known & forbid).is_empty() {
            return false;
        }
        let mut slots = self.slots.clone();
        let own = slots.iter().position(|s| s.place == Place::Seat(seat));
        if let Some(i) = own {
            slots[i].allowed -= forbid;
        }
        match require {
            None => hall(&slots, self.unseen),
            Some(require) if !(known & require).is_empty() => hall(&slots, self.unseen),
            Some(require) => {
                let Some(i) = own.filter(|&i| slots[i].size > 0) else {
                    return false;
                };
                (require & self.unseen & slots[i].allowed)
                    .iter()
                    .any(|card| {
                        let mut forced = slots.clone();
                        forced[i].size -= 1;
                        let mut unseen = self.unseen;
                        unseen.remove(card);
                        hall(&forced, unseen)
                    })
            }
        }
    }
}

impl Places {
    /// Whether some consistent distribution gives none of `seats` a card of
    /// `forbid`.
    fn feasible_without(&self, seats: &[Seat], forbid: CardSet) -> bool {
        if seats
            .iter()
            .any(|s| !(self.known[s.index()] & forbid).is_empty())
        {
            return false;
        }
        let mut slots = self.slots.clone();
        for slot in &mut slots {
            if matches!(slot.place, Place::Seat(s) if seats.contains(&s)) {
                slot.allowed -= forbid;
            }
        }
        hall(&slots, self.unseen)
    }
}

/// Whether the `unseen` cards can fill `slots` exactly: the sizes add up,
/// and for every set of slots the cards allowed only there fit into them.
pub(crate) fn hall(slots: &[Slot], unseen: CardSet) -> bool {
    let total: usize = slots.iter().map(|s| usize::from(s.size)).sum();
    if total != unseen.len() {
        return false;
    }
    let masks: Vec<u8> = unseen
        .iter()
        .map(|card| {
            slots
                .iter()
                .enumerate()
                .filter(|(_, s)| s.allowed.contains(card))
                .fold(0u8, |m, (i, _)| m | 1 << i)
        })
        .collect();
    (0u8..1 << slots.len()).all(|set| {
        let only_there = masks.iter().filter(|&&m| m & !set == 0).count();
        let room: usize = slots
            .iter()
            .enumerate()
            .filter(|(i, _)| set & (1 << i) != 0)
            .map(|(_, s)| usize::from(s.size))
            .sum();
        only_there <= room
    })
}

/// Who leads the next trick after the viewing seat plays its last card of
/// this trick, and where the declarer then plays ([`next_lead`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NextLead {
    /// The trick's winner, who leads the next trick.
    pub leader: Seat,
    /// The declarer's play position in the next trick: 1 (leads), 2 or 3.
    pub declarer_position: u8,
}

/// The exact next leader if the viewing seat plays `action` as the last card
/// of the trick in progress. It follows from the two cards on the table, this
/// card and the seat order alone, never from a hidden card. `None` unless
/// `action` is a legal card played third in a Farbspiel or Grand trick. It
/// says nothing about whether taking or giving up the lead is better.
pub fn next_lead(view: &PlayerView, action: Action) -> Option<NextLead> {
    let Action::Play(card) = action else {
        return None;
    };
    let game = view.contract?.game;
    let declarer = view.declarer?;
    let leader = view.current_trick.leader?;
    let [Some(first), Some(second), None] = view.current_trick.cards else {
        return None;
    };
    if game == GameType::Null
        || view.current_seat != Some(view.seat)
        || !view.legal_actions.contains(&action)
    {
        return None;
    }
    let winner =
        Seat::from_index(leader.index() + skat_core::trick_winner(game, [first, second, card]));
    Some(NextLead {
        leader: winner,
        declarer_position: ((declarer.index() + 3 - winner.index()) % 3 + 1) as u8,
    })
}

/// How many opposing Trumpf can remain in the defenders' hands after the
/// declarer's Trumpf lead ([`trumpf_left`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrumpfLeft {
    /// The led Trumpf.
    pub card: Card,
    /// Fewest opposing Trumpf left after this trick in any compatible deal.
    pub min: u8,
    /// Most opposing Trumpf left after this trick in any compatible deal.
    pub max: u8,
    /// Whether every compatible distribution leaves none (`max == 0`).
    pub none_left: bool,
}

/// Bounds on the Trumpf currently held by the declarer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeclarerTrumpf {
    /// Fewest Trumpf in any compatible distribution.
    pub min: u8,
    /// Most Trumpf in any compatible distribution.
    pub max: u8,
}

/// Exact declarer Trumpf range from a leading defender's permitted view.
/// The unknown Skat and partner are separate places. This makes no claim
/// about the best lead. Refuses other roles, phases, Null, Ouvert, non-leads
/// and inconsistent views.
pub fn declarer_trumpf(view: &PlayerView) -> Option<DeclarerTrumpf> {
    let (places, declarer, trumps) = leading_defender(view)?;
    let (min, max) = places.trumpf_range(declarer, trumps)?;
    Some(DeclarerTrumpf { min, max })
}

/// The places, the declarer and the Trumpf of a leading defender's view in a
/// non-Ouvert Farbspiel or Grand; `None` for any other view.
pub(crate) fn leading_defender(view: &PlayerView) -> Option<(Places, Seat, CardSet)> {
    let contract = view.contract?;
    let declarer = view.declarer?;
    if contract.ouvert
        || contract.game == GameType::Null
        || view.phase != Phase::Spiel
        || declarer == view.seat
        || view.current_seat != Some(view.seat)
        || view.current_trick.leader.is_some_and(|s| s != view.seat)
        || !view.current_trick.is_empty()
    {
        return None;
    }
    Some((Places::of(view)?, declarer, contract.game.trumps()))
}

impl Places {
    /// Fewest and most Trumpf `seat` can hold over all consistent
    /// distributions. The unknown Skat and the other seat are separate
    /// places. `None` if `seat` has no place.
    pub(crate) fn trumpf_range(&self, seat: Seat, trumps: CardSet) -> Option<(u8, u8)> {
        let index = self
            .slots
            .iter()
            .position(|s| s.place == Place::Seat(seat))?;
        let slot = self.slots[index];
        let known = (self.known[seat.index()] & trumps).len() as u8;
        let mut range: Option<(u8, u8)> = None;
        for n in 0..=slot.size {
            let mut slots = self.slots.clone();
            slots[index] = Slot {
                size: n,
                allowed: slot.allowed & trumps,
                ..slot
            };
            slots.push(Slot {
                size: slot.size - n,
                allowed: slot.allowed - trumps,
                ..slot
            });
            if hall(&slots, self.unseen) {
                let count = known + n;
                range =
                    Some(range.map_or((count, count), |(lo, hi)| (lo.min(count), hi.max(count))));
            }
        }
        range
    }
}

/// Bounds on the opposing Trumpf left in the defenders' hands once both
/// followers have answered the declarer's lead of `card`. A follower holding
/// Trumpf must play exactly one of them, one holding none plays none, so the
/// bounds do not depend on which card a follower chooses. Proven voids, the
/// own known discard and the hand sizes are respected; an unknown Skat is a
/// hidden place whose Trumpf stay out of the defenders' hands. No best move
/// is claimed.
///
/// `None` (refused): any seat but the declarer, other phases, leading
/// elsewhere than to an empty trick, Null, Ouvert, a card that is not a
/// legal Trumpf lead or an inconsistent view.
pub fn trumpf_left(view: &PlayerView, card: Card) -> Option<TrumpfLeft> {
    let contract = view.contract?;
    let game = contract.game;
    if contract.ouvert
        || view.declarer != Some(view.seat)
        || view.current_seat != Some(view.seat)
        || view.current_trick.leader.is_some_and(|l| l != view.seat)
        || view.current_trick.cards.iter().flatten().next().is_some()
        || !game.trumps().contains(card)
    {
        return None;
    }
    let position = Position::of(view, card)?;
    let places = Places::of(view)?;
    let trumps = position.game.trumps() & places.unseen;
    let followers: Vec<usize> = places
        .slots
        .iter()
        .enumerate()
        .filter(|(_, s)| matches!(s.place, Place::Seat(_)))
        .map(|(i, _)| i)
        .collect();
    let [a, b] = followers[..] else {
        return None;
    };
    let t = trumps.len() as u8;
    let others = places.unseen - trumps;
    let (mut min, mut max) = (u8::MAX, 0);
    for ta in 0..=t {
        for tb in 0..=t - ta {
            for ts in 0..=t - ta - tb {
                let counts = [(a, ta), (b, tb)];
                let skat = places.slots.iter().position(|s| s.place == Place::Skat);
                if ta + tb + ts != t || (skat.is_none() && ts > 0) {
                    continue;
                }
                let fit = |cards: CardSet, take: &dyn Fn(u8, u8) -> Option<u8>| {
                    let slots: Option<Vec<Slot>> = places
                        .slots
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            let n = counts.iter().find(|c| c.0 == i).map_or(ts, |c| c.1);
                            Some(Slot {
                                size: take(s.size, n)?,
                                allowed: s.allowed & cards,
                                ..*s
                            })
                        })
                        .collect();
                    slots.is_some_and(|s| hall(&s, cards))
                };
                if fit(trumps, &|_, n| Some(n)) && fit(others, &|size, n| size.checked_sub(n)) {
                    let left = ta.saturating_sub(1) + tb.saturating_sub(1);
                    min = min.min(left);
                    max = max.max(left);
                }
            }
        }
    }
    (min != u8::MAX).then_some(TrumpfLeft {
        card,
        min,
        max,
        none_left: max == 0,
    })
}
