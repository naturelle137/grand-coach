# Godot frontend (M9): parity checklist

Contract for replacing egui with Godot as the sole frontend (D-79).
The CEO's replacement order supersedes #14's requirement to retain egui.
Keep egui working until Godot preserves the existing trainer behaviour,
accessibility and user data on `skat-app` (D-12). Functional parity is
required, pixel-identical layout is not. A row is ticked only when the
Godot flow exists **and** its verification is recorded in the last column.

## Architecture

- `crates/gui-godot` is the only crate with Godot types (gdext 0.5.5, API 4.4,
  MPL-2.0). `adapter` is Godot-free: JSON text in/out of the serde forms of
  `skat-app` `SessionConfig`, `Command`, `TableView` and `AppEvent`.
  `node` exposes it as the GDScript class `SkatApp`.
- `godot/` is the Godot 4.4 project (`project.godot`, `grand_coach.gdextension`,
  scene and scripts). Scripts only render views and send commands; no rule,
  analysis or coach logic.
- Lifecycle: opponent moves run on a worker thread tagged with the session
  generation. `restart`, `stop` and drop cancel the work; a result of an
  older generation is discarded and a result for a changed position is
  refused by `Session::finish_opponent`.
- Data contract: reuse the existing `skat-app` recording and learning-history
  formats and file helpers; user files are never converted. Both frontends
  use `skat_app::data_dir()` for `learning-history.json` (`GRAND_COACH_DATA`,
  else `%APPDATA%\Grand-Coach` on Windows, else `$XDG_DATA_HOME/grand-coach`
  or `~/.local/share/grand-coach`), so Godot finds the egui history and the
  reverse. A history that an earlier Godot build kept in `user://` stays in
  use until the shared file exists. Recordings have no default folder: the
  player picks the path in both frontends. Verified by
  `recording_written_by_skat_app_opens_in_the_adapter_and_back` and
  `learning_history_is_shared_in_both_directions_without_conversion`
  (adapter tests) and `interaction.gd` `shared_data_flow` (German, English).
- No change to `skat-core`, `skat-analysis`, `skat-ai` or `skat-coach`.
- Translations use `fluent-bundle` in the Godot adapter, with the shared
  resources embedded in the extension. The GDScript wrapper passes typed
  arguments; multiline coach messages and selectors use Fluent itself.

## Checklist

Status: `done` = implemented and verified, `adapter` = reachable through the
adapter contract only, `open` = not started.

| Capability (egui) | Status | Godot verification |
|-------------------|--------|--------------------|
| Session start/restart/stop, seed, fixed or free series | adapter | `crates/gui-godot/tests/adapter.rs` (determinism, restart, rejected restart) |
| Basic table: hand, phase, selectable legal actions | adapter | `godot/tests/interaction.gd` played a seeded series in German and English on Godot 4.4.1, checking bids, current-trick labels, SVG hand and trick faces and a legal card click; remaining table presentation open |
| Opponent moves off the UI thread, stale results | done | `restart_discards_a_running_computation`, `human_move_makes_pending_result_stale`, `dropping_a_busy_adapter_is_safe` |
| Structured errors, unchanged session on error | done | `errors_are_structured_and_leave_the_session_unchanged` |
| Permitted view only; open display; God Mode | adapter | `view_is_the_permitted_view_only` (closed/open); God Mode open |
| Same results as direct `skat-app` | done | `adapter_matches_direct_session_and_is_deterministic` |
| Reizen, Skat, Drücken, Ansage, Hand/Ouvert, all game types | done | Bids and Skat/Hand choice are the generic legal-action buttons. Drücken marks two hand cards and confirms one legal `Discard` (no 66 buttons); `godot/tests/interaction.gd` checks selection, confirm state, language switch and the resulting phase on Godot 4.4.1. Announcements use a picker over exactly the legal `Announce` actions with a confirm button, and the discarded Skat is shown after Drücken; the interaction test covers both in DE and EN and plays seeded games from deal to the finished series. |
| Optional Kontra/Re | done | The persisted option starts a new series after confirmation. Legal actions supply Kontra and Re, the explicit Ouvert Kein Kontra and pending Kein Re; ordinary Kontra can also be declined by playing a card. `kontra_re_calls_and_declines_match_the_permitted_session` compares all four actions and rejected calls with direct `skat-app`, including the concealed Ouvert hand. `interaction.gd` `kontra_actions_flow` checks legal and absent buttons, their translated labels and clicks all four in German and English on Godot 4.4.1; rendered captures are on the `screenshots` branch under `issue-482/`. |
| Opponent levels, Goldfish, Mephisto, God Mode, engines | done | Separate Rookie/Easy/Medium/Strong selections persist and start a new series; `godot/tests/interaction.gd` checks both seats and languages on Godot 4.4.1. The mode selector (individual levels, Goldfish, Mephisto, God Mode) persists in `[game] mode`, restarts the series after confirmation and discloses the mode in a note; God Mode is labelled apart from the open display and its note states that every card, the Skat included, is visible and that the coach sees them too. Learned engines and non-level modes exclude each other (as `SessionConfig::validate` requires). `opponent_mode_opening_views_match_skat_app` and the slow `opponent_modes_match_skat_app_and_disclose_only_in_god_mode` show equality with the direct `skat-app` result and `open_cards` only in God Mode; `interaction.gd` checks selector, persistence, disclosure and disabled level selectors in both languages. At 1152 × 648 it also scrolls to both bidding actions and submits an action in Levels and God Mode, in both languages. The engine selector (Classic, Neural, PrePlay, Hybrid; Rookie maps to Easy for learned engines) persists and travels over the wire (`engine_selection_travels_over_the_wire_and_classic_is_omitted`); `interaction.gd` checks the selector, its persistence and tooltip in both languages on Godot 4.4.1. |
| Card faces (SVG) and German/English texts from `assets/i18n/` | open | `Localization` embeds and formats both Fluent resources, including multiline selectors; Rust tests and `godot/tests/interaction.gd` cover formatting and switching. The selectable German, French four-colour and French two-colour faces are saved in `[display] deck`, with German retained as the Godot default. The hand and current trick use the selected faces. `interaction.gd` checks selection, persistence and hand and trick textures in both languages. The Linux and Windows export smokes check all 96 faces in the bundled pack |
| Keyboard navigation, screenreader labels, scaling and concealed-Augen hold | open | Godot 4.5.1 supplies the accessibility API. Cards and controls have localised names, dialogs return focus and the table offers 100%, 125% and 150% scaling. Completed-trick Augen are revealed only while held and concealed on release or focus loss; the Skat is excluded. Native screenreader behaviour on Linux and Windows remains unverified. |
| Live coach modes, warnings, proceed/reconsider | done | The four coach modes and the warning checkbox persist in `user://settings.cfg` (`[coach]`) and are sent as `SetCoach` on every new session. The adapter runs the due coach analysis on a worker thread tagged with the session generation (`start_coach`/`poll_coach`; a restart discards it). A weak action is held with the warning and played by `ProceedAnyway` or withdrawn by `Reconsider`; `coach_settings_travel_and_the_warning_shows_only_the_permitted_view`, `proceed_plays_the_held_action_once` and `a_restart_discards_a_running_coach_analysis` compare the held state with the direct `skat-app` view. `interaction.gd` `coach_flow` checks persistence, DE/EN texts, the held-action box and a full series with warnings on. The help button reveals the advice stages (considerations, situation with options in neutral order; figures are offered only with the opt-in setting and an explicit request), `Hide` puts them away, and the note on the last move and the debriefing are shown from the same view. A second worker slot (`start_review`) runs the analyses of played decisions, so they never delay the current decision. `hints_and_note_show_only_the_permitted_view_and_never_delay_the_decision` compares the hints and the note with the direct `skat-app` view and checks that no ranking is sent; `interaction.gd` `coach_text_flow` checks the texts in both languages and a live request, note and debriefing. The figures use shared estimates, uncertainty and analysis basis in neutral option order; the note displays the shared lesson evidence after the move. `interaction.gd` checks stages, unavailable estimates, opt-in concealment and lesson rendering in both languages. |
| Counting aid and quiz | done | The aid and quiz toggles persist in `user://settings.cfg` (`[assist]`) and are sent as `SetAssist` on every new session. The adapter records the `Retrieval` events of answer, help and skip in the existing learning-history file (`quiz_events_reach_the_persistent_learning_history`, `damaged_learning_file_is_left_unchanged`); `counting_aid_and_quiz_show_only_the_permitted_view` checks that aid and help equal the direct `skat-app` view, are withheld while a question holds the move and that game actions are refused. `godot/tests/interaction.gd` `assist_flow` runs in German and English on pinned Godot 4.4.1 in the CI `portable` job (`scripts/godot-headless.sh`, green on main at 8f22827). |
| Guided dialogues and Abstich question | done | Deliberate entry buttons open the `skat-app` guided dialogue (card-play follow-trick branches: orientation, check, candidate, deliberate reveal, the learner's own card, observation) and the live Abstich question (select, Possible/Certain/Absent, help, skip, return). The adapter exposes `guided()` and `live_abstich()`; `guided_dialogue_runs_to_observation_with_the_permitted_view_only` and `live_abstich_question_matches_the_direct_session_and_hides_evidence_until_answered` compare every command, event and view with a direct `Session` and check permitted-view containment, hidden answers and stale refusal. `interaction.gd` `dialogue_flow` runs both in German and English on Godot 4.4.1 (`scripts/godot-headless.sh`), with legal cards available during the dialogue and restored after the question. The Reizen dialogue (hold/name orientation, ceiling attempt, worked rule, retry, reveal) is worded too and offered at bidding decisions; `reizen_dialogue_matches_the_direct_session_and_stays_in_the_permitted_view` and `interaction.gd` `reizen_dialogue_flow` (German and English) verify it. Skataufnahme, Drücken and Ansage (`skat_pickup_discard_and_announce_dialogues_match_the_direct_session`, `interaction.gd` `preplay_dialogue_flow`), Kontra and Re with the offered-call exclusions (`kontra_and_re_dialogues_match_the_direct_session_and_never_call`, `kontra_dialogue_flow`), the lead and Null branches (`lead_and_null_dialogues_match_the_direct_session`, `lead_null_memory_figures_flow`), card memory after the worked answer and the separately requested model comparison behind the opt-in "Show figures" setting (`card_memory_and_model_comparison_match_the_direct_session`) are worded from the permitted views and compared with a direct `Session`; each Godot flow runs in German and English. Rendered DE/EN screenshots of the Skataufnahme, Drücken, Ansage, Kontra, Re, lead/Null card-memory and model-comparison dialogues come from `GODOT_DIALOGUE_SCREENSHOTS=DIR xvfb-run -a godot --path godot --script res://tests/interaction.gd` (Godot 4.4.1, lavapipe; the capture scrolls the dialogue into view) and were checked by eye; they live on the `screenshots` branch under `issue-472/`. |
| Score sheet, series result, series figures | done | `sheet_and_series_result_cross_the_wire_like_the_egui_view_model` and `cast_resolves_to_catalogue_keys_like_the_egui_view_model` compare the adapter with `skat-app`. `interaction.gd` `check_sheet` verified the sheet, ranking, figure names and portraits in German and English on Godot 4.4.1, headless and with a rendered display. |
| Save/open recordings, replay window, comments, review, hindsight | open | Finished current game saves to a new local file after a concealed-information warning; validated recordings open in a read-only window with action-by-action navigation (`recording_round_trip_exposes_only_the_human_historical_view`). The window also hosts the `skat-app` `ReplayCoach`: a decision selector, a comment on the chosen decision only on request (historical perspective, labelled), an explicitly requested hindsight comment with its own label, and the bounded recording review (request, progress, cancel, scope, up to three moments whose button selects the decision and moves the navigation to the table before it). Each analysis runs on a worker thread (single comment and review in their own slots, one at a time as in `skat-app`); closing the window, cancelling or opening another recording stops the work and `skat-app` refuses stale results. `replay_comment_hindsight_and_review_equal_the_direct_skat_app_result` compares view, historical and hindsight comment and review with a direct `ReplayCoach` and checks that only the human's permitted table crosses the wire and that no historical or review comment uses concealed cards; `replay_work_can_be_cancelled_and_never_reaches_another_recording` covers cancel and replacement. `godot/tests/interaction.gd` `check_replay_coach` runs request, hindsight, cancel, review and moment navigation in German and English on Godot 4.4.1 (`scripts/godot-headless.sh`). Comments also show shared lessons with their evidence, comparison, considerations and basis; `replay_evidence.gd` checks a fixed supported lesson in German and English. Finished and cancelled reviews enter the shared learning history. Rendered evidence: [German](screenshots/pr-487/de.png), [English](screenshots/pr-487/en.png). Estimated figures and the situation card display of the egui window remain open. |
| Same-deal practice | done | The current deal or an opened recording can be practised and retried in isolation, then the unchanged series resumed. The finished attempt is compared read-only with the original without ranking. `same_deal_practice_parks_the_series_and_keeps_cards_private` and `recording_round_trip_exposes_only_the_human_historical_view` check isolation, permitted views and comparison against direct `skat-app`; `interaction.gd` exercises both languages on Godot 4.4.1. |
| Learning history, statistics, focused training | done | The history overview (`LearningHistory::summary`) and the counting-training window (`TrainingSession`) use `skat-app` through the adapter; training events go to the existing learning-history file, one attempt per presentation. `training_and_history_equal_the_direct_skat_app_result` compares views and summary with direct `skat-app`, checks that nothing beyond the training seat's view crosses the wire, that a refused command changes nothing and that the file reads back unchanged. `godot/tests/interaction.gd` `learning_flow` runs in German and English on Godot 4.4.1 (headless, `scripts/godot-headless.sh`). Catalogue training uses the same history and permitted-view positions; validation training remains egui-only. |
| Settings persistence | open | The language selector persists in `user://settings.cfg`; `godot/tests/interaction.gd` verifies both languages after recreating the scene. The optional Kontra/Re checkbox and both opponent levels persist in the same file and start a new series after confirmation; `interaction.gd` `settings_persistence` checks both values, all four levels, both seats and both languages on Godot 4.4.1. The open-display checkbox persists the same way and shows all hands and the Skat from the permitted open view; `interaction.gd` checks both values and languages. The counting-aid and quiz checkboxes persist in the same file (`[assist]`). Other settings remain open. |
| Linux and Windows 11 export, launch smoke, performance | open | **Linux export and launch smoke verified; Windows export and launch smoke run in the native CI job.** `scripts/godot-export.sh` builds the release gdext library and exports Linux and Windows with pinned Godot 4.5.1 and its export templates (SHA-512 verified; no other network access). The exported binary runs headless with `-- --smoke` (`godot/smoke.gd`): one game is played through the legal actions of the adapter to its result, then exit 0; the script fails on a missing result, `SCRIPT ERROR` or non-zero exit. Cards and portraits are bundled in the pack. Proxy-host measurement (Linux 7.3 x86_64, 20 CPUs, headless without GPU, 67 MB binary): startup 453 ms to scene ready, 56 frames, frame mean 9.9 ms, p95 16.7 ms, max 148 ms. These numbers are **not** target-machine, GPU or Windows results and no performance budget is claimed. Windows evidence is retained in the `godot-export-Windows` CI artifact; rendered-display frame times and AccessKit remain open. |

## Build and run

```sh
cargo build -p gui-godot            # target/debug/libgui_godot.so (gui_godot.dll)
godot --headless --editor --path godot --import --quit # register the extension on first use
godot --path godot                  # Godot 4.4+, from the repository root
cargo test -p gui-godot             # adapter contract tests, no Godot needed
godot --headless --path godot --script res://tests/interaction.gd # interaction smoke; a failed assert prints SCRIPT ERROR (exit code stays 0)
scripts/godot-headless.sh           # build, pinned checksum-verified Godot 4.4.1, DE/EN run; fails on SCRIPT ERROR (CI `portable`)
scripts/godot-export.sh [OUT_DIR]   # native Linux/Windows export + launch smoke (CI `portable`/`native`)
```

The `.gdextension` file loads the library from `target/`.
`scripts/godot-export.sh [OUT_DIR]` stages the project with the native release library
and bundled assets, exports Linux to `OUT_DIR/grand-coach.x86_64` or Windows to
`OUT_DIR/grand-coach.exe` (default `target/godot-export`), runs the launch smoke
and writes `smoke.txt` (proxy-host numbers). Windows CI retains the package and
smoke evidence as an artifact. It downloads the pinned, checksum-verified editor
and templates (set `GODOT_CACHE` to reuse them). M9 stays
incomplete until every row above is `done` and the lower layers are verified
unchanged.

The Fluent bridge's unit tests cover both languages, multiline numeric
selectors, invalid arguments and missing variables. The bilingual interaction
script exercises the same selectors through the actual GDExtension, then
plays both series. This ran on Godot 4.7.2 with the 4.4 extension API and
X11/Compatibility rendering at 1440 × 1000. This is
translation and basic-play evidence only; it does not establish full parity,
AccessKit behaviour or Windows packaging.
