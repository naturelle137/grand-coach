// SPDX-License-Identifier: EUPL-1.2

//! The learned opponent engine (D-07, #69): a [`NeuralOpponent`] asks a
//! [`NeuralModel`] of `skat-nn` and falls back to a Classic [`Opponent`]
//! whenever the model cannot decide.
//!
//! Information boundary (D-23): the model sees only the deciding seat's
//! [`PlayerView`]. Fallbacks are deterministic: the Classic opponent with
//! its own seed decides, and the reason is reported.

use std::sync::Arc;

use skat_analysis::Cancel;
use skat_core::{Action, PlayerView};
use skat_nn::{Choice, Fallback, ModelError, NeuralModel, Phases};

use crate::opponent::{KontraRule, is_kontra_choice, kontra_rule};
use crate::{Decision, Opponent};

/// Anything that decides for one seat from that seat's view. The arena
/// plays games between players.
pub trait Player {
    /// Chooses one of `view.legal_actions`; `None` if it is not this
    /// seat's turn. `cancel` may stop a search early.
    fn decide(&self, view: &PlayerView, cancel: Option<&Cancel>) -> Option<Decision>;
}

impl Player for Opponent {
    fn decide(&self, view: &PlayerView, cancel: Option<&Cancel>) -> Option<Decision> {
        Opponent::decide(self, view, cancel)
    }
}

/// A learned opponent: the model decides; the Classic opponent decides
/// whenever the model is missing or broken, does not cover the phase, or
/// produces an unusable output. Unless the Classic profile analyses Kontra
/// ([`crate::Profile::search_kontra`]), Kontra follows the rules of thumb
/// and the model only chooses among the other actions: the networks learned
/// the teacher's analysed Kontra, which is said almost always (#108).
#[derive(Clone, Debug)]
pub struct NeuralOpponent {
    model: Result<Arc<NeuralModel>, ModelError>,
    /// The Classic opponent used for every fallback.
    pub classic: Opponent,
    /// How the model picks its action (default: the policy head).
    pub choice: Choice,
    /// Phases the model may decide (default: all it covers); Classic decides
    /// the others with [`Fallback::UnsupportedPhase`], so a model can be
    /// evaluated for a subset of phases.
    pub learned: Phases,
}

/// A decision of a [`NeuralOpponent`] and how it was reached.
#[derive(Clone, Debug, PartialEq)]
pub struct NeuralDecision {
    /// The chosen legal action (and, for a fallback, the Classic analysis
    /// status).
    pub decision: Decision,
    /// The model's value estimate for the acting seat when the model
    /// decided; `None` for a fallback or a Kontra choice of the rules of
    /// thumb.
    pub value: Option<f32>,
    /// Why the Classic opponent decided instead of the model.
    pub fallback: Option<Fallback>,
}

impl NeuralOpponent {
    /// An opponent using `model` (or the error that prevented loading it,
    /// e.g. [`ModelError::Missing`]) with `classic` as fallback.
    pub fn new(model: Result<Arc<NeuralModel>, ModelError>, classic: Opponent) -> NeuralOpponent {
        NeuralOpponent {
            model,
            classic,
            choice: Choice::Policy,
            learned: Phases::ALL,
        }
    }

    /// The same opponent letting the model decide only `learned` phases.
    pub fn with_learned_phases(self, learned: Phases) -> NeuralOpponent {
        NeuralOpponent { learned, ..self }
    }

    /// The same opponent picking its actions by `choice`.
    pub fn with_choice(self, choice: Choice) -> NeuralOpponent {
        NeuralOpponent { choice, ..self }
    }

    /// The model, or why there is none.
    pub fn model(&self) -> Result<&NeuralModel, &ModelError> {
        self.model.as_deref()
    }

    /// Decides for `view` and says whether the model or the Classic
    /// fallback chose; `None` if it is not this seat's turn.
    pub fn decide_explained(
        &self,
        view: &PlayerView,
        cancel: Option<&Cancel>,
    ) -> Option<NeuralDecision> {
        if view.legal_actions.is_empty() {
            return None;
        }
        let restricted;
        let view = if self.classic.profile.search_kontra {
            view
        } else {
            match kontra_rule(view) {
                KontraRule::Free => view,
                KontraRule::Rules(action) => {
                    return Some(NeuralDecision {
                        decision: Decision {
                            action,
                            status: None,
                            fallback: false,
                        },
                        value: None,
                        fallback: None,
                    });
                }
                KontraRule::Without(v) => {
                    restricted = v;
                    &restricted
                }
            }
        };
        let evaluation = match &self.model {
            Ok(_) if !self.learned.contains(view.phase) => {
                Err(Fallback::UnsupportedPhase(view.phase))
            }
            Ok(model) => model.evaluate_seeded(
                view,
                self.choice,
                crate::opponent::decision_seed(self.classic.seed, view),
            ),
            Err(e) => Err(Fallback::Model(e.clone())),
        };
        match evaluation {
            Ok(e) => Some(NeuralDecision {
                decision: Decision {
                    action: e.action,
                    status: None,
                    fallback: false,
                },
                value: Some(e.value),
                fallback: None,
            }),
            Err(reason) => Some(NeuralDecision {
                decision: self.classic.decide(view, cancel)?,
                value: None,
                fallback: Some(reason),
            }),
        }
    }
}

impl Player for NeuralOpponent {
    fn decide(&self, view: &PlayerView, cancel: Option<&Cancel>) -> Option<Decision> {
        self.decide_explained(view, cancel).map(|d| d.decision)
    }
}

/// Learned Kontra and Re only (#422), for evaluation in complete games: the
/// model decides whether to say Kontra or Re, `classic` decides everything
/// else, including the card of a defender who does not say Kontra. The model
/// says it if its legal-masked policy gives the call more than half of the
/// probability. Without a usable model output the whole decision is
/// `classic`'s, with the reason reported. No shipped engine uses this.
#[derive(Clone, Debug)]
pub struct LearnedKontra {
    model: Result<Arc<NeuralModel>, ModelError>,
    /// Decides everything but a learned call, and every fallback.
    pub classic: Opponent,
}

impl LearnedKontra {
    /// An opponent using `model` for Kontra and Re beside `classic`.
    pub fn new(model: Result<Arc<NeuralModel>, ModelError>, classic: Opponent) -> LearnedKontra {
        LearnedKontra { model, classic }
    }

    /// Decides for `view` and says whether the model or Classic chose;
    /// `None` if it is not this seat's turn. `value` is set only when the
    /// model decided a Kontra or Re choice.
    pub fn decide_explained(
        &self,
        view: &PlayerView,
        cancel: Option<&Cancel>,
    ) -> Option<NeuralDecision> {
        let legal = &view.legal_actions;
        let call = [Action::Kontra, Action::Re]
            .into_iter()
            .find(|a| legal.contains(a));
        let classic = |fallback| {
            Some(NeuralDecision {
                decision: self.classic.decide(view, cancel)?,
                value: None,
                fallback,
            })
        };
        let Some(call) = call else {
            return classic(None);
        };
        let evaluation = match &self.model {
            Ok(model) => model.evaluate(view),
            Err(e) => Err(Fallback::Model(e.clone())),
        };
        let e = match evaluation {
            Ok(e) => e,
            Err(reason) => return classic(Some(reason)),
        };
        let says = e.policy.iter().any(|&(a, p)| a == call && p > 0.5);
        let decline = [Action::KeinKontra, Action::KeinRe]
            .into_iter()
            .find(|a| legal.contains(a));
        let decision = match (says, decline) {
            (true, _) => plain(call),
            (false, Some(decline)) => plain(decline),
            // Declining Kontra means playing a card.
            (false, None) => {
                let own = self.classic.decide(view, cancel)?;
                if is_kontra_choice(own.action) {
                    let mut cards = view.clone();
                    cards.legal_actions.retain(|&a| !is_kontra_choice(a));
                    self.classic.decide(&cards, cancel)?
                } else {
                    own
                }
            }
        };
        Some(NeuralDecision {
            decision,
            value: Some(e.value),
            fallback: None,
        })
    }
}

/// A decision without an analysis.
fn plain(action: Action) -> Decision {
    Decision {
        action,
        status: None,
        fallback: false,
    }
}

impl Player for LearnedKontra {
    fn decide(&self, view: &PlayerView, cancel: Option<&Cancel>) -> Option<Decision> {
        self.decide_explained(view, cancel).map(|d| d.decision)
    }
}
