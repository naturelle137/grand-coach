# Godot frontend (M9): parity checklist

Contract and record of the replacement of egui by Godot as the sole frontend
(D-79). The egui frontend (`crates/gui-egui`), its dependencies, checks and
distribution paths were removed in #524, after every row below was `done` or
`limited` with the accepted limitation. Functional parity was required,
pixel-identical layout was not. A row is ticked only when the Godot flow exists
**and** its verification is recorded in the last column. Behaviour that only
egui widget tests covered is covered by `skat-app` route and fixture tests
(`crates/skat-app/tests/fixtures/guided/`), `gui-godot` adapter tests and
`godot/tests/interaction.gd`.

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
  or `~/.local/share/grand-coach`), so history and recordings written by the former
  egui frontend open unchanged. A history that an earlier Godot build kept in `user://` stays in
  use until the shared file exists. Recordings have no default folder: the
  player picks the path in both frontends. Verified by
  `recording_written_by_skat_app_opens_in_the_adapter_and_back` and
  `learning_history_is_shared_in_both_directions_without_conversion`
  (adapter tests) and `interaction.gd` `shared_data_flow` (German, English).
- No change to `skat-core`, `skat-analysis`, `skat-ai` or `skat-coach`.
- Translations use `fluent-bundle` in the Godot adapter, with the shared
  resources embedded in the extension. The GDScript wrapper passes typed
  arguments; multiline coach messages and selectors use Fluent itself.

## Game end on the felt (#813)

When the game is over, a result card replaces Skat and trick: who won, the
contract, Augen of both sides (Null: the declarer's tricks), the value
calculation ("mit 1, Spiel 2, × 12 = 24"), Überreizen, Kontra/Re, the written
points, the Seeger-Fabian points and both Skat cards face up. A passed-in deal
says so. All figures come from the `skat-core` result in the `skat-app` view
(`result`, `end_skat`; the Skat is only in the view once the game is over).
Where the card does not fit beside or below the opponents, their name plates
make room. `interaction.gd` `game_end_flow` (`GODOT_813_ONLY=1`, captures with
`GODOT_813_SCREENSHOTS=DIR`) plays each case to its end and asserts text and fit
at every layout size in German and English.

## Course of a trick (#831)

A played card moves from its seat (own hand, an opponent's card backs, or
their plate on small windows) into its place in the trick, which lies in the
middle of the felt. The opponents wait while a card moves. After the third
card the trick stays with the players' names on the cards, until the learner
clicks the table (or presses Enter, Space or Escape there) or for 1, 2
(default) or 4 seconds; then it moves to the winner's pile. Each player has a
pile with the number of tricks won. A click (or Enter) on the pile holding the
last trick lays that trick on the felt again; older tricks stay hidden. A click
following another within 0.35 s neither takes a trick away nor plays a card.
The settings `[table] trick_pause` and `animations` are saved; without
animations cards appear in place, the pause stays.

`godot/trick_flow.gd` only delays what is shown: the game in `skat-app` has
already moved on. `interaction.gd` `trick_flow` (`GODOT_831_ONLY=1`, image
sequence with `GODOT_TRICK_SHOTS=DIR` under `xvfb-run`) plays by mouse and keys
in German and English at 1600 × 1000, 1280 × 820 at 150 % and 960 × 640. Other
flows run without pause and movement (`GRAND_COACH_INSTANT_TABLE=1`).

## Table layout (D-72)

One coach panel left; status line above the table; the table in the centre; last
trick, Augen (hold button) and score sheet right in collapsible scrolling
sections. The coach panel (#755) is the only place for coach output: its header
says which cards the coach sees; below it come warnings, questions, bidding,
discard, declaration, Kontra/Re and card-play advice, debriefing lines and, at
the end of a series, the recurring mistakes and series decisions. A recommended
card (requested card, Null advice, the two cards of the discard advice) has a
wide blue frame in the hand, stays raised and carries the recommendation in its
accessibility text until the decision is made. `interaction.gd`
`coach_panel_flow` (`GODOT_755_ONLY=1`) asserts the single panel, the highlight
and that the panel covers neither trick nor hand at 1600 × 1000, 1280 × 820 at
150 % and 960 × 640 in German and English. All settings are in a panel opened by
"Settings", which replaces the table until closed (button or Escape). The
developer option in that panel (off by default, persisted as `[developer]
enabled`; the former `show_seed` still counts) gates research text: seed field
and status, generator revision and fixture version, validation entry, and the
disclaimer paragraphs of the training windows. The training catalogue is
grouped by theme in collapsible groups (`FAMILY_GROUPS`; unlisted families fall
into "More"). `interaction.gd` `developer_text_flow` asserts both states in
German and English.

The table (#10197) is one `Container` (`godot/table_layout.gd`) over a felt
control (`godot/table_felt.gd`: one canvas shader for floor shadow, wood rim
with grain and bevel, felt with fibres, light pool and inner shadow; no texture
files). It places, by node name, the portraits (`Cast`) and seat plates
(`SeatRows`, index = player) of the two opponents mirrored in the upper corners,
the two Skat cards face down at the top centre (empty outlines while the
declarer holds them), the trick triangle on the axis, and the `HandArea` at the
lower edge with the own name plate (seat 0) beneath it. The hand
(`godot/hand_fan.gd`) is an overlapping fan on a shallow arc at the 2:3 card
proportion; enabled cards rise under the pointer. Cards, plates and portraits
cast soft shadows; the newest trick card settles with a short tween. Card and
portrait sizes follow the window height and the felt width; below 560 logical
pixels the coach and side columns sit in a scrolled list under the table.
`interaction.gd` `check_table_geometry` asserts, at every layout size including
390 × 844: seats and portraits mirrored about the axis, trick and Skat on the
axis, no overlap with seats, card proportions, and every hand card on the felt.

The current trick is a triangle by physical seat (#706): left opponent upper
left, right opponent upper right, own seat below between them; seats that have
not played show an empty slot and later cards lie on top. The table shows it
during card play, the debriefing snapshot before a recorded play decision and
the recording window for the shown position (card names with players stay in
the tooltips; the snapshot also lists them in play order).
`interaction.gd` `check_trick` asserts slots, positions and layering in German
and English across the seeded series (table, with the French decks),
every recorded position (recording window), every recorded decision
(snapshot) and, in `layout_flow`, that the triangle lies inside the centre
region clear of the hand at 960 × 640 and 100 %, 125 % and 150 %, for all
three decks. The centre details scroll independently of the visible triangle.
Rendered captures (Xvfb, llvmpipe, checked by eye): 150 % at 960 × 640
[German](pr-artifacts/issue-706-scale/de-960x640-150.png),
[English](pr-artifacts/issue-706-scale/en-960x640-150.png);
table at 960 × 640 [German](screenshots/issue-706/de-table-960x640.png),
[English](screenshots/issue-706/en-table-960x640.png); at 1600 × 1000
[German](screenshots/issue-706/de-table-1600x1000.png),
[English](screenshots/issue-706/en-table-1600x1000.png); recording window
[German](screenshots/issue-706/de-recording.png),
[English](screenshots/issue-706/en-recording.png); debriefing snapshot
[German](screenshots/issue-706/de-snapshot.png),
[English](screenshots/issue-706/en-snapshot.png).

`godot/tests/interaction.gd` `layout_flow` asserts the region placement, the
closed settings panel and the whole own hand and every action inside the window
without scrolling at 1600 × 1000, 1280 × 820, 1152 × 648, 960 × 640 and
1280 × 820 at 150 %, and 960 × 640 at 125 % and 150 %, from bidding through
card play, in German and English (Godot 4.5.1). The seat column (#712) stacks the two opponent portraits with their names
(a picture stays with its name when the row wraps) above one wrapping line per
seat. At narrow logical widths, the seats move to the side column to keep the
trick and seat information visible. `check_in_viewport` asserts no
horizontal or vertical centre scroll range at the supported sizes, whole opponent names and, at
1152 × 648 and 100 %, one line per seat in German and English. The coach column (#734)
keeps its message and buttons without a vertical scroll bar at every listed
size except 960 × 640 above 100 %; only the links and buttons under a finished
game's review may lie below a small panel. Coach answers (#830,
`godot/coach_pages.gd`) use the column's free height and are shown whole where
they fit; the panel is 340–460 px wide from 1200 px window width. An answer that
does not fit is paged at sentence ends only, its first page holding the
recommendation and the reason (a finished game's review: its title and the
first item through the better choice and the reason); earlier answers come
before the note on the last
move, which also drops its counting lesson beside current advice. Each answer
starts with what to do (marked blue), then why, then details. With the opt-in
figures per option the hints page at any size. `interaction.gd`
`check_coach_text` runs at every checked layout size; `check_coach_sizes` and
the rendered run `GODOT_830_ONLY=1` under `xvfb-run` (part of
`scripts/godot-headless.sh`, Linux) check 1600 × 1000, 1280 × 820 at 150 % and
960 × 640 in German and English, and capture them with `GODOT_830_SHOTS=DIR`.
A review says no sentence twice and lists one bidding step; its three decisions
before the first trick, also with eight losers each, stay unpaged at
1600 × 1000 (#884).
The coach questions sit in a folded "Coach questions"
group. The last trick, Augen and score sheet start folded in the side column,
whose scroll range is checked too.
The training introduction is one line (topic notes and the mistakes
explanation are tooltips) and the counting-training window needs no scroll bar
at 1280 × 820 at 150 %. Captures:
1152 × 648 bidding [German](screenshots/issue-712/de-1152x648-bidding.png),
[English](screenshots/issue-712/en-1152x648-bidding.png); 960 × 640 at 150 %
bidding [German](screenshots/issue-712/de-960x640-150-bidding.png),
[English](screenshots/issue-712/en-960x640-150-bidding.png) and card play
[German](screenshots/issue-712/de-960x640-150-play.png),
[English](screenshots/issue-712/en-960x640-150-play.png).

Contract header, seat roles and legal-card play (#726): a header above the
centre shows, during play, the game with its Hand/Ouvert/Schneider/Schwarz
announcements, the declarer, the bid and "Stich n/10"; during bidding the
current bid and who holds or says it. Each seat row names the role
(Alleinspieler/Gegenspieler) and shows one card back per remaining card of an
opponent, faces with an open display, God Mode or an Ouvert declarer. Own cards
are played by selecting them (click, Space or Enter): legal cards carry a frame,
illegal ones are dimmed and disabled, and the accessibility name keeps the
state ("spielbar"/"nicht spielbar"). The former card text list (`Table`) and the
text buttons for playing cards are gone. `interaction.gd` `check_header` and
`check_legal` (called from `check_table_info`) assert header, roles, backs,
frame, dimming and accessibility names for every state of the seeded series in
German and English; `layout_flow` keeps the no-scrolling sizes. Captures (Xvfb,
llvmpipe, checked by eye): card play at 1600 × 1000
[German](screenshots/issue-726/de-1600x1000-100-spiel.png),
[English](screenshots/issue-726/en-1600x1000-100-spiel.png); bidding
[German](screenshots/issue-726/de-1600x1000-100-reizen.png),
[English](screenshots/issue-726/en-1600x1000-100-reizen.png); 1280 × 820 at
150 % [German](screenshots/issue-726/de-1280x820-150-spiel.png),
[English](screenshots/issue-726/en-1280x820-150-spiel.png); 960 × 640
[German](screenshots/issue-726/de-960x640-100-spiel.png),
[English](screenshots/issue-726/en-960x640-100-spiel.png).

Rendered captures (Xvfb, llvmpipe, checked by eye):
1600 × 1000 [German](screenshots/issue-705/de-1600x1000.png),
[English](screenshots/issue-705/en-1600x1000.png); 960 × 640
[German](screenshots/issue-705/de-960x640.png),
[English](screenshots/issue-705/en-960x640.png).

## Checklist

Status: `done` = implemented and verified, `limited` = implemented and
verified except a recorded, accepted unverifiable part, `adapter` = reachable
through the adapter contract only, `open` = not started.

| Capability (egui) | Status | Godot verification |
|-------------------|--------|--------------------|
| Session start/restart/stop, seed, fixed or free series | done | `crates/gui-godot/tests/adapter.rs` (determinism, restart, rejected restart, free series and full-width seed over the wire) Series length (fixed 3–72 or free) and seed are settings that start a new series after confirmation. Every new series (app start, confirmed setting change, "Neue Serie" in the continue offer or beside a finished series) gets a seed drawn by the frontend; `GRAND_COACH_SEED` or a seed typed into the developer field is used exactly and is not saved. Continued series, recordings and same-deal practice keep their stored seed (`new_series_flow`). See Settings persistence; the seed is limited to 0 to 2^63−1 in Godot because GDScript integers are signed, the adapter itself carries the full u64). With the developer option the game status line shows the seed. Free play offers "End series" between games. `godot/tests/interaction.gd` `table_parity_flow` checks free play, the seed in the status and ending the series in German and English. |
| Basic table: hand, phase, selectable legal actions | done | `godot/tests/interaction.gd` played a seeded series in German and English on Godot 4.4.1, checking bids, current-trick labels, SVG hand and trick faces and a legal card click Table presentation: game status line (game x of y or free, phase, dealer, turn), coach basis and open-display notice, the named seat-fixed opponent portraits, the last trick with winner and Augen, and per seat cards, tricks and last call, all from the permitted view; `check_table_info` runs on every step of the seeded series in both languages, with Augen of completed tricks still concealed unless held. Rendered DE/EN captures (checked by eye): [German](screenshots/pr-505/de.png), [English](screenshots/pr-505/en.png). Layout parity is functional, not pixel-exact (#134); the regions are described under [Table layout](#table-layout-d-72). |
| Opponent moves off the UI thread, stale results | done | `restart_discards_a_running_computation`, `human_move_makes_pending_result_stale`, `dropping_a_busy_adapter_is_safe` |
| Structured errors, unchanged session on error | done | `errors_are_structured_and_leave_the_session_unchanged` |
| Permitted view only; open display; God Mode | done | `view_is_the_permitted_view_only` (closed/open); God Mode open God Mode is shown apart from the open display: `interaction.gd` `opponent_modes` checks, for all four modes in both languages, the status line, that `open_cards` and the coach basis `RealDeal` appear only in God Mode, plus the selector evidence above. |
| Same results as direct `skat-app` | done | `adapter_matches_direct_session_and_is_deterministic` |
| Reizen, Skat, Drücken, Ansage, Hand/Ouvert, all game types | done | Bids and Skat/Hand choice are the generic legal-action buttons. Drücken marks two hand cards and confirms one legal `Discard` (no 66 buttons); `godot/tests/interaction.gd` checks selection, confirm state, language switch and the resulting phase on Godot 4.4.1. Announcements use a picker over exactly the legal `Announce` actions with a confirm button, and the discarded Skat is shown after Drücken; the interaction test covers both in DE and EN and plays seeded games from deal to the finished series. |
| Optional Kontra/Re | done | The persisted option starts a new series after confirmation. Legal actions supply Kontra and Re, the explicit Ouvert Kein Kontra and pending Kein Re; ordinary Kontra can also be declined by playing a card. `kontra_re_calls_and_declines_match_the_permitted_session` compares all four actions and rejected calls with direct `skat-app`, including the concealed Ouvert hand. `interaction.gd` `kontra_actions_flow` checks legal and absent buttons, their translated labels and clicks all four in German and English on Godot 4.4.1; rendered captures are on the `screenshots` branch under `issue-482/`. |
| Opponent levels, Goldfish, Mephisto, God Mode, engines | done | Separate Rookie/Easy/Medium/Strong selections persist and start a new series; `godot/tests/interaction.gd` checks both seats and languages on Godot 4.4.1. The mode selector (individual levels, Goldfish, Mephisto, God Mode) persists in `[game] mode`, restarts the series after confirmation and discloses the mode in a note; God Mode is labelled apart from the open display and its note states that every card, the Skat included, is visible and that the coach sees them too. Learned engines and non-level modes exclude each other (as `SessionConfig::validate` requires). `opponent_mode_opening_views_match_skat_app` and the slow `opponent_modes_match_skat_app_and_disclose_only_in_god_mode` show equality with the direct `skat-app` result and `open_cards` only in God Mode; `interaction.gd` checks selector, persistence, disclosure and disabled level selectors in both languages. At 1152 × 648 it also scrolls to both bidding actions and submits an action in Levels and God Mode, in both languages. The engine selector (Classic, Neural, PrePlay, Hybrid; Rookie maps to Easy for learned engines) persists and travels over the wire (`engine_selection_travels_over_the_wire_and_classic_is_omitted`); `interaction.gd` checks the selector, its persistence and tooltip in both languages on Godot 4.4.1. |
| Card faces (SVG) and German/English texts from `assets/i18n/` | done | `Localization` embeds and formats both Fluent resources, including multiline selectors; Rust tests and `godot/tests/interaction.gd` cover formatting and switching. The selectable German, French four-colour and French two-colour faces are saved in `[display] deck`, with German retained as the Godot default. The selected deck is used on every card surface: hand (also while marking the Drücken), current and last trick, own Skat, replay window, same-deal comparison, training window and the card choices of the dialogues (button icons); wrapping face strips carry the localised card names as tooltip and accessibility name. `interaction.gd` checks selection, persistence and the textures of each surface against the selected deck in both languages (Godot 4.5.1, `scripts/godot-headless.sh`); DE/EN captures of table, replay, comparison and training were inspected on the PR. `crates/gui-godot/tests/fluent_keys.rs` fails on any Fluent key (or dynamic key family) named by the scripts or adapter that is missing in either language. The Linux and Windows export smokes check all 96 faces in the bundled pack |
| Keyboard navigation, screenreader labels, scaling and concealed-Augen hold | limited | Godot 4.5.1 supplies the accessibility API. Cards and controls have localised names, dialogs return focus and the table offers 100%, 125% and 150% scaling. Comparison and recording windows provide keyboard-focusable close buttons. Completed-trick Augen are revealed only while held and concealed on release or focus loss; the Skat is excluded. Every window has a keyboard-focusable exit (dialogue OK buttons, Close in the replay, comparison and training windows); `interaction.gd` `keyboard_reachability_flow` tabs through the table in German and English and asserts that only cards of the permitted hand are focusable and that every icon-only control has an accessibility name. Accepted limitation: the AT-SPI tree check of localised names, roles and concealed Augen/Skat is not run, because the agent environment has no session bus (`dbus-daemon`, `dbus-run-session`, `dbus-launch` missing; `dbus-broker-launch` needs a systemd user manager) and no `pyatspi`, while `at-spi-bus-launcher`, `at-spi2-registryd` and the Atspi typelib are installed. Native screenreader behaviour on Linux and Windows is unverified. |
| Live coach modes, warnings, proceed/reconsider | done | The four coach modes and the warning checkbox persist in `user://settings.cfg` (`[coach]`) and are sent as `SetCoach` on every new session. The adapter runs the due coach analysis on a worker thread tagged with the session generation (`start_coach`/`poll_coach`; a restart discards it). A weak action is held with the warning and played by `ProceedAnyway` or withdrawn by `Reconsider`; `coach_settings_travel_and_the_warning_shows_only_the_permitted_view`, `proceed_plays_the_held_action_once` and `a_restart_discards_a_running_coach_analysis` compare the held state with the direct `skat-app` view. `interaction.gd` `coach_flow` checks persistence, DE/EN texts, the held-action box and a full series with warnings on. The help button reveals the advice stages (considerations, situation with options in neutral order; figures are offered only with the opt-in setting and an explicit request), `Hide` puts them away, and the note on the last move and the debriefing are shown from the same view. A second worker slot (`start_review`) runs the analyses of played decisions, so they never delay the current decision. `hints_and_note_show_only_the_permitted_view_and_never_delay_the_decision` compares the hints and the note with the direct `skat-app` view and checks that no ranking is sent; `interaction.gd` `coach_text_flow` checks the texts in both languages and a live request, note and debriefing. The figures use shared estimates, uncertainty and analysis basis in neutral option order; the note displays the shared lesson evidence after the move. `interaction.gd` checks stages, unavailable estimates, opt-in concealment and lesson rendering in both languages. |
| Counting aid and quiz | done | The aid and quiz toggles persist in `user://settings.cfg` (`[assist]`) and are sent as `SetAssist` on every new session. The adapter records the `Retrieval` events of answer, help and skip in the existing learning-history file (`quiz_events_reach_the_persistent_learning_history`, `damaged_learning_file_is_left_unchanged`); `counting_aid_and_quiz_show_only_the_permitted_view` checks that aid and help equal the direct `skat-app` view, are withheld while a question holds the move and that game actions are refused. `godot/tests/interaction.gd` `assist_flow` runs in German and English on pinned Godot 4.4.1 in the CI `portable` job (`scripts/godot-headless.sh`, green on main at 8f22827). |
| Guided dialogues and Abstich question | done | At the declarer's own Drücken decision a separate button asks the Augen of two marked cards and the side suits they leave open in a chosen Farbspiel or Grand (#677, history format 31, `live_discard_feedback_equals_discard_effect_for_every_game_type`, `interaction.gd` `live_discard_flow`, DE/EN). At an own Reizen decision a separate button asks the Spitzen and the lowest game value of a chosen Farbspiel or Grand from the own ten cards (#676, history format 29, `hand_value_flow`). At a declarer lead of a Farbspiel or Grand another entry asks how few and how many higher Trumpf than a named own Trumpf can be out (#666, history format 26, `trumpf_standing_flow`). At a declarer's lead of a non-Ouvert Farbspiel or Grand a further entry asks the fewest and most opposing Trumpf that can remain after a Trumpf lead, answered with two numbers (#577, history format 24, `live_trumpf_question_travels_as_plain_data_and_hides_the_bounds_until_answered`, `interaction.gd` `trumpf_flow`, DE/EN). Before a Farbspiel or Grand lead with a side card a further entry asks whether a named other seat can still follow a side suit of the own leads (#586, history format 25, `live_follow_suit_question_travels_as_plain_data_and_hides_the_evidence_until_answered`, `interaction.gd` `follow_suit_flow`, DE/EN). Before a lead after a completed Farbspiel or Grand trick a further entry asks about how many other seats the last trick gave news (#680, history format 28, `live_trick_news_question_travels_as_plain_data_and_hides_the_evidence_until_answered`, `interaction.gd` `trick_news_flow`, DE/EN). Before a lead after a completed Farbspiel or Grand trick a further entry asks what the public cards prove about a seat following a named side suit (#669, `live_public_reading_question_travels_as_plain_data_and_hides_the_evidence_until_answered`, `interaction.gd` `public_reading_flow`, DE/EN). At a Null declarer lead a second entry asks whether a low lead of a picked held suit can be undercut (#658, `null_exposure_flow`). Deliberate entry buttons open the `skat-app` guided dialogue (card-play follow-trick branches: orientation, check, candidate, deliberate reveal, the learner's own card, observation) and the live Abstich question and, for a defender answering the declarer's lead, the partner-overtaking question of the same flow (select, Possible/Certain/Absent, help, skip, return) and, for a defender playing last, the Null declarer's question whether a later defender can take the trick (`live_null_overtake_question_travels_as_plain_data_and_hides_the_outcome_until_answered`, `interaction.gd` `null_overtake_flow`, DE/EN), the Null defender's question whether the declarer can still stay under (`live_null_stay_question_travels_as_plain_data_and_hides_the_outcome_until_answered`, `interaction.gd` `null_stay_flow`, DE/EN), the declarer's question whether a later defender can still beat the card (a separate entry button beside Abstich; `live_trick_safety_question_travels_as_plain_data_and_hides_the_outcome_until_answered`, `interaction.gd` `trick_safety_flow`, DE/EN), the question before a later lead whether a named Augen target is reached, open or out of reach (a separate entry button beside Abstich; `live_augen_target_question_travels_as_plain_data_and_hides_the_bound_until_answered`, `interaction.gd` `augen_target_flow`, DE/EN), the question before a defender's lead how few or many Trumpf the declarer or the partner can hold (a numeric answer, a separate entry button beside Abstich; `live_trumpf_range_question_travels_as_plain_data_and_hides_the_range_until_answered`, `interaction.gd` `trumpf_range_flow`, DE/EN), the Augen question at the last seat (a numeric answer, a separate entry button; `live_augen_question_travels_as_plain_data_and_hides_the_count_until_answered`, `interaction.gd` `augen_flow`, DE/EN; both Augen questions ask the observation step, #693, `live_augen_target_observation_step_hides_the_bound_until_settled`, `augen_step`) and the next-lead question (nine seat/position answers; `live_next_lead_question_travels_as_plain_data_and_hides_the_seats_until_answered`, `interaction.gd` `dialogue_flow`, DE/EN). The adapter exposes `guided()` and `live_abstich()`; `guided_dialogue_runs_to_observation_with_the_permitted_view_only` and `live_abstich_question_matches_the_direct_session_and_hides_evidence_until_answered` compare every command, event and view with a direct `Session` and check permitted-view containment, hidden answers and stale refusal. `interaction.gd` `dialogue_flow` runs both in German and English on Godot 4.4.1 (`scripts/godot-headless.sh`), with legal cards available during the dialogue and restored after the question. The Reizen dialogue (hold/name orientation, ceiling attempt, worked rule, retry, reveal) is worded too and offered at bidding decisions; `reizen_dialogue_matches_the_direct_session_and_stays_in_the_permitted_view` and `interaction.gd` `reizen_dialogue_flow` (German and English) verify it. Skataufnahme, Drücken and Ansage (`skat_pickup_discard_and_announce_dialogues_match_the_direct_session`, `interaction.gd` `preplay_dialogue_flow`), Kontra and Re with the offered-call exclusions (`kontra_and_re_dialogues_match_the_direct_session_and_never_call`, `kontra_dialogue_flow`), the lead and Null branches (`lead_and_null_dialogues_match_the_direct_session`, `lead_null_memory_figures_flow`), card memory after the worked answer and the separately requested model comparison behind the opt-in "Show figures" setting (`card_memory_and_model_comparison_match_the_direct_session`) are worded from the permitted views and compared with a direct `Session`; each Godot flow runs in German and English. The partner-lead question at a defender's lead (#657) has its own entry beside Abstich (history format 27, `live_partner_lead_question_travels_as_plain_data_and_hides_the_class_until_answered`, `partner_lead_flow`; screenshots under `screenshots/pr-659/`). Rendered DE/EN screenshots of the Skataufnahme, Drücken, Ansage, Kontra, Re, lead/Null card-memory and model-comparison dialogues come from `GODOT_DIALOGUE_SCREENSHOTS=DIR xvfb-run -a godot --path godot --script res://tests/interaction.gd` (Godot 4.4.1, lavapipe; the capture scrolls the dialogue into view) and were checked by eye; they live on the `screenshots` branch under `issue-472/`. |
| Score sheet, series result, series figures | done | `sheet_and_series_result_cross_the_wire_like_the_egui_view_model` and `cast_resolves_to_catalogue_keys_like_the_egui_view_model` compare the adapter with `skat-app`. `interaction.gd` `check_sheet` verified the sheet, ranking, figure names and portraits in German and English on Godot 4.4.1, headless and with a rendered display. |
| Save/open recordings, replay window, comments, review, hindsight | done | Finished current game saves to a new local file after a concealed-information warning; validated recordings open in a read-only window with action-by-action navigation (`recording_round_trip_exposes_only_the_human_historical_view`). The window also hosts the `skat-app` `ReplayCoach`: a decision selector, a comment on the chosen decision only on request (historical perspective, labelled), an explicitly requested hindsight comment with its own label, and the bounded recording review, shown first and started on opening (the post-game teacher review of #850: progress, cancel, up to three items whose buttons select the decision on the table and start the theme drill). Each analysis runs on a worker thread (single comment and review in their own slots, one at a time as in `skat-app`); closing the window, cancelling or opening another recording stops the work and `skat-app` refuses stale results. `replay_comment_hindsight_and_review_equal_the_direct_skat_app_result` compares view, historical and hindsight comment and review with a direct `ReplayCoach` and checks that only the human's permitted table crosses the wire and that no historical or review comment uses concealed cards; `replay_work_can_be_cancelled_and_never_reaches_another_recording` covers cancel and replacement. `godot/tests/interaction.gd` `check_replay_coach` runs request, hindsight, cancel, review and moment navigation in German and English on Godot 4.4.1 (`scripts/godot-headless.sh`). Comments also show shared lessons with their evidence, comparison, considerations and basis; `replay_evidence.gd` checks a fixed supported lesson in German and English. Finished and cancelled reviews enter the shared learning history. Rendered evidence: [German](screenshots/pr-487/de.png), [English](screenshots/pr-487/en.png). The window also shows the situation card of the egui window from the `skat-app` `DecisionContext` (permitted snapshot only): facts, the hand with the chosen cards marked, the trick in progress and a collapsed history, below the comment and in every review moment. Estimated figures (per-option figures, reason figures, inferred expectations, sampled-draw count) appear in the comment details only behind the opt-in "Show figures" setting, which also refreshes an open window; `interaction.gd` `check_replay_coach` checks the card (DE/EN) and the figure formatting with and without the opt-in. |
| Club game entry (#795) | done | "Enter a game" opens a click screen (`godot/entry.gd`) on the `skat-app` entry (D-84): own ten cards, seat, bidding result or sequence, Hand or Skat and discard, announcement, Kontra/Re, then the tricks card by card. A refused click shows the entry message with the card names of the selected deck. Played cards and the "Change" buttons (hand, bidding, Skat, discard, game, Kontra/Re) open a correction (#829): later entries stay as far as they fit, otherwise the first that does not is named and can be re-entered, removed or dropped; `entry_corrections` corrects a card of a complete game in at most 4 clicks and compares the saved recording, `entry_hand_flags_and_kontra` covers hidden Schneider/Schwarz boxes and Kontra after a bidding result; "Rest unknown" reviews a partial entry, whose replay offers no practice deal. `godot/tests/interaction.gd` `entry_flow` (DE/EN) enters a complete Grand in at most 50 clicks, opens the review, saves and reopens it, enters a partial game and checks fit without scrolling at 1600 × 1000, 1280 × 820 at 150 % and 960 × 640; `GODOT_795_ONLY=1` runs it alone and `GODOT_795_SCREENSHOTS=DIR` captures the states. |
| Same-deal practice | done | The current deal or an opened recording can be practised and retried in isolation, then the unchanged series resumed. The finished attempt is compared read-only with the original without ranking. `same_deal_practice_parks_the_series_and_keeps_cards_private` and `recording_round_trip_exposes_only_the_human_historical_view` check isolation, permitted views and comparison against direct `skat-app`; `interaction.gd` exercises both languages on Godot 4.4.1. |
| Learning history, statistics, focused training | done | "Mein Skat" (`godot/progress.gd`, [game log](architecture.md#game-log-and-mein-skat-867), #867) shows progress from real games; `interaction.gd` `progress_flow` checks it and its layout in DE/EN. The history overview (`LearningHistory::summary`) and the counting-training window (`TrainingSession`) use `skat-app` through the adapter; training events go to the existing learning-history file, one attempt per presentation. `training_and_history_equal_the_direct_skat_app_result` compares views and summary with direct `skat-app`, checks that nothing beyond the training seat's view crosses the wire, that a refused command changes nothing and that the file reads back unchanged. `godot/tests/interaction.gd` `learning_flow` runs in German and English on Godot 4.4.1 (headless, `scripts/godot-headless.sh`). Catalogue training uses the same history and permitted-view positions; reserved validation is available below. Godot-only addition: a "Practise this theme" button on mapped review moments and debriefing decisions enters the catalogue session of `PracticeFamily::for_concept` exactly as the menu does (`moment_entry_equals_the_catalogue_session_and_leaks_nothing`; `interaction.gd` `check_moment_practice`, DE/EN; [German](screenshots/pr-514/de.png), [English](screenshots/pr-514/en.png)). A settled live Abstich or partner-overtaking question offers the matching family the same way (`interaction.gd` `check_live_practice`, DE/EN; [German](screenshots/pr-547/live-de.png), [English](screenshots/pr-547/live-en.png)). Godot-only: the optional [observation step](practice-catalogue.md#observation-step-534) after a mechanism or proven-void answer (`observation_step_hides_the_answer_and_persists_separately`; `interaction.gd` `learning_flow`, DE/EN; [German](screenshots/pr-534/observation-de.png), [English](screenshots/pr-534/observation-en.png), history row [German](screenshots/pr-534/history-de.png), [English](screenshots/pr-534/history-en.png));  Godot-only: after a settled live question and the named card, an optional comparison with the played trick (`adapter.live_compare()`, [live-abstich](live-abstich.md#looking-back-at-the-played-trick-558); `live_compare_is_the_session_view_offered_once_the_played_trick_is_complete`, `interaction.gd` `compare_flow`, DE/EN). |
| Reserved learner validation (#54) | done | The training window offers "Prepare learner validation" (deliberate entry, protocol and build shown, nothing reserved exposed before a session is chosen); `GRAND_COACH_VALIDATION=1` (the kit launcher) opens that confirmation directly. Initial and Delayed sessions run the four reserved tasks through the `skat-app` focus session. The learner form (prior exposure, own words, clarity, unclear, unexpected aid) travels as one `SubmitValidation`; the adapter stamps the submission time, refuses sessions and submissions without a cleanly read durable history, rolls the session and history back after a failed write and shows the stop text, and leaving an unsettled task records a stop. `validation_needs_a_clean_history_and_every_response_is_saved` (adapter) and `interaction.gd` `validation_flow` (German and English: entry, four tasks, report fields reset per task, unclear, delayed set, stop on return, file read-back) verify it; `scripts/validation54-kit.py` launches the Godot executable. The public-task demonstration preview of the egui gallery is not carried over. |
| Settings persistence | done | The language selector persists in `user://settings.cfg`; `godot/tests/interaction.gd` verifies both languages after recreating the scene. The optional Kontra/Re checkbox and both opponent levels persist in the same file and start a new series after confirmation; `interaction.gd` `settings_persistence` checks both values, all four levels, both seats and both languages on Godot 4.4.1. The open-display checkbox persists the same way and shows all hands and the Skat from the permitted open view; `interaction.gd` checks both values and languages. The counting-aid and quiz checkboxes persist in the same file (`[assist]`). Inventory of the egui settings menu and new-series dialog with the Godot counterpart: language (selector), card faces (`Deck`), coach level, warnings and figures, counting aid and quiz (checkboxes); learning focus (`CoachFocus`, `[coach] focus`, sent in `SetCoach`); experimental debriefing model (`DebriefModel`, `[coach] debrief_model`, `SkatApp.set_learned_debrief`, re-applied on every new session, stays off without a usable model); focused retrieval and its support level (`Retrieval`, `RetrievalLevel`, `[assist]`, sent in `SetAssist`); series length fixed/free and number of games 3–72 (`SeriesKind`, `SeriesGames`, `[game]`, new series after confirmation); seed (`Seed` field, shown with the developer option, not persisted, new series after confirmation; limited to 0 to 2^63−1 because GDScript integers are signed); developer option (`Developer`, `SeedStatus`, `[developer] enabled`; gates the research text described under Table layout); Kontra/Re, opponent mode, engine and levels as before. The egui "see all" toggle only hides the open display and is covered by the open-display checkbox. `interaction.gd` `more_settings` checks every new value after recreating the scene, the view values in `skat-app` and the texts in German and English. |
| Linux and Windows 11 export, launch smoke, performance | done | **Linux export and launch smoke verified; Windows export and launch smoke run in the native CI job.** `scripts/godot-export.sh` builds the release gdext library and exports Linux and Windows with pinned Godot 4.5.1 and its export templates (SHA-512 verified; no other network access). The exported binary runs headless with `-- --smoke` (`godot/smoke.gd`): one game is played through the legal actions of the adapter to its result, then exit 0; the script fails on a missing result, `SCRIPT ERROR` or non-zero exit. Cards and portraits are bundled in the pack. Proxy-host measurement (Linux 7.3 x86_64, 20 CPUs, headless without GPU, 67 MB binary): startup 453 ms to scene ready, 56 frames, frame mean 9.9 ms, p95 16.7 ms, max 148 ms. These numbers are **not** target-machine, GPU or Windows results and no performance budget is claimed. Windows CI proxy (run [46268270956](https://github.com/naturelle137/grand-coach/actions/runs/46268270956), `godot-export-Windows/smoke.txt`, commit `6e3285c`, MINGW64 10.0.26100, 4 CPUs, 93 MB release export, Godot 4.5.1, headless with no GPU): startup 307 ms, 83 frames, mean 9.69 ms, p95 13.63 ms, max 147.23 ms, game 718 ms. Linux rendered proxy: `scripts/godot-measure-rendered.sh` ran the same scripted game from the release export at commit `6e3285c` (SHA-256 `8e685c826b31b84a2d506a08e17b5338fa57916c08b2dbfafa3dff4603d7b64b`, 68 MB) on Linux 7.3.4, 20 CPUs, Xvfb 1152 × 648, Godot 4.5.1, Vulkan 1.4.354 Forward Mobile, Mesa lavapipe llvmpipe LLVM 22.1.8. Startup to scene ready was 35,318 ms; 51 process-frame deltas had mean 36.88 ms, p95 97.35 ms and max 150 ms; the game took 4,527 ms. The run was contended by concurrent builds and tests; Godot process deltas are not GPU timings. Both platforms are proxy measurements, not target-machine evidence ([#423](https://github.com/naturelle137/grand-coach/issues/423)); no budget is claimed. AccessKit remains open in the accessibility row. |

## Build and run

```sh
cargo build -p gui-godot            # target/debug/libgui_godot.so (gui_godot.dll)
godot --headless --editor --path godot --import --quit # register the extension on first use
godot --path godot                  # Godot 4.4+, from the repository root
cargo test -p gui-godot             # adapter contract tests, no Godot needed
godot --headless --path godot --script res://tests/interaction.gd # interaction smoke; a failed assert prints SCRIPT ERROR (exit code stays 0)
scripts/godot-headless.sh           # build, pinned checksum-verified Godot 4.4.1, DE/EN run; fails on SCRIPT ERROR (CI `portable`)
scripts/godot-export.sh [OUT_DIR]   # native Linux/Windows export + launch smoke (CI `portable`/`native`)
scripts/godot-measure-rendered.sh [OUT_DIR] # Linux export, Xvfb and lavapipe proxy timings
```

The `.gdextension` file loads the library from `target/`.
`scripts/godot-export.sh [OUT_DIR]` stages the project with the native release library
and bundled assets, exports Linux to `OUT_DIR/grand-coach.x86_64` or Windows to
`OUT_DIR/grand-coach.exe` (default `target/godot-export`), runs the launch smoke
and writes `smoke.txt` (proxy-host numbers). Windows CI retains the package and
smoke evidence as an artifact. It downloads the pinned, checksum-verified editor
and templates (set `GODOT_CACHE` to reuse them). The package pipeline
(`scripts/package.py`, `docs/packaging.md`) builds the same export as the
default portable package. M9 is complete; the screen-reader row stays `limited`
as recorded above.

The Fluent bridge's unit tests cover both languages, multiline numeric
selectors, invalid arguments and missing variables. The bilingual interaction
script exercises the same selectors through the actual GDExtension, then
plays both series. This ran on Godot 4.7.2 with the 4.4 extension API and
X11/Compatibility rendering at 1440 × 1000. This is
translation and basic-play evidence only; it does not establish full parity,
AccessKit behaviour or Windows packaging.
