// SPDX-License-Identifier: EUPL-1.2

//! Full Fluent formatting for the Godot frontend, including coach selectors.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use serde_json::Value;

/// Embedded bilingual resources; no source-tree files are needed at runtime.
pub struct Localization {
    de: FluentBundle<FluentResource>,
    en: FluentBundle<FluentResource>,
}

fn bundle(language: &str, source: &str) -> FluentBundle<FluentResource> {
    let resource = FluentResource::try_new(source.to_owned())
        .unwrap_or_else(|(_, errors)| panic!("{language}.ftl: {errors:?}"));
    let mut bundle = FluentBundle::new(vec![language.parse().expect("language id")]);
    bundle.set_use_isolating(false);
    bundle.add_resource(resource).expect("unique message ids");
    bundle
}

impl Default for Localization {
    fn default() -> Self {
        Self {
            de: bundle("de", include_str!("../../../assets/i18n/de.ftl")),
            en: bundle("en", include_str!("../../../assets/i18n/en.ftl")),
        }
    }
}

impl Localization {
    /// The translated message of a refused club entry step (#794).
    pub fn entry_error(
        &self,
        language: &str,
        german_deck: bool,
        error: &skat_app::EntryError,
    ) -> Result<String, String> {
        use serde_json::json;
        use skat_app::EntryArg;
        use skat_app::{Phase, Rank, Seat, Suit};
        let (key, args) = error.message();
        let mut values = serde_json::Map::new();
        for (name, arg) in args {
            let text = match arg {
                EntryArg::Number(n) => json!(n),
                EntryArg::Seat(seat) => {
                    let key = match seat {
                        Seat::Vorhand => "seat-vorhand",
                        Seat::Mittelhand => "seat-mittelhand",
                        Seat::Hinterhand => "seat-hinterhand",
                    };
                    json!(self.format(language, key, &json!({}))?)
                }
                EntryArg::Phase(phase) => {
                    let key = match phase {
                        Phase::Reizen => "phase-reizen",
                        Phase::SkatAufnahme => "phase-skataufnahme",
                        Phase::Druecken => "phase-druecken",
                        Phase::Ansage => "phase-ansage",
                        Phase::Spiel => "phase-spiel",
                        Phase::Beendet => "phase-beendet",
                        Phase::Eingepasst => "phase-eingepasst",
                    };
                    json!(self.format(language, key, &json!({}))?)
                }
                EntryArg::Card(card) => {
                    let suit = match card.suit() {
                        Suit::Kreuz if german_deck => "suit-eichel",
                        Suit::Pik if german_deck => "suit-laub",
                        Suit::Karo if german_deck => "suit-schellen",
                        Suit::Herz => "suit-herz",
                        Suit::Kreuz => "suit-kreuz",
                        Suit::Pik => "suit-pik",
                        Suit::Karo => "suit-karo",
                    };
                    let rank = match card.rank() {
                        Rank::Sieben => "rank-sieben",
                        Rank::Acht => "rank-acht",
                        Rank::Neun => "rank-neun",
                        Rank::Zehn => "rank-zehn",
                        Rank::Bube => "rank-bube",
                        Rank::Dame => "rank-dame",
                        Rank::Koenig => "rank-koenig",
                        Rank::Ass => "rank-ass",
                    };
                    json!(self.format(
                        language,
                        "card-name",
                        &json!({
                            "suit": self.format(language, suit, &json!({}))?,
                            "rank": self.format(language, rank, &json!({}))?,
                        }),
                    )?)
                }
            };
            values.insert(name.to_owned(), text);
        }
        self.format(language, key, &serde_json::Value::Object(values))
    }

    /// Formats a message using typed JSON arguments. Unknown messages remain
    /// visible as keys, as in the existing frontend.
    pub fn format(&self, language: &str, key: &str, arguments: &Value) -> Result<String, String> {
        let bundle = match language {
            "de" => &self.de,
            "en" => &self.en,
            _ => return Err(format!("Unsupported language: {language}")),
        };
        let Some(pattern) = bundle.get_message(key).and_then(|message| message.value()) else {
            return Ok(key.to_owned());
        };
        let values = arguments.as_object().ok_or("Expected argument object")?;
        let mut args = FluentArgs::new();
        for (name, value) in values {
            match value {
                Value::String(text) => args.set(name, text.as_str()),
                Value::Number(number) => {
                    args.set(name, number.as_f64().ok_or("Invalid numeric argument")?);
                }
                _ => return Err(format!("Invalid argument: {name}")),
            }
        }
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
        if errors.is_empty() {
            Ok(text.into_owned())
        } else {
            Err(format!("{key}: {errors:?}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn german_bidding_advice_declines_the_buben() {
        let texts = Localization::default();
        for (jacks, words) in [(0, "keinen Buben"), (1, "1 Buben"), (2, "2 Buben")] {
            for key in [
                "godot-bidding-advice-cards",
                "godot-bidding-advice-cards-grand",
            ] {
                let line = texts
                    .format(
                        "de",
                        key,
                        &json!({"trumps":5,"jacks":jacks,"aces":2,"leads":"no"}),
                    )
                    .unwrap();
                assert!(line.contains(&format!("{words} und 2 Asse")), "{line}");
            }
        }
        let pass = texts
            .format(
                "de",
                "godot-bidding-pass-reason",
                &json!({"kind":"jackless","game":"Kreuz","trumps":5,"losers":3}),
            )
            .unwrap();
        assert!(pass.contains("5 Trumpf in Kreuz ohne Buben"), "{pass}");
    }

    #[test]
    fn formats_both_languages_and_multiline_coach_selectors() {
        let texts = Localization::default();
        assert_eq!(
            texts
                .format("de", "status-bid", &json!({"value":18}))
                .unwrap(),
            "Reizwert: 18"
        );
        assert_eq!(
            texts
                .format("en", "status-bid", &json!({"value":18}))
                .unwrap(),
            "Bid: 18"
        );
        for language in ["de", "en"] {
            let zero = texts
                .format(
                    language,
                    "coach-lesson-remaining-trumpf-own",
                    &json!({"count":0,"cards":"Kreuz-Bube"}),
                )
                .unwrap();
            let one = texts
                .format(
                    language,
                    "coach-lesson-remaining-trumpf-own",
                    &json!({"count":1,"cards":"Kreuz-Bube"}),
                )
                .unwrap();
            assert_ne!(zero, one);
            assert!(one.contains("Kreuz-Bube"));
            assert!(!one.contains("->"));
        }
    }

    #[test]
    fn entry_errors_name_cards_by_the_shown_deck() {
        let texts = Localization::default();
        let error = skat_app::EntryError::CardUsedTwice {
            card: skat_app::Card::new(skat_app::Suit::Kreuz, skat_app::Rank::Ass),
        };
        for (language, german, french) in [("de", "Eichel", "Kreuz"), ("en", "Acorns", "Clubs")] {
            let shown = |deck| texts.entry_error(language, deck, &error).unwrap();
            assert!(shown(true).contains(german) && !shown(true).contains(french));
            assert!(shown(false).contains(french));
        }
    }

    #[test]
    fn every_entry_error_has_a_message_in_both_languages() {
        use skat_app::{Card, EntryError, Rank, RuleError, Seat, Suit};
        let card = Card::new(Suit::Herz, Rank::Ass);
        let errors = [
            EntryError::HandSize { found: 3 },
            EntryError::AlreadyStarted,
            EntryError::WrongSeat {
                expected: Seat::Vorhand,
                found: Seat::Hinterhand,
            },
            EntryError::GameOver,
            EntryError::CardUsedTwice { card },
            EntryError::CardInOwnHand { card },
            EntryError::ShownVoid {
                seat: Seat::Mittelhand,
                card,
            },
            EntryError::CardNotInHand { card },
            EntryError::MustFollowSuit { card },
            EntryError::SkatRequired,
            EntryError::SkatNotKnown,
            EntryError::SkatInvalid,
            EntryError::DiscardRequired,
            EntryError::DiscardNotKnown,
            EntryError::BidResultUnreachable,
            EntryError::NothingToUndo,
            EntryError::Inconsistent,
            EntryError::OuvertHandUnknown,
            EntryError::SeriesInvalid,
            EntryError::Rule(RuleError::BidTooLow {
                value: 20,
                current: 22,
            }),
            EntryError::Rule(RuleError::KontraNotAllowed),
            EntryError::Rule(RuleError::UnexpectedAction {
                phase: skat_app::Phase::Spiel,
            }),
        ];
        let texts = Localization::default();
        for error in &errors {
            for language in ["de", "en"] {
                let (key, _) = error.message();
                let text = texts.entry_error(language, false, error).unwrap();
                assert_ne!(text, key, "{language}: {key} is missing");
                assert!(!text.contains('$'), "{text}");
            }
        }
        assert!(
            texts
                .entry_error("de", false, &errors[4])
                .unwrap()
                .contains("Herz-Ass")
        );
        assert!(
            texts
                .entry_error("en", false, &errors[2])
                .unwrap()
                .contains("Forehand")
        );
    }

    #[test]
    fn rejects_invalid_arguments_and_reports_missing_variables() {
        let texts = Localization::default();
        assert!(
            texts
                .format("fr", "status-bid", &json!({"value":18}))
                .is_err()
        );
        assert!(texts.format("de", "status-bid", &json!([])).is_err());
        assert!(
            texts
                .format("de", "status-bid", &json!({"value":true}))
                .is_err()
        );
        assert!(texts.format("de", "status-bid", &json!({})).is_err());
        assert_eq!(
            texts.format("de", "unknown-key", &json!({})).unwrap(),
            "unknown-key"
        );
    }
}
