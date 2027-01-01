// SPDX-License-Identifier: EUPL-1.2

//! Contract tests of the Godot adapter: no layout, no Godot runtime.

use std::time::{Duration, Instant};

use gui_godot::adapter::{Adapter, AdapterError};
use skat_app::{
    AppError, AppEvent, AssistSettings, CoachEvent, CoachLevel, CoachSettings, Command,
    CountingState, Level, OpponentEngine, Opponents, SeriesLength, Session, SessionConfig,
    TableDisplay, TableView,
};

fn config(seed: u64) -> SessionConfig {
    SessionConfig {
        seed,
        series: SeriesLength::Fixed(2),
        kontra_re: false,
        opponents: Opponents::Levels([Level::Easy, Level::Easy]),
        ..SessionConfig::default()
    }
}

fn json(config: &SessionConfig) -> String {
    serde_json::to_string(config).unwrap()
}

fn view(adapter: &Adapter) -> TableView {
    serde_json::from_str(&adapter.view_json()).unwrap()
}

fn command(command: Command) -> String {
    serde_json::to_string(&command).unwrap()
}

/// Waits (bounded) for the worker and applies its result.
fn finish_opponent(adapter: &mut Adapter) -> Option<String> {
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end {
        if let Some(events) = adapter.poll_opponent().unwrap() {
            return Some(events);
        }
        if !adapter.busy() {
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("opponent did not finish");
}

/// Plays the whole series through the adapter: first legal action each time.
fn play_adapter(seed: u64) -> TableView {
    let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
    loop {
        let v = view(&adapter);
        if v.series_finished {
            return v;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            assert!(!adapter.start_opponent(), "one computation at a time");
            finish_opponent(&mut adapter).expect("move applied");
        } else if let Some(&action) = v.legal_actions.first() {
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        } else {
            adapter.execute_json(&command(Command::NextGame)).unwrap();
        }
    }
}

fn play_direct(seed: u64) -> TableView {
    let mut session = Session::new(config(seed));
    while !session.view().series_finished {
        session.run_opponents();
        let next = match session.view().legal_actions.first() {
            Some(&a) => Command::Act(a),
            None => Command::NextGame,
        };
        session.execute(next).unwrap();
    }
    session.view()
}

#[test]
fn adapter_matches_direct_session_and_is_deterministic() {
    let first = play_adapter(11);
    assert_eq!(first, play_adapter(11));
    assert_eq!(first, play_direct(11));
    assert_ne!(first.sheet, play_adapter(12).sheet);
}

#[test]
fn sheet_and_series_result_cross_the_wire_like_the_egui_view_model() {
    let direct = play_direct(11);
    let wire = serde_json::to_value(play_adapter(11)).unwrap();
    assert_eq!(wire["sheet"], serde_json::to_value(&direct.sheet).unwrap());
    assert_eq!(
        wire["series_result"],
        serde_json::to_value(direct.series_result.as_ref().unwrap()).unwrap()
    );
    assert_eq!(direct.series_result, Some(direct.sheet.result()));
    assert_eq!(direct.sheet.records.len(), 2);
    let totals = direct.sheet.totals();
    assert!(
        direct
            .players
            .iter()
            .all(|p| p.total == totals[p.player.index()])
    );
}

#[test]
fn cast_resolves_to_catalogue_keys_like_the_egui_view_model() {
    let adapter = Adapter::new(&json(&config(11))).unwrap();
    let keys: Vec<String> = serde_json::from_str(&Adapter::figure_keys_json()).unwrap();
    assert_eq!(keys.len(), skat_app::FIGURES.len());
    let cast = view(&adapter).cast;
    let wire: serde_json::Value = serde_json::from_str(&adapter.view_json()).unwrap();
    for (pool, name) in [
        (skat_app::FigurePool::German, "german"),
        (skat_app::FigurePool::English, "english"),
    ] {
        for seat in 0..2 {
            let id = wire["cast"][name][seat].as_u64().unwrap() as usize;
            assert_eq!(keys[id], cast.pool(pool)[seat].key());
        }
    }
}

#[test]
fn view_is_the_permitted_view_only() {
    let adapter = Adapter::new(&json(&config(3))).unwrap();
    let v = view(&adapter);
    assert_eq!(v.hand.len(), 10);
    assert!(
        v.open_cards.is_none(),
        "closed table hides every other card"
    );
    assert!(!adapter.view_json().contains("open_cards\":{"));
    let open = SessionConfig {
        display: TableDisplay::Open,
        ..config(3)
    };
    assert!(
        view(&Adapter::new(&json(&open)).unwrap())
            .open_cards
            .is_some()
    );
}

#[test]
fn errors_are_structured_and_leave_the_session_unchanged() {
    let mut adapter = Adapter::new(&json(&config(5))).unwrap();
    let before = adapter.view_json();
    let err = adapter.execute_json("{not json").unwrap_err();
    assert!(matches!(err, AdapterError::Invalid(_)));
    assert!(err.to_json().starts_with(r#"{"error":{"Invalid""#));
    let err = adapter
        .execute_json(&command(Command::NextGame))
        .unwrap_err();
    assert_eq!(err, AdapterError::App(AppError::GameInProgress));
    assert_eq!(err.to_json(), r#"{"error":{"App":"GameInProgress"}}"#);
    assert_eq!(adapter.view_json(), before);
    assert!(matches!(
        Adapter::new("{}").err(),
        Some(AdapterError::Invalid(_))
    ));
}

/// Drives the adapter until an opponent is to move.
fn to_opponent_turn(adapter: &mut Adapter) {
    for _ in 0..100 {
        let v = view(adapter);
        if v.opponent_to_move {
            return;
        }
        let action = *v.legal_actions.first().expect("human acts");
        adapter
            .execute_json(&command(Command::Act(action)))
            .unwrap();
    }
    panic!("no opponent turn reached");
}

/// On a slow device the opponents plan with fewer samples (D-87): the move is
/// the one of the capped job, also in a series started later.
#[test]
fn limited_planning_reaches_the_opponents_and_survives_a_restart() {
    let mut adapter = Adapter::new(&json(&config(21))).unwrap();
    adapter.limit_opponent_planning(1);
    adapter.restart(&json(&config(22))).unwrap();
    to_opponent_turn(&mut adapter);
    let mut session = Session::new(config(22));
    while !session.view().opponent_to_move {
        let action = session.view().legal_actions[0];
        session.execute(Command::Act(action)).unwrap();
    }
    let mut job = session.opponent_job().unwrap();
    job.limit_plan(1);
    session.finish_opponent(job.run(None)).unwrap();
    assert!(adapter.start_opponent());
    finish_opponent(&mut adapter).unwrap();
    assert_eq!(view(&adapter), session.view());
}

#[test]
fn restart_discards_a_running_computation() {
    let mut adapter = Adapter::new(&json(&config(21))).unwrap();
    to_opponent_turn(&mut adapter);
    assert!(adapter.start_opponent());
    adapter.restart(&json(&config(22))).unwrap();
    assert_eq!(adapter.generation(), 1);
    assert!(!adapter.busy());
    let fresh = view(&adapter);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(
        adapter.poll_opponent().unwrap(),
        None,
        "stale result dropped"
    );
    assert_eq!(view(&adapter), fresh, "new session untouched");
    // The new session works normally afterwards.
    to_opponent_turn(&mut adapter);
    assert!(adapter.start_opponent());
    assert!(finish_opponent(&mut adapter).is_some());
}

#[test]
fn rejected_restart_keeps_the_old_session() {
    let mut adapter = Adapter::new(&json(&config(31))).unwrap();
    let before = adapter.view_json();
    assert!(adapter.restart("[]").is_err());
    assert_eq!(adapter.generation(), 0);
    assert_eq!(adapter.view_json(), before);
}

#[test]
fn human_move_makes_pending_result_stale() {
    let mut adapter = Adapter::new(&json(&config(41))).unwrap();
    to_opponent_turn(&mut adapter);
    assert!(adapter.start_opponent());
    let events = finish_opponent(&mut adapter);
    assert!(events.is_some());
    // Nothing pending: polling again changes nothing.
    assert_eq!(adapter.poll_opponent().unwrap(), None);
}

#[test]
fn dropping_a_busy_adapter_is_safe() {
    let mut adapter = Adapter::new(&json(&config(51))).unwrap();
    to_opponent_turn(&mut adapter);
    assert!(adapter.start_opponent());
    drop(adapter);
}

/// Issue #444: the Reizen, Skat, Drücken and Ansage phases, driven the way
/// GDScript does it: raw JSON of a legal action wrapped as `{"Act": ...}`.
mod declarer_flow {
    use super::*;
    use serde_json::{Value, json};
    use skat_app::{Action, Announcement, Card, CardSet, GameType, Phase};

    /// An action that is not legal in `legal` (an action of another phase).
    fn illegal_for(legal: &[Action]) -> Action {
        [
            Action::Hold,
            Action::Pass,
            Action::Bid(18),
            Action::Hand,
            Action::TakeSkat,
            Action::Discard(CardSet::EMPTY),
            Action::Announce(Announcement::plain(GameType::Grand)),
            Action::Play(Card::from_index(0).unwrap()),
        ]
        .into_iter()
        .find(|a| !legal.contains(a))
        .expect("some action is illegal")
    }

    /// Highest bid, else Hold, else the last action (Pass).
    fn bid_to_win(actions: &[Action]) -> usize {
        let bid = actions
            .iter()
            .rposition(|a| matches!(a, Action::Bid(_) | Action::Hold));
        bid.unwrap_or(actions.len() - 1)
    }

    fn raw_actions(adapter: &Adapter) -> Vec<Value> {
        let view: Value = serde_json::from_str(&adapter.view_json()).unwrap();
        view["legal_actions"].as_array().unwrap().clone()
    }

    fn act_raw(adapter: &mut Adapter, action: &Value) -> Result<String, AdapterError> {
        adapter.execute_json(&json!({ "Act": action }).to_string())
    }

    /// Every phase rejects an illegal action with a structured error and
    /// leaves the session unchanged.
    fn assert_rejects(adapter: &mut Adapter) {
        let v = view(adapter);
        let bad = illegal_for(&v.legal_actions);
        let before = adapter.view_json();
        let err = adapter
            .execute_json(&command(Command::Act(bad)))
            .unwrap_err();
        assert!(
            matches!(err, AdapterError::App(AppError::Rule(_))),
            "{:?} in {:?}: {err:?}",
            bad,
            v.phase
        );
        assert!(err.to_json().starts_with(r#"{"error":{"App":{"Rule""#));
        assert_eq!(adapter.view_json(), before);
    }

    #[test]
    fn every_declarer_phase_converts_commands_and_rejects_illegal_ones() {
        let mut seen = std::collections::BTreeSet::new();
        let (mut took_skat, mut hand, mut ouvert) = (false, false, false);
        for seed in 1..200 {
            let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
            for _ in 0..12 {
                let v = view(&adapter);
                if v.series_finished || v.phase == Phase::Spiel {
                    break;
                }
                if v.opponent_to_move {
                    adapter.start_opponent();
                    finish_opponent(&mut adapter);
                    continue;
                }
                if v.legal_actions.is_empty() {
                    adapter.execute_json(&command(Command::NextGame)).unwrap();
                    continue;
                }
                seen.insert(format!("{:?}", v.phase));
                assert_rejects(&mut adapter);
                let raw = raw_actions(&adapter);
                assert_eq!(raw.len(), v.legal_actions.len());
                let pick = match v.phase {
                    Phase::Reizen => bid_to_win(&v.legal_actions),
                    Phase::SkatAufnahme => {
                        // Alternate Hand and Skat pickup over the seeds.
                        let want = if seed % 2 == 0 {
                            Action::Hand
                        } else {
                            Action::TakeSkat
                        };
                        let i = v.legal_actions.iter().position(|a| *a == want);
                        hand |= i.is_some() && want == Action::Hand;
                        took_skat |= i.is_some() && want == Action::TakeSkat;
                        i.unwrap_or(0)
                    }
                    Phase::Ansage => {
                        let i = v
                            .legal_actions
                            .iter()
                            .position(|a| matches!(a, Action::Announce(x) if x.ouvert));
                        ouvert |= i.is_some();
                        i.unwrap_or(0)
                    }
                    _ => 0,
                };
                act_raw(&mut adapter, &raw[pick]).unwrap();
            }
        }
        for phase in ["Reizen", "SkatAufnahme", "Druecken", "Ansage"] {
            assert!(seen.contains(phase), "{phase} not reached: {seen:?}");
        }
        assert!(took_skat && hand && ouvert, "{took_skat} {hand} {ouvert}");
    }

    #[test]
    fn discard_masks_in_the_view_are_exactly_two_held_cards() {
        for seed in 1..200 {
            let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
            for _ in 0..400 {
                let v = view(&adapter);
                if v.series_finished || v.phase == Phase::Spiel {
                    break;
                }
                if v.opponent_to_move {
                    adapter.start_opponent();
                    finish_opponent(&mut adapter);
                    continue;
                }
                if v.phase == Phase::Druecken {
                    assert_eq!(v.hand.len(), 12);
                    for a in &v.legal_actions {
                        let Action::Discard(set) = a else {
                            panic!("only Discard in Drücken: {a:?}")
                        };
                        assert_eq!(set.iter().count(), 2);
                        assert!(set.iter().all(|c| v.hand.contains(&c)));
                    }
                    return;
                }
                let cmd = if v.legal_actions.is_empty() {
                    Command::NextGame
                } else if v.phase == Phase::Reizen {
                    Command::Act(v.legal_actions[bid_to_win(&v.legal_actions)])
                } else if v.phase == Phase::SkatAufnahme {
                    Command::Act(Action::TakeSkat)
                } else {
                    Command::Act(v.legal_actions[0])
                };
                adapter.execute_json(&command(cmd)).unwrap();
            }
        }
        panic!("no Drücken phase reached");
    }
}

#[test]
fn engine_selection_travels_over_the_wire_and_classic_is_omitted() {
    assert!(!json(&config(3)).contains("engine"));
    for engine in [
        OpponentEngine::Neural,
        OpponentEngine::PrePlay,
        OpponentEngine::Hybrid,
    ] {
        let selected = SessionConfig {
            engine,
            ..config(3)
        };
        let text = json(&selected);
        assert!(text.contains(&format!("\"engine\":\"{engine:?}\"")));
        // Missing models fall back to Classic; the session must start either way.
        let adapter = Adapter::new(&text).unwrap();
        assert_eq!(view(&adapter).hand.len(), 10);
    }
}

/// Plays (first legal action) until a counting question is pending.
fn until_question(adapter: &mut Adapter) -> TableView {
    for _ in 0..2000 {
        let v = view(adapter);
        if v.assist.quiz.question.is_some() {
            return v;
        }
        if v.series_finished {
            break;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(adapter).expect("move applied");
        } else if let Some(&action) = v.legal_actions.first() {
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        } else {
            adapter.execute_json(&command(Command::NextGame)).unwrap();
        }
    }
    panic!("no question was asked");
}

fn assist_on(adapter: &mut Adapter) {
    let settings = AssistSettings {
        counting_aid: true,
        quiz: true,
        ..AssistSettings::default()
    };
    adapter
        .execute_json(&command(Command::SetAssist(settings)))
        .unwrap();
}

fn temp_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("gui-godot-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("learning-history.json")
}

/// Plays one game of `adapter` to the end: passes in the bidding, then the
/// first legal card.
fn play_one_game(adapter: &mut Adapter) {
    loop {
        let v = view(adapter);
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(adapter).expect("move applied");
        } else if let Some(&first) = v.legal_actions.first() {
            let action = if v.legal_actions.contains(&skat_app::Action::Pass) {
                skat_app::Action::Pass
            } else {
                first
            };
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        } else {
            return;
        }
    }
}

fn logged(adapter: &Adapter) -> u64 {
    let value: serde_json::Value = serde_json::from_str(&adapter.progress_json()).unwrap();
    value["progress"]["now"]["games"].as_u64().unwrap()
}

/// The game log (#867): written after every game beside the history, read
/// again after a restart, deleted on request, and a damaged file is kept.
#[test]
fn finished_games_are_logged_kept_and_deleted() {
    let path = temp_file("game-log");
    let games = path.with_extension("games.json");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    assert_eq!(logged(&adapter), 0);
    play_one_game(&mut adapter);
    assert_eq!(logged(&adapter), 1);
    assert_eq!(
        skat_app::GameLog::open_local(&games).unwrap().games().len(),
        1
    );
    adapter.execute_json(&command(Command::NextGame)).unwrap();
    play_one_game(&mut adapter);
    drop(adapter);

    let mut adapter = Adapter::new(&json(&config(4))).unwrap();
    adapter.use_learning_file(path.clone());
    assert_eq!(logged(&adapter), 2);
    // A second window reads but neither saves nor deletes.
    let mut second = Adapter::new(&json(&config(5))).unwrap();
    second.use_learning_file(path.clone());
    assert!(second.forget_progress().is_err());
    drop(second);
    assert!(games.exists());

    // Deleting with a finished game on the table: it stays deleted.
    play_one_game(&mut adapter);
    assert_eq!(logged(&adapter), 3);
    adapter.forget_progress().unwrap();
    assert_eq!(logged(&adapter), 0);
    assert!(!games.exists());
    assert_eq!(adapter.learning_events(), 0);
    adapter.start_coach();
    while adapter.coach_busy() {
        let _ = adapter.poll_coach().unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(logged(&adapter), 0);
    // The next game counts again.
    adapter.execute_json(&command(Command::NextGame)).unwrap();
    play_one_game(&mut adapter);
    assert_eq!(logged(&adapter), 1);
    drop(adapter);

    std::fs::write(&games, "not json").unwrap();
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    play_one_game(&mut adapter);
    let value: serde_json::Value = serde_json::from_str(&adapter.progress_json()).unwrap();
    assert_eq!(value["damaged"], true);
    assert_eq!(std::fs::read_to_string(&games).unwrap(), "not json");
    adapter.forget_progress().unwrap();
    assert!(!games.exists());
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

/// A finished game deleted with "Meine Daten löschen" (#867) stays deleted
/// when the running series is continued (#868).
#[test]
fn a_continued_series_does_not_bring_back_deleted_games() {
    let path = temp_file("game-log-resume");
    let series = path.with_file_name("running-series.json");
    let open = || {
        let mut adapter = Adapter::new(&json(&config(3))).unwrap();
        adapter.use_learning_file(path.clone());
        let found = adapter.use_series_file(series.clone());
        (adapter, found)
    };
    let resume = |adapter: &mut Adapter| {
        adapter.resume_series().unwrap();
        // As the frontend does after resuming.
        adapter
            .execute_json(&command(Command::SetCoach(CoachSettings::default())))
            .unwrap();
        adapter.start_coach();
        while adapter.coach_busy() {
            let _ = adapter.poll_coach().unwrap();
            std::thread::sleep(Duration::from_millis(1));
        }
    };

    let (mut adapter, _) = open();
    play_one_game(&mut adapter);
    assert_eq!(logged(&adapter), 1);
    drop(adapter);
    // Kept data: the continued game stays logged once.
    let (mut adapter, found) = open();
    assert!(found.contains("offer"), "{found}");
    resume(&mut adapter);
    assert_eq!(logged(&adapter), 1);
    adapter.forget_progress().unwrap();
    drop(adapter);

    let (mut adapter, found) = open();
    assert!(found.contains("offer"), "{found}");
    resume(&mut adapter);
    assert_eq!(logged(&adapter), 0);
    assert_eq!(adapter.learning_events(), 0);
    // The next game counts again.
    adapter.execute_json(&command(Command::NextGame)).unwrap();
    play_one_game(&mut adapter);
    assert_eq!(logged(&adapter), 1);
    drop(adapter);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn counting_aid_and_quiz_show_only_the_permitted_view() {
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    assert_eq!(view(&adapter).assist.counting, CountingState::Off);
    assist_on(&mut adapter);
    // The wire form equals the permitted view of a direct session.
    let mut direct = Session::new(config(3));
    direct
        .execute(Command::SetAssist(view(&adapter).assist.settings))
        .unwrap();
    assert_eq!(view(&adapter).assist, direct.view().assist);
    assert!(matches!(
        view(&adapter).assist.counting,
        CountingState::Shown(_)
    ));
    let asked = until_question(&mut adapter);
    // The question holds the decision and withholds aid and help, so the
    // answer cannot be read from the view.
    assert_eq!(asked.assist.counting, CountingState::Withheld);
    assert!(asked.assist.quiz.help.is_none());
    let wire = serde_json::to_value(&asked.assist).unwrap();
    assert_eq!(wire["quiz"]["help"], serde_json::Value::Null);
    assert_eq!(wire["counting"], serde_json::json!("Withheld"));
    // No hidden card enters the aid's JSON: the played cards are tricks.
    adapter
        .execute_json(&command(Command::RestoreQuizHelp))
        .unwrap();
    let helped = view(&adapter);
    assert!(helped.assist.quiz.help.is_some());
    assert!(matches!(helped.assist.counting, CountingState::Shown(_)));
    // Game actions stay rejected while the question is pending.
    let act = Command::Act(helped.legal_actions[0]);
    assert!(matches!(
        adapter.execute_json(&command(act)),
        Err(AdapterError::App(AppError::QuestionPending))
    ));
}

#[test]
fn quiz_events_reach_the_persistent_learning_history() {
    let path = temp_file("quiz");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    assist_on(&mut adapter);
    until_question(&mut adapter);
    let asked = adapter.learning_events();
    adapter.execute_json(&command(Command::SkipQuiz)).unwrap();
    assert!(adapter.learning_events() > asked, "skip is recorded");
    assert!(path.exists(), "history file written");
    let expected = skat_app::LearningHistory::open_local(&path)
        .unwrap()
        .summary();
    let summary: skat_app::LearningSummary =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary, expected);
    assert_eq!(summary.totals.skips, 1);
    drop(adapter);
    let mut reopened = Adapter::new(&json(&config(3))).unwrap();
    reopened.use_learning_file(path.clone());
    assert_eq!(reopened.learning_events(), asked + 1);
    // An answer is recorded too.
    let mut adapter = reopened;
    assist_on(&mut adapter);
    until_question(&mut adapter);
    let before = adapter.learning_events();
    adapter
        .execute_json(&command(Command::AnswerQuiz(1)))
        .unwrap();
    assert!(adapter.learning_events() > before, "answer is recorded");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn a_second_instance_reads_but_never_saves_the_learning_history() {
    let path = temp_file("locked");
    let lock = path.with_file_name("learning-history.json.lock");
    // A stale lock file without a holder does not block.
    std::fs::write(&lock, "").unwrap();
    let mut first = Adapter::new(&json(&config(3))).unwrap();
    first.use_learning_file(path.clone());
    assert!(!first.learning_locked());
    assist_on(&mut first);
    until_question(&mut first);
    first.execute_json(&command(Command::SkipQuiz)).unwrap();
    let saved = std::fs::read(&path).unwrap();

    let mut second = Adapter::new(&json(&config(3))).unwrap();
    second.use_learning_file(path.clone());
    assert!(second.learning_locked());
    assert_eq!(
        second.learning_summary_json(),
        first.learning_summary_json()
    );
    assist_on(&mut second);
    until_question(&mut second);
    let before = second.learning_events();
    second.execute_json(&command(Command::SkipQuiz)).unwrap();
    assert!(second.learning_events() > before, "kept in memory");
    second.start_focus(r#""SideCardVulnerability""#).unwrap();
    second.focus_command_json(r#""Skip""#).unwrap();
    assert!(second.start_validation(r#""Initial""#).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), saved);

    // A restart keeps the holder's lock and cannot steal it.
    first.restart(&json(&config(4))).unwrap();
    first.use_learning_file(path.clone());
    second.use_learning_file(path.clone());
    assert!(!first.learning_locked() && second.learning_locked());

    drop(first);
    second.use_learning_file(path.clone());
    assert!(!second.learning_locked());
    second.start_focus(r#""SideCardVulnerability""#).unwrap();
    assert_ne!(std::fs::read(&path).unwrap(), saved);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn damaged_learning_file_is_left_unchanged() {
    let path = temp_file("damaged");
    std::fs::write(&path, "not json").unwrap();
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    assist_on(&mut adapter);
    until_question(&mut adapter);
    adapter.execute_json(&command(Command::SkipQuiz)).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "not json");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn validation_needs_a_clean_history_and_every_response_is_saved() {
    use skat_app::LearningHistory;
    // No history file or a damaged one: refused, nothing shown, nothing written.
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    assert!(adapter.start_validation(r#""Initial""#).is_err());
    assert!(adapter.focus_view_json().is_none());
    let damaged = temp_file("validation-damaged");
    std::fs::write(&damaged, "not json").unwrap();
    adapter.use_learning_file(damaged.clone());
    assert!(adapter.start_validation(r#""Initial""#).is_err());
    assert!(adapter.focus_view_json().is_none());
    assert_eq!(std::fs::read_to_string(&damaged).unwrap(), "not json");
    std::fs::remove_dir_all(damaged.parent().unwrap()).unwrap();
    assert!(adapter.start_validation("\"Other\"").is_err());

    let path = temp_file("validation");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    adapter.start_validation(r#""Initial""#).unwrap();
    // The presentation is on disk before the position is shown, with the build.
    let history = LearningHistory::open_local(&path).unwrap();
    let entries = history.focus_entries();
    assert_eq!(entries.len(), 1);
    let evidence = entries[0].validation.as_ref().unwrap();
    assert_eq!(evidence.build, Adapter::build_commit());
    assert!(evidence.submitted_at.is_none());
    let view: serde_json::Value =
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
    assert_eq!(view["number"], 1);
    assert_eq!(view["entry"]["validation"]["set"], "Initial");

    let submit = |response: &str, exposure: &str| {
        format!(
            r#"{{"SubmitValidation":{{"response":{response},"exposure":"{exposure}","own_words":"mine","clarity":"clear"}}}}"#
        )
    };
    adapter
        .focus_command_json(&submit(r#""Unclear""#, "None"))
        .unwrap();
    let stored = LearningHistory::open_local(&path).unwrap();
    let last = stored.focus_entries().last().unwrap();
    let evidence = last.validation.as_ref().unwrap();
    assert!(evidence.submitted_at.is_some());
    assert_eq!(evidence.own_words, "mine");
    assert_eq!(evidence.clarity, "clear");
    assert_eq!(format!("{:?}", evidence.prior_exposure), "None");
    // A malformed submission changes nothing.
    assert!(
        adapter
            .focus_command_json(r#"{"SubmitValidation":{}}"#)
            .is_err()
    );
    adapter.focus_command_json(r#""Next""#).unwrap();
    let view: serde_json::Value =
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
    assert_eq!(view["number"], 2);
    // An unsettled task is stopped, never answered.
    adapter
        .focus_command_json(&submit(r#""Stop""#, "Unknown"))
        .unwrap();
    let stored = LearningHistory::open_local(&path).unwrap();
    assert!(matches!(
        stored.focus_entries().last().unwrap().action,
        skat_app::FocusAction::Stopped
    ));
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

fn coach(level: CoachLevel, warnings: bool) -> Command {
    Command::SetCoach(CoachSettings {
        level,
        warnings,
        ..CoachSettings::default()
    })
}

/// Waits (bounded) for the coach worker and applies its result.
fn finish_coach(adapter: &mut Adapter) -> Vec<AppEvent> {
    let end = Instant::now() + Duration::from_secs(120);
    while Instant::now() < end {
        if let Some(events) = adapter.poll_coach().unwrap() {
            return serde_json::from_str(&events).unwrap();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("coach did not finish");
}

/// Adapter and direct session in lockstep up to a human card decision with a
/// weak option; returns both and that option, warnings switched on.
fn weak_position() -> (Adapter, Session, skat_app::Action) {
    for seed in 0..60 {
        let cfg = config(seed);
        let mut adapter = Adapter::new(&json(&cfg)).unwrap();
        let mut direct = Session::new(cfg);
        loop {
            let v = view(&adapter);
            if v.series_finished || v.can_next_game {
                break;
            }
            if v.opponent_to_move {
                assert!(adapter.start_opponent());
                finish_opponent(&mut adapter).expect("move applied");
                direct.run_opponents();
                continue;
            }
            let late = v.tricks_played >= 5 && v.legal_actions.len() >= 2;
            if late {
                direct.execute(coach(CoachLevel::Off, true)).unwrap();
                let result = direct
                    .coach_job()
                    .expect("warnings need analysis")
                    .run(None);
                let weak = result.explanation().and_then(|e| {
                    e.options
                        .iter()
                        .find(|o| o.judgement == skat_app::coach_model::Judgement::Weak)
                        .map(|o| o.action)
                });
                if let Some(weak) = weak {
                    direct.finish_coach(result).unwrap();
                    adapter
                        .execute_json(&command(coach(CoachLevel::Off, true)))
                        .unwrap();
                    return (adapter, direct, weak);
                }
                direct.execute(coach(CoachLevel::Off, false)).unwrap();
            }
            let action = v.legal_actions[0];
            direct.execute(Command::Act(action)).unwrap();
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        }
    }
    panic!("no weak option found");
}

/// Holds a weak action with its warning; returns the state before the move.
fn warned(adapter: &mut Adapter, weak: skat_app::Action) -> TableView {
    let before = view(adapter);
    let events: Vec<AppEvent> =
        serde_json::from_str(&adapter.execute_json(&command(Command::Act(weak))).unwrap()).unwrap();
    // The action is held until the worker finished its analysis.
    assert_eq!(
        events,
        vec![AppEvent::Coach(CoachEvent::Checking { action: weak })]
    );
    assert!(adapter.start_coach());
    assert!(!adapter.start_coach(), "one analysis at a time");
    assert_eq!(
        finish_coach(adapter),
        vec![AppEvent::Coach(CoachEvent::Warned { action: weak })]
    );
    before
}

#[test]
fn coach_settings_travel_and_the_warning_shows_only_the_permitted_view() {
    let (mut adapter, mut direct, weak) = weak_position();
    assert_eq!(
        view(&adapter).coach.settings,
        CoachSettings {
            level: CoachLevel::Off,
            warnings: true,
            ..CoachSettings::default()
        }
    );
    let before = warned(&mut adapter, weak);
    direct.execute(Command::Act(weak)).unwrap();
    // The warning is what skat-app shows the human: no other cards, and no
    // name of a better option.
    let held = view(&adapter);
    // Both sides through JSON: an estimate can lose its last bit there.
    let direct_json = serde_json::to_string(&direct.view()).unwrap();
    assert_eq!(held, serde_json::from_str(&direct_json).unwrap());
    assert!(held.open_cards.is_none());
    assert_eq!(held.hand, before.hand);
    assert_eq!(held.current_trick, before.current_trick);
    // Another action waits for the answer; reconsider leaves the game as it was.
    assert_eq!(
        adapter.execute_json(&command(Command::Act(before.legal_actions[0]))),
        Err(AdapterError::App(AppError::ActionPending))
    );
    adapter.execute_json(&command(Command::Reconsider)).unwrap();
    let after = view(&adapter);
    assert!(after.coach.pending.is_none());
    assert_eq!(after.hand, before.hand);
    assert_eq!(after.legal_actions, before.legal_actions);
}

#[test]
fn proceed_plays_the_held_action_once() {
    let (mut adapter, _direct, weak) = weak_position();
    let before = warned(&mut adapter, weak);
    adapter
        .execute_json(&command(Command::ProceedAnyway))
        .unwrap();
    let after = view(&adapter);
    assert!(after.coach.pending.is_none());
    assert_eq!(after.hand.len(), before.hand.len() - 1);
    assert_eq!(
        adapter.execute_json(&command(Command::ProceedAnyway)),
        Err(AdapterError::App(AppError::NothingPending))
    );
}

#[test]
fn a_restart_discards_a_running_coach_analysis() {
    let (mut adapter, _direct, weak) = weak_position();
    adapter.execute_json(&command(Command::Act(weak))).unwrap();
    assert!(adapter.start_coach());
    adapter.restart(&json(&config(3))).unwrap();
    assert!(!adapter.coach_busy());
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(adapter.poll_coach(), Ok(None));
}

#[test]
fn same_deal_practice_parks_the_series_and_keeps_cards_private() {
    let mut adapter = Adapter::new(&json(&config(31))).unwrap();
    let original = view(&adapter);
    adapter.practice().unwrap();
    let first = view(&adapter);
    assert!(first.practice);
    assert_eq!(first.hand, original.hand);
    assert!(first.open_cards.is_none());
    adapter.practice().unwrap();
    let retry = view(&adapter);
    assert_eq!(retry.hand, first.hand);
    assert!(retry.open_cards.is_none());
    adapter.return_to_series();
    assert_eq!(view(&adapter), original);

    let mut open_config = config(31);
    open_config.display = TableDisplay::Open;
    let mut open = Adapter::new(&json(&open_config)).unwrap();
    let deal = view(&open)
        .open_cards
        .expect("open display reveals the deal");
    open.practice().unwrap();
    assert_eq!(view(&open).open_cards, Some(deal.clone()));
    open.practice().unwrap();
    assert_eq!(view(&open).open_cards, Some(deal));
}

#[test]
fn recording_round_trip_exposes_only_the_human_historical_view() {
    let mut adapter = Adapter::new(&json(&config(11))).unwrap();
    loop {
        let v = view(&adapter);
        if v.can_next_game || v.series_finished {
            break;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(&mut adapter).unwrap();
        } else if let Some(&action) = v.legal_actions.first() {
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        } else {
            panic!("game stalled");
        }
    }
    let path = std::env::temp_dir().join(format!(
        "grand-coach-godot-replay-{}.json",
        std::process::id()
    ));
    adapter.save_recording(&path).unwrap();
    assert!(adapter.save_recording(&path).is_err());
    let recording = skat_app::GameRecording::open_local(&path).unwrap();
    adapter.open_recording(&path).unwrap();
    for index in 0..=recording.actions.len() {
        let wire: serde_json::Value =
            serde_json::from_str(&adapter.replay_json(index).unwrap()).unwrap();
        let state = recording.reconstruct_privileged(index).unwrap().state;
        let expected = &state.seats[skat_app::PlayerId::HUMAN
            .seat(recording.context.dealer)
            .index()];
        assert_eq!(wire["view"], serde_json::to_value(expected).unwrap());
        assert_eq!(
            wire["hand"],
            serde_json::to_value(expected.hand.iter().collect::<Vec<_>>()).unwrap()
        );
        assert!(wire.get("deal").is_none() && wire.get("state").is_none());
    }
    assert!(adapter.replay_json(recording.actions.len() + 1).is_err());
    adapter.restart(&json(&config(31))).unwrap();
    let parked = view(&adapter);
    let direct_live = Session::new(config(31));
    let mut direct = direct_live.start_practice(&recording).unwrap();
    adapter.practice_replay().unwrap();
    assert!(adapter.comparison_json().is_none());
    assert!(adapter.save_recording(&path).is_err());
    loop {
        let v = view(&adapter);
        if direct.finished_practice_privileged().is_some() {
            break;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(&mut adapter).unwrap();
            direct.run_opponents();
        } else {
            let action = *v.legal_actions.last().expect("practice action");
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
            direct.execute(Command::Act(action)).unwrap();
        }
    }
    let comparison = skat_app::PracticeComparison::new(
        &recording,
        &direct.finished_practice_privileged().unwrap(),
    )
    .unwrap();
    let expected: Vec<_> = comparison
        .rows
        .iter()
        .map(|row| match row {
            skat_app::ComparisonRow::Identical { count } => serde_json::json!({"count": count}),
            skat_app::ComparisonRow::Diverged {
                ordinal,
                original,
                attempt,
            } => serde_json::json!({"ordinal": ordinal, "original": original, "attempt": attempt}),
        })
        .collect();
    let actual: serde_json::Value =
        serde_json::from_str(&adapter.comparison_json().unwrap()).unwrap();
    assert_eq!(actual, serde_json::to_value(expected).unwrap());
    assert!(comparison.diverged() > 0);
    assert!(adapter.save_recording(&path).is_err());
    adapter.return_to_series();
    assert_eq!(view(&adapter), parked);
    assert!(adapter.comparison_json().is_none());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn training_and_history_equal_the_direct_skat_app_result() {
    use skat_app::{
        AssistanceLevel, LearningHistory, TrainingCommand, TrainingSession, TrainingTopic,
        TrainingView,
    };
    let path = temp_file("training");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    let game_before = adapter.view_json();
    assert_eq!(adapter.training_view_json(), None);
    let level = AssistanceLevel::AnswerBeforeReveal;
    adapter
        .start_training(
            &serde_json::to_string(&TrainingTopic::TrumpfOutside).unwrap(),
            &serde_json::to_string(&level).unwrap(),
        )
        .unwrap();

    let mut direct = TrainingSession::new(TrainingTopic::TrumpfOutside, level);
    let mut history = LearningHistory::new();
    let mut attempt = None;
    let mut presented = None;
    let mut record = |session: &mut TrainingSession| {
        if presented != Some(session.presentation()) {
            presented = Some(session.presentation());
            attempt = None;
        }
        let events = session.take_events();
        let id =
            *attempt.get_or_insert_with(|| history.begin_attempt(session.attempt_kind()).unwrap());
        if !events.is_empty() {
            history.record(id, &events).unwrap();
        }
    };
    record(&mut direct);
    for command in [
        TrainingCommand::Help,
        TrainingCommand::Answer(2),
        TrainingCommand::Retry,
        TrainingCommand::Skip,
        TrainingCommand::Next,
    ] {
        adapter
            .training_command_json(&serde_json::to_string(&command).unwrap())
            .unwrap();
        direct.execute(command).unwrap();
        record(&mut direct);
        let wire = adapter.training_view_json().unwrap();
        assert_eq!(wire, serde_json::to_string(&direct.view()).unwrap());
    }
    // A refused command leaves the training and the history unchanged.
    let before = (
        adapter.training_view_json(),
        adapter.learning_summary_json(),
    );
    assert!(matches!(
        adapter.training_command_json(&serde_json::to_string(&TrainingCommand::Retry).unwrap()),
        Err(AdapterError::Training(_))
    ));
    assert_eq!(
        before,
        (
            adapter.training_view_json(),
            adapter.learning_summary_json()
        )
    );

    // Statistics equal the direct summary and the file reads back unchanged.
    assert_eq!(
        adapter.learning_summary_json(),
        serde_json::to_string(&history.summary()).unwrap()
    );
    let mut reopened = Adapter::new(&json(&config(3))).unwrap();
    reopened.use_learning_file(path.clone());
    assert_eq!(
        reopened.learning_summary_json(),
        adapter.learning_summary_json()
    );
    assert!(adapter.learning_events() > 0);

    // Permitted view only: the training's own hand, no deal or other hands,
    // and the running game is untouched.
    let wire: serde_json::Value =
        serde_json::from_str(&adapter.training_view_json().unwrap()).unwrap();
    let keys: Vec<&String> = wire.as_object().unwrap().keys().collect();
    for hidden in ["deal", "hands", "skat", "state", "seats"] {
        assert!(
            !keys.iter().any(|k| *k == hidden),
            "{hidden} crossed the wire"
        );
    }
    let _: TrainingView = serde_json::from_value(wire).unwrap();
    assert_eq!(adapter.view_json(), game_before);
    adapter.stop_training();
    assert_eq!(adapter.training_view_json(), None);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

/// Advances the adapter and a direct session in lockstep (first legal action)
/// to the first human card choice among at least two cards.
fn to_card_choice(adapter: &mut Adapter, session: &mut Session) {
    to_choice(adapter, session, None);
}

/// A card choice where the guided dialogue is offered: not the declarer's
/// Farbspiel opening lead, which has the requested recommendation (#720).
fn to_guided_choice(adapter: &mut Adapter, session: &mut Session) {
    to_choice(adapter, session, Some(false));
}

/// Like [`to_card_choice`], but only at (`Some(true)`) or only away from
/// (`Some(false)`) the declarer's Farbspiel opening lead.
fn to_choice(adapter: &mut Adapter, session: &mut Session, lead: Option<bool>) {
    for _ in 0..2000 {
        let v = view(adapter);
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(adapter).expect("move applied");
            session.run_opponents();
            continue;
        }
        assert_eq!(v, session.view());
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, skat_app::Action::Play(_)))
            .count();
        if plays >= 2 && lead.is_none_or(|l| v.coach.opening_lead == l) {
            return;
        }
        let next = match v.legal_actions.first() {
            Some(&a) => Command::Act(a),
            None => Command::NextGame,
        };
        adapter.execute_json(&command(next)).unwrap();
        session.execute(next).unwrap();
    }
    panic!("no card choice reached");
}

/// Session and generation counters are process-global, so equal sessions
/// differ in them; everything else must be identical.
fn plain(text: &str) -> serde_json::Value {
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                m.remove("lineage");
                m.remove("generation");
                if let Some(serde_json::Value::Array(b)) = m.get_mut("boundary") {
                    b.remove(0); // (lineage, game, actions)
                }
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut v = serde_json::from_str(text).unwrap();
    strip(&mut v);
    v
}

/// The adapter's and the direct session's own identity for the open dialogue.
fn guided_ids(adapter: &Adapter, session: &Session) -> (skat_app::GuidedId, skat_app::GuidedId) {
    let wire: Option<skat_app::GuidedView> = serde_json::from_str(&adapter.guided_json()).unwrap();
    (wire.unwrap().id, session.guided().unwrap().id)
}

/// Equivalent commands on both sides: events, dialogue and question views
/// must be equal.
fn both(
    adapter: &mut Adapter,
    session: &mut Session,
    wire: Command,
    direct: Command,
) -> Result<(), AppError> {
    let direct = session.execute(direct);
    let wire = adapter.execute_json(&command(wire));
    let outcome = match (direct, wire) {
        (Ok(events), Ok(text)) => {
            assert_eq!(
                plain(&text),
                plain(&serde_json::to_string(&events).unwrap())
            );
            Ok(())
        }
        (Err(e), Err(AdapterError::App(w))) => {
            assert_eq!(e, w);
            Err(e)
        }
        other => panic!("diverged: {other:?}"),
    };
    assert_eq!(
        plain(&adapter.guided_json()),
        plain(&serde_json::to_string(&session.guided()).unwrap())
    );
    assert_eq!(
        plain(&adapter.live_abstich_json()),
        plain(&serde_json::to_string(&session.live_abstich()).unwrap())
    );
    assert_eq!(view(adapter), session.view());
    outcome
}

fn same(adapter: &mut Adapter, session: &mut Session, c: Command) -> Result<(), AppError> {
    both(adapter, session, c, c)
}

fn guided_view(adapter: &Adapter) -> Option<skat_app::GuidedView> {
    serde_json::from_str(&adapter.guided_json()).unwrap()
}

/// Lets the opponents move on both sides until the human acts again.
fn settle(adapter: &mut Adapter, session: &mut Session) {
    while view(adapter).opponent_to_move {
        assert!(adapter.start_opponent());
        finish_opponent(adapter).expect("move applied");
    }
    session.run_opponents();
}

#[test]
fn guided_dialogue_runs_to_observation_with_the_permitted_view_only() {
    let mut adapter = Adapter::new(&json(&config(21))).unwrap();
    let mut session = Session::new(config(21));
    to_guided_choice(&mut adapter, &mut session);
    assert_eq!(adapter.guided_json(), "null");

    same(&mut adapter, &mut session, Command::StartGuided).unwrap();
    let opened = guided_view(&adapter).unwrap();
    let permitted = view(&adapter);
    // Everything the dialogue names stays inside the permitted human view.
    assert!(
        opened
            .legal_cards
            .iter()
            .all(|c| permitted.hand.contains(c))
    );
    assert!(opened.rule.is_none() && opened.figures.is_none() && opened.observation.is_none());
    assert!(!adapter.guided_json().contains("seed"));
    assert_ne!(
        opened.step,
        skat_app::GuidedStep::Unsupported,
        "fixture supports a dialogue"
    );

    // Reveal is deliberate and shows the worked answer, never plays it.
    let (wire, direct) = guided_ids(&adapter, &session);
    both(
        &mut adapter,
        &mut session,
        Command::Guided(wire, skat_app::GuidedAction::Reveal),
        Command::Guided(direct, skat_app::GuidedAction::Reveal),
    )
    .unwrap();
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);

    // A stale response is refused identically and changes nothing.
    let mut stale = serde_json::to_value(wire).unwrap();
    stale["actions"] = 999.into();
    let stale: skat_app::GuidedId = serde_json::from_value(stale).unwrap();
    let command = Command::Guided(stale, skat_app::GuidedAction::Return);
    assert!(same(&mut adapter, &mut session, command).is_err());

    // Playing any legal card is still free; the dialogue then observes the result.
    let play = *permitted
        .legal_actions
        .iter()
        .find(|a| matches!(a, skat_app::Action::Play(_)))
        .unwrap();
    same(&mut adapter, &mut session, Command::Act(play)).unwrap();
    settle(&mut adapter, &mut session);
    let mut steps = Vec::new();
    for _ in 0..4 {
        let Some(g) = guided_view(&adapter) else {
            break;
        };
        steps.push(g.step);
        if g.step == skat_app::GuidedStep::Observe {
            let (wire, direct) = guided_ids(&adapter, &session);
            let answer = skat_app::GuidedAction::Answer(skat_app::GuidedAnswer::Void(false));
            both(
                &mut adapter,
                &mut session,
                Command::Guided(wire, answer),
                Command::Guided(direct, answer),
            )
            .unwrap();
        } else {
            break;
        }
    }
    assert_eq!(
        steps,
        [
            skat_app::GuidedStep::Observe,
            skat_app::GuidedStep::Complete
        ],
        "the dialogue reaches the real observation after the learner's own card"
    );
}

#[test]
fn live_abstich_question_matches_the_direct_session_and_hides_evidence_until_answered() {
    use skat_app::practice_catalogue::PracticeFamily;
    let path = temp_file("live-observation");
    let mut adapter = Adapter::new(&json(&config(21))).unwrap();
    adapter.use_learning_file(path.clone());
    let mut session = Session::new(config(21));
    session.offer_live_observation_step();
    to_card_choice(&mut adapter, &mut session);
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    assert!(open(&adapter).is_none());
    same(&mut adapter, &mut session, Command::StartLiveAbstich).unwrap();
    let permitted = view(&adapter);
    let first = open(&adapter).unwrap();
    assert!(first.evidence.is_none() && first.response.is_none());
    assert!(first.candidates.iter().all(|c| permitted.hand.contains(c)));
    // Nothing is selected: no practice is offered and entry is refused.
    assert!(adapter.live_practice_family_json().is_none());
    assert!(adapter.start_focus_from_live().is_err() && adapter.focus_view_json().is_none());
    let mut answered = false;
    let mut stepped = false;
    for &card in &first.candidates {
        let wire = Command::SelectLiveAbstich(first.boundary, card);
        let direct = Command::SelectLiveAbstich(session.live_abstich().unwrap().boundary, card);
        both(&mut adapter, &mut session, wire, direct).unwrap();
        let selected = open(&adapter).unwrap();
        // Selecting never plays the card and never reveals certainty.
        assert!(selected.evidence.is_none() && selected.response.is_none());
        assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
        if let Some(id) = selected.id.filter(|id| id.opponent.is_some()) {
            let answer = skat_app::LiveAbstichAction::Answer(skat_app::FocusAnswer::Possible);
            let direct_id = session.live_abstich().unwrap().id.unwrap();
            both(
                &mut adapter,
                &mut session,
                Command::LiveAbstich(id, answer),
                Command::LiveAbstich(direct_id, answer),
            )
            .unwrap();
            // The unaided answer is stored; its feedback waits for the observation step.
            let waiting = open(&adapter).unwrap();
            // Where the evidence names no observation the step is omitted.
            let Some(step) = waiting.observation.clone() else {
                assert!(waiting.response.is_some());
                answered = true;
                continue;
            };
            assert!(step.pending && waiting.response.is_none() && waiting.evidence.is_none());
            // Not settled: withheld, and entry changes nothing.
            let (live, table) = (adapter.live_abstich_json(), adapter.view_json());
            assert!(adapter.live_practice_family_json().is_none());
            assert!(
                adapter.start_focus_from_live().is_err() && adapter.focus_view_json().is_none()
            );
            assert_eq!(
                (adapter.live_abstich_json(), adapter.view_json()),
                (live, table)
            );
            assert!(waiting.absence.is_none() && waiting.overtake.is_none());
            let stored = skat_app::LearningHistory::open_local(&path).unwrap();
            assert!(!stored.live_abstich_entries().is_empty());
            assert!(stored.live_observation_entries().is_empty());
            let choose = skat_app::LiveAbstichAction::Observe(step.options[0]);
            both(
                &mut adapter,
                &mut session,
                Command::LiveAbstich(id, choose),
                Command::LiveAbstich(direct_id, choose),
            )
            .unwrap();
            let stored = skat_app::LearningHistory::open_local(&path).unwrap();
            assert_eq!(stored.live_observation_entries().len(), 1);
            assert_eq!(
                stored.live_observation_entries()[0].response,
                skat_app::ObservationResponse::Chosen(step.options[0])
            );
            let summary: serde_json::Value =
                serde_json::from_str(&adapter.learning_summary_json()).unwrap();
            let counts = [
                &summary["live_observation_responses"],
                &summary["overtake_observation_responses"],
            ];
            assert_eq!(
                counts[0]["responses"].as_u64().unwrap() + counts[1]["responses"].as_u64().unwrap(),
                1
            );
            let settled = open(&adapter).unwrap();
            assert!(!settled.observation.as_ref().unwrap().pending);
            assert!(
                settled.response.is_some()
                    && (settled.evidence.is_some()
                        || settled.absence.is_some()
                        || settled.overtake.is_some())
            );
            // Settled: the matching family is offered; entry equals the
            // menu's, passes nothing of the live position and leaves the live
            // question, table and recording untouched.
            let family = match settled.kind {
                skat_app::LiveKind::Abstich => PracticeFamily::SideCardVulnerability,
                skat_app::LiveKind::Overtake => PracticeFamily::PartnerOvertaking,
                skat_app::LiveKind::NextLead => PracticeFamily::NextLead,
                skat_app::LiveKind::NullOvertake => PracticeFamily::NullOvertaking,
                skat_app::LiveKind::AugenBalance => PracticeFamily::AugenBalance,
                skat_app::LiveKind::TrumpfLeft => PracticeFamily::OpposingTrumpf,
                skat_app::LiveKind::NullStay => PracticeFamily::NullDefender,
                skat_app::LiveKind::TrickSafety => PracticeFamily::TrickSafety,
                skat_app::LiveKind::PartnerLead => PracticeFamily::PartnerLead,
                skat_app::LiveKind::NullExposure => PracticeFamily::NullExposure,
                skat_app::LiveKind::AugenTarget => PracticeFamily::AugenTarget,
                skat_app::LiveKind::PublicReading => PracticeFamily::PublicReading,
                skat_app::LiveKind::TrumpfRange => PracticeFamily::TrumpfRange,
                skat_app::LiveKind::FollowSuit => PracticeFamily::FollowSuit,
                skat_app::LiveKind::TrickNews => PracticeFamily::TrickNews,
                skat_app::LiveKind::TrumpfStanding => PracticeFamily::TrumpfStanding,
                skat_app::LiveKind::HandValue => PracticeFamily::HandStructure,
                skat_app::LiveKind::Discard => PracticeFamily::Druecken,
            };
            let wire = serde_json::to_string(&family).unwrap();
            assert_eq!(adapter.live_practice_family_json(), Some(wire.clone()));
            let (live, table) = (adapter.live_abstich_json(), adapter.view_json());
            let mut menu = Adapter::new(&json(&config(22))).unwrap();
            menu.use_learning_file(temp_file("live-menu"));
            menu.start_focus(&wire).unwrap();
            adapter.start_focus_from_live().unwrap();
            // Same entry; only the store-assigned attempt number differs
            // (the live answers already used earlier ones).
            let focus = |a: &Adapter| {
                let mut v: serde_json::Value =
                    serde_json::from_str(&a.focus_view_json().unwrap()).unwrap();
                v["entry"]["attempt"] = serde_json::Value::Null;
                v
            };
            assert_eq!(focus(&adapter), focus(&menu));
            assert_eq!(
                (adapter.live_abstich_json(), adapter.view_json()),
                (live.clone(), table.clone())
            );
            adapter.stop_training();
            assert_eq!(
                (adapter.live_abstich_json(), adapter.view_json()),
                (live, table)
            );
            stepped = true;
            break;
        }
    }
    assert!(answered || stepped, "a supported candidate was answered");
    assert!(stepped, "a candidate offered the observation step");
    same(&mut adapter, &mut session, Command::CloseLiveAbstich).unwrap();
    assert!(open(&adapter).is_none());
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
}

/// Goldfish, Mephisto and God Mode through the adapter equal the direct
/// `skat-app` result at every step, and only God Mode (D-62) carries the real
/// deal (`open_cards`) in the view; the others stay the closed permitted view.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn opponent_modes_match_skat_app_and_disclose_only_in_god_mode() {
    for opponents in [Opponents::Goldfish, Opponents::Mephisto, Opponents::GodMode] {
        let config = SessionConfig {
            opponents,
            ..config(7)
        };
        let mut adapter = Adapter::new(&json(&config)).unwrap();
        let mut direct = Session::new(config);
        for _ in 0..400 {
            let wire = adapter.view_json();
            assert_eq!(wire, serde_json::to_string(&direct.view()).unwrap());
            let v = view(&adapter);
            assert_eq!(v.open_cards.is_some(), opponents == Opponents::GodMode);
            if v.series_finished {
                break;
            }
            let next = if v.opponent_to_move {
                while view(&adapter).opponent_to_move {
                    assert!(adapter.start_opponent());
                    finish_opponent(&mut adapter).expect("move applied");
                }
                direct.run_opponents();
                continue;
            } else if let Some(&a) = v.legal_actions.first() {
                Command::Act(a)
            } else {
                Command::NextGame
            };
            adapter.execute_json(&command(next)).unwrap();
            direct.execute(next).unwrap();
        }
    }
}

/// Fast form of the above: the opening view of every mode equals the direct
/// result, and only God Mode shows other cards.
#[test]
fn opponent_mode_opening_views_match_skat_app() {
    for opponents in [Opponents::Goldfish, Opponents::Mephisto, Opponents::GodMode] {
        let config = SessionConfig {
            opponents,
            ..config(7)
        };
        let adapter = Adapter::new(&json(&config)).unwrap();
        let direct = serde_json::to_string(&Session::new(config).view()).unwrap();
        assert_eq!(adapter.view_json(), direct);
        assert_eq!(
            view(&adapter).open_cards.is_some(),
            opponents == Opponents::GodMode
        );
    }
}

#[test]
fn reizen_dialogue_matches_the_direct_session_and_stays_in_the_permitted_view() {
    // First seed whose first human decision is a bidding action.
    let seed = (1..200u64)
        .find(|&s| {
            let mut a = Adapter::new(&json(&config(s))).unwrap();
            let mut d = Session::new(config(s));
            settle(&mut a, &mut d);
            view(&a)
                .legal_actions
                .iter()
                .any(|x| matches!(x, skat_app::Action::Pass | skat_app::Action::Bid(_)))
        })
        .expect("a seed starts with a human bid");
    let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
    let mut session = Session::new(config(seed));
    settle(&mut adapter, &mut session);
    let permitted = view(&adapter);

    same(&mut adapter, &mut session, Command::StartGuided).unwrap();
    let opened = guided_view(&adapter).unwrap();
    let reizen = opened.reizen.expect("a Reizen dialogue");
    assert_eq!(opened.step, skat_app::GuidedStep::Orient);
    assert!(opened.bid_rule.is_none() && reizen.holds.is_none() && reizen.stake.is_none());
    let wire = adapter.guided_json();
    assert!(!wire.contains("seed") && !wire.contains("skat\""));

    // A deliberate answer is checked identically; a wrong one can be retried.
    let (id, direct) = guided_ids(&adapter, &session);
    for holds in [true, false] {
        let answer = skat_app::GuidedAction::Answer(skat_app::GuidedAnswer::Holds(holds));
        both(
            &mut adapter,
            &mut session,
            Command::Guided(id, answer),
            Command::Guided(direct, answer),
        )
        .unwrap();
        let g = guided_view(&adapter).unwrap();
        if g.step != skat_app::GuidedStep::Orient {
            break;
        }
        assert_eq!(g.correct, Some(false));
        let retry = skat_app::GuidedAction::Retry;
        both(
            &mut adapter,
            &mut session,
            Command::Guided(id, retry),
            Command::Guided(direct, retry),
        )
        .unwrap();
    }
    let after = guided_view(&adapter).unwrap();
    assert_eq!(after.step, skat_app::GuidedStep::Threshold);

    let reveal = skat_app::GuidedAction::Reveal;
    both(
        &mut adapter,
        &mut session,
        Command::Guided(id, reveal),
        Command::Guided(direct, reveal),
    )
    .unwrap();
    assert!(guided_view(&adapter).unwrap().bid_rule.is_some());
    // The dialogue never acts: the legal choices are untouched.
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
}

/// Adapter and direct session in lockstep up to the first human card
/// decision with a choice, coach on request.
fn card_decision() -> (Adapter, Session) {
    let cfg = config(7);
    let mut adapter = Adapter::new(&json(&cfg)).unwrap();
    let mut direct = Session::new(cfg);
    loop {
        let v = view(&adapter);
        assert!(!v.series_finished && !v.can_next_game, "no card decision");
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(&mut adapter).expect("move applied");
            direct.run_opponents();
            continue;
        }
        if v.tricks_played >= 1 && v.legal_actions.len() >= 2 {
            return (adapter, direct);
        }
        let action = v.legal_actions[0];
        direct.execute(Command::Act(action)).unwrap();
        adapter
            .execute_json(&command(Command::Act(action)))
            .unwrap();
    }
}

/// Scans seeds with a direct session (first non-Pass legal action) for the
/// first human decision the probe accepts; returns the seed and the commands
/// leading there, so adapter and direct session can replay them in lockstep.
fn find_decision(
    series: SeriesLength,
    probe: impl Fn(&mut Session) -> bool,
) -> (SessionConfig, Vec<Command>) {
    for seed in 1..4000u64 {
        let cfg = SessionConfig {
            series,
            kontra_re: true,
            ..config(seed)
        };
        let mut session = Session::new(cfg);
        let mut path = Vec::new();
        for _ in 0..400 {
            session.run_opponents();
            let v = session.view();
            if !v.legal_actions.is_empty() && probe(&mut session) {
                return (cfg, path);
            }
            // Even seeds declare (and pick up the Skat), odd seeds defend.
            let wanted = |a: &&skat_app::Action| {
                if seed % 2 == 1 {
                    **a == skat_app::Action::Pass
                } else {
                    !matches!(a, skat_app::Action::Pass | skat_app::Action::Hand)
                }
            };
            let next = match v.legal_actions.iter().find(wanted) {
                Some(&a) => Command::Act(a),
                None if v.series_finished && v.legal_actions.is_empty() => break,
                None => match v.legal_actions.first() {
                    Some(&a) => Command::Act(a),
                    None => Command::NextGame,
                },
            };
            if let Err(e) = session.execute(next) {
                eprintln!("{seed} {next:?} {e:?}");
                break;
            }
            path.push(next);
        }
    }
    panic!("no matching decision found");
}

fn replay(cfg: &SessionConfig, path: &[Command]) -> (Adapter, Session) {
    let mut adapter = Adapter::new(&json(cfg)).unwrap();
    let mut session = Session::new(*cfg);
    for &c in path {
        settle(&mut adapter, &mut session);
        same(&mut adapter, &mut session, c).unwrap();
    }
    settle(&mut adapter, &mut session);
    (adapter, session)
}

/// Opens the dialogue, answers once (retrying a wrong answer), reveals the
/// worked answer and checks that every step equals the direct session, that
/// the wire carries no seed and that the legal choices stay untouched.
fn run_dialogue(
    adapter: &mut Adapter,
    session: &mut Session,
    answer: skat_app::GuidedAnswer,
) -> skat_app::GuidedView {
    let permitted = view(adapter);
    same(adapter, session, Command::StartGuided).unwrap();
    assert!(!adapter.guided_json().contains("seed"));
    let (id, direct) = guided_ids(adapter, session);
    let attempt = skat_app::GuidedAction::Answer(answer);
    let _ = both(
        adapter,
        session,
        Command::Guided(id, attempt),
        Command::Guided(direct, attempt),
    );
    if guided_view(adapter).and_then(|g| g.correct) == Some(false) {
        let retry = skat_app::GuidedAction::Retry;
        both(
            adapter,
            session,
            Command::Guided(id, retry),
            Command::Guided(direct, retry),
        )
        .unwrap();
    }
    let reveal = skat_app::GuidedAction::Reveal;
    both(
        adapter,
        session,
        Command::Guided(id, reveal),
        Command::Guided(direct, reveal),
    )
    .unwrap();
    assert_eq!(view(adapter).legal_actions, permitted.legal_actions);
    guided_view(adapter).expect("dialogue still open")
}

/// Opens the dialogue on the direct session, asks `accept` about it and
/// closes it again, so the scan continues from an unchanged game.
fn probe_guided(
    session: &mut Session,
    accept: impl Fn(&TableView, &skat_app::GuidedView) -> bool,
) -> bool {
    let table = session.view();
    if session.execute(Command::StartGuided).is_err() {
        return false;
    }
    let Some(g) = session.guided() else {
        return false;
    };
    let ok = g.step != skat_app::GuidedStep::Unsupported && accept(&table, &g);
    session
        .execute(Command::Guided(g.id, skat_app::GuidedAction::Return))
        .unwrap();
    ok
}

fn has_action(v: &TableView, wanted: skat_app::Action) -> bool {
    v.legal_actions.contains(&wanted)
}

#[test]
fn skat_pickup_discard_and_announce_dialogues_match_the_direct_session() {
    for (phase, answer) in [
        (
            skat_app::Phase::SkatAufnahme,
            skat_app::GuidedAnswer::Game(skat_app::GuidedGameBranch::Suit),
        ),
        (
            skat_app::Phase::Druecken,
            skat_app::GuidedAnswer::Game(skat_app::GuidedGameBranch::Grand),
        ),
        (
            skat_app::Phase::Ansage,
            skat_app::GuidedAnswer::Game(skat_app::GuidedGameBranch::Null),
        ),
    ] {
        let (cfg, path) = find_decision(SeriesLength::Fixed(2), |s| {
            s.view().phase == phase
                && probe_guided(s, |_, g| {
                    g.preplay.as_ref().is_some_and(|p| p.phase == phase)
                })
        });
        let (mut adapter, mut session) = replay(&cfg, &path);
        let before = view(&adapter);
        let opened = {
            same(&mut adapter, &mut session, Command::StartGuided).unwrap();
            let g = guided_view(&adapter).unwrap();
            let (id, direct) = guided_ids(&adapter, &session);
            let r = skat_app::GuidedAction::Return;
            both(
                &mut adapter,
                &mut session,
                Command::Guided(id, r),
                Command::Guided(direct, r),
            )
            .unwrap();
            g
        };
        // Orientation shows only public facts: no candidate game, rule or Skat.
        let p = opened.preplay.expect("a preplay dialogue");
        assert_eq!(p.phase, phase);
        assert!(p.game.is_none() && p.threshold.is_none() && opened.pre_rule.is_none());
        if phase == skat_app::Phase::Druecken {
            // Neutral answer controls are the own twelve cards.
            assert!(p.cards.iter().all(|c| before.hand.contains(c)));
        }
        let done = run_dialogue(&mut adapter, &mut session, answer);
        assert!(done.pre_rule.is_some(), "{phase:?}: worked rule revealed");
        assert!(done.preplay.unwrap().game.is_some());
    }
}

#[test]
fn hints_and_note_show_only_the_permitted_view_and_never_delay_the_decision() {
    let (mut adapter, mut direct) = card_decision();
    adapter
        .execute_json(&command(Command::RequestAdvice))
        .unwrap();
    direct.execute(Command::RequestAdvice).unwrap();
    assert!(view(&adapter).coach.analysing);
    assert!(adapter.start_coach());
    finish_coach(&mut adapter);
    let result = direct.coach_job().expect("advice due").run(None);
    direct.finish_coach(result).unwrap();
    let advised = view(&adapter);
    assert!(matches!(
        advised.coach.advice,
        skat_app::Advice::Ready(_) | skat_app::Advice::Provisional(_)
    ));
    assert_eq!(advised.coach, direct.view().coach);
    assert!(advised.open_cards.is_none());
    // The hints name the options in neutral order and no ranking.
    assert!(!adapter.view_json().contains("\"best\""));
    // The opt-in and each explicit request expose exactly the shared stages.
    let settings = skat_app::CoachSettings {
        show_figures: true,
        ..advised.coach.settings
    };
    same(&mut adapter, &mut direct, Command::SetCoach(settings)).unwrap();
    for _ in 0..2 {
        same(&mut adapter, &mut direct, Command::RequestAdvice).unwrap();
        assert_eq!(view(&adapter).coach, direct.view().coach);
    }
    assert!(!adapter.view_json().contains("\"best\""));
    // Moving on: the note comes from the separate review slot.
    let action = advised.legal_actions[0];
    adapter
        .execute_json(&command(Command::Act(action)))
        .unwrap();
    direct.execute(Command::Act(action)).unwrap();
    assert!(adapter.start_review());
    assert!(!adapter.start_review(), "one review at a time");
    // A weaker card is noted once its own review names the better one
    // (#812); earlier decisions are reviewed first.
    loop {
        finish_coach(&mut adapter);
        let result = direct.coach_review_job().expect("review due").run(None);
        direct.finish_coach(result).unwrap();
        let noted = view(&adapter);
        let last = noted.coach.last_move.as_ref().expect("note on the move");
        if last.note.is_some() {
            break;
        }
        assert!(adapter.start_review(), "the move is still to review");
    }
    let noted = view(&adapter);
    assert_eq!(noted.coach, direct.view().coach);
}

#[test]
fn kontra_and_re_dialogues_match_the_direct_session_and_never_call() {
    for (wanted, factor) in [(skat_app::Action::Kontra, 2), (skat_app::Action::Re, 4)] {
        let (cfg, path) = find_decision(SeriesLength::Fixed(6), |s| {
            has_action(&s.view(), wanted)
                && probe_guided(s, |_, g| {
                    g.kontra.is_some() && !g.kontra.unwrap().ouvert_round
                })
        });
        let (mut adapter, mut session) = replay(&cfg, &path);
        let permitted = view(&adapter);
        let done = run_dialogue(
            &mut adapter,
            &mut session,
            skat_app::GuidedAnswer::Factor(factor),
        );
        let k = done.kontra.expect("a Kontra/Re dialogue");
        assert_eq!(k.factor, Some(factor));
        assert!(
            done.kontra_rule.is_some(),
            "{wanted:?}: worked rule revealed"
        );
        // The dialogue never calls: the table still waits for the learner.
        assert!(has_action(&view(&adapter), wanted));
        assert_eq!(view(&adapter).kontra, permitted.kontra);
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn lead_and_null_dialogues_match_the_direct_session() {
    let lead = |s: &mut Session| {
        let v = s.view();
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, skat_app::Action::Play(_)))
            .count();
        v.phase == skat_app::Phase::Spiel
            && v.current_trick.is_empty()
            && plays >= 2
            && probe_guided(s, |_, g| g.lead.is_some())
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(2), lead);
    let (mut adapter, mut session) = replay(&cfg, &path);
    let opened = {
        same(&mut adapter, &mut session, Command::StartGuided).unwrap();
        guided_view(&adapter).unwrap()
    };
    let seat = opened.lead.expect("an empty-trick orientation");
    let (id, direct) = guided_ids(&adapter, &session);
    let r = skat_app::GuidedAction::Return;
    both(
        &mut adapter,
        &mut session,
        Command::Guided(id, r),
        Command::Guided(direct, r),
    )
    .unwrap();
    let done = run_dialogue(
        &mut adapter,
        &mut session,
        skat_app::GuidedAnswer::Lead {
            seat,
            declarer: true,
        },
    );
    assert!(done.lead.is_some());

    // A Null contract is worded from the same permitted view.
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| {
        let v = s.view();
        v.phase == skat_app::Phase::Spiel
            && v.contract
                .is_some_and(|c| c.game == skat_app::GameType::Null)
            && v.legal_actions
                .iter()
                .any(|a| matches!(a, skat_app::Action::Play(_)))
            && probe_guided(s, |_, g| {
                g.task == Some(skat_app::GuidedBranch::Null) || g.lead.is_some()
            })
    });
    let (mut adapter, mut session) = replay(&cfg, &path);
    let first = adapter.guided_json();
    assert_eq!(first, "null");
    same(&mut adapter, &mut session, Command::StartGuided).unwrap();
    let g = guided_view(&adapter).unwrap();
    assert_ne!(g.step, skat_app::GuidedStep::Unsupported);
    assert!(g.rule.is_none(), "no rule before the deliberate reveal");
}

#[test]
fn lead_recommendation_matches_the_direct_session_and_hides_the_guided_dialogue() {
    let mut adapter = Adapter::new(&json(&config(21))).unwrap();
    let mut session = Session::new(config(21));
    to_choice(&mut adapter, &mut session, Some(true));
    assert!(view(&adapter).coach.opening_lead && view(&adapter).coach.lead_available);
    assert_eq!(
        same(&mut adapter, &mut session, Command::StartGuided),
        Err(AppError::GuidedUnavailable)
    );
    assert_eq!(adapter.guided_json(), "null");
    same(&mut adapter, &mut session, Command::RequestLead).unwrap();
    assert_eq!(view(&adapter).coach.lead, skat_app::LeadState::Computing);
    assert!(adapter.start_coach());
    finish_coach(&mut adapter);
    let result = session.coach_job().expect("recommendation due").run(None);
    session.finish_coach(result).unwrap();
    let after = view(&adapter);
    assert!(matches!(after.coach.lead, skat_app::LeadState::Ready(_)));
    assert_eq!(after.coach, session.view().coach);
    // The Godot window reads plain data: the card index and the cited cards.
    let json: serde_json::Value = serde_json::from_str(&adapter.view_json()).unwrap();
    let rec = &json["coach"]["lead"]["Ready"]["Recommended"];
    assert!(rec["card"].is_u64() && rec["own_trumpf"].is_array());
    assert_eq!(json["coach"]["lead_available"], true);
}

#[test]
fn card_memory_and_model_comparison_match_the_direct_session() {
    let mut adapter = Adapter::new(&json(&config(21))).unwrap();
    let mut session = Session::new(config(21));
    let coach = skat_app::CoachSettings {
        show_figures: true,
        ..skat_app::CoachSettings::default()
    };
    same(&mut adapter, &mut session, Command::SetCoach(coach)).unwrap();
    to_guided_choice(&mut adapter, &mut session);
    same(&mut adapter, &mut session, Command::StartGuided).unwrap();
    let permitted = view(&adapter);
    let (id, direct) = guided_ids(&adapter, &session);
    // Card memory is withheld until the worked answer is allowed.
    let open = skat_app::GuidedAction::Memory(true);
    assert!(
        both(
            &mut adapter,
            &mut session,
            Command::Guided(id, open),
            Command::Guided(direct, open)
        )
        .is_err()
    );
    assert!(guided_view(&adapter).unwrap().memory.is_none());
    let reveal = skat_app::GuidedAction::Reveal;
    both(
        &mut adapter,
        &mut session,
        Command::Guided(id, reveal),
        Command::Guided(direct, reveal),
    )
    .unwrap();
    both(
        &mut adapter,
        &mut session,
        Command::Guided(id, open),
        Command::Guided(direct, open),
    )
    .unwrap();
    let memory = guided_view(&adapter)
        .unwrap()
        .memory
        .expect("memory opened");
    // Only cards the learner's own permitted view can know.
    assert!(permitted.hand.iter().all(|c| memory.own.contains(*c)));
    assert_eq!(memory.own.len(), permitted.hand.len());
    let wire = adapter.guided_json();
    assert!(!wire.contains("seed"));

    // Play the learner's own card; the model comparison is a separate request.
    let play = *permitted
        .legal_actions
        .iter()
        .find(|a| matches!(a, skat_app::Action::Play(_)))
        .unwrap();
    same(&mut adapter, &mut session, Command::Act(play)).unwrap();
    settle(&mut adapter, &mut session);
    if let Some(g) = guided_view(&adapter)
        && g.step == skat_app::GuidedStep::Observe
    {
        let (id, direct) = guided_ids(&adapter, &session);
        let answer = skat_app::GuidedAction::Answer(skat_app::GuidedAnswer::Void(false));
        both(
            &mut adapter,
            &mut session,
            Command::Guided(id, answer),
            Command::Guided(direct, answer),
        )
        .unwrap();
    }
    let (id, direct) = guided_ids(&adapter, &session);
    let figures = skat_app::GuidedAction::Figures;
    both(
        &mut adapter,
        &mut session,
        Command::Guided(id, figures),
        Command::Guided(direct, figures),
    )
    .unwrap();
    assert!(guided_view(&adapter).unwrap().figures_requested);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn kontra_re_calls_and_declines_match_the_permitted_session() {
    for action in [
        skat_app::Action::Kontra,
        skat_app::Action::KeinKontra,
        skat_app::Action::Re,
        skat_app::Action::KeinRe,
    ] {
        let (cfg, path) = if action == skat_app::Action::KeinKontra {
            find_ouvert_kontra()
        } else {
            find_decision(SeriesLength::Fixed(6), |session| {
                session.view().legal_actions.contains(&action)
            })
        };
        let (mut adapter, mut direct) = replay(&cfg, &path);
        assert_eq!(view(&adapter), direct.view());
        assert!(view(&adapter).open_cards.is_none());
        same(&mut adapter, &mut direct, Command::Act(action)).unwrap();
        assert_eq!(view(&adapter), direct.view());
    }
    let mut adapter = Adapter::new(&json(&config(1))).unwrap();
    let mut direct = Session::new(config(1));
    for action in [
        skat_app::Action::Kontra,
        skat_app::Action::KeinKontra,
        skat_app::Action::Re,
        skat_app::Action::KeinRe,
    ] {
        assert!(!view(&adapter).legal_actions.contains(&action));
        assert!(same(&mut adapter, &mut direct, Command::Act(action)).is_err());
    }
}

fn find_ouvert_kontra() -> (SessionConfig, Vec<Command>) {
    use skat_app::Action;
    for seed in 0..400 {
        let cfg = SessionConfig {
            series: SeriesLength::Fixed(36),
            kontra_re: true,
            ..config(seed)
        };
        let mut session = Session::new(cfg);
        let mut path = Vec::new();
        for _ in 0..10_000 {
            session.run_opponents();
            let v = session.view();
            if v.legal_actions.contains(&Action::KeinKontra) {
                assert!(v.declarer_cards.is_none());
                return (cfg, path);
            }
            if v.series_finished {
                break;
            }
            let action = if v.legal_actions.contains(&Action::Hold) && v.bid <= 18 {
                Some(Action::Hold)
            } else if v.legal_actions.contains(&Action::Bid(18)) {
                Some(Action::Bid(18))
            } else if v.legal_actions.contains(&Action::Pass) {
                Some(Action::Pass)
            } else {
                v.legal_actions.first().copied()
            };
            let command = action.map_or(Command::NextGame, Command::Act);
            session.execute(command).unwrap();
            path.push(command);
        }
    }
    panic!("no eligible Ouvert Kontra decision");
}

const REPLAY_BUDGET: skat_app::Budget = skat_app::Budget {
    samples: 2,
    nodes_per_task: 200_000,
};

/// Plays a seeded game to its end, saves it and opens it in a new adapter
/// (small analysis budget) and in a direct `ReplayCoach`.
fn opened_recording(seed: u64, name: &str) -> (Adapter, skat_app::ReplayCoach, std::path::PathBuf) {
    let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
    loop {
        let v = view(&adapter);
        if v.can_next_game || v.series_finished {
            break;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(&mut adapter).unwrap();
        } else {
            let action = *v.legal_actions.first().expect("game stalled");
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        }
    }
    let path = temp_file(name).with_file_name("game.json");
    adapter.save_recording(&path).unwrap();
    let recording = skat_app::GameRecording::open_local(&path).unwrap();
    adapter.set_replay_budget(REPLAY_BUDGET);
    adapter.open_recording(&path).unwrap();
    let direct = skat_app::ReplayCoach::open(&recording, REPLAY_BUDGET).unwrap();
    (adapter, direct, path)
}

fn coach_json(adapter: &Adapter) -> serde_json::Value {
    serde_json::from_str(&adapter.replay_coach_json().unwrap()).unwrap()
}

fn wait_replay(adapter: &mut Adapter) {
    let start = Instant::now();
    while coach_json(adapter)["busy"] == true {
        adapter.replay_poll();
        assert!(start.elapsed() < Duration::from_secs(120), "replay stuck");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn replay_comment_hindsight_and_review_equal_the_direct_skat_app_result() {
    let (mut adapter, mut direct, _) = opened_recording(11, "replay-coach");
    let history_path = temp_file("replay-history");
    adapter.use_learning_file(history_path.clone());
    assert_eq!(
        coach_json(&adapter)["coach"],
        serde_json::to_value(direct.view()).unwrap()
    );
    let choice = direct
        .decisions()
        .iter()
        .position(|d| d.options > 1)
        .expect("a decision with a choice");

    // Selecting computes nothing; the comment comes only on request.
    adapter.replay_select(Some(choice)).unwrap();
    direct.select(Some(choice));
    assert_eq!(
        coach_json(&adapter)["coach"],
        serde_json::to_value(direct.view()).unwrap()
    );
    assert_eq!(coach_json(&adapter)["coach"]["status"], "Idle");

    // Historical comment on request equals the direct result.
    assert!(adapter.replay_request().unwrap());
    wait_replay(&mut adapter);
    let job = direct.request().unwrap();
    direct.finish(job.run(None)).unwrap();
    let wire = coach_json(&adapter);
    assert_eq!(wire["coach"], serde_json::to_value(direct.view()).unwrap());
    assert_eq!(wire["coach"]["perspective"], "Historical");
    // Only the human's permitted table crosses the wire: no deal, no hands
    // of the opponents (sizes only).
    let context = &wire["coach"]["context"];
    assert_eq!(
        context["hand"].as_array().unwrap().len() as u8,
        direct.view().context.unwrap().hand_sizes[0]
    );
    assert!(wire.get("deal").is_none() && context.get("deal").is_none());
    assert_eq!(
        wire["coach"]["status"]["Ready"]["review"]["basis"]["known"],
        false
    );

    // Hindsight is a separate, labelled request.
    assert!(adapter.replay_perspective(true).unwrap());
    wait_replay(&mut adapter);
    direct.set_perspective(skat_app::ReplayPerspective::Hindsight);
    let job = direct.request().unwrap();
    direct.finish(job.run(None)).unwrap();
    let wire = coach_json(&adapter);
    assert_eq!(wire["coach"], serde_json::to_value(direct.view()).unwrap());
    assert_eq!(wire["coach"]["perspective"], "Hindsight");
    assert_eq!(wire["coach"]["status"]["Ready"]["perspective"], "Hindsight");
    // Selecting another decision restores the historical perspective.
    adapter.replay_select(Some(0)).unwrap();
    assert_eq!(coach_json(&adapter)["coach"]["perspective"], "Historical");

    // The review runs decision by decision and equals the direct review.
    assert!(adapter.replay_review().unwrap());
    assert!(!adapter.replay_request().unwrap(), "one analysis at a time");
    wait_replay(&mut adapter);
    assert!(direct.request_review());
    while let Some(job) = direct.review_job() {
        direct.finish_review(job.run(None)).unwrap();
    }
    let wire = coach_json(&adapter);
    assert_eq!(
        wire["coach"]["review"],
        serde_json::to_value(direct.review_status()).unwrap()
    );
    let stored = skat_app::LearningHistory::open_local(&history_path).unwrap();
    assert_eq!(
        stored.strategic_reviews(),
        &[direct.take_review_record().unwrap()]
    );
    let mut reopened = Adapter::new(&json(&config(11))).unwrap();
    reopened.use_learning_file(history_path.clone());
    assert_eq!(
        reopened.learning_summary_json(),
        adapter.learning_summary_json()
    );
    std::fs::remove_file(history_path).unwrap();
    let done = &wire["coach"]["review"]["Done"];
    assert!(done["moments"].as_array().unwrap().len() <= 3);
    for moment in done["moments"].as_array().unwrap() {
        assert_eq!(moment["moment"]["review"]["basis"]["known"], false);
        let n = moment["decision"].as_u64().unwrap();
        adapter.replay_select(Some(n as usize)).unwrap();
        assert_eq!(coach_json(&adapter)["coach"]["selected"], n);
    }
}

#[test]
fn replay_work_can_be_cancelled_and_never_reaches_another_recording() {
    let (mut adapter, mut direct, path) = opened_recording(12, "replay-cancel");
    let history_path = temp_file("replay-cancel-history");
    adapter.use_learning_file(history_path.clone());
    let choice = direct
        .decisions()
        .iter()
        .position(|d| d.options > 1)
        .unwrap();
    adapter.replay_select(Some(choice)).unwrap();
    assert!(adapter.replay_request().unwrap());
    adapter.replay_cancel().unwrap();
    wait_replay(&mut adapter);
    let wire = coach_json(&adapter);
    assert_eq!(wire["coach"]["status"]["Unavailable"], "Cancelled");

    // A review that is cancelled ends as cancelled; analysed decisions stay.
    assert!(adapter.replay_review().unwrap());
    adapter.replay_review_cancel().unwrap();
    wait_replay(&mut adapter);
    let wire = coach_json(&adapter);
    assert_eq!(wire["coach"]["review"]["Done"]["end"], "Cancelled");
    assert!(direct.request_review());
    direct.cancel_review();
    let stored = skat_app::LearningHistory::open_local(&history_path).unwrap();
    assert_eq!(
        stored.strategic_reviews(),
        &[direct.take_review_record().unwrap()]
    );
    assert!(adapter.replay_review().unwrap());
    wait_replay(&mut adapter);
    assert!(direct.request_review());
    while let Some(job) = direct.review_job() {
        direct.finish_review(job.run(None)).unwrap();
    }
    let stored = skat_app::LearningHistory::open_local(&history_path).unwrap();
    assert_eq!(
        stored.strategic_reviews(),
        &[direct.take_review_record().unwrap()]
    );
    std::fs::remove_file(history_path).unwrap();

    // Opening a recording again replaces the coach: a running analysis of the
    // old one is dropped and its result is refused.
    adapter.replay_select(Some(choice)).unwrap();
    assert!(adapter.replay_request().unwrap());
    adapter.open_recording(&path).unwrap();
    assert_eq!(coach_json(&adapter)["coach"]["status"], "NotSelected");
    std::thread::sleep(Duration::from_millis(200));
    adapter.replay_poll();
    assert_eq!(coach_json(&adapter)["coach"]["status"], "NotSelected");
    adapter.replay_stop();
}

#[test]
fn post_game_link_opens_the_finished_game_at_its_own_decision() {
    let mut adapter = Adapter::new(&json(&config(11))).unwrap();
    // Nothing to open while the game runs.
    assert_eq!(
        adapter.open_current_recording_at(0),
        Err(AdapterError::NoRecording)
    );
    loop {
        let v = view(&adapter);
        if v.can_next_game || v.series_finished {
            break;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(&mut adapter).unwrap();
        } else if let Some(&action) = v.legal_actions.first() {
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        } else {
            panic!("game stalled");
        }
    }
    adapter.open_current_recording_at(0).unwrap();
    let coach: serde_json::Value =
        serde_json::from_str(&adapter.replay_coach_json().unwrap()).unwrap();
    let decisions = coach["coach"]["decisions"].as_array().unwrap();
    assert!(!decisions.is_empty());
    let last = decisions.last().unwrap()["prefix"].as_u64().unwrap() as usize;
    adapter.open_current_recording_at(last).unwrap();
    let coach: serde_json::Value =
        serde_json::from_str(&adapter.replay_coach_json().unwrap()).unwrap();
    assert_eq!(
        coach["coach"]["selected"].as_u64().unwrap() as usize,
        decisions.len() - 1
    );
    assert!(adapter.replay_json(last).is_ok());
}

#[test]
fn series_summary_link_opens_a_game_of_the_series_at_its_decision() {
    let mut adapter = Adapter::new(&json(&config(11))).unwrap();
    assert_eq!(
        adapter.open_series_recording_at(1, 0),
        Err(AdapterError::NoRecording)
    );
    loop {
        let v = view(&adapter);
        if v.can_next_game || v.series_finished {
            break;
        }
        if v.opponent_to_move {
            assert!(adapter.start_opponent());
            finish_opponent(&mut adapter).unwrap();
        } else if let Some(&action) = v.legal_actions.first() {
            adapter
                .execute_json(&command(Command::Act(action)))
                .unwrap();
        } else {
            panic!("game stalled");
        }
    }
    // Games count from 1; there is no game 0 and no game beyond the series.
    assert_eq!(
        adapter.open_series_recording_at(0, 0),
        Err(AdapterError::NoRecording)
    );
    assert_eq!(
        adapter.open_series_recording_at(2, 0),
        Err(AdapterError::NoRecording)
    );
    adapter.open_series_recording_at(1, 0).unwrap();
    let coach: serde_json::Value =
        serde_json::from_str(&adapter.replay_coach_json().unwrap()).unwrap();
    let decisions = coach["coach"]["decisions"].as_array().unwrap();
    let last = decisions.last().unwrap()["prefix"].as_u64().unwrap() as usize;
    adapter.open_series_recording_at(1, last).unwrap();
    let coach: serde_json::Value =
        serde_json::from_str(&adapter.replay_coach_json().unwrap()).unwrap();
    assert_eq!(
        coach["coach"]["selected"].as_u64().unwrap() as usize,
        decisions.len() - 1
    );
    // Without labelled moments nothing recurs and the drill has no positions.
    let summary: serde_json::Value = serde_json::from_str(&adapter.series_mistakes_json()).unwrap();
    assert_eq!(summary["patterns"].as_array().unwrap().len(), 0);
    assert_eq!(
        adapter.mistake_count_for(r#"{"detector":"draw-trump","role":null}"#),
        0
    );
}

#[test]
fn replay_coach_needs_an_opened_recording() {
    let mut adapter = Adapter::new(&json(&config(13))).unwrap();
    assert_eq!(adapter.replay_coach_json(), Err(AdapterError::NoRecording));
    assert_eq!(
        adapter.replay_select(Some(0)),
        Err(AdapterError::NoRecording)
    );
    assert!(!adapter.replay_poll());
}

#[test]
fn catalogue_focus_matches_direct_session_and_persists_exposure() {
    use skat_app::Seat;
    use skat_app::{
        AssistanceLevel, FocusAnswer, FocusCommand, LearningHistory, TrainingSession,
        practice_catalogue::{NextLead, PracticeFamily},
    };
    let path = temp_file("catalogue");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    let before = adapter.view_json();
    let mut history = LearningHistory::new();
    history.invalidate_exposure();
    for family in [
        PracticeFamily::RemainingTrumpf,
        PracticeFamily::ProvenVoid,
        PracticeFamily::SideCardVulnerability,
        PracticeFamily::PartnerOvertaking,
        PracticeFamily::HandStructure,
        PracticeFamily::GameValue,
        PracticeFamily::NextLead,
        PracticeFamily::NullOvertaking,
        PracticeFamily::Druecken,
        PracticeFamily::AugenBalance,
        PracticeFamily::PartnerLead,
        PracticeFamily::TrumpfStanding,
        PracticeFamily::TrickSafety,
        PracticeFamily::OpposingTrumpf,
        PracticeFamily::NullExposure,
        PracticeFamily::NullDefender,
        PracticeFamily::PublicReading,
        PracticeFamily::TrickNews,
        PracticeFamily::FollowSuit,
        PracticeFamily::TrumpfRange,
        PracticeFamily::AugenTarget,
    ] {
        adapter
            .start_focus(&serde_json::to_string(&family).unwrap())
            .unwrap();
        let mut direct = TrainingSession::catalogue(
            family,
            AssistanceLevel::AnswerBeforeReveal,
            &mut history,
            true,
        )
        .unwrap()
        .with_observation_step();
        for (wire, command) in [
            (r#""Help""#, FocusCommand::Help),
            (r#""Skip""#, FocusCommand::Skip),
            (r#""Next""#, FocusCommand::Next),
            if family == PracticeFamily::GameValue {
                (
                    r#"{"Answer":{"Value":72}}"#,
                    FocusCommand::Answer(FocusAnswer::Value(72)),
                )
            } else if family == PracticeFamily::NextLead {
                (
                    r#"{"Answer":{"NextLead":{"leader":"Mittelhand","declarer_position":3}}}"#,
                    FocusCommand::Answer(FocusAnswer::NextLead(NextLead {
                        leader: Seat::Mittelhand,
                        declarer_position: 3,
                    })),
                )
            } else if matches!(
                family,
                PracticeFamily::RemainingTrumpf
                    | PracticeFamily::ProvenVoid
                    | PracticeFamily::HandStructure
                    | PracticeFamily::Druecken
                    | PracticeFamily::AugenBalance
                    | PracticeFamily::TrumpfStanding
                    | PracticeFamily::OpposingTrumpf
                    | PracticeFamily::TrickNews
                    | PracticeFamily::TrumpfRange
            ) {
                (
                    r#"{"Answer":{"Count":0}}"#,
                    FocusCommand::Answer(FocusAnswer::Count(0)),
                )
            } else {
                (
                    r#"{"Answer":"Possible"}"#,
                    FocusCommand::Answer(FocusAnswer::Possible),
                )
            },
        ] {
            let view = direct.focus_view().unwrap();
            let actual: serde_json::Value =
                serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
            let mut wire_view = serde_json::json!({"entry":view.entry,"position":view.position,"family":view.family,"number":view.number,"count":view.count,"expected":view.feedback.as_ref().and_then(skat_app::focus_expected),"feedback":view.feedback,"settled":view.settled,"observation":view.observation});
            if view.fresh_offer {
                wire_view["fresh_offer"] = true.into();
            }
            assert_eq!(actual, wire_view);
            adapter.focus_command_json(wire).unwrap();
            direct.execute_focus(command, &mut history, true).unwrap();
        }
    }
    assert_eq!(adapter.view_json(), before);
    assert_eq!(LearningHistory::open_local(&path).unwrap(), history);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn observation_step_hides_the_answer_and_persists_separately() {
    let path = temp_file("observation");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    adapter.start_focus(r#""SideCardVulnerability""#).unwrap();
    adapter.focus_command_json(r#""Skip""#).unwrap();
    adapter.focus_command_json(r#""Next""#).unwrap();
    adapter
        .focus_command_json(r#"{"Answer":"Possible"}"#)
        .unwrap();
    let view: serde_json::Value =
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
    assert_eq!(view["settled"], false);
    assert_eq!(view["feedback"], serde_json::Value::Null);
    assert_eq!(view["expected"], serde_json::Value::Null);
    assert_eq!(view["entry"]["action"], "Presented");
    assert_eq!(view["observation"]["pending"], true);
    let options = view["observation"]["options"].as_array().unwrap().clone();
    assert!(options.contains(&serde_json::json!("OwnHand")));
    // No hidden card: only table cards, never an answer-derived option.
    assert!(adapter.focus_command_json(r#"{"Next":null}"#).is_err());
    assert!(adapter.focus_command_json(r#""Next""#).is_err());
    assert!(
        adapter
            .focus_command_json(r#"{"Observe":{"Card":31}}"#)
            .is_err()
    );
    let choice = serde_json::json!({ "Observe": options[0] });
    adapter.focus_command_json(&choice.to_string()).unwrap();
    let view: serde_json::Value =
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
    assert_eq!(view["settled"], true);
    assert!(view["feedback"].is_object());
    assert!(view["observation"]["response"].is_object());
    let saved = skat_app::LearningHistory::open_local(&path).unwrap();
    assert_eq!(saved.observation_entries().len(), 1);
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["observation_responses"]["responses"], 1);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn catalogue_refuses_to_show_an_exposure_that_cannot_be_saved() {
    let path = temp_file("catalogue-save-error");
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path.parent().unwrap(), b"not a directory").unwrap();
    assert!(adapter.start_focus(r#""RemainingTrumpf""#).is_err());
    assert!(adapter.focus_view_json().is_none());
    std::fs::remove_file(path.parent().unwrap()).unwrap();
}

// Interoperability with the files the egui frontend writes (#508): both
// frontends use the same `skat-app` readers and writers, so no conversion.

fn finished_direct_session(seed: u64) -> Session {
    let mut session = Session::new(config(seed));
    for _ in 0..4000 {
        session.run_opponents();
        let v = session.view();
        if v.can_next_game || v.series_finished {
            return session;
        }
        let action = *v.legal_actions.first().expect("action");
        session.execute(Command::Act(action)).unwrap();
    }
    panic!("game did not finish");
}

#[test]
fn recording_written_by_skat_app_opens_in_the_adapter_and_back() {
    let direct = finished_direct_session(21);
    let egui_file = temp_file("egui-recording").with_file_name("egui.json");
    let recording = direct
        .export_current_recording_privileged()
        .expect("finished game");
    recording.save_local_new(&egui_file).unwrap();
    let bytes = std::fs::read(&egui_file).unwrap();

    let mut adapter = Adapter::new(&json(&config(5))).unwrap();
    adapter.open_recording(&egui_file).unwrap();
    assert_eq!(std::fs::read(&egui_file).unwrap(), bytes, "file untouched");
    let opened = skat_app::GameRecording::open_local(&egui_file).unwrap();
    assert_eq!(opened, recording);
    for index in 0..=opened.actions.len() {
        let wire: serde_json::Value =
            serde_json::from_str(&adapter.replay_json(index).unwrap()).unwrap();
        let state = opened.reconstruct_privileged(index).unwrap().state;
        let seat = &state.seats[skat_app::PlayerId::HUMAN
            .seat(opened.context.dealer)
            .index()];
        assert_eq!(wire["view"], serde_json::to_value(seat).unwrap());
    }

    // Godot -> egui: a recording saved by the adapter reads back with the
    // `skat-app` reader and equals the exporting session's recording.
    let mut godot = Adapter::new(&json(&config(21))).unwrap();
    loop {
        let v = view(&godot);
        if v.can_next_game || v.series_finished {
            break;
        }
        if v.opponent_to_move {
            assert!(godot.start_opponent());
            finish_opponent(&mut godot).unwrap();
        } else {
            let action = *v.legal_actions.first().unwrap();
            godot.execute_json(&command(Command::Act(action))).unwrap();
        }
    }
    let godot_file = egui_file.with_file_name("godot.json");
    godot.save_recording(&godot_file).unwrap();
    assert_eq!(
        skat_app::GameRecording::open_local(&godot_file).unwrap(),
        recording
    );
    std::fs::remove_dir_all(egui_file.parent().unwrap()).unwrap();
}

#[test]
fn learning_history_is_shared_in_both_directions_without_conversion() {
    use skat_app::{AppEvent, AttemptKind, LearningHistory};
    let path = temp_file("shared-history");
    // egui side: a direct session records a skipped question with the shared writer.
    let mut direct = Session::new(config(3));
    direct
        .execute(Command::SetAssist(AssistSettings {
            counting_aid: true,
            quiz: true,
            ..AssistSettings::default()
        }))
        .unwrap();
    let mut history = LearningHistory::default();
    for _ in 0..2000 {
        direct.run_opponents();
        let v = direct.view();
        if v.assist.quiz.question.is_some() {
            let events = direct.execute(Command::SkipQuiz).unwrap();
            let retrieval: Vec<_> = events
                .iter()
                .filter_map(|e| match e {
                    AppEvent::Retrieval(r) => Some(*r),
                    _ => None,
                })
                .collect();
            let id = history.begin_attempt(AttemptKind::Series).unwrap();
            history.record(id, &retrieval).unwrap();
            break;
        }
        let action = *v.legal_actions.first().expect("action");
        direct.execute(Command::Act(action)).unwrap();
    }
    assert!(!history.events().is_empty());
    history.save_local(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();

    // Godot reads the egui file with identical content and leaves it alone.
    let mut adapter = Adapter::new(&json(&config(3))).unwrap();
    adapter.use_learning_file(path.clone());
    assert_eq!(adapter.learning_events(), history.events().len());
    let summary: skat_app::LearningSummary =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary, history.summary());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    // Godot writes; the shared reader (egui) sees the additional events.
    assist_on(&mut adapter);
    until_question(&mut adapter);
    adapter.execute_json(&command(Command::SkipQuiz)).unwrap();
    let reread = LearningHistory::open_local(&path).unwrap();
    assert_eq!(reread.events().len(), adapter.learning_events());
    assert!(reread.events().len() > history.events().len());
    assert_eq!(
        serde_json::to_value(&reread.events()[..history.events().len()]).unwrap(),
        serde_json::to_value(history.events()).unwrap(),
        "earlier egui events are preserved unchanged"
    );
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn moment_entry_equals_the_catalogue_session_and_leaks_nothing() {
    use skat_app::practice_catalogue::PracticeFamily;
    let cases = [
        ("HandStructure", Some(PracticeFamily::HandStructure)),
        ("GameValue", Some(PracticeFamily::GameValue)),
        ("ProvenVoid", Some(PracticeFamily::ProvenVoid)),
        ("RemainingTrumpf", Some(PracticeFamily::RemainingTrumpf)),
        (
            "TrumpfVulnerability",
            Some(PracticeFamily::SideCardVulnerability),
        ),
        ("PartnerOvertake", Some(PracticeFamily::PartnerOvertaking)),
    ];
    for (concept, family) in cases {
        let wire = format!("\"{concept}\"");
        assert_eq!(
            Adapter::moment_family_json(&wire).unwrap(),
            family.map(|f| serde_json::to_string(&f).unwrap())
        );
        let (pa, pb) = (temp_file("moment-a"), temp_file("moment-b"));
        let mut direct = Adapter::new(&json(&config(3))).unwrap();
        let mut moment = Adapter::new(&json(&config(4))).unwrap();
        direct.use_learning_file(pa.clone());
        moment.use_learning_file(pb.clone());
        let before = moment.view_json();
        let Some(family) = family else {
            assert!(moment.start_focus_from_moment(&wire).is_err());
            assert!(moment.focus_view_json().is_none());
            assert_eq!(moment.view_json(), before);
            continue;
        };
        direct
            .start_focus(&serde_json::to_string(&family).unwrap())
            .unwrap();
        moment.start_focus_from_moment(&wire).unwrap();
        let (a, b) = (
            direct.focus_view_json().unwrap(),
            moment.focus_view_json().unwrap(),
        );
        assert_eq!(a, b);
        // The view is the catalogue's own permitted position, independent of
        // the recording: the other game's seed changes nothing in it.
        assert_eq!(moment.view_json(), before);
        assert_eq!(
            skat_app::LearningHistory::open_local(&pa).unwrap(),
            skat_app::LearningHistory::open_local(&pb).unwrap()
        );
        std::fs::remove_dir_all(pa.parent().unwrap()).unwrap();
        std::fs::remove_dir_all(pb.parent().unwrap()).unwrap();
    }
}

/// The Godot table sends free play and a seed wider than a GDScript integer
/// as JSON text; both reach the session unchanged.
#[test]
fn free_series_and_full_width_seed_travel_over_the_wire() {
    let text = r#"{"seed":18446744073709551615,"series":"Free","kontra_re":false,
        "display":"Closed","opponents":{"Levels":["Easy","Easy"]}}"#;
    let adapter = Adapter::new(text).unwrap();
    let v = view(&adapter);
    assert_eq!(v.config.seed, u64::MAX);
    assert_eq!(v.config.series, SeriesLength::Free);
    assert!(!v.can_end_series);
    let direct = Session::new(v.config);
    assert_eq!(direct.view().hand, v.hand);
}

#[test]
fn live_next_lead_question_travels_as_plain_data_and_hides_the_seats_until_answered() {
    let answer = skat_app::FocusAnswer::NextLead(skat_app::practice_catalogue::NextLead {
        leader: skat_app::Seat::Vorhand,
        declarer_position: 1,
    });
    // The wire shape the Godot frontend sends.
    assert_eq!(
        serde_json::to_value(answer).unwrap(),
        serde_json::json!({"NextLead": {"leader": "Vorhand", "declarer_position": 1}})
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let mut asked = false;
    'seeds: for seed in 21..60 {
        let long = SessionConfig {
            series: SeriesLength::Fixed(12),
            ..config(seed)
        };
        let mut adapter = Adapter::new(&json(&long)).unwrap();
        adapter.use_learning_file(temp_file("live-next-lead"));
        for _ in 0..40 {
            // Defend: pass the Reizen, play first legal cards, up to a decision.
            for _ in 0..2000 {
                let v = view(&adapter);
                if v.opponent_to_move {
                    assert!(adapter.start_opponent());
                    finish_opponent(&mut adapter).expect("move applied");
                    continue;
                }
                let plays = v
                    .legal_actions
                    .iter()
                    .filter(|a| matches!(a, skat_app::Action::Play(_)))
                    .count();
                if plays >= 2 {
                    break;
                }
                let next = if v.legal_actions.contains(&skat_app::Action::Pass) {
                    Command::Act(skat_app::Action::Pass)
                } else {
                    match v.legal_actions.first() {
                        Some(&a) => Command::Act(a),
                        None => Command::NextGame,
                    }
                };
                if adapter.execute_json(&command(next)).is_err() {
                    break 'seeds;
                }
            }
            adapter
                .execute_json(&command(Command::StartLiveAbstich))
                .unwrap();
            let v = open(&adapter).unwrap();
            if v.kind == skat_app::LiveKind::NextLead && !v.unsupported {
                let permitted = view(&adapter);
                let card = v.candidates[0];
                adapter
                    .execute_json(&command(Command::SelectLiveAbstich(v.boundary, card)))
                    .unwrap();
                let id = open(&adapter).unwrap().id.unwrap();
                // The target is the declarer; selecting plays nothing and
                // reveals nothing.
                assert_eq!(
                    Some(skat_app::PlayerId::on_seat(
                        id.opponent.unwrap(),
                        permitted.dealer
                    )),
                    permitted.declarer
                );
                let selected = open(&adapter).unwrap();
                assert!(selected.next_lead.is_none() && selected.response.is_none());
                assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
                assert!(!adapter.live_abstich_json().contains("\"leader\""));
                adapter
                    .execute_json(&command(Command::LiveAbstich(
                        id,
                        skat_app::LiveAbstichAction::Answer(answer),
                    )))
                    .unwrap();
                // The answer is stored; the seats wait for the observation step.
                let waiting = open(&adapter).unwrap();
                let step = waiting
                    .observation
                    .clone()
                    .expect("next-lead names observations");
                assert!(step.pending && waiting.response.is_none() && waiting.next_lead.is_none());
                assert!(!adapter.live_abstich_json().contains("\"leader\""));
                adapter
                    .execute_json(&command(Command::LiveAbstich(
                        id,
                        skat_app::LiveAbstichAction::Observe(step.options[0]),
                    )))
                    .unwrap();
                let settled = open(&adapter).unwrap();
                assert!(settled.response.is_some() && settled.next_lead.is_some());
                let summary: serde_json::Value =
                    serde_json::from_str(&adapter.learning_summary_json()).unwrap();
                assert_eq!(summary["live_next_lead"][0]["presented"], 1);
                assert_eq!(
                    adapter.live_practice_family_json(),
                    Some("\"NextLead\"".to_string())
                );
                asked = true;
                break 'seeds;
            }
            adapter
                .execute_json(&command(Command::CloseLiveAbstich))
                .unwrap();
            let v = view(&adapter);
            let Some(&play) = v
                .legal_actions
                .iter()
                .find(|a| matches!(a, skat_app::Action::Play(_)))
            else {
                break;
            };
            adapter.execute_json(&command(Command::Act(play))).unwrap();
        }
    }
    assert!(asked, "no next-lead decision reached");
}

#[test]
fn live_null_exposure_question_travels_as_plain_data_and_hides_the_finding_until_answered() {
    use skat_app::{Action, Announcement, GameType, LiveAbstichAction, LiveKind};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveNullExposure).unwrap(),
        "\"StartLiveNullExposure\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let mut asked = false;
    'seeds: for seed in 1..400 {
        let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
        adapter.use_learning_file(temp_file("live-null-exposure"));
        // Declare Null Hand with the first bid on offer, up to the own lead.
        for _ in 0..200 {
            let v = view(&adapter);
            if v.opponent_to_move {
                assert!(adapter.start_opponent());
                finish_opponent(&mut adapter).expect("move applied");
                continue;
            }
            if v.declarer == Some(skat_app::PlayerId::HUMAN)
                && v.legal_actions.iter().any(|a| matches!(a, Action::Play(_)))
            {
                break;
            }
            let null = Action::Announce(Announcement::plain(GameType::Null));
            let next = [
                Action::Bid(23),
                Action::Hand,
                null,
                Action::Hold,
                Action::Pass,
            ]
            .into_iter()
            .find(|a| v.legal_actions.contains(a));
            match next {
                Some(a) => {
                    if adapter.execute_json(&command(Command::Act(a))).is_err() {
                        continue 'seeds;
                    }
                }
                None => continue 'seeds,
            }
        }
        let permitted = view(&adapter);
        if permitted.declarer != Some(skat_app::PlayerId::HUMAN)
            || !permitted.current_trick.is_empty()
            || !permitted
                .contract
                .is_some_and(|c| c.game == GameType::Null && !c.ouvert)
            || !permitted
                .legal_actions
                .iter()
                .any(|a| matches!(a, Action::Play(_)))
        {
            continue;
        }
        adapter
            .execute_json(&command(Command::StartLiveNullExposure))
            .unwrap();
        let q = open(&adapter).unwrap();
        assert_eq!(q.kind, LiveKind::NullExposure);
        assert!((2..=4).contains(&q.candidates.len()));
        adapter
            .execute_json(&command(Command::SelectLiveAbstich(
                q.boundary,
                q.candidates[0],
            )))
            .unwrap();
        let selected = open(&adapter).unwrap();
        let id = selected.id.unwrap();
        assert!(selected.null_exposure.is_none() && selected.response.is_none());
        assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
        assert!(!adapter.live_abstich_json().contains("\"lower\""));
        adapter
            .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
            .unwrap();
        let helped = open(&adapter).unwrap();
        let shown = helped.null_exposure.expect("help reveals the evidence");
        assert_eq!(shown.lowest, id.card);
        adapter
            .execute_json(&command(Command::LiveAbstich(
                id,
                LiveAbstichAction::Answer(skat_app::FocusAnswer::Possible),
            )))
            .unwrap();
        assert!(open(&adapter).unwrap().response.is_some());
        assert_eq!(
            adapter.live_practice_family_json(),
            Some("\"NullExposure\"".to_string())
        );
        let summary: serde_json::Value =
            serde_json::from_str(&adapter.learning_summary_json()).unwrap();
        assert_eq!(summary["live_null_exposure"][1]["presented"], 1);
        assert_eq!(summary["live_null_overtake"][1]["presented"], 0);
        // Another suit, unaided: the observation step follows (#692).
        adapter
            .execute_json(&command(Command::StartLiveNullExposure))
            .unwrap();
        adapter
            .execute_json(&command(Command::SelectLiveAbstich(
                q.boundary,
                q.candidates[1],
            )))
            .unwrap();
        let id = open(&adapter).unwrap().id.unwrap();
        let settled = assert_live_observation_step(
            &mut adapter,
            id,
            skat_app::FocusAnswer::Possible,
            skat_app::practice_catalogue::Observation::OwnHand,
            "null_exposure_observation_responses",
        );
        assert!(settled.response.is_some() && settled.null_exposure.is_some());
        asked = true;
        break;
    }
    assert!(asked, "no Null declarer lead reached");
}

#[test]
fn live_null_overtake_question_travels_as_plain_data_and_hides_the_outcome_until_answered() {
    use skat_app::{Action, Announcement, GameType, LiveAbstichAction, LiveKind};
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let mut asked = false;
    'seeds: for seed in 1..400 {
        let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
        adapter.use_learning_file(temp_file("live-null-overtake"));
        // Declare Null Hand with the first bid on offer, then play on.
        for _ in 0..200 {
            let v = view(&adapter);
            if v.opponent_to_move {
                assert!(adapter.start_opponent());
                finish_opponent(&mut adapter).expect("move applied");
                continue;
            }
            let plays = v
                .legal_actions
                .iter()
                .filter(|a| matches!(a, Action::Play(_)))
                .count();
            if v.declarer == Some(skat_app::PlayerId::HUMAN)
                && plays >= 2
                && v.current_trick.len() < 2
                && v.contract.is_some_and(|c| c.game == GameType::Null)
            {
                break;
            }
            let null = Action::Announce(Announcement::plain(GameType::Null));
            let next = [
                Action::Bid(23),
                Action::Hand,
                null,
                Action::Hold,
                Action::Pass,
            ]
            .into_iter()
            .find(|a| v.legal_actions.contains(a));
            match next {
                Some(a) => {
                    if adapter.execute_json(&command(Command::Act(a))).is_err() {
                        continue 'seeds;
                    }
                }
                None => continue 'seeds,
            }
        }
        let v = view(&adapter);
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count();
        if v.declarer != Some(skat_app::PlayerId::HUMAN)
            || plays < 2
            || v.current_trick.len() >= 2
            || !v.contract.is_some_and(|c| c.game == GameType::Null)
        {
            continue;
        }
        adapter
            .execute_json(&command(Command::StartLiveAbstich))
            .unwrap();
        let q = open(&adapter).unwrap();
        assert_eq!(q.kind, LiveKind::NullOvertake);
        let permitted = view(&adapter);
        // Pick a card that wins the trick so far: supported questions only.
        let mut found = None;
        for &card in &q.candidates {
            adapter
                .execute_json(&command(Command::SelectLiveAbstich(q.boundary, card)))
                .unwrap();
            let selected = open(&adapter).unwrap();
            if !selected.unsupported {
                found = Some(selected);
                break;
            }
        }
        let Some(selected) = found else {
            adapter
                .execute_json(&command(Command::CloseLiveAbstich))
                .unwrap();
            continue;
        };
        let id = selected.id.unwrap();
        assert!(selected.null_overtake.is_none() && selected.response.is_none());
        assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
        assert!(!adapter.live_abstich_json().contains("\"outcome\""));
        // The wire shape of the three answers the Godot frontend sends.
        for answer in [
            skat_app::FocusAnswer::Possible,
            skat_app::FocusAnswer::Certain,
            skat_app::FocusAnswer::Absent,
        ] {
            let wire = serde_json::to_value(answer).unwrap();
            assert!(wire.is_string());
        }
        adapter
            .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
            .unwrap();
        let helped = open(&adapter).unwrap();
        let shown = helped.null_overtake.expect("help reveals the evidence");
        assert_eq!(shown.card, id.card);
        assert!(!shown.later.is_empty());
        adapter
            .execute_json(&command(Command::LiveAbstich(
                id,
                LiveAbstichAction::Answer(skat_app::FocusAnswer::Possible),
            )))
            .unwrap();
        assert!(open(&adapter).unwrap().response.is_some());
        assert_eq!(
            adapter.live_practice_family_json(),
            Some("\"NullOvertaking\"".to_string())
        );
        let summary: serde_json::Value =
            serde_json::from_str(&adapter.learning_summary_json()).unwrap();
        assert_eq!(summary["live_null_overtake"][1]["presented"], 1);
        asked = true;
        break;
    }
    assert!(asked, "no Null declarer decision reached");
}

#[test]
fn live_augen_question_travels_as_plain_data_and_hides_the_count_until_answered() {
    // The wire shape of the numeric answer the Godot frontend sends.
    assert_eq!(
        serde_json::to_value(skat_app::FocusAnswer::Count(46)).unwrap(),
        serde_json::json!({"Count": 46})
    );
    assert_eq!(
        serde_json::to_string(&Command::StartLiveAugen).unwrap(),
        "\"StartLiveAugen\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let mut asked = false;
    'seeds: for seed in 21..60 {
        let long = SessionConfig {
            series: SeriesLength::Fixed(12),
            ..config(seed)
        };
        let mut adapter = Adapter::new(&json(&long)).unwrap();
        adapter.use_learning_file(temp_file("live-augen"));
        for _ in 0..40 {
            for _ in 0..2000 {
                let v = view(&adapter);
                if v.opponent_to_move {
                    assert!(adapter.start_opponent());
                    finish_opponent(&mut adapter).expect("move applied");
                    continue;
                }
                let plays = v
                    .legal_actions
                    .iter()
                    .filter(|a| matches!(a, skat_app::Action::Play(_)))
                    .count();
                // After a trick the defenders took, so their count rests on it.
                if plays >= 2
                    && v.last_trick
                        .as_ref()
                        .is_some_and(|t| Some(t.winner) != v.declarer)
                {
                    break;
                }
                let next = if v.legal_actions.contains(&skat_app::Action::Pass) {
                    Command::Act(skat_app::Action::Pass)
                } else {
                    match v.legal_actions.first() {
                        Some(&a) => Command::Act(a),
                        None => Command::NextGame,
                    }
                };
                if adapter.execute_json(&command(next)).is_err() {
                    break 'seeds;
                }
            }
            // The choice at a defender's last seat: the plain entry asks
            // who leads next, the Augen entry the count.
            adapter
                .execute_json(&command(Command::StartLiveAbstich))
                .unwrap();
            let v = open(&adapter).unwrap();
            if v.kind == skat_app::LiveKind::NextLead && !v.unsupported {
                adapter
                    .execute_json(&command(Command::CloseLiveAbstich))
                    .unwrap();
                adapter
                    .execute_json(&command(Command::StartLiveAugen))
                    .unwrap();
                let q = open(&adapter).unwrap();
                assert_eq!(q.kind, skat_app::LiveKind::AugenBalance);
                let permitted = view(&adapter);
                adapter
                    .execute_json(&command(Command::SelectLiveAbstich(
                        q.boundary,
                        q.candidates[0],
                    )))
                    .unwrap();
                let selected = open(&adapter).unwrap();
                let id = selected.id.unwrap();
                assert!(selected.augen.is_none() && selected.response.is_none());
                assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
                assert!(!adapter.live_abstich_json().contains("\"lacking\""));
                adapter
                    .execute_json(&command(Command::LiveAbstich(
                        id,
                        skat_app::LiveAbstichAction::Answer(skat_app::FocusAnswer::Count(0)),
                    )))
                    .unwrap();
                // The cards of the trick the defenders took are among the evidence.
                let won = v_won(&permitted);
                let settled = assert_augen_observation_step(
                    &mut adapter,
                    id,
                    won,
                    "augen_balance_observation_responses",
                );
                assert!(settled.observation.unwrap().matching);
                assert!(settled.response.is_some());
                assert!(settled.augen.is_some_and(|a| !a.declarer));
                let summary: serde_json::Value =
                    serde_json::from_str(&adapter.learning_summary_json()).unwrap();
                assert_eq!(summary["live_augen_balance"][0]["presented"], 1);
                assert_eq!(summary["live_next_lead"][0]["presented"], 0);
                assert_eq!(
                    adapter.live_practice_family_json(),
                    Some("\"AugenBalance\"".to_string())
                );
                asked = true;
                break 'seeds;
            }
            adapter
                .execute_json(&command(Command::CloseLiveAbstich))
                .unwrap();
            let v = view(&adapter);
            let Some(&play) = v
                .legal_actions
                .iter()
                .find(|a| matches!(a, skat_app::Action::Play(_)))
            else {
                break;
            };
            adapter.execute_json(&command(Command::Act(play))).unwrap();
        }
    }
    assert!(asked, "no defender last-seat decision reached");
}

/// A card of the last completed trick, as an observation.
fn v_won(v: &skat_app::TableView) -> skat_app::practice_catalogue::Observation {
    let trick = v.last_trick.as_ref().expect("a completed trick");
    skat_app::practice_catalogue::Observation::Card(trick.cards[0].card)
}

/// The observation step of an unaided Augen answer (#693), right after the
/// answer: count and bound stay hidden until it is settled, `Observe` is
/// accepted only while it is open and only for an offered option. Returns the
/// question settled with `choice`.
fn assert_augen_observation_step(
    adapter: &mut Adapter,
    id: skat_app::LiveAbstichId,
    choice: skat_app::practice_catalogue::Observation,
    counts: &str,
) -> skat_app::LiveAbstichView {
    use skat_app::{LiveAbstichAction, practice_catalogue::Observation};
    let open = |adapter: &Adapter| -> skat_app::LiveAbstichView {
        serde_json::from_str::<Option<_>>(&adapter.live_abstich_json())
            .unwrap()
            .unwrap()
    };
    let send = |adapter: &mut Adapter, action| {
        adapter.execute_json(&command(Command::LiveAbstich(id, action)))
    };
    let recorded = |adapter: &Adapter| -> serde_json::Value {
        let summary: serde_json::Value =
            serde_json::from_str(&adapter.learning_summary_json()).unwrap();
        summary[counts].clone()
    };
    let waiting = open(adapter);
    let step = waiting.observation.clone().expect("step offered");
    assert!(step.pending && step.response.is_none() && waiting.response.is_none());
    assert!(waiting.augen.is_none() && waiting.augen_target.is_none());
    let json = adapter.live_abstich_json();
    assert!(!json.contains("\"lacking\"") && !json.contains("\"proven\""));
    assert!(step.options.contains(&choice));
    assert_eq!(recorded(adapter)["responses"], 0);
    // A card that is not on the table is no option.
    let hidden = skat_app::CardSet::ALL
        .iter()
        .find(|&c| !step.options.contains(&Observation::Card(c)))
        .unwrap();
    assert!(
        send(
            adapter,
            LiveAbstichAction::Observe(Observation::Card(hidden))
        )
        .is_err()
    );
    send(adapter, LiveAbstichAction::Observe(choice)).unwrap();
    let settled = open(adapter);
    assert!(!settled.observation.as_ref().unwrap().pending);
    assert!(
        send(adapter, LiveAbstichAction::Observe(choice)).is_err(),
        "the step is closed"
    );
    let row = recorded(adapter);
    assert_eq!(
        (&row["responses"], &row["unaided_chosen"]),
        (&1.into(), &1.into())
    );
    settled
}

/// The observation step of an unaided live answer (#690, #691, #692): the answer
/// and its finding stay hidden until the step is settled, and `Observe` of the
/// accepted `choice` is accepted only while it is open. Returns the settled
/// question.
fn assert_live_observation_step(
    adapter: &mut Adapter,
    id: skat_app::LiveAbstichId,
    answer: skat_app::FocusAnswer,
    choice: skat_app::practice_catalogue::Observation,
    counts: &str,
) -> skat_app::LiveAbstichView {
    use skat_app::{LiveAbstichAction, practice_catalogue::Observation};
    let open = |adapter: &Adapter| -> skat_app::LiveAbstichView {
        serde_json::from_str::<Option<_>>(&adapter.live_abstich_json())
            .unwrap()
            .unwrap()
    };
    let send = |adapter: &mut Adapter, action| {
        adapter.execute_json(&command(Command::LiveAbstich(id, action)))
    };
    let recorded = |adapter: &Adapter| -> serde_json::Value {
        let summary: serde_json::Value =
            serde_json::from_str(&adapter.learning_summary_json()).unwrap();
        summary[counts].clone()
    };
    let observe = LiveAbstichAction::Observe(choice);
    assert!(send(adapter, observe).is_err(), "no step before the answer");
    send(adapter, LiveAbstichAction::Answer(answer)).unwrap();
    let waiting = open(adapter);
    let step = waiting.observation.clone().expect("step offered");
    assert!(step.pending && step.response.is_none() && waiting.response.is_none());
    assert!(
        waiting.trumpf_left.is_none()
            && waiting.trumpf_range.is_none()
            && waiting.trumpf_standing.is_none()
            && waiting.public_reading.is_none()
            && waiting.follow_suit.is_none()
            && waiting.trick_news.is_none()
            && waiting.trick_safety.is_none()
            && waiting.partner_lead.is_none()
            && waiting.null_exposure.is_none()
    );
    assert!(step.options.contains(&choice));
    assert_eq!(recorded(adapter)["responses"], 0);
    // A card that is not on the table is no option.
    let hidden = skat_app::CardSet::ALL
        .iter()
        .find(|&c| !step.options.contains(&Observation::Card(c)))
        .unwrap();
    assert!(
        send(
            adapter,
            LiveAbstichAction::Observe(Observation::Card(hidden))
        )
        .is_err()
    );
    send(adapter, observe).unwrap();
    let settled = open(adapter);
    let step = settled.observation.clone().unwrap();
    assert!(!step.pending && step.matching);
    assert!(send(adapter, observe).is_err(), "the step is closed");
    let row = recorded(adapter);
    assert_eq!(
        (&row["responses"], &row["matching"], &row["unaided_chosen"]),
        (&1.into(), &1.into(), &1.into())
    );
    settled
}

#[test]
fn live_trumpf_question_travels_as_plain_data_and_hides_the_bounds_until_answered() {
    use skat_app::{Action, Announcement, FocusAnswer, GameType, LiveKind};
    // The wire shape of the two-number answer the Godot frontend sends.
    assert_eq!(
        serde_json::to_value(FocusAnswer::Bounds { min: 1, max: 3 }).unwrap(),
        serde_json::json!({"Bounds": {"min": 1, "max": 3}})
    );
    assert_eq!(
        serde_json::to_string(&Command::StartLiveTrumpf).unwrap(),
        "\"StartLiveTrumpf\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let mut asked = false;
    'seeds: for seed in 1..400 {
        let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
        adapter.use_learning_file(temp_file("live-trumpf"));
        // Declare a Grand Hand with the first bid on offer, then play on.
        for _ in 0..200 {
            let v = view(&adapter);
            if v.opponent_to_move {
                assert!(adapter.start_opponent());
                finish_opponent(&mut adapter).expect("move applied");
                continue;
            }
            let plays = v
                .legal_actions
                .iter()
                .filter(|a| matches!(a, Action::Play(_)))
                .count();
            if v.declarer == Some(skat_app::PlayerId::HUMAN) && plays >= 2 {
                break;
            }
            let grand = Action::Announce(Announcement::plain(GameType::Grand));
            let next = [
                Action::Bid(18),
                Action::Hand,
                grand,
                Action::Hold,
                Action::Pass,
            ]
            .into_iter()
            .find(|a| v.legal_actions.contains(a));
            match next {
                Some(a) => {
                    if adapter.execute_json(&command(Command::Act(a))).is_err() {
                        continue 'seeds;
                    }
                }
                None => continue 'seeds,
            }
        }
        let v = view(&adapter);
        if v.declarer != Some(skat_app::PlayerId::HUMAN)
            || !v.current_trick.is_empty()
            || !v
                .contract
                .is_some_and(|c| c.game == GameType::Grand && !c.ouvert)
        {
            continue;
        }
        // The plain entry asks Abstich; the Trumpf entry the two bounds.
        adapter
            .execute_json(&command(Command::StartLiveAbstich))
            .unwrap();
        assert_eq!(open(&adapter).unwrap().kind, LiveKind::Abstich);
        adapter
            .execute_json(&command(Command::CloseLiveAbstich))
            .unwrap();
        adapter
            .execute_json(&command(Command::StartLiveTrumpf))
            .unwrap();
        let q = open(&adapter).unwrap();
        assert_eq!(q.kind, LiveKind::TrumpfLeft);
        let permitted = view(&adapter);
        for card in q.candidates.iter().copied() {
            adapter
                .execute_json(&command(Command::SelectLiveAbstich(q.boundary, card)))
                .unwrap();
            let selected = open(&adapter).unwrap();
            if selected.unsupported {
                continue;
            }
            let id = selected.id.unwrap();
            assert!(selected.trumpf_left.is_none() && selected.response.is_none());
            assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
            assert!(!adapter.live_abstich_json().contains("\"none_left\":true"));
            let settled = assert_live_observation_step(
                &mut adapter,
                id,
                FocusAnswer::Bounds { min: 0, max: 0 },
                skat_app::practice_catalogue::Observation::TrumpfCount,
                "trumpf_left_observation_responses",
            );
            assert!(settled.response.is_some() && settled.trumpf_left.is_some());
            let summary: serde_json::Value =
                serde_json::from_str(&adapter.learning_summary_json()).unwrap();
            assert!(summary["live_trumpf_left"][0]["presented"].as_u64() >= Some(1));
            assert_eq!(summary["live_trumpf_left"][0]["answered"], 1);
            assert_eq!(summary["live_augen_balance"][0]["presented"], 0);
            assert_eq!(
                adapter.live_practice_family_json(),
                Some("\"OpposingTrumpf\"".to_string())
            );
            asked = true;
            break 'seeds;
        }
    }
    assert!(asked, "no declarer Trumpf-lead decision reached");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn live_null_stay_question_travels_as_plain_data_and_hides_the_outcome_until_answered() {
    use skat_app::{Action, GameType, LiveAbstichAction, LiveKind};
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // An opponent's non-Ouvert Null, defended by the human before the declarer.
    let before_declarer = |v: &skat_app::TableView| {
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count();
        v.declarer.is_some_and(|d| d != skat_app::PlayerId::HUMAN)
            && plays >= 2
            && v.contract
                .is_some_and(|c| c.game == GameType::Null && !c.ouvert)
            && !v.current_trick.iter().any(|t| Some(t.player) == v.declarer)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| before_declarer(&s.view()));
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-null-stay"));
    {
        let permitted = view(&adapter);
        assert!(before_declarer(&permitted));
        adapter
            .execute_json(&command(Command::StartLiveAbstich))
            .unwrap();
        let q = open(&adapter).unwrap();
        assert_eq!(q.kind, LiveKind::NullStay);
        let mut found = None;
        for &card in &q.candidates {
            adapter
                .execute_json(&command(Command::SelectLiveAbstich(q.boundary, card)))
                .unwrap();
            let selected = open(&adapter).unwrap();
            if !selected.unsupported {
                found = Some(selected);
                break;
            }
        }
        let selected = found.expect("every legal card of this decision is supported");
        let id = selected.id.unwrap();
        assert_eq!(
            id.opponent,
            permitted.declarer.map(|_| id.opponent.unwrap())
        );
        assert!(selected.null_stay.is_none() && selected.response.is_none());
        assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
        assert!(!adapter.live_abstich_json().contains("\"outcome\""));
        adapter
            .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
            .unwrap();
        let shown = open(&adapter)
            .unwrap()
            .null_stay
            .expect("help reveals the evidence");
        assert_eq!(shown.card, id.card);
        adapter
            .execute_json(&command(Command::LiveAbstich(
                id,
                LiveAbstichAction::Answer(skat_app::FocusAnswer::Possible),
            )))
            .unwrap();
        assert!(open(&adapter).unwrap().response.is_some());
        assert_eq!(
            adapter.live_practice_family_json(),
            Some("\"NullDefender\"".to_string())
        );
        let summary: serde_json::Value =
            serde_json::from_str(&adapter.learning_summary_json()).unwrap();
        assert_eq!(summary["live_null_stay"][1]["presented"], 1);
    }
}

/// The first card of the last completed trick that follows a side suit.
fn side_card_on_table(v: &skat_app::TableView) -> Option<skat_app::Card> {
    let game = v.contract?.game;
    v.last_trick
        .as_ref()?
        .cards
        .iter()
        .map(|p| p.card)
        .find(|&c| matches!(game.follow(c), skat_app::Follow::Farbe(_)))
}

#[test]
fn live_public_reading_question_travels_as_plain_data_and_hides_the_evidence_until_answered() {
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind, Seat};
    assert_eq!(
        serde_json::to_string(&Command::StartLivePublicReading).unwrap(),
        "\"StartLivePublicReading\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // A lead of the human after a completed trick, non-Ouvert Farbspiel or Grand.
    let leads_later = |v: &skat_app::TableView| {
        v.legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count()
            >= 2
            && v.current_trick.is_empty()
            && v.tricks_played >= 1
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| {
        leads_later(&s.view()) && side_card_on_table(&s.view()).is_some()
    });
    let (mut adapter, mut direct) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-public-reading"));
    let permitted = view(&adapter);
    assert!(leads_later(&permitted));
    // The same steps on the adapter and a direct session (each with its own
    // session lineage) give the same plain data.
    adapter
        .execute_json(&command(Command::StartLivePublicReading))
        .unwrap();
    direct.execute(Command::StartLivePublicReading).unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::PublicReading);
    assert_eq!(q.candidates, direct.live_abstich().unwrap().candidates);
    let shown = side_card_on_table(&permitted).unwrap();
    let suit = shown.suit();
    adapter
        .execute_json(&command(Command::SelectLivePublicReading(
            q.boundary,
            suit,
            Seat::Hinterhand,
        )))
        .unwrap();
    let boundary = direct.live_abstich().unwrap().boundary;
    direct
        .execute(Command::SelectLivePublicReading(
            boundary,
            suit,
            Seat::Hinterhand,
        ))
        .unwrap();
    let selected = open(&adapter).unwrap();
    let id = selected.id.unwrap();
    let direct_id = direct.live_abstich().unwrap().id.unwrap();
    assert!(selected.public_reading.is_none() && selected.response.is_none());
    assert!(!adapter.live_abstich_json().contains("\"sharpened\""));
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    for action in [
        LiveAbstichAction::Help,
        LiveAbstichAction::Answer(FocusAnswer::Possible),
    ] {
        adapter
            .execute_json(&command(Command::LiveAbstich(id, action)))
            .unwrap();
        direct
            .execute(Command::LiveAbstich(direct_id, action))
            .unwrap();
        let (a, d) = (open(&adapter).unwrap(), direct.live_abstich().unwrap());
        assert!(a.public_reading.is_some());
        assert_eq!(
            (a.public_reading, a.response),
            (d.public_reading, d.response)
        );
    }
    assert!(open(&adapter).unwrap().response.is_some());
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"PublicReading\"".to_string())
    );
    // A stale boundary is refused.
    let stale = Command::SelectLivePublicReading(
        (q.boundary.0, q.boundary.1, q.boundary.2 + 1),
        suit,
        Seat::Vorhand,
    );
    assert!(adapter.execute_json(&command(stale)).is_err());
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_public_reading"][1]["presented"], 1);
    // A fresh session answering unaided is asked for the observation.
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-public-reading-step"));
    adapter
        .execute_json(&command(Command::StartLivePublicReading))
        .unwrap();
    let boundary = open(&adapter).unwrap().boundary;
    adapter
        .execute_json(&command(Command::SelectLivePublicReading(
            boundary,
            suit,
            Seat::Hinterhand,
        )))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let settled = assert_live_observation_step(
        &mut adapter,
        id,
        FocusAnswer::Possible,
        skat_app::practice_catalogue::Observation::Card(shown),
        "public_reading_observation_responses",
    );
    assert!(settled.response.is_some() && settled.public_reading.is_some());
}

#[test]
fn live_follow_suit_question_travels_as_plain_data_and_hides_the_evidence_until_answered() {
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind, Seat};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveFollowSuit).unwrap(),
        "\"StartLiveFollowSuit\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // A lead of the human in a non-Ouvert Farbspiel or Grand.
    let leads = |v: &skat_app::TableView| {
        v.legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count()
            >= 2
            && v.current_trick.is_empty()
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| {
        leads(&s.view()) && side_card_on_table(&s.view()).is_some()
    });
    let (mut adapter, mut direct) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-follow-suit"));
    let permitted = view(&adapter);
    assert!(leads(&permitted));
    // The same steps on the adapter and a direct session (each with its own
    // session lineage) give the same plain data.
    adapter
        .execute_json(&command(Command::StartLiveFollowSuit))
        .unwrap();
    direct.execute(Command::StartLiveFollowSuit).unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::FollowSuit);
    assert_eq!(q.candidates, direct.live_abstich().unwrap().candidates);
    let shown = side_card_on_table(&permitted).unwrap();
    let suit = shown.suit();
    let own = permitted.players[0].seat;
    let seat = Seat::from_index(own.index() + 1);
    let third = Seat::from_index(own.index() + 2);
    adapter
        .execute_json(&command(Command::SelectLiveFollowSuit(
            q.boundary, suit, seat,
        )))
        .unwrap();
    let boundary = direct.live_abstich().unwrap().boundary;
    direct
        .execute(Command::SelectLiveFollowSuit(boundary, suit, seat))
        .unwrap();
    let selected = open(&adapter).unwrap();
    let id = selected.id.unwrap();
    let direct_id = direct.live_abstich().unwrap().id.unwrap();
    assert!(selected.follow_suit.is_none() && selected.response.is_none());
    assert!(!adapter.live_abstich_json().contains("\"unseen\""));
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    for action in [
        LiveAbstichAction::Help,
        LiveAbstichAction::Answer(FocusAnswer::Possible),
    ] {
        adapter
            .execute_json(&command(Command::LiveAbstich(id, action)))
            .unwrap();
        direct
            .execute(Command::LiveAbstich(direct_id, action))
            .unwrap();
        let (a, d) = (open(&adapter).unwrap(), direct.live_abstich().unwrap());
        assert!(a.follow_suit.is_some());
        assert_eq!((a.follow_suit, a.response), (d.follow_suit, d.response));
    }
    assert!(open(&adapter).unwrap().response.is_some());
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"FollowSuit\"".to_string())
    );
    // A stale boundary is refused.
    let stale =
        Command::SelectLiveFollowSuit((q.boundary.0, q.boundary.1, q.boundary.2 + 1), suit, third);
    assert!(adapter.execute_json(&command(stale)).is_err());
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_follow_suit"][1]["presented"], 1);
    // A fresh session answering unaided is asked for the observation.
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-follow-suit-step"));
    adapter
        .execute_json(&command(Command::StartLiveFollowSuit))
        .unwrap();
    let boundary = open(&adapter).unwrap().boundary;
    adapter
        .execute_json(&command(Command::SelectLiveFollowSuit(
            boundary, suit, seat,
        )))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let settled = assert_live_observation_step(
        &mut adapter,
        id,
        FocusAnswer::Possible,
        skat_app::practice_catalogue::Observation::Card(shown),
        "follow_suit_observation_responses",
    );
    assert!(settled.response.is_some() && settled.follow_suit.is_some());
}

#[test]
fn live_trick_news_question_travels_as_plain_data_and_hides_the_evidence_until_answered() {
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveTrickNews).unwrap(),
        "\"StartLiveTrickNews\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // A later lead of the human in a non-Ouvert Farbspiel or Grand.
    let leads = |v: &skat_app::TableView| {
        v.legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count()
            >= 2
            && v.current_trick.is_empty()
            && v.tricks_played > 0
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    // The first trick, in which another player failed to follow: some news.
    let proved_void = |v: &skat_app::TableView| {
        let (Some(c), Some(t)) = (v.contract, &v.last_trick) else {
            return false;
        };
        let led = c.game.follow(t.cards[0].card);
        v.tricks_played == 1
            && t.cards[1..]
                .iter()
                .any(|p| p.player != skat_app::PlayerId::HUMAN && c.game.follow(p.card) != led)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| {
        leads(&s.view()) && proved_void(&s.view())
    });
    let (mut adapter, mut direct) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trick-news"));
    let permitted = view(&adapter);
    let shown = permitted.last_trick.as_ref().unwrap().cards[0].card;
    assert!(leads(&permitted));
    adapter
        .execute_json(&command(Command::StartLiveTrickNews))
        .unwrap();
    direct.execute(Command::StartLiveTrickNews).unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::TrickNews);
    assert!(q.candidates.is_empty() && q.trick_news.is_none() && q.response.is_none());
    assert!(!adapter.live_abstich_json().contains("\"new_voids\""));
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    let id = q.id.unwrap();
    let direct_id = direct.live_abstich().unwrap().id.unwrap();
    for action in [
        LiveAbstichAction::Help,
        LiveAbstichAction::Answer(FocusAnswer::Count(0)),
    ] {
        adapter
            .execute_json(&command(Command::LiveAbstich(id, action)))
            .unwrap();
        direct
            .execute(Command::LiveAbstich(direct_id, action))
            .unwrap();
        let (a, d) = (open(&adapter).unwrap(), direct.live_abstich().unwrap());
        assert!(a.trick_news.is_some());
        assert_eq!((a.trick_news, a.response), (d.trick_news, d.response));
    }
    assert!(open(&adapter).unwrap().response.is_some());
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"TrickNews\"".to_string())
    );
    // A stale identity is refused.
    let mut stale = id;
    stale.actions += 1;
    assert!(
        adapter
            .execute_json(&command(Command::LiveAbstich(
                stale,
                LiveAbstichAction::Help
            )))
            .is_err()
    );
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_trick_news"][1]["presented"], 1);
    // A fresh session answering unaided is asked for the observation.
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trick-news-step"));
    adapter
        .execute_json(&command(Command::StartLiveTrickNews))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let settled = assert_live_observation_step(
        &mut adapter,
        id,
        FocusAnswer::Count(1),
        skat_app::practice_catalogue::Observation::Card(shown),
        "trick_news_observation_responses",
    );
    assert!(settled.response.is_some() && settled.trick_news.is_some());
}

#[test]
fn live_trick_safety_question_travels_as_plain_data_and_hides_the_outcome_until_answered() {
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveTrickSafety).unwrap(),
        "\"StartLiveTrickSafety\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // The human declares a non-Ouvert Farbspiel or Grand and plays first or second.
    let declarer_early = |v: &skat_app::TableView| {
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count();
        v.declarer == Some(skat_app::PlayerId::HUMAN)
            && plays >= 2
            && v.current_trick.len() < 2
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| declarer_early(&s.view()));
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trick-safety"));
    let permitted = view(&adapter);
    assert!(declarer_early(&permitted));
    // The default question stays Abstich; the learner chooses the other one.
    adapter
        .execute_json(&command(Command::StartLiveAbstich))
        .unwrap();
    assert_eq!(open(&adapter).unwrap().kind, LiveKind::Abstich);
    adapter
        .execute_json(&command(Command::CloseLiveAbstich))
        .unwrap();
    adapter
        .execute_json(&command(Command::StartLiveTrickSafety))
        .unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::TrickSafety);
    let mut found = None;
    for &card in &q.candidates {
        adapter
            .execute_json(&command(Command::SelectLiveAbstich(q.boundary, card)))
            .unwrap();
        let selected = open(&adapter).unwrap();
        if !selected.unsupported {
            found = Some(selected);
            break;
        }
    }
    let id = found.expect("a supported candidate").id.unwrap();
    let selected = open(&adapter).unwrap();
    assert!(selected.trick_safety.is_none() && selected.response.is_none());
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    assert!(!adapter.live_abstich_json().contains("\"higher\""));
    adapter
        .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
        .unwrap();
    assert!(open(&adapter).unwrap().trick_safety.is_some());
    adapter
        .execute_json(&command(Command::LiveAbstich(
            id,
            LiveAbstichAction::Answer(FocusAnswer::Possible),
        )))
        .unwrap();
    assert!(open(&adapter).unwrap().response.is_some());
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"TrickSafety\"".to_string())
    );
    // A stale boundary is refused.
    let stale = Command::SelectLiveAbstich(
        (q.boundary.0, q.boundary.1, q.boundary.2 + 1),
        q.candidates[0],
    );
    assert!(adapter.execute_json(&command(stale)).is_err());
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_trick_safety"][1]["presented"], 1);
    // Unaided, the observation step follows (#692).
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trick-safety-step"));
    adapter
        .execute_json(&command(Command::StartLiveTrickSafety))
        .unwrap();
    adapter
        .execute_json(&command(Command::SelectLiveAbstich(
            open(&adapter).unwrap().boundary,
            id.card,
        )))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let settled = assert_live_observation_step(
        &mut adapter,
        id,
        FocusAnswer::Possible,
        skat_app::practice_catalogue::Observation::SeatOrder,
        "trick_safety_observation_responses",
    );
    assert!(settled.response.is_some() && settled.trick_safety.is_some());
}

#[test]
fn live_trumpf_range_question_travels_as_plain_data_and_hides_the_range_until_answered() {
    use skat_app::practice_catalogue::{RangeBound, RangeSeat};
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind, LiveRange};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveTrumpfRange).unwrap(),
        "\"StartLiveTrumpfRange\""
    );
    let range = LiveRange {
        whose: RangeSeat::Partner,
        bound: RangeBound::Largest,
    };
    assert_eq!(
        serde_json::to_string(&Command::SelectLiveTrumpfRange((1, 2, 3), range)).unwrap(),
        "{\"SelectLiveTrumpfRange\":[[1,2,3],{\"whose\":\"Partner\",\"bound\":\"Largest\"}]}"
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // The human defends and leads a non-Ouvert Farbspiel or Grand trick.
    let leads = |v: &skat_app::TableView| {
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count();
        plays >= 2
            && v.current_trick.is_empty()
            && v.declarer.is_some_and(|d| !d.is_human())
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| leads(&s.view()));
    let (mut adapter, mut session) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trumpf-range"));
    let permitted = view(&adapter);
    assert!(leads(&permitted));
    // The default question stays Abstich; the learner chooses the other one.
    same(&mut adapter, &mut session, Command::StartLiveAbstich).unwrap();
    assert_eq!(open(&adapter).unwrap().kind, LiveKind::Abstich);
    same(&mut adapter, &mut session, Command::CloseLiveAbstich).unwrap();
    adapter
        .execute_json(&command(Command::StartLiveTrumpfRange))
        .unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::TrumpfRange);
    assert!(!q.unsupported && q.candidates.is_empty());
    adapter
        .execute_json(&command(Command::SelectLiveTrumpfRange(q.boundary, range)))
        .unwrap();
    let selected = open(&adapter).unwrap();
    let id = selected.id.unwrap();
    assert_eq!(id.range, Some(range));
    assert!(selected.trumpf_range.is_none() && selected.response.is_none());
    assert!(!adapter.live_abstich_json().contains("\"unseen\""));
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    adapter
        .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
        .unwrap();
    let shown = open(&adapter).unwrap().trumpf_range.unwrap();
    adapter
        .execute_json(&command(Command::LiveAbstich(
            id,
            LiveAbstichAction::Answer(FocusAnswer::Count(shown.max)),
        )))
        .unwrap();
    assert_eq!(
        open(&adapter).unwrap().response,
        Some(skat_app::MechanismResponse::Correct)
    );
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"TrumpfRange\"".to_string())
    );
    // A stale boundary is refused.
    let stale =
        Command::SelectLiveTrumpfRange((q.boundary.0, q.boundary.1, q.boundary.2 + 1), range);
    assert!(adapter.execute_json(&command(stale)).is_err());
    adapter.start_focus_from_live().unwrap();
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_trumpf_range"][1]["presented"], 1);
    // A fresh session answering unaided is asked for the observation.
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trumpf-range-step"));
    adapter
        .execute_json(&command(Command::StartLiveTrumpfRange))
        .unwrap();
    let q = open(&adapter).unwrap();
    adapter
        .execute_json(&command(Command::SelectLiveTrumpfRange(q.boundary, range)))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let settled = assert_live_observation_step(
        &mut adapter,
        id,
        FocusAnswer::Count(0),
        skat_app::practice_catalogue::Observation::TrumpfCount,
        "trumpf_range_observation_responses",
    );
    assert!(settled.response.is_some() && settled.trumpf_range.is_some());
}

#[test]
fn live_augen_target_question_travels_as_plain_data_and_hides_the_bound_until_answered() {
    use skat_app::practice_catalogue::TargetSide;
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind, LiveTarget};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveAugenTarget).unwrap(),
        "\"StartLiveAugenTarget\""
    );
    let target = LiveTarget {
        side: TargetSide::Defenders,
        threshold: 31,
    };
    assert_eq!(
        serde_json::to_string(&Command::SelectLiveAugenTarget((1, 2, 3), target)).unwrap(),
        "{\"SelectLiveAugenTarget\":[[1,2,3],{\"side\":\"Defenders\",\"threshold\":31}]}"
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // The human leads a later trick of a non-Ouvert Farbspiel or Grand.
    let leads = |v: &skat_app::TableView| {
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count();
        plays >= 2
            && v.current_trick.is_empty()
            && v.tricks_played > 0
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| leads(&s.view()));
    let (mut adapter, mut session) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-augen-target"));
    let permitted = view(&adapter);
    assert!(leads(&permitted));
    // The default question stays Abstich; the learner chooses the other one.
    same(&mut adapter, &mut session, Command::StartLiveAbstich).unwrap();
    assert_eq!(open(&adapter).unwrap().kind, LiveKind::Abstich);
    same(&mut adapter, &mut session, Command::CloseLiveAbstich).unwrap();
    adapter
        .execute_json(&command(Command::StartLiveAugenTarget))
        .unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::AugenTarget);
    assert!(!q.unsupported && q.candidates.is_empty());
    adapter
        .execute_json(&command(Command::SelectLiveAugenTarget(q.boundary, target)))
        .unwrap();
    let selected = open(&adapter).unwrap();
    let id = selected.id.unwrap();
    assert_eq!(id.target, Some(target));
    assert!(selected.augen_target.is_none() && selected.response.is_none());
    assert!(!adapter.live_abstich_json().contains("\"proven\""));
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    adapter
        .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
        .unwrap();
    assert!(open(&adapter).unwrap().augen_target.is_some());
    adapter
        .execute_json(&command(Command::LiveAbstich(
            id,
            LiveAbstichAction::Answer(FocusAnswer::Possible),
        )))
        .unwrap();
    assert!(open(&adapter).unwrap().response.is_some());
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"AugenTarget\"".to_string())
    );
    // A stale boundary is refused.
    let stale =
        Command::SelectLiveAugenTarget((q.boundary.0, q.boundary.1, q.boundary.2 + 1), target);
    assert!(adapter.execute_json(&command(stale)).is_err());
    adapter.start_focus_from_live().unwrap();
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_augen_target"][1]["presented"], 1);
}

#[test]
fn live_augen_target_observation_step_hides_the_bound_until_settled() {
    use skat_app::practice_catalogue::{Observation, TargetSide};
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveTarget};
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let leads = |v: &skat_app::TableView| {
        let plays = v
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count();
        plays >= 2
            && v.current_trick.is_empty()
            && v.tricks_played > 0
            && v.contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| leads(&s.view()));
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-augen-target-step"));
    adapter
        .execute_json(&command(Command::StartLiveAugenTarget))
        .unwrap();
    let q = open(&adapter).unwrap();
    let target = LiveTarget {
        side: TargetSide::Defenders,
        threshold: 90,
    };
    adapter
        .execute_json(&command(Command::SelectLiveAugenTarget(q.boundary, target)))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let early = LiveAbstichAction::Observe(Observation::OwnHand);
    assert!(
        adapter
            .execute_json(&command(Command::LiveAbstich(id, early)))
            .is_err(),
        "no step before the answer"
    );
    adapter
        .execute_json(&command(Command::LiveAbstich(
            id,
            LiveAbstichAction::Answer(FocusAnswer::Possible),
        )))
        .unwrap();
    let settled = assert_augen_observation_step(
        &mut adapter,
        id,
        Observation::OwnHand,
        "augen_target_observation_responses",
    );
    // The own hand bounds the unplayed Augen unless the proven ones suffice.
    let bound = serde_json::to_value(settled.augen_target.unwrap()).unwrap();
    let reached = bound["status"] == "Reached";
    assert_eq!(settled.observation.unwrap().matching, !reached);
}

#[test]
fn live_trumpf_standing_question_travels_as_plain_data_and_hides_the_counts_until_answered() {
    use skat_app::{Action, FocusAnswer, GameType, LiveAbstichAction, LiveKind};
    assert_eq!(
        serde_json::to_string(&Command::StartLiveTrumpfStanding).unwrap(),
        "\"StartLiveTrumpfStanding\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    // The human declares a non-Ouvert Farbspiel or Grand, leads and holds a Trumpf.
    let declarer_lead = |v: &skat_app::TableView| {
        v.declarer == Some(skat_app::PlayerId::HUMAN)
            && v.current_trick.is_empty()
            && v.legal_actions
                .iter()
                .filter(|a| matches!(a, Action::Play(_)))
                .count()
                >= 2
            && v.contract.is_some_and(|c| {
                c.game != GameType::Null
                    && !c.ouvert
                    && v.legal_actions
                        .iter()
                        .any(|a| matches!(a, Action::Play(card) if c.game.is_trump(*card)))
            })
    };
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| declarer_lead(&s.view()));
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trumpf-standing"));
    let permitted = view(&adapter);
    assert!(declarer_lead(&permitted));
    adapter
        .execute_json(&command(Command::StartLiveTrumpfStanding))
        .unwrap();
    let q = open(&adapter).unwrap();
    assert_eq!(q.kind, LiveKind::TrumpfStanding);
    adapter
        .execute_json(&command(Command::SelectLiveAbstich(
            q.boundary,
            q.candidates[0],
        )))
        .unwrap();
    let selected = open(&adapter).unwrap();
    let id = selected.id.unwrap();
    assert!(!selected.unsupported);
    assert!(selected.trumpf_standing.is_none() && selected.response.is_none());
    assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
    assert!(!adapter.live_abstich_json().contains("\"none_above\""));
    adapter
        .execute_json(&command(Command::LiveAbstich(id, LiveAbstichAction::Help)))
        .unwrap();
    let shown = open(&adapter).unwrap().trumpf_standing.unwrap();
    adapter
        .execute_json(&command(Command::LiveAbstich(
            id,
            LiveAbstichAction::Answer(FocusAnswer::Bounds {
                min: shown.min,
                max: shown.max,
            }),
        )))
        .unwrap();
    assert_eq!(
        open(&adapter).unwrap().response,
        Some(skat_app::MechanismResponse::Correct)
    );
    assert_eq!(
        adapter.live_practice_family_json(),
        Some("\"TrumpfStanding\"".to_string())
    );
    // A stale boundary is refused.
    let stale = Command::SelectLiveAbstich(
        (q.boundary.0, q.boundary.1, q.boundary.2 + 1),
        q.candidates[0],
    );
    assert!(adapter.execute_json(&command(stale)).is_err());
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_trumpf_standing"][1]["presented"], 1);
    // A fresh session answering unaided is asked for the observation.
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-trumpf-standing-step"));
    adapter
        .execute_json(&command(Command::StartLiveTrumpfStanding))
        .unwrap();
    let q = open(&adapter).unwrap();
    adapter
        .execute_json(&command(Command::SelectLiveAbstich(
            q.boundary,
            q.candidates[0],
        )))
        .unwrap();
    let id = open(&adapter).unwrap().id.unwrap();
    let settled = assert_live_observation_step(
        &mut adapter,
        id,
        FocusAnswer::Bounds { min: 0, max: 0 },
        skat_app::practice_catalogue::Observation::TrumpfCount,
        "trumpf_standing_observation_responses",
    );
    assert!(settled.response.is_some() && settled.trumpf_standing.is_some());
}

#[test]
fn live_compare_is_the_session_view_offered_once_the_played_trick_is_complete() {
    use skat_app::{FocusAnswer, LiveAbstichAction, LiveKind};
    let mut found = false;
    for seed in 21..120 {
        let mut adapter = Adapter::new(&json(&config(seed))).unwrap();
        let mut session = Session::new(config(seed));
        session.offer_live_observation_step();
        to_card_choice(&mut adapter, &mut session);
        assert_eq!(adapter.live_compare_json(), "null");
        same(&mut adapter, &mut session, Command::StartLiveAbstich).unwrap();
        let open: skat_app::LiveAbstichView =
            serde_json::from_str::<Option<_>>(&adapter.live_abstich_json())
                .unwrap()
                .unwrap();
        let mut played = None;
        for &card in &open.candidates {
            let wire = Command::SelectLiveAbstich(open.boundary, card);
            let direct = Command::SelectLiveAbstich(session.live_abstich().unwrap().boundary, card);
            both(&mut adapter, &mut session, wire, direct).unwrap();
            let selected: skat_app::LiveAbstichView =
                serde_json::from_str::<Option<_>>(&adapter.live_abstich_json())
                    .unwrap()
                    .unwrap();
            let Some(id) = selected.id.filter(|id| id.opponent.is_some()) else {
                continue;
            };
            let direct_id = session.live_abstich().unwrap().id.unwrap();
            if id.kind == LiveKind::NextLead {
                continue;
            }
            let answer = LiveAbstichAction::Answer(FocusAnswer::Possible);
            let direct = Command::LiveAbstich(direct_id, answer);
            both(
                &mut adapter,
                &mut session,
                Command::LiveAbstich(id, answer),
                direct,
            )
            .unwrap();
            if session
                .live_abstich()
                .unwrap()
                .observation
                .is_some_and(|o| o.pending)
            {
                let skip = LiveAbstichAction::Skip;
                let direct = Command::LiveAbstich(direct_id, skip);
                both(
                    &mut adapter,
                    &mut session,
                    Command::LiveAbstich(id, skip),
                    direct,
                )
                .unwrap();
            }
            played = Some(card);
            break;
        }
        let Some(card) = played else { continue };
        same(&mut adapter, &mut session, Command::CloseLiveAbstich).unwrap();
        assert_eq!(adapter.live_compare_json(), "null");
        same(
            &mut adapter,
            &mut session,
            Command::Act(skat_app::Action::Play(card)),
        )
        .unwrap();
        settle(&mut adapter, &mut session);
        let wire: skat_app::LiveCompareView =
            serde_json::from_str::<Option<_>>(&adapter.live_compare_json())
                .unwrap()
                .expect("comparison offered");
        assert_eq!(
            plain(&adapter.live_compare_json()),
            plain(&serde_json::to_string(&session.live_compare()).unwrap())
        );
        assert_eq!((wire.id.card, wire.trick.len()), (card, 3));
        assert!(wire.trick.iter().any(|&(_, c)| c == card));
        // Reading it changes nothing.
        let table = adapter.view_json();
        assert_eq!(adapter.live_compare_json(), adapter.live_compare_json());
        assert_eq!(adapter.view_json(), table);
        found = true;
        break;
    }
    assert!(found, "no supported live question in 99 seeds");
}

/// #576: a recorded decision opens its supported question through the
/// adapter; the wire equals the direct `ReplayCoach` and nothing is stored.
#[test]
fn replayed_question_equals_the_direct_result_and_stores_nothing() {
    let mut recording: skat_app::GameRecording = serde_json::from_str(include_str!(
        "../../skat-app/tests/fixtures/recordings/herz.json"
    ))
    .unwrap();
    recording.context.number = 2;
    recording.context.dealer = skat_app::PlayerId(0);
    let dir = temp_file("replay-question").with_file_name("question.json");
    std::fs::write(&dir, serde_json::to_vec(&recording).unwrap()).unwrap();
    let history_path = temp_file("replay-question-history");
    let mut adapter = Adapter::new(&json(&config(5))).unwrap();
    adapter.use_learning_file(history_path.clone());
    adapter.open_recording(&dir).unwrap();
    let mut direct =
        skat_app::ReplayCoach::open(&recording, skat_app::Budget::INTERACTIVE).unwrap();
    let summary = adapter.learning_summary_json();
    let live = view(&adapter);
    let mut settled = 0;
    for i in 0..direct.decisions().len() {
        adapter.replay_select(Some(i)).unwrap();
        direct.select(Some(i));
        let wire = coach_json(&adapter);
        assert_eq!(wire["coach"], serde_json::to_value(direct.view()).unwrap());
        if wire["coach"]["question_offer"].is_null() {
            assert!(!adapter.replay_question_open().unwrap());
            continue;
        }
        assert!(
            wire["coach"]["question"].is_null(),
            "closed until requested"
        );
        assert!(adapter.replay_question_open().unwrap());
        assert!(direct.open_question());
        let answer = if wire["coach"]["question_offer"] == "NextLead" {
            r#"{"Answer":{"NextLead":{"leader":"Vorhand","declarer_position":1}}}"#
        } else {
            r#"{"Answer":"Possible"}"#
        };
        assert!(
            !adapter
                .replay_question_respond("\"Observe\"")
                .is_ok_and(|b| b)
        );
        assert!(adapter.replay_question_respond(answer).unwrap());
        assert!(direct.respond_question(serde_json::from_str(answer).unwrap()));
        let wire = coach_json(&adapter);
        assert_eq!(wire["coach"], serde_json::to_value(direct.view()).unwrap());
        assert!(!wire["coach"]["question"]["response"].is_null());
        assert!(adapter.replay_question_respond("\"Close\"").unwrap());
        assert!(coach_json(&adapter)["coach"]["question"].is_null());
        settled += 1;
    }
    assert!(settled >= 2, "next lead and Abstich are offered");
    assert_eq!(adapter.learning_summary_json(), summary);
    assert_eq!(view(&adapter), live);
    assert!(
        !history_path.exists()
            || skat_app::LearningHistory::open_local(&history_path)
                .unwrap()
                .live_abstich_entries()
                .is_empty()
    );
}

#[test]
fn live_partner_lead_question_travels_as_plain_data_and_hides_the_class_until_answered() {
    assert_eq!(
        serde_json::to_string(&Command::StartLivePartnerLead).unwrap(),
        "\"StartLivePartnerLead\""
    );
    let open = |adapter: &Adapter| -> Option<skat_app::LiveAbstichView> {
        serde_json::from_str(&adapter.live_abstich_json()).unwrap()
    };
    let mut asked = false;
    'seeds: for seed in 21..80 {
        let long = SessionConfig {
            series: SeriesLength::Fixed(12),
            ..config(seed)
        };
        let mut adapter = Adapter::new(&json(&long)).unwrap();
        adapter.use_learning_file(temp_file("live-partner-lead"));
        for _ in 0..40 {
            for _ in 0..2000 {
                let v = view(&adapter);
                if v.opponent_to_move {
                    assert!(adapter.start_opponent());
                    finish_opponent(&mut adapter).expect("move applied");
                    continue;
                }
                let plays = v
                    .legal_actions
                    .iter()
                    .filter(|a| matches!(a, skat_app::Action::Play(_)))
                    .count();
                if plays >= 2 {
                    break;
                }
                let next = if v.legal_actions.contains(&skat_app::Action::Pass) {
                    Command::Act(skat_app::Action::Pass)
                } else {
                    match v.legal_actions.first() {
                        Some(&a) => Command::Act(a),
                        None => Command::NextGame,
                    }
                };
                if adapter.execute_json(&command(next)).is_err() {
                    break 'seeds;
                }
            }
            let table = view(&adapter);
            let leads = table.current_trick.is_empty()
                && table
                    .declarer
                    .is_some_and(|d| d != skat_app::PlayerId::HUMAN)
                && table
                    .contract
                    .is_some_and(|c| !c.ouvert && c.game != skat_app::GameType::Null);
            if leads {
                // The plain entry keeps asking Abstich; the partner entry the lead.
                adapter
                    .execute_json(&command(Command::StartLiveAbstich))
                    .unwrap();
                assert_eq!(open(&adapter).unwrap().kind, skat_app::LiveKind::Abstich);
                adapter
                    .execute_json(&command(Command::CloseLiveAbstich))
                    .unwrap();
                adapter
                    .execute_json(&command(Command::StartLivePartnerLead))
                    .unwrap();
                let q = open(&adapter).unwrap();
                assert_eq!(q.kind, skat_app::LiveKind::PartnerLead);
                adapter
                    .execute_json(&command(Command::SelectLiveAbstich(
                        q.boundary,
                        q.candidates[0],
                    )))
                    .unwrap();
                let selected = open(&adapter).unwrap();
                let id = selected.id.unwrap();
                assert!(selected.partner_lead.is_none() && selected.response.is_none());
                assert_eq!(view(&adapter).legal_actions, table.legal_actions);
                assert!(!adapter.live_abstich_json().contains("\"partner_lead\":\""));
                let settled = assert_live_observation_step(
                    &mut adapter,
                    id,
                    skat_app::FocusAnswer::Possible,
                    skat_app::practice_catalogue::Observation::SeatOrder,
                    "partner_lead_observation_responses",
                );
                assert!(settled.response.is_some());
                assert!(settled.partner_lead.is_some());
                let summary: serde_json::Value =
                    serde_json::from_str(&adapter.learning_summary_json()).unwrap();
                assert_eq!(summary["live_partner_lead"][0]["presented"], 1);
                assert_eq!(summary["live_next_lead"][0]["presented"], 0);
                assert_eq!(
                    adapter.live_practice_family_json(),
                    Some("\"PartnerLead\"".to_string())
                );
                asked = true;
                break 'seeds;
            }
            let v = view(&adapter);
            let Some(&play) = v
                .legal_actions
                .iter()
                .find(|a| matches!(a, skat_app::Action::Play(_)))
            else {
                break;
            };
            adapter.execute_json(&command(Command::Act(play))).unwrap();
        }
    }
    assert!(asked, "no defender lead decision reached");
}

/// Fresh side-Ass position (#587): offered only after a settled side-Ass
/// catalogue session, answered through the same commands, stored apart from
/// the catalogue and reopened from the saved file.
#[test]
fn fresh_side_ass_position_is_offered_after_the_catalogue_session() {
    let path = temp_file("fresh-side-ass");
    let mut adapter = Adapter::new(&json(&config(5))).unwrap();
    adapter.use_learning_file(path.clone());
    let wire =
        serde_json::to_string(&skat_app::practice_catalogue::PracticeFamily::SideCardVulnerability)
            .unwrap();
    assert!(matches!(
        adapter.start_fresh_position(),
        Err(AdapterError::NoTraining)
    ));
    adapter.start_focus(&wire).unwrap();
    let catalogue = adapter.focus_view_json().unwrap();
    // Unsettled: refused, the catalogue position stays.
    assert!(adapter.start_fresh_position().is_err());
    assert_eq!(adapter.focus_view_json().unwrap(), catalogue);
    adapter.focus_command_json(r#""Skip""#).unwrap();
    adapter.start_fresh_position().unwrap();
    let view: serde_json::Value =
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
    assert!(view["fresh"]["seed"].is_u64() && view["feedback"].is_null());
    assert_eq!(view["family"], "SideCardVulnerability");
    adapter.focus_command_json(r#""Help""#).unwrap();
    adapter.focus_command_json(r#""Skip""#).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved["fresh"].as_array().unwrap().len(), 3);
    assert_eq!(saved["fresh"][0]["source"], view["fresh"]);
    // A fresh session offers no further fresh session; Next moves on.
    assert!(adapter.start_fresh_position().is_err());
    adapter.focus_command_json(r#""Next""#).unwrap();
    let next: serde_json::Value =
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
    assert_ne!(next["fresh"], view["fresh"]);
    // The saved entries load and reopen.
    let history = skat_app::LearningHistory::open_local(&path).unwrap();
    assert!(
        history
            .fresh_entries()
            .iter()
            .all(|e| e.source.reopen().is_some())
    );
}

/// Fresh positions of the Null declarer, partner overtaking, Augen balance,
/// next lead and Drücken themes (#642): offered after a settled catalogue
/// session, own history entries naming the family, reopened from the file.
#[test]
fn fresh_positions_of_further_themes_are_offered() {
    use skat_app::practice_catalogue::PracticeFamily as F;
    let path = temp_file("fresh-themes");
    let mut adapter = Adapter::new(&json(&config(5))).unwrap();
    adapter.use_learning_file(path.clone());
    let game = adapter.view_json();
    let parse = |adapter: &Adapter| -> serde_json::Value {
        serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap()
    };
    let families = [
        F::NullOvertaking,
        F::PartnerOvertaking,
        F::AugenBalance,
        F::NextLead,
        F::Druecken,
        F::NullDefender,
        F::NullExposure,
        F::TrickNews,
        F::FollowSuit,
    ];
    for family in families {
        adapter
            .start_focus(&serde_json::to_string(&family).unwrap())
            .unwrap();
        let catalogue = parse(&adapter);
        assert!(catalogue.get("fresh_offer").is_none());
        assert!(adapter.start_fresh_position().is_err());
        adapter.focus_command_json(r#""Skip""#).unwrap();
        assert_eq!(parse(&adapter)["fresh_offer"], true);
        adapter.start_fresh_position().unwrap();
        let view = parse(&adapter);
        assert_eq!(view["family"], serde_json::json!(family));
        assert_eq!(view["fresh"]["family"], view["family"]);
        assert!(view["feedback"].is_null() && view.get("fresh_offer").is_none());
        adapter.focus_command_json(r#""Help""#).unwrap();
        let helped = parse(&adapter)["feedback"].clone();
        adapter.focus_command_json(r#""Skip""#).unwrap();
        assert_eq!(parse(&adapter)["feedback"], helped);
        adapter.stop_training();
        assert_eq!(adapter.view_json(), game, "unchanged game");
    }
    let history = skat_app::LearningHistory::open_local(&path).unwrap();
    for family in families {
        let own: Vec<_> = history
            .fresh_entries()
            .iter()
            .filter(|e| e.source.family == family)
            .collect();
        assert_eq!(own.len(), 3, "{family:?}");
        assert!(own.iter().all(|e| e.source.reopen().is_some()));
    }
}

#[test]
fn fresh_registered_families_open_and_reopen() {
    use skat_app::practice_catalogue::PracticeFamily as F;
    for family in [
        F::OpposingTrumpf,
        F::TrumpfStanding,
        F::AugenTarget,
        F::TrumpfRange,
        F::PublicReading,
        F::TrickSafety,
        F::PartnerLead,
        F::RemainingTrumpf,
        F::ProvenVoid,
    ] {
        let path = temp_file(&format!("fresh-{family:?}"));
        let mut adapter = Adapter::new(&json(&config(5))).unwrap();
        adapter.use_learning_file(path.clone());
        let game = adapter.view_json();
        adapter
            .start_focus(&serde_json::to_string(&family).unwrap())
            .unwrap();
        assert!(adapter.start_fresh_position().is_err());
        adapter.focus_command_json(r#""Skip""#).unwrap();
        adapter.start_fresh_position().unwrap();
        let view: serde_json::Value =
            serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap();
        assert_eq!(view["family"], serde_json::to_value(family).unwrap());
        assert!(view["feedback"].is_null());
        adapter.focus_command_json(r#""Help""#).unwrap();
        adapter.focus_command_json(r#""Skip""#).unwrap();
        adapter.stop_training();
        assert_eq!(adapter.view_json(), game);
        let history = skat_app::LearningHistory::open_local(&path).unwrap();
        assert_eq!(history.fresh_entries().len(), 3);
        assert!(
            history
                .fresh_entries()
                .iter()
                .all(|e| e.source.reopen().is_some())
        );
    }
}

/// Fresh pre-play positions (#679): offered after a settled catalogue
/// session, the exact answer is scored over the wire, Retry shows the same
/// position, Next another one of the family; entries reopen from the file.
#[test]
fn fresh_pre_play_positions_are_offered_scored_and_reopened() {
    use skat_app::practice_catalogue::PracticeFamily as F;
    for (family, task) in [
        (F::HandStructure, "fresh-hand-structure"),
        (F::GameValue, "fresh-game-value"),
    ] {
        let path = temp_file(task);
        let mut adapter = Adapter::new(&json(&config(5))).unwrap();
        adapter.use_learning_file(path.clone());
        let game = adapter.view_json();
        let parse = |adapter: &Adapter| -> serde_json::Value {
            serde_json::from_str(&adapter.focus_view_json().unwrap()).unwrap()
        };
        adapter
            .start_focus(&serde_json::to_string(&family).unwrap())
            .unwrap();
        assert!(adapter.start_fresh_position().is_err());
        adapter.focus_command_json(r#""Skip""#).unwrap();
        assert_eq!(parse(&adapter)["fresh_offer"], true);
        adapter.start_fresh_position().unwrap();
        let first = parse(&adapter);
        assert_eq!(first["family"], serde_json::json!(family));
        assert_eq!(first["entry"]["task"]["id"], task);
        assert!(first["feedback"].is_null());
        let source: skat_app::FreshSource = serde_json::from_value(first["fresh"].clone()).unwrap();
        let exact = source.reopen().unwrap().position().feedback();
        let answer = serde_json::json!({"Answer": skat_app::focus_expected(&exact).unwrap()});
        adapter.focus_command_json(&answer.to_string()).unwrap();
        let settled = parse(&adapter);
        assert_eq!(
            settled["entry"]["action"]["Answer"]["given"],
            settled["entry"]["action"]["Answer"]["expected"]
        );
        adapter.focus_command_json(r#""Retry""#).unwrap();
        assert_eq!(parse(&adapter)["fresh"], first["fresh"]);
        adapter.focus_command_json(r#""Help""#).unwrap();
        adapter.focus_command_json(r#""Skip""#).unwrap();
        adapter.focus_command_json(r#""Next""#).unwrap();
        let next = parse(&adapter);
        assert_eq!(next["fresh"]["family"], first["fresh"]["family"]);
        assert_ne!(next["fresh"]["seed"], first["fresh"]["seed"]);
        adapter.stop_training();
        assert_eq!(adapter.view_json(), game, "unchanged game");
        let history = skat_app::LearningHistory::open_local(&path).unwrap();
        assert_eq!(history.fresh_entries().len(), 6);
        assert!(
            history
                .fresh_entries()
                .iter()
                .all(|e| e.entry.task.id == task)
        );
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

#[test]
fn live_hand_value_feedback_follows_the_spitzen_rule_for_every_suit_and_grand() {
    use skat_app::{
        FocusAnswer, GameType, LiveAbstichAction, LiveKind, MechanismResponse, Phase, Suit,
    };
    assert_eq!(
        serde_json::to_string(&Command::StartLiveHandValue).unwrap(),
        "\"StartLiveHandValue\""
    );
    let open = |adapter: &Adapter| -> skat_app::LiveAbstichView {
        serde_json::from_str::<Option<_>>(&adapter.live_abstich_json())
            .unwrap()
            .unwrap()
    };
    // Base values of ISkO 5.1.
    let games = [
        (GameType::Farbe(Suit::Kreuz), 12),
        (GameType::Farbe(Suit::Pik), 11),
        (GameType::Farbe(Suit::Herz), 10),
        (GameType::Farbe(Suit::Karo), 9),
        (GameType::Grand, 24),
    ];
    // Fixed series seeds; the second condition is the boundary case: no Kreuz
    // Bube but a later one, which must never count after the gap.
    let bidding = |v: &TableView| v.phase == Phase::Reizen && !v.legal_actions.is_empty();
    let jack = |v: &TableView, suit| {
        v.hand
            .contains(&skat_app::Card::new(suit, skat_app::Rank::Bube))
    };
    let gap = |v: &TableView| bidding(v) && !jack(v, Suit::Kreuz) && jack(v, Suit::Pik);
    for (name, wanted) in [
        ("any", &bidding as &dyn Fn(&TableView) -> bool),
        ("gap", &gap),
    ] {
        let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| wanted(&s.view()));
        let (mut adapter, _) = replay(&cfg, &path);
        adapter.use_learning_file(temp_file(&format!("live-hand-value-{name}")));
        let permitted = view(&adapter);
        assert!(wanted(&permitted));
        adapter
            .execute_json(&command(Command::StartLiveHandValue))
            .unwrap();
        let q = open(&adapter);
        assert_eq!(q.kind, LiveKind::HandValue);
        for (game, base) in games {
            adapter
                .execute_json(&command(Command::SelectLiveHandValue(q.boundary, game)))
                .unwrap();
            let selected = open(&adapter);
            assert!(selected.hand_value.is_none() && selected.response.is_none());
            let mut order: Vec<_> = [Suit::Kreuz, Suit::Pik, Suit::Herz, Suit::Karo]
                .map(|s| skat_app::Card::new(s, skat_app::Rank::Bube))
                .to_vec();
            if let GameType::Farbe(suit) = game {
                use skat_app::Rank::*;
                order.extend(
                    [Ass, Zehn, Koenig, Dame, Neun, Acht, Sieben]
                        .map(|r| skat_app::Card::new(suit, r)),
                );
            }
            let mit = permitted.hand.contains(&order[0]);
            let spitzen = order
                .iter()
                .take_while(|c| permitted.hand.contains(c) == mit)
                .count() as u8;
            if name == "gap" {
                assert_eq!((mit, spitzen), (false, 1));
            }
            let value = base * (u16::from(spitzen) + 1);
            let given = FocusAnswer::HandValue {
                mit,
                spitzen,
                value,
            };
            adapter
                .execute_json(&command(Command::LiveAbstich(
                    selected.id.unwrap(),
                    LiveAbstichAction::Answer(given),
                )))
                .unwrap();
            let settled = open(&adapter);
            assert_eq!(
                settled.response,
                Some(MechanismResponse::Correct),
                "{game:?}"
            );
            let found = settled.hand_value.unwrap();
            assert_eq!(
                (found.mit, found.spitzen, found.value),
                (mit, spitzen, value)
            );
            assert_eq!(
                adapter.live_practice_family_json(),
                Some("\"HandStructure\"".to_string())
            );
        }
        assert_eq!(view(&adapter).legal_actions, permitted.legal_actions);
        let summary: serde_json::Value =
            serde_json::from_str(&adapter.learning_summary_json()).unwrap();
        assert_eq!(summary["live_hand_value"][0]["correct"], 5);
    }
}

/// The declarer's Drücken view with exactly `twelve` own cards; the rest of
/// the deal is arbitrary and never part of the view's discard facts.
fn druecken_view(twelve: skat_app::CardSet) -> skat_app::PlayerView {
    use skat_app::{Action, CardSet, Deal, RuleConfig, Seat};
    let first = |set: CardSet, n: usize| -> CardSet { set.iter().take(n).collect() };
    let own = first(twelve, 10);
    let rest = CardSet::ALL - twelve;
    let middle = first(rest, 10);
    let deal = Deal::new([own, middle, rest - middle], twelve - own).unwrap();
    let mut game = skat_core::Game::from_deal(deal, RuleConfig { kontra_re: false });
    for action in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::TakeSkat,
    ] {
        game.apply(action).unwrap();
    }
    let view = game.view(Seat::Vorhand);
    assert_eq!(view.hand, twelve);
    view
}

#[test]
fn live_discard_feedback_equals_discard_effect_for_every_game_type() {
    use skat_analysis::preplay::discard_effect;
    use skat_app::{
        Card, CardSet, FocusAnswer, GameType, LiveAbstichAction, LiveKind, MechanismResponse,
        Phase, Rank, Suit,
    };
    assert_eq!(
        serde_json::to_string(&Command::StartLiveDiscard).unwrap(),
        "\"StartLiveDiscard\""
    );
    let open = |adapter: &Adapter| -> skat_app::LiveAbstichView {
        serde_json::from_str::<Option<_>>(&adapter.live_abstich_json())
            .unwrap()
            .unwrap()
    };
    let games = [
        GameType::Farbe(Suit::Kreuz),
        GameType::Farbe(Suit::Pik),
        GameType::Farbe(Suit::Herz),
        GameType::Farbe(Suit::Karo),
        GameType::Grand,
    ];
    let buben = |v: &TableView| -> Vec<Card> {
        v.hand
            .iter()
            .copied()
            .filter(|c| c.rank() == Rank::Bube)
            .collect()
    };
    // A fixed series seed whose declarer holds two Buben to discard.
    let (cfg, path) = find_decision(SeriesLength::Fixed(12), |s| {
        let v = s.view();
        v.phase == Phase::Druecken && buben(&v).len() >= 2
    });
    let (mut adapter, _) = replay(&cfg, &path);
    adapter.use_learning_file(temp_file("live-discard"));
    let permitted = view(&adapter);
    assert_eq!(
        (permitted.phase, permitted.hand.len()),
        (Phase::Druecken, 12)
    );
    let twelve: CardSet = permitted.hand.iter().copied().collect();
    let reference = druecken_view(twelve);
    let jacks = buben(&permitted);
    let mut sorted = permitted.hand.clone();
    sorted.sort_by_key(|c| (c.augen(), c.index()));
    // Only Buben, the two lowest and the two highest cards by Augen.
    let discards = [
        [jacks[0], jacks[1]],
        [sorted[0], sorted[1]],
        [sorted[10], sorted[11]],
    ];
    adapter
        .execute_json(&command(Command::StartLiveDiscard))
        .unwrap();
    let q = open(&adapter);
    assert!(q.kind == LiveKind::Discard && !q.unsupported && q.id.is_none());
    for (i, two) in discards.into_iter().enumerate() {
        let two: CardSet = two.into_iter().collect();
        for game in games {
            adapter
                .execute_json(&command(Command::SelectLiveDiscard(q.boundary, game, two)))
                .unwrap();
            let selected = open(&adapter);
            assert!(selected.discard.is_none() && selected.response.is_none());
            let effect = discard_effect(&reference, game, two).unwrap();
            if i == 0 {
                // Buben are Trumpf: discarding them fills or opens no side
                // suit, so the open ones are those the hand lacks anyway.
                let lacking = Suit::ALL
                    .into_iter()
                    .filter(|&s| game != GameType::Farbe(s))
                    .filter(|&s| {
                        !permitted
                            .hand
                            .iter()
                            .any(|c| c.suit() == s && c.rank() != Rank::Bube)
                    })
                    .collect::<Vec<_>>();
                assert_eq!((effect.augen, &effect.open_suits), (4, &lacking));
            }
            let given = FocusAnswer::Discard {
                augen: effect.augen,
                open_suits: effect.open_suits.len() as u8,
            };
            adapter
                .execute_json(&command(Command::LiveAbstich(
                    selected.id.unwrap(),
                    LiveAbstichAction::Answer(given),
                )))
                .unwrap();
            let settled = open(&adapter);
            assert_eq!(
                settled.response,
                Some(MechanismResponse::Correct),
                "{game:?}"
            );
            assert_eq!(settled.discard, Some(effect));
            assert_eq!(
                adapter.live_practice_family_json(),
                Some("\"Druecken\"".to_string())
            );
        }
    }
    let after = view(&adapter);
    assert_eq!(after.legal_actions, permitted.legal_actions);
    assert_eq!(after.hand, permitted.hand);
    let summary: serde_json::Value =
        serde_json::from_str(&adapter.learning_summary_json()).unwrap();
    assert_eq!(summary["live_discard"][0]["correct"], 15);
}

#[test]
fn series_standing_reaches_the_frontend_as_words_in_a_fixed_series_only() {
    let adapter = Adapter::new(&json(&config(11))).unwrap();
    let standing: serde_json::Value =
        serde_json::from_str(&adapter.series_standing_json()).unwrap();
    assert_eq!(standing["games_left"], 2);
    assert_eq!(standing["gaps"], serde_json::json!([0, 0, 0]));
    let chance = standing["chance"].as_str();
    assert!(
        matches!(chance, None | Some("Good" | "Open" | "Low")),
        "{standing}"
    );
    let mut free = config(11);
    free.series = SeriesLength::Free;
    let adapter = Adapter::new(&json(&free)).unwrap();
    assert_eq!(adapter.series_standing_json(), "null");
}

// --- Club game entry (#794) ---

mod club_entry {
    use gui_godot::adapter::{Adapter, AdapterError};
    use skat_app::{
        Announcement, Card, EntryAction, EntryError, EntryStep, EntryView, GameRecording, GameType,
        Phase, Rank, Seat, Suit,
    };

    fn adapter() -> Adapter {
        Adapter::new(&super::json(&super::config(1))).unwrap()
    }

    fn hand() -> Vec<Card> {
        [
            (Suit::Kreuz, Rank::Ass),
            (Suit::Kreuz, Rank::Zehn),
            (Suit::Pik, Rank::Ass),
            (Suit::Pik, Rank::Zehn),
            (Suit::Herz, Rank::Ass),
            (Suit::Herz, Rank::Zehn),
            (Suit::Karo, Rank::Ass),
            (Suit::Karo, Rank::Zehn),
            (Suit::Karo, Rank::Koenig),
            (Suit::Karo, Rank::Dame),
        ]
        .iter()
        .map(|&(s, r)| Card::new(s, r))
        .collect()
    }

    fn step(seat: Seat, action: EntryAction) -> String {
        serde_json::to_string(&EntryStep { seat, action }).unwrap()
    }

    fn view(json: &str) -> EntryView {
        serde_json::from_str(json).unwrap()
    }

    fn start(adapter: &mut Adapter) -> EntryView {
        let hand = serde_json::to_string(&hand()).unwrap();
        view(&adapter.entry_start("\"Vorhand\"", &hand, false).unwrap())
    }

    #[test]
    fn entry_steps_run_through_the_adapter_with_legality_errors() {
        let mut a = adapter();
        assert_eq!(a.entry_view_json(), Err(AdapterError::NoEntry));
        let v = start(&mut a);
        assert_eq!(
            (v.phase, v.expected),
            (Phase::Reizen, Some(Seat::Mittelhand))
        );
        // Wrong seat order, with a message in both languages.
        let Err(AdapterError::Entry(error)) =
            a.entry_step(&step(Seat::Hinterhand, EntryAction::Pass))
        else {
            panic!("wrong seat accepted");
        };
        assert_eq!(
            error,
            EntryError::WrongSeat {
                expected: Seat::Mittelhand,
                found: Seat::Hinterhand
            }
        );
        assert!(
            a.entry_step(&step(Seat::Hinterhand, EntryAction::Pass))
                .unwrap_err()
                .to_json()
                .contains("WrongSeat")
        );
        // An impossible bid.
        assert!(matches!(
            a.entry_step(&step(Seat::Mittelhand, EntryAction::Bid(19))),
            Err(AdapterError::Entry(EntryError::Rule(_)))
        ));
        for s in [
            step(Seat::Mittelhand, EntryAction::Pass),
            step(Seat::Hinterhand, EntryAction::Pass),
            step(Seat::Vorhand, EntryAction::Bid(18)),
            step(Seat::Vorhand, EntryAction::Hand),
            step(
                Seat::Vorhand,
                EntryAction::Announce(Announcement::plain(GameType::Grand)),
            ),
        ] {
            a.entry_step(&s).unwrap();
        }
        let v = view(&a.entry_view_json().unwrap());
        assert_eq!((v.phase, v.expected), (Phase::Spiel, Some(Seat::Vorhand)));
        assert_eq!(v.playable.len(), 10);
        let ace = Card::new(Suit::Kreuz, Rank::Ass);
        a.entry_step(&step(Seat::Vorhand, EntryAction::Play(ace)))
            .unwrap();
        // A card used twice, and a card of the own hand at another seat.
        assert_eq!(
            entry_error(a.entry_step(&step(Seat::Mittelhand, EntryAction::Play(ace)))),
            EntryError::CardUsedTwice { card: ace }
        );
        let ten = Card::new(Suit::Pik, Rank::Zehn);
        assert_eq!(
            entry_error(a.entry_step(&step(Seat::Mittelhand, EntryAction::Play(ten)))),
            EntryError::CardInOwnHand { card: ten }
        );
        let v = view(&a.entry_undo().unwrap());
        assert_eq!(v.tricks.len(), 0);
        a.entry_discard();
        assert_eq!(a.entry_view_json(), Err(AdapterError::NoEntry));
    }

    fn entry_error(result: Result<String, AdapterError>) -> EntryError {
        match result {
            Err(AdapterError::Entry(e)) => e,
            other => panic!("expected an entry error, got {other:?}"),
        }
    }

    #[test]
    fn a_completely_entered_club_game_has_its_own_line() {
        let dir = std::env::temp_dir().join(format!("gc-club-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let history = dir.join("learning-history.json");
        let mut a = adapter();
        a.use_learning_file(history.clone());
        start(&mut a);
        a.entry_bid_result("\"Vorhand\"", 18).unwrap();
        a.entry_step(&step(Seat::Vorhand, EntryAction::Hand))
            .unwrap();
        a.entry_step(&step(
            Seat::Vorhand,
            EntryAction::Announce(Announcement::plain(GameType::Grand)),
        ))
        .unwrap();
        // An unfinished entry is no game yet.
        a.entry_open_review().unwrap();
        a.replay_stop();
        let games = |a: &Adapter| {
            serde_json::from_str::<serde_json::Value>(&a.progress_json()).unwrap()["progress"]
                ["club"]["games"]
                .as_u64()
        };
        assert_eq!(games(&a), None);
        // The cards the others hold; each seat follows suit (Grand: the Buben
        // are Trumpf) where it can.
        let class = |c: Card| (c.rank() != Rank::Bube).then(|| c.suit());
        let others: Vec<Card> = (0..32)
            .filter_map(Card::from_index)
            .filter(|c| !hand().contains(c))
            .collect();
        let mut held = [hand(), others[..10].to_vec(), others[10..20].to_vec()];
        let mut trick: Vec<Card> = Vec::new();
        let mut v = view(&a.entry_view_json().unwrap());
        while let Some(seat) = v.expected {
            let cards = &mut held[seat.index()];
            let at = trick
                .first()
                .and_then(|&lead| cards.iter().position(|&c| class(c) == class(lead)))
                .unwrap_or(0);
            let card = cards.remove(at);
            v = view(&a.entry_step(&step(seat, EntryAction::Play(card))).unwrap());
            trick.push(card);
            if trick.len() == 3 {
                trick.clear();
            }
        }
        a.entry_save(&dir.join("club.json")).unwrap();
        a.entry_open_review().unwrap();
        a.replay_stop();
        assert_eq!(games(&a), Some(1), "the same game counts once");
        let stored =
            skat_app::GameLog::open_local(dir.join("learning-history.games.json")).unwrap();
        assert!(stored.games()[0].entered);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn entry_result_only_bidding_saves_marked_and_opens_for_review() {
        let mut a = adapter();
        start(&mut a);
        let v = view(&a.entry_bid_result("\"Vorhand\"", 18).unwrap());
        assert!(v.bid_result_only);
        assert_eq!((v.declarer, v.bid), (Some(Seat::Vorhand), 18));
        for s in [
            step(Seat::Vorhand, EntryAction::Hand),
            step(
                Seat::Vorhand,
                EntryAction::Announce(Announcement::plain(GameType::Grand)),
            ),
            step(
                Seat::Vorhand,
                EntryAction::Play(Card::new(Suit::Kreuz, Rank::Ass)),
            ),
        ] {
            a.entry_step(&s).unwrap();
        }
        let dir = std::env::temp_dir().join(format!("gc-entry-adapter-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("club.json");
        let _ = std::fs::remove_file(&path);
        a.entry_save(&path).unwrap();
        assert!(matches!(
            a.entry_save(&path),
            Err(AdapterError::Recording(_))
        ));
        let saved = GameRecording::open_local(&path).unwrap();
        assert!(saved.entered.is_some_and(|e| !e.bid_sequence));
        // Opens in the recording window, from file and from the entry.
        a.open_recording(&path).unwrap();
        a.entry_open_review().unwrap();
        a.replay_stop();
        std::fs::remove_dir_all(&dir).unwrap();
        // Without an entry nothing can be saved or reviewed.
        a.entry_discard();
        assert_eq!(a.entry_open_review(), Err(AdapterError::NoEntry));
    }
}
