// SPDX-License-Identifier: EUPL-1.2

//! The one place that lists the practice cases. `PRACTICE_CASES`, index
//! lookup, ID, seed, family and definition of a case all derive from
//! [`ENTRIES`]; nothing else counts indices.
//!
//! An [`Entry`] is a run of consecutive cases of one family. A family module
//! declares its own `ENTRY`; the four original families and the pre-play and
//! early transfer cases keep their entries here. To add a family, see
//! `docs/practice-catalogue.md#adding-a-family`.
use super::*;

/// Stable task ID and generator for a fresh practice family.
pub type FreshGenerator = (
    &'static str,
    fn(u64) -> Option<crate::practice_deals::FreshPosition>,
);

/// One run of consecutive public cases of a family.
pub(super) struct Entry {
    /// The family all cases of this run belong to.
    pub family: PracticeFamily,
    /// Fluent key of the family's menu text (German and English).
    pub text_key: &'static str,
    /// Stable case IDs in order; their number is the case count.
    pub ids: &'static [&'static str],
    /// Seed of the first case; each further case adds one.
    pub seed_base: u64,
    /// Fresh position generator, when this family offers one.
    pub fresh: Option<FreshGenerator>,
    /// The family module's authoring function. `None` for cases still
    /// authored by the shared match in `PracticeCase::definition`.
    pub definition: Option<fn(u8, Definition) -> Definition>,
}

/// Public cases occupy the indices before this one and after the reserved
/// validation cases (`RESERVED_LEN` indices); that gap keeps stored IDs and
/// indices unchanged.
const RESERVED_FIRST: usize = 12;
pub(super) const RESERVED_LEN: usize = 8;

const fn entry(
    family: PracticeFamily,
    text_key: &'static str,
    ids: &'static [&'static str],
    seed_base: u64,
) -> Entry {
    Entry {
        family,
        text_key,
        ids,
        seed_base,
        definition: None,
        fresh: None,
    }
}

use PracticeFamily as F;

/// Entries in case order. Append new families at the end.
pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        fresh: Some((
            "fresh-remaining-trumpf",
            crate::practice_deals_counting::remaining_trumpf_position,
        )),
        ..entry(
            F::RemainingTrumpf,
            "focus-trumpf",
            &[
                "remaining-trumpf.intro",
                "remaining-trumpf.changed",
                "remaining-trumpf.boundary",
            ],
            501,
        )
    },
    Entry {
        fresh: Some((
            "fresh-proven-void",
            crate::practice_deals_counting::proven_void_position,
        )),
        ..entry(
            F::ProvenVoid,
            "focus-void",
            &[
                "proven-void.intro",
                "proven-void.changed",
                "proven-void.boundary",
            ],
            504,
        )
    },
    entry(
        F::SideCardVulnerability,
        "focus-side",
        &["side-card.intro", "side-card.changed", "side-card.boundary"],
        507,
    ),
    Entry {
        fresh: Some(("fresh-partner-overtaking", |seed| {
            crate::practice_deals_partner::partner_overtaking_position(seed, None)
        })),
        ..entry(
            F::PartnerOvertaking,
            "focus-partner",
            &[
                "partner-overtaking.intro",
                "partner-overtaking.changed",
                "partner-overtaking.boundary",
            ],
            510,
        )
    },
    // Index 20 onwards: after the reserved validation cases.
    entry(
        F::SideCardVulnerability,
        "focus-side",
        &["side-card.certain"],
        521,
    ),
    entry(
        F::SideCardVulnerability,
        "focus-side",
        &["side-card.trumpf-risk", "side-card.trumpf-accounted"],
        521,
    ),
    entry(
        F::RemainingTrumpf,
        "focus-trumpf",
        &["remaining-trumpf.transfer"],
        523,
    ),
    entry(F::ProvenVoid, "focus-void", &["proven-void.transfer"], 524),
    entry(
        F::PartnerOvertaking,
        "focus-partner",
        &["partner-overtaking.transfer"],
        525,
    ),
    Entry {
        fresh: Some((
            "fresh-hand-structure",
            crate::practice_deals_more::hand_structure_position,
        )),
        ..entry(
            F::HandStructure,
            "focus-hand-structure",
            &[
                "hand-structure.intro",
                "hand-structure.changed",
                "hand-structure.boundary",
            ],
            526,
        )
    },
    Entry {
        fresh: Some((
            "fresh-game-value",
            crate::practice_deals_more::game_value_position,
        )),
        ..entry(
            F::GameValue,
            "focus-game-value",
            &[
                "game-value.intro",
                "game-value.changed",
                "game-value.boundary",
            ],
            529,
        )
    },
    entry(
        F::SideCardVulnerability,
        "focus-side",
        &["side-card.transfer-risk", "side-card.transfer-accounted"],
        532,
    ),
    Entry {
        definition: Some(|i, d| PracticeCase { index: i }.next_lead_definition(d)),
        fresh: Some((
            "fresh-next-lead",
            crate::practice_deals_more::next_lead_position,
        )),
        ..entry(
            F::NextLead,
            "focus-next-lead",
            &[
                "next-lead.intro",
                "next-lead.changed",
                "next-lead.boundary",
                "next-lead.transfer",
            ],
            534,
        )
    },
    Entry {
        definition: Some(|i, d| PracticeCase { index: i }.null_overtaking_definition(d)),
        fresh: Some((
            "fresh-null-overtaking",
            crate::practice_deals_null::null_declarer_position,
        )),
        ..entry(
            F::NullOvertaking,
            "focus-null-overtaking",
            &[
                "null-overtaking.intro",
                "null-overtaking.changed",
                "null-overtaking.boundary",
                "null-overtaking.transfer",
            ],
            538,
        )
    },
    Entry {
        definition: Some(|i, d| PracticeCase { index: i }.druecken_definition(d)),
        fresh: Some((
            "fresh-druecken",
            crate::practice_deals_more::druecken_position,
        )),
        ..entry(
            F::Druecken,
            "focus-druecken",
            &[
                "druecken.intro",
                "druecken.changed",
                "druecken.boundary",
                "druecken.transfer",
            ],
            542,
        )
    },
    entry(
        F::HandStructure,
        "focus-hand-structure",
        &["hand-structure.transfer"],
        546,
    ),
    entry(
        F::GameValue,
        "focus-game-value",
        &["game-value.transfer"],
        547,
    ),
    Entry {
        definition: Some(|i, d| PracticeCase { index: i }.augen_balance_definition(d)),
        fresh: Some((
            "fresh-augen-balance",
            crate::practice_deals_more::augen_balance_position,
        )),
        ..entry(
            F::AugenBalance,
            "focus-augen-balance",
            &[
                "augen-balance.intro",
                "augen-balance.changed",
                "augen-balance.boundary",
                "augen-balance.transfer",
            ],
            548,
        )
    },
    trumpf_standing::ENTRY,
    Entry {
        definition: Some(|i, d| PracticeCase { index: i }.opposing_trumpf_definition(d)),
        fresh: Some((
            "fresh-opposing-trumpf",
            crate::practice_deals_trumpf::trumpf_left_position,
        )),
        ..entry(
            F::OpposingTrumpf,
            "focus-opposing-trumpf",
            &[
                "opposing-trumpf.intro",
                "opposing-trumpf.changed",
                "opposing-trumpf.boundary",
                "opposing-trumpf.transfer",
            ],
            556,
        )
    },
    null_defender::ENTRY,
    public_reading::ENTRY,
    null_exposure::ENTRY,
    trick_news::ENTRY,
    follow_suit::ENTRY,
    partner_lead::ENTRY,
    trumpf_range::ENTRY,
    trick_safety::ENTRY,
    augen_target::ENTRY,
];

/// Number of public cases.
pub(super) const CASE_COUNT: usize = {
    let mut total = 0;
    let mut i = 0;
    while i < ENTRIES.len() {
        total += ENTRIES[i].ids.len();
        i += 1;
    }
    total
};

/// Catalogue index of the `ordinal`-th public case.
const fn index_of(ordinal: usize) -> u8 {
    (if ordinal < RESERVED_FIRST {
        ordinal
    } else {
        ordinal + RESERVED_LEN
    }) as u8
}

/// The public cases in registry order.
pub(super) const fn cases() -> [PracticeCase; CASE_COUNT] {
    let mut out = [PracticeCase { index: 0 }; CASE_COUNT];
    let mut k = 0;
    while k < CASE_COUNT {
        out[k] = PracticeCase { index: index_of(k) };
        k += 1;
    }
    out
}

/// The reserved validation indices.
pub(super) const fn is_reserved(index: u8) -> bool {
    index as usize >= RESERVED_FIRST && (index as usize) < RESERVED_FIRST + RESERVED_LEN
}

/// The entry holding a public case and the case's position within it.
pub(super) fn locate(index: u8) -> Option<(&'static Entry, usize)> {
    let mut ordinal = usize::from(index);
    if is_reserved(index) {
        return None;
    }
    if ordinal >= RESERVED_FIRST {
        ordinal -= RESERVED_LEN;
    }
    for entry in ENTRIES {
        if ordinal < entry.ids.len() {
            return Some((entry, ordinal));
        }
        ordinal -= entry.ids.len();
    }
    None
}

/// Families in first-registered order, each once.
pub fn families() -> Vec<(PracticeFamily, &'static str)> {
    let mut out: Vec<(PracticeFamily, &'static str)> = Vec::new();
    for e in ENTRIES {
        if !out.iter().any(|(f, _)| *f == e.family) {
            out.push((e.family, e.text_key));
        }
    }
    out
}

impl PracticeFamily {
    /// Fluent key of this family's menu text, as declared by its entry.
    pub fn text_key(self) -> &'static str {
        ENTRIES
            .iter()
            .find(|e| e.family == self)
            .map_or("focus-unknown", |e| e.text_key)
    }
}

// The four original families fill the indices before the reserved gap.
const _: () = assert!(
    ENTRIES[0].ids.len() + ENTRIES[1].ids.len() + ENTRIES[2].ids.len() + ENTRIES[3].ids.len()
        == RESERVED_FIRST
);

/// Generator and stable task ID for families offering fresh positions.
pub fn fresh_generator(family: PracticeFamily) -> Option<FreshGenerator> {
    ENTRIES
        .iter()
        .find(|e| e.family == family)
        .and_then(|e| e.fresh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_case_family_is_registered_once_in_the_list() {
        let list = families();
        for case in PRACTICE_CASES {
            assert!(list.iter().any(|(f, _)| Some(*f) == case.family()));
        }
        for (i, (f, key)) in list.iter().enumerate() {
            assert!(list[..i].iter().all(|(g, _)| g != f));
            assert_eq!(f.text_key(), *key);
        }
    }

    #[test]
    fn entries_of_one_family_share_one_text_key() {
        for a in ENTRIES {
            assert!(
                ENTRIES
                    .iter()
                    .filter(|b| b.family == a.family)
                    .all(|b| b.text_key == a.text_key)
            );
        }
    }

    #[test]
    fn indices_skip_only_the_reserved_gap() {
        let indices: Vec<u8> = PRACTICE_CASES.iter().map(|c| c.index).collect();
        assert!(indices.windows(2).all(|w| w[1] > w[0]));
        assert!(indices.iter().all(|i| !is_reserved(*i)));
        assert_eq!(
            usize::from(indices[CASE_COUNT - 1]) + 1,
            CASE_COUNT + RESERVED_LEN
        );
    }
}
