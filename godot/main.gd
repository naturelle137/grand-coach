# SPDX-License-Identifier: EUPL-1.2
extends Control

const Mobile := preload("res://mobile.gd")
var mobile := Mobile.prepare()  # before SkatApp: it names the data and model directories
var keyboard := 0.0   # logical height of the on-screen keyboard
var act_queued := false   # a tapped action waits for the end of the frame
var app := SkatApp.new()
var failed := false
var touch_bar: HBoxContainer  # Android: the toolbar where it does not fit in one row
var texts := preload("res://i18n.gd").new()
@onready var training_content: VBoxContainer = get_node("TrainingWindow/Content")
var faces := {}
var deck := "german"
var figure_keys: Array = []
var cast_keys := ["", "", ""]  # figure key per seat; "" for the human
var portraits := {}
var settings_path := "user://settings.cfg"
var kontra_re := false
var open_display := false
var levels := ["Easy", "Easy"]
var engine := "Classic"
var mode := "Levels"
var show_figures := false
var counting_aid := false
var quiz := false
var coach_level := "OnRequest"
var coach_warnings := false
var coach_focus := ""  # "" = no focus, else a CONCEPTS entry
var debrief_model := false
var retrieval := false
var assistance := "VisibleAid"
var series_free := false
var series_games := 3
var developer := false
# Legacy bot-rule dialogue is available only in explicitly opted-in developer runs.
var developer_guided := false
var seed_value := 1
# Empty: the history file shared with the egui frontend (skat_app::data_dir).
# A history already kept in user:// by an earlier Godot build stays in use
# until the shared file exists.
var learning_path := ""
var series_path := ""  # "" = beside the learning history (#868)
var legacy_learning_path := "user://learning-history.json"
var compare_open := false  # UI only; the session owns the comparison
var quiz_id := ""
var pending_setting := {}
var comparison_shown := false
var flow := preload("res://trick_flow.gd").new()
var post_game_dismissed := false
var replay_active := false
var replay_index := 0
var replay_total := 0
var recording_save := false
var entry_saving := false
var training_active := false
var drill: Control  # the card drills on the felt (#870), over the whole window
var focus_active := false
# Reserved learner validation (#54), a deliberate catalogue session.
var validation_chooser := false
var validation_active := false  # the shown focus task belongs to a validation
var validation_open := false  # ... and is not settled yet
var validation_failed := false
var validation_attempt: Variant = null
# Shares the coach column's free height between the answers (#830).
var coach_pages := preload("res://coach_pages.gd").new()
# The lines of the shown answers that say what to do; they are marked.
var recommendations: Array[String] = []
const SUITS_NULL := ["Kreuz", "Pik", "Herz", "Karo"]
# More open cards of a suit are no gap worth a sentence: they lie on the table.
const OPEN_GAP_CARDS := 3
const EXPOSURES := ["None", "Seen", "Unknown"]
var replay_hidden := false
# Family -> Fluent key, from skat-app's registry (see _ready).
var FOCUS_FAMILIES := {}
var discard_selection: Array[int] = []
# The hypothetical discard of the live Drücken question (#677), apart from the
# real one, and the decision it belongs to.
var live_discard_selection: Array[int] = []
var live_discard_boundary := ""
var display_scale := 1.0
var augen_held := false
var augen_game := ""
var dialog_focus := {}
const COACH_LEVELS := ["Off", "OnRequest", "Important", "EveryMove"]
const COACH_LEVEL_KEYS := ["coach-level-off", "coach-level-on-request", "coach-level-important", "coach-level-every-move"]
const DECKS := ["german", "french4", "french2"]
const LEVELS := ["Rookie", "Easy", "Medium", "Strong"]
const MODES := ["Levels", "Goldfish", "Mephisto", "GodMode"]
const MODE_KEYS := ["mode-levels", "mode-goldfish", "mode-mephisto", "mode-god"]
const CONCEPTS := ["HandStructure", "GameValue", "ProvenVoid", "RemainingTrumpf", "TrumpfVulnerability", "PartnerOvertake"]
const ASSISTANCE := ["VisibleAid", "RevealOnRequest", "AnswerBeforeReveal"]
const ASSISTANCE_KEYS := ["retrieval-visible", "retrieval-request", "retrieval-answer"]
const ENGINES := ["Classic", "Neural", "PrePlay", "Hybrid"]
const LEARNING_TOPICS := {"TrumpfOutside": "learning-topic-trumpf", "ProvenVoids": "learning-topic-voids", "AugenWon": "learning-topic-augen", "ClassPlayed": "learning-topic-played"}
const ENGINE_KEYS := ["engine-classic", "mode-neural", "mode-pre-play", "mode-hybrid"]
const RECOMMEND_COLOR := Color(0.25, 0.85, 1.0)
const COMPACT_WIDTH := 1200
const PHONE_WIDTH := 560
# Raster scale of the card SVGs (200 × 300 units): 120 × 180 px, sharp up to 80 px wide at 150 %.
const CARD_SCALE := 0.6
const TOUCH_CARD_SCALE := 1.0  # larger cards on denser screens
const NARROW_WIDTH := 700
const MIN_CARD := 44.0
# Slot of each physical player (0 own seat below, 1 left, 2 right) in the trick
# triangle, in card widths; the own card overlaps the lower inner corners.
const TRICK_SLOTS := [Vector2(0.75, 1.05), Vector2(0, 0), Vector2(1.5, 0)]
const TRICK_SIZE := Vector2(2.5, 2.55)
const SEATS := ["Vorhand", "Mittelhand", "Hinterhand"]

func _ready() -> void:
	developer_guided = "--developer-guided" in OS.get_cmdline_user_args()
	var language := "en" if OS.get_locale_language() == "en" else "de"
	var settings := ConfigFile.new()
	if settings.load(settings_path) == OK:
		var scale = settings.get_value("display", "scale", 1.0)
		if scale in [1.0, 1.25, 1.5]:
			display_scale = scale
		var saved_deck = settings.get_value("display", "deck", deck)
		if saved_deck in DECKS:
			deck = saved_deck
		var saved = settings.get_value("display", "language", language)
		if saved in ["de", "en"]:
			language = saved
		kontra_re = settings.get_value("game", "kontra_re", false) == true
		open_display = settings.get_value("game", "open_display", false) == true
		counting_aid = settings.get_value("assist", "counting_aid", false) == true
		quiz = settings.get_value("assist", "quiz", false) == true
		show_figures = settings.get_value("assist", "figures", false) == true
		var saved_coach = settings.get_value("coach", "level", "OnRequest")
		if saved_coach in COACH_LEVELS:
			coach_level = saved_coach
		coach_warnings = settings.get_value("coach", "warnings", false) == true
		var saved_focus = settings.get_value("coach", "focus", "")
		if saved_focus in CONCEPTS:
			coach_focus = saved_focus
		debrief_model = settings.get_value("coach", "debrief_model", false) == true
		retrieval = settings.get_value("assist", "retrieval", false) == true
		var saved_assistance = settings.get_value("assist", "assistance", "VisibleAid")
		if saved_assistance in ASSISTANCE:
			assistance = saved_assistance
		series_free = settings.get_value("game", "series_free", false) == true
		var saved_pause = settings.get_value("table", "trick_pause", flow.pause)
		if saved_pause in flow.PAUSES:
			flow.pause = saved_pause
		flow.animate = settings.get_value("table", "animations", true) == true
		var saved_games = settings.get_value("game", "series_games", 3)
		if saved_games is int and saved_games >= 3 and saved_games <= 72:
			series_games = saved_games
		# "show_seed" is the former single developer switch.
		developer = settings.get_value("developer", "enabled", settings.get_value("developer", "show_seed", false)) == true
		var saved_seed = settings.get_value("game", "seed", 1)
		if saved_seed is int and saved_seed >= 0:
			seed_value = saved_seed
		var saved_engine = settings.get_value("game", "engine", "Classic")
		if saved_engine in ENGINES:
			engine = saved_engine
		var saved_mode = settings.get_value("game", "mode", "Levels")
		if saved_mode in MODES:
			mode = saved_mode
		if mode != "Levels":
			engine = "Classic"  # learned engines need individual levels
		for i in range(2):
			var level = settings.get_value("game", "level_%d" % i, "Easy")
			if level in LEVELS:
				levels[i] = level
		_coerce_rookie()
	if not texts.load_language(language):
		texts.load_language("de")
	drill = preload("res://drill.tscn").instantiate()
	add_child(drill)
	drill.setup(self)
	flow.name = "TrickFlow"
	flow.table = self
	flow.instant = OS.get_environment("GRAND_COACH_INSTANT_TABLE") == "1"
	add_child(flow)
	%Hand.animate = flow.animate
	for seconds in flow.PAUSES:
		%TrickPause.add_item("")
	%TrickPause.select(flow.PAUSES.find(flow.pause))
	%TrickPause.item_selected.connect(_trick_pause_changed)
	%Animations.button_pressed = flow.animate
	%Animations.toggled.connect(_animations_changed)
	for player in range(3):
		%Piles.get_node("Pile%d" % player).pressed.connect(flow.show_last)
	for percent in [100, 125, 150]:
		%Scale.add_item("%d%%" % percent)
	%Scale.select([1.0, 1.25, 1.5].find(display_scale))
	%Scale.item_selected.connect(_scale_changed)
	get_window().content_scale_factor = display_scale * Mobile.base_scale()
	%Language.add_item(texts.tr_key("language-de"))
	%Language.add_item(texts.tr_key("language-en"))
	%Language.select(1 if texts.language == "en" else 0)
	%Language.item_selected.connect(_language_changed)
	for item in DECKS:
		%Deck.add_item(texts.tr_key("deck-" + item))
	%Deck.select(DECKS.find(deck))
	%Deck.item_selected.connect(_deck_changed)
	%KontraRe.button_pressed = kontra_re
	%KontraRe.toggled.connect(_kontra_re_changed)
	%OpenDisplay.button_pressed = open_display
	%OpenDisplay.toggled.connect(_open_display_changed)
	%EndSeries.pressed.connect(_act.bind("EndSeries"))
	%CountingAid.button_pressed = counting_aid
	%CountingAid.toggled.connect(_assist_changed)
	%Quiz.button_pressed = quiz
	%Quiz.toggled.connect(_assist_changed)
	%ShowFigures.button_pressed = show_figures
	%ShowFigures.toggled.connect(_figures_changed)
	%QuizBox/Controls/Answer.pressed.connect(_answer_quiz)
	%QuizBox/Controls/Skip.pressed.connect(_act.bind("SkipQuiz"))
	%QuizBox/Controls/ShowHelp.pressed.connect(_act.bind("RestoreQuizHelp"))
	%QuizBox/Controls/Off.pressed.connect(_quiz_off)
	for key in COACH_LEVEL_KEYS:
		%CoachLevel.add_item(texts.tr_key(key))
	%CoachLevel.select(COACH_LEVELS.find(coach_level))
	%CoachLevel.item_selected.connect(_coach_changed)
	%CoachWarnings.button_pressed = coach_warnings
	%CoachWarnings.toggled.connect(_coach_changed)
	%CoachFocus.add_item("")
	for concept in CONCEPTS:
		%CoachFocus.add_item("")
	%CoachFocus.select(CONCEPTS.find(coach_focus) + 1)
	%CoachFocus.item_selected.connect(_coach_changed)
	%DebriefModel.button_pressed = debrief_model
	%DebriefModel.toggled.connect(_debrief_changed)
	%Retrieval.button_pressed = retrieval
	%Retrieval.toggled.connect(_assist_changed)
	for key in ASSISTANCE_KEYS:
		%RetrievalLevel.add_item("")
	%RetrievalLevel.select(ASSISTANCE.find(assistance))
	%RetrievalLevel.item_selected.connect(_assist_changed)
	%SeriesKind.add_item("")
	%SeriesKind.add_item("")
	%SeriesKind.select(1 if series_free else 0)
	%SeriesKind.item_selected.connect(_series_kind_changed)
	%SeriesGames.min_value = 3
	%SeriesGames.max_value = 72
	%SeriesGames.value = series_games
	%SeriesGames.editable = not series_free
	%SeriesGames.value_changed.connect(_series_games_changed)
	%Developer.button_pressed = developer
	%Developer.toggled.connect(_developer_changed)
	%Seed.text = str(seed_value)
	%Seed.visible = developer
	%Seed.text_submitted.connect(_seed_submitted)
	%CoachBox/Controls/Proceed.pressed.connect(_act.bind("ProceedAnyway"))
	%CoachBox/Controls/Reconsider.pressed.connect(_act.bind("Reconsider"))
	%CoachHelp/Ask.pressed.connect(_ask_advice)
	%CoachHelp/Lead.pressed.connect(_act.bind("RequestLead"))
	%CoachHelp/Plan.pressed.connect(_act.bind("RequestGamePlan"))
	%CoachHelp/Kontra.pressed.connect(_act.bind("RequestKontraAdvice"))
	%CoachHelp/Hide.pressed.connect(_act.bind("SkipAdvice"))
	add_child(coach_pages)
	coach_pages.setup(%CoachColumn, %CoachItems, [[%BiddingAdvice, %BiddingAdvicePages],
		[%CoachAdvice, %CoachAdvicePages], [%CoachNote, %CoachNotePages]], texts)
	%PostGameDismiss.pressed.connect(_dismiss_post_game)
	%DialogueEntry/Guided.pressed.connect(_act.bind("StartGuided"))
	%DialogueEntry/Abstich.pressed.connect(_act.bind("StartLiveAbstich"))
	%DialogueEntry/HandValue.pressed.connect(_act.bind("StartLiveHandValue"))
	%DialogueEntry/BidAdvice.pressed.connect(_ask_bidding_or_declaration_advice)
	%DialogueEntry/Discard.pressed.connect(_act.bind("StartLiveDiscard"))
	%DialogueEntry/Augen.pressed.connect(_act.bind("StartLiveAugen"))
	%DialogueEntry/Safety.pressed.connect(_act.bind("StartLiveTrickSafety"))
	%DialogueEntry/PartnerLead.pressed.connect(_act.bind("StartLivePartnerLead"))
	%DialogueEntry/NullExposure.pressed.connect(_act.bind("StartLiveNullExposure"))
	%DialogueEntry/Standing.pressed.connect(_act.bind("StartLiveTrumpfStanding"))
	%DialogueEntry/AugenTarget.pressed.connect(_act.bind("StartLiveAugenTarget"))
	%DialogueEntry/PublicReading.pressed.connect(_act.bind("StartLivePublicReading"))
	%DialogueEntry/FollowSuit.pressed.connect(_act.bind("StartLiveFollowSuit"))
	%DialogueEntry/TrumpfRange.pressed.connect(_act.bind("StartLiveTrumpfRange"))
	%DialogueEntry/TrickNews.pressed.connect(_act.bind("StartLiveTrickNews"))
	%DialogueEntry/Trumpf.pressed.connect(_act.bind("StartLiveTrumpf"))
	%CompareEntry.pressed.connect(_toggle_compare)
	for key in MODE_KEYS:
		%Mode.add_item(texts.tr_key(key))
	%Mode.select(MODES.find(mode))
	%Mode.item_selected.connect(_mode_changed)
	for key in ENGINE_KEYS:
		%Engine.add_item(texts.tr_key(key))
	%Engine.select(ENGINES.find(engine))
	%Engine.item_selected.connect(_engine_changed)
	$ConfirmRestart.confirmed.connect(_apply_setting)
	for i in range(2):
		var selector = %Opponents.get_child(i)
		for level in LEVELS:
			selector.add_item(level)
		selector.select(LEVELS.find(levels[i]))
		selector.item_selected.connect(_level_changed.bind(i))
	%PracticeControls/Practice.pressed.connect(_practice)
	%PracticeControls/Compare.pressed.connect(_comparison_show)
	$Comparison.close_requested.connect(func(): $Comparison.hide())
	$Comparison/Close.pressed.connect(func(): $Comparison.hide())
	$Replay/Content/BoardColumn/Navigation/Practice.pressed.connect(_practice_replay)
	%PracticeControls/Return.pressed.connect(_return_to_series)
	%PracticeControls/HistoryButton.pressed.connect(_history)
	$History.setup(self)

	%RecordingFiles/SaveRecording.pressed.connect(_recording_consent)
	%RecordingFiles/OpenRecording.pressed.connect(_recording_open_dialog)
	%Entry.setup(self)
	%EnterGame.pressed.connect(%Entry.open)
	$RecordingConsent.confirmed.connect(func(): _recording_save_dialog.call_deferred())
	$RecordingFile.file_selected.connect(_recording_selected)
	$Replay.close_requested.connect(_replay_close)
	$Replay/Content/BoardColumn/Navigation/Close.pressed.connect(_replay_close)
	$Replay/Content/BoardColumn/Navigation/Previous.pressed.connect(_replay_step.bind(-1))
	$Replay/Content/BoardColumn/Navigation/Next.pressed.connect(_replay_step.bind(1))
	var coach_ui := $Replay/Content/CoachScroll/Coach
	coach_ui.get_node("Picker").item_selected.connect(_replay_select)
	coach_ui.get_node("Buttons/Request").pressed.connect(_replay_request)
	coach_ui.get_node("Buttons/Hindsight").pressed.connect(_replay_perspective)
	coach_ui.get_node("Buttons/Cancel").pressed.connect(_replay_cancel)
	coach_ui.get_node("ReviewButtons/ReviewRequest").pressed.connect(_replay_review)
	coach_ui.get_node("ReviewButtons/ReviewCancel").pressed.connect(_replay_review_cancel)
	%LearningButtons/Training.pressed.connect(_training_open)
	$TrainingWindow.close_requested.connect(_training_close)
	training_content.get_node("Close").pressed.connect(_training_close)
	training_content.get_node("ChooseTopic").pressed.connect(_training_choose)
	training_content.get_node("ValidationEntry").pressed.connect(_validation_choose)
	training_content.get_node("ValidationChooser/Initial").pressed.connect(_validation_start.bind("Initial"))
	training_content.get_node("ValidationChooser/Delayed").pressed.connect(_validation_start.bind("Delayed"))
	var form := training_content.get_node("ValidationForm")
	form.get_node("UnexpectedAid").pressed.connect(_validation_respond.bind("UnexpectedAid"))
	form.get_node("Unclear").pressed.connect(_validation_respond.bind("Unclear"))
	for exposure in 3:
		form.get_node("Prior").add_item("")
	training_content.get_node("Topics/Trumpf").pressed.connect(_training_start.bind("TrumpfOutside"))
	training_content.get_node("Topics/Voids").pressed.connect(_training_start.bind("ProvenVoids"))
	training_content.get_node("MistakesEntry").pressed.connect(_mistakes_start)
	training_content.get_node("Controls/Answer").pressed.connect(_training_answer)
	training_content.get_node("Controls/Help").pressed.connect(_training_command.bind("Help"))
	training_content.get_node("Controls/Skip").pressed.connect(_training_command.bind("Skip"))
	training_content.get_node("Controls/Retry").pressed.connect(_training_command.bind("Retry"))
	training_content.get_node("Controls/Next").pressed.connect(_training_command.bind("Next"))
	for entry in JSON.parse_string(app.focus_families()):
		FOCUS_FAMILIES[entry["family"]] = entry["text"]
	_build_catalogue()
	_build_themes()
	_build_pre_themes()
	for window in [$ConfirmRestart, $History, $RecordingFile, $RecordingConsent, $RecordingError, $Replay, $Comparison, $TrainingWindow]:
		window.about_to_popup.connect(_remember_focus.bind(window))
		window.visibility_changed.connect(_restore_focus.bind(window))
	%CoachPanel.add_theme_stylebox_override("panel", _coach_panel_style())
	for scroll in [%CoachColumn, %CentreScroll, %SideColumn, %SettingsScroll]:
		scroll.follow_focus = true
	%SettingsButton.pressed.connect(_settings_show.bind(true))
	%SettingsClose.pressed.connect(_settings_show.bind(false))
	%AugenSection.folding_changed.connect(func(_folded): _augen_up())
	resized.connect(_fit)
	if mobile:
		_mobile_setup()
	%AugenReveal.button_down.connect(_augen_down)
	%AugenReveal.button_up.connect(_augen_up)
	%AugenReveal.focus_exited.connect(_augen_up)
	_start_series()
	if OS.get_environment("GRAND_COACH_VALIDATION") == "1":
		# The prepared launcher opens the confirmation only; no reserved
		# position is presented before the learner chooses a session.
		validation_chooser = true
		_training_open()
	if "--smoke" in OS.get_cmdline_user_args():
		add_child(preload("res://smoke.gd").new())

# Focused counting training outside the game: skat-app's TrainingSession,
# seen from one seat. The running game waits unchanged.
func _training_open() -> void:
	focus_active = false
	validation_active = false
	validation_open = false
	validation_failed = false
	training_active = true
	app.stop_training()
	_training_show()
	$TrainingWindow.exclusive = true
	$TrainingWindow.popup_centered.call_deferred()

func _training_choose() -> void:
	app.stop_training()
	focus_active = false
	validation_chooser = false
	validation_active = false
	validation_open = false
	validation_failed = false
	_training_show()

func _training_close() -> void:
	if validation_open and not validation_failed:
		# Leaving an unsettled reserved task is recorded as a stop, never as an answer.
		app.focus_command(JSON.stringify(_validation_response("Stop")))
	validation_active = false
	validation_open = false
	validation_failed = false
	validation_chooser = false
	training_active = false
	app.stop_training()
	drill.close()
	$Layout.visible = true
	$TrainingWindow.hide()
	$TrainingWindow.exclusive = false  # a hidden exclusive window still blocks the replay's popup
	if replay_hidden:
		replay_hidden = false
		_replay_popup()

# Report failures in the training window; the game stays unchanged.
func _training_error(result: String) -> bool:
	training_content.get_node("Error").text = ""
	if result == "":
		return false
	var parsed = JSON.parse_string(result)
	if parsed is Dictionary and parsed.has("error"):
		var none: bool = parsed["error"] is Dictionary and parsed["error"].get("Learning") == "NoFreshPosition"
		training_content.get_node("Error").text = texts.tr_key("godot-focus-fresh-none" if none else "focus-unavailable")
		return true
	return false

func _training_start(topic: String) -> void:
	focus_active = false
	if not _training_error(app.start_training(JSON.stringify(topic), JSON.stringify("AnswerBeforeReveal"))):
		_training_show()

func _training_command(command: Variant) -> void:
	if validation_active and ((command is Dictionary and command.has("Answer")) or (command is String and command == "Skip")):
		command = _validation_response({"Answer": command["Answer"]} if command is Dictionary else "Skip")
	var result: String = app.focus_command(JSON.stringify(command)) if focus_active else app.training_command(JSON.stringify(command))
	if _training_error(result) and validation_active:
		validation_failed = true
	_training_show()

func _training_answer() -> void:
	var value := int(training_content.get_node("Controls/Value").value)
	if focus_active and JSON.parse_string(app.focus_view())["entry"]["question"].has("LowestValue"):
		_training_command({"Answer": {"Value": value}})
		return
	_training_command({"Answer": {"Count": value}} if focus_active else {"Answer": value})

# The reserved submission carries the learner's own report; the adapter adds the time.
func _validation_response(response: Variant) -> Dictionary:
	var form := training_content.get_node("ValidationForm")
	return {"SubmitValidation": {"response": response, "exposure": EXPOSURES[form.get_node("Prior").selected],
		"own_words": form.get_node("OwnWords").text, "clarity": form.get_node("Clarity").text}}

func _validation_respond(response: String) -> void:
	_training_command(_validation_response(response))

func _validation_choose() -> void:
	validation_chooser = true
	_training_show()

func _validation_start(set_name: String) -> void:
	validation_failed = _training_error(app.start_validation(JSON.stringify(set_name)))
	if validation_failed:
		validation_active = true
	else:
		focus_active = true
	validation_chooser = false
	_training_show()

func _training_show() -> void:
	var window := $TrainingWindow
	window.title = texts.tr_key("training-title")
	training_content.get_node("Close").text = texts.tr_key("training-return")
	training_content.get_node("Topics/Trumpf").text = texts.tr_key("training-start-trumpf")
	training_content.get_node("Topics/Voids").text = texts.tr_key("training-start-voids")
	training_content.get_node("Topics/Trumpf").tooltip_text = texts.tr_key("training-note-trumpf")
	training_content.get_node("Topics/Voids").tooltip_text = texts.tr_key("training-note-voids")
	var choosing := not focus_active and app.training_view() == ""
	var validating := choosing and validation_chooser
	var failed := validation_failed and validation_active
	# The counting and mechanism quizzes of the guided-dialogue era are for
	# developers only (#776); the learner sees the card-play themes.
	training_content.get_node("Themes").visible = choosing and not validating and not failed
	training_content.get_node("Topics").visible = developer and choosing and not validating and not failed
	training_content.get_node("Families").visible = developer and choosing and not validating and not failed
	_themes_texts()
	_pre_texts()
	# Research tooling is reachable only with the developer option (#734).
	training_content.get_node("ValidationEntry").visible = developer and choosing and not validating and not failed
	training_content.get_node("ValidationEntry").text = texts.tr_key("validation-entry")
	var own := app.mistake_count()
	var mistakes_entry: Button = training_content.get_node("MistakesEntry")
	mistakes_entry.visible = choosing and not validating and not failed
	mistakes_entry.text = texts.tr_key("mistakes-entry", {"count": own})
	mistakes_entry.disabled = own == 0
	mistakes_entry.tooltip_text = texts.tr_key("mistakes-intro") + (" " + texts.tr_key("mistakes-none") if own == 0 else "")
	training_content.get_node("ValidationChooser").visible = validating
	training_content.get_node("ValidationChooser/Initial").text = texts.tr_key("validation-initial")
	training_content.get_node("ValidationChooser/Delayed").text = texts.tr_key("validation-delayed")
	training_content.get_node("ChooseTopic").visible = (not choosing and not validation_active) or validating
	training_content.get_node("ChooseTopic").text = texts.tr_key("focus-topics")
	training_content.get_node("ValidationForm").visible = false
	if failed:
		# A reserved task that cannot be saved durably is never shown or replaced.
		training_content.get_node("Controls").visible = false
		training_content.get_node("FocusControls").visible = false
		training_content.get_node("Error").text = texts.tr_key("validation-save-stop")
		training_content.get_node("Scroll/Text").text = texts.tr_key("validation-save-stop")
		return
	var controls := training_content.get_node("Controls")
	controls.get_node("Answer").text = texts.tr_key("quiz-submit")
	controls.get_node("Help").text = texts.tr_key("retrieval-help")
	controls.get_node("Skip").text = texts.tr_key("quiz-skip")
	controls.get_node("Retry").text = texts.tr_key("training-retry")
	controls.get_node("Next").text = texts.tr_key("training-next")
	for family in FOCUS_FAMILIES:
		_family_button(family).text = texts.tr_key(FOCUS_FAMILIES[family])
	for fold in training_content.get_node("Families").get_children():
		fold.title = texts.tr_key("training-group-" + str(fold.name).substr(5))
	training_content.get_node("FocusControls").visible = focus_active
	if validating:
		training_content.get_node("Controls").visible = false
		training_content.get_node("Scroll/Text").text = "\n".join([texts.tr_key("validation-title"), texts.tr_key("validation-intro"),
			texts.tr_key("validation-build", {"build": app.build_commit()})])
		return
	if focus_active:
		_focus_show()
		return
	controls.get_node("Value").visible = true
	controls.get_node("Answer").visible = true
	var raw: String = app.training_view()
	var view = JSON.parse_string(raw) if raw != "" else null
	controls.visible = view is Dictionary
	var text := training_content.get_node("Scroll/Text")
	if not view is Dictionary:
		# One short line; the topic notes and the mistakes explanation sit in
		# tooltips so the intro never needs a scroll bar (#734).
		text.text = "\n".join(_dev_lines(["training-isolation", "training-practice-only"]) + [texts.tr_key("training-intro")])
		return
	var settled = view["feedback"] != null
	controls.get_node("Answer").disabled = settled
	controls.get_node("Skip").disabled = settled
	controls.get_node("Value").editable = not settled
	controls.get_node("Help").disabled = settled or view["help"] != null
	controls.get_node("Retry").disabled = not settled
	controls.get_node("Next").disabled = not settled
	var seat: String = texts.tr_key("seat-" + str(view["seat"]).to_lower())
	var declarer: String = texts.tr_key("seat-" + str(view["declarer"]).to_lower())
	var contract: Dictionary = view["contract"]
	var game := " · ".join(_contract_parts(contract["game"], contract["hand"], contract))
	var hand: Array[String] = []
	for card in view["hand"]:
		hand.append(_card(int(card)))
	var tricks: Array[String] = []
	for trick in view["tricks"]:
		var played: Array[String] = []
		for entry in trick["cards"]:
			played.append(texts.tr_key("seat-" + str(entry[0]).to_lower()) + " " + _card(int(entry[1])))
		tricks.append(", ".join(played))
	var lines: Array[String] = [
		texts.tr_key("training-banner", {"topic": texts.tr_key(LEARNING_TOPICS[view["topic"]]), "position": int(view["position"][0]), "count": int(view["position"][1]), "presentation": int(view["presentation"])}),
		texts.tr_key("training-contract", {"game": game, "bid": int(view["bid"]), "declarer": declarer}),
		texts.tr_key("training-role-declarer" if view["seat"] == view["declarer"] else "training-role-defender", {"seat": seat, "declarer": declarer}),
		texts.tr_key("training-hand") + ": " + ", ".join(hand)]
	for line in _dev_lines(["training-isolation"]):
		lines.insert(1, line)
	if view["own_skat"] != null:
		var skat: Array[String] = []
		for card in view["own_skat"]:
			skat.append(_card(int(card)))
		lines.append(texts.tr_key("training-discard") + ": " + ", ".join(skat))
	else:
		lines.append(texts.tr_key("training-skat-unknown"))
	lines.append(texts.tr_key("training-tricks") + ": " + "; ".join(tricks))
	lines.append(texts.tr_key("training-table") + ": " + (texts.tr_key("training-you-lead") if view["current_trick"].is_empty() else ", ".join(view["current_trick"].map(func(e): return texts.tr_key("seat-" + str(e[0]).to_lower()) + " " + _card(int(e[1]))))))
	lines.append(texts.tr_key("training-question") + ": " + _question_text(view["question"]))
	if view["help"] != null:
		lines.append_array(_derivation_lines(view["help"]))
		lines.append(texts.tr_key("retrieval-assisted"))
	if settled:
		lines.append(texts.tr_key("training-result"))
		lines.append_array(_feedback_lines(view["feedback"]))
		if view["assisted"]:
			lines.append(texts.tr_key("training-was-assisted"))
	lines.append_array(_dev_lines(["training-fixture-note"], {"version": int(view["task"]["version"])}))
	text.text = "\n".join(lines)
	var shown: Array = view["hand"].duplicate()
	if view["own_skat"] != null:
		shown.append_array(view["own_skat"])
	shown.append_array(_played_cards(view["current_trick"]))
	_faces(training_content.get_node("Scroll"), "Faces", shown)

# Card-play theme drills (#776): a strong player's themes, each a short drill of
# real card decisions with the coach's answer.
const CARD_THEMES := [["draw-trumpf", "theme-draw-trumpf"], ["schmieren", "theme-schmieren"],
	["play-through", "theme-play-through"], ["guard-ten", "theme-guard-ten"], ["count-points", "theme-count-points"],
	["null-play", "theme-null-play"]]

func _build_themes() -> void:
	var fold := FoldableContainer.new()
	fold.name = "Cards"
	var flow := HFlowContainer.new()
	for theme in CARD_THEMES:
		var button := Button.new()
		button.name = "Theme_" + str(theme[0])
		button.pressed.connect(_themes_start.bind(theme[0]))
		flow.add_child(button)
	fold.add_child(flow)
	training_content.get_node("Themes").add_child(fold)

func _themes_texts() -> void:
	var fold: FoldableContainer = training_content.get_node("Themes/Cards")
	fold.title = texts.tr_key("theme-group-cards")
	for theme in CARD_THEMES:
		fold.find_child("Theme_" + str(theme[0]), true, false).text = texts.tr_key(theme[1])

func _themes_start(theme: String) -> void:
	var error: String = app.start_theme(theme)
	if error != "":
		training_content.get_node("Error").text = texts.tr_key("theme-none")
		return
	training_content.get_node("Error").text = ""
	focus_active = false
	_drill_open("theme")

func _theme_wire(id: String) -> String:
	return {"draw-trumpf": "DrawTrumpf", "schmieren": "Schmieren", "play-through": "PlayThrough",
		"guard-ten": "GuardTen", "count-points": "CountPoints", "null-play": "NullPlay"}[id]

# One plain sentence for the reason of a drill position (same detectors as the
# debrief, no research wording).
func _theme_reason(reason: Variant) -> String:
	if reason is String:
		return texts.tr_key({"DrawTrump": "theme-reason-draw", "SaveTrump": "theme-reason-save-trump",
			"FeedPartner": "theme-reason-feed"}.get(reason, "coach-card-reason-unknown"))
	if reason.has("GuardTen"):
		return texts.tr_key("theme-reason-guard", {"card": _card(int(reason["GuardTen"]["ten"]))})
	if reason.has("LeadThrough"):
		return texts.tr_key("theme-reason-through", {"card": _card(int(reason["LeadThrough"]["card"])), "top": _card(int(reason["LeadThrough"]["top"]))})
	if reason.has("ShortWay"):
		return texts.tr_key("theme-reason-short-way", {"card": _card(int(reason["ShortWay"]["card"])), "top": _card(int(reason["ShortWay"]["top"]))})
	if reason.has("SaveAce"):
		return texts.tr_key("theme-reason-save-ace", {"card": _card(int(reason["SaveAce"]["ace"]))})
	if reason.has("CountPoints"):
		return texts.tr_key("theme-reason-count", {"target": int(reason["CountPoints"]["target"]), "needed": int(reason["CountPoints"]["needed"])})
	return texts.tr_key("coach-card-reason-unknown")

# The answer sentence of a Null drill position (#832).
func _theme_null(line: Dictionary) -> String:
	var kind: String = line.keys()[0]
	var data: Dictionary = line[kind]
	var args := {}
	for key in data:
		args[key] = _focus_cards(int(data[key])) if key == "below" else _card(int(data[key]))
	var key: String = {"StayUnder": "theme-null-stay-under", "ShedHigh": "theme-null-shed-high",
		"KeepGuard": "theme-null-keep-guard", "ThrowOff": "theme-null-throw-off", "Avoid": "theme-null-avoid",
		"LeaveToPartner": "theme-null-leave-partner", "LeaveToDeclarer": "theme-null-leave-declarer",
		"Lead": "theme-null-lead", "KeepLow": "theme-null-keep-low", "Force": "theme-null-force"}[kind]
	if data.has("below"):
		args["suit"] = _suit_name(int(data["card"]) / 8)
		if int(data["below"]) == 0:
			key += "-only-higher"
	return texts.tr_key(key, args)

func _pre_again(theme: String) -> void:
	$History.hide()
	training_active = true
	app.stop_training()
	_pre_start(theme)
	if not drill.visible:
		_training_open()

func _themes_again(theme: String) -> void:
	$History.hide()
	training_active = true
	app.stop_training()
	_themes_start(theme)
	if not drill.visible:
		_training_open()

# Pre-play theme drills (#797): bid limit, Hand or pickup, Drücken, the game and
# Kontra, each a short drill of real decisions with the coach's answer.
const PRE_THEMES := [["bid-limit", "pre-bid-limit", "BidLimit"], ["hand-or-skat", "pre-hand-or-skat", "HandOrSkat"],
	["discard", "pre-discard", "Discard"], ["null", "pre-null", "Null"], ["kontra", "pre-kontra", "Kontra"]]

func _build_pre_themes() -> void:
	var fold := FoldableContainer.new()
	fold.name = "PrePlay"
	var flow := HFlowContainer.new()
	for theme in PRE_THEMES:
		var button := Button.new()
		button.name = "Theme_" + str(theme[0])
		button.pressed.connect(_pre_start.bind(theme[0]))
		flow.add_child(button)
	fold.add_child(flow)
	training_content.get_node("Themes").add_child(fold)
	var own := Button.new()
	own.name = "PreMistakesEntry"
	own.pressed.connect(_pre_start.bind("own"))
	var content := training_content
	content.add_child(own)
	content.move_child(own, training_content.get_node("MistakesEntry").get_index() + 1)

func _pre_texts() -> void:
	var fold: FoldableContainer = training_content.get_node("Themes/PrePlay")
	fold.title = texts.tr_key("pre-group")
	for theme in PRE_THEMES:
		fold.find_child("Theme_" + str(theme[0]), true, false).text = texts.tr_key(theme[1])
	var own: int = int(JSON.parse_string(app.pre_theme_recent())["own"])
	var entry: Button = training_content.get_node("PreMistakesEntry")
	entry.visible = training_content.get_node("MistakesEntry").visible
	entry.text = texts.tr_key("pre-mistakes-entry", {"count": own})
	entry.disabled = own == 0
	entry.tooltip_text = texts.tr_key("pre-mistakes-intro") + (" " + texts.tr_key("pre-mistakes-none") if own == 0 else "")

func _pre_start(theme: String) -> void:
	var error: String = app.start_pre_theme(theme)
	if error != "":
		training_content.get_node("Error").text = texts.tr_key("pre-none")
		return
	training_content.get_node("Error").text = ""
	focus_active = false
	_drill_open("pre")

func _pre_theme_text(wire: String) -> String:
	for theme in PRE_THEMES:
		if theme[2] == wire:
			return texts.tr_key(theme[1])
	return ""

# One answer as the learner reads it.
func _pre_answer(answer: Dictionary, pos: Dictionary) -> String:
	var kind: String = answer.keys()[0]
	var value = answer[kind]
	match kind:
		"Limit":
			return texts.tr_key("pre-pass") if int(value) == 0 else str(int(value))
		"Hand":
			return texts.tr_key("pre-hand-yes" if value else "pre-hand-no")
		"Discard":
			return _focus_cards(int(value))
		"Game":
			return _game_name(value)
		"Kontra":
			var re: bool = pos["seat"] == pos["declarer"]
			return texts.tr_key(("pre-re-" if re else "pre-kontra-") + ("yes" if value else "no"))
	return ""

# The answer to a pre-play drill in at most three sentences, in the words of the
# live advice: the verdict, what to do and the reason from the own cards.
func _pre_lines(feedback: Dictionary, pos: Dictionary) -> Array[String]:
	var better: Dictionary = feedback["better"]
	var reason: Dictionary = feedback["reason"]
	var kind: String = reason.keys()[0]
	var d: Dictionary = reason[kind]
	var cards: Dictionary = feedback["cards"]
	var given: Variant = feedback["given"]
	var out: Array[String] = []
	if kind == "Kontra":
		# The verdict names the call; the two sentences after it, why.
		var args := {"better": _pre_answer(better, pos)}
		if given == null:
			out.append(texts.tr_key("pre-skipped", args))
		else:
			args["given"] = _pre_answer(given, pos)
			out.append(texts.tr_key("pre-correct" if feedback["correct"] else "pre-other", args))
	elif given != null:
		if feedback["correct"]:
			out.append(texts.tr_key("drill-verdict-right"))
		elif feedback["close"]:
			out.append(texts.tr_key("drill-verdict-close"))
		else:
			out.append(texts.tr_key("drill-verdict-other", {"given": _pre_answer(given, pos)}))
	match kind:
		"Limit":
			if int(d["limit"]) == 0:
				out.append(texts.tr_key("godot-bidding-advice-pass", {"reason": _pass_reason(d["game"], d["facts"])}))
			else:
				out.append(texts.tr_key("godot-bidding-advice-headline", {"hand": "no", "limit": int(d["limit"]), "game": _game_name(d["game"])}))
				_add_if_short(out, _bid_reason(d["game"], d["facts"]))
		"Hand":
			var key := "godot-bidding-advice-reason-pickup-helps"
			if better["Hand"]:
				key = "godot-bidding-advice-reason-hand-better" if int(d["hand_percent"]) >= int(d["pickup_percent"]) else "godot-bidding-advice-reason-hand-enough"
			out.append(texts.tr_key(key))
			_add_if_short(out, _bid_reason(d["game"], cards["facts"]))
		"Discard":
			out.append(texts.tr_key("coach-discard-recommend", {"cards": _mask_cards(int(better["Discard"])), "game": _game_name(d["game"])}))
			for line in _discard_reason_lines(d["reasons"]):
				_add_if_short(out, line)
		"Game":
			out.append(texts.tr_key("godot-declaration-advice-headline", {"game": _game_name(d["game"])}))
			if str(d["game"]) == "Null":
				var risk: Array = _mask_indices(int(cards["null_risk"]))
				_add_if_short(out, texts.tr_key("godot-bidding-advice-no-losers-null") if risk.is_empty()
					else texts.tr_key("godot-bidding-advice-losers-null", {"cards": _card_list(risk), "count": risk.size()}))
			else:
				_add_if_short(out, _bid_reason(d["game"], cards["facts"]))
		"Kontra":
			var kontra: Dictionary = cards["kontra"]
			for entry in [["trumpf", "coach-kontra-cards-trumpf"], ["heavy", "coach-kontra-cards-heavy"],
					["null", "coach-kontra-cards-null-risk" if d["declarer"] else "coach-kontra-cards-null-low"],
					["strongest", "coach-kontra-cards-null-safe" if str(pos["contract"]["game"]) == "Null" else "coach-kontra-cards-strongest"]]:
				if not kontra[entry[0]].is_empty():
					_add_if_short(out, texts.tr_key(entry[1], {"cards": _card_list(kontra[entry[0]])}))
					break
			_add_if_short(out, _kontra_reading(d["declarer"], str(d["reading"]), int(d["declarer_percent"])))
	if feedback["played"] != null:
		_add_if_short(out, texts.tr_key("pre-played", {"answer": _pre_answer(feedback["played"], pos)}))
	return out

# A further sentence only while the answer stays within three. A list of cards
# without a full stop is one too.
func _add_if_short(out: Array[String], sentence: String) -> void:
	var ends := RegEx.create_from_string("[.!?](\\s|$)")
	var total := 0
	for part in out + [sentence]:
		total += ends.search_all(part).size() + int(not part.right(1) in [".", "!", "?"])
	if total <= 3:
		out.append(sentence)

# "Meine Fehler" (#743): positions of the learner's own weaker card plays,
# replayed from the exact stored permitted view.
func _mistakes_start() -> void:
	if _training_error(app.start_mistakes()):
		return
	focus_active = false
	_drill_open("mistakes")

# The card drills are played on the felt (#870): over the whole window, the
# game waits hidden and unchanged.
func _drill_open(kind: String) -> void:
	training_active = true
	$TrainingWindow.hide()
	$TrainingWindow.exclusive = false
	$Layout.visible = false
	drill.open(kind)

# The table is in front: not behind settings, a window or the club game entry.
func table_in_front() -> bool:
	return %Table.is_visible_in_tree() and not replay_active and not training_active and not %Entry.visible

func _focus_start(family: String) -> void:
	if not _training_error(app.start_focus(JSON.stringify(family))):
		focus_active = true
		_training_show()

# The fresh position offered after a settled catalogue answer (#587, #642).
# When no position is found the window says so and the catalogue session stays.
func _fresh_start() -> void:
	_training_error(app.start_fresh_position())
	_training_show()

# "Practise this theme" from a review or debriefing moment: the catalogue
# session of the concept's family, as from the menu; closing returns unchanged.
func _practise_moment(concept: String) -> void:
	# Both windows are exclusive: the replay waits hidden, state kept.
	if $Replay.visible:
		replay_hidden = true
		$Replay.hide()
	focus_active = false
	training_active = true
	app.stop_training()
	if not _training_error(app.start_focus_from_moment(JSON.stringify(concept))):
		focus_active = true
	_training_show()
	$TrainingWindow.exclusive = true
	$TrainingWindow.popup_centered.call_deferred()

# "Practise this theme" after a settled live question: the same session,
# nothing of the live position passed in; closing returns to the live game.
func _practise_live() -> void:
	focus_active = false
	training_active = true
	app.stop_training()
	if not _training_error(app.start_focus_from_live()):
		focus_active = true
	_training_show()
	$TrainingWindow.exclusive = true
	$TrainingWindow.popup_centered.call_deferred()

func _practise_button(box: Node, concept: String, named := false) -> void:
	if app.moment_family(JSON.stringify(concept)) == "":
		return
	var practise := Button.new()
	practise.name = "Practise" + concept
	practise.text = texts.tr_key("godot-practise-theme-named", {"theme": texts.tr_key(CONCEPT_KEYS[concept])}) if named else texts.tr_key("godot-practise-theme")
	practise.pressed.connect(_practise_moment.bind(concept))
	box.add_child(practise)

func _focus_button(container: Control, label: String, command: Variant) -> void:
	var button := Button.new()
	button.text = texts.tr_key(label)
	button.pressed.connect(_training_command.bind(command))
	container.add_child(button)

func _next_lead_position(position: int) -> String:
	return texts.tr_key(["godot-focus-next-lead-first", "godot-focus-next-lead-second", "godot-focus-next-lead-third"][position - 1])

func _focus_cards(mask: int) -> String:
	var cards: Array[String] = []
	for index in 32:
		if mask & (1 << index):
			cards.append(_card(index))
	return ", ".join(cards)

# The card indices of a focus position's own Skat mask.
func _own_skat(mask: Variant) -> Array:
	return [] if mask == null else _mask_indices(int(mask))

# The own Skat of the table view.
func _live_skat(view: Dictionary) -> Array:
	return [] if view["own_skat"] == null else view["own_skat"]

# `skat` lists the viewer's own known Skat: such a card is not on the table.
func _observation_label(option: Variant, skat: Array = []) -> String:
	if option is Dictionary:
		var card := int(option["Card"])
		var key := "godot-focus-observe-skat-card" if skat.any(func(c): return int(c) == card) else "godot-focus-observe-card"
		return texts.tr_key(key, {"card": _card(card)})
	return texts.tr_key({"OwnHand": "godot-focus-observe-hand", "TrumpfCount": "godot-focus-observe-trumpf", "SeatOrder": "godot-focus-observe-seats"}[option])

# The catalogue by topic (#734): one collapsible group per theme instead of a
# wall of buttons. A family the table does not list lands in "More".
const FAMILY_GROUPS := [
	["Hand", ["HandStructure", "GameValue", "Druecken"]],
	["Trumpf", ["RemainingTrumpf", "TrumpfStanding", "OpposingTrumpf", "TrumpfRange"]],
	["Reading", ["ProvenVoid", "PublicReading", "TrickNews", "FollowSuit"]],
	["Defence", ["SideCardVulnerability", "PartnerOvertaking", "PartnerLead", "TrickSafety", "NextLead"]],
	["Null", ["NullOvertaking", "NullDefender", "NullExposure"]],
	["Augen", ["AugenBalance", "AugenTarget"]],
]

func _build_catalogue() -> void:
	var box := training_content.get_node("Families")
	var listed := []
	for group in FAMILY_GROUPS:
		listed.append_array(group[1])
	var groups: Array = FAMILY_GROUPS.duplicate()
	var more := []
	for family in FOCUS_FAMILIES:
		if not family in listed:
			more.append(family)
	if not more.is_empty():
		groups.append(["More", more])
	for index in groups.size():
		var group: Array = groups[index]
		var fold := FoldableContainer.new()
		fold.name = "Group" + group[0]
		fold.folded = index != 0
		var flow := HFlowContainer.new()
		for family in group[1]:
			if not FOCUS_FAMILIES.has(family):
				continue
			var button := Button.new()
			button.name = family
			button.pressed.connect(_focus_start.bind(family))
			flow.add_child(button)
		fold.add_child(flow)
		box.add_child(fold)

func _family_button(family: String) -> Button:
	return training_content.get_node("Families").find_child(family, true, false)

# Research and disclaimer paragraphs: shown only with the developer option.
func _dev_lines(keys: Array, args := {}) -> Array[String]:
	var out: Array[String] = []
	if developer:
		for key in keys:
			out.append(texts.tr_key(key, args))
	return out

func _focus_show() -> void:
	var view: Dictionary = JSON.parse_string(app.focus_view())
	var entry: Dictionary = view["entry"]
	var pos: Dictionary = view["position"]
	var question: Dictionary = entry["question"]
	var settled: bool = view["settled"]
	var validation = entry.get("validation")
	validation_active = validation != null
	validation_open = validation_active and not settled
	var stopped: bool = validation_active and entry["action"] is String and entry["action"] == "Stopped"
	# The faces always show this position's own hand, never a former training's.
	_faces(training_content.get_node("Scroll"), "Faces", _mask_indices(int(pos["hand"])))
	var step = view.get("observation")
	var observing: bool = step != null and step["pending"]
	var controls := training_content.get_node("Controls")
	controls.visible = not stopped
	var numeric: bool = not (question.has("Consequence") or question.has("NextLead") or question.has("NullOvertake") or question.has("NullStay") or question.has("PublicReading") or question.has("NullExposure") or question.has("FollowSuit") or question.has("PartnerLead") or question.has("TrickSafety") or question.has("AugenTarget"))
	controls.get_node("Value").visible = numeric
	controls.get_node("Answer").visible = numeric
	controls.get_node("Value").editable = not settled and not observing
	controls.get_node("Value").max_value = 400 if question.has("LowestValue") else (61 if question.has("Balance") else 32)
	controls.get_node("Answer").disabled = settled or observing
	controls.get_node("Help").disabled = settled or view["feedback"] != null
	controls.get_node("Skip").disabled = settled
	controls.get_node("Retry").disabled = not settled
	controls.get_node("Next").disabled = not settled
	var extra := training_content.get_node("FocusControls")
	for child in extra.get_children():
		extra.remove_child(child)
		child.queue_free()
	var skat := _own_skat(pos["own_skat"])
	if observing:
		for option in step["options"]:
			var button := Button.new()
			button.text = _observation_label(option, skat)
			button.pressed.connect(_training_command.bind({"Observe": {"Card": int(option["Card"])} if option is Dictionary else option}))
			extra.add_child(button)
	if not settled and not observing:
		if question.has("NextLead"):
			for leader in ["Vorhand", "Mittelhand", "Hinterhand"]:
				for position in [1, 2, 3]:
					var choice := Button.new()
					choice.text = texts.tr_key("godot-focus-next-lead-choice", {"seat": _seat_name(leader), "position": _next_lead_position(position)})
					choice.pressed.connect(_training_command.bind({"Answer": {"NextLead": {"leader": leader, "declarer_position": position}}}))
					extra.add_child(choice)
		if question.has("NullOvertake"):
			for choice in [["godot-focus-null-overtake-possible", "Possible"], ["godot-focus-null-overtake-certain", "Certain"], ["godot-focus-null-overtake-absent", "Absent"]]:
				_focus_button(extra, choice[0], {"Answer": choice[1]})
		if question.has("NullExposure"):
			for choice in [["godot-focus-null-exposure-possible", "Possible"], ["godot-focus-null-exposure-certain", "Certain"], ["godot-focus-null-exposure-absent", "Absent"]]:
				_focus_button(extra, choice[0], {"Answer": choice[1]})
		if question.has("NullStay"):
			for choice in [["godot-focus-null-stay-possible", "Possible"], ["godot-focus-null-stay-certain", "Certain"], ["godot-focus-null-stay-absent", "Absent"]]:
				_focus_button(extra, choice[0], {"Answer": choice[1]})
		if question.has("PublicReading"):
			var asked: Dictionary = question["PublicReading"]
			var names := {"seat": _seat_name(asked["seat"]), "suit": _suit_name(SUITS[asked["suit"]])}
			for choice in [["godot-focus-reading-possible", "Possible"], ["godot-focus-reading-certain", "Certain"], ["godot-focus-reading-absent", "Absent"]]:
				var button := Button.new()
				button.text = texts.tr_key(choice[0], names)
				button.pressed.connect(_training_command.bind({"Answer": choice[1]}))
				extra.add_child(button)
		if question.has("FollowSuit"):
			var asked: Dictionary = question["FollowSuit"]
			var names := {"seat": _seat_name(asked["seat"]), "suit": _suit_name(SUITS[asked["suit"]])}
			for choice in [["godot-focus-follow-possible", "Possible"], ["godot-focus-follow-certain", "Certain"], ["godot-focus-follow-absent", "Absent"]]:
				var button := Button.new()
				button.text = texts.tr_key(choice[0], names)
				button.pressed.connect(_training_command.bind({"Answer": choice[1]}))
				extra.add_child(button)
		if question.has("PartnerLead"):
			for choice in [["godot-focus-partner-lead-possible", "Possible"], ["godot-focus-partner-lead-certain", "Certain"], ["godot-focus-partner-lead-absent", "Absent"]]:
				_focus_button(extra, choice[0], {"Answer": choice[1]})
		if question.has("AugenTarget"):
			for choice in [["godot-focus-target-reached", "Certain"], ["godot-focus-target-open", "Possible"], ["godot-focus-target-missed", "Absent"]]:
				_focus_button(extra, choice[0], {"Answer": choice[1]})
		if question.has("Consequence") or question.has("TrickSafety"):
			for choice in [["focus-possible", "Possible"], ["focus-certain", "Certain"], ["focus-absent", "Absent"]]:
				_focus_button(extra, choice[0], {"Answer": choice[1]})
		for level in [["retrieval-visible", "VisibleAid"], ["retrieval-request", "RevealOnRequest"], ["retrieval-answer", "AnswerBeforeReveal"]]:
			_focus_button(extra, level[0], {"Assistance": level[1]})
	_validation_form_show(entry, validation, settled and not stopped, view)
	# After a settled catalogue answer of a theme with a generator, never forced.
	var fresh = view.get("fresh")
	var offer: bool = view.get("fresh_offer", false)
	var side: bool = view["family"] == "SideCardVulnerability"
	if offer:
		var button := Button.new()
		button.name = "FreshPosition"
		button.text = texts.tr_key("godot-focus-fresh-offer" if side else "godot-focus-fresh-family-offer")
		button.pressed.connect(_fresh_start)
		extra.add_child(button)
	var lines: Array[String] = [texts.tr_key(FOCUS_FAMILIES[view["family"]]),
		texts.tr_key("validation-position" if validation_active else "focus-position", {"number": int(view["number"]), "count": int(view["count"])}) if fresh == null else (texts.tr_key("godot-focus-fresh-position", {"seed": int(fresh["seed"]), "number": int(fresh["revision"])}) if developer else texts.tr_key("godot-focus-fresh-position-learner"))]
	if validation_active:
		lines.append_array([texts.tr_key("validation-title"), "%s@%d" % [entry["task"]["id"], int(entry["task"]["version"])],
			texts.tr_key("validation-build", {"build": validation["build"]}), texts.tr_key("validation-exposure-note")])
		lines.append(texts.tr_key("validation-first" if entry["eligible"] and not entry["assisted"] else "focus-practice"))
		if stopped:
			lines.append(texts.tr_key("validation-stopped"))
			training_content.get_node("Scroll/Text").text = "\n".join(lines)
			return
		lines.append(texts.tr_key("training-isolation"))
	else:
		lines.append_array(_dev_lines(["focus-unseen" if entry["eligible"] and not entry["assisted"] else "focus-practice", "focus-limits", "training-isolation"]))
	lines.append(texts.tr_key({"VisibleAid": "retrieval-visible", "RevealOnRequest": "retrieval-request", "AnswerBeforeReveal": "retrieval-answer"}[entry["assistance"]]))
	if offer:
		lines.append(texts.tr_key("godot-focus-fresh-note" if side else "godot-focus-fresh-family-note"))
	if pos["phase"] == "Reizen" or pos["phase"] == "Ansage" or pos["phase"] == "Druecken":
		_focus_preplay_show(view, lines)
		return
	var seat := _seat_name(pos["seat"])
	var declarer := _seat_name(pos["declarer"])
	var contract: Dictionary = pos["contract"]
	var game := " · ".join(_contract_parts(contract["game"], contract["hand"], contract))
	lines.append(texts.tr_key("training-contract", {"game": game, "bid": int(pos["bid"]), "declarer": declarer}))
	lines.append(texts.tr_key("training-role-declarer" if pos["seat"] == pos["declarer"] else "training-role-defender", {"seat": seat, "declarer": declarer}))
	for trick in pos["tricks"]:
		lines.append(texts.tr_key("training-trick", {"number": pos["tricks"].find(trick) + 1, "leader": _seat_name(trick["leader"]), "winner": _seat_name(trick["winner"])}))
		lines.append(_card_list(trick["cards"]))
	var current: Dictionary = pos["current_trick"]
	if current["leader"] != null:
		lines.append(texts.tr_key("focus-leader", {"seat": _seat_name(current["leader"])}))
	var played: Array = current["cards"].filter(func(card): return card != null)
	lines.append(texts.tr_key("training-table") + ": " + (_card_list(played) if not played.is_empty() else texts.tr_key("training-you-lead")))
	lines.append(texts.tr_key("training-hand") + ": " + _focus_cards(int(pos["hand"])))
	if pos["own_skat"] == null:
		lines.append(texts.tr_key("training-skat-unknown"))
	else:
		lines.append(texts.tr_key("godot-focus-skat-own", {"cards": _focus_cards(int(pos["own_skat"]))}))
	if question.has("Count"):
		lines.append(_question_text(question["Count"]))
	elif question.has("Balance"):
		var asked: Dictionary = question["Balance"]
		lines.append(texts.tr_key({"DeclarerTo61": "godot-focus-question-balance-61", "DefendersTo60": "godot-focus-question-balance-60", "DefendersTo31": "godot-focus-question-balance-31"}[asked["target"]], {"card": _card(int(asked["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-balance-note"))
	elif question.has("TrumpfStanding"):
		lines.append(texts.tr_key("godot-focus-question-standing", {"card": _card(int(question["TrumpfStanding"]["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-standing-note"))
	elif question.has("TrickSafety"):
		var safety: Dictionary = question["TrickSafety"]
		lines.append(texts.tr_key({"Any": "godot-focus-question-safety-any", "Higher": "godot-focus-question-safety-higher", "Trumping": "godot-focus-question-safety-trumping"}[safety["aspect"]], {"card": _card(int(safety["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-safety-note"))
	elif question.has("AugenTarget"):
		var asked: Dictionary = question["AugenTarget"]
		lines.append(texts.tr_key("godot-focus-question-target-declarer" if asked["side"] == "Declarer" else "godot-focus-question-target-defenders", {"threshold": int(asked["threshold"])}))
		lines.append(texts.tr_key("godot-focus-target-note"))
	elif question.has("Opposing"):
		var asked: Dictionary = question["Opposing"]
		lines.append(texts.tr_key({"Fewest": "godot-focus-question-opposing-fewest", "Most": "godot-focus-question-opposing-most"}[asked["bound"]], {"card": _card(int(asked["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-opposing-note"))
	elif question.has("FollowSuit"):
		var asked: Dictionary = question["FollowSuit"]
		var names := {"seat": _seat_name(asked["seat"]), "suit": _suit_name(SUITS[asked["suit"]])}
		lines.append(texts.tr_key("godot-focus-question-follow", names))
		lines.append(texts.tr_key("godot-focus-follow-note", names))
	elif question.has("PublicReading"):
		var asked: Dictionary = question["PublicReading"]
		lines.append(texts.tr_key("godot-focus-question-reading", {"seat": _seat_name(asked["seat"]), "suit": _suit_name(SUITS[asked["suit"]])}))
		lines.append(texts.tr_key("godot-focus-reading-note"))
	elif question.has("TrickNews"):
		lines.append(texts.tr_key("godot-focus-question-news"))
		lines.append(texts.tr_key("godot-focus-news-note"))
	elif question.has("TrumpfRange"):
		var asked: Dictionary = question["TrumpfRange"]
		lines.append(texts.tr_key({"Smallest": "godot-focus-question-range-smallest", "Largest": "godot-focus-question-range-largest"}[asked["bound"]], {"whose": _range_whose(asked["whose"]), "seat": _seat_name(asked["seat"])}))
		lines.append(texts.tr_key("godot-focus-range-note"))
	elif question.has("NextLead"):
		lines.append(texts.tr_key("godot-focus-question-next-lead", {"card": _card(int(question["NextLead"]["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-next-lead-prompt-note"))
	elif question.has("NullExposure"):
		lines.append(texts.tr_key("godot-focus-question-null-exposure", {"suit": _suit_name(["Kreuz", "Pik", "Herz", "Karo"].find(question["NullExposure"]["suit"]))}))
		lines.append(texts.tr_key("godot-focus-null-exposure-note"))
	elif question.has("NullStay"):
		lines.append(texts.tr_key("godot-focus-question-null-stay", {"card": _card(int(question["NullStay"]["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-null-stay-prompt-note"))
	elif question.has("NullOvertake"):
		lines.append(texts.tr_key("godot-focus-question-null-overtake", {"card": _card(int(question["NullOvertake"]["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-null-overtake-prompt-note"))
	elif question.has("PartnerLead"):
		lines.append(texts.tr_key("godot-focus-question-partner-lead", {"card": _card(int(question["PartnerLead"]["action"]["Play"]))}))
		lines.append(texts.tr_key("godot-focus-partner-lead-prompt-note"))
	else:
		var q: Dictionary = question["Consequence"]
		lines.append(texts.tr_key("focus-question-abstich" if q["kind"] == "Abstich" else "focus-question-overtake", {"card": _card(int(q["action"]["Play"]))}))
		lines.append(texts.tr_key("focus-judgement-note"))
	if observing:
		lines.append(texts.tr_key("godot-focus-observe-title"))
		lines.append(texts.tr_key("godot-focus-observe-note"))
	elif step != null and step["response"] is Dictionary:
		lines.append(texts.tr_key("godot-focus-observed", {"choice": _observation_label(step["response"]["Chosen"], _own_skat(view["position"]["own_skat"]))}))
		lines.append(texts.tr_key("godot-focus-observed-supported" if step["matching"] else "godot-focus-observed-other"))
	elif step != null:
		lines.append(texts.tr_key("godot-focus-observation-skipped"))
	var feedback = view["feedback"]
	if feedback != null:
		lines.append(texts.tr_key("training-result" if settled else "retrieval-help"))
		if settled:
			var action = entry["action"]
			if action is Dictionary and action.has("Answer"):
				var answer: Dictionary = action["Answer"]
				lines.append(texts.tr_key("focus-unscored" if answer["expected"] == null else ("focus-correct" if answer["given"] == answer["expected"] else "focus-incorrect")))
			elif action is String and action == "Unclear":
				lines.append(texts.tr_key("validation-unclear-result"))
			else:
				lines.append(texts.tr_key("focus-skipped"))
		if feedback.has("Count") and feedback["Count"] != null:
			var derivation: Dictionary = feedback["Count"]
			lines.append_array(_derivation_lines(derivation))
			if derivation.has("ProvenVoids"):
				var names: Array[String] = []
				for index in 3:
					if derivation["ProvenVoids"]["seats"][index]:
						names.append(_seat_name(["Vorhand", "Mittelhand", "Hinterhand"][index]))
				if not names.is_empty():
					lines.append(texts.tr_key("training-void-seats", {"seats": ", ".join(names)}))
		elif feedback.has("Balance"):
			lines.append_array(_focus_balance_feedback(feedback["Balance"]))
		elif feedback.has("TrumpfStanding"):
			lines.append_array(_focus_standing_feedback(int(question["TrumpfStanding"]["action"]["Play"]), feedback["TrumpfStanding"]))
		elif feedback.has("TrickSafety"):
			lines.append_array(_focus_safety_feedback(int(question["TrickSafety"]["action"]["Play"]), view["expected"], feedback["TrickSafety"]["facts"]))
		elif feedback.has("AugenTarget"):
			lines.append_array(_focus_target_feedback(feedback["AugenTarget"]))
		elif feedback.has("Opposing"):
			var left = feedback["Opposing"]["left"]
			if left != null:
				lines.append(texts.tr_key("godot-focus-why-opposing", {"min": int(left["min"]), "max": int(left["max"])}))
				if left["none_left"]:
					lines.append(texts.tr_key("godot-focus-opposing-none"))
		elif feedback.has("FollowSuit"):
			lines.append_array(_focus_follow_feedback(feedback["FollowSuit"]))
		elif feedback.has("PublicReading"):
			lines.append_array(_focus_reading_feedback(feedback["PublicReading"]))
		elif feedback.has("TrickNews"):
			lines.append_array(_focus_news_feedback(feedback["TrickNews"]))
		elif feedback.has("TrumpfRange"):
			lines.append_array(_focus_range_feedback(feedback["TrumpfRange"], question["TrumpfRange"]["seat"]))
		elif feedback.has("NextLead"):
			var lead = feedback["NextLead"]
			if lead != null:
				lines.append(texts.tr_key("godot-focus-next-lead-result", {"seat": _seat_name(lead["leader"]), "declarer": declarer, "position": _next_lead_position(int(lead["declarer_position"]))}))
			lines.append(texts.tr_key("godot-focus-next-lead-note"))
		elif feedback.has("NullExposure"):
			var exposure = feedback["NullExposure"]
			if exposure != null:
				var args := {"suit": _suit_name(int(exposure["lowest"]) / 8), "lowest": _card(int(exposure["lowest"])), "cards": _focus_cards(int(exposure["lower"]))}
				lines.append(texts.tr_key({"Absent": "godot-focus-why-null-exposure-absent", "Possible": "godot-focus-why-null-exposure-possible", "Certain": "godot-focus-why-null-exposure-certain"}[exposure["exposure"]], args))
			lines.append(texts.tr_key("godot-focus-null-exposure-limit"))
		elif feedback.has("NullStay"):
			var stay = feedback["NullStay"]
			if stay != null:
				lines.append(texts.tr_key({"Never": "godot-focus-null-stay-absent", "Possible": "godot-focus-null-stay-possible", "Certain": "godot-focus-null-stay-certain"}[stay["outcome"]]))
				if stay["partner_between"]:
					lines.append(texts.tr_key("godot-focus-null-stay-between"))
			lines.append(texts.tr_key("godot-focus-null-stay-note"))
		elif feedback.has("NullOvertake"):
			var overtake = feedback["NullOvertake"]
			if overtake != null:
				lines.append(texts.tr_key({"Never": "godot-focus-null-overtake-absent", "Possible": "godot-focus-null-overtake-possible", "Certain": "godot-focus-null-overtake-certain"}[overtake["outcome"]]))
				lines.append(texts.tr_key("godot-focus-null-overtake-evidence", {"unseen": _card_count(overtake["higher_unseen"]), "cards": _card_count(overtake["higher_possible"])}))
			lines.append(texts.tr_key("godot-focus-null-overtake-note"))
		elif feedback.has("PartnerLead"):
			var takes = feedback["PartnerLead"]
			if takes != null:
				lines.append(texts.tr_key({"Absent": "godot-focus-partner-lead-absent", "Possible": "godot-focus-partner-lead-possible", "Certain": "godot-focus-partner-lead-certain"}[takes]))
			lines.append(texts.tr_key("godot-focus-partner-lead-note"))
		elif feedback.has("Consequences"):
			if view["expected"] != null:
				lines.append(texts.tr_key({"Possible": "focus-possible", "Certain": "focus-certain", "Absent": "focus-absent"}[view["expected"]]))
			for mechanism in feedback["Consequences"]:
				if mechanism.has("Abstich"):
					var a: Dictionary = mechanism["Abstich"]
					lines.append(texts.tr_key("focus-abstich-certain-evidence" if a["certainty"] == "Certain" else "focus-abstich-evidence", {"seat": _seat_name(a["seat"]), "suit": _suit_name(int(a["card"]) / 8), "cards": _card_count(a["suit_unseen"]), "trumps": _card_count(a["trumpf_unseen"])}))
				else:
					var o: Dictionary = mechanism["Overtake"]
					lines.append(texts.tr_key("focus-overtake-evidence", {"seat": _seat_name(o["partner"]), "cards": _card_count(o["higher"]), "trumping": texts.tr_key("focus-trumping-possible" if o["trumping"] else "focus-no-trumping")}))
			lines.append(texts.tr_key("focus-boundary-note"))
	if feedback == null and entry["action"] is String and entry["action"] == "Unclear":
		lines.append(texts.tr_key("validation-unclear-result"))
	if entry["assisted"]:
		lines.append(texts.tr_key("training-was-assisted"))
	if validation_active and settled and int(view["number"]) == 4:
		lines.append(texts.tr_key("validation-complete"))
	training_content.get_node("Scroll/Text").text = "\n".join(lines)

# The shared learner form of a reserved task: prior exposure, own words,
# clarity, unexpected aid and "task unclear"; reset for every new attempt.
func _validation_form_show(entry: Dictionary, validation: Variant, settled: bool, view: Dictionary) -> void:
	var form := training_content.get_node("ValidationForm")
	var open: bool = validation != null and not settled and not (entry["action"] is String and entry["action"] == "Stopped")
	form.visible = open
	if validation == null:
		validation_attempt = null
		return
	training_content.get_node("Controls/Next").disabled = not settled or int(view["number"]) >= 4
	training_content.get_node("ChooseTopic").visible = false  # a reserved session is left only through the return button
	if validation_attempt != entry["attempt"]:
		validation_attempt = entry["attempt"]
		form.get_node("Prior").select(2)
		form.get_node("OwnWords").text = ""
		form.get_node("Clarity").text = ""
	form.get_node("UnexpectedAid").text = texts.tr_key("validation-unexpected-aid")
	form.get_node("Unclear").text = texts.tr_key("validation-unclear")
	form.get_node("PriorLabel").text = texts.tr_key("validation-prior")
	for index in 3:
		form.get_node("Prior").set_item_text(index, texts.tr_key(["validation-none", "validation-seen", "validation-unknown"][index]))
	form.get_node("Prior").accessibility_name = texts.tr_key("validation-prior")
	form.get_node("OwnWordsLabel").text = texts.tr_key("validation-own-words")
	form.get_node("OwnWords").accessibility_name = texts.tr_key("validation-own-words")
	form.get_node("ClarityLabel").text = texts.tr_key("validation-clarity")
	form.get_node("Clarity").accessibility_name = texts.tr_key("validation-clarity")

# Augen balance: only the sides' proven Augen after the named last-seat card;
# the defenders' count never includes the unknown Skat.
func _focus_balance_feedback(feedback: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	var balance = feedback["balance"]
	if balance == null:
		return lines
	var won := texts.tr_key("godot-focus-balance-trick-won" if balance["declarer_wins"] == (feedback["target"] == "DeclarerTo61") else "godot-focus-balance-trick-lost")
	if feedback["target"] == "DeclarerTo61":
		lines.append(texts.tr_key("godot-focus-why-balance-declarer", {"augen": int(balance["declarer_augen"]), "trick": won, "lacks": int(balance["declarer_to_61"])}))
	else:
		var to60: bool = feedback["target"] == "DefendersTo60"
		lines.append(texts.tr_key("godot-focus-why-balance-defenders", {"augen": int(balance["defenders_augen"]), "trick": won, "goal": 60 if to60 else 31, "lacks": int(balance["defenders_to_60" if to60 else "defenders_to_31"])}))
	return lines

# Reachable Augen target: the asked side's counting bound from the permitted
# view; reached, open or out of reach, with the totals it rests on.
func _focus_target_feedback(feedback: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	var range = feedback["range"]
	if range == null:
		return lines
	var at: int = [31, 61, 90].find(int(feedback["threshold"]))
	lines.append(texts.tr_key({"Reached": "godot-focus-target-reached", "Open": "godot-focus-target-open", "Missed": "godot-focus-target-missed"}[range["settled"][at]]))
	lines.append(texts.tr_key("godot-focus-why-target-declarer" if feedback["side"] == "Declarer" else "godot-focus-why-target-defenders", {"threshold": int(feedback["threshold"]), "proven": int(range["proven"]), "min": int(range["min"]), "max": int(range["max"])}))
	return lines

# Higher Trumpf still out: the unseen Trumpf above the named own card and how
# many can be in the other two hands; an unknown Skat may hold some of them.
func _focus_standing_feedback(card: int, standing: Variant) -> Array[String]:
	var lines: Array[String] = []
	if standing == null:
		return lines
	var args := {"card": _card(card), "cards": _focus_cards(int(standing["unseen"])), "min": int(standing["min"]), "max": int(standing["max"])}
	if standing["none_above"] and int(standing["unseen"]) == 0:
		lines.append(texts.tr_key("godot-focus-why-standing-none", args))
	elif standing["min"] == standing["max"]:
		lines.append(texts.tr_key("godot-focus-why-standing-exact", args))
	else:
		lines.append(texts.tr_key("godot-focus-why-standing-skat", args))
	return lines

# Trumpf range: the exact range of the asked seat and the public Trumpf counts
# behind it; no card is recommended.
func _range_whose(whose: String) -> String:
	return texts.tr_key({"Declarer": "godot-focus-range-declarer", "Partner": "godot-focus-range-partner"}[whose])

func _focus_range_feedback(feedback: Dictionary, seat: String) -> Array[String]:
	var lines: Array[String] = []
	var evidence = feedback["evidence"]
	if evidence == null:
		return lines
	lines.append(texts.tr_key("godot-focus-why-range", {"whose": _range_whose(feedback["whose"]), "seat": _seat_name(seat), "min": int(evidence["min"]), "max": int(evidence["max"]), "own": int(evidence["own"]), "played": int(evidence["played"]), "unseen": int(evidence["unseen"])}))
	var names: Array[String] = []
	for index in 3:
		if evidence["void"][index]:
			names.append(_seat_name(["Vorhand", "Mittelhand", "Hinterhand"][index]))
	if not names.is_empty():
		lines.append(texts.tr_key("godot-focus-range-void", {"seats": ", ".join(names)}))
	return lines

const SUITS := {"Kreuz": 0, "Pik": 1, "Herz": 2, "Karo": 3}

# Public reading: what the public cards settle per seat and which seats the own
# cards sharpen. Evidence only; no card is recommended.
func _focus_reading_feedback(evidence: Variant) -> Array[String]:
	var lines: Array[String] = []
	if evidence == null:
		return lines
	var suit := _suit_name(SUITS[evidence["suit"]])
	lines.append(texts.tr_key("godot-focus-why-reading-unplayed", {"suit": suit, "cards": _focus_cards(int(evidence["unplayed"]))}))
	var status := {"Possible": "godot-focus-reading-status-possible", "Certain": "godot-focus-reading-status-certain", "Absent": "godot-focus-reading-status-absent"}
	for index in 3:
		var seat := _seat_name(["Vorhand", "Mittelhand", "Hinterhand"][index])
		lines.append(texts.tr_key("godot-focus-why-reading-public", {"seat": seat, "status": texts.tr_key(status[evidence["public"][index]])}))
		if evidence["sharpened"][index]:
			lines.append(texts.tr_key("godot-focus-why-reading-sharpened", {"seat": seat, "status": texts.tr_key(status[evidence["private"][index]])}))
	lines.append(texts.tr_key("godot-focus-reading-skat"))
	return lines

# Trick safety: the answer and only the unseen cards that could beat the named
# card; no card is recommended.
func _focus_safety_feedback(card: int, expected: Variant, facts: Variant) -> Array[String]:
	var lines: Array[String] = []
	if facts == null:
		return lines
	if expected != null:
		lines.append(texts.tr_key({"Possible": "focus-possible", "Certain": "focus-certain", "Absent": "focus-absent"}[expected]))
	var args := {"card": _card(card)}
	args["cards"] = _focus_cards(int(facts["higher_unseen"]))
	lines.append(texts.tr_key("godot-focus-safety-higher-unseen" if int(facts["higher_unseen"]) != 0 else "godot-focus-safety-higher-none", args))
	args["cards"] = _focus_cards(int(facts["trumps_unseen"]))
	lines.append(texts.tr_key("godot-focus-safety-trumps-unseen" if int(facts["trumps_unseen"]) != 0 else "godot-focus-safety-trumps-none", args))
	lines.append(texts.tr_key("godot-focus-safety-note-after"))
	return lines

# Trick news: the voids and Trumpf ranges the last trick newly proved for the
# two other seats, from the leading seat's view only.
func _focus_news_feedback(news: Variant, none_key := "godot-focus-why-news-none") -> Array[String]:
	var lines: Array[String] = []
	if news == null:
		return lines
	var shown := false
	for shift in news["trumpf"]:
		var seat: String = shift["seat"]
		var follow = news["new_voids"][["Vorhand", "Mittelhand", "Hinterhand"].find(seat)]
		var before: Dictionary = shift["before"]
		var after: Dictionary = shift["after"]
		var moved: bool = int(after["min"]) != maxi(int(before["min"]) - int(shift["played_trumpf"]), 0) or int(after["max"]) != maxi(int(before["max"]) - int(shift["played_trumpf"]), 0)
		if follow != null:
			lines.append(texts.tr_key("godot-focus-why-news-void", {"seat": _seat_name(seat), "class": _class_name(follow)}))
			shown = true
		if moved:
			lines.append(texts.tr_key("godot-focus-why-news-range", {"seat": _seat_name(seat), "min": int(after["min"]), "max": int(after["max"]), "before": "%d-%d" % [int(before["min"]), int(before["max"])]}))
			shown = true
	if not shown:
		lines.append(texts.tr_key(none_key))
	return lines

# Follow suit: the cards of the suit the leader has not seen and the status of
# both other seats. Evidence only; no card is recommended.
func _focus_follow_feedback(evidence: Variant, skat_key := "godot-focus-reading-skat") -> Array[String]:
	var lines: Array[String] = []
	if evidence == null:
		return lines
	var suit := _suit_name(SUITS[evidence["suit"]])
	if int(evidence["unseen"]) == 0:
		lines.append(texts.tr_key("godot-focus-why-follow-none", {"suit": suit}))
	else:
		lines.append(texts.tr_key("godot-focus-why-follow-unseen", {"suit": suit, "cards": _focus_cards(int(evidence["unseen"]))}))
	var status := {"Possible": "godot-focus-reading-status-possible", "Certain": "godot-focus-reading-status-certain", "Absent": "godot-focus-reading-status-absent"}
	for entry in evidence["seats"]:
		lines.append(texts.tr_key("godot-focus-why-follow-seat", {"seat": _seat_name(entry[0]), "status": texts.tr_key(status[entry[1]])}))
	lines.append(texts.tr_key(skat_key))
	return lines

# Hand structure and game value: a permitted pre-play view of one seat, the
# bidder (Reizen) or the declarer of a Hand game (Ansage). Only the own cards,
# the bid and the facts skat-app derived; no card is played and no game or bid
# is recommended.
func _focus_preplay_show(view: Dictionary, lines: Array[String]) -> void:
	var entry: Dictionary = view["entry"]
	var pos: Dictionary = view["position"]
	var question: Dictionary = entry["question"]
	var settled: bool = view["settled"]
	lines.append(texts.tr_key("godot-focus-preplay-seat", {"seat": _seat_name(pos["seat"])}))
	if pos["phase"] == "Druecken":
		lines.append(texts.tr_key("godot-focus-druecken-seat", {"seat": _seat_name(pos["seat"])}))
	elif pos["phase"] == "Ansage":
		lines.append(texts.tr_key("godot-focus-preplay-hand", {"bid": int(pos["bid"])}))
	else:
		lines.append(texts.tr_key("godot-focus-preplay-bidding"))
	lines.append(texts.tr_key("training-hand") + ": " + _focus_cards(int(pos["hand"])))
	if pos["phase"] != "Druecken":
		lines.append(texts.tr_key("training-skat-unknown"))
	if question.has("Discard"):
		var asked: Dictionary = question["Discard"]
		lines.append(texts.tr_key({"Augen": "godot-focus-question-druecken-augen", "OpenSuits": "godot-focus-question-druecken-open"}[asked["fact"]], {"game": _game_name(asked["game"]), "cards": _focus_cards(int(asked["action"]["Discard"]))}))
	elif question.has("Structure"):
		var asked: Dictionary = question["Structure"]
		lines.append(texts.tr_key({"Trumpf": "godot-focus-question-trumpf", "Spitzen": "godot-focus-question-spitzen"}[asked["fact"]], {"game": _game_name(asked["game"])}))
	else:
		var asked: Dictionary = question["LowestValue"]
		lines.append(texts.tr_key("godot-focus-question-value", {"game": _game_name(asked["game"]), "bid": int(pos["bid"])}))
	lines.append(texts.tr_key("godot-focus-druecken-note" if question.has("Discard") else "godot-focus-preplay-note"))
	var feedback = view["feedback"]
	if feedback != null:
		lines.append(texts.tr_key("training-result" if settled else "retrieval-help"))
		if settled:
			var action = entry["action"]
			if action is Dictionary and action.has("Answer"):
				var answer: Dictionary = action["Answer"]
				lines.append(texts.tr_key("focus-unscored" if answer["expected"] == null else ("focus-correct" if answer["given"] == answer["expected"] else "focus-incorrect")))
			else:
				lines.append(texts.tr_key("focus-skipped"))
		lines.append_array(_focus_preplay_feedback(feedback))
	if entry["assisted"]:
		lines.append(texts.tr_key("training-was-assisted"))
	training_content.get_node("Scroll/Text").text = "\n".join(lines)

func _focus_preplay_feedback(feedback: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	if feedback.has("Discard"):
		var effect = feedback["Discard"]["effect"]
		if effect == null:
			return lines
		var game := _game_name(effect["game"])
		if feedback["Discard"]["fact"] == "Augen":
			lines.append(texts.tr_key("godot-focus-why-druecken-augen", {"augen": int(effect["augen"])}))
		elif effect["open_suits"].is_empty():
			lines.append(texts.tr_key("godot-focus-why-druecken-none", {"game": game}))
		else:
			var suits: Array[String] = []
			for suit in effect["open_suits"]:
				suits.append(_suit_name(["Kreuz", "Pik", "Herz", "Karo"].find(suit)))
			lines.append(texts.tr_key("godot-focus-why-druecken-open", {"game": game, "suits": ", ".join(suits)}))
	elif feedback.has("Structure"):
		var fact: String = feedback["Structure"]["fact"]
		var s = feedback["Structure"]["structure"]
		if s == null:
			return lines
		var game := _game_name(s["game"])
		if fact == "Trumpf":
			var jacks := _card_count(int(s["buben"]) & int(s["trumpf"]))
			lines.append(texts.tr_key("godot-focus-why-trumpf", {"game": game, "count": _card_count(s["trumpf"]), "jacks": jacks, "others": _card_count(s["trumpf"]) - jacks}))
		else:
			var spitzen: Dictionary = s["spitzen"]
			lines.append(texts.tr_key("godot-focus-why-spitzen-mit" if spitzen["mit"] else "godot-focus-why-spitzen-ohne", {"game": game, "count": int(spitzen["count"])}))
			lines.append(texts.tr_key("godot-focus-why-spitzen-skat", {"low": int(s["counts"]["low"]), "high": int(s["counts"]["high"])}))
	else:
		for row in feedback["Value"]:
			var contract: Dictionary = row["contract"]
			lines.append(texts.tr_key("godot-focus-why-value", {"contract": " · ".join(_contract_parts(contract["game"], contract["hand"], contract)),
				"low": int(row["range"]["low"]), "high": int(row["range"]["high"]), "reach": texts.tr_key({"Reached": "godot-focus-reach-reached", "Skat": "godot-focus-reach-skat", "Play": "godot-focus-reach-play", "Never": "godot-focus-reach-never"}[row["reach"]])}))
		lines.append(texts.tr_key("godot-focus-why-value-skat"))
	return lines

func _practice() -> void:
	_augen_up()
	comparison_shown = false
	var error := app.practice()
	if error != "":
		_report_error(error)
		return
	_show()

func _practice_replay() -> void:
	comparison_shown = false
	var error := app.practice_replay()
	if error != "":
		_report_error(error)
		return
	_replay_close()
	_show()

func _comparison_side(context: Variant) -> String:
	if context == null:
		return texts.tr_key("compare-none")
	var hand: Array[String] = []
	for card in context["hand"]:
		hand.append(_card(int(card)))
	var tricks: Array[String] = []
	for trick in context["tricks"]:
		tricks.append(_trick(trick["cards"]))
	return "\n".join([texts.tr_key("compare-chose", {"action": _label(context["action"], int(context["bid"]), context["hand_game"])}), texts.tr_key("phase-" + str(context["phase"]).to_lower()), ", ".join(hand), texts.tr_key("record-tricks") + ": " + "; ".join(tricks), texts.tr_key("record-current-trick") + ": " + _trick(context["current_trick"])])

func _comparison_show() -> void:
	var data := app.comparison()
	if data == "":
		return
	var rows: Array = JSON.parse_string(data)
	var container = $Comparison/Scroll/Rows
	_clear(container)
	for text in [texts.tr_key("compare-isolation"), texts.tr_key("compare-no-ranking")]:
		var label := Label.new()
		label.text = text
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		container.add_child(label)
	for row in rows:
		var title := Label.new()
		title.text = texts.tr_key("compare-identical", {"count": int(row["count"])}) if row.has("count") else texts.tr_key("compare-decision", {"number": int(row["ordinal"])})
		container.add_child(title)
		if row.has("ordinal"):
			var columns := HBoxContainer.new()
			container.add_child(columns)
			for side in ["original", "attempt"]:
				var label := Label.new()
				label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
				label.text = texts.tr_key("compare-" + side) + "\n" + _comparison_side(row[side])
				columns.add_child(label)
			var faces := HBoxContainer.new()
			faces.name = "Sides"
			container.add_child(faces)
			for side in ["original", "attempt"]:
				var context = row[side]
				var cards: Array = []
				if context != null:
					cards = context["hand"] + _played_cards(context["current_trick"])
				var strip := _strip("Faces" + side.capitalize(), cards)
				strip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				faces.add_child(strip)
	$Comparison.title = texts.tr_key("compare-title")
	$Comparison/Close.text = texts.tr_key("learning-close")
	$Comparison.popup_centered(Vector2i(900, 600))
	$Comparison/Close.grab_focus.call_deferred()

func _return_to_series() -> void:
	_augen_up()
	app.return_to_series()
	_show()

func _history() -> void:
	$History/Body/Scroll.visible = developer
	$History/Body/Scroll/Summary.text = _developer_summary()
	$History.open()

# The counting-era tables are developer material (#798).
func _developer_summary() -> String:
	var summary: Dictionary = JSON.parse_string(app.learning_summary())
	var lines: Array[String] = [texts.tr_key("learning-descriptive")]
	var totals: Dictionary = summary["totals"]
	lines.append(texts.tr_key("learning-observed", {"count": int(totals["opportunities"]), "attempts": int(summary["attempts"])}))
	lines.append("%s | %s | %s | %s | %s | %s | %s" % [texts.tr_key("learning-col-topic"), texts.tr_key("learning-col-context"), texts.tr_key("learning-col-opportunities"), texts.tr_key("learning-col-answers"), texts.tr_key("learning-col-unaided"), texts.tr_key("learning-col-help"), texts.tr_key("learning-col-skips")])
	var topics := {"TrumpfOutside": "trumpf", "ProvenVoids": "voids", "AugenWon": "augen", "ClassPlayed": "played"}
	var contexts := {"Series": "series", "Practice": "practice", "PracticeRetry": "retry", "Training": "training", "TrainingRepeat": "training-repeat"}
	for row in summary["rows"]:
		var c: Dictionary = row["counts"]
		lines.append("%s | %s | %s | %s (%s) | %s (%s) | %s | %s" % [texts.tr_key("learning-topic-" + topics[row["topic"]]), texts.tr_key("learning-context-" + contexts[row["context"]]), int(c["opportunities"]), int(c["answers"]), int(c["correct"]), int(c["unaided_answers"]), int(c["unaided_correct"]), int(c["help"]), int(c["skips"])])
	var observed: Dictionary = summary["observation_responses"]
	if observed["responses"] > 0:
		lines.append(texts.tr_key("godot-learning-observations", {"responses": int(observed["responses"]), "chosen": int(observed["chosen"]), "matching": int(observed["matching"]), "unaided": int(observed["unaided_chosen"]), "unaided_matching": int(observed["unaided_matching"]), "skipped": int(observed["skipped"])}))
	for key in [["live_observation_responses", "godot-learning-live-observations"], ["overtake_observation_responses", "godot-learning-overtake-observations"]]:
		var live: Dictionary = summary[key[0]]
		if live["responses"] > 0:
			lines.append(texts.tr_key(key[1], {"responses": int(live["responses"]), "chosen": int(live["chosen"]), "matching": int(live["matching"]), "unaided": int(live["unaided_chosen"]), "unaided_matching": int(live["unaided_matching"]), "skipped": int(live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var lead: Dictionary = summary["live_next_lead"][row[0]]
		if lead["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-next-lead", {"kind": texts.tr_key(row[1]), "presented": int(lead["presented"]), "answered": int(lead["answered"]), "correct": int(lead["correct"]), "other": int(lead["incorrect"]), "skipped": int(lead["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var null_live: Dictionary = summary["live_null_overtake"][row[0]]
		if null_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-null-overtake", {"kind": texts.tr_key(row[1]), "presented": int(null_live["presented"]), "answered": int(null_live["answered"]), "correct": int(null_live["correct"]), "other": int(null_live["overstated"]) + int(null_live["denied"]) + int(null_live["false_presence"]) + int(null_live["understated"]), "skipped": int(null_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var trumpf_live: Dictionary = summary["live_trumpf_left"][row[0]]
		if trumpf_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-trumpf", {"kind": texts.tr_key(row[1]), "presented": int(trumpf_live["presented"]), "answered": int(trumpf_live["answered"]), "correct": int(trumpf_live["correct"]), "other": int(trumpf_live["incorrect"]), "skipped": int(trumpf_live["skipped"])}))
	var augen_live: Dictionary
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		augen_live = summary["live_augen_balance"][row[0]]
		if augen_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-augen", {"kind": texts.tr_key(row[1]), "presented": int(augen_live["presented"]), "answered": int(augen_live["answered"]), "correct": int(augen_live["correct"]), "other": int(augen_live["incorrect"]), "skipped": int(augen_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var stay_live: Dictionary = summary["live_null_stay"][row[0]]
		if stay_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-null-stay", {"kind": texts.tr_key(row[1]), "presented": int(stay_live["presented"]), "answered": int(stay_live["answered"]), "correct": int(stay_live["correct"]), "other": int(stay_live["overstated"]) + int(stay_live["denied"]) + int(stay_live["false_presence"]) + int(stay_live["understated"]), "skipped": int(stay_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var lead_live: Dictionary = summary["live_partner_lead"][row[0]]
		if lead_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-partner-lead", {"kind": texts.tr_key(row[1]), "presented": int(lead_live["presented"]), "answered": int(lead_live["answered"]), "correct": int(lead_live["correct"]), "other": int(lead_live["overstated"]) + int(lead_live["denied"]) + int(lead_live["false_presence"]) + int(lead_live["understated"]), "skipped": int(lead_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var exposure_live: Dictionary = summary["live_null_exposure"][row[0]]
		if exposure_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-null-exposure", {"kind": texts.tr_key(row[1]), "presented": int(exposure_live["presented"]), "answered": int(exposure_live["answered"]), "correct": int(exposure_live["correct"]), "other": int(exposure_live["overstated"]) + int(exposure_live["denied"]) + int(exposure_live["false_presence"]) + int(exposure_live["understated"]), "skipped": int(exposure_live["skipped"])}))
	var stay_steps: Dictionary = summary["null_stay_observation_responses"]
	if stay_steps["responses"] > 0:
		lines.append(texts.tr_key("godot-learning-null-stay-observations", {"responses": int(stay_steps["responses"]), "chosen": int(stay_steps["chosen"]), "matching": int(stay_steps["matching"]), "unaided": int(stay_steps["unaided_chosen"]), "unaided_matching": int(stay_steps["unaided_matching"]), "skipped": int(stay_steps["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var range_live: Dictionary = summary["live_trumpf_range"][row[0]]
		if range_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-trumpf-range", {"kind": texts.tr_key(row[1]), "presented": int(range_live["presented"]), "answered": int(range_live["answered"]), "correct": int(range_live["correct"]), "other": int(range_live["incorrect"]), "skipped": int(range_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var target_live: Dictionary = summary["live_augen_target"][row[0]]
		if target_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-augen-target", {"kind": texts.tr_key(row[1]), "presented": int(target_live["presented"]), "answered": int(target_live["answered"]), "correct": int(target_live["correct"]), "other": int(target_live["overstated"]) + int(target_live["denied"]) + int(target_live["false_presence"]) + int(target_live["understated"]), "skipped": int(target_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var reading_live: Dictionary = summary["live_public_reading"][row[0]]
		if reading_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-public-reading", {"kind": texts.tr_key(row[1]), "presented": int(reading_live["presented"]), "answered": int(reading_live["answered"]), "correct": int(reading_live["correct"]), "other": int(reading_live["overstated"]) + int(reading_live["denied"]) + int(reading_live["false_presence"]) + int(reading_live["understated"]), "skipped": int(reading_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var news_live: Dictionary = summary["live_trick_news"][row[0]]
		if news_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-trick-news", {"kind": texts.tr_key(row[1]), "presented": int(news_live["presented"]), "answered": int(news_live["answered"]), "correct": int(news_live["correct"]), "other": int(news_live["scored"]) - int(news_live["correct"]), "skipped": int(news_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var follow_live: Dictionary = summary["live_follow_suit"][row[0]]
		if follow_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-follow-suit", {"kind": texts.tr_key(row[1]), "presented": int(follow_live["presented"]), "answered": int(follow_live["answered"]), "correct": int(follow_live["correct"]), "other": int(follow_live["overstated"]) + int(follow_live["denied"]) + int(follow_live["false_presence"]) + int(follow_live["understated"]), "skipped": int(follow_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var safety_live: Dictionary = summary["live_trick_safety"][row[0]]
		if safety_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-trick-safety", {"kind": texts.tr_key(row[1]), "presented": int(safety_live["presented"]), "answered": int(safety_live["answered"]), "correct": int(safety_live["correct"]), "other": int(safety_live["overstated"]) + int(safety_live["denied"]) + int(safety_live["false_presence"]) + int(safety_live["understated"]), "skipped": int(safety_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var discard_live: Dictionary = summary["live_discard"][row[0]]
		if discard_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-discard", {"kind": texts.tr_key(row[1]), "presented": int(discard_live["presented"]), "answered": int(discard_live["answered"]), "correct": int(discard_live["correct"]), "other": int(discard_live["incorrect"]), "skipped": int(discard_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var value_live: Dictionary = summary["live_hand_value"][row[0]]
		if value_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-hand-value", {"kind": texts.tr_key(row[1]), "presented": int(value_live["presented"]), "answered": int(value_live["answered"]), "correct": int(value_live["correct"]), "other": int(value_live["incorrect"]), "skipped": int(value_live["skipped"])}))
	for row in [[0, "focus-unaided"], [1, "live-abstich-assisted"]]:
		var standing_live: Dictionary = summary["live_trumpf_standing"][row[0]]
		if standing_live["presented"] > 0:
			lines.append(texts.tr_key("godot-learning-trumpf-standing", {"kind": texts.tr_key(row[1]), "presented": int(standing_live["presented"]), "answered": int(standing_live["answered"]), "correct": int(standing_live["correct"]), "other": int(standing_live["incorrect"]), "skipped": int(standing_live["skipped"])}))
	var null_steps: Dictionary = summary["null_overtake_observation_responses"]
	if null_steps["responses"] > 0:
		lines.append(texts.tr_key("godot-learning-null-overtake-observations", {"responses": int(null_steps["responses"]), "chosen": int(null_steps["chosen"]), "matching": int(null_steps["matching"]), "unaided": int(null_steps["unaided_chosen"]), "unaided_matching": int(null_steps["unaided_matching"]), "skipped": int(null_steps["skipped"])}))
	var next_lead_steps: Dictionary = summary["next_lead_observation_responses"]
	if next_lead_steps["responses"] > 0:
		lines.append(texts.tr_key("godot-learning-next-lead-observations", {"responses": int(next_lead_steps["responses"]), "chosen": int(next_lead_steps["chosen"]), "matching": int(next_lead_steps["matching"]), "unaided": int(next_lead_steps["unaided_chosen"]), "unaided_matching": int(next_lead_steps["unaided_matching"]), "skipped": int(next_lead_steps["skipped"])}))
	for key in [["trumpf_standing_observation_responses", "godot-learning-trumpf-standing-observations"], ["trumpf_left_observation_responses", "godot-learning-trumpf-observations"], ["trumpf_range_observation_responses", "godot-learning-trumpf-range-observations"], ["trick_safety_observation_responses", "godot-learning-trick-safety-observations"], ["partner_lead_observation_responses", "godot-learning-partner-lead-observations"], ["null_exposure_observation_responses", "godot-learning-null-exposure-observations"], ["public_reading_observation_responses", "godot-learning-public-reading-observations"], ["follow_suit_observation_responses", "godot-learning-follow-suit-observations"], ["trick_news_observation_responses", "godot-learning-trick-news-observations"], ["augen_balance_observation_responses", "godot-learning-augen-balance-observations"], ["augen_target_observation_responses", "godot-learning-augen-target-observations"]]:
		var kind_steps: Dictionary = summary[key[0]]
		if kind_steps["responses"] > 0:
			lines.append(texts.tr_key(key[1], {"responses": int(kind_steps["responses"]), "chosen": int(kind_steps["chosen"]), "matching": int(kind_steps["matching"]), "unaided": int(kind_steps["unaided_chosen"]), "unaided_matching": int(kind_steps["unaided_matching"]), "skipped": int(kind_steps["skipped"])}))
	if summary["full"]:
		lines.append(texts.tr_key("learning-full"))
	lines.append(texts.tr_key("learning-legend"))
	return "\n".join(lines)

func _recording_consent() -> void:
	$RecordingConsent.dialog_text = texts.tr_key("record-export-warning")
	$RecordingConsent.popup_centered()

# An entered club game (#795) is saved through the same file dialog.
func entry_save_dialog() -> void:
	entry_saving = true
	$RecordingFile.file_mode = FileDialog.FILE_MODE_SAVE_FILE
	if mobile:
		$RecordingFile.current_file = Mobile.recording_name()
		# The suggested name is good enough: no keyboard before a tap on it.
		$RecordingFile.get_line_edit().release_focus.call_deferred()
	$RecordingFile.popup_centered_ratio()

# The teacher review of an entered game, started at once.
func show_entered_review() -> void:
	replay_active = true
	replay_index = 0
	_replay_show()
	_replay_review()
	_replay_popup()

func _recording_save_dialog() -> void:
	entry_saving = false
	recording_save = true
	$RecordingFile.file_mode = FileDialog.FILE_MODE_SAVE_FILE
	if mobile:
		$RecordingFile.current_file = Mobile.recording_name()
		# The suggested name is good enough: no keyboard before a tap on it.
		$RecordingFile.get_line_edit().release_focus.call_deferred()
	$RecordingFile.popup_centered_ratio()

func _recording_open_dialog() -> void:
	entry_saving = false
	recording_save = false
	$RecordingFile.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	$RecordingFile.popup_centered_ratio()

func _recording_selected(path: String) -> void:
	path = ProjectSettings.globalize_path(path)
	if entry_saving:
		var refused: String = %Entry.save_to(path)
		if refused != "":
			$RecordingError.dialog_text = refused if not refused.begins_with("{") else texts.tr_key("record-error-exists" if "AlreadyExists" in refused else "record-error-io")
			$RecordingError.popup_centered.call_deferred()
		return
	var error: String = app.save_recording(path) if recording_save else app.open_recording(path)
	if error != "":
		var parsed = JSON.parse_string(error)
		var detail = parsed.get("error", {}) if parsed is Dictionary else {}
		var kind = detail.get("Recording", "Io") if detail is Dictionary else "Io"
		if kind is Dictionary:
			kind = "InvalidRecording"
		var keys := {"InvalidJson": "json", "UnsupportedFormat": "format", "UnsupportedEngine": "engine", "InvalidRecording": "history", "TooLarge": "large", "Missing": "missing", "AlreadyExists": "exists", "Io": "io"}
		$RecordingError.dialog_text = texts.tr_key("record-error-" + keys.get(kind, "io"))
		$RecordingError.popup_centered.call_deferred()
	elif not recording_save:
		replay_active = true
		replay_index = 0
		_replay_show()
		_replay_review()
		_replay_popup()

# The window takes most of the table, so review and cards fit side by side;
# the margin keeps its title bar on screen.
func _replay_popup() -> void:
	$Replay.popup_centered.call_deferred(Vector2i(size * Vector2(0.95, 0.88)))

func _replay_close() -> void:
	replay_active = false
	app.replay_stop()
	$Replay.hide()

func _replay_step(delta: int) -> void:
	replay_index = clampi(replay_index + delta, 0, replay_total)
	_replay_show()

func _replay_show() -> void:
	var replay: Dictionary = JSON.parse_string(app.replay(replay_index))
	replay_total = int(replay["total"])
	var view: Dictionary = replay["view"]
	var cards: Array[String] = []
	for card in replay["hand"]:
		cards.append(_card(int(card)))
	var bids: Array[String] = []
	for bid in view["bidding"]:
		var call = bid["call"]
		var label: String = texts.tr_key("button-pass")
		if call is Dictionary:
			var kind: String = call.keys()[0]
			label = texts.tr_key("button-" + kind.to_lower(), {"value": int(call[kind])})
		bids.append(texts.tr_key("seat-" + str(bid["seat"]).to_lower()) + ": " + label)
	var tricks: Array[String] = []
	for trick in view["tricks"]:
		tricks.append(_replay_cards(trick["cards"]))
	_faces($Replay/Content/BoardColumn/BoardScroll/Board/Position, "Faces", _replay_faces(replay, view))
	_replay_trick_show(view)
	$Replay.title = texts.tr_key("record-title")
	var position: Array[String] = [texts.tr_key("phase-" + str(view["phase"]).to_lower()), ", ".join(cards)]
	if not bids.is_empty():
		position.append(texts.tr_key("record-bidding") + ": " + ", ".join(bids))
	if not tricks.is_empty():
		position.append(texts.tr_key("record-tricks") + ": " + "; ".join(tricks))
	var current := _replay_cards(view["current_trick"]["cards"])
	if current != "":
		position.append(texts.tr_key("record-current-trick") + ": " + current)
	$Replay/Content/BoardColumn/BoardScroll/Board/Position.text = "\n".join(position.filter(func(line): return line != ""))
	if view["contract"] is Dictionary:
		var contract: Dictionary = view["contract"]
		$Replay/Content/BoardColumn/BoardScroll/Board/Position.text += "\n" + texts.tr_key("label-announce") + " " + " · ".join(_contract_parts(contract["game"], contract["hand"], contract))
	if view["own_skat"] != null:
		var skat: Array[String] = []
		for i in range(32):
			if int(view["own_skat"]) & (1 << i):
				skat.append(_card(i))
		$Replay/Content/BoardColumn/BoardScroll/Board/Position.text += "\n" + texts.tr_key("label-own-skat") + " " + ", ".join(skat)
	$Replay/Content/BoardColumn/Navigation/Practice.text = texts.tr_key("record-practice-start")
	$Replay/Content/BoardColumn/Navigation/Close.text = texts.tr_key("record-close")
	$Replay/Content/BoardColumn/Navigation/Practice.disabled = JSON.parse_string(app.view())["practice"] or not replay["practicable"]
	$Replay/Content/BoardColumn/Navigation/Previous.text = texts.tr_key("record-previous")
	$Replay/Content/BoardColumn/Navigation/Next.text = texts.tr_key("record-next")
	$Replay/Content/BoardColumn/Navigation/Previous.disabled = replay_index == 0
	$Replay/Content/BoardColumn/Navigation/Next.disabled = replay_index == replay_total

# On-demand comment, hindsight and review of the opened recording. Texts are
# formatted from the structured `skat-app` result; nothing is computed here.
func _replay_coach_show() -> void:
	var data: Dictionary = JSON.parse_string(app.replay_coach())
	var coach: Dictionary = data["coach"]
	var ui := $Replay/Content/CoachScroll/Coach
	var decisions: Array = coach["decisions"]
	var status = coach["status"]
	var busy: bool = data["busy"]
	var review = coach["review"]
	var review_running: bool = review is Dictionary and review.has("Running")
	var selected = coach["selected"]
	ui.get_node("Title").text = texts.tr_key("replay-coach-title")
	var picker: OptionButton = ui.get_node("Picker")
	picker.clear()
	picker.add_item(texts.tr_key("replay-coach-none-selected"))
	for d in decisions:
		picker.add_item(_recorded_decision(d))
	picker.select(0 if selected == null else int(selected) + 1)
	var none: bool = status is String and status == "NoDecisions"
	picker.visible = not none
	var comment := ""
	if none:
		comment = texts.tr_key("replay-coach-no-decisions")
	var chosen: bool = coach["context"] != null
	var hindsight: bool = coach["perspective"] == "Hindsight"
	var perspective: Label = ui.get_node("Perspective")
	perspective.visible = chosen
	perspective.text = texts.tr_key("replay-coach-perspective-" + ("hindsight" if hindsight else "historical"))
	var again: bool = status is Dictionary
	var computing: bool = status is String and status == "Computing"
	ui.get_node("Buttons").visible = chosen
	ui.get_node("Buttons/Request").text = texts.tr_key("replay-coach-retry" if again else "replay-coach-request")
	ui.get_node("Buttons/Request").disabled = computing or review_running
	ui.get_node("Buttons/Hindsight").text = texts.tr_key("replay-coach-historical" if hindsight else "replay-coach-hindsight")
	ui.get_node("Buttons/Hindsight").disabled = review_running
	ui.get_node("Buttons/Cancel").text = texts.tr_key("replay-coach-cancel")
	ui.get_node("Buttons/Cancel").visible = computing
	if chosen:
		if status is String:
			comment = texts.tr_key({"Computing": "replay-coach-computing", "Idle": "replay-coach-idle"}.get(status, "replay-coach-idle"))
		elif status.has("Unavailable"):
			comment = texts.tr_key("coach-unavailable-" + str(status["Unavailable"]).to_lower())
		elif status.has("Ready"):
			comment = "\n".join(_replay_comment_lines(status["Ready"], coach["context"]))
	ui.get_node("Comment").text = comment
	var situation: Node = ui.get_node("Situation")
	_clear(situation)
	if chosen:
		var title := Label.new()
		title.text = texts.tr_key("replay-coach-before")
		situation.add_child(title)
		_situation_card(situation, coach["context"])
	_replay_question_show(ui.get_node("Question"), coach)
	_replay_review_show(ui, review, computing)

# The offered question of a recorded decision (#576): wording and evidence are
# those of the live question; the answer is never stored or counted.
func _replay_question_show(box: Node, coach: Dictionary) -> void:
	_clear(box)
	var kind = coach["question_offer"]
	if kind == null:
		return
	var q = coach["question"]
	var button := func(name: String, label: String, action: Variant) -> void:
		var b := Button.new()
		b.name = name
		b.text = label
		b.pressed.connect(_replay_question_send.bind(action))
		box.add_child(b)
	if q == null:
		button.call("QuestionOpen", texts.tr_key("godot-replay-question-offer"), null)
		return
	var view := {"players": []}
	for i in range(coach["context"]["seats"].size()):
		view["players"].append({"seat": coach["context"]["seats"][i], "player": i})
	var id: Dictionary = q["id"]
	var lines: Array[String] = [texts.tr_key("godot-replay-question-title"), texts.tr_key("godot-replay-question-note")]
	lines.append_array(_question_lines(kind, id, view, true))
	if q["response"] != null:
		lines.append(texts.tr_key(_response_key(kind, q["response"])))
	lines.append_array(_evidence_lines({"evidence": q["abstich"], "absence": q["absence"], "overtake": q["overtake"],
		"next_lead": q["next_lead"], "null_overtake": q["null_overtake"], "augen": q["augen"], "null_stay": q["null_stay"], "trick_safety": q["trick_safety"], "trumpf_left": q["trumpf_left"]}, id))
	if q["assisted"]:
		lines.append(texts.tr_key("live-abstich-assisted"))
	var label := Label.new()
	label.name = "QuestionText"
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = "\n".join(lines)
	box.add_child(label)
	if q["response"] == null:
		if kind == "NextLead":
			for leader in ["Vorhand", "Mittelhand", "Hinterhand"]:
				for position in [1, 2, 3]:
					button.call("Answer%s%d" % [leader, position], texts.tr_key("godot-focus-next-lead-choice", {"seat": _seat_name(leader), "position": _next_lead_position(position)}),
						{"Answer": {"NextLead": {"leader": leader, "declarer_position": position}}})
		else:
			for answer in ([["godot-focus-null-stay-possible", "Possible"], ["godot-focus-null-stay-certain", "Certain"], ["godot-focus-null-stay-absent", "Absent"]] if kind == "NullStay" else [["godot-focus-null-overtake-possible", "Possible"], ["godot-focus-null-overtake-certain", "Certain"], ["godot-focus-null-overtake-absent", "Absent"]] if kind == "NullOvertake" else [["focus-possible", "Possible"], ["focus-certain", "Certain"], ["focus-absent", "Absent"]]):
				button.call("Answer" + answer[1], texts.tr_key(answer[0]), {"Answer": answer[1]})
		button.call("QuestionHelp", texts.tr_key("live-abstich-help"), "Help")
		button.call("QuestionSkip", texts.tr_key("quiz-skip"), "Skip")
	button.call("QuestionClose", texts.tr_key("godot-replay-question-close"), "Close")

func _replay_question_send(action: Variant) -> void:
	if action == null:
		app.replay_question_open()
	else:
		app.replay_question(JSON.stringify(action))
	_replay_coach_show()

# The table before a recorded decision from its permitted snapshot: facts,
# the hand with the chosen cards marked, the trick in progress and the
# history, collapsed. Display only (as the egui window).
func _situation_card(box: Node, c: Dictionary) -> void:
	var name_of := func(p: int) -> String: return _player(p)
	var cards_text := func(cards: Array) -> String: return ", ".join(cards.map(func(x): return _card(int(x))))
	var declarer = c["declarer"]
	var role := "bidder" if declarer == null else ("declarer" if int(declarer) == 0 else "defender")
	var lines: Array[String] = [texts.tr_key("coach-context-position", {"seat": _seat_name(c["seats"][0]),
		"role": texts.tr_key("coach-role-" + role), "dealer": name_of.call(int(c["dealer"]))})]
	var contract = c["contract"]
	if declarer != null and contract is Dictionary:
		lines.append(texts.tr_key("coach-context-contract", {"game": " · ".join(_contract_parts(contract["game"], contract["hand"], contract)),
			"player": name_of.call(int(declarer)), "value": int(c["bid"])}))
	elif declarer != null:
		lines.append(texts.tr_key("coach-context-declarer", {"player": name_of.call(int(declarer)), "value": int(c["bid"])}))
	elif int(c["bid"]) > 0:
		lines.append(texts.tr_key("coach-context-bid", {"value": int(c["bid"])}))
	else:
		lines.append(texts.tr_key("coach-context-no-bid"))
	if str(c["kontra"]) != "None":
		lines.append(texts.tr_key("coach-context-kontra", {"level": texts.tr_key("kontra-level-" + str(c["kontra"]).to_lower())}))
	if c["own_skat"] != null:
		lines.append(texts.tr_key("coach-context-own-skat", {"cards": cards_text.call(c["own_skat"])}))
	if c["declarer_cards"] != null and declarer != null:
		lines.append(texts.tr_key("coach-context-open", {"player": name_of.call(int(declarer)), "cards": cards_text.call(c["declarer_cards"])}))
	var facts := Label.new()
	facts.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	facts.text = "\n".join(lines)
	box.add_child(facts)
	var chosen: Array = []
	var action = c["action"]
	if action is Dictionary and action.has("Play"):
		chosen = [int(action["Play"])]
	elif action is Dictionary and action.has("Discard"):
		for i in range(32):
			if int(action["Discard"]) & (1 << i):
				chosen.append(i)
	var hand_label := Label.new()
	hand_label.text = texts.tr_key("coach-context-hand")
	box.add_child(hand_label)
	var hand := HBoxContainer.new()
	hand.name = "SituationHand"
	hand.add_theme_constant_override("separation", 2)
	for card in c["hand"]:
		hand.add_child(_situation_face(int(card), int(card) in chosen))
	box.add_child(hand)
	var in_play := str(c["phase"]) == "Spiel"
	if in_play:
		var trick_number: int = c["tricks"].size() + 1
		var trick_label := Label.new()
		trick_label.text = texts.tr_key("coach-context-trick" if not c["current_trick"].is_empty() else "coach-context-lead", {"trick": trick_number})
		box.add_child(trick_label)
		box.add_child(_trick_faces("SituationTrick", c["current_trick"]))
		if not c["current_trick"].is_empty():
			var who := Label.new()
			who.name = "SituationTrickCards"
			who.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			who.text = ", ".join(c["current_trick"].map(func(p): return "%s: %s" % [name_of.call(int(p["player"])), _card(int(p["card"]))]))
			box.add_child(who)
	var history: Array[String] = []
	var calls: Array[String] = []
	for entry in c["bidding"]:
		var call = entry[1]
		var call_text: String = texts.tr_key("button-pass")
		if call is Dictionary:
			var kind: String = call.keys()[0]
			call_text = texts.tr_key("call-" + kind.to_lower(), {"value": int(call[kind])})
		calls.append(texts.tr_key("coach-context-call", {"player": name_of.call(int(entry[0])), "call": call_text}))
	history.append(texts.tr_key("coach-context-calls", {"calls": ", ".join(calls)}) if not calls.is_empty() else texts.tr_key("coach-context-no-calls"))
	if in_play and c["tricks"].is_empty():
		history.append(texts.tr_key("coach-context-no-tricks"))
	for n in range(c["tricks"].size()):
		var trick: Dictionary = c["tricks"][n]
		var played: Array[String] = []
		for p in trick["cards"]:
			played.append(texts.tr_key("coach-context-card", {"player": name_of.call(int(p["player"])), "card": _card(int(p["card"]))}))
		history.append(texts.tr_key("coach-context-past-trick", {"trick": n + 1, "cards": ", ".join(played),
			"winner": name_of.call(int(trick["winner"])), "augen": int(trick["augen"])}))
	var body := Label.new()
	body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	body.text = "\n".join(history)
	body.visible = false
	var toggle := Button.new()
	toggle.name = "SituationHistory"
	toggle.toggle_mode = true
	toggle.text = texts.tr_key("coach-context-history")
	toggle.toggled.connect(func(on: bool) -> void: body.visible = on)
	box.add_child(toggle)
	box.add_child(body)

func _situation_face(index: int, marked: bool) -> Control:
	var frame := PanelContainer.new()
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0, 0, 0, 0)
	style.set_border_width_all(2 if marked else 0)
	style.border_color = Color(0.95, 0.65, 0.1)
	style.set_content_margin_all(2)
	frame.add_theme_stylebox_override("panel", style)
	var picture := TextureRect.new()
	picture.texture = _face(index)
	picture.stretch_mode = TextureRect.STRETCH_KEEP
	picture.tooltip_text = _card(index)
	picture.accessibility_name = _card(index)
	frame.add_child(picture)
	frame.name = "Marked%d" % index if marked else "Card%d" % index
	return frame

func _recorded_decision(d: Dictionary) -> String:
	var when: String = texts.tr_key("coach-moment-trick", {"trick": int(d["trick"])}) if d["trick"] != null else texts.tr_key("phase-" + str(d["phase"]).to_lower())
	var label := texts.tr_key("replay-coach-option", {"number": int(d["prefix"]) + 1, "when": when,
		"action": _label(d["action"], int(d["bid"]), d["hand_game"])})
	return texts.tr_key("replay-coach-forced-option", {"label": label}) if int(d["options"]) == 1 else label

func _replay_comment_lines(comment: Dictionary, context: Dictionary) -> Array[String]:
	var review: Dictionary = comment["review"]
	var what: String = texts.tr_key("coach-decision-" + str(review["decision"]).to_lower())
	if review["trick"] != null:
		what = "%s · %s" % [texts.tr_key("coach-moment-trick", {"trick": int(review["trick"])}), what]
	var seen := "hindsight" if comment["perspective"] == "Hindsight" else "historical"
	var lines: Array[String] = [what, texts.tr_key("replay-coach-comment-" + seen)]
	var bid := int(review["bid"])
	var chosen: Dictionary = review["chosen"]
	if review["forced"]:
		lines.append(texts.tr_key("replay-coach-forced", {"action": _label(chosen["action"], bid, review["hand_game"])}))
	else:
		lines.append(_chosen_line(review))
	var alt = comment["alternative"]
	if alt is Dictionary:
		lines.append(texts.tr_key("replay-coach-alternative", {"action": _label(alt["action"], bid, review["hand_game"]),
			"judgement": texts.tr_key("coach-judgement-" + _kebab(str(alt["judgement"])))}))
	if review["status"] != "Complete":
		lines.append(texts.tr_key("replay-coach-provisional"))
	var lesson = review["lesson"]
	if lesson is Dictionary and (LESSON_QUESTIONS.has(lesson.keys()[0]) or lesson.keys()[0] in ["TrumpfVulnerability", "PartnerOvertake"]):
		if LESSON_QUESTIONS.has(lesson.keys()[0]):
			lines.append(texts.tr_key(LESSON_QUESTIONS[lesson.keys()[0]]))
		lines.append(texts.tr_key("coach-moment-no-reason"))
		lines.append_array(_replay_lesson_lines(lesson, context))
	else:
		lines.append(texts.tr_key("replay-coach-fallback"))
	lines.append_array(_replay_details(review, comment["alternative"], context))
	return lines

func _mask_cards(mask: int) -> String:
	var cards: Array[String] = []
	for i in range(32):
		if mask & (1 << i):
			cards.append(_card(i))
	return ", ".join(cards) if not cards.is_empty() else "–"

func _replay_details(review: Dictionary, alternative: Variant, context: Dictionary) -> Array[String]:
	var lines: Array[String] = [texts.tr_key("coach-details")]
	var chosen: Dictionary = review["chosen"]
	var bid := int(review["bid"])
	var action := _label(chosen["action"], bid, review["hand_game"])
	if chosen["compared_with"] != null:
		var other := _label(chosen["compared_with"], bid, review["hand_game"])
		lines.append(texts.tr_key("coach-details-comparison", {"action": action, "other": other}))
		for reason in chosen["reasons"]:
			var kind: String = reason if reason is String else reason.keys()[0]
			var suffix: String = {"SameValue": "same", "WithinUncertainty": "uncertain", "WinChance": "win", "Points": "points", "DeclarerPoints": "declarer", "ThrownIn": "thrown-in"}.get(kind, "uncertain")
			var label := ""
			if reason is Dictionary:
				var metric := suffix
				if kind == "Points" and review["role"] == "Defender":
					metric = "points-defender"
				var party: String = {"Bidder": "own", "Declarer": "declarer", "Defender": "defenders"}.get(review["role"], "own")
				label = texts.tr_key("coach-metric-label-" + metric, {"party": texts.tr_key("coach-party-" + party)}) + ": "
				suffix += "-more" if reason[kind]["this"] > reason[kind]["other"] else "-less"
			var figures_text := ""
			if reason is Dictionary and show_figures:
				var fmt := func(x: float) -> String: return "%.0f %%" % (x * 100.0) if kind in ["WinChance", "ThrownIn"] else "%+.0f" % x
				figures_text = " (%s / %s)" % [fmt.call(float(reason[kind]["this"])), fmt.call(float(reason[kind]["other"]))]
			lines.append("• " + label + texts.tr_key("coach-reason-" + suffix, {"other": other}) + figures_text)
	for option in [chosen, alternative]:
		if option is Dictionary:
			lines.append(texts.tr_key("coach-details-rating", {"action": _label(option["action"], bid, review["hand_game"]), "judgement": texts.tr_key("coach-judgement-" + _kebab(str(option["judgement"])))}))
			if show_figures and option.get("estimate") is Dictionary:
				lines.append(_metrics_line(str(review["role"]), option["estimate"]))
	var view := {"players": []}
	for i in range(context["seats"].size()):
		view["players"].append({"seat": context["seats"][i], "player": i})
	for type in ["Known", "Reading"]:
		var section: Array[String] = []
		for consideration in review["considerations"]:
			if consideration.has(type):
				section.append("• " + (_fact_line(view, consideration[type]) if type == "Known" else _reading_line(view, consideration[type])))
		if not section.is_empty():
			lines.append(texts.tr_key("coach-section-facts" if type == "Known" else "coach-section-inferred"))
			lines.append_array(section)
	# What the estimate rests on is developer material (#888).
	if developer:
		lines.append(texts.tr_key("coach-section-basis"))
		var basis: Dictionary = review["basis"]
		if basis["known"]:
			lines.append(texts.tr_key("replay-coach-basis-known"))
		elif basis["enumerated"]:
			lines.append(texts.tr_key("coach-basis-exact"))
		elif show_figures:
			lines.append(texts.tr_key("coach-basis-sampled-figures", {"finished": int(basis["finished"])}))
		else:
			lines.append(texts.tr_key("coach-basis-sampled"))
		var assumptions := {"UniformHiddenCards": "uniform", "BiddingEvidence": "bidding", "DeclarerModel": "declarer", "KontraModel": "kontra", "DoubleDummyPlay": "double-dummy", "ContinuationPolicy": "policy", "BidAsLimit": "bid-limit", "KnownDeal": "known"}
		for assumption in review["assumptions"]:
			lines.append("• " + texts.tr_key("coach-assumption-" + assumptions[assumption]))
	return lines

func _replay_player(context: Dictionary, seat: String) -> String:
	return _player(context["seats"].find(seat))

func _replay_lesson_lines(lesson: Dictionary, context: Dictionary) -> Array[String]:
	var kind: String = lesson.keys()[0]
	var data: Dictionary = lesson[kind]
	var lines: Array[String] = [texts.tr_key("coach-section-lesson-mechanism" if kind in ["TrumpfVulnerability", "PartnerOvertake"] else "coach-section-lesson-review")]
	match kind:
		"RemainingTrumpf":
			var sets: Dictionary = data["sets"]
			var skat := "unknown" if sets["skat_unknown"] else "known"
			lines.append(texts.tr_key("coach-lesson-remaining-trumpf-total", {"kind": "grand" if str(data["game"]) == "Grand" else "suit", "game": _game_name(data["game"]), "count": _popcount(int(sets["total"]))}))
			for key in ["own", "played", "own_skat", "revealed", "unseen"]:
				var mask := int(sets[key])
				if key in ["own_skat", "revealed"] and mask == 0:
					continue
				var suffix: String = "skat" if key == "own_skat" else key
				lines.append(texts.tr_key("coach-lesson-remaining-trumpf-" + suffix, {"count": _popcount(mask), "cards": _mask_cards(mask), "skat": skat}))
			lines.append(texts.tr_key("coach-lesson-remaining-trumpf-exception-none" if int(sets["unseen"]) == 0 else "coach-lesson-remaining-trumpf-exception", {"skat": skat}))
			lines.append(texts.tr_key("coach-lesson-remaining-trumpf-transfer"))
		"ProvenVoid":
			for v in data["voids"]:
				var follow: Variant = v["follow"]
				var what := _class_name(follow)
				lines.append(texts.tr_key("coach-lesson-proven-void-evidence", {"trick": int(v["trick"]), "player": _replay_player(context, v["seat"]), "card": _card(int(v["card"])), "led": _card(int(v["led"])), "class": what, "follow": "trumpf" if follow is String else "suit"}))
				var case := "null" if str(data["game"]) == "Null" else ("trumpf" if follow is String else "suit")
				lines.append(texts.tr_key("coach-lesson-proven-void-exception", {"case": case, "class": what}))
				lines.append(texts.tr_key("coach-lesson-proven-void-transfer", {"class": what}))
		"TrumpfVulnerability":
			for threat in data["threats"]:
				var suit := _suit_name(int(threat["card"]) / 8)
				lines.append(texts.tr_key("coach-lesson-trumpf-vulnerability-evidence", {"player": _replay_player(context, threat["seat"]), "card": _card(int(threat["card"])), "suit": suit, "certainty": str(threat["certainty"]).to_lower(), "count": _popcount(int(threat["suit_unseen"])), "trumps": _popcount(int(threat["trumpf_unseen"]))}))
				lines.append(texts.tr_key("coach-lesson-trumpf-vulnerability-rule", {"suit": suit}))
			for key in ["coach-lesson-trumpf-vulnerability-exception", "coach-lesson-trumpf-vulnerability-transfer"]:
				lines.append(texts.tr_key(key))
		"PartnerOvertake":
			var overtake: Dictionary = data["overtake"]
			var player := _replay_player(context, overtake["partner"])
			var follow: Variant = overtake["led"]
			var what := _class_name(follow)
			var way := "both" if int(overtake["higher"]) != 0 and overtake["trumping"] else ("trump" if overtake["trumping"] else "follow")
			lines.append(texts.tr_key("coach-lesson-partner-overtake-evidence", {"declarer": _replay_player(context, overtake["declarer"]), "best": _card(int(overtake["best"])), "card": _card(int(overtake["card"])), "player": player}))
			lines.append(texts.tr_key("coach-lesson-partner-overtake-ways", {"player": player, "way": way, "cards": _mask_cards(int(overtake["higher"])), "class": what, "certainty": str(overtake["certainty"]).to_lower()}))
			lines.append(texts.tr_key("coach-lesson-partner-overtake-rule", {"player": player, "class": what, "case": "trumpf" if follow is String else "suit"}))
			for key in ["coach-lesson-partner-overtake-exception", "coach-lesson-partner-overtake-transfer"]:
				lines.append(texts.tr_key(key))
		"HandStructure":
			for s in data["games"]:
				var game_kind := "grand" if str(s["game"]) == "Grand" else "suit"
				var spitzen := texts.tr_key("coach-lesson-spitzen", {"case": "mit" if s["spitzen"]["mit"] else "ohne", "count": int(s["spitzen"]["count"])})
				lines.append(texts.tr_key("coach-lesson-hand-structure-game", {"game": _game_name(s["game"]), "kind": game_kind, "count": _popcount(int(s["trumpf"])), "cards": _mask_cards(int(s["trumpf"])), "value": spitzen}))
				if int(s["skat_trumpf"]) != 0:
					lines.append(texts.tr_key("coach-lesson-hand-structure-discarded", {"count": _popcount(int(s["skat_trumpf"])), "cards": _mask_cards(int(s["skat_trumpf"]))}))
				if s["skat"] == "Unknown":
					lines.append(texts.tr_key("coach-lesson-hand-structure-range", {"kind": game_kind, "case": "fixed" if s["counts"]["low"] == s["counts"]["high"] else "range", "min": int(s["counts"]["low"]), "max": int(s["counts"]["high"]), "count": int(s["trumpf_most"])}))
			if not data["games"].is_empty():
				lines.append(texts.tr_key("coach-lesson-hand-structure-skat", {"skat": str(data["games"][0]["skat"]).to_lower()}))
			for key in ["coach-lesson-hand-structure-exception", "coach-lesson-preplay-model", "coach-lesson-hand-structure-transfer"]:
				lines.append(texts.tr_key(key))
		"GameValue":
			lines.append(texts.tr_key("coach-lesson-game-value-bid", {"case": "call" if data["bidding"] else "declarer", "value": int(data["value"])}))
			for game in data["games"]:
				var entries: Array[String] = []
				for c in game[1]:
					var contract: Dictionary = c["contract"]
					var contract_kind := "handouvert" if contract["hand"] and contract["ouvert"] else ("hand" if contract["hand"] else ("ouvert" if contract["ouvert"] else "plain"))
					entries.append(texts.tr_key("coach-lesson-game-value-entry", {"kind": contract_kind, "value": _range_text(c["range"]), "case": str(c["reach"]).to_lower()}))
				lines.append(texts.tr_key("coach-lesson-game-value-game", {"game": _game_name(game[0]), "value": " · ".join(entries)}))
			lines.append(texts.tr_key("coach-lesson-game-value-skat", {"skat": "unknown" if data["skat"] == "Unknown" else "known"}))
			lines.append(texts.tr_key("coach-lesson-game-value-levels"))
			if data["kontra_re"]:
				lines.append(texts.tr_key("coach-lesson-game-value-kontra"))
			for key in ["coach-lesson-game-value-exception", "coach-lesson-preplay-model", "coach-lesson-game-value-transfer"]:
				lines.append(texts.tr_key(key))
	return lines

# The lesson below the note on the last move. Below a named better choice it
# must not argue against it (#812): the value table and the hand counts say that
# no choice is better, and a mechanism's caveat says the same about its card.
func _note_lesson_lines(lesson: Dictionary, context: Dictionary, better: bool) -> Array[String]:
	var kind: String = lesson.keys()[0]
	if better and kind in ["HandStructure", "GameValue"]:
		return []
	var lines := _replay_lesson_lines(lesson, context)
	if better and kind in ["TrumpfVulnerability", "PartnerOvertake"]:
		lines.erase(texts.tr_key("coach-lesson-%s-exception" % _kebab(kind).to_lower()))
	return lines

func _kebab(name: String) -> String:
	var out := ""
	for i in range(name.length()):
		var c := name[i]
		if c != c.to_lower() and i > 0:
			out += "-"
		out += c.to_lower()
	return out

# The teacher review of the recording: the same items, better choices and
# reasons as after playing the game (#850). Each opens its decision on the
# table and offers the theme drill.
func _replay_review_show(ui: Node, review: Variant, single_busy: bool) -> void:
	var title: Label = ui.get_node("ReviewTitle")
	title.text = texts.tr_key("replay-review-title")
	var request: Button = ui.get_node("ReviewButtons/ReviewRequest")
	var cancel: Button = ui.get_node("ReviewButtons/ReviewCancel")
	var text: Label = ui.get_node("ReviewText")
	var box: Node = ui.get_node("Moments")
	_clear(box)
	cancel.text = texts.tr_key("replay-review-cancel")
	cancel.visible = false
	request.visible = true
	request.disabled = single_busy
	request.tooltip_text = texts.tr_key("replay-review-single-busy") if single_busy else ""
	var key := "replay-review-request"
	var lines: Array[String] = []
	var state: String = review.keys()[0]
	var body = review[state]
	match state:
		"Unavailable":
			request.visible = false
			lines.append(texts.tr_key("replay-review-incomplete" if body == "Incomplete" else "replay-review-no-decisions"))
		"Running":
			request.visible = false
			cancel.visible = true
			lines.append(texts.tr_key("replay-review-running", {"current": mini(int(body["attempted"]) + 1, int(body["eligible"])),
				"eligible": int(body["eligible"])}))
		"Done":
			var exhaustive: bool = int(body["analysed"]) == int(body["eligible"])
			key = "replay-review-continue"
			request.visible = not exhaustive
			lines.append_array(_review_scope_lines(body, exhaustive))
			if body.get("single_game", false):
				lines.append(texts.tr_key("replay-review-single-game"))
			var post_game: Dictionary = body["review"]
			var kontra: Array = body["kontra_reviews"]
			if post_game["items"].is_empty() and kontra.is_empty():
				lines.append_array(_post_game_lines(post_game))
			else:
				title.text = texts.tr_key("coach-post-game-title")
				_review_overbid(box, post_game)
				_review_items(box, post_game["items"])
			_review_kontra(box, kontra)
	request.text = texts.tr_key(key)
	text.text = "\n".join(lines)
	text.visible = not lines.is_empty()

# What a review that did not reach every decision covers.
func _review_scope_lines(s: Dictionary, exhaustive: bool) -> Array[String]:
	var lines: Array[String] = []
	var args := {"analysed": int(s["analysed"]), "eligible": int(s["eligible"])}
	if s["end"] == "Cancelled":
		lines.append(texts.tr_key("replay-review-cancelled", args))
	elif s["end"] == "TimeLimit":
		lines.append(texts.tr_key("replay-review-time-limit", args))
	elif not exhaustive and int(s["unavailable"]) == 0:
		lines.append(texts.tr_key("replay-review-partial", args))
	if int(s["unavailable"]) > 0:
		lines.append(texts.tr_key("replay-review-unavailable", {"count": int(s["unavailable"])}))
	return lines

func _review_label(box: Node, label_name: String, lines: Array[String]) -> void:
	var label := Label.new()
	label.name = label_name
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = "\n".join(lines)
	box.add_child(label)

# "Show at the table" and the theme drill below one listed decision.
func _review_buttons(box: Node, box_name: String, actions: int, theme: Variant) -> void:
	var buttons := HFlowContainer.new()
	buttons.name = box_name
	var show := Button.new()
	show.name = "Show"
	show.text = texts.tr_key("replay-review-show")
	show.pressed.connect(_replay_show_decision.bind(actions))
	buttons.add_child(show)
	if theme != null:
		_drill_button(buttons, str(theme))
	box.add_child(buttons)

func _review_items(box: Node, items: Array) -> void:
	for index in range(items.size()):
		var item: Dictionary = items[index]
		_review_label(box, "Item%d" % (index + 1), _post_game_item_lines(index + 1, item))
		_review_buttons(box, "ItemButtons%d" % (index + 1), int(item["actions"]), item.get("theme"))

func _review_overbid(box: Node, post_game: Dictionary) -> void:
	var lines := _overbid_lines(post_game)
	if lines.is_empty():
		return
	_review_label(box, "Overbid", lines)
	var step = _overbid_step(post_game)
	if step is Dictionary and not post_game["items"].any(func(i): return int(i["actions"]) == int(step["actions"])):
		_review_buttons(box, "OverbidButtons", int(step["actions"]), null)

func _review_kontra(box: Node, reviews: Array) -> void:
	var lines := _kontra_review_lines(reviews)
	for index in range(lines.size()):
		var line: Array[String] = [lines[index]]
		_review_label(box, "Kontra%d" % (index + 1), line)
		_review_buttons(box, "KontraButtons%d" % (index + 1), int(reviews[index]["context"]["actions"]), "kontra")

# Select the recorded decision taken after `actions` actions.
func _replay_show_decision(actions: int) -> void:
	var decisions: Array = JSON.parse_string(app.replay_coach())["coach"]["decisions"]
	for index in range(decisions.size()):
		if int(decisions[index]["prefix"]) == actions:
			_replay_select(index + 1)
			return

# The drill of a card-play or pre-play theme, by its id.
func _drill_button(box: Node, theme: String) -> void:
	var key := ""
	for entry in CARD_THEMES + PRE_THEMES:
		if str(entry[0]) == theme:
			key = str(entry[1])
	if key == "":
		return
	var drill := Button.new()
	drill.name = "Drill"
	drill.text = texts.tr_key("godot-practise-theme-named", {"theme": texts.tr_key(key)})
	drill.pressed.connect(_practise_drill.bind(theme))
	box.add_child(drill)

func _practise_drill(theme: String) -> void:
	# Both windows are exclusive: the replay waits hidden, state kept.
	if $Replay.visible:
		replay_hidden = true
		$Replay.hide()
	focus_active = false
	training_active = true
	app.stop_training()
	if PRE_THEMES.any(func(entry): return str(entry[0]) == theme):
		_pre_start(theme)
	else:
		_themes_start(theme)
	if not drill.visible:
		$TrainingWindow.exclusive = true
		$TrainingWindow.popup_centered.call_deferred()

func _replay_select(item: int) -> void:
	app.replay_select(item - 1)
	if item > 0:
		var data: Dictionary = JSON.parse_string(app.replay_coach())
		replay_index = int(data["coach"]["decisions"][item - 1]["prefix"])
		_replay_show()
	_replay_coach_show()

func _replay_request() -> void:
	app.replay_request()
	_replay_coach_show()

func _replay_perspective() -> void:
	var data: Dictionary = JSON.parse_string(app.replay_coach())
	app.replay_perspective(data["coach"]["perspective"] != "Hindsight")
	_replay_coach_show()

func _replay_cancel() -> void:
	app.replay_cancel()
	_replay_coach_show()

func _replay_review() -> void:
	app.replay_review()
	_replay_coach_show()

func _replay_review_cancel() -> void:
	app.replay_review_cancel()
	_replay_coach_show()

func _replay_faces(replay: Dictionary, view: Dictionary) -> Array:
	var cards: Array = replay["hand"].duplicate()
	for trick in view["tricks"]:
		cards.append_array(trick["cards"])
	if view["own_skat"] != null:
		cards.append_array(_mask_indices(int(view["own_skat"])))
	return cards

# The current trick of the recorded position, below the card strip.
func _replay_trick_show(view: Dictionary) -> void:
	var content := $Replay/Content/BoardColumn/BoardScroll/Board
	var old := content.get_node_or_null("Trick")
	if old != null:
		content.remove_child(old)
		old.queue_free()
	if str(view["phase"]) != "Spiel":
		return
	var box := _trick_faces("Trick", _replay_trick(view))
	box.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	content.add_child(box)
	content.move_child(box, content.get_node("Faces").get_index() + 1)

func _replay_cards(cards: Array) -> String:
	var names: Array[String] = []
	for card in cards:
		if card != null:
			names.append(_card(int(card)))
	return ", ".join(names)

# Disclosure of what the selected mode lets the human or the opponents see.
# God Mode is stated apart from the open-display option (D-62).
func _mode_note() -> String:
	match mode:
		"Goldfish":
			return texts.tr_key("mode-goldfish-description")
		"Mephisto":
			return texts.tr_key("option-open-display-mephisto")
		"GodMode":
			return "%s %s" % [texts.tr_key("mode-god-description"), texts.tr_key("option-open-display-god")]
	return ""

func _learning_file() -> String:
	if learning_path != "":
		return learning_path
	var shared: String = app.shared_learning_file()
	if shared == "" or (not FileAccess.file_exists(shared) and FileAccess.file_exists(legacy_learning_path)):
		return legacy_learning_path
	return shared

func _series_config() -> Dictionary:
	return {"seed": seed_value, "series": "Free" if series_free else {"Fixed": series_games}, "kontra_re": kontra_re,
		"display": "Open" if open_display else "Closed",
		"opponents": {"Levels": levels} if mode == "Levels" else mode}

func _start_series() -> void:
	_augen_up()
	var config := _series_config()
	if engine != "Classic":
		config["engine"] = engine
	failed = false
	var error := app.start(JSON.stringify(config))
	if error != "":
		_report_error(error)
		return
	if Mobile.slow():
		app.limit_opponent_planning(Mobile.PLAN_SAMPLES)
	app.use_learning_file(ProjectSettings.globalize_path(_learning_file()))
	var file := _series_file()
	if file != "":
		_series_found(app.use_series_file(ProjectSettings.globalize_path(file)))
	_send_assist()
	_send_coach()
	debrief_model = app.set_learned_debrief(debrief_model)
	%DebriefModel.set_pressed_no_signal(debrief_model)
	_show()

# The running series (#868) lies beside the learning history. Automated runs
# that do not test it switch it off, so no offer waits for a click.
func _series_file() -> String:
	if series_path != "":
		return series_path
	if OS.get_environment("GRAND_COACH_SERIES") == "off" or OS.get_environment("GRAND_COACH_VALIDATION") == "1" \
			or "--smoke" in OS.get_cmdline_user_args():
		return ""
	return _learning_file().get_base_dir().path_join("running-series.json")

# The stored series is offered once, at the start. Until the player chooses,
# nothing is written and no opponent moves; closing the offer continues it,
# because that loses nothing.
func _series_found(result: String) -> void:
	if result == "":
		return
	var found = JSON.parse_string(result)
	if not found is Dictionary:
		return
	var dialog := AcceptDialog.new()
	dialog.title = texts.tr_key("godot-series-offer-title")
	dialog.dialog_autowrap = true
	if found.has("unreadable"):
		dialog.name = "SeriesNotice"
		dialog.dialog_text = texts.tr_key("godot-series-unreadable")
	else:
		var offer: Dictionary = found["offer"]
		var args := {"number": int(offer["number"])}
		if offer["games"] != null:
			args["games"] = int(offer["games"])
		dialog.name = "SeriesOffer"
		dialog.dialog_text = texts.tr_key("godot-series-offer" if offer["games"] != null else "godot-series-offer-free", args)
		dialog.ok_button_text = texts.tr_key("godot-series-continue")
		dialog.add_button(texts.tr_key("godot-series-new"), false, "new")
		dialog.confirmed.connect(_series_continue.bind(dialog))
		dialog.canceled.connect(_series_continue.bind(dialog))
		dialog.custom_action.connect(_series_new.bind(dialog))
	add_child(dialog)
	dialog.popup_centered.call_deferred(Vector2i(440, 0))

func _series_new(_action: StringName, dialog: AcceptDialog) -> void:
	dialog.queue_free()
	app.discard_series()

func _series_continue(dialog: AcceptDialog) -> void:
	dialog.queue_free()
	var result := app.resume_series()
	if _report_error(result):
		return
	_adopt_series(JSON.parse_string(result))
	flow.forget()
	_send_assist()
	_send_coach()
	debrief_model = app.set_learned_debrief(debrief_model)
	%DebriefModel.set_pressed_no_signal(debrief_model)
	_show()

# The settings shown and saved are those of the continued series.
func _adopt_series(resumed: Dictionary) -> void:
	var config: Dictionary = resumed["config"]
	seed_value = int(resumed["seed"])
	series_free = not config["series"] is Dictionary
	if not series_free:
		series_games = int(config["series"]["Fixed"])
	kontra_re = config["kontra_re"]
	open_display = config.get("display", "Closed") == "Open"
	engine = config.get("engine", "Classic")
	if config["opponents"] is Dictionary:
		mode = "Levels"
		levels = config["opponents"]["Levels"].duplicate()
	else:
		mode = config["opponents"]
	for i in range(2):
		%Opponents.get_child(i).select(LEVELS.find(levels[i]))
		_save_setting("game", "level_%d" % i, levels[i])
	for pair in [["seed", seed_value], ["series_free", series_free], ["series_games", series_games],
			["kontra_re", kontra_re], ["open_display", open_display], ["engine", engine], ["mode", mode]]:
		_save_setting("game", pair[0], pair[1])
	%Seed.text = str(seed_value)
	%SeriesKind.select(1 if series_free else 0)
	%SeriesGames.set_value_no_signal(series_games)
	%SeriesGames.editable = not series_free
	%KontraRe.set_pressed_no_signal(kontra_re)
	%OpenDisplay.set_pressed_no_signal(open_display)
	%Mode.select(MODES.find(mode))
	%Engine.select(ENGINES.find(engine))

# Assistance (D-64) is set on every new session; changing it never changes
# the game, so it needs no restart.
func _send_assist() -> void:
	var result := app.execute(JSON.stringify({"SetAssist": {
		"counting_aid": counting_aid, "quiz": quiz,
		"retrieval": retrieval, "assistance": assistance}}))
	_report_error(result)

func _figures_changed(enabled: bool) -> void:
	show_figures = enabled
	_save_setting("assist", "figures", show_figures)
	_send_coach()
	_show()
	if replay_active:
		_replay_coach_show()

func _assist_changed(_enabled: bool) -> void:
	counting_aid = %CountingAid.button_pressed
	quiz = %Quiz.button_pressed
	retrieval = %Retrieval.button_pressed
	assistance = ASSISTANCE[%RetrievalLevel.selected]
	_save_setting("assist", "retrieval", retrieval)
	_save_setting("assist", "assistance", assistance)
	_save_setting("assist", "counting_aid", counting_aid)
	_save_setting("assist", "quiz", quiz)
	_send_assist()
	_show()

# Coach mode and warnings (D-08, D-09) are set on every new session; changing
# them never changes the game, so it needs no restart. A held action is
# withdrawn by skat-app when warnings go off.
func _send_coach() -> void:
	var result := app.execute(JSON.stringify({"SetCoach": {
		"level": coach_level, "warnings": coach_warnings,
		"show_figures": show_figures, "focus": null if coach_focus == "" else coach_focus}}))
	_report_error(result)

func _coach_changed(_value: Variant) -> void:
	coach_level = COACH_LEVELS[%CoachLevel.selected]
	coach_warnings = %CoachWarnings.button_pressed
	_save_setting("coach", "level", coach_level)
	_save_setting("coach", "warnings", coach_warnings)
	coach_focus = "" if %CoachFocus.selected <= 0 else CONCEPTS[%CoachFocus.selected - 1]
	_save_setting("coach", "focus", coach_focus)
	_send_coach()
	_show()

# The learned debriefing order only reorders the review; it needs no restart.
func _debrief_changed(enabled: bool) -> void:
	debrief_model = app.set_learned_debrief(enabled)
	%DebriefModel.set_pressed_no_signal(debrief_model)
	_save_setting("coach", "debrief_model", debrief_model)
	_show()

func _developer_changed(enabled: bool) -> void:
	developer = enabled
	_save_setting("developer", "enabled", developer)
	%Seed.visible = developer
	%SeedError.hide()
	_show()
	if replay_active:
		_replay_coach_show()

# Series length and seed change the deals, so they start a new series after
# confirmation like the other game settings.
func _series_kind_changed(index: int) -> void:
	%SeriesKind.select(1 if series_free else 0)
	pending_setting = {"series_free": index == 1}
	_confirm_restart()

func _series_games_changed(value: float) -> void:
	%SeriesGames.set_value_no_signal(series_games)
	pending_setting = {"series_games": int(value)}
	_confirm_restart()

func _seed_submitted(text: String) -> void:
	%Seed.text = str(seed_value)
	%SeedError.visible = not text.is_valid_int() or int(text) < 0 or str(int(text)) != text
	if %SeedError.visible:
		# The table's status line is hidden behind the settings panel.
		%SettingsScroll.ensure_control_visible.call_deferred(%SeedError)
		return
	pending_setting = {"seed": int(text)}
	_confirm_restart()

func _quiz_off() -> void:
	%Quiz.button_pressed = false

func _answer_quiz() -> void:
	_act({"AnswerQuiz": int(%QuizBox/Controls/Value.value)})

func _save_setting(section: String, key: String, value: Variant) -> void:
	var settings := ConfigFile.new()
	var error := settings.load(settings_path)
	if error == OK or error == ERR_FILE_NOT_FOUND:
		settings.set_value(section, key, value)
		error = settings.save(settings_path)
	if error != OK:
		push_warning("Could not save settings: %s" % error_string(error))

func _scale_changed(index: int) -> void:
	display_scale = [1.0, 1.25, 1.5][index]
	get_window().content_scale_factor = display_scale * Mobile.base_scale()
	_save_setting("display", "scale", display_scale)

func _language_changed(index: int) -> void:
	if texts.load_language(["de", "en"][index]):
		_save_setting("display", "language", texts.language)
		_show()

func _deck_changed(index: int) -> void:
	deck = DECKS[index]
	faces.clear()
	_save_setting("display", "deck", deck)
	_show()

func _trick_pause_changed(index: int) -> void:
	flow.pause = flow.PAUSES[index]
	_save_setting("table", "trick_pause", flow.pause)
	_show()

func _animations_changed(enabled: bool) -> void:
	flow.animate = enabled
	%Hand.animate = enabled
	_save_setting("table", "animations", enabled)

func _kontra_re_changed(enabled: bool) -> void:
	%KontraRe.set_pressed_no_signal(kontra_re)
	pending_setting = {"kontra_re": enabled}
	_confirm_restart()

func _open_display_changed(enabled: bool) -> void:
	%OpenDisplay.set_pressed_no_signal(open_display)
	pending_setting = {"open_display": enabled}
	_confirm_restart()

func _mode_changed(index: int) -> void:
	%Mode.select(MODES.find(mode))
	pending_setting = {"mode": MODES[index]}
	_confirm_restart()

func _engine_changed(index: int) -> void:
	%Engine.select(ENGINES.find(engine))
	pending_setting = {"engine": ENGINES[index]}
	_confirm_restart()

# Learned engines have no Rookie level (as in the egui app).
func _coerce_rookie() -> void:
	if engine == "Classic":
		return
	for i in range(2):
		if levels[i] == "Rookie":
			levels[i] = "Easy"
			var selector: OptionButton = %Opponents.get_child(i)
			if selector.item_count > LEVELS.find("Easy"):
				selector.select(LEVELS.find("Easy"))
			_save_setting("game", "level_%d" % i, "Easy")

func _level_changed(index: int, player: int) -> void:
	%Opponents.get_child(player).select(LEVELS.find(levels[player]))
	pending_setting = {"player": player, "level": LEVELS[index]}
	if engine != "Classic" and LEVELS[index] == "Rookie":
		pending_setting["level"] = "Easy"
	_confirm_restart()

func _confirm_restart() -> void:
	$ConfirmRestart.dialog_text = texts.tr_key("godot-setting-restart-confirm")
	$ConfirmRestart.popup_centered()

func _apply_setting() -> void:
	if pending_setting.has("mode"):
		mode = pending_setting["mode"]
		%Mode.select(MODES.find(mode))
		_save_setting("game", "mode", mode)
		if mode != "Levels" and engine != "Classic":
			engine = "Classic"
			%Engine.select(0)
			_save_setting("game", "engine", engine)
	elif pending_setting.has("engine"):
		engine = pending_setting["engine"]
		if engine != "Classic" and mode != "Levels":
			mode = "Levels"
			%Mode.select(0)
			_save_setting("game", "mode", mode)
		%Engine.select(ENGINES.find(engine))
		_save_setting("game", "engine", engine)
		for i in range(2):
			if levels[i] == "Rookie" and engine != "Classic":
				levels[i] = "Easy"
				%Opponents.get_child(i).select(LEVELS.find("Easy"))
				_save_setting("game", "level_%d" % i, "Easy")
	elif pending_setting.has("series_free"):
		series_free = pending_setting["series_free"]
		%SeriesKind.select(1 if series_free else 0)
		%SeriesGames.editable = not series_free
		_save_setting("game", "series_free", series_free)
	elif pending_setting.has("series_games"):
		series_games = pending_setting["series_games"]
		%SeriesGames.set_value_no_signal(series_games)
		_save_setting("game", "series_games", series_games)
	elif pending_setting.has("seed"):
		seed_value = pending_setting["seed"]
		%Seed.text = str(seed_value)
		_save_setting("game", "seed", seed_value)
	elif pending_setting.has("open_display"):
		open_display = pending_setting["open_display"]
		%OpenDisplay.set_pressed_no_signal(open_display)
		_save_setting("game", "open_display", open_display)
	elif pending_setting.has("kontra_re"):
		kontra_re = pending_setting["kontra_re"]
		%KontraRe.set_pressed_no_signal(kontra_re)
		_save_setting("game", "kontra_re", kontra_re)
	else:
		var player: int = pending_setting["player"]
		levels[player] = pending_setting["level"]
		%Opponents.get_child(player).select(LEVELS.find(levels[player]))
		_save_setting("game", "level_%d" % player, levels[player])
	pending_setting.clear()
	_start_series()

func _process(_delta: float) -> void:
	_fit_layout()
	if mobile:
		_fit_keyboard()
	if replay_active and app.replay_poll():
		_replay_coach_show()
	if failed or replay_active or training_active or %Entry.visible:
		return
	var coach_events := app.poll_coach()
	if coach_events != "":
		if not _report_error(coach_events):
			_show()
	else:
		app.start_coach()
		app.start_review()
	if app.poll_bidding_advice():
		_show()
	app.start_bidding_advice()
	if flow.busy():
		return
	var events := app.poll_opponent()
	if events != "":
		if not _report_error(events):
			_show()
	else:
		# Starts nothing unless an opponent is to move; asking the view for that
		# in every frame kept a tablet's core busy while the player thinks.
		app.start_opponent()

func _report_error(result: String) -> bool:
	var parsed = JSON.parse_string(result)
	if parsed is Dictionary and parsed.has("error"):
		%Status.text = JSON.stringify(parsed["error"])
		%Status.visible = true
		failed = true
		return true
	return false

func _integers(value: Variant) -> Variant:
	if value is float:
		return int(value)
	if value is Array:
		return value.map(_integers)
	if value is Dictionary:
		var converted := {}
		for key in value:
			converted[key] = _integers(value[key])
		return converted
	return value

# One button asks for the advice of the current phase: the bid limit at Reizen
# (#731), the declaration at Ansage (#741).
func _ask_bidding_or_declaration_advice() -> void:
	var view = JSON.parse_string(app.view())
	_act("RequestDeclarationAdvice" if view["phase"] == "Ansage" else "RequestBiddingAdvice")

# At "Hand or pickup" (#860) the coach column's button asks that question.
func _ask_advice() -> void:
	var view = JSON.parse_string(app.view())
	_act("RequestBiddingAdvice" if _asks_pickup(view) else "RequestAdvice")

func _asks_pickup(view: Dictionary) -> bool:
	return view.get("phase") == "SkatAufnahme" and view.get("legal_actions", []).has("Hand")

func _act(command: Variant) -> void:
	# A tap arrives as mouse and as touch input: the tapped card has to outlive both.
	# Until then it takes no second tap, whose action would no longer be legal.
	if not mobile:
		_execute(command)
	elif not act_queued:
		act_queued = true
		_execute_queued.call_deferred(command)

func _execute_queued(command: Variant) -> void:
	act_queued = false
	_execute(command)

func _execute(command: Variant) -> void:
	var result := app.execute(JSON.stringify(_integers(command)))
	if not _report_error(result):
		_show()

func _card(index: int) -> String:
	return texts.tr_key("card-name", {
		"suit": _suit_name(index / 8),
		"rank": texts.tr_key(["rank-sieben", "rank-acht", "rank-neun", "rank-zehn",
			"rank-bube", "rank-dame", "rank-koenig", "rank-ass"][index % 8])})

func _face(index: int) -> Texture2D:
	if not faces.has(index):
		var name := "%s-%s" % [["kreuz", "pik", "herz", "karo"][index / 8],
			["sieben", "acht", "neun", "zehn", "bube", "dame", "koenig", "ass"][index % 8]]
		var path := _asset("cards/%s/%s.svg" % [deck, name])
		var image := Image.new()
		faces[index] = null
		if image.load_svg_from_string(FileAccess.get_file_as_string(path), TOUCH_CARD_SCALE if mobile else CARD_SCALE) == OK:
			faces[index] = ImageTexture.create_from_image(image)
	return faces[index]

func _back() -> Texture2D:
	if not faces.has("back"):
		var image := Image.new()
		faces["back"] = null
		if image.load_svg_from_string(FileAccess.get_file_as_string(_asset("cards/back.svg")), TOUCH_CARD_SCALE if mobile else CARD_SCALE) == OK:
			faces["back"] = ImageTexture.create_from_image(image)
	return faces["back"]

# Exported builds bundle assets/ in the pack as raw `.svgraw` copies (Godot
# would import `.svg` and drop the source); a checkout reads the repository copy.
func _asset(relative: String) -> String:
	var bundled := "res://assets/" + relative.replace(".svg", ".svgraw")
	if FileAccess.file_exists(bundled):
		return bundled
	return ProjectSettings.globalize_path("res://").path_join("../assets/" + relative)

func _clear(box: Node) -> void:
	for child in box.get_children():
		box.remove_child(child)
		child.queue_free()

func _remember_focus(window: Window) -> void:
	_augen_up()
	var owner := get_viewport().gui_get_focus_owner()
	dialog_focus[window.get_instance_id()] = weakref(owner) if owner != null else null

func _restore_focus(window: Window) -> void:
	if window.visible:
		return
	var saved: WeakRef = dialog_focus.get(window.get_instance_id())
	dialog_focus.erase(window.get_instance_id())
	if saved != null:
		var control = saved.get_ref()
		if is_instance_valid(control) and control.is_visible_in_tree():
			control.grab_focus.call_deferred()

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_GO_BACK_REQUEST:
		_go_back()
		return
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT or what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		_augen_up()

func _augen_down() -> void:
	augen_held = true
	_show_augen(JSON.parse_string(app.view()))

func _augen_up() -> void:
	augen_held = false
	if is_inside_tree() and has_node("%Augen"):
		var raw := app.view()
		if raw != "":
			_show_augen(JSON.parse_string(raw))

func _show_augen(view: Variant) -> void:
	if not view is Dictionary:
		return
	var label := %Augen
	%AugenReveal.text = texts.tr_key("augen-reveal")
	%AugenSection.title = texts.tr_key("augen-title")
	var game := JSON.stringify([view["config"], view["game_number"], view["practice"]])
	if game != augen_game:
		augen_game = game
		augen_held = false
	var lines: Array[String] = []
	if int(view["tricks_played"]) == 0 or view["declarer"] == null:
		lines.append(texts.tr_key("augen-none"))
	elif not augen_held:
		lines.append(texts.tr_key("augen-hidden"))
	else:
		for i in range(3):
			lines.append(texts.tr_key("augen-player", {"player": _player(i), "augen": int(view["trick_augen"][i])}))
	lines.append(texts.tr_key("augen-skat-excluded"))
	label.text = "\n".join(lines)

func _card_node(index: int, label: String) -> TextureButton:
	var node := TextureButton.new()
	node.texture_normal = _face(index)
	node.tooltip_text = label
	node.accessibility_name = label
	node.name = "Card%d" % index
	return node

# Face strip of cards (null entries are concealed and skipped).
const STRIP_CARD_SIZE := Vector2(80, 120)

func _strip(box_name: String, cards: Array) -> HFlowContainer:
	var box := HFlowContainer.new()
	box.name = box_name
	box.visible = not cards.is_empty()
	for card in cards:
		if card == null:
			continue
		var face := TextureRect.new()
		face.texture = _face(int(card))
		# A fixed size: the raster is larger for the table's sake, and strips at
		# its full size push the text of a drill or replay out of view.
		face.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		face.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		face.custom_minimum_size = STRIP_CARD_SIZE
		face.tooltip_text = _card(int(card))
		face.accessibility_name = face.tooltip_text
		face.name = "Face%d" % int(card)
		box.add_child(face)
	return box

# Put (or refresh) the strip `box_name` directly below `anchor` on that surface.
func _faces(anchor: Node, box_name: String, cards: Array) -> void:
	var parent := anchor.get_parent()
	var old := parent.get_node_or_null(box_name)
	if old != null:
		parent.remove_child(old)
		old.queue_free()
	parent.add_child(_strip(box_name, cards))
	parent.move_child(parent.get_node(box_name), anchor.get_index() + 1)

func _mask_indices(mask: int) -> Array:
	var cards := []
	for i in range(32):
		if mask & (1 << i):
			cards.append(i)
	return cards

func _played_cards(played: Array, key := "card") -> Array:
	return played.map(func(entry): return entry[key] if entry is Dictionary else entry[1])

func _trick(cards: Array) -> String:
	var played: Array[String] = []
	for card in cards:
		played.append("%s: %s" % [texts.tr_key(["player-human", "player-left", "player-right"][int(card["player"])]), _card(int(card["card"]))])
	return ", ".join(played)

func _label(action: Variant, bid: int, hand_game: Variant) -> String:
	if action is String:
		var keys := {"Hold": "button-hold", "Pass": "button-pass", "Hand": "button-hand",
			"TakeSkat": "button-take-skat", "Kontra": "button-kontra",
			"KeinKontra": "button-kein-kontra", "Re": "button-re", "KeinRe": "button-kein-re"}
		if keys.has(action):
			return texts.tr_key(keys[action], {"value": bid})
	if action is Dictionary:
		if action.has("Bid"):
			return texts.tr_key("button-bid", {"value": int(action["Bid"])})
		if action.has("Announce"):
			var announcement: Dictionary = action["Announce"]
			var parts := _contract_parts(announcement["game"], hand_game == true, announcement)
			return texts.tr_key("coach-action-announce", {"game": " · ".join(parts)})
		if action.has("Play"):
			return _card(int(action["Play"]))
		if action.has("Discard"):
			var cards: Array[String] = []
			for i in range(32):
				if int(action["Discard"]) & (1 << i):
					cards.append(_card(i))
			return texts.tr_key("coach-action-discard", {"cards": ", ".join(cards)})
	return JSON.stringify(action)

func _player(index: int) -> String:
	if cast_keys[index] != "":
		return texts.tr_key("figure-" + cast_keys[index])
	return texts.tr_key(["player-human", "player-left", "player-right"][index])

func _contract_parts(game: Variant, hand: bool, levels: Dictionary) -> Array[String]:
	var parts: Array[String] = []
	if game is Dictionary:
		parts.append(_suit_name(SUITS[game["Farbe"]]))
	else:
		parts.append(texts.tr_key("game-" + str(game).to_lower()))
	if hand:
		parts.append(texts.tr_key("contract-hand"))
	for modifier in ["schneider", "schwarz", "ouvert"]:
		if levels[modifier]:
			parts.append(texts.tr_key("contract-" + modifier))
	return parts

# Score sheet as rows of cells: the values come from skat-app's view; only
# formatting happens here.
func _sheet_rows(view: Dictionary) -> Array:
	var rows := []
	var head := [texts.tr_key("sheet-number"), texts.tr_key("sheet-game")]
	for i in range(3):
		head.append(_player(i))
	rows.append(head)
	for record in view["sheet"]["records"]:
		var game: String = texts.tr_key("sheet-eingepasst")
		if record["result"] != null:
			var contract: Dictionary = record["contract"]
			var score := int(record["result"]["score"])
			game = "%s %s %s%d" % [_player(int(record["declarer"])),
				" ".join(_contract_parts(contract["game"], contract["hand"], contract)),
				"+" if record["result"]["won"] else "−", absi(score)]
		var row := [str(int(record["number"])), game]
		for total in record["totals"]:
			row.append(str(int(total)))
		rows.append(row)
	# Under the game column: the long word would widen the number column.
	var foot := ["", texts.tr_key("sheet-total")]
	for player in view["players"]:
		foot.append(str(int(player["total"])))
	rows.append(foot)
	return rows

# Games left, every player's gap to first place and, with the coach on, the
# learner's chance of finishing first in words (#796); empty in a free series, in practice and once the series is over.
func _series_standing_text(standing: Variant) -> String:
	if not standing is Dictionary or int(standing["games_left"]) == 0:
		return ""
	var lines: Array[String] = [texts.tr_key("series-standing-games", {"games": int(standing["games_left"])})]
	# Running text, not a sheet column: it wraps in the narrowest side column.
	var gaps: Array[String] = []
	for i in range(standing["gaps"].size()):
		gaps.append("%s %d" % [_player(i), int(standing["gaps"][i])])
	lines.append(texts.tr_key("series-standing-gaps", {"gaps": " · ".join(gaps)}))
	if standing["chance"] != null:
		lines.append(texts.tr_key("godot-series-advice-chance", {"chance": str(standing["chance"]).to_lower()}))
	return "\n".join(lines)

func _series_text(view: Dictionary) -> String:
	var series = view["series_result"]
	if not series is Dictionary:
		return ""
	var lines: Array[String] = [texts.tr_key("series-finished", {"games": int(series["games"])})]
	for rank in range(series["ranking"].size()):
		var p := int(series["ranking"][rank])
		lines.append(texts.tr_key("series-rank", {"rank": rank + 1, "player": _player(p),
			"total": int(series["totals"][p]), "won": int(series["won"][p]), "lost": int(series["lost"][p])}))
	return "\n".join(lines)

# Figures of the series in the language's pool: skat-app picks them, the
# adapter names the catalogue, GDScript only loads name and portrait.
func _update_cast(view: Dictionary) -> void:
	if figure_keys.is_empty():
		figure_keys = JSON.parse_string(app.figure_keys())
	var pool: Array = view["cast"]["german" if texts.language == "de" else "english"]
	cast_keys = ["", str(figure_keys[int(pool[0])]), str(figure_keys[int(pool[1])])]

func _portrait(key: String) -> Texture2D:
	if not portraits.has(key):
		var path := _asset("portraits/%s.svg" % key)
		var image := Image.new()
		portraits[key] = null
		if image.load_svg_from_string(FileAccess.get_file_as_string(path), 0.5) == OK:
			portraits[key] = ImageTexture.create_from_image(image)
	return portraits[key]

func _show_cast(at: Node = self) -> void:
	var box: Control = at.get_node("%Cast")
	_clear(box)
	for seat in [1, 2]:
		# Picture and name stay together; the right seat is the mirror image.
		var pair := HBoxContainer.new()
		pair.layout_direction = Control.LAYOUT_DIRECTION_LTR if seat == 1 else Control.LAYOUT_DIRECTION_RTL
		box.add_child(pair)
		var picture := TextureRect.new()
		picture.texture = _portrait(cast_keys[seat])
		picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		picture.custom_minimum_size = Vector2(56, 56)
		# Keep the figure square when the row beside it grows taller.
		picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		picture.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		picture.add_child(_round_frame())
		pair.add_child(picture)
		var name_label := Label.new()
		name_label.text = _player(seat)
		name_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if seat == 1 else HORIZONTAL_ALIGNMENT_RIGHT
		name_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_label.clip_text = true
		name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		_on_felt(name_label, true)
		pair.add_child(name_label)

func _call_text(call: Variant) -> String:
	if call is String:
		return texts.tr_key("call-pass")
	if call is Dictionary and call.has("Bid"):
		return texts.tr_key("call-bid", {"value": int(call["Bid"])})
	if call is Dictionary and call.has("Hold"):
		return texts.tr_key("call-hold", {"value": int(call["Hold"])})
	return ""

# Game status, coach basis, last trick and the seats, as the egui table shows
# them: all from the permitted view (open cards only when the view carries them).
func _show_table_info(view: Dictionary) -> void:
	var config: Dictionary = view["config"]
	var number := int(view["game_number"])
	var parts: Array[String] = []
	if config["series"] is Dictionary:
		parts.append(texts.tr_key("status-game", {"number": number, "total": int(config["series"]["Fixed"])}))
	else:
		parts.append(texts.tr_key("status-game-free", {"number": number}))
	parts.append(texts.tr_key("phase-" + str(view["phase"]).to_lower()))
	parts.append(texts.tr_key("status-dealer", {"player": _player(int(view["dealer"]))}))
	if view["acting"] != null:
		parts.append(texts.tr_key("status-turn", {"player": _player(int(view["acting"]))}))
	if developer:
		parts.append(texts.tr_key("status-seed", {"seed": str(int(view["config"]["seed"]))}))
	%GameStatus.text = " · ".join(parts)
	var basis: Array[String] = []
	if view["open_cards"] != null:
		basis.append(texts.tr_key("status-open-display"))
	basis.append(texts.tr_key("status-coach-real-deal" if view["coach_basis"] == "RealDeal" else "status-coach-own-view"))
	%CoachTitle.text = texts.tr_key("coach-panel-title")
	%CoachBasis.text = " · ".join(basis)
	%LastTrickSection.title = texts.tr_key("trick-last")
	var last_box := %LastTrick
	_clear(last_box)
	var last = view["last_trick"]
	if last is Dictionary:
		for played in last["cards"]:
			var node := _card_node(int(played["card"]), "%s: %s" % [_player(int(played["player"])), _card(int(played["card"]))])
			node.disabled = true
			# At its full raster size for a moment, it would leave the section too large.
			_size_cards([node], _last_trick_card())
			last_box.add_child(node)
		%LastTrickWinner.text = texts.tr_key("trick-winner", {"player": _player(int(last["winner"])), "augen": int(last["augen"])})
	else:
		%LastTrickWinner.text = "–"

# Seat rows (#726): name, role, cards and tricks, last call, and one card back
# per remaining card of each opponent (faces when the view carries open cards).
func _show_seats(view: Dictionary, at: Node = self) -> void:
	var rows: Control = at.get_node("%SeatRows")
	_clear(rows)
	var declarer: Variant = view["declarer"]
	for info in view["players"]:
		var player := int(info["player"])
		var row := VBoxContainer.new()
		row.name = "Seat%d" % player
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		rows.add_child(row)
		var line := "%s: %s" % [_player(player), texts.tr_key("label-cards-tricks", {"cards": int(info["cards"]), "tricks": int(info["tricks"])})]
		var detail: Array[String] = []
		if declarer != null:
			detail.append(texts.tr_key("role-declarer" if int(declarer) == player else "role-defender"))
		if info.has("position"):
			detail.append(info["position"])
		var call := _call_text(info["last_call"])
		if call != "":
			detail.append(call)
		if not detail.is_empty():
			line += (" · " if player == 0 else "\n") + " · ".join(detail)
		var label := Label.new()
		label.name = "Line"
		label.text = line
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.horizontal_alignment = [HORIZONTAL_ALIGNMENT_CENTER, HORIZONTAL_ALIGNMENT_LEFT, HORIZONTAL_ALIGNMENT_RIGHT][player]
		_on_felt(label, false)
		row.add_child(label)
		if player == 0:
			continue
		var open: Variant = null
		if view["open_cards"] != null:
			open = view["open_cards"]["hands"][player]
		elif view["declarer_cards"] != null and declarer != null and int(declarer) == player:
			open = view["declarer_cards"]
		var strip := HBoxContainer.new()
		strip.name = "Cards"
		strip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		strip.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN if player == 1 else Control.SIZE_SHRINK_END
		strip.set_meta("open", open != null)
		var count: int = open.size() if open != null else int(info["cards"])
		for i in range(count):
			var picture := TextureRect.new()
			picture.name = "Card%d" % int(open[i]) if open != null else "Back%d" % i
			picture.texture = _face(int(open[i])) if open != null else _back()
			picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			if open != null:
				picture.tooltip_text = _card(int(open[i]))
				picture.accessibility_name = picture.tooltip_text
			picture.add_child(_card_shadow())
			strip.add_child(picture)
		row.add_child(strip)

# Text on the felt: a translucent plate keeps it readable on the green.
func _on_felt(label: Label, outline_only: bool) -> void:
	label.add_theme_color_override("font_color", Color(0.97, 0.95, 0.88))
	label.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.6))
	label.add_theme_constant_override("shadow_offset_x", 1)
	label.add_theme_constant_override("shadow_offset_y", 1)
	if not outline_only:
		var plate := StyleBoxFlat.new()
		plate.bg_color = Color(0, 0, 0, 0.32)
		plate.set_corner_radius_all(8)
		plate.content_margin_left = 8
		plate.content_margin_right = 8
		plate.content_margin_top = 3
		plate.content_margin_bottom = 3
		label.add_theme_stylebox_override("normal", plate)

# Soft shadow of a card lying on the felt: a rounded dark panel behind it,
# shifted down and to the right, blurred by the stylebox shadow.
func _card_shadow() -> Panel:
	var shadow := Panel.new()
	shadow.name = "Shadow"
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0, 0, 0, 0.45)
	style.set_corner_radius_all(6)
	style.shadow_color = Color(0, 0, 0, 0.35)
	style.shadow_size = 5
	style.shadow_offset = Vector2(2, 3)
	shadow.add_theme_stylebox_override("panel", style)
	shadow.show_behind_parent = true
	shadow.mouse_filter = Control.MOUSE_FILTER_IGNORE
	shadow.set_anchors_preset(Control.PRESET_FULL_RECT)
	return shadow

# Thin ring around a round portrait picture.
func _round_frame() -> Panel:
	var frame := Panel.new()
	frame.name = "Frame"
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0, 0, 0, 0)
	style.border_color = Color(0.93, 0.8, 0.45)
	style.set_border_width_all(2)
	style.set_corner_radius_all(64)
	style.shadow_color = Color(0, 0, 0, 0.45)
	style.shadow_size = 4
	style.shadow_offset = Vector2(1, 2)
	frame.add_theme_stylebox_override("panel", style)
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	frame.set_anchors_preset(Control.PRESET_FULL_RECT)
	return frame

func _show_sheet(view: Dictionary) -> void:
	_update_cast(view)
	var grid: GridContainer = %Sheet
	%SheetSection.title = texts.tr_key("sheet-title")
	var standing: Variant = JSON.parse_string(app.series_standing())
	var rows: Array = [] if view["practice"] else _sheet_rows(view)
	# Rebuilt only when a cell changed: every refresh of the table comes here.
	var key := JSON.stringify(rows)
	if not grid.has_meta("rows") or grid.get_meta("rows") != key:
		grid.set_meta("rows", key)
		_clear(grid)
		for row in rows:
			for column in row.size():
				var label := Label.new()
				label.text = row[column]
				# The game column takes the free width and wraps: a long entry
				# ("... Grand Hand +144") must not push a player's column out.
				if column == 1:
					label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
					label.custom_minimum_size.x = 80
					label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				grid.add_child(label)
	# Before the practice return: a practice attempt hides the series standing.
	%SeriesStanding.text = _series_standing_text(standing)
	%SeriesStanding.visible = %SeriesStanding.text != ""
	if view["practice"]:
		return
	_show_cast()
	%Series.text = _series_text(view)
	%Series.visible = view["series_result"] != null
	_series_mistakes_show(JSON.parse_string(app.series_mistakes()) if view["series_result"] != null else {"games": 0, "patterns": []})
	_fit_centre()

# The recurring mistakes of the finished series (#745): counts per pattern and
# role, one link per instance into its recording, and the drill on exactly
# those positions. Patterns below two instances never arrive from skat-app.
func _series_mistakes_show(summary: Dictionary) -> void:
	var box: VBoxContainer = %SeriesMistakes
	var key := texts.language + JSON.stringify(summary)
	if box.has_meta("key") and box.get_meta("key") == key:
		return
	box.set_meta("key", key)
	for child in box.get_children():
		box.remove_child(child)
		child.queue_free()
	var patterns: Array = summary["patterns"]
	var decisions: Array = summary.get("decisions", [])
	box.visible = not patterns.is_empty() or not decisions.is_empty()
	if not box.visible:
		return
	_series_decisions_show(box, decisions)
	if patterns.is_empty():
		return
	_series_label(box, texts.tr_key("series-mistakes-title"), "SeriesMistakesTitle")
	_series_label(box, texts.tr_key("series-mistakes-note"), "SeriesMistakesNote")
	var index := 0
	for pattern in patterns:
		index += 1
		var args := {"pattern": texts.tr_key("series-pattern-" + str(pattern["detector"])),
			"count": int(pattern["count"]), "games": int(summary["games"])}
		var line := ""
		if pattern["role"] != null:
			args["role"] = texts.tr_key("series-role-" + str(pattern["role"]).to_lower())
			line = texts.tr_key("series-mistake-line", args)
		else:
			line = texts.tr_key("series-mistake-line-open", args)
		_series_label(box, line, "SeriesPattern%d" % index)
		var links := HFlowContainer.new()
		links.name = "SeriesLinks%d" % index
		box.add_child(links)
		for instance in pattern["instances"]:
			var link := Button.new()
			link.text = texts.tr_key("series-mistake-link", {"game": int(instance["game"])})
			link.pressed.connect(_series_open.bind(int(instance["game"]), int(instance["actions"])))
			links.add_child(link)
		var filter := JSON.stringify({"detector": pattern["detector"], "role": pattern["role"]})
		var matching: int = app.mistake_count_for(filter)
		var drill := Button.new()
		drill.name = "SeriesDrill%d" % index
		drill.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		# A pattern without stored card moments falls back to all own moments.
		var total: int = app.mistake_count()
		drill.text = texts.tr_key("series-mistake-drill", {"count": matching}) if matching > 0 else texts.tr_key("series-mistake-drill-all", {"count": total})
		drill.disabled = total == 0
		drill.pressed.connect(_series_drill.bind(filter))
		box.add_child(drill)

# Bids, Hand or pickup and declarations that were clearly wrong for the
# standings (#796): the standing then, the chance in words and a link to the
# decision in the game's recording.
func _series_decisions_show(box: VBoxContainer, decisions: Array) -> void:
	if decisions.is_empty():
		return
	_series_label(box, texts.tr_key("series-decision-title"), "SeriesDecisionsTitle")
	_series_label(box, texts.tr_key("series-decision-note"), "SeriesDecisionsNote")
	var index := 0
	for item in decisions:
		index += 1
		var d: Dictionary = item["decision"]
		var game := int(item["game"])
		var lines: Array[String] = []
		# A bid or hold past the series limit (a pass has no own chance) is too
		# high whichever of the two games wins more often.
		if d["kind"] == "Bid" and d["own"] != null:
			lines.append(texts.tr_key("series-decision-overbid", {"game": game}))
		else:
			lines.append(texts.tr_key("series-decision-" + str(d["reason"]).to_lower(),
				{"game": game, "kind": texts.tr_key("series-decision-kind-" + str(d["kind"]).to_lower())}))
		var gap = d["gap"]
		var left := int(d["games_left"])
		if gap is Dictionary and gap.has("Behind"):
			lines.append(texts.tr_key("godot-series-advice-behind", {"gap": int(gap["Behind"]), "games": left}))
		elif gap is Dictionary:
			lines.append(texts.tr_key("godot-series-advice-ahead", {"gap": int(gap["Ahead"]), "games": left}))
		else:
			lines.append(texts.tr_key("godot-series-advice-level", {"games": left}))
		if d["own"] == null:
			lines.append(texts.tr_key("series-decision-chance-pass", {"better": str(d["better"]).to_lower()}))
		else:
			lines.append(texts.tr_key("series-decision-chance",
				{"own": str(d["own"]).to_lower(), "better": str(d["better"]).to_lower()}))
		_series_label(box, "\n".join(lines), "SeriesDecision%d" % index)
		var link := Button.new()
		link.name = "SeriesDecisionLink%d" % index
		link.text = texts.tr_key("series-mistake-link", {"game": game})
		link.pressed.connect(_series_open.bind(game, int(d["actions"])))
		box.add_child(link)

func _series_label(box: Node, text: String, node_name: String) -> void:
	var label := Label.new()
	label.name = node_name
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(label)

func _series_open(game: int, actions: int) -> void:
	var error: String = app.open_series_recording(game, actions)
	if error != "":
		$RecordingError.dialog_text = texts.tr_key("record-error-io")
		$RecordingError.popup_centered.call_deferred()
		return
	replay_active = true
	replay_index = actions
	_replay_show()
	_replay_coach_show()
	_replay_popup()

func _series_drill(filter: String) -> void:
	focus_active = false
	validation_active = false
	validation_open = false
	validation_failed = false
	training_active = true
	app.stop_training()
	if not _training_error(app.start_mistakes_for(filter)):
		_drill_open("mistakes")
		return
	_training_show()
	$TrainingWindow.exclusive = true
	$TrainingWindow.popup_centered.call_deferred()

# Another instance holds the learning history: this window never saves it.
func _show_locked_notice() -> void:
	var notice: Label = $Layout.get_node_or_null("LockedNotice")
	if notice == null:
		notice = Label.new()
		notice.name = "LockedNotice"
		notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		$Layout/PracticeNotice.add_sibling(notice)
	notice.visible = app.learning_locked()
	notice.text = texts.tr_key("godot-learning-locked")

func _show() -> void:
	var view = JSON.parse_string(app.view())
	if not view is Dictionary:
		return
	var focus_owner := get_viewport().gui_get_focus_owner()
	var focus_path := NodePath()
	if focus_owner != null and (%Hand.is_ancestor_of(focus_owner) or %Actions.is_ancestor_of(focus_owner)):
		focus_path = get_path_to(focus_owner)
	flow.observe(view)
	var table_view: Dictionary = flow.shown(view)
	_show_augen(view)
	var comparison_ready := app.comparison() != ""
	%PracticeControls/Compare.visible = comparison_ready
	if comparison_ready and not comparison_shown:
		comparison_shown = true
		_comparison_show.call_deferred()
	%PracticeControls/Compare.text = texts.tr_key("compare-title")
	%PracticeControls/Practice.text = texts.tr_key("practice-restart" if view["practice"] else "record-practice-start")
	%PracticeControls/Practice.tooltip_text = texts.tr_key("record-practice-help")
	%PracticeNotice.visible = view["practice"]
	%PracticeNotice.text = texts.tr_key("practice-isolation")
	_show_locked_notice()
	%PracticeControls/Return.visible = view["practice"]
	%PracticeControls/Return.text = texts.tr_key("practice-return")
	%PracticeControls/HistoryButton.text = texts.tr_key("learning-open")
	%RecordingFiles/SaveRecording.text = texts.tr_key("record-save")
	%RecordingFiles/OpenRecording.text = texts.tr_key("record-open")
	%EnterGame.text = texts.tr_key("godot-entry-open")
	%LearningButtons/Training.text = texts.tr_key("training-open")
	%SettingsButton.text = texts.tr_key("menu-settings")
	%SettingsTitle.text = texts.tr_key("menu-settings")
	%SettingsClose.text = texts.tr_key("godot-settings-close")
	%SeedError.text = texts.tr_key("seed-invalid")
	if drill.visible:
		drill.refresh()
	elif training_active:
		_training_show()
	%RecordingFiles/SaveRecording.disabled = not (view.get("can_next_game", false) or view.get("series_finished", false))
	%ScaleLabel.text = texts.tr_key("godot-display-scale")
	%Scale.accessibility_name = texts.tr_key("godot-display-scale")
	%Scale.tooltip_text = texts.tr_key("godot-display-scale")
	%Language.tooltip_text = texts.tr_key("setting-language")
	%Language.accessibility_name = %Language.tooltip_text
	%Deck.tooltip_text = texts.tr_key("setting-deck")
	%Deck.accessibility_name = %Deck.tooltip_text
	for j in range(DECKS.size()):
		%Deck.set_item_text(j, texts.tr_key("deck-" + DECKS[j]))
	%TrickPause.tooltip_text = texts.tr_key("godot-setting-trick-pause")
	%TrickPause.accessibility_name = %TrickPause.tooltip_text
	for j in range(flow.PAUSES.size()):
		%TrickPause.set_item_text(j, texts.tr_key("godot-trick-pause-click") if flow.PAUSES[j] == 0.0 else texts.tr_key("godot-trick-pause-time", {"seconds": int(flow.PAUSES[j])}))
	%Animations.text = texts.tr_key("godot-setting-animations")
	%KontraRe.text = texts.tr_key("option-kontra-re")
	%OpenDisplay.text = texts.tr_key("option-open-display")
	%OpenDisplay.tooltip_text = texts.tr_key("option-open-display-description")
	for i in range(2):
		var selector = %Opponents.get_child(i)
		selector.tooltip_text = texts.tr_key(["opponent-left", "opponent-right"][i])
		selector.accessibility_name = selector.tooltip_text
		for j in range(LEVELS.size()):
			selector.set_item_text(j, "%s %s" % [selector.tooltip_text, texts.tr_key("level-" + LEVELS[j].to_lower())])
	%Engine.tooltip_text = texts.tr_key("opponent-engine")
	%Engine.accessibility_name = %Engine.tooltip_text
	%CoachLevel.tooltip_text = texts.tr_key("setting-coach-level")
	%CoachLevel.accessibility_name = %CoachLevel.tooltip_text
	for j in range(COACH_LEVELS.size()):
		%CoachLevel.set_item_text(j, texts.tr_key(COACH_LEVEL_KEYS[j]))
	%CoachWarnings.text = texts.tr_key("setting-coach-warnings")
	%CoachWarnings.tooltip_text = texts.tr_key("setting-coach-warnings-description")
	%CoachFocus.tooltip_text = texts.tr_key("setting-coach-focus-description")
	%CoachFocus.accessibility_name = texts.tr_key("setting-coach-focus")
	%CoachFocus.set_item_text(0, texts.tr_key("coach-focus-none"))
	for j in range(CONCEPTS.size()):
		%CoachFocus.set_item_text(j + 1, texts.tr_key(CONCEPT_KEYS[CONCEPTS[j]]))
	%DebriefModel.text = texts.tr_key("setting-debrief-model")
	%DebriefModel.tooltip_text = texts.tr_key("setting-debrief-model-description")
	%Retrieval.text = texts.tr_key("setting-retrieval")
	%RetrievalLevel.tooltip_text = texts.tr_key("setting-retrieval-level")
	%RetrievalLevel.accessibility_name = %RetrievalLevel.tooltip_text
	for j in range(ASSISTANCE.size()):
		%RetrievalLevel.set_item_text(j, texts.tr_key(ASSISTANCE_KEYS[j]))
	%SeriesKind.tooltip_text = texts.tr_key("series-games")
	%SeriesKind.accessibility_name = %SeriesKind.tooltip_text
	%SeriesKind.set_item_text(0, texts.tr_key("series-fixed"))
	%SeriesKind.set_item_text(1, texts.tr_key("series-free"))
	%SeriesGames.suffix = texts.tr_key("series-games")
	%SeriesGames.tooltip_text = texts.tr_key("series-fixed")
	%SeriesGames.accessibility_name = %SeriesGames.tooltip_text
	%Developer.text = texts.tr_key("setting-developer")
	%Developer.tooltip_text = texts.tr_key("setting-developer-description")
	%Seed.tooltip_text = texts.tr_key("seed-description")
	%Seed.accessibility_name = texts.tr_key("series-seed")
	%SeedStatus.visible = developer
	%SeedStatus.text = texts.tr_key("status-seed", {"seed": str(int(view["config"]["seed"]))}) if developer else ""
	%Mode.tooltip_text = texts.tr_key("mode-levels")
	%Mode.accessibility_name = %Mode.tooltip_text
	for j in range(MODES.size()):
		%Mode.set_item_text(j, texts.tr_key(MODE_KEYS[j]))
	%ModeNote.text = _mode_note()
	%ModeNote.visible = %ModeNote.text != ""
	for i in range(2):
		%Opponents.get_child(i).disabled = mode != "Levels"
	%CountingAid.text = texts.tr_key("setting-aid")
	%CountingAid.tooltip_text = texts.tr_key("setting-aid-description")
	%Quiz.text = texts.tr_key("setting-quiz")
	%ShowFigures.text = texts.tr_key("setting-coach-figures")
	%Quiz.tooltip_text = texts.tr_key("setting-quiz-description")
	for j in range(ENGINES.size()):
		%Engine.set_item_text(j, texts.tr_key(ENGINE_KEYS[j]))
	_show_sheet(table_view)
	%EndSeries.text = texts.tr_key("menu-end-series")
	%EndSeries.visible = view["can_end_series"] == true
	_show_table_info(view)
	_show_seats(table_view)
	var holding := _show_assist(view["assist"])
	holding = _show_coach(view) or holding
	_show_coach_text(view)
	# An open Abstich question refuses game actions until the learner returns.
	holding = _show_dialogue(view, holding) or holding
	holding = holding or flow.held()
	%OpenCards.text = _open_cards(view["open_cards"])
	%OpenCards.visible = view["open_cards"] != null
	_show_header(table_view)
	_clear(%Hand)
	for card in view["hand"]:
		var node := _card_node(int(card), _card(int(card)))
		node.disabled = true
		node.add_child(_card_shadow())
		%Hand.add_child(node)
	_fill_trick(%Trick, table_view["current_trick"], func(card: int, label: String) -> Control:
		var node := _card_node(card, label)
		node.disabled = true
		return node)
	%Trick.visible = str(table_view["phase"]) == "Spiel"
	if flow.held():
		_name_trick_cards()
	_show_piles(table_view)
	_show_skat(table_view)
	_show_result(table_view)
	# After the game the result shows the Skat; no second copy under the hand.
	_faces(%Hand, "OwnSkat", view["own_skat"] if view["own_skat"] is Array and table_view.get("end_skat") == null else [])
	%Status.text = texts.tr_key("status-waiting", {"player": texts.tr_key(["player-human", "player-left", "player-right"][int(view["acting"])])}) if view["opponent_to_move"] and view["acting"] != null else ""
	# While a trick is under way the status line keeps its place, so the hand
	# does not move between turns.
	var trick_on := str(table_view["phase"]) == "Spiel"
	if flow.held():
		var last: Dictionary = view["last_trick"]
		%Status.text = texts.tr_key("godot-trick-last-shown" if flow.peek else "godot-trick-taken",
			{"who": "you" if int(last["winner"]) == 0 else "other", "player": _player(int(last["winner"]))})
	%Status.autowrap_mode = TextServer.AUTOWRAP_OFF if trick_on else TextServer.AUTOWRAP_WORD_SMART
	%Status.clip_text = trick_on
	%Status.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER if trick_on else HORIZONTAL_ALIGNMENT_LEFT
	_clear(%Actions)
	if not view["opponent_to_move"] and not holding:
		var discards := {}
		for action in view["legal_actions"]:
			if action is Dictionary and action.has("Discard"):
				discards[int(action["Discard"])] = action
		_show_discard(discards, %Actions, %Hand, discard_selection, func(action): _act({"Act": action}))
		var announcements: Array = []
		for action in view["legal_actions"]:
			if action is Dictionary and action.has("Announce"):
				announcements.append(action)
		_show_announcements(announcements, view["hand_game"], %Actions, func(action): _act({"Act": action}))
		for action in view["legal_actions"]:
			if action is Dictionary and (action.has("Discard") or action.has("Announce")):
				continue
			if action is Dictionary and action.has("Play"):
				# A card is played by selecting it; no text button (#726).
				var card := %Hand.get_node_or_null("Card%d" % int(action["Play"]))
				if card != null:
					card.disabled = false
					card.pressed.connect(_act.bind({"Act": action}))
				continue
			_add_button(_label(action, int(view["bid"]), view["hand_game"]), {"Act": action})
		if view["can_next_game"]:
			_add_button(texts.tr_key("button-next-game"), "NextGame")
		elif view["legal_actions"].is_empty():
			%Status.text = texts.tr_key("series-finished", {"games": int(view["game_number"])}) if view["series_finished"] else ""

	if not focus_path.is_empty():
		var replacement := get_node_or_null(focus_path) as Control
		if replacement != null and replacement.is_visible_in_tree() and replacement.focus_mode != Control.FOCUS_NONE:
			# A held trick keeps the keyboard's place for afterwards.
			if not replacement is BaseButton or not replacement.disabled or flow.held():
				replacement.grab_focus.call_deferred()

	_mark_legal(view, holding)
	if not flow.held():
		_mark_recommended(_recommended_cards(view))
	%Status.visible = %Status.text != "" or trick_on
	_fit()
	flow.launch()

# Contract header (#726): during play the game with its announcements, the
# declarer, the bid and "Stich n/10"; during bidding the current bid and who
# holds or says it.
func _show_header(view: Dictionary, label: Label = %ContractHeader) -> void:
	var parts: Array[String] = []
	var phase := str(view["phase"])
	if phase == "Reizen":
		parts.append(texts.tr_key("phase-reizen"))
		var last: Variant = null
		for entry in view["bidding"]:
			if not (entry[1] is String):
				last = entry
		if last == null:
			parts.append(texts.tr_key("header-no-bid"))
		else:
			parts.append(texts.tr_key("status-bid", {"value": int(view["bid"])}))
			parts.append("%s: %s" % [_player(int(last[0])), _call_text(last[1])])
		if view["acting"] != null:
			parts.append(texts.tr_key("status-turn", {"player": _player(int(view["acting"]))}))
	else:
		if view["contract"] is Dictionary:
			var contract: Dictionary = view["contract"]
			parts.append(" · ".join(_contract_parts(contract["game"], contract["hand"] == true, contract)))
		else:
			parts.append(texts.tr_key("phase-" + phase.to_lower()))
		if view["declarer"] != null:
			parts.append(texts.tr_key("status-declarer", {"player": _player(int(view["declarer"]))}))
			parts.append(texts.tr_key("status-bid", {"value": int(view["bid"])}))
		if phase == "Spiel":
			parts.append(texts.tr_key("header-trick", {"number": mini(int(view["tricks_played"]) + 1, 10)}))
	label.text = " · ".join(parts)

# Legal own cards are highlighted by a frame, illegal ones dimmed, while the
# human has to play a card; the accessibility text carries the state.
func _mark_legal(view: Dictionary, holding: bool, box: Control = %Hand) -> void:
	var legal := {}
	var playing := false
	for action in view["legal_actions"]:
		if action is Dictionary and action.has("Play"):
			legal[int(action["Play"])] = true
			playing = true
	playing = playing and not holding and not view["opponent_to_move"]
	for node in box.get_children():
		if not node is TextureButton:
			continue
		var card := int(node.name.trim_prefix("Card"))
		var old := node.get_node_or_null("LegalFrame")
		if old != null:
			node.remove_child(old)
			old.queue_free()
		node.modulate = Color.WHITE
		node.set_meta("legal", "")
		var label := _card(card)
		if playing:
			var ok := legal.has(card)
			node.set_meta("legal", "legal" if ok else "illegal")
			label += ", " + texts.tr_key("card-legal" if ok else "card-illegal")
			if ok:
				var frame := Panel.new()
				frame.name = "LegalFrame"
				var style := StyleBoxFlat.new()
				style.bg_color = Color(0, 0, 0, 0)
				style.border_color = Color(1.0, 0.8, 0.2)
				style.set_border_width_all(3)
				style.set_corner_radius_all(6)
				frame.add_theme_stylebox_override("panel", style)
				frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
				frame.set_anchors_preset(Control.PRESET_FULL_RECT)
				node.add_child(frame)
			else:
				node.modulate = Color(1, 1, 1, 0.4)
		node.accessibility_name = label
		node.tooltip_text = label

# The cards the coach panel recommends right now (#755): the requested card
# (#720), the Null card and the two cards of the discard advice. Read from the
# same view the panel words, so a played card takes its highlight with it.
func _recommended_cards(view: Dictionary) -> Array[int]:
	var cards: Array[int] = []
	var lead = view["coach"].get("lead")
	if lead is Dictionary and lead.get("Ready") is Dictionary:
		cards.append(int(lead["Ready"]["Recommended"]["card"]))
	var plan = view["coach"].get("plan")
	if plan is Dictionary and plan.get("Ready") is Dictionary and plan["Ready"]["plan"]["first"] != null \
			and not cards.has(int(plan["Ready"]["plan"]["first"])):
		cards.append(int(plan["Ready"]["plan"]["first"]))
	var advice = view["coach"]["advice"]
	if advice is Dictionary and not advice.has("Unavailable"):
		var hints: Dictionary = advice.values()[0]
		if hints.get("null_advice") is Dictionary:
			# No card stands out when the advice says it does not matter.
			if not _null_equal(hints["null_advice"]):
				cards.append(int(hints["null_advice"]["card"]))
		elif hints.get("discard_advice") is Dictionary:
			cards.append_array(_mask_indices(int(hints["discard_advice"]["best"]["cards"])))
	return cards

# A wide frame around the recommended card, which also stands higher in the fan.
func _mark_recommended(recommended: Array[int], box: Control = %Hand) -> void:
	for node in box.get_children():
		if not node is TextureButton or node.is_queued_for_deletion():
			continue
		var card := int(node.name.trim_prefix("Card"))
		if not recommended.has(card):
			continue
		var frame := Panel.new()
		frame.name = "RecommendFrame"
		var style := StyleBoxFlat.new()
		style.bg_color = Color(0, 0, 0, 0)
		style.border_color = RECOMMEND_COLOR
		style.set_border_width_all(5)
		style.set_corner_radius_all(8)
		style.set_expand_margin_all(3)
		frame.add_theme_stylebox_override("panel", style)
		frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
		frame.set_anchors_preset(Control.PRESET_FULL_RECT)
		node.add_child(frame)
		node.set_meta("recommended", true)
		var label := "%s, %s" % [node.accessibility_name, texts.tr_key("card-recommended")]
		node.accessibility_name = label
		node.tooltip_text = label

func _coach_panel_style() -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.13, 0.15, 0.15)
	style.border_color = Color(1, 1, 1, 0.18)
	style.set_border_width_all(1)
	style.set_corner_radius_all(8)
	style.set_content_margin_all(6)
	return style

# D-72 layout. Settings replace the table while open, so nothing behind them
# takes focus or clicks.
func _settings_show(open: bool) -> void:
	_augen_up()
	%SeedError.hide()
	%Settings.visible = open
	$Layout.visible = not open
	(%SettingsClose if open else %SettingsButton).grab_focus.call_deferred()

# Touch, density and the camera cutout (Android only, see mobile.gd).
func _mobile_setup() -> void:
	get_window().theme = Mobile.touch_theme()
	touch_bar = preload("res://touch_bar.gd").new()
	touch_bar.setup(self)
	# The whole training page scrolls, not only its text.
	var scroll := Mobile.scroll_page(training_content)
	scroll.name = "Page"
	training_content.get_node("Scroll").vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	$Replay/Content/CoachScroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	%SettingsScroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	for choice in %SettingsScroll.find_children("*", "Button", true, false):
		if choice is OptionButton:
			choice.fit_to_longest_item = false
			choice.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
			choice.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		else:
			choice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	$History/Body/Scroll.custom_minimum_size = Vector2(0, 200)
	Mobile.own_folder($RecordingFile)
	get_tree().node_added.connect(_added)
	for node in find_children("*", "Node", true, false):
		_added(node)
	for window in [$RecordingFile, $Replay, $Comparison, $TrainingWindow]:
		window.about_to_popup.connect(_fill_screen.bind(window), CONNECT_DEFERRED)
	get_window().size_changed.connect(_mobile_resized)
	_mobile_resized.call_deferred()

func _added(node: Node) -> void:
	if node is AcceptDialog and not node is FileDialog and node != $History:
		node.dialog_autowrap = true
		node.about_to_popup.connect(_fit_dialog.bind(node), CONNECT_DEFERRED)
	elif node is Control:
		if node is SpinBox and node.min_value >= 0:
			node.get_line_edit().virtual_keyboard_type = LineEdit.KEYBOARD_TYPE_NUMBER
		if node is OptionButton:
			# Opening on the release leaves a drag over the list to the scrolling.
			node.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
		_let_scroll.call_deferred(node)

func _let_scroll(node: Variant) -> void:
	if is_instance_valid(node):
		Mobile.let_scroll(node)

func _mobile_resized() -> void:
	var inset: Vector4 = Mobile.insets(get_window().content_scale_factor)
	offset_left = inset.x
	offset_top = inset.y
	offset_right = -inset.z
	offset_bottom = -inset.w
	for window in get_window().get_embedded_subwindows():
		if window is Popup:
			window.hide()
		elif window == $History:
			$History._fit()
		elif window is AcceptDialog and not window is FileDialog:
			_fit_dialog(window)
		else:
			_fill_screen(window)

# Questions wrap inside the window.
func _fit_dialog(dialog: AcceptDialog) -> void:
	dialog.size = Vector2i(mini(480, int(size.x) - 32), 0)
	dialog.move_to_center()

# Dialogs made for a desktop window take the whole screen.
func _fill_screen(window: Window) -> void:
	$Replay/Content.vertical = _rows()
	if window == $RecordingFile:
		window.title = texts.tr_key("record-save" if window.file_mode == FileDialog.FILE_MODE_SAVE_FILE else "record-open")
		window.cancel_button_text = texts.tr_key("learning-close")
		if window.file_mode == FileDialog.FILE_MODE_OPEN_FILE:
			# Godot preselects the first file, and a tap on it would then change nothing.
			window.deselect_all()
	var title := window.get_theme_constant("title_height")
	window.position = Vector2i(int(offset_left), int(offset_top) + title)
	window.size = Vector2i(size) - Vector2i(0, title + int(keyboard))

# The on-screen keyboard covers the lower part of the screen: pages and dialogs
# end above it and scroll to the field that is being edited.
func _fit_keyboard() -> void:
	var height := Mobile.keyboard_height(get_window().content_scale_factor)
	if height > 0.0:
		height = maxf(height + offset_bottom, 0.0)
	if is_equal_approx(height, keyboard):
		return
	keyboard = height
	for page in [%Settings, %Entry]:
		page.offset_bottom = -keyboard
	for window in [$RecordingFile, $TrainingWindow]:
		if window.visible:
			_fill_screen(window)
	_show_edited.call_deferred()

func _show_edited() -> void:
	# Only the laid-out page knows how far to scroll.
	for frame in range(2):
		await get_tree().process_frame
	for window in [get_window(), $RecordingFile, $TrainingWindow]:
		var field: Control = window.gui_get_focus_owner()
		var parent: Node = field
		while parent != null and not parent is ScrollContainer:
			parent = parent.get_parent()
		if parent != null:
			parent.ensure_control_visible(field)

# The back key closes what lies on top; on the bare table it leaves the app.
func _go_back() -> void:
	var open := get_window().get_embedded_subwindows().filter(func(window): return window.visible)
	if not open.is_empty():
		var top: Window = open[-1]
		if top is AcceptDialog:
			top.canceled.emit()
			top.hide()
		elif top is Popup:
			top.hide()
		else:
			top.close_requested.emit()
	elif drill.visible:
		_training_close()
	elif %Settings.visible:
		_settings_show(false)
	elif %Entry.visible:
		%Entry.close()
	else:
		get_tree().quit()

func _unhandled_input(event: InputEvent) -> void:
	if %Settings.visible and event.is_action_pressed("ui_cancel"):
		_settings_show(false)
		get_viewport().set_input_as_handled()

# A minimum height can rise and fall within one frame, for instance while a line
# wraps during a resize. Godot then signals no change and the layout would keep
# the larger size, its columns leaving the window (as #879 on the felt).
func _fit_layout() -> void:
	var layout: Control = $Layout
	var room := (size - Vector2(16, 16)).max(layout.get_combined_minimum_size())
	if absf(layout.size.x - room.x) > 0.5 or absf(layout.size.y - room.y) > 0.5:
		layout.set_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)

# Upright windows with the height for it: coach, game and game stats lie in rows
# one below the other instead of in columns.
func _rows() -> bool:
	return size.x < COMPACT_WIDTH and size.y >= 700 and size.y >= size.x * 1.15

# Narrow windows that are not upright: everything below the table in one list.
func _phone() -> bool:
	return size.x < PHONE_WIDTH and not _rows()

# Column widths follow the window; the table inside the centre column scales
# its cards by the window height and by the width left for the felt. Below
# PHONE_WIDTH the coach and side columns move under the table.
func _fit() -> void:
	if touch_bar != null:
		touch_bar.fit()
	var compact := size.x < COMPACT_WIDTH
	var phone := _phone()
	var rows := _rows()
	var narrow := size.x < NARROW_WIDTH and not rows
	var coach_width := _coach_width()
	var side_width := clampf(size.x * 0.22, 180, 250) if compact else 320.0
	%CoachPanel.custom_minimum_size = Vector2(0.0 if phone or rows else coach_width, 0.0)
	%SideColumn.custom_minimum_size = Vector2(0.0 if (phone or narrow or rows) else side_width, 0.0)
	%Columns.coach_height = _coach_height()
	%Columns.side_height = size.y * 0.3
	%Columns.vertical = rows
	# Side by side where a row is wide enough for all three sections.
	%SideItems.vertical = not (rows and size.x >= NARROW_WIDTH)
	for section in %SideItems.get_children():
		section.size_flags_horizontal = Control.SIZE_FILL if %SideItems.vertical else Control.SIZE_EXPAND_FILL
		section.size_flags_vertical = Control.SIZE_FILL if %SideItems.vertical else Control.SIZE_SHRINK_BEGIN
	_stack_columns(phone, narrow)
	var tall := size.y >= 800
	var medium := size.y >= 600
	var small := size.y < 600
	var table_width: float = (size.x - 16.0) if phone or rows else (size.x - 16 - coach_width - 4 - (0.0 if narrow else side_width + 4))
	_fit_table(self, table_width)
	# At the smallest logical width the text alternatives for playing cards
	# otherwise occupy several rows below the window. Their physical font is
	# still at least 15 px at the offered 150% display scale.
	_fit_actions(%Actions)
	%ContractHeader.add_theme_font_size_override("font_size", _header_font())
	_place_result(tall, medium)
	# Short windows: cards left after the game make room for the result.
	%Hand.visible = not (%Result.visible and small)
	_size_cards(%LastTrick.get_children(), _last_trick_card())
	var skat := %HandArea.get_node_or_null("OwnSkat")
	if skat != null:
		skat.alignment = FlowContainer.ALIGNMENT_CENTER
		_size_cards(skat.get_children(), 36.0 if compact else 56.0)
	_wrap(%CoachItems)
	# The status lines keep their natural height; only tiny windows and phones
	# squeeze them into a short scrolled strip.
	var info_font := _info_font()
	for label in [%GameStatus, %CoachBasis, %ModeNote, %OpenCards, %Series]:
		label.add_theme_font_size_override("font_size", info_font)
	%CoachTitle.add_theme_font_size_override("font_size", info_font + 2)
	# Short windows: the panel's frame and header take no room from its content.
	var short_window := size.y < 600
	var frame: StyleBoxFlat = %CoachPanel.get_theme_stylebox("panel")
	frame.content_margin_top = 2.0 if short_window else 6.0
	frame.content_margin_bottom = frame.content_margin_top
	for box in [%CoachPanel.get_node("Body"), %CoachItems, %DebriefPractice]:
		if short_window:
			box.add_theme_constant_override("separation", 1)
		else:
			box.remove_theme_constant_override("separation")
	_fit_centre()

func _last_trick_card() -> float:
	return 48.0 if size.x < COMPACT_WIDTH else 72.0

# Small text keeps 15 pixels of the screen (mobile: of the system's own scale).
func _least_font() -> int:
	return ceili(15.0 / (display_scale if mobile else get_window().content_scale_factor))

# The buttons under the hand, of the game or of a drill.
func _fit_actions(box: Control) -> void:
	var phone := _phone()
	for button in box.get_children():
		if button is Button:
			if size.x < 700 and not phone and not _rows():
				button.add_theme_font_size_override("font_size", 10)
			elif size.y < 600 and not phone:
				button.add_theme_font_size_override("font_size", _least_font())
			else:
				button.remove_theme_font_size_override("font_size")

# Wide windows give the coach the room to say a whole answer (#830).
func _coach_width() -> float:
	return clampf(size.x * 0.28, 220, 320) if size.x < COMPACT_WIDTH else clampf(size.x * 0.28, 340.0, 460.0)

# Least height of the coach where it is a row (see _rows).
func _coach_height() -> float:
	return clampf(size.y * 0.15, 120.0, 220.0)

func _info_font() -> int:
	return 13 if size.y < 700 else (14 if size.y < 800 else 16)

# Font size of the contract line over the table.
func _header_font() -> int:
	if _rows():
		return 15 if size.x < NARROW_WIDTH else 18
	return 11 if size.x < 700 else (12 if size.x < 900 else (16 if size.x < 1000 else 18))

# Card sizes and text of the table in `at` (the game or a drill, #870): by
# window height, limited by the felt width.
func _fit_table(at: Node, table_width: float) -> void:
	var phone := _phone()
	var tall := size.y >= 800
	var medium := size.y >= 600
	var small := size.y < 600
	var upright_phone := _rows() and size.x < PHONE_WIDTH
	var lean := small or phone or upright_phone   # no card backs of the opponents on small windows
	var tiny := size.y < 480 and not phone   # and no portraits or Skat
	var short_phone := upright_phone and size.y < 900   # no Skat beside a trick, no own plate
	var cast: Control = at.get_node("%Cast")
	var hand: Control = at.get_node("%Hand")
	var trick: Control = at.get_node("%Trick")
	var felt: Control = at.get_node("%Felt")
	var felt_table: Control = at.get_node("%Table")
	var seat_rows: Control = at.get_node("%SeatRows")
	cast.visible = not tiny
	# After the game the result shows the Skat face up instead.
	at.get_node("%Skat").visible = not (at.get_node("%Result").visible or small or ((phone or short_phone) and trick.visible))
	felt.margin = 6.0 if tiny else (10.0 if (phone or small) else 14.0)
	felt.rim = 7.0 if tiny else (10.0 if (phone or small) else 14.0)
	felt_table.inset = felt.felt_inset() + (0.0 if tiny else (2.0 if small else (4.0 if not tall else 8.0)))
	var felt_width := maxf(table_width - 2.0 * felt_table.inset, 100.0)
	var hand_card := 80.0 if tall else (56.0 if medium else (44.0 if size.y >= 480 else 36.0))
	hand_card = clampf(minf(hand_card, felt_width / 4.3), 34.0, 80.0)
	var trick_card := 72.0 if tall else (54.0 if medium else (40.0 if size.y >= 480 else 32.0))
	# Room for both opponents beside the trick, if the felt allows a card of at least 38.
	var seat_need := 100.0 if lean else (28.0 * (1.0 if tall else 0.85) * 5.5)
	var beside_card := (felt_width - 2.0 * seat_need - 16.0) / 2.5
	if beside_card >= 32.0:
		trick_card = minf(trick_card, beside_card)
	if phone:
		trick_card = 36.0
		hand_card = minf(hand_card, 44.0)
	elif upright_phone:
		trick_card = clampf(size.y * 0.048, 40.0, 52.0)
		hand_card = clampf(size.y * 0.06, 50.0, 66.0)
	elif _rows():
		# The whole width belongs to the hand: cards as wide as a finger needs.
		# Short windows take them smaller, so that the rows still fit.
		hand_card = minf(clampf(felt_width / 7.7, 80.0, 94.0), size.y * 0.076)
		trick_card = minf(84.0, size.y * 0.066)
	trick_card = clampf(minf(trick_card, felt_width / 3.2), 30.0, 84.0 if _rows() else 72.0)
	_size_cards(hand.get_children(), hand_card)
	_place_trick(trick, trick_card)
	_place_trick_names(trick_card, maxi(13, _least_font()), trick)
	_place_skat(trick_card * (0.5 if upright_phone else 0.62), at)
	var portrait := 30.0 if phone else 40.0 if upright_phone else (56.0 if tall else (44.0 if medium else 32.0))
	for picture in cast.find_children("*", "TextureRect", true, false):
		if picture is TextureRect:
			picture.custom_minimum_size = Vector2.ONE * portrait
	# Plate text stays at least 15 physical pixels at every display scale.
	var plate_font := maxi(14 if phone else (15 if tall else (14 if medium else 12)), _least_font())
	for line in seat_rows.find_children("Line", "Label", true, false):
		line.add_theme_font_size_override("font_size", plate_font)
	for name_label in cast.find_children("*", "Label", true, false):
		name_label.add_theme_font_size_override("font_size", plate_font + (0 if phone else 1))
	# Small windows leave out the own name plate; the header names declarer and bid.
	for row in seat_rows.get_children().slice(0, 1):
		row.visible = not (small or short_phone or (mobile and phone))
	for strip in seat_rows.find_children("Cards", "HBoxContainer", true, false):
		strip.visible = not lean
		var open: bool = strip.get_meta("open")
		var back_width := (40.0 if open else 28.0) * (1.0 if tall else (0.85 if medium else 0.7))
		for picture in strip.get_children():
			picture.custom_minimum_size = Vector2(back_width, back_width * 1.5)
		strip.add_theme_constant_override("separation", -int(back_width * (0.55 if open else 0.5)))
		strip.custom_minimum_size.y = back_width * 1.5   # an empty hand keeps the plate's height
	_size_piles((22.0 if mobile or upright_phone else 12.0) if lean else (28.0 if tall else 22.0), plate_font, at)
	# The last card gone, the hand's place stays until the trick is taken.
	hand.reserve = Vector2(hand_card, hand_card * 1.5) if trick.visible else Vector2.ZERO
	hand.update_minimum_size()
	at.get_node("%HandArea").add_theme_constant_override("separation", 0 if lean else 4)
	felt_table.update_minimum_size()
	felt_table.queue_sort()

# The lines above the table keep their natural height. Tiny windows and phones
# squeeze them into a short scrolled strip; the summary of a finished series
# (#745, #796) scrolls in the room the table leaves, so it never pushes the
# toolbar off the window.
func _fit_centre() -> void:
	var phone := _phone()
	var tiny := size.y < 480 and not phone
	var summary: bool = %Series.visible
	%CentreScroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO if tiny or phone or summary else ScrollContainer.SCROLL_MODE_DISABLED
	%CentreScroll.size_flags_vertical = Control.SIZE_EXPAND_FILL if summary else Control.SIZE_FILL
	%CentreScroll.custom_minimum_size.y = 24.0 if tiny else (30.0 if phone else (120.0 if summary else 0.0))

# Phones: coach and side sections below the table in one scrolled list.
func _stack_columns(phone: bool, narrow: bool) -> void:
	var lower: ScrollContainer = $Layout.get_node_or_null("Lower")
	if lower == null:
		lower = ScrollContainer.new()
		lower.name = "Lower"
		lower.size_flags_vertical = Control.SIZE_EXPAND_FILL
		lower.size_flags_stretch_ratio = 0.6
		lower.custom_minimum_size.y = 64.0
		lower.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		var stack := VBoxContainer.new()
		stack.name = "Stack"
		stack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lower.add_child(stack)
		$Layout.add_child(lower)
	lower.visible = phone
	var stack: VBoxContainer = lower.get_node("Stack")
	var coach: PanelContainer = %CoachPanel
	var coach_scroll: ScrollContainer = %CoachColumn
	var side: ScrollContainer = %SideColumn
	if phone and coach.get_parent() != stack:
		coach.reparent(stack, false)
		side.reparent(stack, false)
		for column in [coach_scroll, side]:
			column.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		for column in [coach, side]:
			column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		%Columns.size_flags_stretch_ratio = 1.4
	elif not phone:
		if coach.get_parent() != %Columns:
			coach.reparent(%Columns, false)
			%Columns.move_child(coach, 0)
			coach_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
			coach.size_flags_horizontal = Control.SIZE_FILL
			%Columns.size_flags_stretch_ratio = 1.0
		# Narrow windows: the side sections follow the coach inside its column.
		var home: Node = %CoachItems if narrow else %Columns
		if side.get_parent() != home:
			side.reparent(home, false)
			side.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED if narrow else ScrollContainer.SCROLL_MODE_AUTO
			side.size_flags_horizontal = Control.SIZE_EXPAND_FILL if narrow else Control.SIZE_FILL

# The Skat: two cards face down in the middle at the top of the felt; empty
# outlines while the declarer holds it in hand.
func _place_skat(width: float, at: Node) -> void:
	var box: Control = at.get_node("%Skat")
	var gap := maxf(width * 0.12, 3.0)
	box.custom_minimum_size = Vector2(width * 2.0 + gap, width * 1.5)
	var x := 0.0
	for node in box.get_children():
		node.position = Vector2(x, 0)
		node.size = Vector2(width, width * 1.5)
		x += width + gap

func _show_skat(view: Dictionary, at: Node = self) -> void:
	var box: Control = at.get_node("%Skat")
	_clear(box)
	var held := str(view["phase"]) == "Druecken"
	for i in range(2):
		if held:
			var slot := Panel.new()
			slot.name = "SkatSlot%d" % i
			slot.add_theme_stylebox_override("panel", _slot_style())
			slot.mouse_filter = Control.MOUSE_FILTER_IGNORE
			box.add_child(slot)
		else:
			var back := TextureRect.new()
			back.name = "SkatBack%d" % i
			back.texture = _back()
			back.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			back.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			back.mouse_filter = Control.MOUSE_FILTER_IGNORE
			back.add_child(_card_shadow())
			box.add_child(back)

# The end of a game on the felt (#813): who won, the Augen, how the value was
# counted, what is written down and the two Skat cards, face up. Every figure
# comes from the core's result in skat-app's view; this only words it.
func _show_result(view: Dictionary) -> void:
	var box: PanelContainer = %Result
	var skat: Variant = view.get("end_skat")
	box.visible = skat is Array
	if not box.visible:
		return
	var key := texts.language + str(view["game_number"]) + str(view["practice"]) + JSON.stringify([view["result"], skat, cast_keys, deck])
	if box.get_meta("key", "") == key:
		return
	box.set_meta("key", key)
	_clear(box)
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.02, 0.07, 0.05, 0.82)
	style.border_color = Color(0.93, 0.8, 0.45)
	style.set_border_width_all(2)
	style.set_corner_radius_all(12)
	style.set_content_margin_all(8)
	box.add_theme_stylebox_override("panel", style)
	var column := VBoxContainer.new()
	column.name = "Column"
	column.add_theme_constant_override("separation", 2)
	box.add_child(column)
	var result: Variant = view["result"]
	var won: bool = result is Dictionary and result["result"]["won"]
	var title := texts.tr_key("result-eingepasst-title")
	if result is Dictionary:
		var declarer := int(result["declarer"])
		title = texts.tr_key("result-won" if won else "result-lost",
			{"who": "you" if declarer == 0 else "other", "player": _player(declarer)})
	var head := _result_label(column, "Title", title)
	head.add_theme_color_override("font_color",
		Color(0.98, 0.86, 0.46) if won else (Color(1.0, 0.66, 0.58) if result is Dictionary else Color(0.97, 0.95, 0.88)))
	var body := HBoxContainer.new()
	body.name = "Body"
	body.add_theme_constant_override("separation", 10)
	var lines := VBoxContainer.new()
	lines.name = "Lines"
	lines.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lines.add_theme_constant_override("separation", 1)
	var texts_by_name: Array = _result_lines(view) if result is Dictionary else [["Passed", texts.tr_key("result-eingepasst")]]
	for line in texts_by_name:
		_result_label(lines, line[0], line[1])
	body.add_child(lines)
	var side := VBoxContainer.new()
	side.name = "Skat"
	side.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_result_label(side, "SkatTitle", "Skat").horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var cards := HBoxContainer.new()
	cards.name = "Cards"
	cards.alignment = BoxContainer.ALIGNMENT_CENTER
	for card in skat:
		var picture := TextureRect.new()
		picture.name = "Card%d" % int(card)
		picture.texture = _face(int(card))
		picture.tooltip_text = _card(int(card))
		picture.accessibility_name = picture.tooltip_text
		picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		picture.add_child(_card_shadow())
		cards.add_child(picture)
	side.add_child(cards)
	body.add_child(side)
	column.add_child(body)

func _result_label(box: Node, node_name: String, text: String) -> Label:
	var label := Label.new()
	label.name = node_name
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_on_felt(label, true)
	box.add_child(label)
	return label

func _signed(value: int) -> String:
	return ("+" if value > 0 else ("−" if value < 0 else "")) + str(absi(value))

# [node name, text] per line below the headline.
func _result_lines(view: Dictionary) -> Array:
	var result: Dictionary = view["result"]
	var settled: Dictionary = result["result"]
	var outcome: Dictionary = settled["outcome"]
	var contract: Dictionary = outcome["contract"]
	var game := " · ".join(_contract_parts(contract["game"], contract["hand"], contract))
	var lines := [["Game", texts.tr_key("result-game", {"game": game})]]
	var calculation: Variant = result["calculation"]
	if calculation is Dictionary:
		lines.append(["Augen", texts.tr_key("result-augen", {"declarer": int(outcome["declarer_augen"]), "defenders": int(result["defender_augen"])})])
		var spitzen: Dictionary = calculation["spitzen"]
		var steps: Array[String] = [texts.tr_key("result-spitzen-mit" if spitzen["mit"] else "result-spitzen-ohne", {"count": int(spitzen["count"])})]
		for step in calculation["steps"]:
			steps.append("%s %d" % [texts.tr_key("result-level-" + str(step[0]).to_snake_case().replace("_", "-")), int(step[1])])
		lines.append(["Value", texts.tr_key("result-calculation", {"steps": ", ".join(steps),
			"base": int(calculation["base"]), "value": int(settled["game_value"])})])
	else:
		lines.append(["Augen", texts.tr_key("result-tricks", {"count": int(outcome["declarer_tricks"])})])
		lines.append(["Value", texts.tr_key("result-null-value", {"value": int(settled["game_value"])})])
	if settled["ueberreizt"]:
		lines.append(["Overbid", texts.tr_key("result-ueberreizt", {"bid": int(outcome["bid"]),
			"counted": int(settled["game_value"]), "value": int(settled["scored_value"])})])
	var factor := int(result["kontra_factor"])
	if factor > 1:
		lines.append(["Kontra", texts.tr_key("result-re" if factor == 4 else "result-kontra")])
	# The written points: twice the value for a loss, times Kontra or Re.
	var formula: Array[String] = [str(int(settled["scored_value"]))]
	if not settled["won"]:
		formula.push_front("2")
	if factor > 1:
		formula.append(str(factor))
	var score_key := "result-score-lost" if not settled["won"] else ("result-score-counted" if factor > 1 else "result-score")
	lines.append(["Score", texts.tr_key(score_key, {"score": _signed(int(settled["score"])), "formula": " × ".join(formula)})])
	if view["practice"]:
		lines.append(["Practice", texts.tr_key("practice-not-scored")])
	else:
		var points: Array[String] = []
		for player in range(3):
			points.append("%s %s" % [_player(player), _signed(int(result["points"][player]))])
		lines.append(["Points", texts.tr_key("result-points", {"points": " · ".join(points)})])
	return lines

# Text and Skat cards of the result by window size; at least 15 px on screen.
func _place_result(tall: bool, medium: bool) -> void:
	# Small upright phones: narrow lines wrap, and the table has no height to spare.
	if _rows() and size.x < PHONE_WIDTH and size.y < 900:
		tall = false
	var font := maxi(16 if tall else (14 if medium else 11), _least_font())
	for label in %Result.find_children("*", "Label", true, false):
		label.add_theme_font_size_override("font_size", font + ((6 if medium else 4) if label.name == "Title" else 0))
	for picture in %Result.find_children("Card*", "TextureRect", true, false):
		var width := 52.0 if tall else (40.0 if medium else 32.0)
		picture.custom_minimum_size = Vector2(width, width * 1.5)

# Faint outline of a card place on the felt (empty trick places, held Skat).
func _slot_style() -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0, 0, 0, 0.14)
	style.border_color = Color(1, 1, 1, 0.22)
	style.set_border_width_all(1)
	style.set_corner_radius_all(6)
	return style

# Long coach texts and answers wrap inside the fixed column width. Rows
# (HBox/flow) keep their natural width; the column scrolls sideways if needed.
func _wrap(box: Node) -> void:
	for child in box.get_children():
		if box is VBoxContainer and (child is Label or child is Button):
			child.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_wrap(child)

func _size_cards(cards: Array, width: float) -> void:
	for card in cards:
		if card is TextureButton:
			card.ignore_texture_size = true
			card.stretch_mode = TextureButton.STRETCH_KEEP_ASPECT_CENTERED
		else:
			card.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			card.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		card.custom_minimum_size = Vector2(width, width * 1.5)

# Current trick as a triangle (D-72): each card towards the seat that played it,
# empty slots for the others, later cards on top (child order = play order).
# `played` is [{player, card}] in play order; `face` builds one card control.
func _fill_trick(box: Control, played: Array, face: Callable) -> void:
	_clear(box)
	var empty := [0, 1, 2]
	for entry in played:
		empty.erase(int(entry["player"]))
	for player in empty:
		var slot := Panel.new()
		slot.add_theme_stylebox_override("panel", _slot_style())
		slot.mouse_filter = Control.MOUSE_FILTER_IGNORE
		slot.name = "Empty%d" % player
		slot.tooltip_text = _player(player)
		slot.set_meta("player", player)
		box.add_child(slot)
	for entry in played:
		var player := int(entry["player"])
		var node: Control = face.call(int(entry["card"]), "%s: %s" % [_player(player), _card(int(entry["card"]))])
		node.set_meta("player", player)
		node.add_child(_card_shadow())
		box.add_child(node)

func _place_trick(box: Control, width: float) -> void:
	box.custom_minimum_size = (TRICK_SIZE * width).ceil()
	var slots: Array = box.get_children().filter(func(n): return not n.is_queued_for_deletion())
	_size_cards(slots.filter(func(n): return not n is Panel), width)
	for node in slots:
		node.position = TRICK_SLOTS[node.get_meta("player")] * width
		node.size = Vector2(width, width * 1.5)

# Who played each card of a finished trick, written at the card's foot. Placed
# by _place_trick_names once the card size and font are known.
func _name_trick_cards(box: Control = %Trick) -> void:
	for node in box.get_children():
		if node is Panel or node.is_queued_for_deletion():
			continue
		var who := Label.new()
		who.name = "Who"
		who.text = _player(int(node.get_meta("player")))
		who.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		who.mouse_filter = Control.MOUSE_FILTER_IGNORE
		who.z_index = 1   # above the card played over this one
		var plate := StyleBoxFlat.new()
		plate.bg_color = Color(0, 0, 0, 0.78)
		plate.set_content_margin_all(0)
		plate.content_margin_left = 3
		plate.content_margin_right = 3
		who.add_theme_stylebox_override("normal", plate)
		who.add_theme_color_override("font_color", Color(0.97, 0.95, 0.88))
		node.add_child(who)

# Names are never cut: the side cards' names reach outwards, clear of the own
# card between them, the own name is centred.
func _place_trick_names(card_width: float, font: int, box: Control) -> void:
	for who in box.find_children("Who", "Label", true, false):
		who.add_theme_font_size_override("font_size", font)
		who.size = who.get_combined_minimum_size()
		var x: float = (card_width - who.size.x) / 2.0
		match int(who.get_parent().get_meta("player")):
			1:
				x = minf(x, 0.73 * card_width - who.size.x)
			2:
				x = maxf(x, 0.27 * card_width)
		who.position = Vector2(x, card_width * 1.5 - who.size.y)

# The piles of won tricks, one before each player, with their number. Only the
# pile holding the last trick can be opened; older tricks stay hidden.
func _show_piles(view: Dictionary, at: Node = self) -> void:
	var last: Variant = view["last_trick"]
	var playing := str(view["phase"]) == "Spiel"
	at.get_node("%Piles").visible = playing
	for info in view["players"]:
		var player := int(info["player"])
		var pile: Button = at.get_node("%Piles").get_node("Pile%d" % player)
		# A held trick is not in its pile yet (the view already says so), nor is one in the air.
		var count: int = at.flow.pile_count(player, int(info["tricks"]))
		var open: bool = playing and at.flow.hold.is_empty() and not at.flow.collecting() and last is Dictionary and int(last["winner"]) == player
		pile.disabled = not open
		pile.focus_mode = Control.FOCUS_ALL if open else Control.FOCUS_NONE
		pile.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if open else Control.CURSOR_ARROW
		pile.get_node("Count").text = str(count)
		for i in range(3):
			var back: TextureRect = pile.get_node("Back%d" % i)
			back.texture = _back()
			back.visible = i < count
		pile.get_node("Slot").visible = count == 0
		var label := texts.tr_key("godot-pile", {"who": "you" if player == 0 else "other", "player": _player(player), "count": count})
		if open:
			label += " " + texts.tr_key("godot-pile-open")
		pile.tooltip_text = label
		pile.accessibility_name = label

# Pile size by the card backs of the window: up to three backs, the number on them.
func _size_piles(width: float, font: int, at: Node) -> void:
	for player in range(3):
		var pile: Button = at.get_node("%Piles").get_node("Pile%d" % player)
		var card := Vector2(width, width * 1.5)
		pile.set_meta("card", card)
		for node_name in ["Back0", "Back1", "Back2", "Slot"]:
			var node: Control = pile.get_node(node_name)
			var step := 0 if node_name == "Slot" else int(node_name.right(1))
			node.position = Vector2(2 + 2 * step, 6 - 2 * step)
			node.size = card
		# The number lies on the cards: a pile takes no more room than a card.
		var count: Label = pile.get_node("Count")
		count.add_theme_font_size_override("font_size", font)
		var area := Vector2(maxf(card.x + 4, ceilf(font * 1.5)), card.y + 8)
		count.position = Vector2(0, 0)
		count.size = area
		pile.custom_minimum_size = area

# A trick triangle of plain faces for snapshots and the recording window.
func _trick_faces(box_name: String, played: Array) -> Control:
	var box := Control.new()
	box.name = box_name
	box.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_fill_trick(box, played, func(card: int, label: String) -> Control:
		var node := TextureRect.new()
		node.name = "Card%d" % card
		node.texture = _face(card)
		node.tooltip_text = label
		node.accessibility_name = label
		node.mouse_filter = Control.MOUSE_FILTER_PASS
		return node)
	_place_trick(box, 48.0)
	return box

# The recorded trick as [{player, card}]: seats become players relative to the
# viewer's own seat.
func _replay_trick(view: Dictionary) -> Array:
	var trick: Dictionary = view["current_trick"]
	var played := []
	if trick["leader"] == null:
		return played
	var first := SEATS.find(str(trick["leader"])) - SEATS.find(str(view["seat"]))
	for i in range(3):
		if trick["cards"][i] != null:
			played.append({"player": posmod(first + i, 3), "card": int(trick["cards"][i])})
	return played

# Ansage: one picker over exactly the legal Announce actions of the view.
func _show_announcements(announcements: Array, hand_game: Variant, box: Control, commit: Callable) -> void:
	if announcements.is_empty():
		return
	var title := Label.new()
	title.name = "AnnounceLabel"
	title.text = texts.tr_key("label-announce")
	box.add_child(title)
	var picker := OptionButton.new()
	picker.name = "AnnouncePicker"
	picker.accessibility_name = texts.tr_key("label-announce")
	for action in announcements:
		picker.add_item(_label(action, 0, hand_game))
	_shorten(picker, size.x - 120.0 if _rows() or _phone() else INF)
	box.add_child(picker)
	var confirm := Button.new()
	confirm.name = "ConfirmAnnounce"
	confirm.text = texts.tr_key("button-announce")
	confirm.pressed.connect(func(): commit.call(announcements[picker.selected]))
	box.add_child(confirm)

# A list whose longest entry is wider than the room shows it shortened; its
# popup still has the whole text.
func _shorten(picker: OptionButton, room: float) -> void:
	if picker.get_combined_minimum_size().x <= room:
		return
	picker.fit_to_longest_item = false
	picker.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	picker.custom_minimum_size.x = room

# Drücken: the player marks two hand cards and confirms; the resulting mask
# must be one of the legal Discard actions of the view.
func _show_discard(discards: Dictionary, box: Control, hand: Control, selection: Array[int], commit: Callable) -> void:
	if discards.is_empty():
		selection.clear()
		return
	for card in selection.duplicate():
		if hand.get_node_or_null("Card%d" % card) == null:
			selection.erase(card)
	for node in hand.get_children():
		if node.is_queued_for_deletion():
			continue
		node.disabled = false
		node.toggle_mode = true
		node.set_pressed_no_signal(selection.has(node.name.trim_prefix("Card").to_int()))
		node.modulate = Color(1, 1, 1, 0.55) if node.button_pressed else Color.WHITE
		node.toggled.connect(_discard_toggled.bind(node.name.trim_prefix("Card").to_int(), discards, box, hand, selection, commit))
	var button := Button.new()
	button.name = "ConfirmDiscard"
	box.add_child(button)
	_discard_refresh(discards, box, hand, selection, commit)

func _discard_mask(selection: Array[int] = discard_selection) -> int:
	var mask := 0
	for card in selection:
		mask |= 1 << card
	return mask

func _discard_toggled(on: bool, card: int, discards: Dictionary, box: Control, hand: Control, selection: Array[int], commit: Callable) -> void:
	selection.erase(card)
	if on:
		selection.append(card)
	_discard_refresh(discards, box, hand, selection, commit)

func _discard_refresh(discards: Dictionary, box: Control, hand: Control, selection: Array[int], commit: Callable) -> void:
	for node in hand.get_children():
		var pressed: bool = selection.has(node.name.trim_prefix("Card").to_int())
		node.modulate = Color(1, 1, 1, 0.55) if pressed else Color.WHITE
	for child in box.get_children():
		if child.name == "ConfirmDiscard" and not child.is_queued_for_deletion():
			var mask := _discard_mask(selection)
			child.text = texts.tr_key("coach-action-discard", {"cards": ", ".join(selection.map(_card))})
			child.disabled = not discards.has(mask)
			for c in child.pressed.get_connections():
				child.pressed.disconnect(c["callable"])
			if not child.disabled:
				child.pressed.connect(commit.bind(discards[mask]))

func _open_cards(open: Variant) -> String:
	if not open is Dictionary:
		return ""
	# God Mode is labelled apart from the open display. The cards themselves
	# are faces in the seat rows and the own hand; only the Skat is listed.
	var skat: Array[String] = []
	for card in open["skat"]:
		skat.append(_card(int(card)))
	return "%s\nSkat: %s" % [texts.tr_key("mode-god" if mode == "GodMode" else "label-open-cards"), ", ".join(skat)]

func _add_button(label: String, command: Variant) -> void:
	var button := Button.new()
	button.name = "Action%d" % %Actions.get_child_count()
	button.text = label
	button.pressed.connect(_act.bind(command))
	%Actions.add_child(button)

# Counting aid and quiz: every figure comes from skat-app's permitted view;
# only wording happens here. Returns true while a question holds the move.
func _show_assist(assist: Dictionary) -> bool:
	var counting = assist["counting"]
	var aid_lines: Array[String] = []
	if counting is Dictionary:
		aid_lines = _aid_lines(counting["Shown"])
		aid_lines.push_front(texts.tr_key("aid-exact"))
		aid_lines.push_front(texts.tr_key("aid-title"))
	elif counting == "Withheld":
		aid_lines = [texts.tr_key("aid-title"), texts.tr_key("aid-withheld")]
	%Aid.text = "\n".join(aid_lines)
	%Aid.visible = not aid_lines.is_empty()
	var quiz_view: Dictionary = assist["quiz"]
	var question = quiz_view["question"]
	var box := %QuizBox
	if question != null and not box.visible:
		%CoachColumn.scroll_vertical = 0
	box.visible = question != null
	if question != null:
		var id := JSON.stringify(quiz_view["id"])
		if id != quiz_id:
			quiz_id = id
			box.get_node("Controls/Value").value = 0
		var lines: Array[String] = [texts.tr_key("quiz-title"), _question_text(question),
			texts.tr_key("quiz-hint")]
		if quiz_view["help"] != null:
			lines.append_array(_derivation_lines(quiz_view["help"]))
			lines.append(texts.tr_key("retrieval-assisted"))
		box.get_node("Question").text = "\n".join(lines)
		box.get_node("Controls/Answer").text = texts.tr_key("quiz-submit")
		box.get_node("Controls/Skip").text = texts.tr_key("quiz-skip")
		box.get_node("Controls/ShowHelp").text = texts.tr_key("retrieval-help")
		box.get_node("Controls/ShowHelp").disabled = quiz_view["help"] != null
		box.get_node("Controls/Off").text = texts.tr_key("quiz-off")
	var feedback = quiz_view["feedback"]
	%QuizFeedback.visible = feedback != null
	if feedback != null:
		var lines: Array[String] = [texts.tr_key("quiz-feedback-title")]
		lines.append_array(_feedback_lines(feedback))
		%QuizFeedback.text = "\n".join(lines)
	return question != null

# Warning before a weak move: the coach part of the permitted view holds the
# action; the player proceeds or reconsiders. Returns true while it is held.
func _show_coach(view: Dictionary) -> bool:
	var pending = view["coach"]["pending"]
	var box := %CoachBox
	if pending != null and not box.visible:
		%CoachColumn.scroll_vertical = 0
	box.visible = pending != null
	if pending == null:
		return false
	var state: String = pending.keys()[0]
	var action = pending[state]["action"]
	var label := _label(action, int(view["bid"]), view["hand_game"])
	var proceed := box.get_node("Controls/Proceed")
	if state == "Warning":
		box.get_node("Message").text = "%s\n%s" % [texts.tr_key("coach-warning-title"),
			texts.tr_key("coach-warning-text", {"action": label})]
		proceed.text = texts.tr_key("button-coach-proceed")
		proceed.visible = true
	else:
		box.get_node("Message").text = texts.tr_key("coach-checking", {"action": label})
		proceed.visible = false
	box.get_node("Controls/Reconsider").text = texts.tr_key("button-coach-reconsider")
	return true

# Live coach texts from the permitted view: the hints of the revealed stages
# (never ranked before the move), the note on the last move and the
# debriefing. Only formatting happens here.
const CONCEPT_KEYS := {"HandStructure": "coach-concept-hand-structure",
	"GameValue": "coach-concept-game-value", "ProvenVoid": "coach-concept-proven-void",
	"RemainingTrumpf": "coach-concept-remaining-trumpf",
	"TrumpfVulnerability": "coach-concept-trumpf-vulnerability",
	"PartnerOvertake": "coach-concept-partner-overtake"}
const LESSON_QUESTIONS := {"RemainingTrumpf": "coach-lesson-remaining-trumpf-question",
	"ProvenVoid": "coach-lesson-proven-void-question",
	"HandStructure": "coach-lesson-hand-structure-question",
	"GameValue": "coach-lesson-game-value-question"}
const STAGE_KEYS := {"Considerations": "button-coach-considerations",
	"Situation": "button-coach-situation", "Figures": "button-coach-figures"}

func _show_coach_text(view: Dictionary) -> void:
	var coach: Dictionary = view["coach"]
	var help := %CoachHelp
	var next = coach["next_stage"]
	help.get_node("Ask").visible = coach["help_available"] and next is String and STAGE_KEYS.has(next)
	if help.get_node("Ask").visible:
		help.get_node("Ask").text = texts.tr_key(STAGE_KEYS[next])
	# The pickup question has its own answer, at every coach level (#860).
	if _asks_pickup(view):
		var asked = view.get("bidding_advice", "None")
		help.get_node("Ask").visible = str(asked) == "None" or (asked is Dictionary and asked.has("Unavailable"))
		help.get_node("Ask").text = texts.tr_key("godot-pickup-advice-start")
	help.get_node("Hide").visible = coach["skippable"]
	help.get_node("Hide").text = texts.tr_key("button-coach-skip")
	var lead = coach.get("lead", "None")
	help.get_node("Lead").visible = coach.get("lead_available", false) and str(lead) == "None"
	help.get_node("Lead").text = texts.tr_key("button-coach-lead")
	var plan = coach.get("plan", "None")
	help.get_node("Plan").visible = coach.get("plan_available", false) and str(plan) == "None"
	help.get_node("Plan").text = texts.tr_key("button-coach-plan")
	var kontra = coach.get("kontra", "None")
	help.get_node("Kontra").visible = coach.get("kontra_available", false) and str(kontra) == "None"
	help.get_node("Kontra").text = texts.tr_key("button-coach-re" if view.get("legal_actions", []).has("Re") else "button-coach-kontra")
	help.visible = help.get_node("Ask").visible or help.get_node("Hide").visible or help.get_node("Lead").visible \
		or help.get_node("Plan").visible or help.get_node("Kontra").visible
	recommendations.clear()
	var lines := _lead_lines(view, lead)
	# The plan follows the card it starts with (#833).
	lines.append_array(_plan_lines(view, plan))
	# A requested call comes before the hints of the stages.
	lines.append_array(_kontra_lines(kontra))
	lines.append_array(_advice_lines(view, coach["advice"]))
	%CoachAdvice.visible = not lines.is_empty()
	# A Null card and its reason belong on one page (#864, #865).
	var advice = coach["advice"]
	var defence: bool = advice is Dictionary and not advice.has("Unavailable") \
		and (_has_null_defence(advice.values()[0]) or _has_null_declarer(advice.values()[0]))
	_set_advice_text(%CoachAdvice, "\n".join(lines), "\n".join(lines) if defence else _lost_lead(lines))
	var bidding := _bidding_advice_lines(view)
	%BiddingAdvice.visible = not bidding.is_empty()
	_set_advice_text(%BiddingAdvice, "\n".join(bidding), _lost_lead(bidding))
	var note_lines: Array[String] = []
	var last = coach["last_move"]
	# An open plan needs the column (#833); the note returns when it closes.
	if last is Dictionary and coach["settings"]["level"] != "Off" and coach["debriefing"] == null \
			and str(plan) == "None":
		note_lines.append(_note_line(last))
		if last.get("reading") is Dictionary:
			note_lines.append(_note_reading_line(view, last))
		# Current advice comes first (#830): beside it the note stays short.
		if last.get("lesson") is Dictionary and not %BiddingAdvice.visible and recommendations.is_empty() \
				and not coach["advice"] is Dictionary:
			var context := {"seats": [null, null, null]}
			for player in view["players"]:
				context["seats"][int(player["player"])] = player["seat"]
			note_lines.append_array(_note_lesson_lines(last["lesson"], context, last.get("better") != null))
	var kontra_reviews: Array = coach.get("kontra_reviews", [])
	var post_game = coach.get("post_game")
	if post_game == null:
		post_game_dismissed = false
	var shown_post_game = null if post_game_dismissed else post_game
	# Kontra and Re are part of the review and close with it (#892).
	if post_game_dismissed:
		kontra_reviews = []
	var debrief_lines := _debriefing_lines(coach["debriefing"])
	note_lines.append_array(debrief_lines)
	var review_lead := _review_lead(shown_post_game, kontra_reviews)
	if not review_lead.is_empty():
		review_lead = "\n".join(note_lines + [review_lead])
	note_lines.append_array(_post_game_lines(shown_post_game, kontra_reviews))
	note_lines.append_array(_kontra_review_lines(kontra_reviews))
	_post_game_links(shown_post_game)
	%PostGameDismiss.visible = shown_post_game is Dictionary
	%PostGameDismiss.text = texts.tr_key("coach-post-game-dismiss")
	if coach.get("discard_review") is Dictionary and post_game is Dictionary \
			and not post_game["items"].any(func(i): return i.get("discard") is Dictionary):
		note_lines.append(texts.tr_key("coach-discard-review"))
		note_lines.append_array(_shortfall_lines(coach["discard_review"].get("shortfall")))
		note_lines.append_array(_discard_advice_lines(coach["discard_review"]).slice(0, 2))
	%CoachNote.visible = not note_lines.is_empty()
	_set_advice_text(%CoachNote, "\n".join(note_lines), review_lead)
	_debriefing_practice(coach["debriefing"])

# A warning that comes before the recommendation stays on one page with it
# (#860).
func _lost_lead(lines: Array[String]) -> String:
	for index in range(1, lines.size()):
		if recommendations.has(lines[index]):
			return "\n".join(lines.slice(0, index + 1))
	return ""

# The answer as a whole; its Label holds what is on screen (coach_pages.gd).
func _set_advice_text(label: Label, value: String, lead := "") -> void:
	var marked := ""
	for line in value.split("\n"):
		if recommendations.has(line):
			marked = line
			break
	# What precedes the recommendation is a warning: both stay together.
	if lead.is_empty() and not marked.is_empty() and not value.begins_with(marked):
		lead = value.substr(0, value.find(marked) + marked.length())
	coach_pages.set_text(label, value, marked, lead)

func coach_answer(label: Label) -> String:
	return coach_pages.full_text(label)

func _dismiss_post_game() -> void:
	post_game_dismissed = true
	_show()

# Bidding advice (#731, D-80): bid limit, game, Hand or pickup, the named
# losers and one reason, worded from the plain data of the permitted analysis.
func _bidding_advice_lines(view: Dictionary) -> Array[String]:
	var advice = view.get("bidding_advice", "None")
	var lines: Array[String] = []
	if advice is String:
		if advice == "Computing":
			lines.append(texts.tr_key({"Ansage": "godot-declaration-advice-computing",
				"SkatAufnahme": "godot-pickup-advice-computing"}.get(view["phase"], "godot-bidding-advice-computing")))
		return lines
	if advice.has("Unavailable"):
		lines.append(texts.tr_key({"Ansage": "godot-declaration-advice-unavailable",
			"SkatAufnahme": "godot-pickup-advice-unavailable"}.get(view["phase"], "godot-bidding-advice-unavailable")))
		return lines
	if advice.has("Declaration"):
		return _declaration_advice_lines(advice["Declaration"])
	var a: Dictionary = advice["Ready"]
	if a.get("pickup") is Dictionary:
		return _pickup_advice_lines(a)
	var is_null: bool = str(a["game"]) == "Null"
	var limit := int(a["limit"])
	var facts: Dictionary = a["facts"]
	var series = a["series"]
	# The decision comes first; a pass names its one reason in the same sentence.
	if limit == 0:
		_recommend(lines, texts.tr_key("godot-bidding-advice-pass", {"reason": texts.tr_key("godot-bidding-pass-series")
			if series != null else _pass_reason(a["game"], facts)}))
	else:
		_recommend(lines, texts.tr_key("godot-bidding-advice-headline", {"hand": "yes" if a["hand"] else "no",
			"limit": limit, "game": _game_name(a["game"])}))
	if series != null:
		lines.append_array(_series_bidding_lines(a))
	if limit == 0:
		return lines
	lines.append_array(_bidding_reason_lines(a))
	if a["above"] is Dictionary:
		var above: Dictionary = a["above"]
		var above_name := _game_name(above["game"])
		if above["hand"]:
			above_name += " " + texts.tr_key("godot-bidding-advice-mode-hand")
		lines.append(texts.tr_key("godot-bidding-advice-above", {"from": int(above["from"]), "game": above_name}))
	lines.append(_bidding_reason(a))
	if a["close"] is Dictionary:
		var close: Dictionary = a["close"]
		var other_name := _game_name(close["game"])
		other_name += " " + texts.tr_key("godot-bidding-advice-mode-hand" if close["hand"] else "godot-bidding-advice-mode-pickup")
		lines.append(texts.tr_key("godot-bidding-advice-close", {"other": other_name}))
	if a["partial"]:
		lines.append(texts.tr_key("godot-bidding-advice-partial"))
	return lines

# "Hand or pickup" (#860): what cannot be had first, then the decision with
# its one reason.
func _pickup_advice_lines(a: Dictionary) -> Array[String]:
	var pickup: Dictionary = a["pickup"]
	var lines: Array[String] = []
	if pickup["overbids"]:
		lines.append(texts.tr_key("godot-pickup-advice-overbid", {"bid": int(pickup["bid"])}))
	if pickup["lost"]:
		lines.append(texts.tr_key("godot-pickup-advice-lost" if pickup["real_chance"] else "godot-pickup-advice-hopeless"))
	var game_name := _game_name(a["game"])
	if a["hand"]:
		_recommend(lines, texts.tr_key("godot-pickup-advice-hand", {"game": game_name, "reason": _pickup_reason(a)}))
	else:
		_recommend(lines, texts.tr_key("godot-pickup-advice-take", {"reason": _pickup_reason(a)}))
	var mode_name := game_name + " " + texts.tr_key("godot-bidding-advice-mode-hand" if a["hand"] else "godot-bidding-advice-mode-pickup")
	lines.append_array(_series_advice_lines(a["series"], mode_name, int(a["win_percent"])))
	if pickup["bid_risk"]:
		var risk: String = "bid-rare" if pickup["bid_rare"] else "bid-risk"
		lines.append(texts.tr_key("godot-pickup-advice-" + risk, {"bid": int(pickup["bid"])}))
	if a["close"] is Dictionary:
		var close: Dictionary = a["close"]
		lines.append(texts.tr_key("godot-bidding-advice-close", {"other": _game_name(close["game"]) + " "
			+ texts.tr_key("godot-bidding-advice-mode-hand" if close["hand"] else "godot-bidding-advice-mode-pickup")}))
	if a["partial"]:
		lines.append(texts.tr_key("godot-bidding-advice-partial"))
	return lines

func _pickup_reason(a: Dictionary) -> String:
	var facts: Dictionary = a["facts"]
	var params := {"trumps": int(facts["trumps"]), "jacks": int(facts["jacks"]), "aces": int(facts["aces"]),
		"bid": int(a["pickup"]["bid"]), "kind": "null" if str(a["game"]) == "Null" else "trump"}
	var reason = a["reason"]
	if reason is Dictionary:
		params["suit"] = _suit_name(SUITS[reason["PickupGap"]])
		return texts.tr_key("godot-pickup-reason-gap", params)
	return texts.tr_key({"HandEnough": "godot-pickup-reason-hand-enough",
		"HandBetter": "godot-pickup-reason-hand-better",
		"HandShort": "godot-pickup-reason-hand-short",
		"PickupShort": "godot-pickup-reason-pickup-short",
		"PickupHelps": "godot-pickup-reason-helps"}[str(reason)], params)

# Why the series standing gives another answer than the single game (#778).
func _series_bidding_lines(a: Dictionary) -> Array[String]:
	var series: Dictionary = a["series"]
	if int(a["limit"]) > 0 and not a["single_passes"]:
		var game_name := _game_name(a["game"])
		if a["hand"]:
			game_name += " " + texts.tr_key("godot-bidding-advice-mode-hand")
		return _series_advice_lines(series, game_name, int(a["win_percent"]))
	var lines: Array[String] = [_series_gap_line(series),
		texts.tr_key("godot-series-advice-pass" if int(a["limit"]) == 0 else "godot-series-advice-bid")]
	lines.append(texts.tr_key("godot-series-advice-chance", {"chance": str(series["chance"]).to_lower()}))
	return lines

# The one reason of a pass, the own cards as a club player counts them.
func _pass_reason(game: Variant, facts: Dictionary) -> String:
	var kind := "losers"
	if int(facts["aces"]) == 0:
		kind = "aceless"
	elif int(facts["jacks"]) == 0:
		kind = "jackless"
	elif int(facts["trumps"]) <= 4:
		kind = "few"
	return texts.tr_key("godot-bidding-pass-reason", {"kind": kind, "game": _game_name(game),
		"trumps": int(facts["trumps"]), "losers": int(facts["losers"])})

# The one reason behind a bid: Trumpf, Buben, Asse, the seat.
func _bid_reason(game: Variant, facts: Dictionary) -> String:
	if str(game) == "Null":
		return texts.tr_key("godot-bidding-advice-cards-null")
	var params := {"trumps": int(facts["trumps"]), "jacks": int(facts["jacks"]), "aces": int(facts["aces"]),
		"leads": "yes" if facts["leads"] else "no"}
	return texts.tr_key("godot-bidding-advice-cards-grand" if str(game) == "Grand" else "godot-bidding-advice-cards", params)

func _bidding_reason_lines(a: Dictionary) -> Array[String]:
	return [_bid_reason(a["game"], a["facts"]), _bidding_losers_line(a)]

# The line that says what to do: an answer's first, marked in the panel.
func _recommend(lines: Array[String], line: String) -> void:
	lines.append(line)
	recommendations.append(line)

# The named losers of the hand.
func _bidding_losers_line(a: Dictionary) -> String:
	var losers: Array = []
	for i in range(32):
		if int(a["losers"]) & (1 << i):
			losers.append(i)
	var suffix := "-null" if str(a["game"]) == "Null" else ""
	if losers.is_empty():
		return texts.tr_key("godot-bidding-advice-no-losers" + suffix)
	return texts.tr_key("godot-bidding-advice-losers" + suffix, {"cards": _card_list(losers), "count": losers.size()})

# Hand or pickup, with one reason tied to the cards.
func _bidding_reason(a: Dictionary) -> String:
	var reason = a["reason"]
	if a.get("pickup") is Dictionary and str(reason) in ["HandShort", "PickupShort"]:
		return _pickup_reason(a)
	if reason is Dictionary:
		return texts.tr_key("godot-bidding-advice-reason-pickup-gap", {"suit": _suit_name(SUITS[reason["PickupGap"]])})
	return texts.tr_key({"HandEnough": "godot-bidding-advice-reason-hand-enough",
		"HandBetter": "godot-bidding-advice-reason-hand-better",
		"PickupHelps": "godot-bidding-advice-reason-pickup-helps"}[str(reason)])

# Declaration advice (#741): game, announcements, game value against the bid
# and one reason, worded from the plain data of the permitted analysis. The
# losers are named exactly like the bidding advice names them.
func _declaration_advice_lines(a: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	var announcement: Dictionary = a["announcement"]
	var game = announcement["game"]
	var is_null: bool = str(game) == "Null"
	var shortfall = a.get("shortfall")
	var lost = a.get("lost")
	var hope = null
	if lost is Dictionary and lost["hope"] != null:
		hope = {"choice": _announcement_name(lost["hope"][0], false), "win": int(lost["hope"][1])}
	lines.append_array(_warning_lines(shortfall, lost, hope))
	# A Hand game has no known shortfall: a likely overbid is said first.
	var likely_over := int(a["overbid_percent"]) >= 50 and shortfall == null
	if likely_over:
		lines.append(texts.tr_key("godot-declaration-advice-overbid", {"percent": int(a["overbid_percent"]), "bid": int(a["bid"])}))
	_recommend(lines, texts.tr_key("godot-declaration-advice-headline", {"game": _announcement_name(announcement, a["hand"])}))
	lines.append_array(_series_advice_lines(a["series"], _announcement_name(announcement, a["hand"]), int(a["win_percent"])))
	lines.append(_declaration_reason(a))
	if a["weak"] and lost == null:
		lines.append(texts.tr_key("godot-declaration-advice-weak", {"win": int(a["win_percent"])}))
	var losers: Array = []
	for i in range(32):
		if int(a["losers"]) & (1 << i):
			losers.append(i)
	var suffix := "-null" if is_null else ""
	if losers.is_empty():
		lines.append(texts.tr_key("godot-bidding-advice-no-losers" + suffix))
	else:
		lines.append(texts.tr_key("godot-bidding-advice-losers" + suffix, {"cards": _card_list(losers), "count": losers.size()}))
	lines.append(_declaration_value_line(a["value_low"], a["value_high"], a["bid"]))
	if shortfall != null or likely_over:
		pass  # Said first.
	elif int(a["overbid_percent"]) > 0:
		lines.append(texts.tr_key("godot-declaration-advice-overbid", {"percent": int(a["overbid_percent"]), "bid": int(a["bid"])}))
	else:
		lines.append(texts.tr_key("godot-declaration-advice-no-overbid"))
	lines.append(texts.tr_key("godot-declaration-advice-win", {"win": int(a["win_percent"])}))
	if a["plain_percent"] != null:
		lines.append(texts.tr_key("godot-declaration-advice-announce", {"level": _announcement_name(announcement, false, true),
			"win": int(a["win_percent"]), "plain": int(a["plain_percent"])}))
	elif not is_null and a["hand"] and not (announcement["schneider"] or announcement["schwarz"] or announcement["ouvert"]):
		lines.append(texts.tr_key("godot-declaration-advice-plain"))
	if a["other"] is Dictionary:
		var other: Dictionary = a["other"]
		lines.append(texts.tr_key("godot-declaration-advice-other-close" if other["close"] else "godot-declaration-advice-other",
			{"game": _announcement_name(other["announcement"], a["hand"]), "low": int(other["value_low"]),
			"high": int(other["value_high"]), "win": int(other["win_percent"])}))
	if a["partial"]:
		lines.append(texts.tr_key("godot-declaration-advice-partial"))
	return lines

# The named game is worth less than the bid (#889): said before the advice,
# with what would still reach it and what the loss counts.
func _shortfall_lines(shortfall: Variant) -> Array[String]:
	var lines: Array[String] = []
	if not shortfall is Dictionary:
		return lines
	var needs := str(shortfall["needs"]).to_lower()
	var game := _game_name(shortfall["game"])
	lines.append(texts.tr_key("coach-shortfall-" + needs, {"game": game, "value": int(shortfall["value"]),
		"bid": int(shortfall["bid"])}))
	var higher = shortfall["higher"]
	if higher != null:
		lines.append(texts.tr_key("coach-shortfall-higher", {"game": _announcement_name(higher[0], false),
			"value": int(higher[1])}))
	lines.append(texts.tr_key("coach-shortfall-best" if needs == "schneider" else "coach-shortfall-least",
		{"game": game, "lost": int(shortfall["lost"])}))
	return lines

# Series standing behind advice that differs from the single game (#778): the
# gap to first place, the games left, one reason and the chance in words. Null
# (free series, practice, or no difference) adds nothing.
func _series_advice_lines(series: Variant, game: String, win: int) -> Array[String]:
	var lines: Array[String] = []
	if series == null:
		return lines
	lines.append(_series_gap_line(series))
	var single := int(series["single_win_percent"])
	# Equal shares never read as "less often" or "more often" (#824).
	var reason := "even" if win == single else str(series["reason"]).to_lower()
	lines.append(texts.tr_key("godot-series-advice-" + reason, {"game": game, "win": win, "single": single}))
	lines.append(texts.tr_key("godot-series-advice-chance", {"chance": str(series["chance"]).to_lower()}))
	return lines

func _series_gap_line(series: Dictionary) -> String:
	var gap = series["gap"]
	var games := int(series["games_left"])
	if gap is Dictionary and gap.has("Behind"):
		return texts.tr_key("godot-series-advice-behind", {"gap": int(gap["Behind"]), "games": games})
	if gap is Dictionary:
		return texts.tr_key("godot-series-advice-ahead", {"gap": int(gap["Ahead"]), "games": games})
	return texts.tr_key("godot-series-advice-level", {"games": games})

func _declaration_value_line(low: Variant, high: Variant, bid: Variant) -> String:
	if int(low) == int(high):
		return texts.tr_key("godot-declaration-advice-value-fixed", {"value": int(low), "bid": int(bid)})
	return texts.tr_key("godot-declaration-advice-value", {"low": int(low), "high": int(high), "bid": int(bid)})

# Name of an announcement: the game and, as announced, Schneider, Schwarz or
# Ouvert; `only_levels` leaves the game and Hand out.
func _announcement_name(announcement: Dictionary, hand: bool, only_levels := false) -> String:
	var parts: Array[String] = []
	if not only_levels:
		if str(announcement["game"]) == "Null" and announcement["ouvert"]:
			parts.append(texts.tr_key("game-null-ouvert"))
		else:
			parts.append(_game_name(announcement["game"]))
		if hand:
			parts.append(texts.tr_key("contract-hand"))
	for modifier in ["schneider", "schwarz", "ouvert"]:
		if announcement[modifier] and not (modifier == "ouvert" and str(announcement["game"]) == "Null" and not only_levels):
			parts.append(texts.tr_key("contract-" + modifier))
	return " ".join(parts)

# One button per mapped debriefing decision, rebuilt only when they change.
func _debriefing_practice(debriefing: Variant) -> void:
	var concepts: Array[String] = []
	if debriefing is Dictionary:
		for entry in debriefing["Computing"]["moments"] if debriefing.has("Computing") else debriefing["Ready"]:
			if not concepts.has(str(entry["moment"]["concept"])):
				concepts.append(str(entry["moment"]["concept"]))
	var box := %DebriefPractice
	var key := ",".join(concepts) + "|" + texts.language
	if box.has_meta("key") and box.get_meta("key") == key:
		return
	box.set_meta("key", key)
	for child in box.get_children():
		box.remove_child(child)
		child.queue_free()
	for concept in concepts:
		_practise_button(box, concept, true)
	box.visible = box.get_child_count() > 0

# Requested opening-lead recommendation (#720): the session names the card, the
# plan and the cards of the permitted view; only wording happens here.
func _lead_lines(view: Dictionary, lead: Variant) -> Array[String]:
	var lines: Array[String] = []
	if lead is String:
		if lead == "Computing":
			lines.append(texts.tr_key("coach-status-computing"))
		return lines
	var state: String = lead.keys()[0]
	if state == "Unavailable":
		lines.append(texts.tr_key("coach-unavailable-" + str(lead[state]).to_lower()))
		return lines
	var advice = lead["Ready"]
	if advice is String:
		lines.append(texts.tr_key("coach-lead-undecided"))
		return lines
	var r: Dictionary = advice["Recommended"]
	var card := _card(int(r["card"]))
	var leading: bool = view["current_trick"].is_empty()
	_recommend(lines, texts.tr_key("coach-lead-title" if leading else "coach-play-title", {"card": card}))
	# Where nothing depends on the card, one sentence says so (#862).
	if str(r["confidence"]) == "Indifferent":
		lines.append(texts.tr_key("coach-play-indifferent"))
		if r["known"]:
			lines.append(texts.tr_key("coach-lead-known"))
		return lines
	var reach: Dictionary = r["reach"] if r.get("reach") != null else {}
	var plan = r["plan"]
	var table = _card(int(r["table_card"])) if r.get("table_card") != null else ""
	var suit_of := _suit_name(int(r["card"]) / 8)
	if plan == "DrawTrumpf":
		lines.append(texts.tr_key("coach-lead-plan-draw", {"own": _card_list(r["own_trumpf"]),
			"missing": _card_list(r["missing_trumpf"])}))
		lines.append(texts.tr_key("coach-lead-draw-skat" if r["skat_unknown"] else "coach-lead-draw-defenders"))
		if not r["discarded_trumpf"].is_empty():
			lines.append(texts.tr_key("coach-lead-discarded", {"cards": _card_list(r["discarded_trumpf"])}))
	elif plan == "LeadThrough":
		lines.append(texts.tr_key("coach-lead-through", {"suit": suit_of}))
		if r.get("top_unseen") != null:
			lines.append(texts.tr_key("coach-lead-top-unseen", {"top": _card(int(r["top_unseen"]))}))
		if r.get("fork") != null:
			lines.append(texts.tr_key("coach-lead-fork", {"ass": _card(int(r["fork"][0])), "ten": _card(int(r["fork"][1]))}))
	elif plan == "LeadToPartner":
		lines.append(texts.tr_key("coach-lead-to-partner", {"suit": suit_of}))
		if r.get("top_unseen") != null:
			lines.append(texts.tr_key("coach-lead-top-unseen-short", {"top": _card(int(r["top_unseen"]))}))
		if r["sure"]:
			lines.append(texts.tr_key("coach-lead-partner-sure"))
	elif plan == "FeedPartner":
		lines.append(texts.tr_key("coach-play-feed", {"card": card, "table": table}))
		var feed := "coach-play-feed-sure" if r["sure"] else "coach-play-feed-open"
		if not r["sure"] and not reach.is_empty() and not reach["opponent"]:
			feed = "coach-play-feed-certain"
		lines.append(texts.tr_key(feed, {"table": table}))
	elif plan == "TakeCheap":
		lines.append(texts.tr_key("coach-play-take", {"card": card, "table": table}))
		var take := "coach-play-take-sure" if r["sure"] else "coach-play-take-open"
		if not r["sure"] and not reach.is_empty() and not reach["opponent"]:
			take = "coach-play-take-certain"
		lines.append(texts.tr_key(take, {"card": card}))
	elif plan == "GuardTen":
		lines.append(texts.tr_key("coach-play-guard", {"card": card, "ten": _card(int(r["ten"])), "suit": suit_of, "cards": _card_list(r["suit_outside"])}))
	elif plan == "GiveLow":
		var held: bool = not reach.is_empty() and reach["partner"]
		lines.append(texts.tr_key("coach-play-give-low-held" if held else "coach-play-give-low", {"card": card, "table": table}))
	elif plan == "KeepAugen":
		lines.append(texts.tr_key("coach-play-keep-augen", {"card": card, "table": table}))
	elif plan == "KeepCard":
		# A principle or the finer comparison is the better reason.
		if r.get("principle") == null and not str(r["confidence"]) in ["Finer", "Unseparated"]:
			lines.append(texts.tr_key("coach-play-keep-card", {"card": card, "kept": _card(int(r["kept_card"]))}))
	elif plan == "CashMaster":
		var suit := suit_of
		lines.append(texts.tr_key("coach-lead-plan-cash", {"card": card, "suit": suit}))
		if not r["suit_outside"].is_empty():
			lines.append(texts.tr_key("coach-lead-cash-outside", {"suit": suit, "cards": _card_list(r["suit_outside"])}))
		if not r["missing_trumpf"].is_empty() and (reach.is_empty() or reach["opponent"]):
			lines.append(texts.tr_key("coach-lead-cash-trump", {"suit": suit}))
	else:
		lines.append(texts.tr_key("coach-lead-no-reason", {"card": card}))
	# The count line says it already from the fourth trick on.
	if r.get("count") == null and not reach.is_empty() and reach["partner"] and not reach["card"] and reach["opponent"]:
		lines.append(texts.tr_key("coach-play-partner-only", {"card": card}))
	var principle: Variant = r.get("principle")
	# "Plan: schmieren" and "gives the fewest Augen" already name theirs.
	if principle != null and not (principle == "MostIntoPartnerTrick" and plan == "FeedPartner") \
			and not (principle == "FewestIntoLostTrick" and plan == "GiveLow"):
		lines.append(texts.tr_key("coach-principle-" + PRINCIPLE_KEYS[principle]))
	if r["trump_over_side"]:
		lines.append(texts.tr_key("coach-play-trump-over-side", {"card": card}))
	if r.get("count") != null:
		lines.append_array(_count_lines(r["count"], card))
	match str(r["confidence"]):
		"Clear":
			lines.append(texts.tr_key("coach-lead-clear", {"card": card}))
		"Close":
			if r["equivalent"].is_empty():
				lines.append(texts.tr_key("coach-lead-estimate"))
			else:
				lines.append(texts.tr_key("coach-lead-close", {"cards": _card_list(r["equivalent"])}))
		"Finer":
			lines.append(texts.tr_key("coach-lead-finer", {"card": card}))
		"Unseparated":
			lines.append(texts.tr_key("coach-lead-unseparated", {"card": card}))
		"Provisional":
			lines.append(texts.tr_key("coach-lead-provisional"))
		"Unranked":
			lines.append(texts.tr_key("coach-play-unranked"))
	if r["known"]:
		lines.append(texts.tr_key("coach-lead-known"))
	return lines

# The requested plan for the whole game (#833): at most four sentences, after
# what no longer holds from the first own card. Only wording happens here.
const PLAN_NAMED_TRUMPF := 4
const PLAN_LIKELIHOOD_KEYS := {"Certain": "certain", "VeryLikely": "very-likely", "Rather": "rather"}
func _plan_lines(view: Dictionary, state: Variant) -> Array[String]:
	var lines: Array[String] = []
	if state is String:
		if state == "Computing":
			lines.append(texts.tr_key("coach-plan-computing"))
		return lines
	if state.has("Unavailable"):
		lines.append(texts.tr_key("coach-unavailable-" + str(state["Unavailable"]).to_lower()))
		return lines
	var advice: Dictionary = state["Ready"]
	var plan: Dictionary = advice["plan"]
	var role: String = plan["body"].keys()[0]
	var body: Dictionary = plan["body"][role]
	lines.append(texts.tr_key("coach-plan-title"))
	var settled := false
	var broken: Array[String] = []
	for entry: Dictionary in plan["broken"]:
		var kind: String = entry.keys()[0]
		var data: Dictionary = entry[kind]
		var side := "declarer" if role == "Declarer" else "defender"
		match kind:
			"TrumpfSplit":
				broken.append(texts.tr_key("coach-plan-split",
					{"player": _coach_seat_player(view, data["holder"]), "count": int(data["count"])}))
			"Trumped":
				broken.append(texts.tr_key("coach-plan-trumped", {"card": _card(int(data["card"]))}))
			"Reached":
				settled = true
				lines.append(texts.tr_key("coach-plan-reached-" + side, {"own": int(data["own"])}))
			"Lost":
				settled = true
				lines.append(texts.tr_key("coach-plan-lost-" + side, {"theirs": int(data["theirs"])}))
			"NotShort":
				broken.append(texts.tr_key("coach-plan-not-short",
					{"suit": _plan_suit(data["suit"]), "cards": _card_list(data["cards"])}))
			"DangerGone":
				broken.append(texts.tr_key("coach-plan-danger-gone", {"suit": _plan_suit(data["suit"])}))
	if not broken.is_empty():
		lines.append(texts.tr_key("coach-plan-broken"))
		lines.append_array(broken)
	var start := ""
	if plan["first"] != null:
		start = texts.tr_key("coach-plan-first" if plan["opening"] else "coach-plan-now",
			{"card": _card(int(plan["first"]))})
	var sentences: Array[String] = []
	match role:
		"Declarer":
			sentences = _plan_declarer(view, plan, body, start, settled)
		"Defender":
			sentences = _plan_defender(body, start, settled)
		"Null":
			sentences = _plan_null(advice, body, start)
	# The sentence that names the first step is the recommendation.
	var named := false
	for sentence in sentences:
		if not named and not start.is_empty() and sentence.begins_with(start):
			_recommend(lines, sentence)
			named = true
		else:
			lines.append(sentence)
	if advice["known"]:
		lines.append(texts.tr_key("coach-lead-known"))
	return lines

func _plan_suit(suit: Variant) -> String:
	return _suit_name(SUITS_NULL.find(str(suit)))

# One sentence from the first step and what follows it.
func _plan_sentence(start: String, rest: String) -> String:
	if start.is_empty():
		return "" if rest.is_empty() else rest.left(1).to_upper() + rest.substr(1) + "."
	return start + ("." if rest.is_empty() else "; " + rest + ".")

func _plan_declarer(view: Dictionary, plan: Dictionary, body: Dictionary, start: String, settled: bool) -> Array[String]:
	var out: Array = body["trumpf_out"]
	var args := {}
	if not out.is_empty():
		# A long list says less than its length and its top.
		var key := "coach-plan-out" if out.size() <= PLAN_NAMED_TRUMPF else "coach-plan-out-many"
		args["out"] = texts.tr_key(key, {"count": out.size(), "top": _card(int(out[0])),
			"skat": "yes" if body["skat_unknown"] else "no", "cards": _card_list(out)})
	var trumpf = body["trumpf"]
	var rest := ""
	if trumpf is Dictionary:
		args["suit"] = _plan_suit(trumpf["Ruff"])
		rest = texts.tr_key("coach-plan-ruff", args)
	elif trumpf == "NoneOut":
		rest = texts.tr_key("coach-plan-none-out")
	elif trumpf == "TooFew":
		rest = texts.tr_key("coach-plan-few", args)
	else:
		# The first card already draws if it is one of the own Trumpf.
		var now: bool = plan["first"] != null and _plan_is_trumpf(view, plan["first"])
		rest = texts.tr_key("coach-plan-draw-now" if now else "coach-plan-draw", args)
	var sentences: Array[String] = [_plan_sentence(start, rest)]
	var sure: Array = body["sure"].duplicate()
	var standing: Array = body["standing"]
	if out.is_empty():
		sure.append_array(standing)
		standing = []
	if not sure.is_empty() and not standing.is_empty():
		sentences.append(texts.tr_key("coach-plan-sure-standing",
			{"cards": _card_list(sure), "standing": _card_list(standing)}))
	elif not sure.is_empty():
		sentences.append(texts.tr_key("coach-plan-sure", {"cards": _card_list(sure)}))
	elif not standing.is_empty():
		sentences.append(texts.tr_key("coach-plan-standing", {"standing": _card_list(standing)}))
	else:
		sentences.append(texts.tr_key("coach-plan-no-sure"))
	var tens: Array = body["held_tens"]
	var held := "" if tens.is_empty() else texts.tr_key("coach-plan-tens", {"cards": _card_list(tens)})
	if not body["losers"].is_empty():
		var how: Array[String] = [texts.tr_key("coach-plan-losers-cheap")]
		if body["ruff_after"] != null:
			how.append(texts.tr_key("coach-plan-losers-ruff", {"suit": _plan_suit(body["ruff_after"])}))
		elif body["throw_on"] != null:
			how.append(texts.tr_key("coach-plan-losers-throw", {"suit": _plan_suit(body["throw_on"])}))
		if not held.is_empty():
			how.append(held)
		sentences.append(texts.tr_key("coach-plan-losers",
			{"cards": _card_list(body["losers"]), "how": ", ".join(how)}))
	elif not held.is_empty():
		sentences.append(_plan_sentence("", held))
	else:
		sentences.append(texts.tr_key("coach-plan-no-losers"))
	if not settled and int(body["need"]) > 0:
		sentences.append(texts.tr_key("coach-plan-need-declarer",
			{"need": int(body["need"]), "own": int(body["own"]), "high": int(body["high_augen"])}))
	return sentences

# Whether the card is a Trumpf of the announced game.
func _plan_is_trumpf(view: Dictionary, card: Variant) -> bool:
	var index := int(card)
	var game = view["contract"]["game"]
	return index % 8 == 4 or (game is Dictionary and SUITS_NULL[index / 8] == str(game.get("Farbe", "")))

func _plan_defender(body: Dictionary, start: String, settled: bool) -> Array[String]:
	var sentences: Array[String] = []
	var opening = body["opening"]
	var rest := ""
	if opening != null:
		var approach: String = opening["approach"]
		var args := {}
		if opening["suit"] != null:
			args["suit"] = _plan_suit(opening["suit"])
		if opening["now"]:
			rest = texts.tr_key("coach-plan-" + approach.to_snake_case().replace("_", "-"), args)
		else:
			rest = texts.tr_key("coach-plan-next-" + approach.to_snake_case().replace("_", "-"), args)
	var first := _plan_sentence(start, rest)
	if not first.is_empty():
		sentences.append(first)
	var short = body["short"]
	if short == null:
		sentences.append(texts.tr_key("coach-plan-short-open"))
	else:
		var key := "void" if short["void"] else str(PLAN_LIKELIHOOD_KEYS[short["likelihood"]])
		sentences.append(texts.tr_key("coach-plan-short-" + key, {"suit": _plan_suit(short["suit"])}))
	if not settled and int(body["need"]) > 0:
		var high: Array = body["high"]
		sentences.append(texts.tr_key("coach-plan-need-defender" if not high.is_empty() else "coach-plan-need-defender-none",
			{"need": int(body["need"]), "cards": _card_list(high)}))
	return sentences

func _plan_null(advice: Dictionary, body: Dictionary, start: String) -> Array[String]:
	var sentences: Array[String] = []
	if body["danger"] == null:
		sentences.append(texts.tr_key("coach-plan-null-safe"))
	else:
		sentences.append(texts.tr_key("coach-plan-null-danger",
			{"suit": _plan_suit(body["danger"]), "cards": _card_list(body["cards"])}))
	if not start.is_empty():
		sentences.append(start + ".")
		if advice["null"] != null:
			sentences.append(_null_declarer_reason(advice["null"]))
	return sentences

# Count line of a requested card recommendation (#769): Augen won, the
# threshold that matters, Augen still out and what the card does to the count.
const PRINCIPLE_KEYS := {
	"FewestIntoLostTrick": "fewest-into-lost-trick", "KeepAce": "keep-ace",
	"MostIntoPartnerTrick": "most-into-partner-trick", "NoTrumpLead": "no-trump-lead",
	"ShortThroughDeclarer": "short-through-declarer", "LongToPartner": "long-to-partner",
	"LowFromEquals": "low-from-equals"}
const COUNT_GOAL_KEYS := {"Win": "win", "Schneider": "schneider", "SaveSchneider": "save",
	"SchneiderFree": "free", "Done": "done"}
func _count_lines(c: Dictionary, card: String) -> Array[String]:
	var who := "declarer" if c["declarer"] else "defender"
	var goal := str(c["goal"])
	var key: String = COUNT_GOAL_KEYS[goal]
	var lines: Array[String] = []
	var count_line: String = texts.tr_key("coach-count-" + key, {"who": who, "own": int(c["own"]),
		"target": int(c["target"]), "need": int(c["need"])})
	var out := {"out": int(c["out"]), "cards": _card_list(c["high_out"])}
	count_line += " " + texts.tr_key("coach-count-out-cards" if not c["high_out"].is_empty() else "coach-count-out", out)
	lines.append(count_line)
	var effect = c["effect"]
	# A certain trick that is not complete yet brings at least these Augen.
	var open_trick := "" if c["trick"].size() == 3 else "-least"
	var params := {"card": card, "who": who, "own": int(c["own"]), "target": int(c["target"]),
		"goal": key, "trick": _card_list(c["trick"])}
	if effect is String:
		lines.append(texts.tr_key("coach-count-gives", params))
	elif effect.has("Secures"):
		params["after"] = int(effect["Secures"]["after"])
		lines.append(texts.tr_key("coach-count-secures" + open_trick, params))
	elif effect.has("Gains"):
		params["after"] = int(effect["Gains"]["after"])
		lines.append(texts.tr_key("coach-count-gains" + open_trick, params))
	elif effect.has("PartnerOnly"):
		params["if_won"] = int(effect["PartnerOnly"]["if_won"])
		lines.append(texts.tr_key("coach-count-partner", params))
	else:
		var if_won := int(effect["Open"]["if_won"])
		params["if_won"] = if_won
		var reaches: bool = int(c["target"]) > 0 and if_won >= int(c["target"]) and int(c["own"]) < int(c["target"])
		lines.append(texts.tr_key("coach-count-open-reach" if reaches else "coach-count-open", params))
	return lines

# Requested Kontra and Re advice (#754): the call, the own cards that decide it,
# one reason and how firm it is. Only wording happens here.
func _kontra_call_name(call: Variant) -> String:
	return texts.tr_key("kontra-level-kontra" if str(call) == "Kontra" else "button-re")

const KONTRA_READING := {
	"DeclarerLoses": "coach-kontra-reading-loses", "Even": "coach-kontra-reading-even",
	"DeclarerWins": "coach-kontra-reading-wins"}
const KONTRA_READING_OWN := {
	"DeclarerLoses": "coach-kontra-reading-own-loses", "Even": "coach-kontra-reading-own-even",
	"DeclarerWins": "coach-kontra-reading-own-wins"}

func _kontra_reading(declarer: bool, reason: String, percent: int) -> String:
	return texts.tr_key((KONTRA_READING_OWN if declarer else KONTRA_READING)[reason], {"percent": percent})

func _kontra_lines(kontra: Variant) -> Array[String]:
	var lines: Array[String] = []
	if kontra is String:
		if kontra == "Computing":
			lines.append(texts.tr_key("coach-status-computing"))
		elif kontra == "Undecided":
			lines.append(texts.tr_key("coach-kontra-undecided"))
		return lines
	var state: String = kontra.keys()[0]
	if state == "Unavailable":
		lines.append(texts.tr_key("coach-unavailable-" + str(kontra[state]).to_lower()))
		return lines
	var a: Dictionary = kontra["Ready"]
	var call := _kontra_call_name(a["call"])
	var re: bool = str(a["call"]) == "Re"
	_recommend(lines, texts.tr_key(("coach-re-title-" if re else "coach-kontra-title-") + ("say" if a["say"] else "no")))
	lines.append(_kontra_reading(a["declarer"], str(a["reason"]), int(a["declarer_percent"])))
	var cards: Dictionary = a["cards"]
	if not cards["trumpf"].is_empty():
		lines.append(texts.tr_key("coach-kontra-cards-trumpf", {"cards": _card_list(cards["trumpf"])}))
	if not cards["heavy"].is_empty():
		lines.append(texts.tr_key("coach-kontra-cards-heavy", {"cards": _card_list(cards["heavy"])}))
	if not cards["null"].is_empty():
		lines.append(texts.tr_key("coach-kontra-cards-null-risk" if a["declarer"] else "coach-kontra-cards-null-low",
			{"cards": _card_list(cards["null"])}))
	if not cards["strongest"].is_empty():
		var null_game: bool = str(a["game"]) == "Null"
		lines.append(texts.tr_key("coach-kontra-cards-null-safe" if null_game else "coach-kontra-cards-strongest",
			{"cards": _card_list(cards["strongest"])}))
	lines.append(texts.tr_key("coach-kontra-figures", {"with": int(a["points_with"]),
		"without": int(a["points_without"]), "call": call}))
	match str(a["confidence"]):
		"Clear":
			lines.append(texts.tr_key("coach-kontra-clear"))
		"Uncertain":
			lines.append(texts.tr_key("coach-kontra-uncertain", {"call": call}))
		"Favourite":
			lines.append(texts.tr_key("coach-kontra-favourite"))
		"Provisional":
			lines.append(texts.tr_key("coach-kontra-provisional"))
	if a["known"]:
		lines.append(texts.tr_key("coach-lead-known"))
	return lines

# A Kontra or Re decision of the finished game with a clear value gap.
func _kontra_review_lines(reviews: Array) -> Array[String]:
	var lines: Array[String] = []
	for entry in reviews.slice(0, 3):
		var r: Dictionary = entry["result"]
		var reading := _kontra_reading(r["declarer"], str(r["reason"]), int(r["declarer_percent"]))
		lines.append(texts.tr_key("coach-kontra-review-" + ("say" if r["better_say"] else "no"),
			{"call": _kontra_call_name(r["call"]), "reading": reading}))
	return lines

# The card readings of requested advice, under their heading; empty without one.
func _inferred_lines(view: Dictionary, hints: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	for consideration in hints.get("considerations", []):
		if consideration.has("Reading"):
			lines.append("• " + _reading_line(view, consideration["Reading"]))
	if not lines.is_empty():
		lines.push_front(texts.tr_key("coach-section-inferred"))
	return lines

func _advice_lines(view: Dictionary, advice: Variant) -> Array[String]:
	if advice is String:
		match advice:
			"Computing":
				return [texts.tr_key("coach-status-computing")]
			"NoLesson":
				return [texts.tr_key("coach-status-no-lesson")]
		return []
	var state: String = advice.keys()[0]
	if state == "Unavailable":
		return [texts.tr_key("coach-unavailable-" + str(advice[state]).to_lower())]
	var hints: Dictionary = advice[state]
	var heading: String = texts.tr_key("coach-decision-" + str(hints["decision"]).to_lower()) + " · " \
		+ texts.tr_key("coach-role-" + str(hints["role"]).to_lower())
	var lines: Array[String] = []
	if _has_null_defence(hints):
		# The card and its reason only: the table already names role and turn.
		return _null_defence_lines(hints["null_advice"]["defence"])
	if _has_null_declarer(hints):
		return _null_declarer_lines(hints["null_advice"]["declarer"])
	if hints.get("discard_advice") is Dictionary:
		var discard := _discard_advice_lines(hints["discard_advice"])
		var lost = hints["discard_advice"].get("lost")
		var hope = null
		if lost is Dictionary and lost["hope"] != null:
			var candidate: Dictionary = lost["hope"]["candidate"]
			hope = {"choice": texts.tr_key("coach-lost-choice", {"cards": _mask_cards(int(candidate["cards"])),
				"game": _discard_game(candidate)}), "win": int(lost["hope"]["win_percent"])}
		recommendations.append(discard[0])
		lines.append_array(_warning_lines(hints["discard_advice"].get("shortfall"), lost, hope))
		lines.append_array(discard)
		lines.append(heading)
		return lines
	lines.append(heading)
	if hints.get("null_unclear", false):
		lines.append(texts.tr_key("coach-null-unclear"))
		lines.append_array(_inferred_lines(view, hints))
		return lines
	lines.append(_objective_line(hints["role"], hints["objective"]))
	if state == "Provisional":
		lines.append(texts.tr_key("coach-provisional"))
	var lesson = hints["lesson"]
	if lesson is Dictionary and LESSON_QUESTIONS.has(lesson.keys()[0]):
		lines.append(texts.tr_key("coach-section-lesson"))
		lines.append(texts.tr_key(LESSON_QUESTIONS[lesson.keys()[0]]))
	var facts: Array[String] = []
	for consideration in hints["considerations"]:
		if consideration.has("Known"):
			facts.append("• " + _fact_line(view, consideration["Known"]))
	if not facts.is_empty():
		lines.append(texts.tr_key("coach-section-facts"))
		lines.append_array(facts)
	lines.append_array(_inferred_lines(view, hints))
	var situation = hints["situation"]
	if situation is Dictionary:
		lines.append(texts.tr_key("coach-section-situation"))
		lines.append(_situation_line(situation["situation"]))
		if situation["important"] and hints["status"] == "Complete":
			lines.append(texts.tr_key("coach-important"))
		var contrast = hints.get("card_contrast")
		if contrast is Dictionary and contrast.has("Trick"):
			var trick: Dictionary = contrast["Trick"]
			lines.append(texts.tr_key("coach-contrast-trick-last" if trick["last"] else "coach-contrast-trick", {
				"winning": _card(int(trick["winning"])), "losing": _card(int(trick["losing"])), "current": _card(int(trick["current"]))}))
		elif contrast is Dictionary and contrast.has("Points"):
			var points: Dictionary = contrast["Points"]
			lines.append(texts.tr_key("coach-contrast-points", {"more": _card(int(points["more"])),
				"less": _card(int(points["less"])), "difference": int(points["difference"])}))
		if hints["compare_question"]:
			lines.append(texts.tr_key("coach-question-compare"))
		if hints.get("figures") is Array and view["coach"]["settings"]["show_figures"]:
			lines.append(texts.tr_key("coach-section-figures"))
			_figure_lines(hints, view, lines)
		else:
			lines.append(texts.tr_key("coach-section-options"))
			for option in situation["options"]:
				lines.append("• " + _label(option, int(view["bid"]), view["hand_game"]))
	# What the estimate rests on is developer material (#888).
	if developer and hints.has("basis"):
		var basis: Dictionary = hints["basis"]
		lines.append(texts.tr_key("coach-section-basis"))
		var basis_key := "coach-basis-known" if basis["known"] else ("coach-basis-exact" if basis["enumerated"] else "coach-basis-sampled")
		lines.append(texts.tr_key(basis_key))
		var assumptions := {"UniformHiddenCards": "uniform", "BiddingEvidence": "bidding", "DeclarerModel": "declarer", "KontraModel": "kontra", "DoubleDummyPlay": "double-dummy", "ContinuationPolicy": "policy", "BidAsLimit": "bid-limit", "KnownDeal": "known"}
		for assumption in hints["assumptions"]:
			lines.append("• " + texts.tr_key("coach-assumption-" + assumptions[assumption]))
	return lines

func _has_null_defence(hints: Dictionary) -> bool:
	return hints.get("null_advice") is Dictionary and hints["null_advice"].get("defence") is Dictionary

func _has_null_declarer(hints: Dictionary) -> bool:
	return hints.get("null_advice") is Dictionary and hints["null_advice"].get("declarer") is Dictionary

# No card is marked where the advice says it does not matter.
func _null_equal(advice: Dictionary) -> bool:
	var defence = advice.get("defence")
	var declarer = advice.get("declarer")
	return (defence is Dictionary and defence["why"] is Dictionary and defence["why"].has("Equal")) \
		or (declarer is Dictionary and str(declarer["why"]) == "TakesTrick")

# The card of a Null declarer with its reason (#865): the dangerous suit if
# the reason does not name it, the card, why it, and whether the Null can
# still be lost.
func _null_declarer_lines(advice: Dictionary) -> Array[String]:
	var why = advice["why"]
	var kind: String = why if why is String else why.keys()[0]
	if kind in ["Forced", "TakesTrick"]:
		var only: Array[String] = []
		_recommend(only, _null_declarer_reason(advice))
		return only
	var lines: Array[String] = []
	var named: bool = kind == "ThrowRisk" or (kind == "LeadSafe" and why[kind].get("risky") != null)
	if advice.get("danger") != null and not named and str(advice["outlook"]) != "Safe":
		lines.append(texts.tr_key("null-declarer-danger", {"suit": _suit_name(SUITS_NULL.find(str(advice["danger"])))}))
	_recommend(lines, texts.tr_key("null-defence-play", {"card": _card(int(advice["card"]))}))
	lines.append(_null_declarer_reason(advice))
	var certain: bool = advice["certain"]
	match str(advice["outlook"]):
		"Safe":
			lines.append(texts.tr_key("null-declarer-safe" if certain else "null-declarer-safe-likely"))
		"Lost":
			lines.append(texts.tr_key("null-declarer-lost" if certain else "null-declarer-lost-likely"))
	return lines

# The one sentence behind the declarer's card.
func _null_declarer_reason(advice: Dictionary) -> String:
	var why = advice["why"]
	var kind: String = why if why is String else why.keys()[0]
	var data: Dictionary = {} if why is String else why[kind]
	if kind == "Forced":
		return texts.tr_key("null-defence-forced")
	var args := {}
	if data.has("suit"):
		args["suit"] = _suit_name(SUITS_NULL.find(str(data["suit"])))
	if data.has("over"):
		args["other"] = _card(int(data["over"]))
	if data.has("below"):
		args["count"] = int(data["below"])
	var key := "null-declarer-" + kind.to_snake_case().replace("_", "-")
	if kind == "Over" and not data["lowest"]:
		key += "-higher"
	if kind == "LeadSafe" and data.get("risky") != null:
		args["risky"] = _suit_name(SUITS_NULL.find(str(data["risky"])))
		key += "-risky"
	if kind == "ShedHigh":
		key = "null-defence-shed-high"
	return texts.tr_key(key, args)

# The card of a Null defender with its reason (#864): the declarer's open cards
# first, then the card, why it, and whether the Null can still be beaten.
func _null_defence_lines(defence: Dictionary) -> Array[String]:
	var why = defence["why"]
	var kind: String = why if why is String else why.keys()[0]
	var data: Dictionary = {} if why is String else why[kind]
	var exact: bool = defence["exact"]
	if kind == "Forced":
		return [texts.tr_key("null-defence-forced")]
	if kind == "Equal":
		return [texts.tr_key("null-defence-equal", {"cards": _card_list(_mask_indices(int(data["cards"])))})]
	var lines: Array[String] = []
	var open = defence.get("open")
	if open is Array and kind != "DeclarerVoid":
		var suit := _suit_name(["Kreuz", "Pik", "Herz", "Karo"].find(str(open[0])))
		var ranks: Array[String] = []
		for card in _mask_indices(int(open[1])):
			ranks.append(texts.tr_key("null-defence-rank", {"rank": int(card) % 8}))
		if ranks.is_empty():
			lines.append(texts.tr_key("null-defence-open-none", {"suit": suit}))
		elif ranks.size() <= OPEN_GAP_CARDS:
			var last: String = ranks.pop_back()
			var cards := last if ranks.is_empty() else texts.tr_key("null-defence-and", {"first": ", ".join(ranks), "last": last})
			lines.append(texts.tr_key("null-defence-open", {"suit": suit, "cards": cards}))
	_recommend(lines, texts.tr_key("null-defence-play", {"card": _card(int(defence["card"]))}))
	var args := {}
	if data.has("suit"):
		args["suit"] = _suit_name(["Kreuz", "Pik", "Herz", "Karo"].find(str(data["suit"])))
	for key in ["declarer", "partner"]:
		if data.has(key):
			args["other"] = _card(int(data[key]))
	if data.has("keep"):
		args["keep"] = _card(int(data["keep"]))
	var key := "null-defence-" + kind.to_snake_case().replace("_", "-")
	if data.get("likelihood") != null:
		args["word"] = texts.tr_key("null-defence-word-" + str(data["likelihood"]).to_lower())
		key += "-likely"
	lines.append(texts.tr_key(key, args))
	match str(defence["outlook"]):
		"Holds":
			lines.append(texts.tr_key("null-defence-holds" if exact else "null-defence-holds-likely"))
		"Beating":
			lines.append(texts.tr_key("null-defence-beating" if exact else "null-defence-beating-likely"))
	return lines

# The pickup did not help (#860): said before the recommendation, which is
# either the best chance or openly the cheapest loss.
# An overbid already says that the game is lost and what loses the least (#889),
# so of a lost game (#860) only the other choice with a real chance is added.
func _warning_lines(shortfall: Variant, lost: Variant, hope: Variant) -> Array[String]:
	var lines := _shortfall_lines(shortfall)
	if lines.is_empty() and lost is Dictionary:
		return _lost_lines(lost, hope)
	if hope is Dictionary:
		lines.append(texts.tr_key("coach-lost-hope", hope))
	return lines

func _lost_lines(lost: Dictionary, hope: Variant) -> Array[String]:
	var lines: Array[String] = [texts.tr_key("coach-lost-every" if lost["every"] else "coach-lost-named")]
	if hope is Dictionary:
		lines.append(texts.tr_key("coach-lost-hope", hope))
	lines.append(texts.tr_key("coach-lost-best-chance" if lost["real_chance"] else "coach-lost-cheapest"))
	return lines

func _discard_advice_lines(advice: Dictionary) -> Array[String]:
	var best: Dictionary = advice["best"]
	var lines: Array[String] = [texts.tr_key("coach-discard-recommend", {"cards": _mask_cards(int(best["cards"])), "game": _discard_game(best)})]
	var reasons: Array = best["reasons"]
	lines.append_array(_discard_reason_lines(reasons))
	if reasons.is_empty():
		lines.append(texts.tr_key("coach-discard-no-reason"))
	for other: Dictionary in advice["equal"]:
		lines.append(texts.tr_key("coach-discard-close", {"cards": _mask_cards(int(other["cards"])), "game": _discard_game(other)}))
	return lines

# A trump, Bube or Ass in the Skat is said first why, then what it does.
func _discard_reason_lines(reasons: Array) -> Array[String]:
	var lines: Array[String] = []
	var shown := 2 if not reasons.is_empty() and reasons[0].has("ClearlyBetter") else 1
	for reason: Dictionary in reasons.slice(0, shown):
		var kind: String = reason.keys()[0]
		var data: Dictionary = reason[kind]
		match kind:
			"ClearlyBetter":
				lines.append(texts.tr_key("coach-discard-precious", {"card": _card(int(data["card"]))}))
			"Void":
				lines.append(texts.tr_key("coach-discard-void", {"suit": _suit_name(SUITS[data["suit"]])}))
			"SecuredPoints":
				lines.append(texts.tr_key("coach-discard-points", {"points": int(data["points"])}))
			"GuardedTen":
				lines.append(texts.tr_key("coach-discard-guard", {"ten": _card(int(data["ten"])), "guard": _card(int(data["guard"]))}))
			"LooseTen":
				lines.append(texts.tr_key("coach-discard-loose-ten", {"ten": _card(int(data["ten"]))}))
			"KeptTrumps":
				lines.append(texts.tr_key("coach-discard-trumps", {"count": int(data["count"])}))
			"NullHigher":
				lines.append(texts.tr_key("coach-discard-null", {"card": _card(int(data["card"])), "lower": _card(int(data["lower"]))}))
	return lines

func _discard_game(candidate: Dictionary) -> String:
	return texts.tr_key("game-null-ouvert") if candidate.get("ouvert", false) else _game_name(candidate["game"])

func _objective_line(role: String, objective: Variant) -> String:
	var defender := role == "Defender"
	var suffix := "-defender" if defender else ""
	if objective is Dictionary:
		return texts.tr_key("coach-objective-augen" + suffix, {"target": int(objective["Augen"]["target"])})
	match str(objective):
		"AllTricks":
			return texts.tr_key("coach-objective-all-tricks" + suffix)
		"NoTrick":
			return texts.tr_key("coach-objective-no-trick" + suffix)
	return texts.tr_key("coach-objective-undecided")

func _situation_line(situation: Variant) -> String:
	if situation is Dictionary:
		return texts.tr_key("coach-situation-several", {"count": int(situation["SeveralEqual"]["count"])})
	return texts.tr_key({"Forced": "coach-situation-forced", "OneStandsOut": "coach-situation-one"}
		.get(str(situation), "coach-situation-unclear"))

func _coach_seat_player(view: Dictionary, seat: String) -> String:
	for info in view["players"]:
		if info["seat"] == seat:
			return _player(int(info["player"]))
	return seat

func _popcount(mask: int) -> int:
	var count := 0
	for i in range(32):
		count += (mask >> i) & 1
	return count

func _range_text(range: Dictionary) -> String:
	return str(int(range["low"])) if range["low"] == range["high"] else "%d–%d" % [int(range["low"]), int(range["high"])]

func _fact_line(view: Dictionary, fact: Dictionary) -> String:
	var kind: String = fact.keys()[0]
	var data = fact[kind]
	match kind:
		"Void":
			return texts.tr_key("coach-fact-void", {"player": _coach_seat_player(view, data["seat"]),
				"class": _class_name(data["follow"]), "follow": "trumpf" if data["follow"] is String else "suit"})
		"TrumpsOut":
			return texts.tr_key("coach-fact-trumps-out", {"count": int(data["count"])})
		"AugenWon":
			return texts.tr_key("coach-fact-augen-won", {"declarer": int(data["declarer"]),
				"defenders": int(data["defenders"])})
		"AugenOut":
			return texts.tr_key("coach-fact-augen-out", {"augen": int(data["augen"])})
		"SkatKnown":
			var cards: Array[String] = []
			for i in range(32):
				if int(data["cards"]) & (1 << i):
					cards.append(_card(i))
			return texts.tr_key("coach-fact-skat-known", {"cards": ", ".join(cards)})
		"BidShown":
			return texts.tr_key("coach-fact-bid-shown", {"player": _coach_seat_player(view, data["seat"]),
				"value": int(data["value"])})
		"KontraEligible":
			return texts.tr_key("coach-fact-kontra-eligible", {"player": _coach_seat_player(view, data["seat"])})
		"TrumpfSets":
			return texts.tr_key("coach-fact-trumpf-unseen", {"count": _popcount(int(data["unseen"]))})
		"Structure":
			return texts.tr_key("coach-fact-structure", {"game": _game_name(data["game"]),
				"count": _popcount(int(data["trumpf"]))})
		"GameValues":
			var ranges: Array[String] = []
			for key in ["plain", "hand", "ouvert", "hand_ouvert"]:
				if data[key] is Dictionary:
					ranges.append(_range_text(data[key]))
			return texts.tr_key("coach-fact-game-values", {"game": _game_name(data["game"]),
				"value": ", ".join(ranges)})
		"Commitment":
			return texts.tr_key("coach-fact-commitment", {"value": int(data["value"])})
	return kind

func _reading_line(view: Dictionary, reading: Dictionary, past := false) -> String:
	var place = reading["place"]
	var where := texts.tr_key("coach-reading-in-skat") if place is String else texts.tr_key("coach-reading-at-player", {"player": _coach_seat_player(view, place["Seat"])})
	var cause = reading["cause"]
	var because := texts.tr_key("coach-reading-because-counting")
	if cause is Dictionary:
		var kind: String = cause.keys()[0]
		var data: Dictionary = cause[kind]
		var player := _coach_seat_player(view, data["seat"])
		match kind:
			"Void":
				because = texts.tr_key("coach-reading-because-void", {"player": player})
			"Bid":
				because = texts.tr_key("coach-reading-because-bid", {"player": player, "value": int(data["value"])})
			"Pass":
				because = texts.tr_key("coach-reading-because-pass", {"player": player, "value": int(data["value"])})
			"Declarer":
				because = texts.tr_key("coach-reading-because-declarer", {"player": player})
			"Druecken":
				because = texts.tr_key("coach-reading-because-druecken", {"player": player})
			"Play":
				var shown = data["signal"]
				var played := int(data["card"])
				if shown is Dictionary:
					# Null: a card played under the trick.
					because = texts.tr_key("coach-reading-because-under", {"player": player,
						"over": _card(int(shown["Under"]["over"])), "card": _card(int(reading["card"]))})
				elif shown is String and shown == "Throw":
					because = texts.tr_key("coach-reading-because-throw", {"player": player,
						"played": _card(played), "suit": _suit_name(played / 8)})
				else:
					var suffix: String = {"Schmier": "schmier", "NoSchmier": "noschmier", "Discard": "discard"}[shown]
					because = texts.tr_key("coach-reading-because-" + suffix, {"player": player, "played": _card(played)})
	elif cause == "Kontra":
		because = texts.tr_key("coach-reading-because-kontra")
	var key: String = {"Certain": "coach-reading-certain", "VeryLikely": "coach-reading-very-likely"}.get(str(reading["likelihood"]), "coach-reading-rather")
	if past:
		key = "coach-reading-past-certain" if str(reading["likelihood"]) == "Certain" else "coach-reading-past-very-likely"
	return texts.tr_key(key, {"card": _card(int(reading["card"])), "where": where, "because": because})

func _note_line(last: Dictionary) -> String:
	var keys := {"Good": "coach-note-good", "AboutEqual": "coach-note-about-equal",
		"SomewhatWeaker": "coach-note-somewhat-weaker", "ClearlyWeaker": "coach-note-clearly-weaker",
		"Forced": "coach-note-forced", "Uncertain": "coach-note-uncertain"}
	var note = last["note"]
	var judged := texts.tr_key(keys[note] if note is String else "coach-note-computing")
	var line := texts.tr_key("coach-note", {"action": _label(last["action"], int(last["bid"]), last["hand_game"]),
		"note": judged})
	if last.get("better") == null:
		return line
	var reading = last.get("reading")
	var reason := ""
	# A reading that names the location replaces the "no single reason" line.
	if reading == null or last["why"].get("Card") != null or last["why"].has("Null"):
		reason = _better_reason(last)
	line += " " + texts.tr_key("coach-note-better", {"best": _label(last["better"], int(last["bid"]), last["hand_game"]),
		"reason": reason}).strip_edges()
	return line

# The reading mistake right after the move (#834), under the review's condition.
func _note_reading_line(view: Dictionary, last: Dictionary) -> String:
	return texts.tr_key("coach-reading-note", {"line": _reading_line(view, last["reading"], true)})

# The reason behind the better choice of the last move (#812), one sentence
# tied to the cards.
func _better_reason(last: Dictionary) -> String:
	var why: Dictionary = last["why"]
	var kind: String = why.keys()[0]
	var data: Variant = why[kind]
	var best := _label(last["better"], int(last["bid"]), last["hand_game"])
	match kind:
		"Card":
			return _card_reason(data) if data != null else texts.tr_key("coach-why-card-unknown", {"best": best})
		"Null":
			return _null_declarer_reason(data)
		"Discard":
			return _discard_reason(data, best)
		"Advice":
			return _advice_reason(data, last["action"])
		"Kontra":
			return _kontra_reading(data["declarer"], str(data["reason"]), int(data["declarer_percent"]))
	return _hand_reason(data)

func _hand_reason(facts: Dictionary) -> String:
	return texts.tr_key("coach-why-hand", {"jacks": int(facts["jacks"]), "aces": int(facts["aces"]),
		"length": int(facts["length"]), "suit": _suit_name(SUITS[facts["suit"]])})

func _discard_reason(candidate: Dictionary, best: String) -> String:
	var lines := _discard_advice_lines({"best": candidate, "equal": []})
	if candidate["reasons"].is_empty():
		return texts.tr_key("coach-why-discard-unknown", {"best": best})
	return lines[1]

# One reason of the hand's advice: the losers while bidding, Hand against
# pickup, or the cards behind the announced game. A weak hand is said as such
# after the reason for the better choice.
func _advice_reason(advice: Dictionary, chosen: Variant) -> String:
	var a: Dictionary = advice["Declaration"] if advice.has("Declaration") else advice["Bidding"]
	var reason := ""
	if advice.has("Declaration"):
		reason = _overannounced_reason(a, chosen)
		# A weak hand's own game is no argument against a bolder announcement.
		if reason.is_empty():
			reason = _declaration_reason(a)
		elif not a["weak"]:
			reason += " " + _declaration_reason(a)
		var missing := _no_game_reason(a, chosen)
		if not missing.is_empty():
			reason += " " + missing
	elif str(chosen) in ["Hand", "TakeSkat"]:
		# No comparison of tiny win chances for a weak hand.
		if a["weak"]:
			reason = texts.tr_key("coach-why-weak-hand" if a["hand"] else "coach-why-weak-pickup")
		else:
			reason = _bidding_reason(a)
	elif int(a["limit"]) == 0:
		return texts.tr_key("godot-bidding-advice-pass", {"reason": _pass_reason(a["game"], a["facts"])})
	# The weak-hand sentence below names the same losers (#884).
	elif not (a["weak"] and a.get("series") == null and int(a["losers"]) != 0):
		reason = _bidding_losers_line(a)
	# The weak-hand sentence argues from the single game's average; where the
	# series standing changes the advice it would speak against it (#886).
	if not a["weak"] or a.get("series") != null:
		return reason
	var losers: Array = []
	for i in range(32):
		if int(a["losers"]) & (1 << i):
			losers.append(i)
	var weak := texts.tr_key("coach-why-weak-no-losers") if losers.is_empty() \
		else texts.tr_key("coach-why-weak", {"cards": _card_list(losers)})
	return weak if reason.is_empty() else reason + " " + weak

# The advice describes only the better game's cards. Where that says nothing
# about the chosen game (a weak hand, or one suit against another), say so
# instead of inventing a comparison. A Schneider or Schwarz too many is itself
# a reason against the chosen announcement.
func _no_game_reason(a: Dictionary, chosen: Variant) -> String:
	if not (chosen is Dictionary and chosen.has("Announce")):
		return ""
	var made: Dictionary = chosen["Announce"]
	var better: Dictionary = a["announcement"]
	var suits: bool = made["game"] is Dictionary and better["game"] is Dictionary
	if str(made["game"]) == str(better["game"]) or not (a["weak"] or suits) \
			or (made["schneider"] and not better["schneider"]) or (made["schwarz"] and not better["schwarz"]):
		return ""
	return texts.tr_key("coach-why-no-game-reason", {"best": _game_name(better["game"]), "chosen": _game_name(made["game"])})

# What the chosen announcement demands beyond the better one, if anything.
func _overannounced_reason(a: Dictionary, chosen: Variant) -> String:
	if not (chosen is Dictionary and chosen.has("Announce")):
		return ""
	var made: Dictionary = chosen["Announce"]
	var better: Dictionary = a["announcement"]
	var keys := {"schwarz": "coach-why-announced-schwarz", "schneider": "coach-why-announced-schneider",
		"ouvert": "coach-why-announced-ouvert"}
	for level: String in keys:
		if made[level] and not better[level]:
			return texts.tr_key(keys[level])
	return ""

func _declaration_reason(a: Dictionary) -> String:
	var reason = a["reason"]
	var game = a["announcement"]["game"]
	if reason is String:
		return texts.tr_key("godot-declaration-advice-reason-null-safe")
	var kind: String = reason.keys()[0]
	var data: Dictionary = reason[kind]
	match kind:
		"Grand":
			return texts.tr_key("godot-declaration-advice-reason-grand", {"jacks": int(data["jacks"]), "aces": int(data["aces"])})
		"Trumps":
			return texts.tr_key("godot-declaration-advice-reason-trumps", {"game": _game_name(game),
				"trumps": int(data["trumps"]), "jacks": int(data["jacks"])})
	return texts.tr_key("godot-declaration-advice-reason-null-risk", {"losers": int(data["losers"])})

# The end-of-game decisions are listed once, by the post-game review (#812);
# here only the progress of the comparisons it still waits for.
func _debriefing_lines(debriefing: Variant) -> Array[String]:
	var lines: Array[String] = []
	if debriefing != null and debriefing.has("Computing"):
		lines.append(texts.tr_key("coach-debriefing-title"))
		lines.append(texts.tr_key("coach-debriefing-computing", {"count": int(debriefing["Computing"]["remaining"])}))
	return lines

# Post-game review (#735): the costliest clear card gaps, ranked by the
# session. Reasons describe patterns in hypothetical lines, never the hidden
# hands; counts and costs are sampled model figures, no claim about mastery.
# `kontra` are the Kontra and Re gaps listed after these lines: they are clear
# mistakes, so no line may say there was none or nothing to judge (#892).
func _post_game_lines(post_game: Variant, kontra: Array = []) -> Array[String]:
	var lines: Array[String] = []
	if not post_game is Dictionary:
		return lines
	var items: Array = post_game["items"]
	lines.append_array(_overbid_lines(post_game))
	if items.is_empty() and kontra.is_empty():
		if not lines.is_empty():
			return lines
		if int(post_game["analysed"]) > 0:
			lines.append(texts.tr_key("coach-post-game-none"))
		else:
			lines.append(texts.tr_key("coach-post-game-unavailable"))
		return lines
	lines.append(texts.tr_key("coach-post-game-title"))
	# What one item has said, a later one does not repeat (#884).
	var said := {}
	for index in range(items.size()):
		for line in _post_game_item_lines(index + 1, items[index], said):
			var fresh := ""
			for part in coach_pages.sentences(line):
				if not said.has(part[1]):
					said[part[1]] = true
					fresh += part[1] if fresh.is_empty() else part[0] + part[1]
			if not fresh.is_empty():
				lines.append(fresh)
	return lines

# The bidding step the overbid block names itself: none when a listed decision
# already names a bid above the limit, so it is said once and with one figure.
func _overbid_step(post_game: Variant) -> Variant:
	if not post_game is Dictionary or not post_game.get("overbid") is Dictionary \
			or post_game["items"].any(func(i): return str(i.get("detector", "")) == "bid-over-limit"):
		return null
	return post_game["overbid"]["step"]

# A game lost as überreizt (#889): what it was worth and the own bidding step
# that committed to more, said before the listed decisions.
func _overbid_lines(post_game: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	var overbid = post_game.get("overbid")
	if not overbid is Dictionary:
		return lines
	lines.append(texts.tr_key("coach-overbid-title", {"bid": int(overbid["bid"]),
		"game": _game_name(overbid["game"]), "value": int(overbid["value"])}))
	var step = _overbid_step(post_game)
	if step == null:
		return lines
	var params := {"step": int(step["value"]), "limit": int(step["limit"]), "game": _game_name(step["game"])}
	var key := "coach-overbid-over"
	if int(step["limit"]) == 0:
		key += "-none"
	elif int(step["value"]) <= int(step["limit"]):
		# Another listed decision after the bidding explains the loss: the Skat
		# is not blamed then.
		var chose: bool = post_game["items"].any(func(i):
			return i.get("discard") is Dictionary or str(i.get("detector", "")) in ["declaration-game", "declaration-announcement"])
		key = "coach-overbid-risk" + ("-chose" if chose else "-hand" if overbid["hand"] else "")
	lines.append(texts.tr_key(key, params))
	return lines

# One listed decision: what was chosen, what is better and why. `said` holds
# the sentences of the items before it.
func _post_game_item_lines(rank: int, item: Dictionary, said := {}) -> Array[String]:
	var lines: Array[String] = []
	var context: Dictionary = item["context"]
	var chosen := _label(context["action"], int(context["bid"]), context["hand_game"])
	if item.get("advice") is Dictionary:
		lines.append_array(_pre_play_item_lines(rank, item, item["advice"]))
		return lines
	var weight := _weight(float(item["cost"]))
	if item.get("alternative") != null:
		var other := _label(item["alternative"], int(context["bid"]), context["hand_game"])
		lines.append(texts.tr_key("coach-post-game-bid-item", {"rank": rank, "chosen": chosen, "best": other,
			"reason": _hand_reason(item["facts"]), "weight": weight}))
		return lines
	if item.get("discard") is Dictionary:
		var best := _label({"Discard": item["discard"]["cards"]}, int(context["bid"]), context["hand_game"])
		lines.append(texts.tr_key("coach-post-game-discard-item", {"rank": rank, "chosen": chosen, "best": best,
			"game": _discard_game(item["discard"]), "reason": _discard_reason(item["discard"], best), "weight": weight}))
		return lines
	var reason := _card_reason(item["reason"], _card(int(item["better"])))
	var mistake := ""
	if item.get("reading") is Dictionary:
		# The location was clear then: name it as a reading mistake (#793).
		var seats: Array = []
		for index in range(context["seats"].size()):
			seats.append({"seat": context["seats"][index], "player": index})
		var cards := {"better": _card(int(item["better"])), "chosen": _card(int(context["action"]["Play"]))}
		mistake = texts.tr_key("coach-reading-mistake",
			cards.merged({"line": _reading_line({"players": seats}, item["reading"], true)}))
		# The sentences after the location lean on it (#884): where an earlier
		# item has named the same reading, say it in one that stands alone.
		if said.has(coach_pages.sentences(mistake)[0][1]):
			mistake = texts.tr_key("coach-reading-mistake-again",
				cards.merged({"card": _card(int(item["reading"]["card"]))}))
		if item["reason"] == null:
			reason = ""
	elif item.get("null") is Dictionary:
		reason = _null_declarer_reason(item["null"])
	elif item["reason"] == null:
		reason = texts.tr_key("coach-why-card-unknown", {"best": _card(int(item["better"]))})
	lines.append(texts.tr_key("coach-post-game-item", {"rank": rank, "trick": _post_game_trick(item), "chosen": chosen,
		"best": _card(int(item["better"])), "reason": reason, "weight": _weight(float(item["cost"]))}).strip_edges().replace("  ", " "))
	if mistake != "":
		lines.append(mistake)
	return lines

# What the first page of a review holds (#830): its title and the first item
# with the better choice and the reason. A bidding, Hand or declaration reason
# goes on to losers and counts; its first sentence names the reason.
func _review_lead(post_game: Variant, kontra: Array) -> String:
	if not post_game is Dictionary:
		return ""
	var overbid := _overbid_lines(post_game)
	# With the step named, or nothing else listed, the overbid block is the lead.
	if _overbid_step(post_game) != null \
			or (post_game["items"].is_empty() and not overbid.is_empty()):
		return "\n".join(overbid)
	if post_game["items"].is_empty():
		if kontra.is_empty():
			return ""
		return "\n".join(_post_game_lines(post_game, kontra) + _kontra_review_lines(kontra.slice(0, 1)))
	var first: Dictionary = post_game.duplicate()
	first["items"] = [post_game["items"][0]]
	# The overbid lines come from the whole list, the first item alone.
	first.erase("overbid")
	var lines := _post_game_lines(first)
	if first["items"][0].get("advice") is Dictionary:
		lines[-1] = coach_pages.sentences(lines[-1])[0][1]
	return "\n".join(overbid + lines)

# A clear bidding, Hand or declaration gap (#760): the chosen and the better
# bid limit, Hand decision or announcement, then the reason and the losers
# the advice of the hand names while bidding and declaring.
func _pre_play_item_lines(rank: int, item: Dictionary, advice: Dictionary) -> Array[String]:
	var context: Dictionary = item["context"]
	var params := {"rank": rank, "chosen": _label(context["action"], int(context["bid"]), context["hand_game"]),
		"weight": _weight(float(item["cost"]))}
	var detector: String = item["detector"]
	var lines: Array[String] = []
	if advice.has("Bidding"):
		var a: Dictionary = advice["Bidding"]
		params["game"] = _game_name(a["game"])
		params["limit"] = int(a["limit"])
		var key := "coach-post-game-pre-" + detector
		if detector == "bid-over-limit":
			# The bid value reached, not the button label.
			params["chosen"] = int(context["action"]["Bid"]) if context["action"] is Dictionary else int(context["bid"])
			if int(a["limit"]) == 0:
				key += "-none"
		lines.append(texts.tr_key(key, params))
		# The standings are the reason where they change the advice (#886); the
		# single-game reasons would argue from the average.
		if a.get("series") != null:
			lines.append_array(_series_advice_lines(a["series"], params["game"], int(a["win_percent"])))
			# "The Skat brings little" is no argument where picking up wins
			# clearly more often in a single game.
			var other = a["other_mode_percent"]
			if detector in ["hand-missed", "hand-unneeded"] \
					and not (a["hand"] and other != null and int(other) - int(a["win_percent"]) >= 5):
				lines.append(_advice_reason(advice, "Hand"))
		else:
			lines.append(_advice_reason(advice, "Hand" if detector in ["hand-missed", "hand-unneeded"] else "Bid"))
	else:
		var a: Dictionary = advice["Declaration"]
		params["chosen"] = _announcement_name(context["action"]["Announce"], a["hand"])
		params["best"] = _announcement_name(item["alternative"]["Announce"], a["hand"])
		lines.append(texts.tr_key("coach-post-game-pre-" + detector, params))
		# Why the standings call for it, as the advice says while playing.
		if a.get("series") != null:
			lines.append_array(_series_advice_lines(a["series"], params["best"], int(a["win_percent"])))
		# The better game and why, without the value table of the advice.
		lines.append(_advice_reason(advice, context["action"]))
	return lines

# How costly a mistake was, in words: the figure behind it is an estimate.
func _weight(cost: float) -> String:
	return texts.tr_key("coach-weight-very" if cost >= 50.0 else "coach-weight-costly" if cost >= 25.0 else "coach-weight-some")

func _post_game_trick(item: Dictionary) -> int:
	return int(item["context"]["tricks"].size()) + 1

# Format supported model patterns for both review and requested advice.
func _card_reason(reason: Variant, better: String = "") -> String:
	var detail := texts.tr_key("coach-card-reason-unknown")
	if reason is String:
		var keys := {"DrawTrump": "coach-card-draw", "SaveTrump": "coach-card-save-trump",
			"FeedPartner": "coach-card-feed", "Cut": "coach-card-cut", "NullPartner": "coach-card-null-partner"}
		if keys.has(reason):
			detail = texts.tr_key(keys[reason])
	elif reason is Dictionary:
		if reason.has("GuardTen"):
			detail = texts.tr_key("coach-card-guard", {"card": _card(int(reason["GuardTen"]["ten"]))})
		elif reason.has("SaveAce"):
			detail = texts.tr_key("coach-card-save-ace", {"card": _card(int(reason["SaveAce"]["ace"]))})
		elif reason.has("LeadThrough"):
			detail = texts.tr_key("coach-card-lead-through", {"card": _card(int(reason["LeadThrough"]["card"])),
				"top": _card(int(reason["LeadThrough"]["top"]))})
		elif reason.has("ShortWay"):
			detail = texts.tr_key("coach-card-short-way", {"card": _card(int(reason["ShortWay"]["card"])),
				"top": _card(int(reason["ShortWay"]["top"]))})
		elif reason.has("LeadInto"):
			detail = texts.tr_key("coach-card-lead-into", {"card": _card(int(reason["LeadInto"]["card"])),
				"ass": _card(int(reason["LeadInto"]["ass"])), "ten": _card(int(reason["LeadInto"]["ten"]))})
		elif reason.has("TakeTrick") or reason.has("PartnerTrick") or reason.has("SpareAugen") \
				or reason.has("KeepCard") or reason.has("BetterTrick") or reason.has("LaterTrick") \
				or reason.has("NullAvoidTrick") or reason.has("NullForceTrick"):
			var general := {"TakeTrick": "coach-card-take-trick", "PartnerTrick": "coach-card-partner-trick",
				"SpareAugen": "coach-card-spare-augen", "KeepCard": "coach-card-keep-card",
				"BetterTrick": "coach-card-better-trick", "LaterTrick": "coach-card-later-trick",
				"NullAvoidTrick": "coach-card-null-avoid-trick", "NullForceTrick": "coach-card-null-force-trick"}
			for name in general:
				if reason.has(name):
					detail = texts.tr_key(general[name], {"card": _card(int(reason[name]["card"]))})
		elif reason.has("CountPoints"):
			detail = texts.tr_key("coach-card-count" if better == "" else "coach-card-count-card",
				{"card": better, "target": int(reason["CountPoints"]["target"]),
				"needed": int(reason["CountPoints"]["needed"])})
		elif reason.has("NullKeepGuard"):
			detail = texts.tr_key("coach-card-null-guard", {"guard": _card(int(reason["NullKeepGuard"]["guard"])),
				"high": _card(int(reason["NullKeepGuard"]["high"]))})
		elif reason.has("NullShedHigh"):
			detail = texts.tr_key("coach-card-null-shed", {"low": _card(int(reason["NullShedHigh"]["low"]))})
		elif reason.has("NullLeadShort"):
			detail = texts.tr_key("coach-card-null-short", {"count": int(reason["NullLeadShort"]["count"])})
		elif reason.has("NullStayUnder"):
			detail = texts.tr_key("coach-card-null-under", {"higher": _card(int(reason["NullStayUnder"]["higher"]))})
	return detail

# One link per listed decision: opens the finished game's recording at it.
func _post_game_links(post_game: Variant) -> void:
	var box := %PostGameLinks
	var items: Array = post_game["items"] if post_game is Dictionary else []
	var step = _overbid_step(post_game)
	# A listed decision at the same step already links there.
	if step is Dictionary and items.any(func(i): return int(i["actions"]) == int(step["actions"])):
		step = null
	var key := texts.language
	if step is Dictionary:
		key += "|overbid%d" % int(step["actions"])
	for item in items:
		key += "|%d" % int(item["actions"])
	if box.has_meta("key") and box.get_meta("key") == key:
		return
	box.set_meta("key", key)
	for child in box.get_children():
		box.remove_child(child)
		child.queue_free()
	if step is Dictionary:
		var bid_link := Button.new()
		bid_link.name = "PostGameLinkOverbid"
		bid_link.text = texts.tr_key("coach-overbid-link")
		bid_link.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		bid_link.pressed.connect(_post_game_open.bind(int(step["actions"])))
		box.add_child(bid_link)
	var rank := 0
	for item in items:
		rank += 1
		var link := Button.new()
		link.name = "PostGameLink%d" % rank
		if item.get("advice") is Dictionary:
			var link_key: String = {"bid-over-limit": "coach-post-game-bid-link", "bid-passed-playable": "coach-post-game-bid-link",
				"hand-missed": "coach-post-game-pre-hand-link", "hand-unneeded": "coach-post-game-pre-hand-link",
				"declaration-game": "coach-post-game-pre-declaration-link",
				"declaration-announcement": "coach-post-game-pre-declaration-link"}[str(item["detector"])]
			link.text = texts.tr_key(link_key, {"rank": rank})
		elif item.get("alternative") != null:
			link.text = texts.tr_key("coach-post-game-bid-link", {"rank": rank})
		elif item.get("discard") is Dictionary:
			link.text = texts.tr_key("coach-post-game-discard-link", {"rank": rank})
		else:
			link.text = texts.tr_key("coach-post-game-link", {"rank": rank, "trick": _post_game_trick(item)})
		link.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		link.pressed.connect(_post_game_open.bind(int(item["actions"])))
		box.add_child(link)
	box.visible = box.get_child_count() > 0

func _post_game_open(actions: int) -> void:
	var error: String = app.open_current_recording(actions)
	if error != "":
		$RecordingError.dialog_text = texts.tr_key("record-error-io")
		$RecordingError.popup_centered.call_deferred()
		return
	replay_active = true
	replay_index = actions
	_replay_show()
	_replay_coach_show()
	_replay_popup()

# The model's judgement of the chosen option, unrated when there is none.
func _chosen_line(review: Dictionary) -> String:
	var chosen: Dictionary = review["chosen"]
	var action := _label(chosen["action"], int(review["bid"]), review["hand_game"])
	var best := ""
	if review["best"] is Dictionary:
		best = _label(review["best"]["action"], int(review["bid"]), review["hand_game"])
	var id := "coach-moment-chosen-unrated"
	if review["status"] == "Complete":
		id = {"Best": "coach-moment-chosen-best", "Equivalent": "coach-moment-chosen-equivalent",
			"Worse": "coach-moment-chosen-worse", "Weak": "coach-moment-chosen-weak"}.get(
			str(chosen["judgement"]), id)
	else:
		id = "coach-moment-chosen-provisional"
	if best == "" and id != "coach-moment-chosen-best":
		id = "coach-moment-chosen-unrated"
	return texts.tr_key(id, {"action": action, "best": best})

func _class_name(follow: Variant) -> String:
	if follow is Dictionary:
		return _suit_name(SUITS[follow["Farbe"]])
	return texts.tr_key("quiz-class-trumpf")

func _suit_name(index: int) -> String:
	var keys := ["suit-eichel", "suit-laub", "suit-herz", "suit-schellen"] if deck == "german" else ["suit-kreuz", "suit-pik", "suit-herz", "suit-karo"]
	return texts.tr_key(keys[index])

func _aid_lines(aid: Dictionary) -> Array[String]:
	var lines: Array[String] = [texts.tr_key("aid-played", {"count": aid["played"].size()})]
	if not aid["played"].is_empty():
		var cards: Array[String] = []
		for card in aid["played"]:
			cards.append(_card(int(card)))
		lines.append(texts.tr_key("aid-played-cards", {"cards": ", ".join(cards)}))
	var trumpf = aid["trumpf"]
	if trumpf is Dictionary:
		lines.append(texts.tr_key("aid-trumpf", {"outside": int(trumpf["outside"]),
			"total": int(trumpf["total"]), "own": int(trumpf["own"]), "played": int(trumpf["played"])}))
		if int(trumpf["discarded"]) > 0:
			lines.append(texts.tr_key("aid-trumpf-discard", {"discarded": int(trumpf["discarded"])}))
		if trumpf["skat_unknown"]:
			lines.append(texts.tr_key("aid-trumpf-skat"))
	elif aid["game"] != null:
		lines.append(texts.tr_key("aid-trumpf-null"))
	else:
		lines.append(texts.tr_key("aid-trumpf-later"))
	var augen: Dictionary = aid["augen"]
	if augen["declarer"] != null and augen["defenders"] != null:
		lines.append(texts.tr_key("aid-augen", {"declarer": int(augen["declarer"]),
			"defenders": int(augen["defenders"])}))
	else:
		lines.append(texts.tr_key("aid-augen-later"))
	lines.append(texts.tr_key("aid-augen-outstanding", {"count": int(augen["outstanding"])}))
	if augen["skat"] != null:
		lines.append(texts.tr_key("aid-augen-skat", {"count": int(augen["skat"])}))
	lines.append(texts.tr_key("aid-voids"))
	var any_void := false
	for player in [1, 2]:
		var voids: Dictionary = aid["voids"][player]
		var classes: Array[String] = []
		if voids["trumpf"]:
			classes.append(texts.tr_key("aid-void-trumpf"))
		for suit in range(4):
			if voids["suits"][suit]:
				classes.append(_suit_name(suit))
		if not classes.is_empty():
			any_void = true
			lines.append(texts.tr_key("aid-void-line", {"player": _player(player),
				"classes": ", ".join(classes)}))
	if not any_void:
		lines.append(texts.tr_key("aid-void-none"))
	return lines

func _question_text(question: Variant) -> String:
	if question is String:
		return texts.tr_key("quiz-q-trumpf")
	if question.has("AugenWon"):
		return texts.tr_key("quiz-q-augen-declarer" if question["AugenWon"]["declarer"] else "quiz-q-augen-defenders")
	if question.has("ClassPlayed"):
		return texts.tr_key("quiz-q-played", {"class": _class_name(question["ClassPlayed"]["class"])})
	return texts.tr_key("quiz-q-voids", {"class": _class_name(question["ProvenVoids"]["class"])})

# The exact answer as skat-app derived it; nothing is computed from hidden cards.
func _expected(derivation: Dictionary) -> int:
	if derivation.has("TrumpfOutside"):
		return int(derivation["TrumpfOutside"]["outside"])
	if derivation.has("AugenWon"):
		return int(derivation["AugenWon"]["augen"])
	if derivation.has("ClassPlayed"):
		return int(derivation["ClassPlayed"]["played"])
	return derivation["ProvenVoids"]["seats"].count(true)

func _derivation_lines(derivation: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	if derivation.has("TrumpfOutside"):
		var t: Dictionary = derivation["TrumpfOutside"]
		lines.append(texts.tr_key("quiz-why-trumpf", {"total": int(t["total"]), "own": int(t["own"]),
			"played": int(t["played"]), "discarded": int(t["discarded"]), "outside": int(t["outside"])}))
		if t["skat_unknown"]:
			lines.append(texts.tr_key("quiz-why-trumpf-skat"))
	elif derivation.has("AugenWon"):
		var a: Dictionary = derivation["AugenWon"]
		lines.append(texts.tr_key("quiz-why-augen", {"augen": int(a["augen"]), "other": int(a["other"])}))
	elif derivation.has("ClassPlayed"):
		var c: Dictionary = derivation["ClassPlayed"]
		lines.append(texts.tr_key("quiz-why-played", {"class": _class_name(c["class"]),
			"size": int(c["size"]), "played": int(c["played"]), "unplayed": int(c["unplayed"])}))
	else:
		var v: Dictionary = derivation["ProvenVoids"]
		lines.append(texts.tr_key("quiz-why-voids", {"class": _class_name(v["class"]),
			"count": _expected(derivation)}))
	return lines

func _feedback_lines(feedback: Dictionary) -> Array[String]:
	var expected := _expected(feedback["derivation"])
	var outcome = feedback["outcome"]
	var lines: Array[String] = []
	if outcome is Dictionary:
		lines.append(texts.tr_key("quiz-incorrect", {"given": int(outcome["Incorrect"]["given"]), "expected": expected}))
	elif outcome == "Correct":
		lines.append(texts.tr_key("quiz-correct", {"expected": expected}))
	else:
		lines.append(texts.tr_key("quiz-skipped", {"expected": expected}))
	lines.append_array(_derivation_lines(feedback["derivation"]))
	return lines

# Guided dialogue and live Abstich question (D-64, #131, #13): the session owns
# every step, answer and piece of evidence; this only words the permitted views
# and sends the learner's explicit responses. Neither ever plays a card.
func _show_dialogue(view: Dictionary, holding: bool) -> bool:
	var guided = JSON.parse_string(app.guided())
	var abstich = JSON.parse_string(app.live_abstich())
	var plays: Array = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
	var entry: bool = not view["opponent_to_move"] and not holding \
		and not view["legal_actions"].is_empty() and guided == null and abstich == null
	%DialogueEntry.visible = entry
	# The questions sit in a folded group so the coach column keeps its message
	# and advice in view without a scroll bar (#734).
	%EntryFold.visible = entry
	%EntryFold.title = texts.tr_key("coach-questions")
	%DialogueEntry/Guided.text = texts.tr_key("guided-start")
	# The declarer's Farbspiel opening lead has the requested recommendation
	# instead of the developer-only bot-rule dialogue (#720, #725).
	%DialogueEntry/Guided.visible = developer_guided and not view["coach"].get("opening_lead", false)
	var asks_partner: bool = view["declarer"] != null and int(view["declarer"]) != 0 \
		and view["current_trick"].size() == 1 and int(view["current_trick"][0]["player"]) == int(view["declarer"])
	var asks_lead: bool = view["declarer"] != null and int(view["declarer"]) != 0 and view["current_trick"].size() == 2
	var asks_null: bool = view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary \
		and str(view["contract"]["game"]) == "Null" and not view["contract"]["ouvert"] and view["current_trick"].size() < 2
	var last_seat: bool = view["declarer"] != null and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" \
		and not view["contract"]["ouvert"] and view["current_trick"].size() == 2
	%DialogueEntry/HandValue.text = texts.tr_key("godot-live-hand-value-start")
	%DialogueEntry/HandValue.visible = view["phase"] == "Reizen"
	var announcing: bool = view["phase"] == "Ansage" and view["declarer"] != null and int(view["declarer"]) == 0
	%DialogueEntry/BidAdvice.text = texts.tr_key("godot-declaration-advice-start" if announcing else "godot-bidding-advice-start")
	%DialogueEntry/BidAdvice.visible = view["phase"] == "Reizen" or announcing
	%DialogueEntry/Discard.text = texts.tr_key("godot-live-discard-start")
	%DialogueEntry/Discard.visible = view["phase"] == "Druecken"
	%DialogueEntry/Augen.text = texts.tr_key("godot-augen-start")
	%DialogueEntry/Augen.visible = last_seat
	%DialogueEntry/Safety.text = texts.tr_key("godot-trick-safety-start")
	%DialogueEntry/Safety.visible = view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary \
		and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] and view["current_trick"].size() < 2
	%DialogueEntry/Standing.text = texts.tr_key("godot-live-standing-start")
	%DialogueEntry/Standing.visible = %DialogueEntry/Safety.visible and view["current_trick"].is_empty()
	%DialogueEntry/Standing.disabled = plays.size() < 2
	%DialogueEntry/AugenTarget.text = texts.tr_key("godot-live-target-start")
	%DialogueEntry/AugenTarget.visible = view["declarer"] != null and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" \
		and not view["contract"]["ouvert"] and view["current_trick"].is_empty() and int(view["tricks_played"]) > 0
	%DialogueEntry/AugenTarget.disabled = plays.size() < 2
	%DialogueEntry/TrumpfRange.text = texts.tr_key("godot-live-range-start")
	%DialogueEntry/TrumpfRange.visible = view["declarer"] != null and int(view["declarer"]) != 0 and view["contract"] is Dictionary \
		and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] and view["current_trick"].is_empty()
	%DialogueEntry/TrumpfRange.disabled = plays.size() < 2
	%DialogueEntry/PartnerLead.text = texts.tr_key("godot-partner-lead-start")
	%DialogueEntry/PartnerLead.visible = view["declarer"] != null and int(view["declarer"]) != 0 and view["contract"] is Dictionary \
		and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] and view["current_trick"].is_empty()
	%DialogueEntry/PartnerLead.disabled = plays.size() < 2
	%DialogueEntry/NullExposure.text = texts.tr_key("godot-live-null-exposure-start")
	%DialogueEntry/NullExposure.visible = asks_null and view["current_trick"].is_empty()
	%DialogueEntry/NullExposure.disabled = plays.size() < 2
	%DialogueEntry/PublicReading.text = texts.tr_key("godot-live-reading-start")
	%DialogueEntry/PublicReading.visible = view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" \
		and not view["contract"]["ouvert"] and view["current_trick"].is_empty() and int(view["tricks_played"]) >= 1
	%DialogueEntry/PublicReading.disabled = plays.size() < 2
	%DialogueEntry/FollowSuit.text = texts.tr_key("godot-live-follow-start")
	%DialogueEntry/FollowSuit.visible = view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" \
		and not view["contract"]["ouvert"] and view["current_trick"].is_empty() and _side_lead(view["contract"]["game"], plays)
	%DialogueEntry/FollowSuit.disabled = plays.size() < 2
	%DialogueEntry/TrickNews.text = texts.tr_key("godot-live-news-start")
	%DialogueEntry/TrickNews.visible = %DialogueEntry/PublicReading.visible
	%DialogueEntry/TrickNews.disabled = plays.size() < 2
	%DialogueEntry/Trumpf.text = texts.tr_key("godot-trumpf-start")
	%DialogueEntry/Trumpf.visible = view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary \
		and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] and view["current_trick"].is_empty()
	var asks_stay: bool = view["declarer"] != null and int(view["declarer"]) != 0 and view["contract"] is Dictionary \
		and str(view["contract"]["game"]) == "Null" and not view["contract"]["ouvert"] \
		and not view["current_trick"].any(func(t): return int(t["player"]) == int(view["declarer"]))
	%DialogueEntry/Abstich.text = texts.tr_key("godot-null-stay-start" if asks_stay else "godot-null-overtake-start" if asks_null else "godot-next-lead-start" if asks_lead else ("godot-overtake-start" if asks_partner else "live-abstich-start"))
	%DialogueEntry/Abstich.disabled = plays.size() < 2
	var box := %Dialogue
	_clear(box.get_node("Buttons"))
	var compare = JSON.parse_string(app.live_compare())
	var offered: bool = compare is Dictionary and guided == null and abstich == null
	compare_open = compare_open and offered
	%CompareEntry.visible = offered and not compare_open
	%CompareEntry.text = texts.tr_key("godot-compare-start")
	var opened: bool = not box.visible and (guided != null or abstich != null or compare_open)
	box.visible = guided != null or abstich != null or compare_open
	if opened:
		%CoachColumn.scroll_vertical = 0
	if guided is Dictionary:
		_show_guided(guided, view)
	elif abstich is Dictionary:
		_show_abstich(abstich, view)
	elif compare_open:
		box.get_node("Text").text = "\n".join(_compare_lines(compare, view))
		var close := Button.new()
		close.name = "CloseCompare"
		close.text = texts.tr_key("godot-compare-close")
		close.pressed.connect(_toggle_compare)
		box.get_node("Buttons").add_child(close)
	return abstich is Dictionary

func _dialogue_button(label: String, command: Variant, pressed := false, card := -1) -> void:
	var button := Button.new()
	if card >= 0:
		button.icon = _face(card)
	button.text = label
	button.toggle_mode = pressed
	button.button_pressed = pressed
	button.pressed.connect(_act.bind(command))
	%Dialogue/Buttons.add_child(button)

# Whether a legal lead of a Farbspiel or Grand is a side card, neither a Bube
# nor of the Trumpf suit.
func _side_lead(game: Variant, plays: Array) -> bool:
	var trumpf: int = SUITS[game["Farbe"]] if game is Dictionary else -1
	return plays.any(func(a): return int(a["Play"]) % 8 != 4 and int(a["Play"]) / 8 != trumpf)

# The public-reading (#669) and follow-suit (#586) questions name a side suit
# and a seat: one row of the askable seats per askable suit.
func _suit_seat_choices(abstich: Dictionary, identity: Variant, command: String, seats: Array) -> void:
	for card in abstich["candidates"]:
		var suit := int(card) / 8
		var row := HBoxContainer.new()
		%Dialogue/Buttons.add_child(row)
		for seat in seats:
			var button := Button.new()
			button.text = "%s · %s" % [_suit_name(suit), _seat_name(seat)]
			button.toggle_mode = identity != null and int(identity["card"]) == int(card) and identity["opponent"] == seat
			button.button_pressed = button.toggle_mode
			button.pressed.connect(_act.bind({command: [abstich["boundary"], SUITS.find_key(suit), seat]}))
			row.add_child(button)

func _own_seat(view: Dictionary) -> String:
	for info in view["players"]:
		if int(info["player"]) == 0:
			return _seat_name(info["seat"])
	return ""

func _seat_name(seat: Variant) -> String:
	return texts.tr_key("seat-" + str(seat).to_lower())

func _guided_command(guided: Dictionary, action: Variant) -> Variant:
	return {"Guided": [guided["id"], action]}

func _guided_prompt(guided: Dictionary, view: Dictionary) -> String:
	var task = guided.get("task")
	var step: String = guided["step"]
	var ctx := _null_context(view)
	var lead = guided.get("lead")
	var is_null: bool = ctx["null"]
	if step == "Orient":
		return texts.tr_key("guided-lead-orient" if lead != null else "guided-orient")
	if step == "Check":
		if lead != null and is_null: return texts.tr_key("guided-null-lead-candidates")
		if guided.get("lead_trumpf", false): return texts.tr_key("guided-draw-trumpf")
		if lead != null: return texts.tr_key("guided-lead-master")
		return texts.tr_key("guided-check")
	if step == "Observe":
		if guided.get("lead_trumpf", false): return texts.tr_key("guided-draw-trumpf-observe")
		if lead != null: return texts.tr_key("guided-lead-observe")
	if step == "Narrow":
		if lead != null and is_null: return texts.tr_key("guided-null-lead-attempt")
		if guided.get("lead_trumpf", false): return texts.tr_key("guided-draw-trumpf-attempt")
		if guided.get("lead_fallback", false): return texts.tr_key("guided-lead-fallback-attempt")
		if lead != null: return texts.tr_key("guided-lead-attempt")
	if step == "Narrow" or step == "Threshold":
		if task == "UnderPartner":
			return texts.tr_key("guided-under")
		if task == "Fallback":
			for flag in [["overtake_forced", "guided-forced-early-attempt"],
					["decline_last", "guided-decline-last-attempt"],
					["decline_early", "guided-decline-early-attempt"],
					["decline", "guided-decline-attempt"]]:
				if guided.get(flag[0], false):
					return texts.tr_key(flag[1])
			return texts.tr_key("guided-fallback-attempt")
		if task == "FeedPartner":
			return texts.tr_key("guided-feed-attempt")
		if task == "WinEarly":
			return texts.tr_key("guided-early-attempt")
		if task == "Null" and ctx["partner_lead"]:
			return texts.tr_key("guided-null-partner-attempt")
		if task == "Null" and guided.get("null_forced", false):
			if ctx["defender"]:
				return texts.tr_key("guided-null-defender-forced-attempt")
			return texts.tr_key("guided-null-middle-forced-attempt" if ctx["trick"] == 1
				else "guided-null-forced-attempt")
		if task == "Null":
			return texts.tr_key("guided-null-attempt")
		return texts.tr_key("guided-win")
	return texts.tr_key({"Act": "guided-act", "Waiting": "guided-waiting",
		"Observe": "guided-observe", "Complete": "guided-complete"}.get(step, "guided-unsupported"))

# Public Null/seat facts of the table the dialogue words (no state of its own).
func _null_context(view: Dictionary) -> Dictionary:
	var contract = view["contract"]
	var is_null: bool = contract is Dictionary and str(contract["game"]) == "Null"
	var trick: Array = view["current_trick"]
	var declarer = view["declarer"]
	var defender: bool = null and declarer != null and int(declarer) != 0
	return {"null": is_null, "defender": defender, "trick": trick.size(),
		"declarer_human": declarer != null and int(declarer) == 0,
		"partner_lead": defender and trick.size() == 1 and int(trick[0]["player"]) != int(declarer),
		"ouvert": contract is Dictionary and contract["ouvert"] == true}

func _card_list(cards: Array) -> String:
	var names: Array[String] = []
	for card in cards:
		names.append(_card(int(card)))
	return ", ".join(names)

# Rule answer after the deliberate reveal; mirrors the egui wording per branch,
# the collapsed details included as plain lines.
func _guided_rule(guided: Dictionary, view: Dictionary) -> String:
	var rule = guided["rule"]
	var ctx := _null_context(view)
	var branch: String = rule["branch"]
	var lead = guided.get("lead")
	var last: bool = rule["last"]
	var losers_empty: bool = rule["losers"].is_empty()
	var lead_rule: bool = branch in ["LeadMaster", "DrawTrumpf"]
	var key := "guided-rule-win"
	if branch == "DrawTrumpf": key = "guided-rule-draw-trumpf"
	elif branch == "LeadMaster": key = "guided-rule-lead"
	elif branch == "Fallback" and lead != null: key = "guided-rule-lead-fallback"
	elif branch == "UnderPartner": key = "guided-rule-under"
	elif branch == "Fallback":
		if guided.get("overtake_forced", false): key = "guided-rule-forced-early"
		elif guided.get("decline_last", false): key = "guided-rule-decline-last"
		elif guided.get("decline_early", false): key = "guided-rule-decline-early"
		elif not rule["partner_ahead"]: key = "guided-rule-decline"
		else: key = "guided-rule-fallback"
	elif branch == "FeedPartner": key = "guided-rule-feed" if last else "guided-rule-feed-early"
	elif branch == "WinEarly": key = "guided-rule-early"
	elif branch == "Null":
		var defender: bool = ctx["defender"]
		var partner: bool = ctx["partner_lead"]
		if lead != null: key = "guided-rule-null-lead"
		elif defender and not last and losers_empty and not partner: key = "guided-rule-null-defender-forced-middle"
		elif defender and last and losers_empty and not partner: key = "guided-rule-null-defender-forced-last"
		elif defender and last: key = "guided-rule-null-defender-last"
		elif partner: key = "guided-rule-null-partner"
		elif defender: key = "guided-rule-null-defender"
		elif losers_empty: key = "guided-rule-null-forced" if last else "guided-rule-null-middle-forced"
		else: key = "guided-rule-null" if last else "guided-rule-null-middle"
	var lines: Array[String] = []
	var cards := _card_list(rule["candidates"])
	if lead_rule:
		lines.append(texts.tr_key(key, {"card": _card(int(rule["card"]))}))
		lines.append(texts.tr_key("guided-draw-trumpf-candidates-risk" if branch == "DrawTrumpf"
			else "guided-lead-candidates-risk", {"cards": cards}))
	else:
		lines.append(texts.tr_key("guided-rule-card", {"card": _card(int(rule["card"]))}))
		lines.append(texts.tr_key(key))
	if branch == "UnderPartner" and ctx["ouvert"]:
		lines.append(texts.tr_key("guided-under-ouvert"))
	if branch == "Fallback" and lead != null and ctx["ouvert"]:
		lines.append(texts.tr_key("guided-lead-fallback-ouvert"))
	var condition = guided.get("early_condition")
	if condition != null:
		var contract = view["contract"]
		var suit: bool = contract is Dictionary and contract["game"] is Dictionary
		lines.append(texts.tr_key(("guided-suit-early-" if suit else "guided-early-")
			+ ("trumpf" if str(condition) == "Trumpf" else "master")))
	if branch == "DrawTrumpf":
		lines.append_array([texts.tr_key("guided-draw-trumpf-conservative"), texts.tr_key("guided-lead-empty")])
	elif branch == "LeadMaster":
		lines.append_array([texts.tr_key("guided-lead-conservative"), texts.tr_key("guided-lead-empty")])
	elif branch == "Null" and lead != null:
		lines.append_array([texts.tr_key("guided-null-lead-order"), texts.tr_key("guided-null-lead-empty")])
	elif branch == "FeedPartner" and not last:
		lines.append(texts.tr_key("guided-feed-early-order"))
	elif branch == "Null" and not last and not ctx["partner_lead"]:
		lines.append(texts.tr_key("guided-null-middle-forced-order" if losers_empty else "guided-null-middle-order"))
	if not lead_rule:
		lines.append(texts.tr_key("guided-candidates", {"cards": cards}))
	if branch == "Null" and lead == null and not ctx["defender"]:
		var winners := _card_list(rule["winners"])
		if rule["winners"].is_empty():
			lines.append(texts.tr_key("guided-null-no-winners" if last else "guided-null-middle-no-winners"))
		else:
			lines.append(texts.tr_key("guided-null-winners" if last else "guided-null-middle-winners", {"cards": winners}))
	return "\n".join(lines)

func _source_line(source: Variant) -> String:
	if source is Dictionary and source.has("Trick"):
		var trick: Dictionary = source["Trick"]
		return texts.tr_key("guided-source", {"trick": int(trick["index"]) + 1,
			"seat": _seat_name(trick["seat"]), "card": _card(int(trick["card"]))})
	return ""

func _show_guided(guided: Dictionary, view: Dictionary) -> void:
	var lines: Array[String] = [texts.tr_key("guided-title")]
	if guided.get("reizen") is Dictionary:
		_show_reizen(guided, lines)
	elif guided.get("preplay") is Dictionary:
		_show_preplay(guided, view, lines)
	elif guided.get("kontra") is Dictionary:
		_show_kontra(guided, view, lines)
	else:
		_show_card_play(guided, view, lines)
	%Dialogue/Text.text = "\n".join(lines)

func _retry_lines(guided: Dictionary, lines: Array[String]) -> void:
	if guided["correct"] == false:
		lines.append(texts.tr_key("guided-wrong"))
		_dialogue_button(texts.tr_key("guided-retry"), _guided_command(guided, "Retry"))

func _reveal_buttons(guided: Dictionary, steps: Array) -> void:
	if guided["step"] in steps:
		_dialogue_button(texts.tr_key("guided-unknown"), _guided_command(guided, "Reveal"))
		_dialogue_button(texts.tr_key("guided-reveal"), _guided_command(guided, "Reveal"))

func _game_name(game: Variant) -> String:
	return _suit_name(SUITS[game["Farbe"]]) if game is Dictionary \
		else texts.tr_key("game-" + str(game).to_lower())

func _skat_line(skat: Variant) -> String:
	if int(skat) == 0:
		return texts.tr_key("guided-ann-skat-hand")
	var cards: Array[String] = []
	for i in range(32):
		if int(skat) & (1 << i):
			cards.append(_card(i))
	return texts.tr_key("guided-ann-skat-known", {"cards": ", ".join(cards)})

# Card play: follow-trick, lead and Null branches, observation and memory.
func _show_card_play(guided: Dictionary, view: Dictionary, lines: Array[String]) -> void:
	var step: String = guided["step"]
	var ctx := _null_context(view)
	var is_null: bool = ctx["null"]
	var lead = guided.get("lead")
	var contract = view["contract"]
	var position: int = ctx["trick"]
	var declarer = view["declarer"]
	var active: bool = step in ["Orient", "Check", "Narrow", "Act"]
	if step == "Unsupported" and guided.get("kontra_exclusion") != null:
		lines.append(texts.tr_key({"OuvertRound": "guided-unsupported-kontra-ouvert-round",
			"Ouvert": "guided-unsupported-kontra-ouvert",
			"Restricted": "guided-unsupported-kontra"}[str(guided["kontra_exclusion"])]))
		_dialogue_button(texts.tr_key("guided-return"), _guided_command(guided, "Return"))
		return
	if guided.get("feed_partner") != null and active and declarer != null and int(declarer) != 0 \
			and position == 2 and contract is Dictionary and not is_null:
		lines.append(texts.tr_key("guided-feed-role", {"seat": _seat_name(guided["feed_partner"])}))
	if contract is Dictionary and contract["ouvert"] == true and not is_null and step == "Act" \
			and guided["rule"] != null and guided["rule"]["branch"] == "FeedPartner":
		lines.append(texts.tr_key("guided-feed-ouvert-view"))
	if ctx["defender"] and active:
		if lead != null:
			lines.append(texts.tr_key("guided-null-ouvert-defender-lead-role" if ctx["ouvert"]
				else "guided-null-defender-lead-role"))
		elif position == 2:
			lines.append(texts.tr_key("guided-null-defender-last-role"))
		elif ctx["partner_lead"]:
			lines.append(texts.tr_key("guided-null-partner-role"))
		else:
			lines.append(texts.tr_key("guided-null-defender-role"))
	if is_null and ctx["declarer_human"] and (position == 2 or (position == 1 and step == "Orient")):
		lines.append(texts.tr_key("guided-null-middle-role" if position == 1 else "guided-null-role"))
	if step == "Unsupported" and view["phase"] == "Spiel" and contract is Dictionary \
			and not guided["legal_cards"].is_empty():
		lines.append(texts.tr_key("guided-unsupported-card", {
			"game": " · ".join(_contract_parts(contract["game"], contract["hand"] == true, contract)),
			"position": texts.tr_key(["guided-unsupported-lead", "guided-unsupported-second",
				"guided-unsupported-last"][mini(position, 2)])}))
		if contract["ouvert"] == true and view["declarer_cards"] != null:
			lines.append(texts.tr_key("guided-unsupported-revealed"))
	else:
		lines.append(_guided_prompt(guided, view))
	_retry_lines(guided, lines)
	if lead != null and step == "Orient":
		for answer in [["guided-lead-declarer", true], ["guided-lead-defender", false]]:
			_dialogue_button(texts.tr_key(answer[0]),
				_guided_command(guided, {"Answer": {"Lead": {"seat": lead, "declarer": answer[1]}}}))
	if lead != null and step in ["Check", "Narrow"]:
		var farbe: bool = contract is Dictionary and contract["game"] is Dictionary
		if is_null: lines.append(texts.tr_key("guided-null-lead-ranks"))
		elif guided.get("lead_fallback", false): lines.append(texts.tr_key("guided-lead-fallback-definition"))
		elif guided.get("lead_trumpf", false): lines.append(texts.tr_key("guided-draw-trumpf-definition"))
		elif farbe: lines.append(texts.tr_key("guided-lead-suit-definition"))
		else: lines.append(texts.tr_key("guided-lead-definition"))
		if is_null:
			if ctx["defender"]:
				lines.append(texts.tr_key("guided-null-ouvert-defender-lead-limit" if ctx["ouvert"]
					else "guided-null-defender-lead-limit"))
			else:
				lines.append(texts.tr_key("guided-null-lead-limit"))
		elif guided.get("lead_fallback", false): lines.append(texts.tr_key("guided-lead-fallback-risk"))
		elif guided.get("lead_trumpf", false): lines.append(texts.tr_key("guided-draw-trumpf-risk"))
		else: lines.append(texts.tr_key("guided-lead-risk"))
	if lead == null and step in ["Orient", "Check"]:
		for seat in ["Vorhand", "Mittelhand", "Hinterhand"]:
			_dialogue_button(_seat_name(seat), _guided_command(guided, {"Answer": {"Seat": seat}}))
		if step == "Check":
			_dialogue_button(texts.tr_key("guided-none"), _guided_command(guided, {"Answer": {"Seat": null}}))
	if step == "Narrow" or (lead != null and step == "Check"):
		for card in guided["legal_cards"]:
			_dialogue_button(texts.tr_key("guided-consider", {"card": _card(int(card))}),
				_guided_command(guided, {"Answer": {"Card": int(card)}}), false, int(card))
	if guided.get("evidence") != null and guided["correct"] == false and step == "Orient":
		lines.append(_source_line(guided["evidence"]))
	if guided["rule"] != null and step == "Act":
		lines.append(_guided_rule(guided, view))
		var open: bool = guided.get("memory") != null
		_dialogue_button(texts.tr_key("guided-memory-hide" if open else "guided-memory"),
			_guided_command(guided, {"Memory": not open}))
	var memory = guided.get("memory")
	if memory is Dictionary:
		lines.append(texts.tr_key("guided-memory-counts", {"own": _card_count(memory["own"]),
			"played": _card_count(memory["played"]), "unseen": _card_count(memory["unseen"])}))
		lines.append(texts.tr_key("guided-known-skat", {"count": _card_count(memory["skat"])})
			if memory["skat"] != null else texts.tr_key("guided-unknown-skat"))
		if memory["trumpf"] != null:
			lines.append(texts.tr_key("guided-trumpf", {"count": int(memory["trumpf"]["outside"])}))
	if not guided.get("lead_replies", []).is_empty():
		var replies: Array[String] = []
		for source in guided["lead_replies"]:
			replies.append(_source_line(source))
		lines.append("; ".join(replies))
	if lead == null and step in ["Observe", "Complete"] and guided["observed_source"] != null:
		lines.append(_source_line(guided["observed_source"]))
	if step == "Observe":
		for answer in [["guided-void-yes", true], ["guided-void-no", false]]:
			_dialogue_button(texts.tr_key(answer[0]), _guided_command(guided, {"Answer": {"Void": answer[1]}}))
	var observation = guided["observation"]
	if observation != null:
		var deduction := texts.tr_key("guided-null-proves-void" if observation["proves_void"] and is_null
			else ("guided-proves-void" if observation["proves_void"] else "guided-only-card"))
		var winner := ""
		if observation["winner"] != null:
			winner = texts.tr_key("guided-winner", {"seat": _seat_name(observation["winner"])})
		lines.append((deduction + " " + winner).strip_edges() if lead != null else deduction)
		if lead == null and winner != "":
			lines.append(winner)
	_reveal_buttons(guided, ["Orient", "Check", "Narrow", "Observe"])
	_figures_part(guided, view, lines)
	_dialogue_button(texts.tr_key("guided-return"), _guided_command(guided, "Return"))

# Separately requested model comparison of the original decision (opt-in
# "figures" setting); the numbers come from skat-app, never from here.
func _figures_part(guided: Dictionary, view: Dictionary, lines: Array[String]) -> void:
	if guided["step"] == "Complete" and show_figures and not guided.get("figures_requested", false):
		_dialogue_button(texts.tr_key("guided-figures"), _guided_command(guided, "Figures"))
	if not guided.get("figures_requested", false):
		return
	lines.append(texts.tr_key("guided-model-title"))
	var hints = guided.get("figures")
	if hints == null:
		lines.append(texts.tr_key("guided-model-unavailable"))
		return
	var id: Dictionary = guided["id"]
	var budget = guided.get("budget")
	lines.append(texts.tr_key("guided-budget", {"samples": int(budget["samples"]) if budget != null else 0,
		"nodes": int(budget["nodes_per_task"]) if budget != null else 0,
		"game": int(id["game"]), "actions": int(id["actions"])}))
	lines.append(texts.tr_key("coach-basis-real-deal" if str(guided["basis"]) == "RealDeal"
		else "guided-basis-own"))
	_figure_lines(hints, view, lines)

func _figure_lines(hints: Dictionary, view: Dictionary, lines: Array[String]) -> void:
	for figure in hints["figures"] if hints["figures"] != null else []:
		lines.append(_label(figure["action"], int(view["bid"]), view["hand_game"]))
		var e = figure["estimate"]
		if e == null:
			lines.append(texts.tr_key("coach-judgement-not-evaluated"))
			continue
		lines.append(_metrics_line(str(hints["role"]), e))

# The figures of one estimate, as in the egui coach.
func _metrics_line(role: String, e: Dictionary) -> String:
	var party := texts.tr_key({"Bidder": "coach-party-own", "Declarer": "coach-party-declarer",
		"Defender": "coach-party-defenders"}.get(role, "coach-party-own"))
	var text := texts.tr_key("coach-metric-win", {"party": party,
		"chance": "%.0f %%" % (float(e["win_chance"]) * 100.0)}) + " · " \
		+ texts.tr_key("coach-metric-score", {"score": "%+.0f" % float(e["expected_score"]),
		"se": "%.0f" % float(e["score_std_error"])})
	if role != "Declarer":
		text += " · " + texts.tr_key("coach-metric-game-points",
			{"points": "%+.0f" % float(e["expected_game_points"])})
	return text

# Skataufnahme, Drücken and Ansage: candidate branch, threshold, card or value
# attempt, then Easy's actual Hand/pickup, discard or announcement.
func _show_preplay(guided: Dictionary, view: Dictionary, lines: Array[String]) -> void:
	var p: Dictionary = guided["preplay"]
	var step: String = guided["step"]
	var phase: String = str(p["phase"])
	var pickup: bool = phase == "SkatAufnahme"
	var ansage: bool = phase == "Ansage"
	var game = p.get("game")
	var name: String = _game_name(game) if game != null else ""
	if p.get("bid") != null:
		lines.append(texts.tr_key("guided-ann-public-hand" if p.get("hand_game") == true
			else "guided-ann-public-pickup", {"bid": int(p["bid"])}))
	if step == "Orient":
		lines.append(texts.tr_key("guided-ann-orient" if ansage else
			("guided-pre-orient-pickup" if pickup else "guided-pre-orient-discard")))
	elif step == "Threshold" and game != null:
		if ansage:
			lines.append(texts.tr_key("guided-ann-threshold", {"game": name, "bid": int(p["bid"])}))
		elif pickup:
			lines.append(texts.tr_key("guided-pre-threshold-pickup",
				{"game": name, "threshold": int(p["threshold"])}))
		else:
			lines.append(texts.tr_key("guided-pre-threshold-discard", {"game": name}))
	elif step == "Act":
		lines.append(texts.tr_key("guided-ann-act" if ansage else
			("guided-pre-act-pickup" if pickup else "guided-pre-act-discard")))
	else:
		lines.append(texts.tr_key("guided-unsupported"))
	_retry_lines(guided, lines)
	var answers: Array = []
	if step == "Orient":
		for branch in ["Grand", "Suit", "Null", "Weak"]:
			answers.append([texts.tr_key("guided-pre-" + branch.to_lower()), {"Game": branch}])
	elif step == "Threshold" and pickup:
		answers = [[texts.tr_key("guided-pre-hand-yes"), {"Within": true}],
			[texts.tr_key("guided-pre-hand-no"), {"Within": false}]]
	elif step == "Threshold" and ansage:
		answers = [[texts.tr_key("guided-ann-fits-yes"), {"Within": true}],
			[texts.tr_key("guided-ann-fits-no"), {"Within": false}]]
	elif step == "Threshold":
		for card in p["cards"]:
			answers.append([texts.tr_key("guided-pre-consider", {"card": _card(int(card))}),
				{"Card": int(card)}, int(card)])
	for answer in answers:
		_dialogue_button(answer[0], _guided_command(guided, {"Answer": answer[1]}), false,
			answer[2] if answer.size() > 2 else -1)
	var rule = guided.get("pre_rule")
	if rule is Dictionary:
		_pre_rule_lines(rule, ansage, pickup, view, lines)
	_reveal_buttons(guided, ["Orient", "Threshold"])
	_dialogue_button(texts.tr_key("guided-return"), _guided_command(guided, "Return"))

func _pre_rule_lines(rule: Dictionary, ansage: bool, pickup: bool, view: Dictionary,
		lines: Array[String]) -> void:
	var kind: String = rule.keys()[0]
	var r: Dictionary = rule[kind]
	var game = r["preferred"] if kind == "Announce" else r["game"]
	lines.append(texts.tr_key("guided-bid-rule", {"action": _label(r["action"], int(view["bid"]), view["hand_game"])}))
	if r["fallback"]:
		lines.append(texts.tr_key("guided-pre-fallback"))
	lines.append(texts.tr_key("guided-ann-preferred" if ansage else "guided-pre-game", {"game": _game_name(game)}))
	lines.append(texts.tr_key("guided-pre-branch-" + str(r["branch"]).to_lower()))
	if kind == "Pickup":
		if str(r["branch"]) == "Null":
			lines.append(texts.tr_key("guided-pre-strength-null"))
		else:
			lines.append(texts.tr_key("guided-pre-strength-hand" if int(r["strength"]) >= int(r["threshold"])
				else "guided-pre-strength-pickup", {"strength": int(r["strength"]), "threshold": int(r["threshold"])}))
			lines.append(texts.tr_key("guided-pre-strength-count", {"highest": _suit_name(0)}))
	elif kind == "Discard":
		lines.append(texts.tr_key("guided-pre-keeps-null" if str(r["branch"]) == "Null" else "guided-pre-keeps"))
		var put := 0
		for reason in r["reasons"]:
			var card := int(reason[0])
			put |= 1 << card
			var keep = reason[1]
			var args := {"card": _card(card)}
			if keep is Dictionary:
				args["length"] = int(keep["Side"]["suit"])
				lines.append(texts.tr_key("guided-pre-keep-side", args))
			else:
				lines.append(texts.tr_key({"Null": "guided-pre-keep-null", "Trumpf": "guided-pre-keep-trumpf",
					"Ass": "guided-pre-keep-ass", "GuardedTen": "guided-pre-keep-ten"}[str(keep)], args))
		var ties: Array[String] = []
		for i in range(32):
			if int(r["eligible"]) & (1 << i) and not put & (1 << i):
				ties.append(_card(i))
		if not ties.is_empty():
			lines.append(texts.tr_key("guided-pre-tie", {"cards": ", ".join(ties)}))
	else:
		_announce_lines(r, lines)
	lines.append(texts.tr_key("guided-pre-caveat-pickup" if pickup else
		("guided-ann-caveat" if ansage else "guided-pre-caveat-discard")))

# Easy's announcement: preferred value against the bid, the fitting candidates
# with the strength tie-break, the Null ouvert condition and every fallback.
func _announce_lines(r: Dictionary, lines: Array[String]) -> void:
	lines.append(_skat_line(r["skat"]))
	var values := {"value": int(r["value"]), "bid": int(r["bid"])}
	lines.append(texts.tr_key("guided-ann-fits" if r["fits"] else "guided-ann-short", values))
	if r["no_fit"]:
		lines.append(texts.tr_key("guided-ann-no-fit", {"bid": int(r["bid"])}))
	elif not r["fits"]:
		var fitting: Array[String] = []
		var top = null
		for c in r["candidates"]:
			if c["game"] == r["game"] and top == null:
				top = c
			if c["fits"]:
				fitting.append(texts.tr_key("guided-ann-candidate", {"game": _game_name(c["game"]),
					"value": int(c["value"]), "strength": int(c["strength"])}))
		lines.append(texts.tr_key("guided-ann-candidates", {"games": ", ".join(fitting)}))
		var tied: Array[String] = []
		for c in r["candidates"]:
			if c["fits"] and top != null and int(c["strength"]) == int(top["strength"]):
				tied.append(_game_name(c["game"]))
		lines.append(texts.tr_key("guided-ann-tie", {"games": ", ".join(tied), "game": _game_name(r["game"]), "order": ", ".join([_suit_name(0), _suit_name(1), _suit_name(2), _suit_name(3), texts.tr_key("game-grand")])})
			if tied.size() > 1 else texts.tr_key("guided-ann-strongest", {"game": _game_name(r["game"])}))
	if r["null_risks"] != null:
		lines.append(texts.tr_key("guided-ann-ouvert") if int(r["null_risks"]) == 0
			else texts.tr_key("guided-ann-null-plain", {"count": int(r["null_risks"])}))
	if r["plain"]:
		lines.append(texts.tr_key("guided-ann-plain"))

# Kontra and Re: public factor and threshold attempt, then Easy's actual call
# and the next public transition after the learner's own call or card.
func _show_kontra(guided: Dictionary, view: Dictionary, lines: Array[String]) -> void:
	var k: Dictionary = guided["kontra"]
	var step: String = guided["step"]
	var re: bool = str(k["call"]) == "Re"
	var game = k["game"]
	var is_null: bool = str(game) == "Null"
	var grand: bool = str(game) == "Grand"
	var ouvert_round: bool = k["ouvert_round"]
	var contract = view["contract"]
	var by_game := func(farbe: String, g: String, n: String) -> String:
		return n if is_null else (g if grand else farbe)
	var pick := func(kontra: String, re_key: String) -> String:
		return re_key if re else kontra
	if not step in ["Waiting", "Complete"]:
		lines.append(texts.tr_key("guided-kontra-public-re" if re else "guided-kontra-public-kontra",
			{"game": _game_name(game)}))
	if ouvert_round:
		lines.append(texts.tr_key("guided-kontra-ouvert-before"))
	elif contract is Dictionary and contract["ouvert"] == true:
		lines.append(texts.tr_key("guided-kontra-ouvert-view"))
	var figures := {"factor": int(k["factor"]) if k["factor"] != null else 0,
		"threshold": int(k["threshold"]) if k["threshold"] != null else 0}
	if step == "Orient":
		lines.append(texts.tr_key("guided-kontra-orient-re" if re else "guided-kontra-orient-kontra"))
	elif step == "Threshold" and ouvert_round:
		lines.append(texts.tr_key("guided-kontra-ouvert-question"))
	elif step == "Threshold":
		lines.append(texts.tr_key(pick.call(
			by_game.call("guided-kontra-threshold-kontra", "guided-kontra-threshold-kontra-grand",
				"guided-kontra-threshold-kontra-null"),
			by_game.call("guided-kontra-threshold-re", "guided-kontra-threshold-re-grand",
				"guided-kontra-threshold-re-null")), figures))
	elif step == "Act":
		lines.append(texts.tr_key("guided-kontra-ouvert-act" if ouvert_round else
			("guided-kontra-act-re" if re else "guided-kontra-act-kontra")))
	elif step == "Waiting":
		lines.append(texts.tr_key("guided-kontra-waiting"))
	elif step == "Complete":
		lines.append(texts.tr_key("guided-kontra-complete"))
	else:
		lines.append(texts.tr_key("guided-unsupported-kontra"))
	_retry_lines(guided, lines)
	var answers: Array = []
	if step == "Orient":
		for factor in [1, 2, 4]:
			answers.append([texts.tr_key("guided-kontra-factor-button", {"factor": factor}), {"Factor": factor}])
	elif step == "Threshold" and ouvert_round:
		answers = [[texts.tr_key("guided-kontra-ouvert-yes"), {"Applies": true}],
			[texts.tr_key("guided-kontra-ouvert-no"), {"Applies": false}]]
	elif step == "Threshold" and is_null:
		answers = [[texts.tr_key("guided-kontra-applies-yes"), {"Applies": true}],
			[texts.tr_key("guided-kontra-applies-no"), {"Applies": false}]]
	elif step == "Threshold":
		answers = [[texts.tr_key("guided-kontra-yes"), {"Within": true}],
			[texts.tr_key("guided-kontra-no"), {"Within": false}]]
	for answer in answers:
		_dialogue_button(answer[0], _guided_command(guided, {"Answer": answer[1]}))
	var rule = guided.get("kontra_rule")
	if rule is Dictionary:
		lines.append(texts.tr_key("guided-bid-rule", {"action": _label(rule["action"], int(view["bid"]), view["hand_game"])}))
		if re and not is_null:
			lines.append(_skat_line(rule["skat"]))
		var wants: bool = rule["wants"]
		var key := ""
		if is_null: key = "guided-kontra-count-re-null" if re else "guided-kontra-count-kontra-null"
		elif not re and not wants and grand: key = "guided-kontra-count-kontra-grand"
		elif not re: key = "guided-kontra-count-kontra-" + ("yes" if wants else "no")
		else: key = "guided-kontra-count-re-" + ("yes" if wants else "no")
		lines.append(texts.tr_key("guided-kontra-ouvert-rule") if ouvert_round else
			texts.tr_key(key, {"count": int(rule["count"]), "threshold": int(rule["threshold"])}))
		if rule["card"] != null:
			lines.append(texts.tr_key("guided-kontra-card", {"card": _card(int(rule["card"]["card"]))}))
		lines.append(texts.tr_key("guided-kontra-fact-factor" if not re or is_null
			else "guided-pre-strength-count", {"highest": _suit_name(0)}))
		if not ouvert_round:
			lines.append(texts.tr_key(pick.call(
				by_game.call("guided-kontra-caveat-kontra", "guided-kontra-caveat-kontra-grand",
					"guided-kontra-caveat-null"),
				by_game.call("guided-kontra-caveat-re", "guided-kontra-caveat-re", "guided-kontra-caveat-null"))))
	var observation = guided.get("kontra_observation")
	if observation != null:
		lines.append_array(_kontra_observation_lines(observation))
	_reveal_buttons(guided, ["Orient", "Threshold"])
	_figures_part(guided, view, lines)
	_dialogue_button(texts.tr_key("guided-return"), _guided_command(guided, "Return"))

func _level_factor(level: Variant) -> int:
	return {"None": 1, "Kontra": 2, "Re": 4}.get(str(level), 1)

func _kontra_observation_lines(observation: Variant) -> Array[String]:
	if str(observation) == "DeclinedCall":
		return [texts.tr_key("guided-kontra-ouvert-declined")]
	var kind: String = observation.keys()[0]
	var o: Dictionary = observation[kind]
	var factor := _level_factor(o["level"])
	match kind:
		"Reply":
			return [texts.tr_key("guided-kontra-reply-re" if o["re"] else "guided-kontra-reply-kein-re",
				{"seat": _seat_name(o["seat"]), "factor": factor})]
		"Resumed":
			return [texts.tr_key("guided-kontra-resumed", {"seat": _seat_name(o["seat"]),
				"card": _card(int(o["card"])), "factor": factor})]
	var out: Array[String] = [texts.tr_key("guided-kontra-declined", {"card": _card(int(o["card"])),
		"trick": int(o["trick"]) + 1, "factor": factor})]
	if o["winner"] != null:
		out.append(texts.tr_key("guided-winner", {"seat": _seat_name(o["winner"])}))
	return out

# `CardSet` crosses the wire as a bit mask (one bit per card); only its size is shown.
# Reizen dialogue: orientation (hold or name a bid), Easy's ceiling attempt, the
# rule and then any legal bidding action in the table's own buttons.
func _show_reizen(guided: Dictionary, lines: Array[String]) -> void:
	var r: Dictionary = guided["reizen"]
	var step: String = guided["step"]
	var current := int(r["current"])
	lines.append(texts.tr_key("guided-bid-current-none") if current == 0
		else texts.tr_key("guided-bid-current", {"bid": current}))
	var stake = r.get("stake")
	if step == "Orient":
		lines.append(texts.tr_key("guided-bid-orient"))
	elif step == "Threshold" and stake != null:
		lines.append(texts.tr_key("guided-bid-threshold-hold" if r.get("holds") == true
			else "guided-bid-threshold-ask", {"value": int(stake)}))
	elif step == "Threshold":
		lines.append(texts.tr_key("guided-bid-threshold-none", {"bid": current}))
	elif step == "Act":
		lines.append(texts.tr_key("guided-bid-act"))
	else:
		lines.append(texts.tr_key("guided-unsupported"))
	if guided["correct"] == false:
		lines.append(texts.tr_key("guided-wrong"))
		_dialogue_button(texts.tr_key("guided-retry"), _guided_command(guided, "Retry"))
	var answers: Array = []
	if step == "Orient":
		answers = [["guided-bid-holds", {"Holds": true}], ["guided-bid-asks", {"Holds": false}]]
	elif step == "Threshold":
		answers = [["guided-bid-within-yes", {"Within": true}], ["guided-bid-within-no", {"Within": false}]]
	for answer in answers:
		_dialogue_button(texts.tr_key(answer[0]), _guided_command(guided, {"Answer": answer[1]}))
	var rule = guided.get("bid_rule")
	if rule is Dictionary:
		lines.append(texts.tr_key("guided-bid-rule", {"action": _label(rule["action"], current, null)}))
		var branch: String = str(rule["branch"])
		if branch == "Weak":
			lines.append(texts.tr_key("guided-bid-weak"))
		else:
			var game = rule["game"]
			var name: String = _suit_name(SUITS[game["Farbe"]]) \
				if game is Dictionary else texts.tr_key("game-" + str(game).to_lower())
			lines.append(texts.tr_key("guided-bid-game", {"game": name, "ceiling": int(rule["ceiling"])}))
			lines.append(texts.tr_key("guided-bid-branch-" + branch.to_lower()))
		var value = rule.get("stake")
		if value == null:
			lines.append(texts.tr_key("guided-bid-no-value"))
		else:
			lines.append(texts.tr_key("guided-bid-within" if int(value) <= int(rule["ceiling"])
				else "guided-bid-above", {"value": int(value), "ceiling": int(rule["ceiling"])}))
		lines.append(texts.tr_key("guided-bid-caveat"))
	if step in ["Orient", "Threshold"]:
		_dialogue_button(texts.tr_key("guided-unknown"), _guided_command(guided, "Reveal"))
		_dialogue_button(texts.tr_key("guided-reveal"), _guided_command(guided, "Reveal"))
	_dialogue_button(texts.tr_key("guided-return"), _guided_command(guided, "Return"))

func _card_count(mask: Variant) -> int:
	var bits := int(mask)
	var count := 0
	while bits != 0:
		count += bits & 1
		bits >>= 1
	return count

# Wording shared by the live question and its later comparison (#558).
func _question_lines(kind: String, identity: Dictionary, view: Dictionary, notes: bool) -> Array[String]:
	var lines: Array[String] = []
	var player := 0
	for info in view["players"]:
		if info["seat"] == identity["opponent"]:
			player = int(info["player"])
	var card := {"card": _card(int(identity["card"]))}
	if kind == "Discard":
		var two := _mask_list(int(identity["discard"]))
		lines.append(texts.tr_key("godot-live-discard-question", {"game": _game_name(identity["asked"]), "first": _card(two[0]), "second": _card(two[1])}))
		if notes: lines.append(texts.tr_key("godot-live-discard-note"))
	elif kind == "HandValue":
		lines.append(texts.tr_key("godot-live-hand-value-question", {"game": _game_name(identity["asked"])}))
		if notes: lines.append(texts.tr_key("godot-live-hand-value-note"))
	elif kind == "TrumpfLeft":
		lines.append(texts.tr_key("godot-trumpf-question", card))
		if notes: lines.append(texts.tr_key("godot-trumpf-prompt-note"))
	elif kind == "AugenBalance":
		lines.append(texts.tr_key("godot-augen-question-declarer" if int(view["declarer"]) == 0 else "godot-augen-question-defender", card))
		if notes: lines.append(texts.tr_key("godot-augen-prompt-note"))
	elif kind == "TrumpfRange":
		var asked: Dictionary = identity["range"]
		lines.append(texts.tr_key({"Smallest": "godot-focus-question-range-smallest", "Largest": "godot-focus-question-range-largest"}[asked["bound"]], {"whose": _range_whose(asked["whose"]), "seat": _seat_name(identity["opponent"])}))
		if notes: lines.append(texts.tr_key("godot-focus-range-note"))
	elif kind == "PublicReading":
		var names := {"seat": _seat_name(identity["opponent"]), "suit": _suit_name(int(identity["card"]) / 8)}
		lines.append(texts.tr_key("godot-focus-question-reading", names))
		if notes: lines.append(texts.tr_key("godot-focus-reading-note"))
	elif kind == "FollowSuit":
		var names := {"seat": _seat_name(identity["opponent"]), "suit": _suit_name(int(identity["card"]) / 8)}
		lines.append(texts.tr_key("godot-live-follow-question", names))
		if notes: lines.append(texts.tr_key("godot-focus-follow-note", names))
	elif kind == "TrickNews":
		lines.append(texts.tr_key("godot-focus-question-news"))
		if notes: lines.append(texts.tr_key("godot-focus-news-note"))
	elif kind == "AugenTarget":
		var asked: Dictionary = identity["target"]
		lines.append(texts.tr_key("godot-focus-question-target-declarer" if asked["side"] == "Declarer" else "godot-focus-question-target-defenders", {"threshold": int(asked["threshold"])}))
		if notes: lines.append(texts.tr_key("godot-focus-target-note"))
	elif kind == "TrumpfStanding":
		lines.append(texts.tr_key("godot-live-standing-question", card))
		if notes: lines.append(texts.tr_key("godot-focus-standing-note"))
	elif kind == "TrickSafety":
		lines.append(texts.tr_key("godot-focus-question-safety-any", card))
		if notes: lines.append(texts.tr_key("godot-focus-safety-note"))
	elif kind == "PartnerLead":
		lines.append(texts.tr_key("godot-focus-question-partner-lead", card))
		if notes: lines.append(texts.tr_key("godot-focus-partner-lead-prompt-note"))
	elif kind == "NullExposure":
		lines.append(texts.tr_key("godot-live-null-exposure-question", {"suit": _suit_name(int(identity["card"]) / 8), "card": card["card"]}))
		if notes: lines.append(texts.tr_key("godot-focus-null-exposure-note"))
	elif kind == "NullStay":
		lines.append(texts.tr_key("godot-focus-question-null-stay", card))
		if notes: lines.append(texts.tr_key("godot-focus-null-stay-prompt-note"))
	elif kind == "NullOvertake":
		lines.append(texts.tr_key("godot-focus-question-null-overtake", card))
		if notes: lines.append(texts.tr_key("godot-focus-null-overtake-prompt-note"))
	elif kind == "NextLead":
		lines.append(texts.tr_key("godot-focus-question-next-lead", card))
		if notes: lines.append(texts.tr_key("godot-focus-next-lead-prompt-note"))
	else:
		lines.append(texts.tr_key("focus-question-overtake" if kind == "Overtake" else "live-abstich-question",
			{"card": card["card"], "player": _player(player)}))
		if notes: lines.append(texts.tr_key("live-abstich-definition"))
	return lines

func _response_key(kind: String, response: Variant) -> String:
	if kind == "Discard" and str(response) in ["Correct", "Incorrect"]:
		return "godot-live-discard-correct" if str(response) == "Correct" else "godot-live-discard-other"
	if kind == "HandValue" and str(response) in ["Correct", "Incorrect"]:
		return "godot-live-hand-value-correct" if str(response) == "Correct" else "godot-live-hand-value-other"
	if kind == "TrumpfStanding" and str(response) in ["Correct", "Incorrect"]:
		return "godot-live-standing-correct" if str(response) == "Correct" else "godot-live-standing-other"
	if kind == "TrickNews" and str(response) == "Incorrect":
		return "godot-live-response-news-other"
	if kind == "TrumpfRange" and str(response) == "Incorrect":
		return "godot-live-response-range-other"
	if kind in ["NullOvertake", "NullStay", "NullExposure", "AugenBalance", "TrickSafety", "AugenTarget", "PublicReading", "TrumpfLeft", "FollowSuit", "PartnerLead"] and str(response) not in ["Correct", "Skipped", "Unsupported"]:
		response = {"NullStay": "NullStayOther", "NullExposure": "NullExposureOther", "TrickSafety": "SafetyOther", "AugenTarget": "TargetOther", "PublicReading": "ReadingOther", "TrumpfLeft": "TrumpfOther", "FollowSuit": "FollowOther", "PartnerLead": "PartnerLeadOther"}.get(kind, "NullOther")
	return {"PartnerLeadOther": "godot-live-response-partner-lead-other", "FollowOther": "godot-live-response-follow-other", "TrumpfOther": "godot-live-response-trumpf-other", "NullExposureOther": "godot-live-response-null-exposure-other", "NullOther": "godot-live-response-null-other", "NullStayOther": "godot-live-response-null-stay-other", "SafetyOther": "godot-live-response-safety-other", "TargetOther": "godot-live-response-target-other", "ReadingOther": "godot-live-response-reading-other", "Correct": "live-response-correct",
		"OverstatedCertainty": "live-response-overstated", "DeniedPossibility": "live-response-denied",
		"UnderstatedCertainty": "live-response-understated", "FalsePresence": "live-response-false-presence",
		"Incorrect": "godot-live-response-incorrect", "Skipped": "live-response-skipped"}.get(str(response), "live-response-unsupported")

func _evidence_lines(abstich: Dictionary, identity: Variant) -> Array[String]:
	var lines: Array[String] = []
	var evidence = abstich["evidence"]
	if evidence != null:
		lines.append(texts.tr_key("focus-possible" if evidence["certainty"] == "Possible" else "focus-certain"))
		lines.append(texts.tr_key("focus-abstich-evidence", {"seat": _seat_name(evidence["seat"]),
			"suit": _suit_name(int(evidence["card"]) / 8), "cards": _card_count(evidence["suit_unseen"]),
			"trumps": _card_count(evidence["trumpf_unseen"])}))
		lines.append(texts.tr_key("focus-boundary-note"))
	var overtake = abstich["overtake"]
	if overtake != null:
		lines.append(texts.tr_key("focus-possible" if overtake["certainty"] == "Possible" else "focus-certain"))
		lines.append(texts.tr_key("focus-overtake-evidence", {"seat": _seat_name(overtake["partner"]), "cards": _card_count(overtake["higher"]),
			"trumping": texts.tr_key("focus-trumping-possible" if overtake["trumping"] else "focus-no-trumping")}))
		lines.append(texts.tr_key("focus-boundary-note"))
	var lead = abstich["next_lead"]
	if lead != null:
		lines.append(texts.tr_key("godot-focus-next-lead-result", {"seat": _seat_name(lead["leader"]), "declarer": _seat_name(identity["opponent"]), "position": _next_lead_position(int(lead["declarer_position"]))}))
		lines.append(texts.tr_key("godot-focus-next-lead-note"))
	var augen = abstich["augen"]
	if augen != null:
		lines.append(texts.tr_key("godot-augen-result-declarer" if augen["declarer"] else "godot-augen-result-defender", {"lacks": int(augen["lacking"]), "count": int(augen["own_augen"]), "trick": int(augen["trick_augen"])}))
		if augen["skat_not_counted"]:
			lines.append(texts.tr_key("godot-augen-skat-not-counted"))
		lines.append(texts.tr_key("godot-augen-note"))
	var left = abstich["trumpf_left"]
	if left != null:
		lines.append(texts.tr_key("godot-trumpf-result", {"min": int(left["min"]), "max": int(left["max"])}))
		lines.append(texts.tr_key("godot-focus-opposing-none" if left["none_left"] else "godot-focus-why-opposing", {"min": int(left["min"]), "max": int(left["max"])}))
		lines.append(texts.tr_key("godot-trumpf-note"))
	var null_overtake = abstich["null_overtake"]
	if null_overtake != null:
		lines.append(texts.tr_key({"Never": "godot-focus-null-overtake-absent", "Possible": "godot-focus-null-overtake-possible", "Certain": "godot-focus-null-overtake-certain"}[null_overtake["outcome"]]))
		lines.append(texts.tr_key("godot-focus-null-overtake-evidence", {"unseen": _card_count(null_overtake["higher_unseen"]), "cards": _card_count(null_overtake["higher_possible"])}))
		lines.append(texts.tr_key("godot-focus-null-overtake-note"))
	var partner_lead = abstich.get("partner_lead")
	if partner_lead != null:
		lines.append(texts.tr_key({"Absent": "godot-focus-partner-lead-absent", "Possible": "godot-focus-partner-lead-possible", "Certain": "godot-focus-partner-lead-certain"}[partner_lead]))
		lines.append(texts.tr_key("godot-focus-partner-lead-note"))
	var exposure = abstich.get("null_exposure")
	if exposure != null:
		var args := {"suit": _suit_name(int(exposure["lowest"]) / 8), "lowest": _card(int(exposure["lowest"])), "cards": _focus_cards(int(exposure["lower"]))}
		lines.append(texts.tr_key({"Absent": "godot-focus-why-null-exposure-absent", "Possible": "godot-focus-why-null-exposure-possible", "Certain": "godot-focus-why-null-exposure-certain"}[exposure["exposure"]], args))
		lines.append(texts.tr_key("godot-focus-null-exposure-limit"))
	var null_stay = abstich["null_stay"]
	if null_stay != null:
		lines.append(texts.tr_key({"Never": "godot-focus-null-stay-absent", "Possible": "godot-focus-null-stay-possible", "Certain": "godot-focus-null-stay-certain"}[null_stay["outcome"]]))
		if null_stay["partner_between"]:
			lines.append(texts.tr_key("godot-focus-null-stay-between"))
		lines.append(texts.tr_key("godot-focus-null-stay-note"))
	var trumpf = abstich.get("trumpf_range")
	if trumpf != null:
		lines.append_array(_focus_range_feedback({"evidence": trumpf, "whose": identity["range"]["whose"]}, trumpf["seat"]))
	var target = abstich.get("augen_target")
	if target != null:
		lines.append(texts.tr_key({"Reached": "godot-focus-target-reached", "Open": "godot-focus-target-open", "Missed": "godot-focus-target-missed"}[target["status"]]))
		lines.append(texts.tr_key("godot-focus-why-target-declarer" if target["side"] == "Declarer" else "godot-focus-why-target-defenders", {"threshold": int(target["threshold"]), "proven": int(target["proven"]), "min": int(target["min"]), "max": int(target["max"])}))
	if abstich.get("public_reading") != null:
		lines.append_array(_focus_reading_feedback(abstich["public_reading"]))
	if abstich.get("follow_suit") != null:
		# Live, a declarer may know the Skat from the own discard.
		lines.append_array(_focus_follow_feedback(abstich["follow_suit"], "godot-live-follow-skat"))
	if abstich.get("trick_news") != null:
		# A void proven only for the learner is no news about another seat.
		lines.append_array(_focus_news_feedback(abstich["trick_news"], "godot-live-news-none"))
	var safety = abstich.get("trick_safety")
	if safety != null:
		var facets := {"Absent": "godot-live-safety-facet-absent", "Possible": "godot-live-safety-facet-possible", "Certain": "godot-live-safety-facet-certain"}
		lines.append(texts.tr_key({"Absent": "godot-live-safety-absent", "Possible": "godot-live-safety-possible", "Certain": "godot-live-safety-certain"}[safety["any"]]))
		lines.append(texts.tr_key("godot-live-safety-facets", {"higher": texts.tr_key(facets[str(safety["higher"])]), "trumping": texts.tr_key(facets[str(safety["trumping"])])}))
		lines.append(texts.tr_key("godot-focus-safety-note-after"))
	var put = abstich.get("discard")
	if put != null:
		var open: Array = put["open_suits"].map(func(s): return _suit_name(SUITS[s]))
		lines.append(texts.tr_key("godot-live-discard-augen", {"game": _game_name(put["game"]), "augen": int(put["augen"])}))
		lines.append(texts.tr_key("godot-live-discard-open", {"count": open.size(), "suits": ", ".join(open)}) if not open.is_empty() else texts.tr_key("godot-live-discard-open-none"))
		lines.append(texts.tr_key("godot-live-discard-yours"))
	var worth = abstich.get("hand_value")
	if worth != null:
		lines.append(texts.tr_key("godot-live-hand-value-answer", {"game": _game_name(worth["game"]),
			"held": texts.tr_key("godot-live-hand-value-mit" if worth["mit"] else "godot-live-hand-value-ohne"),
			"spitzen": int(worth["spitzen"]), "value": int(worth["value"])}))
		lines.append(texts.tr_key("godot-live-hand-value-skat"))
	var standing = abstich.get("trumpf_standing")
	if standing != null:
		lines.append(texts.tr_key("godot-live-standing-answer", {"min": int(standing["min"]), "max": int(standing["max"])}))
		lines.append_array(_focus_standing_feedback(int(identity["card"]), standing))
	var absence = abstich["absence"]
	if absence != null:
		lines.append(texts.tr_key("focus-absent"))
		var holdable := _card_count(int(absence["trumpf_unseen"]) & int(absence["possible"]))
		lines.append(texts.tr_key("godot-abstich-absent-accounted" if _card_count(absence["trumpf_unseen"]) == 0 else "godot-abstich-absent-evidence",
			{"seat": _seat_name(absence["seat"]), "card": _card(int(absence["card"])), "suit": _suit_name(int(absence["card"]) / 8),
			"trumps": _card_count(absence["trumpf_unseen"]), "count": holdable}))
		lines.append(texts.tr_key("focus-boundary-note"))
	return lines

# The optional look back at a played, settled live question (#558). Only words
# the view of skat-app; opening and closing it changes nothing in the game.
func _answer_label(kind: String, answer: Variant) -> String:
	if answer is Dictionary:
		var lead: Dictionary = answer["NextLead"]
		return texts.tr_key("godot-focus-next-lead-choice", {"seat": _seat_name(lead["leader"]),
			"position": _next_lead_position(int(lead["declarer_position"]))})
	var keys := {"Possible": "focus-possible", "Certain": "focus-certain", "Absent": "focus-absent"}
	if kind == "TrickSafety":
		keys = {"Possible": "godot-live-safety-possible", "Certain": "godot-live-safety-certain",
			"Absent": "godot-live-safety-absent"}
	elif kind == "PartnerLead":
		keys = {"Possible": "godot-focus-partner-lead-possible", "Certain": "godot-focus-partner-lead-certain",
			"Absent": "godot-focus-partner-lead-absent"}
	elif kind == "NullExposure":
		keys = {"Possible": "godot-live-null-exposure-possible", "Certain": "godot-live-null-exposure-certain",
			"Absent": "godot-live-null-exposure-absent"}
	elif kind == "NullStay":
		keys = {"Possible": "godot-focus-null-stay-possible", "Certain": "godot-focus-null-stay-certain",
			"Absent": "godot-focus-null-stay-absent"}
	elif kind == "NullOvertake":
		keys = {"Possible": "godot-focus-null-overtake-possible", "Certain": "godot-focus-null-overtake-certain",
			"Absent": "godot-focus-null-overtake-absent"}
	return texts.tr_key(keys[str(answer)])

func _compare_lines(compare: Dictionary, view: Dictionary) -> Array[String]:
	var kind: String = compare["kind"]
	var identity: Dictionary = compare["id"]
	var lines: Array[String] = [texts.tr_key("godot-compare-title"), texts.tr_key("godot-compare-note")]
	lines.append_array(_question_lines(kind, identity, view, false))
	lines.append(texts.tr_key("godot-compare-answer", {"choice": _answer_label(kind, compare["answer"])}))
	lines.append(texts.tr_key(_response_key(kind, compare["response"])))
	var proof: Dictionary = compare["evidence"]
	lines.append_array(_evidence_lines({"evidence": proof["abstich"], "absence": proof["absence"],
		"overtake": proof["overtake"], "next_lead": proof["next_lead"], "null_overtake": proof["null_overtake"], "augen": proof["augen"], "null_stay": proof["null_stay"], "null_exposure": proof["null_exposure"], "trick_safety": proof["trick_safety"], "trumpf_left": proof["trumpf_left"], "partner_lead": proof["partner_lead"]}, identity))
	var played: Array[String] = []
	for entry in compare["trick"]:
		played.append("%s: %s" % [_seat_name(entry[0]), _card(int(entry[1]))])
	lines.append(texts.tr_key("godot-compare-trick", {"cards": ", ".join(played)}))
	lines.append(texts.tr_key("godot-compare-winner", {"seat": _seat_name(compare["winner"])}))
	var occurred: bool = compare["occurred"]
	var keys: Dictionary = {"Abstich": ["godot-compare-abstich-yes", "godot-compare-abstich-no"],
		"Overtake": ["godot-compare-overtake-yes", "godot-compare-overtake-no"],
		"NextLead": ["godot-compare-next-lead-yes", "godot-compare-next-lead-no"],
		"NullOvertake": ["godot-compare-null-yes", "godot-compare-null-no"],
		"NullStay": ["godot-compare-stay-yes", "godot-compare-stay-no"],
		"TrickSafety": ["godot-compare-safety-yes", "godot-compare-safety-no"],
		"NullExposure": ["godot-compare-exposure-yes", "godot-compare-exposure-no"],
		"PartnerLead": ["godot-compare-partner-lead-yes", "godot-compare-partner-lead-no"]}
	lines.append(texts.tr_key(keys[kind][0 if occurred else 1], {"seat": _seat_name(identity["opponent"])}))
	return lines

func _toggle_compare() -> void:
	compare_open = not compare_open
	_show()

# The cards of a card-set mask, in index order.
func _mask_list(mask: int) -> Array[int]:
	var cards: Array[int] = []
	for i in range(32):
		if mask & (1 << i):
			cards.append(i)
	return cards

# The Drücken question (#677): two of the twelve own cards as a hypothetical
# discard and a game. Marking a card changes nothing; choosing a game with two
# marked cards asks the question. The real discard stays on the table below.
func _discard_choices(abstich: Dictionary, identity: Variant, view: Dictionary) -> void:
	var boundary := JSON.stringify(abstich["boundary"])
	if boundary != live_discard_boundary:
		live_discard_boundary = boundary
		live_discard_selection.clear()
	var cards := HFlowContainer.new()
	cards.name = "DiscardCards"
	%Dialogue/Buttons.add_child(cards)
	var games := HFlowContainer.new()
	games.name = "DiscardGames"
	%Dialogue/Buttons.add_child(games)
	var ready := func():
		for button in games.get_children():
			button.disabled = live_discard_selection.size() != 2
	for card in view["hand"]:
		var index := int(card)
		var mark := Button.new()
		mark.name = "DiscardCard%d" % index
		mark.icon = _face(index)
		mark.add_theme_constant_override("icon_max_width", 44)
		mark.text = _card(index)
		mark.toggle_mode = true
		mark.button_pressed = live_discard_selection.has(index)
		mark.toggled.connect(func(on):
			live_discard_selection.erase(index)
			if on:
				live_discard_selection.append(index)
			ready.call())
		cards.add_child(mark)
	for game in [{"Farbe": "Kreuz"}, {"Farbe": "Pik"}, {"Farbe": "Herz"}, {"Farbe": "Karo"}, "Grand"]:
		var button := Button.new()
		button.text = _game_name(game)
		button.toggle_mode = identity != null and _game_name(identity["asked"]) == _game_name(game)
		button.button_pressed = button.toggle_mode
		button.pressed.connect(func():
			var mask := 0
			for index in live_discard_selection:
				mask |= 1 << index
			_act({"SelectLiveDiscard": [abstich["boundary"], game, mask]}))
		games.add_child(button)
	ready.call()

# A labelled count of at most ten (the Trumpf above any card) in the dialogue.
func _count_box(id: String, key: String) -> SpinBox:
	var box := SpinBox.new()
	box.name = id
	box.max_value = 10
	box.prefix = texts.tr_key(key)
	box.accessibility_name = texts.tr_key(key)
	%Dialogue/Buttons.add_child(box)
	return box

func _show_abstich(abstich: Dictionary, view: Dictionary) -> void:
	var partner: bool = abstich["kind"] == "Overtake"
	var asks_lead: bool = abstich["kind"] == "NextLead"
	var asks_null: bool = abstich["kind"] == "NullOvertake"
	var asks_augen: bool = abstich["kind"] == "AugenBalance"
	var asks_stay: bool = abstich["kind"] == "NullStay"
	var asks_partner_lead: bool = abstich["kind"] == "PartnerLead"
	var asks_safety: bool = abstich["kind"] == "TrickSafety"
	var asks_exposure: bool = abstich["kind"] == "NullExposure"
	var asks_reading: bool = abstich["kind"] == "PublicReading"
	var asks_follow: bool = abstich["kind"] == "FollowSuit"
	var asks_target: bool = abstich["kind"] == "AugenTarget"
	var asks_standing: bool = abstich["kind"] == "TrumpfStanding"
	var asks_trumpf: bool = abstich["kind"] == "TrumpfLeft"
	var asks_range: bool = abstich["kind"] == "TrumpfRange"
	var asks_value: bool = abstich["kind"] == "HandValue"
	var asks_discard: bool = abstich["kind"] == "Discard"
	var asks_news: bool = abstich["kind"] == "TrickNews"
	var lines: Array[String] = [texts.tr_key("godot-live-discard-title" if asks_discard else "godot-live-hand-value-title" if asks_value else "godot-live-news-title" if asks_news else "godot-partner-lead-title" if asks_partner_lead else "godot-live-standing-title" if asks_standing else "godot-trumpf-title" if asks_trumpf else "godot-live-range-title" if asks_range else "godot-live-reading-title" if asks_reading else "godot-live-follow-title" if asks_follow else "godot-live-target-title" if asks_target else "godot-trick-safety-title" if asks_safety else "godot-live-null-exposure-title" if asks_exposure else "godot-augen-title" if asks_augen else "godot-null-stay-title" if asks_stay else "godot-null-overtake-title" if asks_null else "godot-next-lead-title" if asks_lead else ("godot-overtake-title" if partner else "live-abstich-title")), texts.tr_key("godot-live-discard-intro" if asks_discard else "godot-live-hand-value-intro" if asks_value else "live-abstich-note")]
	var identity = abstich["id"]
	if abstich["unsupported"]:
		lines.append(texts.tr_key("live-abstich-unsupported"))
	if asks_discard:
		if not abstich["unsupported"] or identity != null:
			lines.append(texts.tr_key("godot-live-discard-select"))
			_discard_choices(abstich, identity, view)
	elif asks_value:
		if not abstich["unsupported"] or identity != null:
			lines.append(texts.tr_key("godot-live-hand-value-select"))
			for game in [{"Farbe": "Kreuz"}, {"Farbe": "Pik"}, {"Farbe": "Herz"}, {"Farbe": "Karo"}, "Grand"]:
				_dialogue_button(_game_name(game), {"SelectLiveHandValue": [abstich["boundary"], game]},
					identity != null and _game_name(identity["asked"]) == _game_name(game))
	elif asks_range and (not abstich["unsupported"] or identity != null):
		lines.append(texts.tr_key("godot-live-range-select"))
		for choice in [["godot-live-range-choice-declarer-smallest", "Declarer", "Smallest"], ["godot-live-range-choice-declarer-largest", "Declarer", "Largest"],
				["godot-live-range-choice-partner-smallest", "Partner", "Smallest"], ["godot-live-range-choice-partner-largest", "Partner", "Largest"]]:
			_dialogue_button(texts.tr_key(choice[0]), {"SelectLiveTrumpfRange": [abstich["boundary"], {"whose": choice[1], "bound": choice[2]}]},
				identity != null and identity["range"]["whose"] == choice[1] and identity["range"]["bound"] == choice[2])
	elif asks_reading:
		if not abstich["unsupported"] or identity != null:
			lines.append(texts.tr_key("godot-live-reading-select", {"seat": _own_seat(view)}))
			_suit_seat_choices(abstich, identity, "SelectLivePublicReading", ["Vorhand", "Mittelhand", "Hinterhand"])
	elif asks_follow:
		if not abstich["unsupported"] or identity != null:
			lines.append(texts.tr_key("godot-live-follow-select"))
			var others: Array = view["players"].filter(func(info): return int(info["player"]) != 0).map(func(info): return info["seat"])
			others.sort_custom(func(a, b): return ["Vorhand", "Mittelhand", "Hinterhand"].find(a) < ["Vorhand", "Mittelhand", "Hinterhand"].find(b))
			_suit_seat_choices(abstich, identity, "SelectLiveFollowSuit", others)
	elif asks_target and (not abstich["unsupported"] or identity != null):
		lines.append(texts.tr_key("godot-live-target-select"))
		for side in ["Declarer", "Defenders"]:
			for threshold in [31, 61, 90]:
				_dialogue_button(texts.tr_key("godot-live-target-choice-declarer" if side == "Declarer" else "godot-live-target-choice-defenders", {"threshold": threshold}),
					{"SelectLiveAugenTarget": [abstich["boundary"], {"side": side, "threshold": threshold}]},
					identity != null and identity["target"]["side"] == side and int(identity["target"]["threshold"]) == threshold)
	elif not asks_news and (not abstich["unsupported"] or identity != null):
		lines.append(texts.tr_key("godot-live-standing-select" if asks_standing else "godot-live-null-exposure-select" if asks_exposure else "live-abstich-select"))
		for card in abstich["candidates"]:
			_dialogue_button(_suit_name(int(card) / 8) if asks_exposure else _card(int(card)), {"SelectLiveAbstich": [abstich["boundary"], int(card)]},
				identity != null and int(identity["card"]) == int(card), -1 if asks_exposure else int(card))
	if identity != null and identity["opponent"] != null:
		lines.append_array(_question_lines(abstich["kind"], identity, view, true))
	var step = abstich.get("observation")
	var observing: bool = step != null and step["pending"]
	if observing:
		lines.append(texts.tr_key("godot-focus-observe-title"))
		lines.append(texts.tr_key("godot-focus-observe-note"))
	elif step != null and step["response"] is Dictionary:
		lines.append(texts.tr_key("godot-focus-observed", {"choice": _observation_label(step["response"]["Chosen"], _live_skat(view))}))
		lines.append(texts.tr_key("godot-focus-observed-supported" if step["matching"] else "godot-focus-observed-other"))
	elif step != null:
		lines.append(texts.tr_key("godot-focus-observation-skipped"))
	var response = abstich["response"]
	if response != null:
		lines.append(texts.tr_key(_response_key(abstich["kind"], response)))
	lines.append_array(_evidence_lines(abstich, identity))
	if abstich["assisted"]:
		lines.append(texts.tr_key("live-abstich-assisted"))
	if observing:
		for option in step["options"]:
			_dialogue_button(_observation_label(option, _live_skat(view)), {"LiveAbstich": [identity, {"Observe": {"Card": int(option["Card"])} if option is Dictionary else option}]})
	if identity != null and identity["opponent"] != null and response == null and not observing:
		if asks_discard:
			var augen := _count_box("DiscardAugen", "godot-live-discard-augen-amount")
			augen.max_value = 22
			var open := _count_box("DiscardOpen", "godot-live-discard-open-amount")
			open.max_value = 4
			var send := Button.new()
			send.name = "DiscardSubmit"
			send.text = texts.tr_key("godot-live-discard-submit")
			send.pressed.connect(func(): _act({"LiveAbstich": [identity, {"Answer": {"Discard": {"augen": int(augen.value), "open_suits": int(open.value)}}}]}))
			%Dialogue/Buttons.add_child(send)
		elif asks_value:
			var held := OptionButton.new()
			held.name = "HandValueHeld"
			held.accessibility_name = texts.tr_key("godot-live-hand-value-held")
			held.add_item(texts.tr_key("godot-live-hand-value-mit"))
			held.add_item(texts.tr_key("godot-live-hand-value-ohne"))
			%Dialogue/Buttons.add_child(held)
			var amount := _count_box("HandValueSpitzen", "godot-live-hand-value-spitzen")
			amount.min_value = 1
			amount.max_value = 11
			var value := _count_box("HandValueValue", "godot-live-hand-value-value")
			value.max_value = 999
			var send := Button.new()
			send.name = "HandValueSubmit"
			send.text = texts.tr_key("godot-live-hand-value-submit")
			send.pressed.connect(func(): _act({"LiveAbstich": [identity, {"Answer": {"HandValue": {"mit": held.selected == 0, "spitzen": int(amount.value), "value": int(value.value)}}}]}))
			%Dialogue/Buttons.add_child(send)
		elif asks_standing:
			var fewest := _count_box("StandingMin", "godot-live-standing-min")
			var most := _count_box("StandingMax", "godot-live-standing-max")
			# The bounds stay ordered, so every submitted pair is accepted.
			fewest.value_changed.connect(func(v): most.value = maxf(most.value, v))
			most.value_changed.connect(func(v): fewest.value = minf(fewest.value, v))
			var send := Button.new()
			send.name = "StandingSubmit"
			send.text = texts.tr_key("godot-live-standing-submit")
			send.pressed.connect(func(): _act({"LiveAbstich": [identity, {"Answer": {"Bounds": {"min": int(fewest.value), "max": int(most.value)}}}]}))
			%Dialogue/Buttons.add_child(send)
		elif asks_trumpf:
			var bounds := []
			for bound in [["TrumpfMin", "godot-trumpf-min"], ["TrumpfMax", "godot-trumpf-max"]]:
				var spin := SpinBox.new()
				spin.name = bound[0]
				spin.min_value = 0
				spin.max_value = 11
				spin.accessibility_name = texts.tr_key(bound[1])
				%Dialogue/Buttons.add_child(spin)
				bounds.append(spin)
			var send := Button.new()
			send.name = "TrumpfSubmit"
			send.text = texts.tr_key("godot-trumpf-submit")
			send.pressed.connect(func(): _act({"LiveAbstich": [identity, {"Answer": {"Bounds": {"min": int(bounds[0].value), "max": int(bounds[1].value)}}}]}))
			%Dialogue/Buttons.add_child(send)
		elif asks_augen or asks_range:
			var amount := SpinBox.new()
			amount.name = "AugenAmount"
			amount.min_value = 0
			amount.max_value = 11 if asks_range else 120
			amount.accessibility_name = texts.tr_key("godot-live-range-amount" if asks_range else "godot-augen-amount")
			%Dialogue/Buttons.add_child(amount)
			var submit := Button.new()
			submit.name = "AugenSubmit"
			submit.text = texts.tr_key("godot-augen-submit")
			submit.pressed.connect(func(): _act({"LiveAbstich": [identity, {"Answer": {"Count": int(amount.value)}}]}))
			%Dialogue/Buttons.add_child(submit)
		elif asks_reading:
			var names := {"seat": _seat_name(identity["opponent"]), "suit": _suit_name(int(identity["card"]) / 8)}
			for answer in [["godot-focus-reading-possible", "Possible"], ["godot-focus-reading-certain", "Certain"], ["godot-focus-reading-absent", "Absent"]]:
				_dialogue_button(texts.tr_key(answer[0], names), {"LiveAbstich": [identity, {"Answer": answer[1]}]})
		elif asks_follow:
			var names := {"seat": _seat_name(identity["opponent"]), "suit": _suit_name(int(identity["card"]) / 8)}
			for answer in [["godot-focus-follow-possible", "Possible"], ["godot-focus-follow-certain", "Certain"], ["godot-focus-follow-absent", "Absent"]]:
				_dialogue_button(texts.tr_key(answer[0], names), {"LiveAbstich": [identity, {"Answer": answer[1]}]})
		elif asks_news:
			for answer in [["godot-live-news-answer-0", 0], ["godot-live-news-answer-1", 1], ["godot-live-news-answer-2", 2]]:
				_dialogue_button(texts.tr_key(answer[0]), {"LiveAbstich": [identity, {"Answer": {"Count": answer[1]}}]})
		elif asks_lead:
			for leader in ["Vorhand", "Mittelhand", "Hinterhand"]:
				for position in [1, 2, 3]:
					_dialogue_button(texts.tr_key("godot-focus-next-lead-choice", {"seat": _seat_name(leader), "position": _next_lead_position(position)}),
						{"LiveAbstich": [identity, {"Answer": {"NextLead": {"leader": leader, "declarer_position": position}}}]})
		else:
			for answer in ([["godot-focus-partner-lead-possible", "Possible"], ["godot-focus-partner-lead-certain", "Certain"], ["godot-focus-partner-lead-absent", "Absent"]] if asks_partner_lead else [["godot-focus-target-reached", "Certain"], ["godot-focus-target-open", "Possible"], ["godot-focus-target-missed", "Absent"]] if asks_target else [["godot-live-safety-possible", "Possible"], ["godot-live-safety-certain", "Certain"], ["godot-live-safety-absent", "Absent"]] if asks_safety else [["godot-live-null-exposure-possible", "Possible"], ["godot-live-null-exposure-certain", "Certain"], ["godot-live-null-exposure-absent", "Absent"]] if asks_exposure else [["godot-focus-null-stay-possible", "Possible"], ["godot-focus-null-stay-certain", "Certain"], ["godot-focus-null-stay-absent", "Absent"]] if asks_stay else [["godot-focus-null-overtake-possible", "Possible"], ["godot-focus-null-overtake-certain", "Certain"], ["godot-focus-null-overtake-absent", "Absent"]] if asks_null else [["focus-possible", "Possible"], ["focus-certain", "Certain"], ["focus-absent", "Absent"]]):
				_dialogue_button(texts.tr_key(answer[0]), {"LiveAbstich": [identity, {"Answer": answer[1]}]})
		_dialogue_button(texts.tr_key("live-abstich-help"), {"LiveAbstich": [identity, "Help"]})
		_dialogue_button(texts.tr_key("quiz-skip"), {"LiveAbstich": [identity, "Skip"]})
	if observing:
		if response == null:
			_dialogue_button(texts.tr_key("live-abstich-help"), {"LiveAbstich": [identity, "Help"]})
		_dialogue_button(texts.tr_key("quiz-skip"), {"LiveAbstich": [identity, "Skip"]})
	if app.live_practice_family() != "":
		var practise := Button.new()
		practise.name = "PractiseLive"
		practise.text = texts.tr_key("godot-practise-theme")
		practise.pressed.connect(_practise_live)
		%Dialogue/Buttons.add_child(practise)
	_dialogue_button(texts.tr_key("live-abstich-return"), "CloseLiveAbstich")
	%Dialogue/Text.text = "\n".join(lines)
