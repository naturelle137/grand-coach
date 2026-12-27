// SPDX-License-Identifier: EUPL-1.2

//! Every Fluent key the Godot scripts or the adapter name must exist in both
//! `assets/i18n/` languages (docs/godot-parity.md, texts row).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Message ids (`id = ...` at line start) of one language file.
fn messages(language: &str) -> BTreeSet<String> {
    let text = fs::read_to_string(root().join("assets/i18n").join(language)).unwrap();
    text.lines()
        .filter_map(|line| line.split_once(" = "))
        .map(|(id, _)| id.trim().to_owned())
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .collect()
}

/// Double-quoted literals shaped like a Fluent id (`word-word`) or a family
/// prefix (`word-`), outside `user://`, `res://` and node paths.
fn literals(path: &Path) -> BTreeSet<String> {
    let text = fs::read_to_string(path).unwrap();
    text.split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| {
            s.contains('-')
                && !s.starts_with('-')
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        .map(str::to_owned)
        .collect()
}

/// Kebab-case literals in the scripts that are not message ids.
const NOT_KEYS: &[&str] = &["kontra-re", "open-display", "unknown-key"];

fn sources() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in ["godot", "crates/gui-godot/src"] {
        for entry in fs::read_dir(root().join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if matches!(path.extension().and_then(|e| e.to_str()), Some("gd" | "rs")) {
                files.push(path);
            }
        }
    }
    assert!(files.len() >= 5, "scripts and adapter sources not found");
    files
}

#[test]
fn every_key_named_by_godot_exists_in_both_languages() {
    let de = messages("de.ftl");
    let en = messages("en.ftl");
    assert!(
        de.len() > 100 && de == en,
        "languages must define the same ids"
    );
    let mut missing = Vec::new();
    let mut checked = 0;
    for path in sources() {
        for literal in literals(&path) {
            if NOT_KEYS.contains(&literal.as_str()) {
                continue;
            }
            checked += 1;
            for (name, set) in [("de", &de), ("en", &en)] {
                let found = if literal.ends_with('-') {
                    set.iter().any(|id| id.starts_with(&literal))
                } else {
                    // Whole ids, or the tail of an id the script completes
                    // with a prefix (`"coach-reason-" + "bid-limit"`).
                    let tail = format!("-{literal}");
                    set.contains(&literal) || set.iter().any(|id| id.ends_with(&tail))
                };
                if !found {
                    missing.push(format!("{}: {literal} ({name})", path.display()));
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} keys found; scanner broken");
    assert!(
        missing.is_empty(),
        "missing Fluent keys:\n{}",
        missing.join("\n")
    );
}

/// Godot builds one button per family of the adapter's list and labels it
/// with the family's text key, so every registered family needs a German and
/// an English text (the button itself is checked by godot/tests/interaction.gd).
#[test]
fn every_registered_family_has_german_and_english_text() {
    let list: Vec<serde_json::Value> =
        serde_json::from_str(&gui_godot::adapter::Adapter::focus_families_json()).unwrap();
    assert!(list.len() >= 21, "family list shrank: {}", list.len());
    let (de, en) = (messages("de.ftl"), messages("en.ftl"));
    for entry in list {
        let key = entry["text"].as_str().expect("text key");
        assert!(entry["family"].is_string(), "family name missing");
        assert!(de.contains(key), "no German text {key}");
        assert!(en.contains(key), "no English text {key}");
    }
}

#[test]
fn learner_coach_fluent_messages_do_not_teach_bot_rules() {
    for language in ["de.ftl", "en.ftl"] {
        let text = fs::read_to_string(root().join("assets/i18n").join(language)).unwrap();
        let mut coach_message = false;
        let mut checked = 0;
        for line in text.lines() {
            if let Some((id, _)) = line.split_once(" = ") {
                coach_message = id.starts_with("coach-") || id.starts_with("replay-coach-");
                checked += usize::from(coach_message);
            } else if !line.starts_with(' ') {
                coach_message = false;
            }
            if coach_message {
                let lower = line.to_lowercase();
                for forbidden in [
                    "easy",
                    "tie-break",
                    "tie break",
                    "legal order",
                    "erlaubten reihenfolge",
                    "exakter gleichstand",
                ] {
                    assert!(!lower.contains(forbidden), "{language}: {line}");
                }
            }
        }
        assert!(checked > 100, "coach messages not scanned");
    }
}

/// New card-debrief reasons (#791) speak plainly: no model or sampling
/// vocabulary and no decimals.
#[test]
fn card_reason_texts_use_plain_language() {
    for language in ["de.ftl", "en.ftl"] {
        let text = fs::read_to_string(root().join("assets/i18n").join(language)).unwrap();
        let mut checked = 0;
        for line in text.lines() {
            let Some((id, body)) = line.split_once(" = ") else {
                continue;
            };
            if ![
                "take-trick",
                "partner-trick",
                "spare-augen",
                "keep-card",
                "better-trick",
                "later-trick",
                "null-avoid-trick",
                "null-force-trick",
            ]
            .iter()
            .any(|name| {
                id == format!("coach-card-{name}") || id == format!("series-pattern-{name}")
            }) {
                continue;
            }
            checked += 1;
            let lower = body.to_lowercase();
            for forbidden in ["modell", "stichprobe", "model", "sample", "%"] {
                assert!(!lower.contains(forbidden), "{language}: {line}");
            }
            assert!(
                !body.contains(|c: char| c.is_ascii_digit()),
                "{language}: {line}"
            );
        }
        assert_eq!(checked, 16, "{language}");
    }
}

/// Every card-debrief reason of the analysis has its own branch in the
/// table's `_card_reason`; without one the learner reads "reason unknown"
/// although the analysis found it (#791).
#[test]
fn every_card_reason_is_rendered_by_the_table() {
    let source = fs::read_to_string(root().join("crates/skat-analysis/src/debrief.rs")).unwrap();
    let body = source.split_once("pub enum Reason {").unwrap().1;
    let body = body.split_once("\n}").unwrap().0;
    let variants: Vec<&str> = body
        .lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(|c: char| c.is_ascii_uppercase()))
        .map(|line| line.split(|c: char| !c.is_alphanumeric()).next().unwrap())
        .collect();
    assert!(variants.len() >= 20, "enum scanner broken: {variants:?}");
    let script = fs::read_to_string(root().join("godot/main.gd")).unwrap();
    let function = script.split_once("func _card_reason(").unwrap().1;
    let function = function.split_once("\nfunc ").unwrap().0;
    let missing: Vec<&str> = variants
        .into_iter()
        .filter(|name| !function.contains(&format!("\"{name}\"")))
        .collect();
    assert!(
        missing.is_empty(),
        "reasons shown as unknown by _card_reason: {missing:?}"
    );
}

/// "Mein Skat" words a mistake by its detector id (#867): every id the
/// review can log needs a sentence and a line in both languages.
#[test]
fn every_logged_mistake_has_a_progress_sentence() {
    let mut detectors: BTreeSet<String> = messages("de.ftl")
        .iter()
        .filter_map(|id| id.strip_prefix("series-pattern-"))
        .map(str::to_owned)
        .collect();
    // The ids of the analysis and app sources, so a new detector without a
    // text is found.
    for (file, prefix) in [
        ("crates/skat-analysis/src/debrief.rs", "Reason::"),
        ("crates/skat-analysis/src/discard_advice.rs", "Self::"),
    ] {
        let text = fs::read_to_string(root().join(file)).unwrap();
        let body = text.split("fn detector_id").nth(1).expect(file);
        for line in body.split("\n    }").next().unwrap().lines() {
            if line.trim_start().starts_with(prefix) {
                detectors.insert(line.split('"').nth(1).expect(line).to_owned());
            }
        }
    }
    assert!(detectors.len() > 30, "detector scan broken: {detectors:?}");
    detectors.insert(skat_app::DETECTOR_KONTRA.to_owned());
    detectors.insert(skat_app::DETECTOR_GAP.to_owned());
    let (de, en) = (messages("de.ftl"), messages("en.ftl"));
    for detector in detectors {
        for set in [&de, &en] {
            assert!(
                set.contains(&format!("progress-top-{detector}")),
                "no sentence for {detector}"
            );
            assert!(
                detector == skat_app::DETECTOR_KONTRA
                    || set.contains(&format!("series-pattern-{detector}")),
                "no line for {detector}"
            );
        }
    }
}

/// The detector fires for a side-suit ten without its ace, also with a side
/// card, so "Mein Skat" and the series summary must not call it blank (#867).
#[test]
fn a_kept_ten_without_its_ace_is_not_called_blank() {
    for (language, wanted) in [
        ("de.ftl", "Zehn ohne Ass"),
        ("en.ftl", "ten without its ace"),
    ] {
        let text = fs::read_to_string(root().join("assets/i18n").join(language)).unwrap();
        for id in [
            "progress-top-discard-loose-ten",
            "series-pattern-discard-loose-ten",
        ] {
            let line = text
                .lines()
                .find(|line| line.starts_with(&format!("{id} = ")))
                .unwrap_or_else(|| panic!("{language}: {id} missing"));
            assert!(line.contains(wanted), "{language}: {line}");
            let lower = line.to_lowercase();
            for blank in ["blank", "bare ten"] {
                assert!(!lower.contains(blank), "{language}: {line}");
            }
        }
    }
}
