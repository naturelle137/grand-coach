// SPDX-License-Identifier: EUPL-1.2

//! gdext class `SkatApp`: GDScript-facing wrapper of [`Adapter`].
//! Methods return JSON text; failures are `{"error": ...}` objects.

#![allow(unsafe_code)] // gdext entry point only; no other unsafe here

use godot::prelude::*;

use crate::adapter::{Adapter, AdapterError};

struct GrandCoachExtension;

// SAFETY: the one `unsafe impl` gdext requires of every extension library.
#[gdextension]
unsafe impl ExtensionLibrary for GrandCoachExtension {}

/// Godot node holding one optional session.
#[derive(GodotClass)]
#[class(base = RefCounted, init)]
pub struct SkatApp {
    adapter: Option<Adapter>,
    localization: crate::localization::Localization,
}

fn error_text(e: &AdapterError) -> GString {
    GString::from(e.to_json().as_str())
}

impl SkatApp {
    fn entry_call(
        &mut self,
        call: impl FnOnce(&mut Adapter) -> Result<String, AdapterError>,
    ) -> GString {
        match self.adapter.as_mut().map(call) {
            Some(Ok(view)) => GString::from(view.as_str()),
            Some(Err(e)) => error_text(&e),
            None => GString::from(r#"{"error":"NoSession"}"#),
        }
    }

    fn replay_call(
        &mut self,
        call: impl FnOnce(&mut Adapter) -> Result<(), AdapterError>,
    ) -> GString {
        match self.adapter.as_mut().map(call) {
            Some(Err(e)) => error_text(&e),
            Some(Ok(())) => GString::new(),
            None => GString::from(r#"{"error":"NoSession"}"#),
        }
    }
}

#[godot_api]
impl SkatApp {
    /// Full Fluent formatting of the embedded shared translations.
    #[func]
    fn translate(&self, language: GString, key: GString, arguments: GString) -> GString {
        let result = serde_json::from_str(&arguments.to_string())
            .map_err(|e| e.to_string())
            .and_then(|args| {
                self.localization
                    .format(&language.to_string(), &key.to_string(), &args)
            });
        GString::from(
            serde_json::to_string(&result)
                .expect("plain data serialises")
                .as_str(),
        )
    }

    /// Starts (or restarts) a session from a `SessionConfig` JSON text.
    /// Returns `""` on success, else an error JSON.
    #[func]
    fn start(&mut self, config_json: GString) -> GString {
        let config = config_json.to_string();
        let result = match self.adapter.as_mut() {
            Some(adapter) => adapter.restart(&config),
            None => Adapter::new(&config).map(|a| self.adapter = Some(a)),
        };
        result.err().map(|e| error_text(&e)).unwrap_or_default()
    }

    /// Leaves the session; running work is cancelled.
    #[func]
    fn stop(&mut self) {
        self.adapter = None;
    }

    /// The permitted `TableView` as JSON, or `""` without a session.
    #[func]
    fn view(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.view_json().as_str()))
            .unwrap_or_default()
    }

    /// The open guided dialogue as JSON (`GuidedView` or `null`).
    #[func]
    fn guided(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.guided_json().as_str()))
            .unwrap_or_default()
    }

    /// The open live Abstich question as JSON (`LiveAbstichView` or `null`).
    #[func]
    fn live_abstich(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.live_abstich_json().as_str()))
            .unwrap_or_default()
    }

    /// The offered comparison with the played trick (`LiveCompareView` or `null`).
    #[func]
    fn live_compare(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.live_compare_json().as_str()))
            .unwrap_or_default()
    }

    /// Figure catalogue keys as a JSON array, indexed by the view's `FigureId`.
    #[func]
    fn figure_keys(&self) -> GString {
        GString::from(Adapter::figure_keys_json().as_str())
    }

    /// Executes a `Command` JSON; returns the events or an error JSON.
    #[func]
    fn execute(&mut self, command_json: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        match adapter.execute_json(&command_json.to_string()) {
            Ok(events) => GString::from(events.as_str()),
            Err(e) => error_text(&e),
        }
    }

    /// Switches the optional learned debriefing order; returns whether it is
    /// active (false without a session or a usable model).
    #[func]
    fn set_learned_debrief(&mut self, enabled: bool) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(|adapter| adapter.set_learned_debrief(enabled))
    }

    /// Keeps the learning history in the file at `path` (absolute, e.g. the
    /// globalised `user://` path). No-op without a session.
    #[func]
    fn use_learning_file(&mut self, path: GString) {
        if let Some(adapter) = self.adapter.as_mut() {
            adapter.use_learning_file(path.to_string().into());
        }
    }

    /// Keeps the running series in the file at `path` (#868); see
    /// [`Adapter::use_series_file`]. No-op without a session.
    #[func]
    fn use_series_file(&mut self, path: GString) -> GString {
        self.adapter
            .as_mut()
            .map(|a| GString::from(a.use_series_file(path.to_string().into()).as_str()))
            .unwrap_or_default()
    }

    /// Continues the offered series; returns its settings or an error JSON.
    #[func]
    fn resume_series(&mut self) -> GString {
        self.entry_call(Adapter::resume_series)
    }

    /// Forgets the stored series.
    #[func]
    fn discard_series(&mut self) {
        if let Some(adapter) = self.adapter.as_mut() {
            adapter.discard_series();
        }
    }

    /// Whether another instance holds the learning history, so this one does
    /// not save it.
    #[func]
    fn learning_locked(&self) -> bool {
        self.adapter.as_ref().is_some_and(Adapter::learning_locked)
    }

    /// The history file in the data directory shared with the egui frontend
    /// (`skat_app::data_dir`); empty if no directory can be determined.
    #[func]
    fn shared_learning_file(&self) -> GString {
        skat_app::data_dir()
            .map(|d| GString::from(d.join(skat_app::HISTORY_FILE).to_string_lossy().as_ref()))
            .unwrap_or_default()
    }

    /// Learning-history formats this build reads, oldest first; the last
    /// one is the format it writes.
    #[func]
    fn learning_formats(&self) -> PackedInt64Array {
        skat_app::LEARNING_FORMATS_READ
            .iter()
            .map(|&f| i64::from(f))
            .collect()
    }

    /// Number of recorded learning events of this history.
    #[func]
    fn learning_events(&self) -> i64 {
        self.adapter
            .as_ref()
            .map_or(0, |a| a.learning_events() as i64)
    }

    /// Start or retry the current deal as an isolated practice.
    #[func]
    fn practice(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .practice()
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Start practice from the opened recording.
    #[func]
    fn practice_replay(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .practice_replay()
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The finished practice comparison, or an empty string.
    #[func]
    fn comparison(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::comparison_json)
            .map(|v| GString::from(v.as_str()))
            .unwrap_or_default()
    }

    /// Starts a focused counting training (`TrainingTopic`, `AssistanceLevel`
    /// JSON). Returns `""` on success, else an error JSON.
    #[func]
    fn start_training(&mut self, topic_json: GString, assistance_json: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_training(&topic_json.to_string(), &assistance_json.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Executes a `TrainingCommand` JSON. Returns `""` or an error JSON.
    #[func]
    fn training_command(&mut self, command_json: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .training_command_json(&command_json.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The running training's view JSON, or `""`.
    #[func]
    fn training_view(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::training_view_json)
            .map(|v| GString::from(v.as_str()))
            .unwrap_or_default()
    }

    /// The practice families in menu order, with their Fluent text keys, as
    /// JSON `[{"family": ..., "text": ...}]`.
    #[func]
    fn focus_families(&self) -> GString {
        GString::from(Adapter::focus_families_json().as_str())
    }

    /// Starts a catalogue family.
    #[func]
    fn start_focus(&mut self, family: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_focus(&family.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Deliberately starts a reserved validation session (`ValidationSet`
    /// JSON). Returns `""` on success, else an error JSON.
    #[func]
    fn start_validation(&mut self, set: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_validation(&set.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The executable source identity of this build.
    #[func]
    fn build_commit(&self) -> GString {
        GString::from(Adapter::build_commit())
    }

    /// Starts the fresh position offered after a settled catalogue session.
    #[func]
    fn start_fresh_position(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_fresh_position()
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The `PracticeFamily` JSON a moment's concept (`Concept` JSON) can
    /// practise; `""` when none, so no practice is offered.
    #[func]
    fn moment_family(&self, concept: GString) -> GString {
        Adapter::moment_family_json(&concept.to_string())
            .ok()
            .flatten()
            .map(|f| GString::from(f.as_str()))
            .unwrap_or_default()
    }

    /// The `PracticeFamily` JSON offered after a settled live question; `""`
    /// when none.
    #[func]
    fn live_practice_family(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::live_practice_family_json)
            .map(|f| GString::from(f.as_str()))
            .unwrap_or_default()
    }

    /// Starts the catalogue family offered by the settled live question.
    #[func]
    fn start_focus_from_live(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_focus_from_live()
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Starts the catalogue family of a moment's concept (`Concept` JSON).
    #[func]
    fn start_focus_from_moment(&mut self, concept: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_focus_from_moment(&concept.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Executes a catalogue command.
    #[func]
    fn focus_command(&mut self, command: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .focus_command_json(&command.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The current catalogue view.
    #[func]
    fn focus_view(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::focus_view_json)
            .map(|v| GString::from(v.as_str()))
            .unwrap_or_default()
    }

    /// Own weak card moments available to drill (#743).
    #[func]
    fn mistake_count(&self) -> i64 {
        self.adapter
            .as_ref()
            .map_or(0, |a| a.mistake_count() as i64)
    }

    /// Starts the own-mistake drill. Returns `""` on success, else an error JSON.
    #[func]
    fn start_mistakes(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_mistakes()
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Starts the own-mistake drill narrowed to the series pattern in
    /// `filter` (JSON `{"detector": ..., "role": ...}`, #745).
    #[func]
    fn start_mistakes_for(&mut self, filter: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_mistakes_for(&filter.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Stored own moments that are instances of the series pattern `filter`.
    #[func]
    fn mistake_count_for(&self, filter: GString) -> i64 {
        self.adapter
            .as_ref()
            .map_or(0, |a| a.mistake_count_for(&filter.to_string()) as i64)
    }

    /// The recurring mistakes of the running series as JSON (#745).
    #[func]
    fn series_mistakes(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.series_mistakes_json().as_str()))
            .unwrap_or_default()
    }

    /// The series standing of the score sheet as JSON (`null`: none, #796).
    #[func]
    fn series_standing(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.series_standing_json().as_str()))
            .unwrap_or_default()
    }

    /// Open game `game` of the series as a recording at the decision before
    /// action `actions` (series summary link, #745).
    #[func]
    fn open_series_recording(&mut self, game: i64, actions: i64) -> GString {
        let Some(adapter) = &mut self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        let (Ok(game), Ok(actions)) = (usize::try_from(game), usize::try_from(actions)) else {
            return GString::from(r#"{"error":"InvalidReplayPosition"}"#);
        };
        adapter
            .open_series_recording_at(game, actions)
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Executes a drill command (`{"Answer": card}`, `"Skip"`, `"Next"`).
    #[func]
    fn mistake_command(&mut self, command: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .mistake_command_json(&command.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The current drill view, or `""`.
    #[func]
    fn mistake_view(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::mistake_view_json)
            .map(|v| GString::from(v.as_str()))
            .unwrap_or_default()
    }

    /// Starts the card-play theme drill with this id. Returns `""` on success,
    /// else an error JSON.
    #[func]
    fn start_theme(&mut self, theme: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_theme(&theme.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Executes a theme drill command (`{"Answer": card}`, `"Skip"`, `"Next"`).
    #[func]
    fn theme_command(&mut self, command: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .theme_command_json(&command.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The current theme drill view, or `""`.
    #[func]
    fn theme_view(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::theme_view_json)
            .map(|v| GString::from(v.as_str()))
            .unwrap_or_default()
    }

    /// Starts the pre-play theme drill with this id (`own`: the learner's own
    /// pre-play moments). Returns `""` on success, else an error JSON.
    #[func]
    fn start_pre_theme(&mut self, theme: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .start_pre_theme(&theme.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Executes a pre-play drill command (`{"Answer": answer}`, `"Skip"`,
    /// `"Next"`).
    #[func]
    fn pre_theme_command(&mut self, command: GString) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .pre_theme_command_json(&command.to_string())
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// The current pre-play drill view, or `""`.
    #[func]
    fn pre_theme_view(&self) -> GString {
        self.adapter
            .as_ref()
            .and_then(Adapter::pre_theme_view_json)
            .map(|v| GString::from(v.as_str()))
            .unwrap_or_default()
    }

    /// Recent answers per pre-play theme and the count of own moments as JSON.
    #[func]
    fn pre_theme_recent(&self) -> GString {
        GString::from(
            self.adapter
                .as_ref()
                .map_or_else(
                    || r#"{"recent":[],"own":0}"#.to_owned(),
                    Adapter::pre_theme_recent_json,
                )
                .as_str(),
        )
    }

    /// Recent answers per card-play theme as JSON (`[]` without a session).
    #[func]
    fn theme_recent(&self) -> GString {
        GString::from(
            self.adapter
                .as_ref()
                .map_or_else(|| "[]".to_owned(), Adapter::theme_recent_json)
                .as_str(),
        )
    }

    /// Leaves the training.
    #[func]
    fn stop_training(&mut self) {
        if let Some(adapter) = self.adapter.as_mut() {
            adapter.stop_training();
        }
    }

    /// Save a completed game to a new local file.
    #[func]
    fn save_recording(&self, path: GString) -> GString {
        let Some(adapter) = &self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .save_recording(std::path::Path::new(&path.to_string()))
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Starts entering a real-table game (#794): own seat and hand as JSON.
    /// Returns the entry view, or `{"error": ...}`.
    #[func]
    fn entry_start(&mut self, learner: GString, hand: GString, kontra_re: bool) -> GString {
        self.entry_call(|a| a.entry_start(&learner.to_string(), &hand.to_string(), kontra_re))
    }

    /// Sets (JSON) or clears (`null`) the series standing of the entry.
    #[func]
    fn entry_series(&mut self, series: GString) -> GString {
        self.entry_call(|a| a.entry_series(&series.to_string()))
    }

    /// Enters the bidding by its result: declarer seat (JSON) and value.
    #[func]
    fn entry_bid_result(&mut self, declarer: GString, value: i64) -> GString {
        let Ok(value) = u16::try_from(value) else {
            return GString::from(r#"{"error":{"Invalid":"bid value"}}"#);
        };
        self.entry_call(|a| a.entry_bid_result(&declarer.to_string(), value))
    }

    /// Enters one step (JSON `EntryStep`).
    #[func]
    fn entry_step(&mut self, step: GString) -> GString {
        self.entry_call(|a| a.entry_step(&step.to_string()))
    }

    /// Takes back the last entered step.
    #[func]
    fn entry_undo(&mut self) -> GString {
        self.entry_call(Adapter::entry_undo)
    }

    /// Replaces the entered step at `index` with the action (JSON).
    #[func]
    fn entry_replace(&mut self, index: i64, action: GString) -> GString {
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        self.entry_call(|a| a.entry_replace(index, &action.to_string()))
    }

    /// Takes the entered step at `index` out.
    #[func]
    fn entry_remove(&mut self, index: i64) -> GString {
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        self.entry_call(|a| a.entry_remove(index))
    }

    /// Discards the kept steps that do not fit.
    #[func]
    fn entry_drop_kept(&mut self) -> GString {
        self.entry_call(Adapter::entry_drop_kept)
    }

    /// Exchanges a card of the own hand.
    #[func]
    fn entry_replace_hand(&mut self, old: i64, new: i64) -> GString {
        let (old, new) = (
            u8::try_from(old).unwrap_or(u8::MAX),
            u8::try_from(new).unwrap_or(u8::MAX),
        );
        self.entry_call(|a| a.entry_replace_hand(old, new))
    }

    /// Replaces the bidding by its result: declarer seat (JSON) and value.
    #[func]
    fn entry_replace_bid_result(&mut self, declarer: GString, value: i64) -> GString {
        let Ok(value) = u16::try_from(value) else {
            return GString::from(r#"{"error":{"Invalid":"bid value"}}"#);
        };
        self.entry_call(|a| a.entry_replace_bid_result(&declarer.to_string(), value))
    }

    /// Takes the bidding out to enter its sequence.
    #[func]
    fn entry_reopen_bidding(&mut self) -> GString {
        self.entry_call(Adapter::entry_reopen_bidding)
    }

    /// The entry view before the step at `index`.
    #[func]
    fn entry_view_before(&mut self, index: i64) -> GString {
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        self.entry_call(|a| a.entry_view_before(index))
    }

    /// The entry view as JSON.
    #[func]
    fn entry_view(&self) -> GString {
        match self.adapter.as_ref().map(Adapter::entry_view_json) {
            Some(Ok(view)) => GString::from(view.as_str()),
            Some(Err(e)) => error_text(&e),
            None => GString::from(r#"{"error":"NoSession"}"#),
        }
    }

    /// The translated message of an entry error (the `Entry` payload as
    /// JSON), empty if it is not one.
    #[func]
    fn entry_error_text(&self, language: GString, german_deck: bool, error: GString) -> GString {
        serde_json::from_str::<skat_app::EntryError>(&error.to_string())
            .ok()
            .and_then(|e| {
                self.localization
                    .entry_error(&language.to_string(), german_deck, &e)
                    .ok()
            })
            .map(|text| GString::from(text.as_str()))
            .unwrap_or_default()
    }

    /// Leaves the entry without saving.
    #[func]
    fn entry_discard(&mut self) {
        if let Some(adapter) = self.adapter.as_mut() {
            adapter.entry_discard();
        }
    }

    /// Saves the entered game to a new local file.
    #[func]
    fn entry_save(&mut self, path: GString) -> GString {
        let Some(adapter) = &mut self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .entry_save(std::path::Path::new(&path.to_string()))
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Opens the entered game in the recording window for the review.
    #[func]
    fn entry_open_review(&mut self) -> GString {
        self.replay_call(Adapter::entry_open_review)
    }

    /// Return from practice to the parked series.
    #[func]
    fn return_to_series(&mut self) {
        if let Some(adapter) = self.adapter.as_mut() {
            adapter.return_to_series();
        }
    }

    /// The evenings and club games "Mein Skat" lists (#869).
    #[func]
    fn evenings(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.evenings_json().as_str()))
            .unwrap_or_default()
    }

    /// The score sheet of evening `id` (`null` for an unknown one).
    #[func]
    fn evening(&self, id: i64) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.evening_json(id.cast_unsigned()).as_str()))
            .unwrap_or_default()
    }

    /// Opens game `index` of an evening for the review.
    #[func]
    fn open_evening_game(&mut self, id: i64, index: i64) -> GString {
        self.replay_call(|a| {
            a.open_evening_game(
                id.cast_unsigned(),
                usize::try_from(index).unwrap_or(usize::MAX),
            )
        })
    }

    /// Opens a kept club game for the review.
    #[func]
    fn open_club_game(&mut self, id: i64) -> GString {
        self.replay_call(|a| a.open_club_game(id.cast_unsigned()))
    }

    /// Deletes one evening or club game.
    #[func]
    fn delete_evening(&mut self, id: i64) -> GString {
        self.replay_call(|a| a.delete_evening(id.cast_unsigned()))
    }

    /// Progress from the logged games for "Mein Skat" (#867).
    #[func]
    fn progress(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.progress_json().as_str()))
            .unwrap_or_default()
    }

    /// Deletes the logged games and the learning history; empty on success.
    #[func]
    fn forget_progress(&mut self) -> GString {
        let Some(adapter) = &mut self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .forget_progress()
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Descriptive learning summary without deal data.
    #[func]
    fn learning_summary(&self) -> GString {
        self.adapter
            .as_ref()
            .map(|a| GString::from(a.learning_summary_json().as_str()))
            .unwrap_or_default()
    }

    /// Open a local recording.
    #[func]
    fn open_recording(&mut self, path: GString) -> GString {
        let Some(adapter) = &mut self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        adapter
            .open_recording(std::path::Path::new(&path.to_string()))
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Open the finished game as a recording at the decision before action
    /// `actions` (post-game review link).
    #[func]
    fn open_current_recording(&mut self, actions: i64) -> GString {
        let Some(adapter) = &mut self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        let Ok(actions) = usize::try_from(actions) else {
            return GString::from(r#"{"error":"InvalidReplayPosition"}"#);
        };
        adapter
            .open_current_recording_at(actions)
            .err()
            .map(|e| error_text(&e))
            .unwrap_or_default()
    }

    /// Historical permitted view at the requested action.
    #[func]
    fn replay(&self, index: i64) -> GString {
        let Some(adapter) = &self.adapter else {
            return GString::from(r#"{"error":"NoSession"}"#);
        };
        match usize::try_from(index)
            .ok()
            .and_then(|i| adapter.replay_json(i).ok())
        {
            Some(view) => GString::from(view.as_str()),
            None => GString::from(r#"{"error":"InvalidReplayPosition"}"#),
        }
    }

    /// Replay coach of the opened recording: decisions, selection, comment
    /// and review as JSON, or an error JSON.
    #[func]
    fn replay_coach(&self) -> GString {
        match self.adapter.as_ref().map(Adapter::replay_coach_json) {
            Some(Ok(json)) => GString::from(json.as_str()),
            Some(Err(e)) => error_text(&e),
            None => GString::from(r#"{"error":"NoSession"}"#),
        }
    }

    /// Work budget of replay analyses of recordings opened from now on
    /// (smoke tests; the default is the interactive budget).
    #[func]
    fn set_replay_budget(&mut self, samples: i64, nodes_per_task: i64) {
        if let Some(a) = self.adapter.as_mut() {
            a.set_replay_budget(skat_app::Budget {
                samples: u32::try_from(samples).unwrap_or(1).max(1),
                nodes_per_task: u64::try_from(nodes_per_task).unwrap_or(1).max(1),
            });
        }
    }

    /// Selects a recorded decision; a negative index selects none.
    #[func]
    fn replay_select(&mut self, index: i64) -> GString {
        self.replay_call(|a| a.replay_select(usize::try_from(index).ok()))
    }

    /// Switches the perspective (hindsight or historical) and requests the
    /// comment in it. Returns whether a computation started.
    #[func]
    fn replay_perspective(&mut self, hindsight: bool) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(|a| a.replay_perspective(hindsight).unwrap_or(false))
    }

    /// Requests the comment on the selected decision. Returns whether a
    /// computation started.
    #[func]
    fn replay_request(&mut self) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(|a| a.replay_request().unwrap_or(false))
    }

    /// Opens the question the selected decision supports (#576).
    #[func]
    fn replay_question_open(&mut self) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(|a| a.replay_question_open().unwrap_or(false))
    }

    /// Answers, helps, skips or closes it (JSON `LiveAbstichAction`).
    #[func]
    fn replay_question(&mut self, action: GString) -> bool {
        self.adapter.as_mut().is_some_and(|a| {
            a.replay_question_respond(&action.to_string())
                .unwrap_or(false)
        })
    }

    /// Cancels the running comment.
    #[func]
    fn replay_cancel(&mut self) -> GString {
        self.replay_call(Adapter::replay_cancel)
    }

    /// Starts or continues the recording review.
    #[func]
    fn replay_review(&mut self) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(|a| a.replay_review().unwrap_or(false))
    }

    /// Cancels the running review.
    #[func]
    fn replay_review_cancel(&mut self) -> GString {
        self.replay_call(Adapter::replay_review_cancel)
    }

    /// Stops all replay work (window closed).
    #[func]
    fn replay_stop(&mut self) {
        if let Some(a) = self.adapter.as_mut() {
            a.replay_stop();
        }
    }

    /// Collects finished replay analyses; `true` if the view changed.
    #[func]
    fn replay_poll(&mut self) -> bool {
        self.adapter.as_mut().is_some_and(Adapter::replay_poll)
    }

    /// Starts the pending opponent computation on a worker thread.
    #[func]
    fn start_opponent(&mut self) -> bool {
        self.adapter.as_mut().is_some_and(Adapter::start_opponent)
    }

    /// Collects a finished opponent move: events JSON, `""` if nothing
    /// changed, or an error JSON.
    #[func]
    fn poll_opponent(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::new();
        };
        match adapter.poll_opponent() {
            Ok(Some(events)) => GString::from(events.as_str()),
            Ok(None) => GString::new(),
            Err(e) => error_text(&e),
        }
    }

    /// Starts the due coach analysis on a worker thread.
    #[func]
    fn start_coach(&mut self) -> bool {
        self.adapter.as_mut().is_some_and(Adapter::start_coach)
    }

    /// Analysis threads still computing; `tests/quit_running.gd` closes the
    /// app while there are some (#900).
    #[func]
    fn workers_running(&self) -> i64 {
        self.adapter
            .as_ref()
            .map_or(0, |a| a.workers_running() as i64)
    }

    /// Starts the bidding-advice analysis asked for at a Reizen decision.
    #[func]
    fn start_bidding_advice(&mut self) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(Adapter::start_bidding_advice)
    }

    /// Collects a finished bidding-advice analysis: `true` if the view changed,
    /// `false` if nothing did; an error is reported like the other polls.
    #[func]
    fn poll_bidding_advice(&mut self) -> bool {
        self.adapter
            .as_mut()
            .is_some_and(|a| a.poll_bidding_advice().unwrap_or(false))
    }

    /// Starts the analysis of a played own decision (note, debriefing) on its
    /// own worker thread.
    #[func]
    fn start_review(&mut self) -> bool {
        self.adapter.as_mut().is_some_and(Adapter::start_review)
    }

    /// Collects a finished coach analysis: events JSON (a held action may now
    /// be played or warned about), `""` if nothing changed, or an error JSON.
    #[func]
    fn poll_coach(&mut self) -> GString {
        let Some(adapter) = self.adapter.as_mut() else {
            return GString::new();
        };
        match adapter.poll_coach() {
            Ok(Some(events)) => GString::from(events.as_str()),
            Ok(None) => GString::new(),
            Err(e) => error_text(&e),
        }
    }
}
