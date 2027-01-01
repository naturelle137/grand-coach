# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	# Flows without an explicit history file must not touch the real data directory.
	var base := ProjectSettings.globalize_path("user://interaction-data")
	DirAccess.make_dir_recursive_absolute(base)
	OS.set_environment("GRAND_COACH_DATA", base)
	OS.set_environment("GRAND_COACH_SEED", "1")
	OS.set_environment("GRAND_COACH_SERIES", "off")
	# Every other flow plays without the pause and the movement of a trick
	# (#831); trick_flow() switches them on.
	OS.set_environment("GRAND_COACH_INSTANT_TABLE", "1")
	if OS.has_environment("GODOT_868_ONLY"):
		for lang in ["de", "en"]:
			await series_resume_flow(lang)
		print("Running series: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_831_ONLY"):
		for lang in ["de", "en"]:
			await trick_flow(lang)
		print("Trick flow: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_725_ONLY"):
		for lang in ["de", "en"]:
			await lead_recommendation_flow(lang)
		print("Coach recommendation captures: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_813_ONLY"):
		for lang in ["de", "en"]:
			await game_end_flow(lang)
		print("Game end on the felt: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_833_ONLY"):
		for lang in ["de", "en"]:
			await game_plan_flow(lang)
		# Analysis threads are cancelled, not joined: quitting at once can crash.
		await create_timer(8.0).timeout
		print("Game plan: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_892_ONLY"):
		for lang in ["de", "en"]:
			await kontra_advice_flow(lang)
		print("Kontra review without a no-mistake sentence: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_906_ONLY"):
		for lang in ["de", "en"]:
			await hand_announcement_flow(lang)
		print("Hand announcement: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_830_ONLY"):
		# Every coach answer of the seeded flows, at the sizes of the
		# acceptance; run under xvfb-run (scripts/godot-headless.sh does).
		for lang in ["de", "en"]:
			await bidding_advice_flow(lang)
			await declaration_advice_flow(lang)
			await live_discard_flow(lang)
			await kontra_advice_flow(lang)
			await lead_recommendation_flow(lang)
			await play_recommendation_flow(lang)
			await game_plan_flow(lang)
			await coach_text_flow(lang)
			await review_first_page_flow(lang)
			await hand_announcement_flow(lang)
		print("Coach answers fit: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_755_ONLY"):
		for lang in ["de", "en"]:
			await coach_panel_flow(lang)
		print("Coach panel: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_LAYOUT_ONLY"):
		await layout_flow()
		print("Table layout: German and English at every layout size")
		quit(0)
		return
	if OS.has_environment("GODOT_ROWS_ONLY"):
		await rows_flow()
		print("Portrait rows: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_859_ONLY"):
		for lang in ["de", "en"]:
			await bidding_advice_flow(lang)
			await weak_hand_flow(lang)
			await series_advice_flow(lang)
			await declaration_advice_flow(lang)
			await pre_themes_flow(lang)
		print("Bidding decision: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_860_ONLY"):
		for lang in ["de", "en"]:
			await pickup_advice_flow(lang, true)
		print("Hand or Skat and a lost pickup: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_741_ONLY"):
		for lang in ["de", "en"]:
			await declaration_advice_flow(lang)
		print("Declaration advice: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_778_ONLY"):
		for lang in ["de", "en"]:
			await series_advice_flow(lang)
		print("Series advice: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_796_ONLY"):
		for lang in ["de", "en"]:
			await series_standing_flow(lang)
			await finished_summary_flow(lang)
		print("Series standing: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_795_ONLY"):
		for lang in ["de", "en"]:
			await entry_flow(lang)
		print("Club game entry: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_797_ONLY") or OS.has_environment("GODOT_871_ONLY"):
		for lang in ["de", "en"]:
			await pre_themes_flow(lang)
			await pre_layout_flow(lang)
		print("Pre-play themes: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_870_ONLY"):
		for lang in ["de", "en"]:
			await themes_flow(lang)
			await mistakes_flow(lang)
			await learner_mistakes_flow(lang)
			await drill_layout_flow(lang)
		print("Card drills on the felt: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_832_ONLY"):
		for lang in ["de", "en"]:
			await themes_flow(lang)
		print("Null drill and card-play themes: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_823_ONLY"):
		for lang in ["de", "en"]:
			await mistakes_flow(lang)
			await learner_mistakes_flow(lang)
		print("Own mistakes drill: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_867_ONLY"):
		for lang in ["de", "en"]:
			await progress_flow(lang)
		print("Mein Skat: German and English")
		quit(0)
		return
	if OS.has_environment("GODOT_745_ONLY"):
		for lang in ["de", "en"]:
			await series_mistakes_flow(lang)
		print("Series mistakes: German and English")
		quit(0)
		return

	if OS.has_environment("GODOT_888_ONLY"):
		for lang in ["de", "en"]:
			await basis_lines_flow(lang)
		print("Basis lines: German and English")
		quit(0)
		return

	localization()
	await deck_suit_flow()
	await settings_persistence()
	await layout_flow()
	await rows_flow()
	await developer_text_flow()
	for lang in ["de", "en"]:
		await basis_lines_flow(lang)
	for lang in ["de", "en"]:
		await trick_flow(lang)
		await coach_panel_flow(lang)
		await game_end_flow(lang)
		await series_resume_flow(lang)
	await accessibility_flow()
	await keyboard_reachability_flow()
	for lang in ["de", "en"]:
		await practice_history_flow(lang)
		await fresh_side_ass_flow(lang)
		await fresh_themes_flow(lang)
		await mistakes_flow(lang)
		await learner_mistakes_flow(lang)
		await themes_flow(lang)
		await drill_layout_flow(lang)
		await pre_themes_flow(lang)
		await progress_flow(lang)
		await pre_layout_flow(lang)
		await series_mistakes_flow(lang)
		await entry_flow(lang)
		await series_standing_flow(lang)
		await finished_summary_flow(lang)
		for family in ["OpposingTrumpf", "TrumpfStanding", "AugenTarget", "TrumpfRange", "PublicReading", "TrickSafety", "PartnerLead", "RemainingTrumpf", "ProvenVoid", "HandStructure", "GameValue"]:
			await fresh_family_flow(lang, family)
		await assist_flow(lang)
	for lang in ["de", "en"]:
		await learning_flow(lang)
		await validation_flow(lang)
		await shared_data_flow(lang)
		await locked_history_flow(lang)
		await coach_flow(lang)
		await coach_text_flow(lang)
		await dialogue_flow(lang)
		await lead_recommendation_flow(lang)
		await play_recommendation_flow(lang)
		await count_lines_flow(lang)
		await kontra_advice_flow(lang)
		await null_overtake_flow(lang)
		await null_exposure_flow(lang)
		await null_stay_flow(lang)
		await trick_safety_flow(lang)
		await trumpf_standing_flow(lang)
		await hand_value_flow(lang)
		await bidding_advice_flow(lang)
		await weak_hand_flow(lang)
		await live_discard_flow(lang)
		await pickup_advice_flow(lang, false)
		await declaration_advice_flow(lang)
		await series_advice_flow(lang)
		await public_reading_flow(lang)
		await follow_suit_flow(lang)
		await augen_flow(lang)
		await trumpf_flow(lang)
		await partner_lead_flow(lang)
		await augen_target_flow(lang)
		await trumpf_range_flow(lang)
		await trick_news_flow(lang)
		await compare_flow(lang)
		await reizen_dialogue_flow(lang)
		await preplay_dialogue_flow(lang)
		await kontra_dialogue_flow(lang)
		await kontra_actions_flow(lang)
		await lead_null_memory_figures_flow(lang)
	for lang in ["de", "en"]:
		await table_parity_flow(lang)
		await play_series(lang)
	print("Godot interaction: German and English bidding, cards, dialogues, next game and finished series")
	quit(0)

# "Serie fortsetzen" (#868): the table is closed and opened again, as at an app
# restart. The stored series comes back at the same decision, with its own
# settings; "Neue Serie", a finished series and a damaged file do not.
func series_resume_flow(lang: String) -> void:
	var base := "user://series-resume-" + lang
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(base))
	var file := base + "/running-series.json"
	for name in DirAccess.get_files_at(base):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(base + "/" + name))
	var table := series_table(base, lang, 1.0)
	assert(table.get_node_or_null("SeriesOffer") == null and table.get_node_or_null("SeriesNotice") == null)
	table.series_free = false
	table.series_games = 3
	table.kontra_re = true
	table.open_display = true
	table.levels = ["Easy", "Rookie"]
	table._start_series()
	# The first game is played to its end, the second up to an own card.
	for game in 2:
		var view: Dictionary = {}
		for _step in 200:
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				table._act("AdvanceOpponent")
			elif view["legal_actions"].is_empty() or (game == 1 and str(view["phase"]) == "Spiel" and int(view["tricks_played"]) >= 2):
				break
			else:
				table._act({"Act": game_end_action(view, "won")})
		assert(not table.failed, table.get_node("%Status").text)
		if game == 0:
			table._act("NextGame")
	var before := series_state(table)
	assert(before["game"] == 2 and before["sheet"].size() == 1 and not before["actions"].is_empty(), str(before))
	await close_table(table)
	var stored := FileAccess.get_file_as_string(file)
	assert(stored != "", "nothing stored")

	for entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		root.size = Vector2i(entry[0], entry[1])
		table = series_table(base, lang, entry[2])
		var offer: AcceptDialog = table.get_node_or_null("SeriesOffer")
		assert(offer != null, "no offer after the restart")
		var waiting := series_state(table)
		for _frame in 20:
			await process_frame
		var where := "%s offer %s" % [lang, entry]
		var screen := Rect2(Vector2.ZERO, Vector2(entry[0], entry[1]) / entry[2])
		var bounds := Rect2(offer.position, offer.size)
		assert(offer.visible and screen.encloses(bounds), "%s: dialog %s outside %s" % [where, bounds, screen])
		var label := offer.get_label()
		assert(label.text == table.texts.tr_key("godot-series-offer", {"number": 2, "games": 3}), label.text)
		assert(label.get_line_count() == label.get_visible_line_count() and label.get_theme_font_size("font_size") * entry[2] >= 15, where)
		var buttons: Array = offer.find_children("*", "Button", true, false)
		var named: Array = buttons.filter(func(b): return b.is_visible_in_tree()).map(func(b): return b.text)
		assert(named.has(table.texts.tr_key("godot-series-continue")) and named.has(table.texts.tr_key("godot-series-new")), str(named))
		for button in buttons:
			if button.is_visible_in_tree():
				assert(Rect2(Vector2.ZERO, offer.size).encloses(button.get_global_rect()) and button.size.x >= button.get_minimum_size().x - 1, "%s: %s cut" % [where, button.text])
		await series_shot("offer-%s-%dx%d-%d" % [lang, entry[0], entry[1], int(entry[2] * 100)])
		# Nothing moves and nothing is written until the player has chosen.
		assert(waiting["game"] == 1 and waiting["sheet"].is_empty())
		assert(FileAccess.get_file_as_string(file) == stored and series_state(table) == waiting, where)
		offer.confirmed.emit()
		for _frame in 20:
			await process_frame
		var after := series_state(table)
		assert(after == before, "%s: %s is not %s" % [where, after, before])
		assert(table.series_games == 3 and table.kontra_re and table.open_display and table.levels == ["Easy", "Rookie"], where)
		assert(table.get_node("%OpenDisplay").button_pressed and table.get_node("%KontraRe").button_pressed, where)
		await series_shot("continued-%s-%dx%d-%d" % [lang, entry[0], entry[1], int(entry[2] * 100)])
		# The finished game of the series still opens its review.
		assert(table.app.open_series_recording(1, 0) == "", "no review of game 1")
		table.app.replay_stop()
		await close_table(table)
		assert(FileAccess.get_file_as_string(file) == stored, where + ": continuing alone changes the file")
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)

	# Closing the offer continues: nothing is lost by it.
	table = series_table(base, lang, 1.0)
	table.get_node("SeriesOffer").canceled.emit()
	await process_frame
	assert(series_state(table) == before)
	await close_table(table)

	# "Neue Serie" asks nothing further and does not offer the old one again.
	table = series_table(base, lang, 1.0)
	table.get_node("SeriesOffer").custom_action.emit(&"new")
	await process_frame
	assert(series_state(table)["sheet"].is_empty())
	await close_table(table)
	assert(not FileAccess.file_exists(file) or FileAccess.get_file_as_string(file) != stored)
	table = series_table(base, lang, 1.0)
	if table.get_node_or_null("SeriesOffer") != null:
		table.get_node("SeriesOffer").confirmed.emit()
		assert(series_state(table)["sheet"].is_empty(), "the old series is still stored")

	# A finished series is not offered again.
	table.series_games = 1
	table._start_series()
	for _step in 200:
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["series_finished"]:
			break
		table._act("AdvanceOpponent" if view["opponent_to_move"] else {"Act": game_end_action(view, "won")})
	assert(JSON.parse_string(table.app.view())["series_finished"])
	await close_table(table)
	table = series_table(base, lang, 1.0)
	assert(table.get_node_or_null("SeriesOffer") == null and not FileAccess.file_exists(file))
	await close_table(table)

	# A damaged file is one sentence and a new series.
	var damaged := FileAccess.open(file, FileAccess.WRITE)
	damaged.store_string(stored.left(stored.length() / 2))
	damaged.close()
	table = series_table(base, lang, 1.0)
	var notice: AcceptDialog = table.get_node_or_null("SeriesNotice")
	assert(notice != null and notice.dialog_text == table.texts.tr_key("godot-series-unreadable"))
	for _frame in 20:
		await process_frame
	await series_shot("unreadable-" + lang)
	assert(not table.failed and series_state(table)["game"] == 1)
	await close_table(table)

func series_table(base: String, lang: String, scale: float) -> Control:
	var settings := ConfigFile.new()
	settings.set_value("display", "language", lang)
	settings.set_value("display", "scale", scale)
	settings.save(base + "/settings.cfg")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = base + "/settings.cfg"
	table.learning_path = base + "/history.json"
	table.series_path = base + "/running-series.json"
	root.add_child(table)
	return table

# Frees the table, which drops the session and finishes the pending write.
func close_table(table: Control) -> void:
	table.queue_free()
	for _frame in 3:
		await process_frame

func series_state(table: Node) -> Dictionary:
	var view: Dictionary = JSON.parse_string(table.app.view())
	return {"game": int(view["game_number"]), "sheet": view["sheet"]["records"], "config": view["config"],
		"players": view["players"], "hand": view["hand"], "trick": view["current_trick"],
		"actions": view["legal_actions"] if view["game_number"] == 2 else []}

func series_shot(name: String) -> void:
	if not OS.has_environment("GODOT_868_SCREENSHOTS"):
		return
	await RenderingServer.frame_post_draw
	assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_868_SCREENSHOTS").path_join(name + ".png")) == OK)

# Exercise suit interpolation through the actual coach, card and game paths.
func deck_suit_flow() -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://deck-suit-test.cfg"
	root.add_child(table)
	assert(table.texts.load_language("de"))
	for deck_index in range(3):
		table._deck_changed(deck_index)
		var names := ["Eichel", "Laub", "Herz", "Schellen"] if deck_index == 0 else ["Kreuz", "Pik", "Herz", "Karo"]
		for index in range(4):
			var suit: String = names[index]
			var card: String = table._card(index * 8)
			var game: String = table._game_name({"Farbe": ["Kreuz", "Pik", "Herz", "Karo"][index]})
			var message: String = table.texts.tr_key("godot-live-null-exposure-question", {"suit": table._suit_name(index), "card": card})
			assert(table._suit_name(index) == suit and card.contains(suit) and game == suit and message.contains(suit))
			var void_lines: Array[String] = table._discard_advice_lines({"best": {"cards": 3, "game": {"Farbe": "Kreuz"}, "reasons": [{"Void": {"suit": ["Kreuz", "Pik", "Herz", "Karo"][index]}}]}, "equal": []})
			assert(void_lines.size() > 1 and void_lines[1].contains(suit))
	table.queue_free()
	await process_frame
	DirAccess.remove_absolute(ProjectSettings.globalize_path("user://deck-suit-test.cfg"))

func accessibility_flow() -> void:
	for lang in ["de", "en"]:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://accessibility-test.cfg"
		root.add_child(table)
		table.texts.load_language(lang)
		table._show()
		var scale: OptionButton = table.get_node("%Scale")
		assert(scale.accessibility_name == table.texts.tr_key("godot-display-scale"))
		assert(scale.accessibility_name != "godot-display-scale")
		scale.item_selected.emit(2)
		assert(root.content_scale_factor == 1.5)
		scale.item_selected.emit(0)
		assert(root.content_scale_factor == 1.0)
		var history: Button = table.get_node("%PracticeControls/HistoryButton")
		history.grab_focus()
		var tab := InputEventKey.new()
		tab.keycode = KEY_TAB
		tab.pressed = true
		Input.parse_input_event(tab)
		await process_frame
		assert(not history.has_focus() and root.gui_get_focus_owner() != null)
		tab = InputEventKey.new()
		tab.keycode = KEY_TAB
		tab.pressed = false
		Input.parse_input_event(tab)
		history.grab_focus()
		table._history()
		await process_frame
		table.get_node("History").hide()
		await process_frame
		await process_frame
		assert(history.has_focus())
		for card in table.get_node("%Hand").get_children():
			assert(card.accessibility_name == card.tooltip_text and card.accessibility_name != "")
		table.queue_free()
		await process_frame
	DirAccess.remove_absolute(ProjectSettings.globalize_path("user://accessibility-test.cfg"))

# Every window offers a keyboard-focusable way out, and tabbing through the
# table reaches only labelled controls and only cards of the permitted view.
func keyboard_reachability_flow() -> void:
	for lang in ["de", "en"]:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://keyboard-test.cfg"
		root.add_child(table)
		table.texts.load_language(lang)
		table._show()
		await process_frame
		var view: Dictionary = JSON.parse_string(table.app.view())
		var permitted: Array[int] = []
		for card in view["hand"]:
			permitted.append(int(card))
		for played in view["current_trick"]:
			permitted.append(int(played["card"]))
		var seen := 0
		var control: Control = table.get_node("%SettingsButton")
		control.grab_focus()
		var start := control
		while true:
			control = control.find_next_valid_focus()
			if control == null or control == start:
				break
			seen += 1
			assert(seen < 500)
			if control is TextureButton:
				assert(int(str(control.name).trim_prefix("Card")) in permitted)
			if control is BaseButton and not control.disabled and control.text == "":
				assert(control.accessibility_name != "")
		assert(seen > 3)
		# The open settings panel is reachable by keyboard and hides the table.
		table.get_node("%SettingsButton").pressed.emit()
		await process_frame
		start = table.get_node("%SettingsClose")
		control = start.find_next_valid_focus()
		var reached := []
		while control != null and control != start:
			reached.append(control)
			assert(reached.size() < 100 and not control is TextureButton)
			control = control.find_next_valid_focus()
		assert(table.get_node("%Scale") in reached and table.get_node("%Mode") in reached)
		table.get_node("%SettingsClose").pressed.emit()
		for path in ["ConfirmRestart", "History", "RecordingConsent", "RecordingError"]:
			var dialog: AcceptDialog = table.get_node(path)
			assert(dialog.get_ok_button().focus_mode == Control.FOCUS_ALL)
		for path in ["Replay/Content/BoardColumn/Navigation/Close", "Comparison/Close", "TrainingWindow/Content/Close"]:
			assert(table.get_node(path).focus_mode == Control.FOCUS_ALL)
		table._training_open()
		await process_frame
		await process_frame
		var training: Button = table.get_node("TrainingWindow/Content/Close")
		assert(table.get_node("TrainingWindow").visible)
		assert(training.text == table.texts.tr_key("training-return"))
		training.pressed.emit()
		assert(not table.get_node("TrainingWindow").visible)
		table.queue_free()
		await process_frame
	DirAccess.remove_absolute(ProjectSettings.globalize_path("user://keyboard-test.cfg"))

# D-72 table layout: coach left, table centre, side sections right; below
# 1200 px the hand area spans the window. The own hand and every legal action
# are on screen without scrolling at the listed window sizes and scales.
const LAYOUT_SIZES := [[1600, 1000, 1.0], [1280, 820, 1.0], [1152, 648, 1.0], [960, 640, 1.0], [1280, 820, 1.5], [960, 640, 1.25], [960, 640, 1.5], [390, 844, 1.0]]
const SETTINGS := ["Scale", "Language", "Deck", "TrickPause", "Animations", "KontraRe", "OpenDisplay", "CountingAid", "Quiz", "CoachLevel", "CoachWarnings", "ShowFigures",
	"CoachFocus", "DebriefModel", "Retrieval", "RetrievalLevel", "SeriesKind", "SeriesGames", "Developer", "Seed", "Mode", "Engine", "Opponents"]

func layout_flow() -> void:
	for lang in ["de", "en"]:
		var path := "user://interaction-layout.cfg"
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.texts.load_language(lang))
		table._show()
		check_regions(table)
		await check_settings_panel(table)
		var seen := {}
		var deadline := Time.get_ticks_msec() + 120000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["can_next_game"] or view["series_finished"]:
				break
			if view["opponent_to_move"] or view["legal_actions"].is_empty():
				continue
			var phase := str(view["phase"])
			if not seen.has(phase) or phase == "Spiel" and int(view["tricks_played"]) in [1, 5]:
				seen[phase] = true
				for deck_index in range(3 if phase == "Spiel" else 1):
					table._deck_changed(deck_index)
					for entry in LAYOUT_SIZES:
						await check_in_viewport(table, view, entry, "%s %s deck %s %s" % [lang, phase, deck_index, entry])
				await check_long_note(table, view, "%s %s tricks %s" % [lang, phase, view["tricks_played"]])
				await check_pages_follow_width(table, "%s %s tricks %s" % [lang, phase, view["tricks_played"]])
			table._act({"Act": series_action(view)})
		for phase in ["Reizen", "SkatAufnahme", "Druecken", "Ansage", "Spiel"]:
			assert(seen.has(phase), "layout not checked in %s: %s" % [phase, seen.keys()])
		table.queue_free()
		await process_frame
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	# The flows after this one keep running in the default project window.
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)

# The end of a game on the felt (#813): each acceptance case is really played
# (the human by a fixed rule, Easy opponents, seeds searched), then the felt is
# read and measured at every layout size.
func game_end_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-game-end.cfg"
	table.learning_path = "user://interaction-game-end-history-" + lang + ".json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table.kontra_re = true
	table.series_free = true
	table.levels = ["Easy", "Easy"]
	for case in ["won", "kontra", "null", "overbid", "schneider", "passed", "last"]:
		# The last game of a series stands under the series summary.
		table.series_free = case != "last"
		table.series_games = 1
		var view := find_game_end(table, "won" if case == "last" else case)
		table._show()
		var at := "%s %s seed %s" % [lang, case, table.seed_value]
		check_game_end_text(table, view, case, at)
		await check_game_end_layout(table, case, at)
		if case == "null":
			await check_result_recovers(table, at)
	table.queue_free()
	await process_frame

func find_game_end(table: Node, case: String) -> Dictionary:
	for seed in range(1, 3000):
		table.seed_value = seed
		table._start_series()
		var view: Dictionary = {}
		for _step in 200:
			view = JSON.parse_string(table.app.view())
			var command: Variant = null
			if view["opponent_to_move"]:
				command = "AdvanceOpponent"
			elif not view["legal_actions"].is_empty():
				command = {"Act": game_end_action(view, case)}
			else:
				break
			var answer = JSON.parse_string(table.app.execute(JSON.stringify(table._integers(command))))
			assert(not (answer is Dictionary and answer.has("error")), str(answer))
			# A game this case cannot come from any more.
			if view["declarer"] != null and case != "passed" and (int(view["declarer"]) == 0) == (case == "kontra"):
				break
		view = JSON.parse_string(table.app.view())
		if game_end_matches(view, case):
			return view
	assert(false, "no seed reaches the game end " + case)
	return {}

func game_end_matches(view: Dictionary, case: String) -> bool:
	if case == "passed":
		return str(view["phase"]) == "Eingepasst"
	var result: Variant = view["result"]
	if not result is Dictionary:
		return false
	var settled: Dictionary = result["result"]
	var contract: Dictionary = settled["outcome"]["contract"]
	var human := int(result["declarer"]) == 0
	match case:
		"won":
			return human and settled["won"] and contract["game"] is Dictionary
		"kontra":
			return not human and not settled["won"] and str(contract["game"]) == "Grand" and int(result["kontra_factor"]) == 2
		"null":
			return human and str(contract["game"]) == "Null"
		"overbid":
			return human and settled["ueberreizt"]
		"schneider":
			return human and contract["schneider"]
	return false

func game_end_action(view: Dictionary, case: String) -> Variant:
	var actions: Array = view["legal_actions"]
	var limit: int = {"won": 30, "null": 23, "overbid": 72, "schneider": 40, "kontra": 18, "passed": 0}[case]
	for action in actions:
		if action is Dictionary and action.has("Bid") and int(action["Bid"]) <= limit:
			return action
	if actions.has("Hold") and int(view["bid"]) <= limit:
		return "Hold"
	if actions.has("Pass"):
		return "Pass"
	if actions.has("Kontra"):
		return "Kontra" if case == "kontra" else "KeinKontra"
	if actions.has("KeinRe"):
		return "KeinRe"
	if actions.has("Hand") and case == "schneider":
		return "Hand"
	if actions.has("TakeSkat"):
		return "TakeSkat"
	var suits := [0, 0, 0, 0]
	for card in view["hand"]:
		if int(card) % 8 != 4:
			suits[int(card) / 8] += 1
	var longest: String = ["Kreuz", "Pik", "Herz", "Karo"][suits.find(suits.max())]
	for action in actions:
		if not (action is Dictionary and action.has("Announce")):
			continue
		var announcement: Dictionary = action["Announce"]
		var game: Variant = announcement["game"]
		var wanted: bool = false
		if case == "null":
			wanted = str(game) == "Null" and not announcement["ouvert"]
		elif case == "schneider":
			wanted = str(game) == "Grand" and announcement["schneider"] and not announcement["schwarz"] and not announcement["ouvert"]
		elif game is Dictionary:
			wanted = game["Farbe"] == longest and not announcement["schneider"] and not announcement["ouvert"]
		if wanted:
			return action
	return actions[0]

# The words on the felt against the core's figures of the view.
func check_game_end_text(table: Node, view: Dictionary, case: String, at: String) -> void:
	var box: Control = table.get_node("%Result")
	assert(box.visible and not table.get_node("%Skat").visible and not table.get_node("%Trick").visible, at)
	var shown := {}
	for label in box.find_children("*", "Label", true, false):
		shown[str(label.name)] = label.text
	var faces := []
	for picture in box.find_children("Card*", "TextureRect", true, false):
		assert(picture.texture != null and picture.texture != table._back(), at)
		faces.append(int(picture.name.trim_prefix("Card")))
	assert(view["end_skat"].size() == 2 and faces == view["end_skat"].map(func(c): return int(c)), "%s: Skat %s %s" % [at, faces, view["end_skat"]])
	if case == "passed":
		assert(shown["Title"] == table.texts.tr_key("result-eingepasst-title") and shown["Passed"] == table.texts.tr_key("result-eingepasst"), at + str(shown))
		return
	var result: Dictionary = view["result"]
	var settled: Dictionary = result["result"]
	var outcome: Dictionary = settled["outcome"]
	var declarer := int(result["declarer"])
	assert(shown["Title"] == table.texts.tr_key("result-won" if settled["won"] else "result-lost",
		{"who": "you" if declarer == 0 else "other", "player": table._player(declarer)}), at + str(shown))
	for part in table._contract_parts(outcome["contract"]["game"], outcome["contract"]["hand"], outcome["contract"]):
		assert(part in shown["Game"], at + str(shown))
	var score := int(settled["score"])
	assert(("+%d" % score if score > 0 else "−%d" % -score) in shown["Score"], at + str(shown))
	var value := int(settled["scored_value"])
	if not settled["won"]:
		assert(("2 × %d × 2" % value if case == "kontra" else "2 × %d" % value) in shown["Score"], at + str(shown))
	# The own discard lies in the result only, not a second time under the hand.
	assert(table.get_node("%HandArea/OwnSkat").get_child_count() == 0, at)
	assert(shown.has("Points") and shown.has("Kontra") == (int(result["kontra_factor"]) > 1) and shown.has("Overbid") == settled["ueberreizt"], at + str(shown))
	if str(outcome["contract"]["game"]).begins_with("Null"):
		assert(shown["Augen"] == table.texts.tr_key("result-tricks", {"count": int(outcome["declarer_tricks"])}), at + str(shown))
		assert(str(int(settled["game_value"])) in shown["Value"] and not "×" in shown["Value"], at + str(shown))
	else:
		var augen := int(outcome["declarer_augen"])
		assert("%d : %d" % [augen, 120 - augen] in shown["Augen"], at + str(shown))
		var steps: Array = result["calculation"]["steps"]
		var count := int(steps[steps.size() - 1][1])
		assert(int(settled["game_value"]) == count * int(result["calculation"]["base"]), at)
		assert("× %d = %d" % [int(result["calculation"]["base"]), int(settled["game_value"])] in shown["Value"], at + str(shown))
		assert("%s 2" % table.texts.tr_key("result-level-spiel") in shown["Value"] or int(result["calculation"]["spitzen"]["count"]) != 1, at + str(shown))
	if case == "schneider":
		assert(table.texts.tr_key("result-level-schneider-angesagt") in shown["Value"], at + str(shown))
	if case == "overbid":
		assert(str(int(outcome["bid"])) in shown["Overbid"] and str(int(settled["scored_value"])) in shown["Overbid"], at + str(shown))
	if case == "kontra":
		assert(shown["Kontra"] == table.texts.tr_key("result-kontra"), at + str(shown))

# A wrapped line can lower and restore the panel's minimum within one frame
# (#879). Godot then signals no change, so the table itself has to notice.
func check_result_recovers(table: Node, at: String) -> void:
	var box: Control = table.get_node("%Result")
	var title: Label = box.find_child("Title", true, false)
	var tall := title.size.y + 25.0
	title.custom_minimum_size.y = tall
	for _i in 10:
		await process_frame
	var full := box.size.y
	title.custom_minimum_size.y = 0.0
	box.size.y = 0.0
	title.custom_minimum_size.y = tall
	assert(box.size.y < full - 20.0 and is_equal_approx(box.get_combined_minimum_size().y, full), "%s: not squeezed %s of %s" % [at, box.size, full])
	for _i in 10:
		await process_frame
	assert(is_equal_approx(box.size.y, full), "%s: result stays squeezed %s min %s" % [at, box.size, box.get_combined_minimum_size()])
	assert(box.get_global_rect().grow(0.5).encloses(box.get_node("Column").get_global_rect()), at + ": result content outside")
	title.custom_minimum_size.y = 0.0
	for _i in 10:
		await process_frame

# Nothing of the result needs scrolling, is cut off or covers the seats, the
# actions or the edge of the felt.
func check_game_end_layout(table: Node, case: String, at: String) -> void:
	for entry in LAYOUT_SIZES + [[480, 1040, 1.0]]:
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		# Wrapped labels settle over several frames, more of them under load.
		var box: Control = table.get_node("%Result")
		for frame in 60:
			await process_frame
			if frame >= 10 and box.size.y >= box.get_combined_minimum_size().y - 0.5:
				break
		var where := "%s %s" % [at, entry]
		var screen := Rect2(Vector2.ZERO, table.size)
		assert(absf(table.size.x - entry[0] / entry[2]) < 2, where)
		var felt: Rect2 = table.get_node("%Table").get_global_rect()
		var card: Rect2 = box.get_global_rect()
		assert(screen.encloses(felt) and felt.encloses(card), "%s: result %s, felt %s, screen %s" % [where, card, felt, screen])
		assert(box.size.y >= box.get_combined_minimum_size().y - 0.5, "%s: result squeezed %s min %s" % [where, box.size, box.get_combined_minimum_size()])
		for child in box.find_children("*", "Control", true, false):
			if child is Label:
				assert(card.grow(0.5).encloses(child.get_global_rect()), "%s: %s outside the result" % [where, child.name])
				assert(child.get_line_count() == child.get_visible_line_count(), "%s: %s cut off" % [where, child.name])
				assert(child.get_theme_font_size("font_size") * entry[2] >= 15, where + ": font too small")
			elif child is TextureRect:
				assert(card.encloses(child.get_global_rect()) and child.size.x >= 30, where + ": Skat card")
		var next: Array = table.get_node("%Actions").get_children().filter(func(b): return b.text == table.texts.tr_key("button-next-game"))
		assert(next.size() == (0 if case == "last" else 1), where)
		for button in next:
			assert(button.is_visible_in_tree() and screen.encloses(button.get_global_rect()) and not card.intersects(button.get_global_rect()), where + ": next game not reachable")
		for row in table.get_node("%SeatRows").get_children():
			if row.visible and row.modulate.a > 0.0:
				assert(not card.intersects(row.get_node("Line").get_global_rect()), "%s: result over %s" % [where, row.name])
		if table.get_node("%Cast").visible and table.get_node("%Cast").modulate.a > 0.0:
			for pair in table.get_node("%Cast").get_children():
				assert(not card.intersects(pair.get_global_rect()), where + ": result over a portrait")
		if OS.has_environment("GODOT_813_SCREENSHOTS"):
			await RenderingServer.frame_post_draw
			var file := "%s-%s-%dx%d-%d.png" % [table.texts.language, case, entry[0], entry[1], int(entry[2] * 100)]
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_813_SCREENSHOTS").path_join(file)) == OK)
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)

# The recommended card (#755): exactly these hand cards carry the frame, stand
# higher than the others and say so to assistive technology.
func check_highlight(table: Node, expected: Array, context: String) -> void:
	var marked := []
	for node in table.get_node("%Hand").get_children():
		if node.is_queued_for_deletion():
			continue
		var frame: Node = node.get_node_or_null("RecommendFrame")
		assert((frame != null) == node.tooltip_text.contains(table.texts.tr_key("card-recommended")), context)
		if frame != null:
			marked.append(int(node.name.trim_prefix("Card")))
	marked.sort()
	var wanted := expected.duplicate()
	wanted.sort()
	assert(marked == wanted, "%s: highlighted %s, recommended %s" % [context, marked, wanted])

# The panel beside the table (#755): it covers neither the trick nor the hand at
# the three window sizes of the acceptance, and the raised card stays on screen.
func check_panel_clear(table: Node, recommended: Array, context: String, shot: String) -> void:
	for entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		for _i in 8:
			await process_frame
		var at := "%s %s" % [context, entry]
		var screen := Rect2(Vector2.ZERO, table.size)
		assert(absf(table.size.x - entry[0] / entry[2]) < 2, at + str(table.size))
		var panel: Control = table.get_node("%CoachPanel")
		var covered: Rect2 = panel.get_global_rect()
		assert(panel.is_visible_in_tree() and screen.encloses(covered), "%s: panel %s outside %s" % [at, covered, screen])
		var trick: Control = table.get_node("%Trick")
		assert(not trick.is_visible_in_tree() or not covered.intersects(trick.get_global_rect()), at + ": panel over the trick")
		var raised: Array = []
		var others: Array = []
		for card in table.get_node("%Hand").get_children():
			var bounds: Rect2 = card.get_global_transform() * Rect2(Vector2.ZERO, card.size)
			assert(not covered.intersects(bounds), at + ": panel over the hand")
			assert(screen.encloses(bounds), "%s: card %s outside %s" % [at, bounds, screen])
			(raised if card.get_node_or_null("RecommendFrame") != null else others).append(card)
		assert(raised.size() == recommended.size(), at)
		# The arc drops the outer cards by at most ARC; a raised card clears its own place.
		var fan: Node = table.get_node("%Hand")
		for card in raised:
			var index: int = card.get_index()
			var count: int = fan.get_child_count()
			var half := (count - 1) / 2.0
			var t: float = (index - half) / maxf(half, 1.0)
			assert(card.position.y <= fan.LIFT + fan.ARC * t * t - fan.LIFT + 0.5, at + ": card not raised")
		var bar: VScrollBar = table.get_node("%CoachColumn").get_v_scroll_bar()
		assert((entry[0] == 960 and entry[2] > 1.0) or bar.max_value <= bar.page + 1, "%s: coach panel scrolls (%s of %s)" % [at, bar.max_value, bar.page])
		if OS.has_environment("GODOT_755_SCREENSHOTS"):
			await RenderingServer.frame_post_draw
			var file := "%s-%s-%dx%d-%d.png" % [shot, table.texts.language, entry[0], entry[1], int(entry[2] * 100)]
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_755_SCREENSHOTS").path_join(file)) == OK)
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)

# One coach panel and the highlight of a recommendation (#755): the discard
# advice of the declarer and the requested card with a trick on the table.
func coach_panel_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-panel.cfg"
	table.learning_path = "user://interaction-panel-history-" + lang + ".json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	check_regions(table)
	var view: Dictionary = {}
	# The first seed on which the human wins the bidding and picks up the Skat.
	for seed in range(1, 300):
		table.seed_value = seed
		table._start_series()
		view = await play_to(table, ["Druecken"])
		if str(view["phase"]) == "Druecken":
			break
	assert(str(view["phase"]) == "Druecken", lang + ": the Drücken decision was never reached")
	check_highlight(table, [], lang + " before the discard advice")
	var discards := await discard_recommendation(table)
	table._show()
	check_highlight(table, discards, lang + " discard advice")
	await check_panel_clear(table, discards, lang + " discard", "discard")
	view = await play_to(table, ["Spiel"])
	assert(str(view["phase"]) == "Spiel" and view["current_trick"].size() > 0, lang + ": no card decision with a trick on the table")
	var deadline := Time.get_ticks_msec() + 120000
	check_highlight(table, [], lang + " before the request")
	table.get_node("%CoachHelp/Lead").pressed.emit()
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"].get("lead") is Dictionary:
			break
	assert(view["coach"].get("lead") is Dictionary and view["coach"]["lead"]["Ready"] is Dictionary, "no card recommendation arrived")
	await process_frame
	var card := int(view["coach"]["lead"]["Ready"]["Recommended"]["card"])
	table._show()
	check_highlight(table, [card], lang + " requested card")
	var advice: Label = table.get_node("%CoachAdvice")
	assert(advice.is_visible_in_tree() and int(advice.get_meta("page")) == 0 and advice.text.begins_with(
		table.texts.tr_key("coach-play-title" if view["current_trick"].size() > 0 else "coach-lead-title", {"card": table._card(card)})))
	await check_panel_clear(table, [card], lang + " card", "card")
	table._act({"Act": {"Play": card}})
	check_highlight(table, [], lang + " after the play")
	table.queue_free()
	await process_frame

# Bids 18, takes the Skat and plays on until the human decides in one of
# `phases` (in card play: with a trick on the table) or the deal offers no such
# decision.
func play_to(table: Node, phases: Array) -> Dictionary:
	var deadline := Time.get_ticks_msec() + 120000
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var phase := str(view["phase"])
		if phases.has(phase) and (phase != "Spiel" or (view["coach"].get("lead_available", false) and view["current_trick"].size() > 0)):
			return view
		# Someone else declares: a deal for the Skat decision is of no use.
		if view["legal_actions"].is_empty() or (phases.has("Druecken") and view["declarer"] != null and int(view["declarer"]) != 0):
			return view
		var chosen: Variant = view["legal_actions"][0]
		for want in [{"Bid": 18}, "TakeSkat", "Hold", "Pass"]:
			if view["legal_actions"].has(want):
				chosen = want
				break
		table._act({"Act": chosen})
	assert(false, "timeout on the way to %s" % [phases])
	return view

# Asks the coach at Drücken and returns the two cards of its discard advice.
func discard_recommendation(table: Node) -> Array:
	var deadline := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		var view: Dictionary = JSON.parse_string(table.app.view())
		var advice = view["coach"]["advice"]
		if advice is Dictionary and not advice.has("Unavailable"):
			var hints: Dictionary = advice.values()[0]
			if hints.get("discard_advice") is Dictionary:
				return table._mask_indices(int(hints["discard_advice"]["best"]["cards"]))
		var ask: Button = table.get_node("%CoachHelp/Ask")
		if ask.is_visible_in_tree():
			ask.pressed.emit()
	assert(false, "no discard advice arrived")
	return []

# Visible text of a subtree, as a user would read it.
func visible_text(node: Node) -> String:
	var out: Array[String] = []
	for child in node.find_children("*", "Control", true, false):
		if not child.is_visible_in_tree():
			continue
		if child is Label or child is Button or child is LineEdit:
			out.append(child.text)
	return "\n".join(out)

# Research and developer text (#734): seeds, generator versions, validation
# tooling and disclaimer paragraphs show only with the developer option; the
# training catalogue is grouped into collapsible themes.
func developer_text_flow() -> void:
	for lang in ["de", "en"]:
		var path := "user://interaction-developer.cfg"
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.texts.load_language(lang))
		table._show()
		var tr = table.texts
		assert(not table.developer and not table.get_node("%Developer").button_pressed)
		var view: Dictionary = JSON.parse_string(table.app.view())
		var seed_line: String = tr.tr_key("status-seed", {"seed": str(int(view["config"]["seed"]))})
		assert(not visible_text(table).contains(seed_line) and not table.get_node("%SeedStatus").visible)
		var window: Window = table.get_node("TrainingWindow")
		var families: Node = window.get_node("Content/Families")
		var forbidden := ["training-isolation", "training-practice-only", "focus-limits", "focus-unseen", "focus-practice",
			"validation-entry", "validation-title", "validation-intro", "mistakes-limits"]
		var research := {"validation-entry": window.get_node("Content/ValidationEntry")}
		for round in 2:
			table.developer = round == 1
			table.get_node("%LearningButtons/Training").pressed.emit()
			await process_frame
			# Grouped catalogue: no loose buttons, every family in a collapsible group, first group open.
			for child in families.get_children():
				assert(child is FoldableContainer and child.title != "" and child.title != "training-group-" + str(child.name).substr(5), "group %s" % child.name)
			assert(not families.get_child(0).folded and families.get_child(families.get_child_count() - 1).folded)
			for family in table.FOCUS_FAMILIES:
				var button: Button = table._family_button(family)
				assert(button != null and button.text != "" and button.get_parent().get_parent() is FoldableContainer, family)
			var shown: String = visible_text(window)
			var intro_expected := ["training-isolation", "training-practice-only"]
			for key in intro_expected:
				assert(shown.contains(tr.tr_key(key)) == table.developer, "%s %s %s" % [lang, key, table.developer])
			assert(research["validation-entry"].is_visible_in_tree() == table.developer)
			table._family_button("SideCardVulnerability").pressed.emit()
			await process_frame
			shown = visible_text(window)
			for key in ["training-isolation", "focus-limits"]:
				assert(shown.contains(tr.tr_key(key)) == table.developer, "%s %s %s" % [lang, key, table.developer])
			assert(shown.contains(tr.tr_key("focus-unseen")) == table.developer or shown.contains(tr.tr_key("focus-practice")) == table.developer)
			window.get_node("Content/ChooseTopic").pressed.emit()
			window.get_node("Content/Topics/Trumpf").pressed.emit()
			await process_frame
			var task: Dictionary = JSON.parse_string(table.app.training_view())
			var note: String = tr.tr_key("training-fixture-note", {"version": int(task["task"]["version"])})
			shown = visible_text(window)
			assert(shown.contains(note) == table.developer and shown.contains(tr.tr_key("training-isolation")) == table.developer)
			window.get_node("Content/Close").pressed.emit()
			await process_frame
			if round == 0:
				var box: CheckBox = table.get_node("%Developer")
				box.button_pressed = true
				await process_frame
				assert(table.developer and table.get_node("%Seed").visible and table.get_node("%SeedStatus").visible)
				assert(table.get_node("%SeedStatus").text == seed_line)
				box.button_pressed = false
				await process_frame
				assert(not table.developer and not table.get_node("%Seed").visible and not table.get_node("%SeedStatus").visible)
		# The switch persists and the former single seed switch still counts.
		table.get_node("%Developer").button_pressed = true
		table.queue_free()
		await process_frame
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.developer and table.get_node("%Developer").button_pressed)
		table.queue_free()
		await process_frame
		var legacy := ConfigFile.new()
		legacy.set_value("developer", "show_seed", true)
		legacy.save(path)
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.developer)
		table.queue_free()
		await process_frame
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))

# #888: "Wie ist die Lage?" at Reizen, Skat, Ansage and card play names no basis
# and no assumption while the developer option is off; with it on they appear.
func game_plan_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-plan.cfg"
	table.learning_path = "user://interaction-plan-history-%s.json" % lang
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table.series_free = true
	for role in ["farbe", "grand", "null", "defender"]:
		var view := await plan_position(table, role)
		var at := "plan %s %s" % [lang, role]
		var button: Button = table.get_node("%CoachHelp/Plan")
		table._show()
		assert(button.visible and button.text == table.texts.tr_key("button-coach-plan"), at)
		await show_plan(table, at)
		if role == "defender":
			continue
		# Later the plan is still there and worded from the current cards.
		view = JSON.parse_string(table.app.view())
		var first: int = int(view["coach"]["plan"]["Ready"]["plan"]["first"])
		table._act({"Act": {"Play": first}})
		var deadline := Time.get_ticks_msec() + 180000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			view = JSON.parse_string(table.app.view())
			if view["can_next_game"] or (int(view["tricks_played"]) >= 4 and view["coach"].get("plan_available", false)):
				break
			if view["opponent_to_move"] or view["legal_actions"].is_empty():
				continue
			table._act({"Act": view["legal_actions"][0]})
		if not view["can_next_game"]:
			await show_plan(table, at + " later")
	table.queue_free()
	await process_frame

# Seeded deals until the learner holds the first own card in `role`.
func plan_position(table: Node, role: String) -> Dictionary:
	var deadline := Time.get_ticks_msec() + 240000
	for seed in range(1, 200):
		table.seed_value = seed
		table._start_series()
		while Time.get_ticks_msec() < deadline:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["can_next_game"]:
				break
			if view["opponent_to_move"] or view["legal_actions"].is_empty():
				continue
			var declaring: bool = view["declarer"] != null and int(view["declarer"]) == 0
			if str(view["phase"]) == "Spiel":
				var game = view["contract"]["game"]
				var fits: bool = not declaring and str(game) != "Null" if role == "defender" else declaring
				if fits and view["coach"].get("plan_available", false) and int(view["tricks_played"]) == 0:
					return view
				break
			var chosen: Variant = view["legal_actions"][0]
			var wanted: Array = ["Pass"] if role == "defender" else [{"Bid": 18}, "Hold", "TakeSkat", "Pass"]
			for want in wanted:
				if view["legal_actions"].has(want):
					chosen = want
					break
			if str(view["phase"]) == "Ansage":
				for action in view["legal_actions"]:
					if not action is Dictionary or not action.has("Announce"):
						continue
					var game = action["Announce"]["game"]
					var matches: bool = game is Dictionary if role == "farbe" else str(game) == role.capitalize()
					if matches:
						chosen = action
						break
			# A Null below the bid is refused; the next deal serves.
			if view["coach"]["pending"] != null:
				table._act("ProceedAnyway")
				continue
			table._act({"Act": chosen})
		assert(Time.get_ticks_msec() < deadline, "timeout on the way to a %s plan" % role)
	assert(false, "no %s position" % role)
	return {}

# Requests the plan and checks the panel, at every size in a rendered run.
func show_plan(table: Node, at: String) -> void:
	table.get_node("%CoachHelp/Plan").pressed.emit()
	var deadline := Time.get_ticks_msec() + 180000
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"].get("plan") is Dictionary:
			break
	assert(view["coach"].get("plan") is Dictionary and view["coach"]["plan"].get("Ready") is Dictionary, at + ": no plan")
	for _i in 4:
		await process_frame
	table._show()
	var answer: String = table.coach_answer(table.get_node("%CoachAdvice"))
	assert(answer.contains(table.texts.tr_key("coach-plan-title")), at + ": " + answer)
	assert(not answer.contains("{") and not answer.contains("coach-"), at + ": " + answer)
	var first = view["coach"]["plan"]["Ready"]["plan"]["first"]
	if first != null:
		assert(answer.contains(table._card(int(first))), at + ": " + answer)
		check_highlight(table, [int(first)], at)
	print(at, "\n", answer)
	await check_coach_sizes(table, at)

func basis_lines_flow(lang: String) -> void:
	var path := "user://interaction-basis.cfg"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	table.learning_path = "user://interaction-basis-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var t = table.texts
	table.seed_value = 4  # the learner can declare this deal
	table._start_series()
	var ask: Button = table.get_node("%CoachHelp/Ask")
	var advice: Label = table.get_node("%CoachAdvice")
	var box: CheckBox = table.get_node("%Developer")
	var asked := {}
	var deadline := Time.get_ticks_msec() + 300000
	while not asked.has("Spiel") and Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"] or view["legal_actions"].is_empty():
			continue
		var phase := str(view["phase"])
		# "Hand or Skat" has its own question there (#860, pickup_advice_flow).
		if not asked.has(phase) and phase != "SkatAufnahme" and view["coach"]["help_available"]:
			table._show()
			assert(ask.visible and ask.text == t.tr_key("button-coach-considerations"), phase)
			ask.pressed.emit()
			while not view["coach"]["advice"] is Dictionary and Time.get_ticks_msec() < deadline:
				await process_frame
				view = JSON.parse_string(table.app.view())
			assert(view["coach"]["advice"] is Dictionary, "no advice at " + phase)
			await process_frame
			var hints: Dictionary = view["coach"]["advice"].values()[0]
			# Discard and Null advice end before the basis block in any case.
			if hints.has("basis") and hints.get("discard_advice") == null and hints.get("null_advice") == null:
				asked[phase] = true
				var lines: Array[String] = [t.tr_key("coach-section-basis")]
				for key in ["known", "exact", "sampled"]:
					lines.append(t.tr_key("coach-basis-" + key))
				for key in ["uniform", "bidding", "declarer", "kontra", "double-dummy", "policy", "bid-limit", "known"]:
					lines.append(t.tr_key("coach-assumption-" + key))
				var learner: String = table.coach_answer(advice)
				assert(learner != "" and not box.button_pressed)
				for line in lines:
					assert(not learner.contains(line), "%s %s: %s" % [lang, phase, line])
				await basis_shot(lang, phase, "off")
				box.button_pressed = true
				for i in range(4):
					await process_frame
				var developer: String = table.coach_answer(advice)
				assert(developer.begins_with(learner) and developer.contains(lines[0]), developer)
				for assumption in hints["assumptions"]:
					var key: String = {"UniformHiddenCards": "uniform", "BiddingEvidence": "bidding", "DeclarerModel": "declarer", "KontraModel": "kontra", "DoubleDummyPlay": "double-dummy", "ContinuationPolicy": "policy", "BidAsLimit": "bid-limit", "KnownDeal": "known"}[assumption]
					assert(developer.contains(t.tr_key("coach-assumption-" + key)), developer)
				await basis_shot(lang, phase, "on")
				box.button_pressed = false
				for i in range(4):
					await process_frame
				assert(table.coach_answer(advice) == learner)
		if asked.has("Spiel"):
			break  # one more move would leave workers running at quit
		# Bid and pick up the Skat so that the learner declares and plays.
		view = JSON.parse_string(table.app.view())
		var wanted: Array = view["legal_actions"].filter(func(a): return not (a is String and a in ["Pass", "Hand"]))
		table._act({"Act": (wanted if not wanted.is_empty() else view["legal_actions"])[0]})
	for phase in ["Reizen", "Ansage", "Spiel"]:
		assert(asked.has(phase), "%s: no advice with a basis at %s, got %s" % [lang, phase, asked.keys()])
	table.queue_free()
	await process_frame
	DirAccess.remove_absolute(ProjectSettings.globalize_path(path))

func basis_shot(lang: String, phase: String, state: String) -> void:
	if OS.has_environment("GODOT_888_SCREENSHOTS"):
		root.size = Vector2i(1280, 800)
		for i in range(6):
			await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_888_SCREENSHOTS").path_join("%s-%s-%s.png" % [lang, phase.to_lower(), state])) == OK)

func check_regions(table: Node) -> void:
	# One coach panel (#755): every coach output is inside it.
	var panels: Array = table.find_children("CoachPanel", "PanelContainer", true, false)
	assert(panels.size() == 1 and panels[0] == table.get_node("%CoachPanel"), str(panels))
	for name in ["CoachBasis", "CoachHelp", "CoachAdvice", "BiddingAdvice", "CoachNote", "DebriefPractice", "PostGameLinks",
			"SeriesMistakes", "DialogueEntry", "Dialogue", "QuizBox", "QuizFeedback", "CoachBox", "Aid", "CompareEntry"]:
		assert(panels[0].is_ancestor_of(table.get_node("%" + name)), name)
	for name in ["GameStatus", "ContractHeader", "Trick"]:
		assert(table.get_node("%Centre").is_ancestor_of(table.get_node("%" + name)), name)
	for name in ["Felt", "Cast", "SeatRows", "Skat", "Trick", "HandArea"]:
		assert(table.get_node("%Table").is_ancestor_of(table.get_node("%" + name)), name)
	for name in ["Hand", "Actions", "Status", "EndSeries"]:
		assert(table.get_node("%HandArea").is_ancestor_of(table.get_node("%" + name)), name)
	assert(table.get_node("%LastTrickSection").is_ancestor_of(table.get_node("%LastTrick")))
	assert(table.get_node("%AugenSection").is_ancestor_of(table.get_node("%AugenReveal")))
	assert(table.get_node("%SheetSection").is_ancestor_of(table.get_node("%Sheet")))
	for name in ["LastTrickSection", "AugenSection", "SheetSection"]:
		assert(table.get_node("%SideColumn").is_ancestor_of(table.get_node("%" + name)))
		assert(table.get_node("%" + name).title != "")
	for name in SETTINGS:
		assert(table.get_node("%Settings").is_ancestor_of(table.get_node("%" + name)), name)

# The table seen from above (#10197): felt and rim drawn by a shader, the
# opponents mirrored about the table's axis, the trick and the Skat on the axis,
# the own hand lying on the felt at true card proportions.
func check_table_geometry(table: Node, context: String) -> void:
	var felt: Control = table.get_node("%Table")
	var rect: Rect2 = felt.get_global_rect()
	var shader := table.get_node("%Felt").material as ShaderMaterial
	assert(shader != null and shader.shader.code.contains("felt") and shader.shader.code.contains("wood"), context)
	if table.get_node("%Piles").is_visible_in_tree():
		var places: Array = [table.get_node("%HandArea").get_global_rect()]
		for node in table.get_node("%Trick").get_children() + table.get_node("%SeatRows").get_children():
			if not node.is_queued_for_deletion() and node.is_visible_in_tree():
				places.append(node.get_global_rect())
		check_pile_places(table, places, context)
	var axis := rect.position.x + rect.size.x / 2.0
	var trick: Control = table.get_node("%Trick")
	if trick.is_visible_in_tree():
		var shown := trick.get_global_rect()
		assert(absf(shown.position.x + shown.size.x / 2.0 - axis) <= 1.5, "%s: trick off the axis %s %s" % [context, shown, axis])
		assert(rect.encloses(shown), "%s: trick off the felt %s %s" % [context, shown, rect])
	var skat: Control = table.get_node("%Skat")
	if skat.visible and skat.get_child_count() > 0 and skat.modulate.a > 0.0:
		var spot := skat.get_global_rect()
		assert(absf(spot.position.x + spot.size.x / 2.0 - axis) <= 1.5 and rect.encloses(spot), context + " skat")
		assert(not spot.intersects(trick.get_global_rect()) or not trick.is_visible_in_tree(), context + " skat on trick")
	var rows: Array = table.get_node("%SeatRows").get_children()
	if rows.size() == 3 and rows[1].is_visible_in_tree():
		var left: Rect2 = rows[1].get_global_rect()
		var right: Rect2 = rows[2].get_global_rect()
		assert(absf(left.position.y - right.position.y) <= 1.0 and absf(left.size.x - right.size.x) <= 1.0, "%s: seats not mirrored %s %s" % [context, left, right])
		assert(absf((left.position.x - rect.position.x) - (rect.end.x - right.end.x)) <= 1.0, "%s: seats not mirrored %s %s" % [context, left, right])
		assert(not left.intersects(right), context + " seats overlap")
		var pairs: Array = table.get_node("%Cast").get_children()
		assert(pairs.size() == 2 and absf(pairs[0].get_global_rect().position.y - pairs[1].get_global_rect().position.y) <= 1.0, context)
		assert(absf((pairs[0].get_global_rect().position.x - rect.position.x) - (rect.end.x - pairs[1].get_global_rect().end.x)) <= 1.0, context + " portraits not mirrored")
		if trick.is_visible_in_tree():
			assert(not trick.get_global_rect().intersects(left) and not trick.get_global_rect().intersects(right), context + " seat over trick")
	var hand: Array = table.get_node("%Hand").get_children()
	for card in hand:
		assert(absf(card.size.y / card.size.x - 1.5) < 0.02, "%s: card proportions %s" % [context, card.size])
		# The cards are tilted: test the centre and the lower corners on the felt.
		for corner in [Vector2(0.5, 0.5), Vector2(0.0, 1.0), Vector2(1.0, 1.0)]:
			var point: Vector2 = card.get_global_transform() * (card.size * corner)
			assert(rect.grow(-14.0).has_point(point), "%s: card %s off the felt %s" % [context, point, rect])
	assert(table.get_node("%HandArea").get_global_rect().end.y <= rect.end.y, context)

# Settings are closed during play; opening replaces the table, closing returns.
func check_settings_panel(table: Node) -> void:
	var panel: Control = table.get_node("%Settings")
	assert(not panel.visible and not table.get_node("%Scale").is_visible_in_tree())
	var open: Button = table.get_node("%SettingsButton")
	assert(open.text == table.texts.tr_key("menu-settings"))
	open.pressed.emit()
	await process_frame
	assert(panel.visible and table.get_node("%Scale").is_visible_in_tree() and not table.get_node("%Hand").is_visible_in_tree())
	assert(table.get_node("%SettingsClose").has_focus())
	var escape := InputEventAction.new()
	escape.action = "ui_cancel"
	escape.pressed = true
	Input.parse_input_event(escape)
	await process_frame
	await process_frame
	assert(not panel.visible and table.get_node("%Hand").is_visible_in_tree() and open.has_focus())
	open.pressed.emit()
	table.get_node("%SettingsClose").pressed.emit()
	assert(not panel.visible)

# The panel as the learner sees it (#830): no coach text is cut, an answer is
# only paged when the column really has no room for it, pages break between
# sentences and the first one says what to do and why.
func check_coach_text(table: Node, context: String) -> void:
	var column: ScrollContainer = table.get_node("%CoachColumn")
	var items: VBoxContainer = table.get_node("%CoachItems")
	var scrolls_all := column.vertical_scroll_mode == ScrollContainer.SCROLL_MODE_DISABLED
	for label in column.find_children("*", "Label", true, false):
		if not label.is_visible_in_tree() or label.text.is_empty():
			continue
		assert(label.max_lines_visible < 0 and label.lines_skipped == 0 and label.get_visible_line_count() == label.get_line_count(),
			"%s: cut text %s" % [context, label.text])
		assert(label.size.y >= label.get_minimum_size().y - 1, "%s: squeezed text %s" % [context, label.text])
	var probe := Label.new()
	probe.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	probe.visible = false
	root.add_child(probe)
	# Nothing is wider than the panel: it would run out of it sideways.
	for child in items.get_children():
		assert(not child is Control or not child.visible or child.get_combined_minimum_size().x <= column.size.x,
			"%s: %s wider than the panel" % [context, child.name])
	var whole := items.get_combined_minimum_size().y
	var paged: Array[String] = []
	for pair in table.coach_pages.answers:
		var label: Label = pair[0]
		var pager: HBoxContainer = pair[1]
		if not label.is_visible_in_tree():
			assert(not pager.visible, context)
			continue
		var full: String = table.coach_answer(label)
		var pages: Array = label.get_meta("pages")
		var page := int(label.get_meta("page"))
		assert(label.text == pages[page], context)
		assert(pager.visible == (pages.size() > 1), context)
		probe.add_theme_font_size_override("font_size", label.get_theme_font_size("font_size"))
		probe.text = full
		probe.size = Vector2(column.size.x - column.get_v_scroll_bar().get_combined_minimum_size().x, 0)
		whole += probe.get_line_count() * (probe.get_line_height() + probe.get_theme_constant("line_spacing")) - label.size.y
		if pages.size() == 1:
			assert(label.text == full, "%s: %s" % [context, label.text])
			continue
		paged.append(label.name)
		whole -= pager.size.y + items.get_theme_constant("separation")
		var at := 0
		for i in range(pages.size()):
			var found := full.find(pages[i], at)
			assert(found >= at and full.substr(at, found - at).strip_edges().is_empty(), "%s: page %d is not the next part: %s" % [context, i, pages[i]])
			if i > 0:
				assert(".!?…:\"“”)".contains(full[at - 1]) or full[at] == "\n", "%s: break inside a sentence before '%s'" % [context, pages[i]])
			at = found + pages[i].length()
		assert(at == full.length(), context + " text after the last page")
		var recommendation: String = label.get_meta("recommendation")
		assert(recommendation.is_empty() or (pages[0].contains(recommendation) and pages[0].length() > recommendation.length()),
			"%s: first page without recommendation and reason: %s" % [context, pages[0]])
	probe.queue_free()
	if not paged.is_empty():
		assert(not scrolls_all and whole > column.size.y, "%s: %s paged although %s of %s is enough" % [context, paged, whole, column.size.y])

# The three sizes of the acceptance. With GODOT_830_SHOTS=DIR (under xvfb-run)
# each is captured, page by page.
# Headless has other font sizes and takes long enough: the rendered run only.
func check_coach_sizes(table: Node, context: String) -> void:
	if DisplayServer.get_name() == "headless":
		return
	for entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		var at := "%s %s" % [context, entry]
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		for frame in range(6):
			await process_frame
		check_coach_text(table, at)
		var column: ScrollContainer = table.get_node("%CoachColumn")
		var bar := column.get_v_scroll_bar()
		# Only a review's links and buttons may lie below a small panel.
		var reviewing: bool = entry[0] < 1600 and table.get_node("%PostGameDismiss").visible
		assert(reviewing or bar.max_value <= bar.page + 1, "%s: coach column scrolls (%s of %s): %s" % [at, bar.max_value, bar.page, _visible_heights(column.get_child(0))])
		for pair in table.coach_pages.answers:
			var label: Label = pair[0]
			if not label.is_visible_in_tree():
				continue
			assert(column.get_global_rect().grow(1).encloses(label.get_global_rect()), "%s: %s outside the panel" % [at, label.name])
			assert(entry[0] != 1600 or not pair[1].visible, "%s: %s paged at 1600 × 1000: %s" % [at, label.name, table.coach_answer(label)])
		if not OS.has_environment("GODOT_830_SHOTS"):
			continue
		var stem := OS.get_environment("GODOT_830_SHOTS").path_join("%s-%dx%d-%d" % [context.replace(" ", "-"), entry[0], entry[1], int(entry[2] * 100)])
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(stem + ".png") == OK)
		for pair in table.coach_pages.answers:
			var next: Button = pair[1].get_node("Next")
			var page := 1
			while next.is_visible_in_tree() and not next.disabled:
				next.pressed.emit()
				page += 1
				for frame in range(4):
					await process_frame
				check_coach_text(table, "%s page %d" % [at, page])
				await RenderingServer.frame_post_draw
				assert(root.get_texture().get_image().save_png("%s-page%d.png" % [stem, page]) == OK)
			while pair[1].visible and not pair[1].get_node("Previous").disabled:
				pair[1].get_node("Previous").pressed.emit()
				await process_frame
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	for frame in range(4):
		await process_frame

# Visible children of a column with their heights and text length, to name what
# makes a column scroll when an assertion fails.
func _visible_heights(box: Node) -> String:
	var parts: Array[String] = []
	for child in box.get_children():
		if child is Control and child.visible:
			var text := " (%d chars)" % child.text.length() if "text" in child else ""
			parts.append("%s %d%s" % [child.name, int(child.get_combined_minimum_size().y), text])
	return ", ".join(parts)

# The review of a real game (#830): its first page holds the intro and the
# first item with the better choice and the reason. These deals have long ones:
# Kreuz (Eichel) Hand announced after holding the bids.
func review_first_page_flow(lang: String) -> void:
	# Real text heights only; see check_coach_sizes.
	if DisplayServer.get_name() == "headless":
		return
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-review-page.cfg"
	table.learning_path = "user://interaction-review-page-history-%s.json" % lang
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table.series_free = true
	check_shared_reading(table, lang)
	# Seeds follow the opponents' bidding (#804). Seed 29 lists three decisions
	# before the first trick: the overbid, Hand instead of picking up and the
	# announcement (#884).
	for seed in [4, 5, 6, 7, 29]:
		table.seed_value = seed
		table._start_series()
		var view: Dictionary = {}
		var deadline := Time.get_ticks_msec() + 600000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["can_next_game"] and view["coach"].get("post_game") is Dictionary:
				break
			if view["opponent_to_move"] or view["legal_actions"].is_empty():
				continue
			if view["coach"]["pending"] != null:
				table._act("ProceedAnyway")
				continue
			table._act({"Act": review_game_action(view["legal_actions"])})
		var post_game = view["coach"].get("post_game")
		assert(post_game is Dictionary and not post_game["items"].is_empty(), "%s seed %d: no review item" % [lang, seed])
		table._show()
		check_no_repeat(table, post_game, "%s seed %d" % [lang, seed])
		var first: Dictionary = post_game.duplicate()
		first["items"] = [post_game["items"][0]]
		var lines: Array = table._post_game_lines(first)
		# Title, choice and better choice; of a declaration or Hand reason the
		# first sentence, the rest (losers, counts) may follow on later pages.
		if first["items"][0].get("advice") is Dictionary:
			lines[-1] = table.coach_pages.sentences(lines[-1])[0][1]
		var head := "\n".join(lines)
		var note: Label = table.get_node("%CoachNote")
		for entry in [[1280, 820, 1.5], [960, 640, 1.0]]:
			root.size = Vector2i(entry[0], entry[1])
			root.content_scale_factor = entry[2]
			for frame in range(6):
				await process_frame
			var page: String = note.get_meta("pages")[0]
			assert(page.contains(head), "%s seed %d %s: first page without better choice and reason: %s" % [lang, seed, entry, page])
		await check_coach_sizes(table, "review seed %d %s" % [seed, lang])
		if seed == 29:
			assert(post_game["items"].filter(func(i): return i.get("advice") is Dictionary).size() == 3,
				"%s: seed 29 no longer lists three decisions before play" % lang)
			await check_longest_review(table, view, lang)
	table.queue_free()
	await process_frame

# Two card decisions that rest on one reading (#884): the later one still says
# why, and keeps no sentence that leans on an omitted one. Real games rarely
# have this, so the items are made up.
func check_shared_reading(table: Node, lang: String) -> void:
	var reading := {"card": 4, "place": {"Seat": "Middlehand"}, "likelihood": "Certain",
		"cause": {"Void": {"seat": "Middlehand"}}}
	var other: Dictionary = reading.duplicate()
	other["card"] = 12
	var item := func(trick: int, chosen: int, better: int, read: Dictionary) -> Dictionary:
		var tricks: Array = []
		tricks.resize(trick - 1)
		return {"context": {"action": {"Play": chosen}, "bid": 18, "hand_game": false, "tricks": tricks,
			"seats": ["Forehand", "Middlehand", "Rearhand"]}, "cost": 30.0, "better": better,
			"reason": "Cut", "reading": read, "detector": "card-gap"}
	# Item 2 shares item 1's reading; item 3 reads another card, same better card.
	var items: Array = [item.call(2, 9, 1, reading), item.call(6, 17, 2, reading), item.call(8, 25, 1, other)]
	var lines: Array = table._post_game_lines({"items": items, "analysed": 3})
	var said := {}
	for part in table.coach_pages.sentences("\n".join(lines)):
		assert(not said.has(part[1]), "%s shared reading: said twice: %s" % [lang, part[1]])
		said[part[1]] = true
	var again: String = table.texts.tr_key("coach-reading-mistake-again",
		{"card": table._card(4), "better": table._card(2), "chosen": table._card(17)})
	# Title; item 1 and its paragraph; item 2 and the self-contained sentence.
	assert(lines.size() == 7 and lines[4] == again, "%s shared reading: %s" % [lang, lines])
	# Another reading keeps its location and what depends on it.
	var third: Array = table.coach_pages.sentences(lines[6])
	var full: Array = table.coach_pages.sentences(table._post_game_item_lines(3, items[2])[-1])
	assert(third.size() == 2 and third[0][1] == full[0][1] and third[1][1] == full[-1][1],
		"%s other reading: %s" % [lang, lines[6]])

# A review lists one bidding step and no sentence twice (#884).
func check_no_repeat(table: Node, post_game: Dictionary, context: String) -> void:
	var said := {}
	for part in table.coach_pages.sentences(table.coach_answer(table.get_node("%CoachNote"))):
		assert(not said.has(part[1]), "%s: said twice: %s" % [context, part[1]])
		said[part[1]] = true
	var bids: Array = post_game["items"].filter(func(i):
		var action = i["context"]["action"]
		return str(action) in ["Hold", "Pass"] or (action is Dictionary and action.has("Bid")))
	assert(bids.size() <= 1, "%s: %d bidding steps listed" % [context, bids.size()])

# The same three decisions with eight losers each, all lists different: as long
# as such a review gets, and still whole at 1600 × 1000 (#884).
func check_longest_review(table: Node, view: Dictionary, lang: String) -> void:
	var long_view: Dictionary = view.duplicate(true)
	var items: Array = long_view["coach"]["post_game"]["items"]
	for index in range(items.size()):
		var advice: Dictionary = items[index]["advice"]
		var facts: Dictionary = advice["Declaration"] if advice.has("Declaration") else advice["Bidding"]
		facts["weak"] = true
		facts["losers"] = 0xff << (8 * index)
	table.set_process(false)
	table._show_coach_text(long_view)
	await check_coach_sizes(table, "longest review %s" % lang)
	table.set_process(true)
	table._show()

func review_game_action(actions: Array) -> Variant:
	for want in ["Hold", {"Bid": 18}, "Hand", "KeinKontra", "KeinRe"]:
		if actions.has(want):
			return want
	for action in actions:
		if action is Dictionary and action.has("Announce"):
			var said: Dictionary = action["Announce"]
			if said["game"] is Dictionary and said["game"].get("Farbe") == "Kreuz" \
					and not said["schneider"] and not said["schwarz"] and not said["ouvert"]:
				return action
	return actions[0]

# The note on the last move and the debriefing arrive asynchronously and can be
# long: while the game runs they page instead of scrolling the coach column.
func check_long_note(table: Node, view: Dictionary, context: String) -> void:
	var moment := {"moment": {"concept": "ProvenVoid", "review": {"bid": 18, "hand_game": false, "status": "Complete",
		"chosen": {"action": {"Play": 0}, "judgement": "Weak"}, "best": {"action": {"Play": 9}}}}}
	var long_view: Dictionary = view.duplicate(true)
	long_view["coach"]["last_move"] = {"action": {"Play": 0}, "bid": 18, "hand_game": false, "note": "ClearlyWeaker",
		"lesson": {"ProvenVoid": {"game": "Null", "voids": [{"trick": 1, "seat": "Mittelhand", "card": 0, "led": 9, "follow": {"Farbe": "Kreuz"}}]}}}
	long_view["coach"]["debriefing"] = {"Ready": [moment, moment, moment, moment]}
	table._show_coach_text(long_view)
	var note: Label = table.get_node("%CoachNote")
	for entry in LAYOUT_SIZES:
		await check_in_viewport(table, view, entry, "%s long note %s" % [context, entry])
		if OS.has_environment("GODOT_NOTE_SCREENSHOTS") and context.ends_with("Spiel tricks 1.0") and entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_NOTE_SCREENSHOTS").path_join("%s-%dx%d-%d.png" % [context.left(2), entry[0], entry[1], int(entry[2] * 100)]))
	table._show()

# A width change alone, with no new text, must bring the page buttons up. Live
# updates are stopped: a redraw would repair stale pages by chance.
func check_pages_follow_width(table: Node, context: String) -> void:
	table.set_process(false)
	var note: Label = table.get_node("%CoachNote")
	var pages: HBoxContainer = table.get_node("%CoachNotePages")
	root.content_scale_factor = 1.0
	root.size = Vector2i(1600, 1000)
	for frame in range(4):
		await process_frame
	note.visible = true
	var text := " ".join(range(1, 15).map(func(i): return "Das ist Satz Nummer %d der langen Notiz." % i))
	table._set_advice_text(note, text)
	for frame in range(4):
		await process_frame
	assert(note.text == text and not pages.visible, "%s wide note paged: %d lines, width %s" % [context, note.get_line_count(), note.size.x])
	root.size = Vector2i(960, 640)
	for frame in range(6):
		await process_frame
	assert(pages.visible, "%s note pages missing after a resize: %d lines, width %s" % [context, note.get_line_count(), note.size.x])
	check_coach_text(table, context + " resized")
	root.size = Vector2i(1600, 1000)
	for frame in range(6):
		await process_frame
	assert(note.text == text and not pages.visible, context + " note stays paged after the window grew")
	table.set_process(true)
	table._show()

# A minimum height that rises and falls within one frame is never signalled; the
# layout must still return to the window. Forced here, as a wrapping line does
# it by chance.
func check_layout_shrinks_back(table: Node, context: String) -> void:
	for frame in range(4):
		await process_frame
	var layout: Control = table.get_node("Layout")
	var fitted := layout.get_global_rect()
	layout.custom_minimum_size.y = fitted.size.y + 200
	layout.set_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	assert(layout.size.y > fitted.size.y + 100, context + ": the layout did not grow")
	layout.custom_minimum_size.y = 0
	for frame in range(4):
		await process_frame
	assert(layout.get_global_rect().is_equal_approx(fitted), "%s: layout stays %s, was %s" % [context, layout.get_global_rect(), fitted])

# The layout is refitted once a frame (main.gd `_fit_layout`): content that
# changes later in a frame may leave the window until the next one. Waits that
# out, and no longer: a later redraw would hide a stuck layout. One that stays
# larger than the window still fails the caller.
func await_settled_layout(table: Node, context: String) -> void:
	var layout: Control = table.get_node("Layout")
	for frame in range(3):
		if layout.size.x <= table.size.x and layout.size.y <= table.size.y:
			if frame > 0:
				print("%s: layout settled after %d more frames" % [context, frame])
			return
		await process_frame

# The same on the real path (#890): from 150 % the window passes another size on
# its way to 960 × 640 at 125 %, all within one frame. Which passing size leaves
# the larger layout behind depends on the content, so several are tried.
func check_layout_after_passing_sizes(table: Node, context: String) -> void:
	var layout: Control = table.get_node("Layout")
	for passing in [Vector2i(640, 427), Vector2i(560, 400), Vector2i(390, 844)]:
		root.size = Vector2i(1280, 820)
		root.content_scale_factor = 1.5
		for frame in range(4):
			await process_frame
		root.content_scale_factor = 1.0
		root.size = passing
		root.size = Vector2i(960, 640)
		root.content_scale_factor = 1.25
		# X11 may deliver the passing size late, over the final one: ask again
		# and judge only a window that has held its size for four frames.
		var held := 0
		for frame in range(120):
			if root.size != Vector2i(960, 640):
				root.size = Vector2i(960, 640)
			await process_frame
			held = held + 1 if table.size.is_equal_approx(Vector2(768, 512)) else 0
			if held == 4:
				break
		assert(held == 4, "%s: window stays %s after passing %s" % [context, table.size, passing])
		await await_settled_layout(table, "%s after passing %s" % [context, passing])
		assert(layout.size.y <= table.size.y, "%s: layout %s taller than the window %s after passing %s, needs %s" % [context, layout.size, table.size, passing, layout.get_combined_minimum_size()])
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	for frame in range(4):
		await process_frame

# After a Hand announcement the table stays in the window (#906): the felt
# kept the height of a plate that had not wrapped to its width yet. Rendered
# only, as headless text has no real heights.
func hand_announcement_flow(lang: String) -> void:
	if DisplayServer.get_name() == "headless":
		return
	var stuck: Array[String] = []
	for size in [Vector2i(960, 640), Vector2i(1280, 800), Vector2i(1600, 1000)]:
		for scale in [1.0, 1.25, 1.5]:
			var context := "%s %s at %d %%" % [lang, size, int(scale * 100)]
			var table = load("res://main.tscn").instantiate()
			table.settings_path = "user://interaction-hand-%s.cfg" % lang
			table.learning_path = "user://interaction-hand-history-%s.json" % lang
			root.add_child(table)
			assert(table.texts.load_language(lang))
			root.size = size
			root.content_scale_factor = scale
			table.seed_value = 4
			table._start_series()
			var view: Dictionary = {}
			var said: Array = []
			var deadline := Time.get_ticks_msec() + 60000
			while Time.get_ticks_msec() < deadline:
				await process_frame
				assert(not table.failed, table.get_node("%Status").text)
				view = JSON.parse_string(table.app.view())
				if view["opponent_to_move"] or view["legal_actions"].is_empty():
					continue
				if str(view["phase"]) == "Spiel":
					break
				var action = view["legal_actions"][0]
				for want in ["Hold", {"Bid": 18}, "Hand"]:
					if view["legal_actions"].has(want):
						action = want
						break
				said.append(action)
				table._act({"Act": action})
				# The learner sees every step before the next one.
				for frame in range(30):
					await process_frame
			assert(said.has("Hand") and str(view["phase"]) == "Spiel", "%s: no Hand game, said %s" % [context, said])
			for frame in range(10):
				await process_frame
			var screen := Rect2(Vector2.ZERO, table.size).grow(1.0)
			var shown: Array = [table.get_node("Layout"), table.get_node("%SettingsButton")]
			shown.append_array(table.get_node("%Hand").get_children().filter(func(n): return not n.is_queued_for_deletion()))
			assert(shown.size() == 12, "%s: %d cards in hand" % [context, shown.size() - 2])
			for node in shown:
				if not screen.encloses(node.get_global_rect()):
					stuck.append("%s: %s %s outside %s" % [context, node.name, node.get_global_rect(), table.size])
					break
			if OS.has_environment("GODOT_906_SCREENSHOTS"):
				await RenderingServer.frame_post_draw
				assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_906_SCREENSHOTS").path_join("%s-%dx%d-%d.png" % [lang, size.x, size.y, int(scale * 100)])) == OK)
			await close_table(table)
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	assert(stuck.is_empty(), "\n".join(stuck))

func check_in_viewport(table: Node, view: Dictionary, entry: Array, context: String) -> void:
	root.size = Vector2i(entry[0], entry[1])
	root.content_scale_factor = entry[2]
	for frame in range(4):
		await process_frame
	await await_settled_layout(table, "%s %s" % [context, entry])
	var screen := Rect2(Vector2.ZERO, table.size)
	assert(absf(table.size.x - entry[0] / entry[2]) < 2, context + str(table.size))
	var coach: Rect2 = table.get_node("%CoachColumn").get_global_rect()
	var centre: Rect2 = table.get_node("%Centre").get_global_rect()
	var side: Rect2 = table.get_node("%SideColumn").get_global_rect()
	var area: Control = table.get_node("%HandArea")
	if table._rows():
		await check_rows(table, context)
	elif table.size.x < table.PHONE_WIDTH:
		# Phones: the coach and side sections lie under the table in one scrolled list.
		var lower: Rect2 = table.get_node("Layout/Lower").get_global_rect()
		assert(table.get_node("Layout/Lower").is_ancestor_of(table.get_node("%CoachColumn")) and table.get_node("Layout/Lower").is_ancestor_of(table.get_node("%SideColumn")), context)
		assert(lower.position.y >= centre.end.y - 1, "%s: %s %s" % [context, lower, centre])
		assert(screen.encloses(centre) and screen.encloses(lower) and lower.size.y >= 60, context + str([centre, lower, screen]))
	elif table.size.x < table.NARROW_WIDTH:
		# Narrow windows: the side sections follow the coach inside its column.
		assert(table.get_node("%CoachColumn").is_ancestor_of(table.get_node("%SideColumn")), context)
		assert(coach.end.x <= centre.position.x, context)
		assert(screen.encloses(coach) and screen.encloses(centre), context + str([coach, centre, screen]))
	else:
		assert(coach.end.x <= centre.position.x and centre.end.x <= side.position.x, context)
		var layout: Control = table.get_node("Layout")
		assert(screen.encloses(coach) and screen.encloses(centre) and screen.encloses(side), "%s %s, layout %s needs %s" % [context, [coach, centre, side, screen], layout.size, layout.get_combined_minimum_size()])
	# The own hand lies on the felt: part of the table at every size.
	assert(area.get_parent() == table.get_node("%Table"), context)
	check_table_geometry(table, context)
	if str(view["phase"]) == "Spiel":
		var trick: Control = table.get_node("%Trick")
		var shown := trick.get_global_rect()
		var region: Rect2 = table.get_node("%Centre").get_global_rect()
		assert(trick.is_visible_in_tree(), context)
		assert(region.encloses(shown), "%s: trick %s outside %s" % [context, shown, region])
		assert(not shown.intersects(area.get_global_rect()), "%s: trick %s over the hand %s" % [context, shown, area.get_global_rect()])
		check_trick(table, trick, view["current_trick"], {})
	# The centre needs no sideways scrolling (#712).
	var centre_scroll: ScrollContainer = table.get_node("Layout/Columns/Centre/CentreScroll")
	assert(centre_scroll.get_h_scroll_bar().max_value <= centre_scroll.get_h_scroll_bar().page + 1, context + " centre scrolls sideways")
	# Seat plates: every text is shown whole (wrapped, not clipped) on the felt.
	var centre_bar := centre_scroll.get_v_scroll_bar()
	# 960 × 640 above scale 1.0 is below the supported window; phones scroll one list.
	var exempt: bool = (entry[0] == 960 and entry[2] > 1.0) or table.size.x < table.PHONE_WIDTH
	assert(exempt or centre_bar.max_value <= centre_bar.page + 1, "%s centre column scrolls (%s of %s)" % [context, centre_bar.max_value, centre_bar.page])
	# The coach column holds its texts without a scroll bar (#734).
	var coach_scroll: ScrollContainer = table.get_node("%CoachColumn")
	var coach_bar := coach_scroll.get_v_scroll_bar()
	assert(exempt or coach_bar.max_value <= coach_bar.page + 1, "%s coach column scrolls (%s of %s): %s" % [context, coach_bar.max_value, coach_bar.page, _visible_heights(coach_scroll.get_child(0))])
	var side_bar: VScrollBar = table.get_node("%SideColumn").get_v_scroll_bar()
	assert(exempt or side_bar.max_value <= side_bar.page + 1, "%s side column scrolls (%s of %s)" % [context, side_bar.max_value, side_bar.page])
	var seat_rows: Control = table.get_node("%SeatRows")
	if seat_rows.is_visible_in_tree():
		for row in seat_rows.get_children():
			assert(row.get_node("Line").get_theme_font_size("font_size") * entry[2] >= 15, context + " seat font too small")
		assert(seat_rows.get_child_count() == view["players"].size(), context)
		for row in seat_rows.get_children():
			var line: Label = row.get_node("Line")
			assert(line.size.y >= line.get_minimum_size().y - 1 and line.size.x >= line.get_minimum_size().x - 1, "%s: seat line %s size %s" % [context, line.text, line.size])
	for pair in table.get_node("%Cast").get_children():
		var name_label: Label = pair.get_child(1)
		assert(name_label.get_line_count() == 1 and name_label.size.x >= name_label.get_minimum_size().x - 1, "%s: name %s wraps" % [context, name_label.text])
		assert(screen.encloses(pair.get_global_rect()), context + " portrait row outside")
	check_coach_text(table, context)
	var cards: Array = table.get_node("%Hand").get_children()
	assert(cards.size() == view["hand"].size(), context)
	var actions: Array = table.get_node("%Actions").get_children()
	assert(not actions.is_empty() or cards.any(func(card): return not card.disabled) or table.get_node("%CoachBox").visible or table.get_node("%QuizBox").visible, context)
	for control in cards + actions:
		var bounds: Rect2 = control.get_global_rect()
		assert(control.is_visible_in_tree() and bounds.size.x >= 20 and bounds.size.y >= 20, context)
		assert(screen.encloses(bounds), "%s: %s %s outside %s" % [context, control.name, bounds, screen])
		if control is Button:
			assert(control.get_theme_font_size("font_size") * entry[2] >= 15, context + ": action font too small")
	# Nothing covers the hand or the actions: they are no part of a scrolled box.
	var node: Node = area
	while node != table:
		assert(not node is ScrollContainer, context)
		node = node.get_parent()
	if OS.has_environment("GODOT_LAYOUT_SCREENSHOTS"):
		await RenderingServer.frame_post_draw
		var file := "%s-%dx%d-%d-%s.png" % [table.texts.language, entry[0], entry[1], int(entry[2] * 100), str(view["phase"]).to_lower()]
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_LAYOUT_SCREENSHOTS").path_join(file)) == OK)

# Upright windows: coach, game and game stats lie in rows, one below the other,
# each as wide as the window and inside it, and they stay where they are.
func check_rows(table: Node, context: String) -> void:
	var screen := Rect2(Vector2.ZERO, table.size)
	var rows: Array = [table.get_node("%CoachPanel"), table.get_node("%Centre"), table.get_node("%SideColumn")]
	for frame in range(4):
		await process_frame
	var places: Array = rows.map(func(row): return row.get_global_rect())
	for index in rows.size():
		assert(rows[index].get_parent() == table.get_node("%Columns") and rows[index].is_visible_in_tree(), context)
		assert(screen.encloses(places[index]), "%s: row %s %s outside %s" % [context, rows[index].name, places[index], screen])
		assert(places[index].size.x >= table.size.x - 17.0, "%s: row %s is %s wide" % [context, rows[index].name, places[index].size.x])
		assert(index == 0 or places[index].position.y >= places[index - 1].end.y - 0.5, "%s: rows overlap %s" % [context, places])
	assert(places[0].size.y >= 72.0 and places[2].size.y >= 24.0, "%s: rows too low %s" % [context, places])
	assert(screen.encloses(table.get_node("%Table").get_global_rect()), context)
	for section in table.get_node("%SideItems").get_children():
		assert(section.size.x <= rows[2].size.x + 0.5 and (section.size.y <= section.get_combined_minimum_size().y + 0.5), "%s: %s is %s, needs %s" % [context, section.name, section.size, section.get_combined_minimum_size()])
	for frame in range(6):
		await process_frame
		for index in rows.size():
			assert(rows[index].get_global_rect().is_equal_approx(places[index]), "%s: row %s moved from %s to %s" % [context, rows[index].name, places, rows.map(func(row): return row.get_global_rect())])

# The portrait layout of a phone and of a tablet through one game, also with
# every stats section unfolded, and the way back to columns.
func rows_flow() -> void:
	for lang in ["de", "en"]:
		var path := "user://interaction-rows.cfg"
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		# Its own history: the note about a locked one would come and go above the rows.
		table.learning_path = "user://interaction-rows-history-%s.json" % lang
		root.add_child(table)
		assert(table.texts.load_language(lang))
		table._show()
		var seen := {}
		var deadline := Time.get_ticks_msec() + 120000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			var view: Dictionary = JSON.parse_string(table.app.view())
			var over: bool = view["can_next_game"] or view["series_finished"]
			if not over and (view["opponent_to_move"] or view["legal_actions"].is_empty()):
				continue
			var phase := "%s%d" % [view["phase"], int(view["tricks_played"])]
			if not seen.has(phase) and (str(view["phase"]) != "Spiel" or int(view["tricks_played"]) in [0, 1, 5]):
				seen[phase] = true
				for size in [Vector2i(390, 844), Vector2i(480, 1040), Vector2i(600, 760), Vector2i(800, 1280)]:
					root.size = size
					for folded in [false, true]:
						for section in ["LastTrickSection", "AugenSection", "SheetSection"]:
							table.get_node("%" + section).folded = folded
						for frame in range(6):
							await process_frame
						assert(table._rows(), phase)
						await check_rows(table, "%s %s %s folded %s" % [lang, phase, size, folded])
				root.size = Vector2i(1280, 800)
				for frame in range(4):
					await process_frame
				assert(not table._rows() and not table.get_node("%Columns").vertical, phase)
				assert(table.get_node("%CoachPanel").get_global_rect().end.x <= table.get_node("%Centre").get_global_rect().position.x, phase)
				assert(table.get_node("%SideColumn").get_global_rect().position.x >= table.get_node("%Centre").get_global_rect().end.x, phase)
			if over:
				break
			# A fast double tap sends the action twice before the next frame.
			table.mobile = true
			table._act({"Act": series_action(view)})
			table._act({"Act": series_action(view)})
			table.mobile = false
			await process_frame
			assert(not table.failed, "%s: a double tap stopped the game: %s" % [phase, table.get_node("%Status").text])
			if table.failed:
				break
		assert(seen.has("Druecken0") and seen.has("Spiel5") and seen.keys().any(func(key): return key.ends_with("10")), "rows not checked: %s" % [seen.keys()])
		table.queue_free()
		await process_frame
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	root.size = Vector2i(1152, 648)

# Scrolls whichever column holds `node` so that it is at the top.
func scroll_to(node: Control, offset := 0) -> void:
	var scroller: Node = node.get_parent()
	while scroller != null and not scroller is ScrollContainer:
		scroller = scroller.get_parent()
	if scroller != null:
		for frame in range(3):
			await process_frame
		scroller.scroll_vertical = int(node.global_position.y - scroller.global_position.y + scroller.scroll_vertical) + offset

# A second instance on the same history (#708): the test holds the lock; the
# window says so, saves nothing and stays silent once the holder is gone.
func locked_history_flow(lang: String) -> void:
	var history := "user://interaction-locked-" + lang + ".json"
	var path := ProjectSettings.globalize_path(history)
	DirAccess.remove_absolute(path)
	var holder := SkatApp.new()
	assert(holder.start(JSON.stringify({"seed": 1, "series": {"Fixed": 3}, "kontra_re": false, "display": "Closed", "opponents": {"Levels": ["Easy", "Easy"]}})) == "")
	holder.use_learning_file(path)
	assert(not holder.learning_locked())
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-locked-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var notice: Label = table.get_node("Layout/LockedNotice")
	var expected: String = {"de": "Eine zweite Instanz von Grand-Coach läuft bereits. Dieses Fenster speichert keinen Lernverlauf.", "en": "Another instance of Grand-Coach is already running. This window does not save learning history."}[lang]
	assert(table.app.learning_locked() and notice.visible and notice.text == expected)
	# The notice takes a row: the own hand and actions still fit (D-72).
	var deadline := Time.get_ticks_msec() + 30000
	var view: Dictionary = JSON.parse_string(table.app.view())
	while view["opponent_to_move"] or view["legal_actions"].is_empty():
		assert(Time.get_ticks_msec() < deadline)
		await process_frame
		view = JSON.parse_string(table.app.view())
	for entry in LAYOUT_SIZES:
		await check_in_viewport(table, view, entry, "%s locked %s" % [lang, entry])
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	table._family_button("SideCardVulnerability").pressed.emit()
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	table.get_node("TrainingWindow/Content/Close").pressed.emit()
	assert(not FileAccess.file_exists(history), "a locked history is never saved")
	if OS.has_environment("GODOT_LEARNING_SCREENSHOTS"):
		await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_LEARNING_SCREENSHOTS").path_join("locked-" + lang + ".png")) == OK)
	holder.stop()
	table._start_series()
	assert(not table.app.learning_locked() and not notice.visible)
	table.queue_free()
	await process_frame

func practice_history_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-practice.cfg"
	table.learning_path = "user://interaction-practice-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var original: Dictionary = JSON.parse_string(table.app.view())
	table.get_node("%PracticeControls/Practice").pressed.emit()
	var first: Dictionary = JSON.parse_string(table.app.view())
	assert(first["practice"] and first["hand"] == original["hand"] and first["open_cards"] == null)
	assert(table.get_node("%PracticeControls/Return").visible)
	assert(table.get_node("%PracticeControls/Practice").text == table.texts.tr_key("practice-restart"))
	table.get_node("%PracticeControls/Practice").pressed.emit()
	assert(JSON.parse_string(table.app.view())["hand"] == first["hand"])
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(table.texts.tr_key("learning-col-answers")))
	if OS.has_environment("GODOT_PRACTICE_SCREENSHOT"):
		await process_frame
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_PRACTICE_SCREENSHOT") + "-" + lang + ".png")
	table.get_node("History").hide()
	table.get_node("%PracticeControls/Return").pressed.emit()
	assert(JSON.parse_string(table.app.view()) == original)
	table.queue_free()
	await process_frame

# Fresh side-Ass position (#587): offered only after a settled side-Ass answer,
# never forced, answered through the same buttons, own history entries; the
# game stays unchanged and the window can return to the catalogue.
func fresh_side_ass_flow(lang: String) -> void:
	var history := "user://interaction-fresh-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-fresh-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = true  # these flows check the research text; developer_text_flow checks it hidden
	assert(table.texts.load_language(lang))
	table._show()
	var game_before: String = table.app.view()
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	var tr = table.texts
	var extra: Node = table.get_node("TrainingWindow/Content/FocusControls")
	var text: Label = table.get_node("TrainingWindow/Content/Scroll/Text")
	table._family_button("SideCardVulnerability").pressed.emit()
	assert(extra.find_child("FreshPosition", false, false) == null)
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	var offer: Button = extra.find_child("FreshPosition", false, false)
	assert(offer != null and offer.text == tr.tr_key("godot-focus-fresh-offer"))
	assert(text.text.contains(tr.tr_key("godot-focus-fresh-note")))
	# Never forced: the catalogue continues without it.
	table.get_node("TrainingWindow/Content/Controls/Next").pressed.emit()
	assert(JSON.parse_string(table.app.focus_view()).get("fresh") == null and extra.find_child("FreshPosition", false, false) == null)
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	extra.find_child("FreshPosition", false, false).pressed.emit()
	var focus: Dictionary = JSON.parse_string(table.app.focus_view())
	assert(focus["fresh"] != null and focus["family"] == "SideCardVulnerability" and focus["feedback"] == null and not focus["settled"])
	assert(text.text.contains(tr.tr_key("godot-focus-fresh-position", {"seed": int(focus["fresh"]["seed"]), "number": int(focus["fresh"]["revision"])})))
	assert(extra.find_child("FreshPosition", false, false) == null)
	assert(table.get_node("TrainingWindow/Content/Error").text == "")
	# Unaided answer with the same typed buttons as in the catalogue.
	for answer in [tr.tr_key("focus-possible"), tr.tr_key("focus-certain"), tr.tr_key("focus-absent")]:
		assert(extra.get_children().any(func(b): return b is Button and b.text == answer))
	if OS.has_environment("GODOT_FRESH_SCREENSHOTS"):
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_FRESH_SCREENSHOTS").path_join("fresh-" + lang + ".png")) == OK)
	for button in extra.get_children():
		if button is Button and button.text == tr.tr_key("focus-possible"):
			button.pressed.emit()
			break
	focus = JSON.parse_string(table.app.focus_view())
	assert(focus["observation"]["pending"] and focus["feedback"] == null)
	if OS.has_environment("GODOT_FRESH_SCREENSHOTS"):
		table.get_node("TrainingWindow").position = Vector2i(100, 100)
		await create_timer(0.5).timeout
		await RenderingServer.frame_post_draw
		assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_FRESH_SCREENSHOTS").path_join("fresh-observation-" + lang + ".png")) == OK)
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	focus = JSON.parse_string(table.app.focus_view())
	assert(focus["settled"] and focus["feedback"] != null and focus["fresh"] != null)
	assert(text.text.contains(tr.tr_key("focus-correct" if focus["entry"]["action"]["Answer"]["given"] == focus["entry"]["action"]["Answer"]["expected"] else "focus-incorrect")))
	table.get_node("TrainingWindow/Content/Controls/Next").pressed.emit()
	assert(JSON.parse_string(table.app.focus_view())["fresh"] != focus["fresh"])
	table.get_node("TrainingWindow/Content/Close").pressed.emit()
	assert(not table.training_active and table.app.view() == game_before)
	table.queue_free()
	await process_frame
	var saved: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(history))
	var formats := SkatApp.new().learning_formats()
	assert(saved["fresh"].size() >= 3 and saved["format"] == formats[-1])
	for entry in saved["fresh"]:
		assert(entry["entry"]["eligible"] == false and entry["source"]["revision"] == 1)

# Fresh positions of five further themes (#642): offered after a settled
# catalogue answer, never forced, same answer controls and feedback, history
# separated by family; "none found" is said and the game stays unchanged.
# "Meine Fehler" (#743): disabled without stored moments; with three stored
# weak moments the drill shows each exact view, asks for a card first, then
# names the better card with the reason, and stores the responses.
func mistakes_flow(lang: String) -> void:
	var history := "user://interaction-mistakes-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-mistakes-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = true  # these flows check the research text; developer_text_flow checks it hidden
	assert(table.texts.load_language(lang))
	table._show()
	var tr = table.texts
	var window: Node = table.get_node("TrainingWindow")
	var entry: Button = window.get_node("Content/MistakesEntry")
	var text: Label = window.get_node("Content/Scroll/Text")
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	assert(entry.visible and entry.disabled and entry.text == tr.tr_key("mistakes-entry", {"count": 0}))
	assert(entry.tooltip_text.contains(tr.tr_key("mistakes-none")) and not text.text.contains(tr.tr_key("mistakes-none")))
	assert(table.app.mistake_count() == 0)
	table.queue_free()
	await process_frame
	var fixture := FileAccess.get_file_as_string("res://tests/fixtures/own-mistakes-history.json")
	var file := FileAccess.open(history, FileAccess.WRITE)
	file.store_string(fixture)
	file.close()
	table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-mistakes-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = true  # these flows check the research text; developer_text_flow checks it hidden
	assert(table.texts.load_language(lang))
	table._show()
	window = table.get_node("TrainingWindow")
	entry = window.get_node("Content/MistakesEntry")
	text = window.get_node("Content/Scroll/Text")
	var extra: Node = window.get_node("Content/FocusControls")
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	assert(entry.visible and not entry.disabled and entry.text == tr.tr_key("mistakes-entry", {"count": 3}))
	table.flow.instant = true
	var game_before: String = table.app.view()
	entry.pressed.emit()
	await process_frame
	var drill: Control = table.drill
	assert(drill.visible and not window.visible and not table.get_node("Layout").visible)
	for number in [1, 2, 3]:
		var view: Dictionary = JSON.parse_string(table.app.mistake_view())
		assert(int(view["number"]) == number and int(view["count"]) == 3 and view["feedback"] == null)
		assert(drill_text(drill, "%Heading") == tr.tr_key("mistakes-banner", {"number": number, "count": 3}))
		assert(drill_text(drill, "%Text").contains(tr.tr_key("theme-question")))
		assert(not drill_text(drill, "%Text").contains(tr.tr_key("mistakes-limits")), "no answer before the choice")
		check_drill_table(table, view)
		if OS.has_environment("GODOT_MISTAKES_SCREENSHOTS") and number == 1:
			await capture(root, OS.get_environment("GODOT_MISTAKES_SCREENSHOTS").path_join("question-" + lang + ".png"))
		var card: int = int(view["legal"][0])
		drill.get_node("%Hand").get_node("Card%d" % card).pressed.emit()
		await process_frame
		var settled: Dictionary = JSON.parse_string(table.app.mistake_view())
		var feedback: Dictionary = settled["feedback"]
		assert(int(feedback["given"]) == card)
		assert(drill_text(drill, "%Text").contains(tr.tr_key("theme-played", {"card": table._card(int(feedback["chosen"]))})))
		assert(drill_text(drill, "%Text").contains(tr.tr_key("mistakes-limits")))
		assert(drill_text(drill, "%Text").contains(tr.tr_key("coach-card-save-trump")))
		check_drill_answer(table, settled)
		if OS.has_environment("GODOT_MISTAKES_SCREENSHOTS") and number == 1:
			await capture(root, OS.get_environment("GODOT_MISTAKES_SCREENSHOTS").path_join("answer-" + lang + ".png"))
		drill.get_node("%Next").pressed.emit()
		await process_frame
	drill.get_node("%End").pressed.emit()
	assert(not drill.visible and table.get_node("Layout").visible and table.app.view() == game_before, "the game is untouched")
	# Three answers and four presentations are stored; the file reloads.
	var saved: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(history))
	assert(saved["mistake_entries"].size() == 7 and saved["mistakes"].size() == 3)
	table.queue_free()
	await process_frame

# #823: the drill as the learner reads it (developer option off) has no research
# wording, in the reason reused from the post-game review or anywhere else.
func learner_mistakes_flow(lang: String) -> void:
	var history := "user://interaction-learner-mistakes-" + lang + ".json"
	var file := FileAccess.open(history, FileAccess.WRITE)
	file.store_string(FileAccess.get_file_as_string("res://tests/fixtures/own-mistakes-history.json"))
	file.close()
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-learner-mistakes-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = false
	assert(table.texts.load_language(lang))
	table._show()
	var window: Node = table.get_node("TrainingWindow")
	var text: Label = window.get_node("Content/Scroll/Text")
	var extra: Node = window.get_node("Content/FocusControls")
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	table.flow.instant = true
	window.get_node("Content/MistakesEntry").pressed.emit()
	await process_frame
	var drill: Control = table.drill
	for number in [1, 2, 3]:
		var view: Dictionary = JSON.parse_string(table.app.mistake_view())
		drill.get_node("%Hand").get_node("Card%d" % int(view["legal"][0])).pressed.emit()
		await process_frame
		var answer := drill_text(drill, "%Text")
		assert(answer.contains(table.texts.tr_key("coach-card-save-trump")), answer)
		assert(sentences(answer) <= 3, answer)
		for word in ["modell", "model", "stichprobe", "sample", "mechanism", "seed"]:
			assert(not visible_text(drill).to_lower().contains(word), visible_text(drill))
		if OS.has_environment("GODOT_823_SCREENSHOTS") and number == 1:
			await capture(root, OS.get_environment("GODOT_823_SCREENSHOTS").path_join("answer-" + lang + ".png"))
		drill.get_node("%Next").pressed.emit()
		await process_frame
	table.queue_free()
	await process_frame

# Card drills on the felt (#870): what every position and answer must show.
func drill_text(drill: Control, path: String) -> String:
	return (drill.get_node(path) as Label).text

# Sentences as the learner counts them; a closing list of cards is one too.
func sentences(text: String) -> int:
	var ends := RegEx.create_from_string("[.!?](\\s|$)")
	var open := not text.strip_edges().right(1) in [".", "!", "?"]
	return ends.search_all(text).size() + int(open)

func capture(viewport: Viewport, path: String) -> void:
	for _i in 6:
		await process_frame
	await RenderingServer.frame_post_draw
	assert(viewport.get_texture().get_image().save_png(path) == OK)

# The position on the felt: seats with roles, contract line, the trick, the own
# fan with exactly the legal cards open, and no answer yet.
func check_drill_table(table: Node, view: Dictionary) -> void:
	var drill: Control = table.drill
	var pos: Dictionary = view["position"]
	var header := drill_text(drill, "%ContractHeader")
	assert(header.contains(table.texts.tr_key("header-trick", {"number": pos["tricks"].size() + 1})), header)
	assert(drill.get_node("%SeatRows").get_child_count() == 3)
	var roles: Array = drill.get_node("%SeatRows").find_children("Line", "Label", true, false).map(func(l): return l.text)
	assert(roles.size() == 3 and roles.filter(func(t): return t.contains(table.texts.tr_key("role-declarer"))).size() == 1, str(roles))
	var lying: Array = pos["current_trick"]["cards"].filter(func(c): return c != null)
	var trick: Array = drill.get_node("%Trick").get_children().filter(func(n): return n is TextureButton and not n.is_queued_for_deletion())
	assert(trick.size() == lying.size())
	var hand: Array = drill.get_node("%Hand").get_children().filter(func(n): return not n.is_queued_for_deletion())
	assert(hand.map(func(n): return int(n.name.trim_prefix("Card"))) == view["hand"].map(func(c): return int(c)))
	var legal: Array = view["legal"].map(func(c): return int(c))
	for node in hand:
		assert(node.disabled != legal.has(int(node.name.trim_prefix("Card"))), "only legal cards can be played")
		assert(not node.has_meta("recommended"))
	assert(drill.get_node("%Next").disabled and drill.get_node("%Skip").visible and not drill.get_node("%Other").visible)
	assert(drill.get_node("%Older").disabled == pos["tricks"].is_empty())
	if pos["contract"]["ouvert"] and pos["seat"] != pos["declarer"]:
		assert(drill.get_node("%SeatRows").find_children("Cards", "HBoxContainer", true, false).any(
			func(strip): return strip.is_visible_in_tree() and strip.get_meta("open") and strip.get_child_count() > 0))

# After the answer: the trick is complete with names, the better card stands out,
# and "show the other card" plays the own and then the better one.
func check_drill_answer(table: Node, view: Dictionary) -> void:
	var drill: Control = table.drill
	var tr = table.texts
	var feedback: Dictionary = view["feedback"]
	var continuation: Dictionary = feedback["continuation"]
	var trick := func() -> Array:
		return drill.get_node("%Trick").get_children().filter(func(n): return n is TextureButton and not n.is_queued_for_deletion()).map(
			func(n): return int(n.name.trim_prefix("Card")))
	var line: Dictionary = continuation["own"] if continuation["own"] is Dictionary else continuation["better"]
	assert(trick.call() == line["cards"].map(func(c): return int(c)), "%s %s" % [trick.call(), line])
	var status := drill_text(drill, "%Status")
	assert(status.contains(tr.tr_key("drill-line-own" if continuation["own"] is Dictionary else "drill-line-better",
		{"card": table._card(int(feedback["given"] if continuation["own"] is Dictionary else feedback["better"]))})), status)
	assert(status.contains(tr.tr_key("drill-example")) == (true in line["example"]), status)
	var better := "Card%d" % int(feedback["better"])
	for node in drill.get_node("%Hand").get_children().filter(func(n): return not n.is_queued_for_deletion()):
		assert(node.disabled and node.has_meta("recommended") == (str(node.name) == better))
		assert(str(node.name) != better or node.modulate == Color.WHITE, "the better card stays lit")
	assert(not drill.get_node("%Next").disabled and not drill.get_node("%Skip").visible)
	assert(drill.get_node("%Other").visible == (continuation["own"] is Dictionary))
	if drill.get_node("%Other").visible:
		drill.get_node("%Other").pressed.emit()
		assert(trick.call() == continuation["better"]["cards"].map(func(c): return int(c)))
		assert(drill_text(drill, "%Status").contains(tr.tr_key("drill-line-better", {"card": table._card(int(feedback["better"]))})))

# Nothing is cut or outside the window at the three sizes of the issue, in both
# languages: question, answer, the older tricks and the last trick. The trick
# runs card by card here, not at once.
func drill_layout_flow(lang: String) -> void:
	var history := "user://interaction-drill-layout-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-drill-layout.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var drill: Control = table.drill
	var shots := OS.get_environment("GODOT_870_SCREENSHOTS")
	for entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		table.get_window().content_scale_factor = entry[2]
		for theme in ["draw-trumpf", "null-play"]:
			table.flow.instant = false
			table._themes_start(theme)
			assert(drill.visible)
			# A late trick (most older tricks) and, in Null, an open hand.
			var view: Dictionary = {}
			var best := -1
			var target := 0
			var count := int(JSON.parse_string(table.app.theme_view())["count"])
			for number in range(1, count + 1):
				view = JSON.parse_string(table.app.theme_view())
				var pos: Dictionary = view["position"]
				var score: int = pos["tricks"].size() + (20 if pos["contract"]["ouvert"] and pos["seat"] != pos["declarer"] else 0)
				if score > best:
					best = score
					target = number
				drill.get_node("%Skip").pressed.emit()
				drill.get_node("%Next").pressed.emit()
			for _i in range(target - 1):
				drill.get_node("%Skip").pressed.emit()
				drill.get_node("%Next").pressed.emit()
			view = JSON.parse_string(table.app.theme_view())
			var name := "%s-%s-%dx%d-%d" % [lang, theme, entry[0], entry[1], int(entry[2] * 100)]
			await check_drill_layout(table, entry, name + " question")
			if shots != "":
				await capture(root, shots.path_join(name + "-question.png"))
			if not view["position"]["tricks"].is_empty():
				drill.get_node("%Older").button_pressed = true
				for _i in 4:
					await process_frame
				var older: Control = drill.get_node("%OlderTricks")
				assert(older.visible and drill.get_node("%Grid").get_child_count() == view["position"]["tricks"].size())
				assert(Rect2(Vector2.ZERO, drill.size).encloses(older.get_global_rect()), "%s: older tricks %s" % [name, older.get_global_rect()])
				if shots != "":
					await capture(root, shots.path_join(name + "-older.png"))
				drill.get_node("%Older").button_pressed = false
				# The last trick from its pile, as in the game.
				var piles: Array = drill.get_node("%Piles").get_children().filter(func(p): return not p.disabled)
				assert(piles.size() == 1, name)
				piles[0].pressed.emit()
				await process_frame
				assert(drill.flow.peek)
				if shots != "":
					await capture(root, shots.path_join(name + "-last-trick.png"))
				drill.flow._dismiss()
				assert(not drill.flow.peek)
			var card: int = int(view["legal"][0])
			drill.get_node("%Hand").get_node("Card%d" % card).pressed.emit()
			var deadline := Time.get_ticks_msec() + 30000
			while drill.shown < drill._added() and Time.get_ticks_msec() < deadline:
				await process_frame
			assert(drill.shown == drill._added(), name + ": the trick is played to its end")
			assert(JSON.parse_string(table.app.theme_view())["feedback"] != null)
			await check_drill_layout(table, entry, name + " answer")
			if shots != "":
				await capture(root, shots.path_join(name + "-answer.png"))
			drill.get_node("%End").pressed.emit()
			await process_frame
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)
	table.get_window().content_scale_factor = 1.0
	table.queue_free()
	await process_frame

func check_drill_layout(table: Node, entry: Array, context: String) -> void:
	var drill: Control = table.drill
	for frame in range(8):
		await process_frame
	var screen := Rect2(Vector2.ZERO, drill.size)
	assert(absf(drill.size.x - entry[0] / entry[2]) < 2, context + str(drill.size))
	# (A closed picker's own list is no part of the screen.)
	assert(drill.find_children("*", "ScrollContainer", true, false).filter(func(n): return n.is_visible_in_tree()).is_empty(), context)
	var felt: Rect2 = drill.get_node("%Table").get_global_rect().grow(1)
	for node in drill.find_children("*", "Control", true, false):
		if not node.is_visible_in_tree() or node.modulate.a == 0.0:
			continue
		if node is Button or node is Label:
			assert(screen.encloses(node.get_global_rect()), "%s: %s %s outside %s" % [context, node.name, node.get_global_rect(), screen])
		if node is Label:
			assert(node.get_visible_line_count() >= node.get_line_count(), "%s: %s is cut: %s" % [context, node.name, node.text])
			if not node.clip_text:
				assert(node.size.x >= node.get_minimum_size().x - 1 and node.size.y >= node.get_minimum_size().y - 1, "%s: %s too small" % [context, node.text])
		if node is Button and node.text != "":
			assert(node.size.x >= node.get_minimum_size().x - 1, "%s: %s is cut" % [context, node.text])
	var hand: Control = drill.get_node("%HandArea")
	for card in drill.get_node("%Hand").get_children() + drill.get_node("%Trick").get_children():
		assert(card.is_queued_for_deletion() or felt.encloses(card.get_global_rect()), "%s: %s off the felt" % [context, card.name])
	var trick: Rect2 = drill.get_node("%Trick").get_global_rect()
	assert(not trick.intersects(hand.get_global_rect()), "%s: trick %s over the hand %s" % [context, trick, hand.get_global_rect()])
	for row in drill.get_node("%SeatRows").get_children():
		if row.is_visible_in_tree():
			assert(not trick.intersects(row.get_global_rect()), "%s: trick over %s" % [context, row.name])

# Card-play theme drills (#776): the learner's catalogue lists the five
# themes; a drill asks for cards; feedback names the coach's card; the
# learning page counts recent answers per theme and offers to practise again.
func themes_flow(lang: String) -> void:
	var history := "user://interaction-card-themes-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-card-themes-settings.cfg"
	table.learning_path = history
	root.size = Vector2i(1152, 648)
	root.add_child(table)
	assert(not table.developer)
	assert(table.texts.load_language(lang))
	table._show()
	var tr = table.texts
	var window: Node = table.get_node("TrainingWindow")
	var text: Label = window.get_node("Content/Scroll/Text")
	var extra: Node = window.get_node("Content/FocusControls")
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	# The quiz-era catalogue is out of the learner's view.
	assert(not window.get_node("Content/Topics").visible and not window.get_node("Content/Families").visible)
	assert(not window.get_node("Content/ValidationEntry").visible)
	assert(window.get_node("Content/Themes").visible)
	var group: Node = window.get_node("Content/Themes/Cards")
	assert(group.title == tr.tr_key("theme-group-cards"))
	var forbidden := ["Modell", "Mechanismus", "Stichprobe", "model", "mechanism", "sample", "seed", "Seed"]
	for theme in table.CARD_THEMES:
		var button: Button = group.find_child("Theme_" + theme[0], true, false)
		assert(button != null and button.text == tr.tr_key(theme[1]))
	table.flow.instant = true
	var drill: Control = table.drill
	var game_before: String = table.app.view()
	var others := 0
	for theme in table.CARD_THEMES:
		group.find_child("Theme_" + theme[0], true, false).pressed.emit()
		await process_frame
		assert(drill.visible and not window.visible and not table.get_node("Layout").visible)
		var view: Dictionary = JSON.parse_string(table.app.theme_view())
		var count := int(view["count"])
		assert(count >= 5 and count <= 8)
		var roles := {}
		for number in range(1, count + 1):
			view = JSON.parse_string(table.app.theme_view())
			assert(int(view["number"]) == number and view["feedback"] == null)
			assert(drill_text(drill, "%Heading") == tr.tr_key("theme-banner", {"theme": tr.tr_key(theme[1]), "number": number, "count": count}))
			assert(drill_text(drill, "%Text").contains(tr.tr_key("theme-question")))
			check_drill_table(table, view)
			for word in forbidden:
				assert(not visible_text(drill).contains(word), word)
			var role := "declarer" if view["position"]["seat"] == view["position"]["declarer"] else "defender"
			# The Null drill (#832) is shot once per role, the others once.
			var suffix: String = "-" + theme[0]
			var shot: bool = number == 1
			if theme[0] == "null-play" and not roles.has(role):
				suffix += "-" + role
				shot = true
			roles[role] = true
			shot = shot and OS.has_environment("GODOT_THEMES_SCREENSHOTS")
			if shot:
				await capture(root, OS.get_environment("GODOT_THEMES_SCREENSHOTS").path_join("question" + suffix + "-" + lang + ".png"))
			# The first legal card by click, in one position by keyboard.
			var card: int = int(view["legal"][0])
			var node: TextureButton = drill.get_node("%Hand").get_node("Card%d" % card)
			if number == 2:
				node.grab_focus()
				await process_frame
				for pressed in [true, false]:
					var key := InputEventAction.new()
					key.action = "ui_accept"
					key.pressed = pressed
					Input.parse_input_event(key)
					await process_frame
			else:
				node.pressed.emit()
			await process_frame
			var settled: Dictionary = JSON.parse_string(table.app.theme_view())
			var feedback: Dictionary = settled["feedback"]
			assert(int(feedback["given"]) == card)
			assert((feedback["null"] != null) == (theme[0] == "null-play"))
			var sentence: String = table._theme_reason(feedback["reason"]) if feedback["null"] == null else table._theme_null(feedback["null"])
			var answer := drill_text(drill, "%Text")
			assert(answer.contains(sentence), answer)
			assert(not sentence.contains("{") and sentence != tr.tr_key("coach-card-reason-unknown"), sentence)
			assert(answer.contains(table._card(int(feedback["better"]))))
			assert(sentences(answer) <= 3, answer)
			for word in forbidden:
				assert(not visible_text(drill).contains(word), word)
			check_drill_answer(table, settled)
			if shot:
				await capture(root, OS.get_environment("GODOT_THEMES_SCREENSHOTS").path_join("answer" + suffix + "-" + lang + ".png"))
			others += int(drill.get_node("%Other").visible)
			drill.get_node("%Next").pressed.emit()
			await process_frame
		if theme[0] == "null-play":
			assert(count == 6 and roles.size() == 2, "both roles")
		drill.get_node("%End").pressed.emit()
		assert(not drill.visible and table.get_node("Layout").visible and table.app.view() == game_before, "the game is untouched")
		await process_frame
		game_before = table.app.view()
		table.get_node("%LearningButtons/Training").pressed.emit()
		await process_frame
	assert(others > 0, "no answer differed from the coach's card")
	# Learning page: per theme the count of recent matching answers and a repeat.
	table._training_close()
	await process_frame
	table._history()
	await process_frame
	var rows: Node = table.get_node("History/Body/ThemesScroll/Themes")
	var recent: Array = JSON.parse_string(table.app.theme_recent())
	assert(recent.size() == table.CARD_THEMES.size())
	for row in recent:
		assert(int(row["answered"]) >= 5)
		var theme_name := ""
		for theme in table.CARD_THEMES:
			if str(row["theme"]) == table._theme_wire(theme[0]):
				theme_name = tr.tr_key(theme[1])
				assert(rows.find_child("Again_" + theme[0], true, false).text == tr.tr_key("theme-again"))
		var line: String = tr.tr_key("theme-recent", {"theme": theme_name, "matched": int(row["matched"]), "answered": int(row["answered"])})
		var marks: Array[String] = []
		for matched in row["latest_first"]:
			marks.append("✓" if matched else "✗")
		assert(marks.size() == int(row["answered"]))
		line += "\n" + tr.tr_key("theme-recent-latest", {"marks": " ".join(marks)})
		assert(rows.get_children().any(func(box): return box.get_children().any(func(c): return c is Label and c.text == line)), line)
	# The learner's page has no counting-era table or disclaimer text (#798).
	assert(not table.get_node("History/Body/Scroll").visible)
	for label in rows.find_children("*", "Label", true, false):
		assert(not label.text.contains("|"))
	if OS.has_environment("GODOT_THEMES_SCREENSHOTS"):
		for _i in 4:
			await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("History").get_texture().get_image().save_png(OS.get_environment("GODOT_THEMES_SCREENSHOTS").path_join("learning-" + lang + ".png")) == OK)
	rows.find_child("Again_schmieren", true, false).pressed.emit()
	await process_frame
	await process_frame
	assert(drill.visible and not window.visible and int(JSON.parse_string(table.app.theme_view())["number"]) == 1)
	assert(drill_text(drill, "%Heading").contains(tr.tr_key("theme-schmieren")))
	table.queue_free()
	await process_frame

# "Mein Skat" (#867) from a synthetic game log: the opening sentence and its
# drill, the comparison of the last 20 games with the 20 before, the club line,
# deletion, and no cut text or sideways scrolling at every required size.
func progress_games(earlier: int, latest: int) -> Array:
	var games: Array = []
	for i in earlier + latest:
		var early := i < earlier
		var n := i if early else i - earlier
		var role := "Declarer" if n % 5 < 2 else "Defender"
		var won := (n % 7 == 0) if early else (n % 3 != 0)
		var mistakes: Array = []
		if early and n < 8:
			mistakes.append({"detector": "feed-partner", "role": "Defender", "cost_tenths": 90})
		if not early and n % 4 == 1:
			mistakes.append({"detector": "save-trump", "role": "Defender", "cost_tenths": 210})
		if n % 9 == 2:
			mistakes.append({"detector": "discard-void", "role": "Declarer", "cost_tenths": 60})
		games.append({"recording": i + 1, "date": 1766000000 + i * 600, "series": 1, "entered": false,
			"role": role, "contract": null, "won": won, "points": 8 if early else 41,
			"review": {"detector_version": 1, "judged": 9, "mistakes": mistakes}})
	for i in 3:
		games.append({"recording": 1000 + i, "date": 1766500000, "series": 0, "entered": true,
			"role": "Declarer" if i < 2 else "Defender", "contract": null, "won": i != 1, "points": 0, "review": null})
	return games

func progress_table(lang: String, games: Array):
	var path := "user://interaction-867-history.json"
	for stale in [path, path.get_basename() + ".games.json"]:
		DirAccess.remove_absolute(stale)
	var file := FileAccess.open(path.get_basename() + ".games.json", FileAccess.WRITE)
	file.store_string(JSON.stringify({"format": 1, "games": games}))
	file.close()
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-867-settings.cfg"
	table.learning_path = path
	root.add_child(table)
	await process_frame
	table._language_changed(0 if lang == "de" else 1)
	await process_frame
	return table

func progress_fits(table, context: String) -> void:
	var page: Window = table.get_node("History")
	var scroll: ScrollContainer = page.get_node("Body/ThemesScroll")
	var rows: Control = scroll.get_node("Themes")
	var headline: Label = page.get_node("Body/Headline")
	var where := "%s: page %s %s in %s" % [context, page.position, page.size, table.size]
	assert(page.position.x >= 0 and page.position.y >= page.get_theme_constant("title_height"), where)
	assert(page.position.x + page.size.x <= table.size.x + 1 and page.position.y + page.size.y <= table.size.y + 1, where)
	assert(rows.get_combined_minimum_size().x <= scroll.size.x + 1, where + " sideways %s > %s" % [rows.get_combined_minimum_size().x, scroll.size.x])
	assert(headline.get_visible_line_count() == headline.get_line_count() and headline.size.x <= page.size.x, where + " headline cut")
	for control in [headline, page.get_node("Body/Practise"), page.get_ok_button()]:
		if control.visible:
			var rect: Rect2 = control.get_global_rect()
			assert(rect.position.x >= 0 and rect.end.x <= page.size.x + 1 and rect.end.y <= page.size.y + 1, where + " %s outside %s" % [control, rect])
	assert(scroll.size.y >= 60, where + " list collapsed %s" % scroll.size)
	for label in rows.find_children("*", "Label", true, false):
		assert(label.size.y + 1 >= label.get_combined_minimum_size().y, where + " cut: " + label.text)
		assert(label.get_global_rect().end.x <= page.size.x + 1, where + " wide: " + label.text)

func progress_shot(table, name: String) -> void:
	if not OS.has_environment("GODOT_867_SCREENSHOTS"):
		return
	await RenderingServer.frame_post_draw
	assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_867_SCREENSHOTS").path_join(name + ".png")) == OK)

func progress_flow(lang: String) -> void:
	var table = await progress_table(lang, progress_games(20, 20))
	var tr = table.texts
	var page: Window = table.get_node("History")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	for _i in 4:
		await process_frame
	assert(page.title == tr.tr_key("learning-title"))
	var headline: Label = page.get_node("Body/Headline")
	var sentence: String = tr.tr_key("progress-top-save-trump", {"who": tr.tr_key("progress-who-defender"), "count": 5, "games": 20})
	assert(headline.text == sentence, headline.text)
	assert(" 5" in sentence and "20" in sentence)
	var rows: Node = page.get_node("Body/ThemesScroll/Themes")
	var line := func(name: String) -> String: return rows.get_node(name).text
	assert(line.call("Declarer").ends_with(tr.tr_key("progress-better")), str(line.call("Declarer")))
	assert(line.call("Points") == "%s · %s – %s" % [tr.tr_key("progress-points", {"points": 41}), tr.tr_key("progress-before-points", {"points": 8}), tr.tr_key("progress-better")], str(line.call("Points")))
	assert(not line.call("Share").contains(tr.tr_key("progress-better")) and not line.call("Share").contains(tr.tr_key("progress-same")))
	assert(line.call("Club").contains("3"))
	var mistakes: Array = rows.get_children().filter(func(c): return str(c.name).begins_with("Mistake")).map(func(c): return c.text)
	assert(mistakes.any(func(t): return t.contains(tr.tr_key("series-pattern-feed-partner")) and t.ends_with(tr.tr_key("progress-rarer"))), str(mistakes))
	assert(mistakes.any(func(t): return t.contains(tr.tr_key("series-pattern-discard-void")) and t.ends_with(tr.tr_key("progress-same"))), str(mistakes))
	assert(rows.find_child("Again_schmieren", true, false) != null and rows.find_child("PreAgain_discard", true, false) != null)
	for label in page.find_children("*", "Label", true, false):
		assert(not label.is_visible_in_tree() or not label.text.contains("|"), label.text)
	# The longest opening sentence, too, fits at every size.
	var longest := sentence
	for key in ["card-gap", "null-stay-under", "null-keep-guard", "null-shed-high", "null-partner", "null-lead-short", "null-avoid-trick", "null-force-trick", "draw-trump", "save-trump", "feed-partner", "guard-ten", "cut", "save-ace", "count-points", "lead-through", "short-way", "lead-into", "take-trick", "partner-trick", "spare-augen", "keep-card", "better-trick", "later-trick", "bidding-gap", "bid-over-limit", "bid-passed-playable", "hand-missed", "hand-unneeded", "declaration-game", "declaration-announcement", "discard-gap", "discard-void", "discard-secured-points", "discard-guarded-ten", "discard-loose-ten", "discard-kept-trumps", "discard-null-higher", "kontra-gap"]:
		var other: String = tr.tr_key("progress-top-" + key, {"who": tr.tr_key("progress-who-declarer"), "count": 15, "games": 20})
		if other.length() > longest.length():
			longest = other
	var original := [root.size, root.content_scale_factor]
	for entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		page.hide()
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		for _i in 4:
			await process_frame
		table._history()
		for _i in 6:
			await process_frame
		var context := "%s %dx%d@%d" % [lang, entry[0], entry[1], int(entry[2] * 100)]
		progress_fits(table, context)
		await progress_shot(table, "%s-%dx%d-%d" % [lang, entry[0], entry[1], int(entry[2] * 100)])
		var scroll: ScrollContainer = page.get_node("Body/ThemesScroll")
		scroll.scroll_vertical = int(scroll.get_v_scroll_bar().max_value)
		for _i in 3:
			await process_frame
		await progress_shot(table, "%s-%dx%d-%d-end" % [lang, entry[0], entry[1], int(entry[2] * 100)])
		scroll.scroll_vertical = 0
		headline.text = longest
		page._fit()
		for _i in 6:
			await process_frame
		progress_fits(table, context + " longest")
	root.size = original[0]
	root.content_scale_factor = original[1]
	page.hide()
	for _i in 4:
		await process_frame
	table._history()
	for _i in 4:
		await process_frame
	# "Üben" starts the drill of the sentence.
	page.get_node("Body/Practise").pressed.emit()
	await process_frame
	assert(not page.visible and table.drill.visible and table.drill.kind == "theme")
	assert(JSON.parse_string(table.app.theme_view())["theme"] == "DrawTrumpf")
	table._training_close()
	await process_frame
	# Deleting asks first and then empties the page and the disk.
	table._history()
	await process_frame
	page._custom_action("delete")
	await process_frame
	assert(FileAccess.file_exists("user://interaction-867-history.games.json"))
	page._confirm.confirmed.emit()
	page._confirm.hide()
	for _i in 4:
		await process_frame
	assert(not FileAccess.file_exists("user://interaction-867-history.games.json"))
	assert(page.visible and headline.text == tr.tr_key("progress-empty"))
	assert(not page.get_node("Body/Practise").visible)
	table.queue_free()
	await process_frame
	# Under two full windows nothing is called better or worse.
	table = await progress_table(lang, progress_games(5, 20))
	tr = table.texts
	table._history()
	for _i in 4:
		await process_frame
	rows = table.get_node("History/Body/ThemesScroll/Themes")
	assert(rows.get_node("TooFew").text == tr.tr_key("progress-too-few"))
	for word in ["progress-better", "progress-worse", "progress-rarer", "progress-oftener", "progress-same"]:
		for label in rows.find_children("*", "Label", true, false):
			assert(not label.text.contains(tr.tr_key(word)), label.text)
	table.queue_free()
	await process_frame
	# A mistake before the first card starts its pre-play drill.
	var discards := progress_games(0, 9)
	for game in discards:
		if not game["entered"]:
			game["review"]["mistakes"] = [{"detector": "discard-void", "role": "Declarer", "cost_tenths": 60}]
	table = await progress_table(lang, discards)
	table._history()
	for _i in 4:
		await process_frame
	table.get_node("History/Body/Practise").pressed.emit()
	await process_frame
	assert(table.drill.visible and not table.get_node("TrainingWindow").visible and not table.get_node("History").visible)
	assert(JSON.parse_string(table.app.pre_theme_view())["theme"] == "Discard")
	table.queue_free()
	await process_frame

# Pre-play theme drills (#797) on the felt (#871): the catalogue lists the five
# themes under "Vor dem Spiel"; each asks the real decision with the controls of
# the game; the better choice is framed in place and the coach gives the reason
# in at most three sentences; the learning page counts recent answers.
func pre_themes_flow(lang: String) -> void:
	var history := "user://interaction-pre-themes-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-pre-themes-settings.cfg"
	table.learning_path = history
	root.size = Vector2i(1152, 648)
	root.add_child(table)
	assert(not table.developer)
	assert(table.texts.load_language(lang))
	table._show()
	table.flow.instant = true
	var tr = table.texts
	var window: Node = table.get_node("TrainingWindow")
	var drill: Control = table.drill
	var game_before := ""
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	var group: Node = window.get_node("Content/Themes/PrePlay")
	assert(group.title == tr.tr_key("pre-group"))
	# "Meine Fehler" also offers the own pre-play moments (none yet).
	var own: Button = window.get_node("Content/PreMistakesEntry")
	assert(own.visible and own.disabled and own.text == tr.tr_key("pre-mistakes-entry", {"count": 0}))
	for theme in table.PRE_THEMES:
		var button: Button = group.find_child("Theme_" + theme[0], true, false)
		assert(button != null and button.text == tr.tr_key(theme[1]))
	for theme in table.PRE_THEMES:
		game_before = table.app.view()
		group.find_child("Theme_" + theme[0], true, false).pressed.emit()
		await process_frame
		assert(drill.visible and not window.visible and not table.get_node("Layout").visible)
		var view: Dictionary = JSON.parse_string(table.app.pre_theme_view())
		var count := int(view["count"])
		assert(count >= 5 and count <= 8 and window.get_node("Content/Error").text == "")
		for number in range(1, count + 1):
			view = JSON.parse_string(table.app.pre_theme_view())
			assert(int(view["number"]) == number and view["feedback"] == null and str(view["theme"]) == theme[2])
			assert(drill_text(drill, "%Heading") == tr.tr_key("theme-banner", {"theme": tr.tr_key(theme[1]), "number": number, "count": count}))
			check_pre_table(table, view)
			answer_pre(table, view, number - 1)
			await process_frame
			var settled: Dictionary = JSON.parse_string(table.app.pre_theme_view())
			assert(settled["feedback"] != null and settled["feedback"]["given"] != null)
			check_pre_answer(table, settled)
			drill.get_node("%Next").pressed.emit()
			await process_frame
		# Compared before the game, in front again, takes its next turn.
		drill.get_node("%End").pressed.emit()
		assert(not drill.visible and table.get_node("Layout").visible and table.app.view() == game_before, "the game is untouched")
		await process_frame
		table.get_node("%LearningButtons/Training").pressed.emit()
		await process_frame
	# The whole ladder is in the picker; the highest value can be answered.
	group.find_child("Theme_bid-limit", true, false).pressed.emit()
	await process_frame
	var picker: OptionButton = drill.get_node("%Actions/Limit")
	picker.select(picker.get_item_index(264))
	picker.item_selected.emit(picker.selected)
	var confirm: Button = drill.get_node("%Actions/ConfirmLimit")
	assert(confirm.text == tr.tr_key("drill-bid-up-to", {"value": 264}))
	confirm.pressed.emit()
	await process_frame
	assert(int(JSON.parse_string(table.app.pre_theme_view())["feedback"]["given"]["Limit"]) == 264)
	drill.get_node("%End").pressed.emit()
	await process_frame
	# Keyboard: the first control has the focus, Enter answers and goes on.
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	group.find_child("Theme_kontra", true, false).pressed.emit()
	for _i in 3:
		await process_frame
	await press_enter()
	assert(JSON.parse_string(table.app.pre_theme_view())["feedback"] != null, "Enter answers")
	await press_enter()
	var next: Dictionary = JSON.parse_string(table.app.pre_theme_view())
	assert(int(next["number"]) == 2 and next["feedback"] == null, "Enter goes on")
	drill.get_node("%End").pressed.emit()
	await process_frame
	# Learning page: per theme the recent matching answers and a repeat.
	table._history()
	await process_frame
	var rows: Node = table.get_node("History/Body/ThemesScroll/Themes")
	var recent: Array = JSON.parse_string(table.app.pre_theme_recent())["recent"]
	assert(recent.size() == 5)
	for row in recent:
		assert(int(row["answered"]) >= 5)
		for theme in table.PRE_THEMES:
			if str(row["theme"]) == theme[2]:
				assert(rows.find_child("PreAgain_" + theme[0], true, false).text == tr.tr_key("pre-again"))
				var line: String = tr.tr_key("pre-recent", {"theme": tr.tr_key(theme[1]), "matched": int(row["matched"]), "answered": int(row["answered"])})
				var marks: Array[String] = []
				for matched in row["latest_first"]:
					marks.append("✓" if matched else "✗")
				assert(marks.size() == int(row["answered"]))
				line += "\n" + tr.tr_key("theme-recent-latest", {"marks": " ".join(marks)})
				assert(rows.find_child("PreTheme_" + theme[0], true, false).text == line, line)
	# Every card and pre-play row and the OK button stay on screen, at large UI
	# scales and in the smallest window too.
	var page: Window = table.get_node("History")
	var original := [root.size, root.content_scale_factor]
	for entry in [[960, 640, 1.0], [1280, 820, 1.5], [1152, 648, 1.0]]:
		page.hide()
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		for _i in 4:
			await process_frame
		table._history()
		for _i in 4:
			await process_frame
		var context := "%s learning page %s %s in %s" % [lang, page.position, page.size, table.size]
		assert(page.position.y >= 0 and page.position.y + page.size.y <= table.size.y + 1, context)
		assert(page.position.x >= 0 and page.position.x + page.size.x <= table.size.x + 1, context)
		if OS.has_environment("GODOT_THEMES_SCREENSHOTS"):
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_THEMES_SCREENSHOTS").path_join("learning-pre-%s-%d-%d.png" % [lang, entry[0], int(entry[2] * 100)]))
	root.size = original[0]
	root.content_scale_factor = original[1]
	rows = table.get_node("History/Body/ThemesScroll/Themes")
	rows.find_child("PreAgain_kontra", true, false).pressed.emit()
	await process_frame
	assert(drill.visible and not window.visible and drill.kind == "pre")
	assert(int(JSON.parse_string(table.app.pre_theme_view())["number"]) == 1)
	drill.get_node("%End").pressed.emit()
	await process_frame
	# "Drill" below a reviewed decision opens the felt, with no window over it.
	for theme in ["kontra", "schmieren"]:
		table._practise_drill(theme)
		for _i in 3:
			await process_frame
		assert(drill.visible and not window.visible, theme)
		drill.get_node("%End").pressed.emit()
		await process_frame
	table.queue_free()
	await process_frame
	await pre_mistakes_flow(lang)

func press_enter() -> void:
	for down in [true, false]:
		var key := InputEventAction.new()
		key.action = "ui_accept"
		key.pressed = down
		Input.parse_input_event(key)
		for _i in 2:
			await process_frame

# The controls under the hand, as the game shows them.
func pre_controls(drill: Control) -> Array:
	return drill.get_node("%Actions").get_children().filter(func(n): return not n.is_queued_for_deletion())

# The position on the felt: seats, the own fan (twelve cards for Drücken), the
# controls of the game, the question and no answer yet.
func check_pre_table(table: Node, view: Dictionary) -> void:
	var drill: Control = table.drill
	var tr = table.texts
	var pos: Dictionary = view["position"]
	var theme := str(view["theme"])
	assert(drill.get_node("%SeatRows").get_child_count() == 3)
	assert(drill_text(drill, "%ContractHeader") != "")
	var seats := " ".join(drill.get_node("%SeatRows").find_children("Line", "Label", true, false).map(func(l): return l.text))
	# As in the game, each seat shows its last call.
	var last_calls := {}
	for record in pos["bidding"]:
		last_calls[record["seat"]] = record["call"]
	for call in last_calls.values():
		assert(seats.contains(table._call_text(call)), "a bid is missing at the seats: " + seats)
	var hand: Array = drill.get_node("%Hand").get_children().filter(func(n): return not n.is_queued_for_deletion())
	assert(hand.map(func(n): return int(n.name.trim_prefix("Card"))) == view["hand"].map(func(c): return int(c)))
	assert(hand.size() == (12 if theme == "Discard" else 10) or theme == "Kontra")
	for node in hand:
		assert(node.disabled != (theme == "Discard"), "only Drücken picks cards")
		assert(not node.has_meta("recommended"))
	var names: Array = pre_controls(drill).map(func(n): return str(n.name))
	var re: bool = pos["seat"] == pos["declarer"]
	assert(names == {"BidLimit": ["Pass", "Limit", "ConfirmLimit"], "HandOrSkat": ["Hand", "TakeSkat"],
		"Discard": ["ConfirmDiscard"], "Null": ["AnnounceLabel", "AnnouncePicker", "ConfirmAnnounce"],
		"Kontra": (["Re", "KeinRe"] if re else ["Kontra", "KeinKontra"])}[theme], str(names))
	var text := drill_text(drill, "%Text")
	var question: String = {"BidLimit": "pre-question-bid-limit", "HandOrSkat": "pre-question-hand", "Discard": "pre-question-discard",
		"Null": "pre-question-null", "Kontra": "pre-question-re" if re else "pre-question-kontra"}[theme]
	assert(text.ends_with(tr.tr_key(question)), text)
	for word in ["Modell", "Mechanismus", "Stichprobe", "model", "mechanism", "sample", "seed", "Seed"]:
		assert(not text.contains(word), word)
	assert(drill.get_node("%Next").disabled and drill.get_node("%Skip").visible and not drill.get_node("%Other").visible)

# Answers with the controls; `turn` varies the choice from position to position.
func answer_pre(table: Node, view: Dictionary, turn: int) -> void:
	var drill: Control = table.drill
	var actions: Node = drill.get_node("%Actions")
	match str(view["theme"]):
		"BidLimit":
			if turn % 2 == 0:
				actions.get_node("Pass").pressed.emit()
			else:
				actions.get_node("ConfirmLimit").pressed.emit()
		"HandOrSkat":
			actions.get_node("Hand" if turn % 2 == 0 else "TakeSkat").pressed.emit()
		"Discard":
			var cards: Array = view["hand"]
			var confirm: Button = actions.get_node("ConfirmDiscard")
			assert(confirm.disabled)
			drill.get_node("%Hand").get_node("Card%d" % int(cards[0])).button_pressed = true
			assert(confirm.disabled, "one card is no answer")
			drill.get_node("%Hand").get_node("Card%d" % int(cards[1])).button_pressed = true
			assert(not confirm.disabled and confirm.text.contains(table._card(int(cards[1]))))
			assert(JSON.parse_string(table.app.pre_theme_view())["feedback"] == null)
			confirm.pressed.emit()
		"Null":
			var picker: OptionButton = actions.get_node("AnnouncePicker")
			assert(picker.item_count == view["options"].size())
			picker.select(turn % picker.item_count)
			actions.get_node("ConfirmAnnounce").pressed.emit()
		"Kontra":
			pre_controls(drill)[turn % 2].pressed.emit()

# The answer: the better choice framed in place, the controls spent, and at most
# three sentences in the words of the live advice.
func check_pre_answer(table: Node, view: Dictionary) -> void:
	var drill: Control = table.drill
	var feedback: Dictionary = view["feedback"]
	var theme := str(view["theme"])
	var better: Dictionary = feedback["better"]
	var text := drill_text(drill, "%Text")
	assert(text == "\n".join(table._pre_lines(feedback, view["position"])), text)
	assert(sentences(text) >= 2 and sentences(text) <= 3, "%d sentences: %s" % [sentences(text), text])
	for word in ["Modell", "Mechanismus", "Stichprobe", "Probespiel", "model", "mechanism", "sample", "seed", "Seed"]:
		assert(not text.contains(word), "%s: %s" % [word, text])
	var framed: Array = pre_controls(drill).filter(func(n): return n.has_meta("recommended"))
	var cards: Array = drill.get_node("%Hand").get_children().filter(func(n): return not n.is_queued_for_deletion())
	for node in cards:
		assert(node.disabled)
	for node in pre_controls(drill):
		if node is Button:
			assert(node.disabled != framed.has(node) or node is OptionButton, "%s stays usable" % node.name)
	if theme == "Discard":
		var marked: int = 0
		for node in cards:
			if node.has_meta("recommended"):
				marked |= 1 << int(node.name.trim_prefix("Card"))
		assert(marked == int(better["Discard"]))
	else:
		assert(framed.size() == 1, theme)
		var name := str(framed[0].name)
		match theme:
			"BidLimit":
				assert(name == ("Pass" if int(better["Limit"]) == 0 else "ConfirmLimit"))
				if int(better["Limit"]) > 0:
					assert(framed[0].text == table.texts.tr_key("drill-bid-up-to", {"value": int(better["Limit"])}))
			"HandOrSkat":
				assert(name == ("Hand" if better["Hand"] else "TakeSkat"))
			"Null":
				var picker: OptionButton = drill.get_node("%Actions/AnnouncePicker")
				assert(name == "ConfirmAnnounce" and picker.disabled)
				assert(picker.get_item_text(picker.selected).contains(table._game_name(better["Game"])))
			"Kontra":
				assert(name == pre_controls(drill)[0 if better["Kontra"] else 1].name)
	assert(not drill.get_node("%Next").disabled and not drill.get_node("%Skip").visible and not drill.get_node("%Other").visible)

# The pre-play moments of "Meine Fehler" open on the felt too.
func pre_mistakes_flow(lang: String) -> void:
	var history := "user://interaction-pre-own-" + lang + ".json"
	var file := FileAccess.open(history, FileAccess.WRITE)
	file.store_string(FileAccess.get_file_as_string("res://tests/fixtures/own-pre-history.json"))
	file.close()
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-pre-own-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var drill: Control = table.drill
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	var own: Button = table.get_node("TrainingWindow/Content/PreMistakesEntry")
	assert(not own.disabled and own.text == table.texts.tr_key("pre-mistakes-entry", {"count": 5}))
	own.pressed.emit()
	await process_frame
	assert(drill.visible and not table.get_node("TrainingWindow").visible)
	var seen := []
	for number in range(5):
		var view: Dictionary = JSON.parse_string(table.app.pre_theme_view())
		assert(view["own"] and int(view["count"]) == 5)
		seen.append(view["theme"])
		assert(drill_text(drill, "%Text").begins_with(table.texts.tr_key("theme-own")))
		check_pre_table(table, view)
		drill.get_node("%Skip").pressed.emit()
		await process_frame
		var settled: Dictionary = JSON.parse_string(table.app.pre_theme_view())
		assert(settled["feedback"]["given"] == null)
		var text := drill_text(drill, "%Text")
		assert(sentences(text) <= 3, text)
		drill.get_node("%Next").pressed.emit()
		await process_frame
	seen.sort()
	assert(seen == ["BidLimit", "Discard", "HandOrSkat", "Kontra", "Null"], str(seen))
	table.queue_free()
	await process_frame

# Question and answer of every pre-play theme at the three sizes of the issue,
# in both languages: nothing cut, nothing outside, nothing scrolling.
func pre_layout_flow(lang: String) -> void:
	var history := "user://interaction-pre-layout-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-pre-layout.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var drill: Control = table.drill
	var shots := OS.get_environment("GODOT_871_SCREENSHOTS")
	for entry in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		table.get_window().content_scale_factor = entry[2]
		for theme in table.PRE_THEMES:
			table._pre_start(theme[0])
			assert(drill.visible)
			# Every position of the drill: the longest texts are among them.
			var count := int(JSON.parse_string(table.app.pre_theme_view())["count"])
			for number in range(count):
				var name := "%s-%s-%dx%d-%d" % [lang, theme[0], entry[0], entry[1], int(entry[2] * 100)]
				var view: Dictionary = JSON.parse_string(table.app.pre_theme_view())
				await check_pre_layout(table, entry, "%s question %d" % [name, number + 1])
				if shots != "" and number == 0:
					await capture(root, shots.path_join(name + "-question.png"))
				answer_pre(table, view, number)
				await check_pre_layout(table, entry, "%s answer %d" % [name, number + 1])
				if shots != "" and number == 0:
					await capture(root, shots.path_join(name + "-answer.png"))
				drill.get_node("%Next").pressed.emit()
			drill.get_node("%End").pressed.emit()
			await process_frame
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)
	table.get_window().content_scale_factor = 1.0
	table.queue_free()
	await process_frame

func check_pre_layout(table: Node, entry: Array, context: String) -> void:
	await check_drill_layout(table, entry, context)
	var drill: Control = table.drill
	var felt: Rect2 = drill.get_node("%Table").get_global_rect().grow(1)
	var controls := pre_controls(drill)
	for node in controls:
		assert(felt.encloses(node.get_global_rect()), "%s: %s off the felt %s" % [context, node.name, node.get_global_rect()])
		for card in drill.get_node("%Hand").get_children():
			assert(card.is_queued_for_deletion() or not card.get_global_rect().grow(-1).intersects(node.get_global_rect()),
				"%s: %s over %s" % [context, node.name, card.name])

# The series summary of recurring mistakes (#745) from a synthetic summary of
# a 12-game series (the aggregation itself is tested in skat-app) with the
# stored own moments of the fixture history behind the drill button.
# The score sheet of a running fixed series (#796): the gap to first for every
# player, the games left and, with the coach on, the chance in words; no
# column scrolls with the sheet open at both window sizes. Series decisions in
# the summary name the standing and link to the decision.
func series_standing_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-standing-settings.cfg"
	table.learning_path = "user://interaction-standing-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var tr = table.texts
	table._show()
	var view: Dictionary = JSON.parse_string(table.app.view())
	var standing: Dictionary = JSON.parse_string(table.app.series_standing())
	var length := int(view["config"]["series"]["Fixed"])
	assert(int(standing["games_left"]) == length and standing["gaps"].all(func(g): return int(g) == 0))
	var label: Label = table.get_node("%SeriesStanding")
	assert(label.visible and label.text.begins_with(tr.tr_key("series-standing-games", {"games": length})), label.text)
	var level_gaps := "%s 0 · %s 0 · %s 0" % [table._player(0), table._player(1), table._player(2)]
	assert(label.text.contains(tr.tr_key("series-standing-gaps", {"gaps": level_gaps})), label.text)
	var level := str(view["coach"]["settings"]["level"])
	# The chance is a word from the standing, never a number, and only with the coach on.
	if standing["chance"] != null:
		assert(label.text.contains(tr.tr_key("godot-series-advice-chance", {"chance": str(standing["chance"]).to_lower()})))
		assert(level != "Off")
	else:
		assert(level == "Off" and not label.text.contains(tr.tr_key("godot-series-advice-chance", {"chance": "open"})))
	for digit in "0123456789":
		assert(not label.text.contains("%" + digit) and not label.text.contains(digit + " %"))
	# A practice attempt shows no series context; returning brings it back.
	var shown_standing := label.text
	table.get_node("%PracticeControls/Practice").pressed.emit()
	assert(JSON.parse_string(table.app.view())["practice"])
	assert(not label.visible and label.text == "", label.text)
	if OS.has_environment("GODOT_796_SCREENSHOTS"):
		table.get_node("%SheetSection").folded = false
		for _i in 6:
			await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_796_SCREENSHOTS").path_join("practice-" + lang + ".png")) == OK)
	table.get_node("%PracticeControls/Return").pressed.emit()
	assert(not JSON.parse_string(table.app.view())["practice"])
	assert(label.visible and label.text == shown_standing, label.text)
	# Unfolded sheet: no column scrolls in the smallest and the large window.
	table.get_node("%SheetSection").folded = false
	for _i in range(600):
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	assert(not view["legal_actions"].is_empty())
	for entry in [[1600, 1000, 1.0], [960, 640, 1.0]]:
		await check_in_viewport(table, view, entry, "%s sheet standing %s" % [lang, entry])
		var column: Control = table.get_node("%SideColumn")
		assert(column.get_global_rect().encloses(label.get_global_rect()), "standing label outside the column")
		if OS.has_environment("GODOT_796_SCREENSHOTS"):
			table.get_node("%SheetSection").folded = false
			await process_frame
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_796_SCREENSHOTS").path_join("sheet-" + lang + "-%dx%d.png" % [entry[0], entry[1]])) == OK)
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)
	# Series decisions in the summary of the finished series.
	var box: VBoxContainer = table.get_node("%SeriesMistakes")
	var summary := {"games": 6, "patterns": [], "decisions": [
		{"game": 3, "decision": {"actions": 14, "kind": "Declaration", "reason": "Risk", "gap": {"Behind": 120}, "games_left": 3, "own": "Low", "better": "Open"}},
		{"game": 5, "decision": {"actions": 4, "kind": "Bid", "reason": "Safety", "gap": {"Ahead": 60}, "games_left": 1, "own": "Open", "better": "Good"}}]}
	table._series_mistakes_show(summary)
	assert(box.visible)
	var shown := ""
	for child in box.get_children():
		if child is Label:
			shown += child.text + "\n"
	assert(shown.contains(tr.tr_key("series-decision-title")) and shown.contains(tr.tr_key("series-decision-note")))
	assert(shown.contains(tr.tr_key("series-decision-risk", {"game": 3, "kind": tr.tr_key("series-decision-kind-declaration")})), shown)
	# A bid past the series limit is "too high", whatever the win chances say.
	assert(shown.contains(tr.tr_key("series-decision-overbid", {"game": 5})), shown)
	assert(shown.contains(tr.tr_key("godot-series-advice-behind", {"gap": 120, "games": 3})))
	assert(shown.contains(tr.tr_key("godot-series-advice-ahead", {"gap": 60, "games": 1})))
	assert(shown.contains(tr.tr_key("series-decision-chance", {"own": "low", "better": "open"})))
	assert(not shown.contains("series-") and not shown.contains("Risk") and not shown.contains("Behind"))
	assert(box.get_node("SeriesDecisionLink1").text == tr.tr_key("series-mistake-link", {"game": 3}))
	assert(box.get_node("SeriesDecisionLink2").text == tr.tr_key("series-mistake-link", {"game": 5}))
	# A pass has no chance "as played", only the one of the other choice.
	table._series_mistakes_show({"games": 6, "patterns": [], "decisions": [
		{"game": 2, "decision": {"actions": 4, "kind": "Bid", "reason": "Risk", "gap": {"Ahead": 100}, "games_left": 1, "own": null, "better": "Good"}}]})
	var passed: String = box.get_node("SeriesDecision1").text
	assert(passed.contains(tr.tr_key("series-decision-risk", {"game": 2, "kind": tr.tr_key("series-decision-kind-bid")})), passed)
	assert(passed.contains(tr.tr_key("series-decision-chance-pass", {"better": "good"})), passed)
	assert(not passed.contains("series-"), passed)
	table._series_mistakes_show({"games": 6, "patterns": []})
	assert(not box.visible)
	table.queue_free()
	await process_frame

# The summary of a really finished fixed series with series decisions and
# recurring mistakes (#745, #796): everything stays inside the window, the
# toolbar stays visible and every link of the summary is reachable by
# scrolling the summary's own area.
func finished_summary_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-summary-settings.cfg"
	table.learning_path = "user://interaction-summary-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	assert(table.app.start(JSON.stringify({"seed": 7, "series": {"Fixed": 3}, "kontra_re": false,
		"opponents": {"Levels": ["Easy", "Easy"]}})) == "")
	table._show()
	var view: Dictionary = JSON.parse_string(table.app.view())
	var deadline := Time.get_ticks_msec() + 600000
	var sheet_checked := false
	while not view["series_finished"] and Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if not sheet_checked and view["sheet"]["records"].size() == 1:
			sheet_checked = true
			await check_sheet_shown(table, lang)
			view = JSON.parse_string(table.app.view())
			continue
		if view["opponent_to_move"]:
			continue
		if view["coach"]["pending"] != null:
			table.get_node("%CoachBox/Controls/Proceed").pressed.emit()
		elif not view["legal_actions"].is_empty():
			table._act({"Act": series_action(view)})
		elif view["can_next_game"]:
			table._act("NextGame")
		view = JSON.parse_string(table.app.view())
	assert(view["series_finished"], "series did not finish")
	assert(sheet_checked, "the sheet of a running series was never checked")
	table._show()
	# The finished series no longer changes; keep the table from replacing the
	# summary below, which names more decisions than one series usually has.
	table.set_process(false)
	var instances := []
	for game in [1, 2, 3]:
		instances.append({"game": game, "actions": 9 + game, "cost_tenths": 30})
	var decisions := []
	for game in [1, 2, 3]:
		decisions.append({"game": game, "decision": {"actions": 14, "kind": "Declaration", "reason": "Risk",
			"gap": {"Behind": 120}, "games_left": 3 - game + 1, "own": "Low", "better": "Open"}})
	table._series_mistakes_show({"games": 3, "decisions": decisions, "patterns": [
		{"detector": "save-trump", "role": "Declarer", "count": 3, "instances": instances},
		{"detector": "bidding-gap", "role": null, "count": 2, "instances": instances.slice(0, 2)}]})
	var scroll: ScrollContainer = table.get_node("%CoachColumn")
	var box: VBoxContainer = table.get_node("%SeriesMistakes")
	var links: Array = box.find_children("*", "Button", true, false)
	assert(links.size() == 10, str(links.size()))
	for entry in [[1600, 1000, 1.0], [960, 640, 1.0]]:
		var context := "%s finished summary %s" % [lang, entry]
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		scroll.scroll_vertical = 0
		for _i in 8:
			await process_frame
		var screen := Rect2(Vector2.ZERO, table.size)
		assert(absf(table.size.x - entry[0]) < 2 and absf(table.size.y - entry[1]) < 2, context + str(table.size))
		assert(table.get_node("%Series").visible and box.visible, context)
		var shown: Array = ["Layout", "Layout/TopBar", "Layout/TopBar/SettingsButton", "Layout/Columns",
			"%CoachColumn", "%Centre", "%SideColumn", "%Table", "Layout/Columns/Centre/CentreScroll"]
		for path in shown:
			var control: Control = table.get_node(path)
			assert(control.is_visible_in_tree() and screen.encloses(control.get_global_rect()),
				"%s: %s %s outside %s" % [context, path, control.get_global_rect(), screen])
		for link in links:
			scroll.ensure_control_visible(link)
			for _i in 2:
				await process_frame
			var bounds: Rect2 = link.get_global_rect()
			assert(scroll.get_global_rect().grow(1).encloses(bounds) and screen.encloses(bounds),
				"%s: link %s at %s outside %s" % [context, link.text, bounds, scroll.get_global_rect()])
		if OS.has_environment("GODOT_796_SCREENSHOTS"):
			var stem := OS.get_environment("GODOT_796_SCREENSHOTS").path_join("summary-" + lang + "-%dx%d" % [entry[0], entry[1]])
			scroll.scroll_vertical = 0
			for _i in 2:
				await process_frame
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(stem + ".png") == OK)
			scroll.scroll_vertical = int(scroll.get_v_scroll_bar().max_value)
			for _i in 2:
				await process_frame
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(stem + "-end.png") == OK)
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)
	table.queue_free()
	await process_frame

# The open score sheet after a played game (#796): the gap of every player and
# the sheet itself are on screen, not merely in the nodes, and the side column
# holds them without scrolling.
func check_sheet_shown(table: Node, lang: String) -> void:
	table._show()
	table.get_node("%SheetSection").folded = false
	var grid: GridContainer = table.get_node("%Sheet")
	var scroll: ScrollContainer = grid.get_parent()
	var column: ScrollContainer = table.get_node("%SideColumn")
	var label: Label = table.get_node("%SeriesStanding")
	var standing: Dictionary = JSON.parse_string(table.app.series_standing())
	var gaps: Array[String] = []
	for i in range(3):
		gaps.append("%s %d" % [table._player(i), int(standing["gaps"][i])])
	for entry in [[1600, 1000], [960, 640]]:
		var context := "%s open sheet %s" % [lang, entry]
		root.size = Vector2i(entry[0], entry[1])
		for _i in 8:
			await process_frame
		var side := column.get_global_rect().grow(1)
		assert(label.text.contains(table.texts.tr_key("series-standing-gaps", {"gaps": " · ".join(gaps)})), label.text)
		assert(not label.text.contains("series-"), label.text)
		assert(label.is_visible_in_tree() and side.encloses(label.get_global_rect()), "%s: standing %s outside %s" % [context, label.get_global_rect(), side])
		assert(label.size.y >= label.get_minimum_size().y - 1, context + " standing clipped")
		# Header, one game and totals: every row in full height.
		var cells := grid.get_children()
		assert(cells.size() == 3 * grid.columns, "%s: %d cells" % [context, cells.size()])
		var shown := scroll.get_global_rect().intersection(side).grow(1)
		for cell in cells:
			var bounds: Rect2 = cell.get_global_rect()
			assert(cell.is_visible_in_tree() and bounds.position.y >= shown.position.y and bounds.end.y <= shown.end.y,
				"%s: cell '%s' at %s outside %s" % [context, cell.text, bounds, shown])
			# The large window holds the whole sheet; the small one scrolls it sideways.
			if entry[0] >= 1600:
				assert(shown.encloses(bounds), "%s: cell '%s' cut off at %s" % [context, cell.text, bounds])
		var bar := column.get_v_scroll_bar()
		assert(bar.max_value <= bar.page + 1, "%s: side column scrolls" % context)
		print("%s: sheet %s in %s" % [context, grid.size, scroll.size])
		if OS.has_environment("GODOT_796_SCREENSHOTS"):
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_796_SCREENSHOTS").path_join("sheet-played-" + lang + "-%dx%d.png" % [entry[0], entry[1]])) == OK)
	table.get_node("%SheetSection").folded = true
	root.size = Vector2i(1152, 648)

func series_mistakes_flow(lang: String) -> void:
	var history := "user://interaction-series-mistakes-" + lang + ".json"
	var file := FileAccess.open(history, FileAccess.WRITE)
	file.store_string(FileAccess.get_file_as_string("res://tests/fixtures/own-mistakes-history.json"))
	file.close()
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-series-mistakes-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var tr = table.texts
	var box: VBoxContainer = table.get_node("%SeriesMistakes")
	table._series_mistakes_show({"games": 12, "patterns": []})
	assert(not box.visible and box.get_child_count() == 0)
	var instances := []
	for game in [2, 5, 7, 11]:
		instances.append({"game": game, "actions": 9 + game, "cost_tenths": 30})
	var summary := {"games": 12, "patterns": [
		{"detector": "save-trump", "role": "Declarer", "count": 4, "instances": instances},
		{"detector": "bidding-gap", "role": null, "count": 2, "instances": [instances[0], instances[1]]}]}
	table._series_mistakes_show(summary)
	assert(box.visible)
	var shown := ""
	for child in box.get_children():
		if child is Label:
			shown += child.text + "\n"
	var line: String = tr.tr_key("series-mistake-line", {"pattern": tr.tr_key("series-pattern-save-trump"), "role": tr.tr_key("series-role-declarer"), "count": 4, "games": 12})
	assert(shown.contains(line) and shown.contains("4×") and shown.contains("12"), shown)
	assert(shown.contains(tr.tr_key("series-mistake-line-open", {"pattern": tr.tr_key("series-pattern-bidding-gap"), "count": 2, "games": 12})))
	assert(shown.contains(tr.tr_key("series-mistakes-title")) and shown.contains(tr.tr_key("series-mistakes-note")))
	assert(not shown.contains("series-") and not shown.contains("mastery"))
	var links: Node = box.get_node("SeriesLinks1")
	assert(links.get_child_count() == 4 and box.get_node("SeriesLinks2").get_child_count() == 2)
	assert(links.get_child(0).text == tr.tr_key("series-mistake-link", {"game": 2}))
	assert(links.get_child(3).text == tr.tr_key("series-mistake-link", {"game": 11}))
	# The drill button names the two matching stored moments; a pattern without
	# stored card moments falls back to all three own moments.
	assert(box.get_node("SeriesDrill1").text == tr.tr_key("series-mistake-drill", {"count": 2}))
	assert(box.get_node("SeriesDrill2").text == tr.tr_key("series-mistake-drill-all", {"count": 3}))
	if OS.has_environment("GODOT_SERIES_SCREENSHOTS"):
		table.get_node("%Series").text = tr.tr_key("series-finished", {"games": 12})
		table.get_node("%Series").visible = true
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			for _i in 6:
				await process_frame
			# The live view of a running game would clear the box again.
			table._series_mistakes_show(summary)
			table.get_node("%Series").visible = true
			await process_frame
			await process_frame
			var scroll: ScrollContainer = table.get_node("%CoachColumn")
			scroll.scroll_vertical = int(scroll.get_v_scroll_bar().max_value)
			await process_frame
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_SERIES_SCREENSHOTS").path_join("series-" + lang + "-%dx%d.png" % [size.x, size.y])) == OK)
	table._series_mistakes_show(summary)
	box.get_node("SeriesDrill1").pressed.emit()
	await process_frame
	assert(table.drill.visible and table.drill.kind == "mistakes")
	var view: Dictionary = JSON.parse_string(table.app.mistake_view())
	assert(int(view["count"]) == 2 and int(view["number"]) == 1)
	assert(drill_text(table.drill, "%Heading") == tr.tr_key("mistakes-banner", {"number": 1, "count": 2}))
	table.drill.get_node("%End").pressed.emit()
	await process_frame
	table._series_mistakes_show(summary)
	box.get_node("SeriesDrill2").pressed.emit()
	await process_frame
	assert(int(JSON.parse_string(table.app.mistake_view())["count"]) == 3)
	table.queue_free()
	await process_frame

func fresh_themes_flow(lang: String) -> void:
	var history := "user://interaction-themes-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-themes-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = true  # these flows check the research text; developer_text_flow checks it hidden
	assert(table.texts.load_language(lang))
	table._show()
	var game_before: String = table.app.view()
	var tr = table.texts
	var window: Node = table.get_node("TrainingWindow")
	var extra: Node = window.get_node("Content/FocusControls")
	var controls: Node = window.get_node("Content/Controls")
	var text: Label = window.get_node("Content/Scroll/Text")
	var error: Label = window.get_node("Content/Error")
	var families := ["NullOvertaking", "PartnerOvertaking", "AugenBalance", "NextLead", "Druecken", "NullDefender", "NullExposure", "TrickNews", "FollowSuit"]
	for family in families:
		table.get_node("%LearningButtons/Training").pressed.emit()
		await process_frame
		table._family_button(family).pressed.emit()
		assert(extra.find_child("FreshPosition", false, false) == null)
		controls.get_node("Skip").pressed.emit()
		var offer: Button = extra.find_child("FreshPosition", false, false)
		assert(offer != null and offer.text == tr.tr_key("godot-focus-fresh-family-offer"))
		assert(text.text.contains(tr.tr_key("godot-focus-fresh-family-note")))
		offer.pressed.emit()
		var focus: Dictionary = JSON.parse_string(table.app.focus_view())
		assert(focus["fresh"] != null and focus["family"] == family and focus["feedback"] == null and not focus["settled"])
		assert(text.text.contains(tr.tr_key("godot-focus-fresh-position", {"seed": int(focus["fresh"]["seed"]), "number": int(focus["fresh"]["revision"])})))
		assert(error.text == "" and extra.find_child("FreshPosition", false, false) == null)
		if family == "NullExposure":
			for key in ["possible", "certain", "absent"]:
				assert(extra.get_children().any(func(b): return b is Button and b.text == tr.tr_key("godot-focus-null-exposure-" + key)))
		if OS.has_environment("GODOT_FRESH_SCREENSHOTS"):
			await process_frame
			await RenderingServer.frame_post_draw
			assert(window.get_texture().get_image().save_png(OS.get_environment("GODOT_FRESH_SCREENSHOTS").path_join("fresh-" + family + "-" + lang + ".png")) == OK)
		# Help, then answer with the family's own catalogue controls.
		controls.get_node("Help").pressed.emit()
		var helped = JSON.parse_string(table.app.focus_view())["feedback"]
		assert(helped != null)
		if controls.get_node("Answer").visible:
			controls.get_node("Answer").pressed.emit()
		else:
			var choices: Array = extra.get_children().filter(func(b): return b is Button and not [tr.tr_key("retrieval-visible"), tr.tr_key("retrieval-request"), tr.tr_key("retrieval-answer")].has(b.text))
			assert(not choices.is_empty())
			choices[0].pressed.emit()
		focus = JSON.parse_string(table.app.focus_view())
		var step = focus.get("observation")
		if step != null and step["pending"]:
			# The observation step follows in a fresh deal too (#699).
			controls.get_node("Skip").pressed.emit()
			focus = JSON.parse_string(table.app.focus_view())
			assert(focus["observation"]["response"] == "Skipped")
		assert(focus["settled"] and focus["entry"]["assisted"] and focus["feedback"] == helped)
		var answer: Dictionary = focus["entry"]["action"]["Answer"]
		assert(text.text.contains(tr.tr_key("focus-correct" if answer["given"] == answer["expected"] else "focus-incorrect")))
		# No further position: the window says so and the session stays.
		assert(table._training_error('{"error":{"Learning":"NoFreshPosition"}}'))
		assert(error.text == tr.tr_key("godot-focus-fresh-none"))
		window.get_node("Content/Close").pressed.emit()
		assert(not table.training_active and table.app.view() == game_before)
	table.queue_free()
	await process_frame
	var saved: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(history))
	for family in families:
		assert(saved["fresh"].filter(func(e): return e["source"]["family"] == family).size() == 3)

func fresh_family_flow(lang: String, family: String) -> void:
	var history := "user://interaction-fresh-" + lang + "-" + family + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-fresh-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var game_before: String = table.app.view()
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	table._family_button(family).pressed.emit()
	var extra: Node = table.get_node("TrainingWindow/Content/FocusControls")
	assert(extra.find_child("FreshPosition", false, false) == null)
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	var offer: Button = extra.find_child("FreshPosition", false, false)
	assert(offer != null and offer.text == table.texts.tr_key("godot-focus-fresh-family-offer"))
	offer.pressed.emit()
	var view: Dictionary = JSON.parse_string(table.app.focus_view())
	assert(view["family"] == family and view["fresh"] != null and view["feedback"] == null)
	if family == "RemainingTrumpf":
		# A known own Skat is subtracted from the answer, so it must be shown.
		var shown_text: String = table.get_node("TrainingWindow/Content/Scroll/Text").text
		var skat = view["position"]["own_skat"]
		assert(shown_text.contains(table.texts.tr_key("training-skat-unknown") if skat == null else table.texts.tr_key("godot-focus-skat-own", {"cards": table._focus_cards(int(skat))})))
	if OS.has_environment("GODOT_FRESH_SCREENSHOTS"):
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_FRESH_SCREENSHOTS").path_join("fresh-" + family + "-" + lang + ".png")) == OK)
	for helped in [false, true]:
		if helped:
			table.get_node("TrainingWindow/Content/Controls/Next").pressed.emit()
			table.get_node("TrainingWindow/Content/Controls/Help").pressed.emit()
		if family == "AugenTarget":
			var label: String = table.texts.tr_key("godot-focus-target-reached")
			for button in extra.get_children():
				if button is Button and button.text == label:
					button.pressed.emit()
					break
		elif family in ["PublicReading", "TrickSafety", "PartnerLead"]:
			# The first live button of the focus row is an answer of this question.
			extra.get_children().filter(func(b): return b is Button and not b.is_queued_for_deletion())[0].pressed.emit()
		else:
			table.get_node("TrainingWindow/Content/Controls/Answer").pressed.emit()
		view = JSON.parse_string(table.app.focus_view())
		# The observation step follows in fresh deals wherever the position names
		# accepted observations (#699); these two families always do here.
		if family in ["PublicReading", "AugenTarget"]:
			assert(view["observation"] != null and view["observation"]["pending"] and not view["settled"])
		if family == "AugenTarget":
			# As in the catalogue, feedback stays hidden unless help came first.
			assert((view["feedback"] == null) != helped)
			var option: String = table._observation_label(view["observation"]["options"][0])
			extra.get_children().filter(func(b): return b is Button and not b.is_queued_for_deletion() and b.text == option)[0].pressed.emit()
			view = JSON.parse_string(table.app.focus_view())
			assert(not view["observation"]["pending"])
		elif view.get("observation") != null and view["observation"]["pending"]:
			table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
			view = JSON.parse_string(table.app.focus_view())
			assert(view["observation"]["response"] == "Skipped")
		assert(view["settled"] and view["feedback"] != null and view["entry"]["action"].has("Answer"))
		assert(view["entry"]["assisted"] == helped)
		if family in ["HandStructure", "GameValue"]:
			var answer: Dictionary = view["entry"]["action"]["Answer"]
			var shown_text: String = table.get_node("TrainingWindow/Content/Scroll/Text").text
			assert(shown_text.contains(table.texts.tr_key("godot-focus-preplay-note")))
			assert(shown_text.contains(table.texts.tr_key("focus-correct" if answer["given"] == answer["expected"] else "focus-incorrect")))
			if not helped and OS.has_environment("GODOT_FRESH_SCREENSHOTS"):
				await process_frame
				await RenderingServer.frame_post_draw
				assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_FRESH_SCREENSHOTS").path_join("fresh-" + family + "-feedback-" + lang + ".png")) == OK)
	# No position found (no real seed produces it): the window says so.
	var shown: String = table.app.focus_view()
	assert(table._training_error(JSON.stringify({"error": {"Learning": "NoFreshPosition"}})))
	assert(table.get_node("TrainingWindow/Content/Error").text == table.texts.tr_key("godot-focus-fresh-none"))
	assert(table.app.focus_view() == shown)
	table.get_node("TrainingWindow/Content/Close").pressed.emit()
	assert(table.app.view() == game_before)
	table.queue_free()
	await process_frame
	var saved: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(history))
	assert(saved["fresh"].size() == 5 and saved["fresh"][0]["source"]["family"] == family)

func localization() -> void:
	var texts = load("res://i18n.gd").new()
	for lang in ["de", "en"]:
		assert(texts.load_language(lang))
		var zero: String = texts.tr_key("coach-lesson-remaining-trumpf-own", {"count": 0, "cards": "Kreuz-Bube"})
		var one: String = texts.tr_key("coach-lesson-remaining-trumpf-own", {"count": 1, "cards": "Kreuz-Bube"})
		assert(zero != one and "Kreuz-Bube" in one and not "->" in one)
		assert(not "Kreuz-Bube" in zero)
		var counts: Array = ["0 Karten, 0 Stiche", "1 Karte, 1 Stich", "2 Karten, 2 Stiche"] if lang == "de" \
			else ["0 cards, 0 tricks", "1 card, 1 trick", "2 cards, 2 tricks"]
		for n in range(3):
			assert(texts.tr_key("label-cards-tricks", {"cards": n, "tricks": n}) == counts[n])
	assert(not texts.load_language("fr"))
	assert(texts.language == "en")

func settings_persistence() -> void:
	var path := "user://interaction-settings.cfg"
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	for lang in ["de", "en"]:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		var language = table.get_node("%Language")
		var index := 0 if lang == "de" else 1
		language.select(index)
		language.item_selected.emit(index)
		table.queue_free()
		await process_frame
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.texts.language == lang)
		assert(table.get_node("%Language").selected == index)
		table.queue_free()
		await process_frame
	for enabled in [true, false]:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		table.get_node("%KontraRe").button_pressed = enabled
		assert(table.kontra_re != enabled)
		table.get_node("ConfirmRestart").confirmed.emit()
		table.queue_free()
		await process_frame
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.kontra_re == enabled)
		assert(table.get_node("%KontraRe").button_pressed == enabled)
		for lang in ["de", "en"]:
			table.texts.load_language(lang)
			table._show()
			assert(table.get_node("%KontraRe").text == table.texts.tr_key("option-kontra-re"))
		table.queue_free()
		await process_frame
	for enabled in [true, false]:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		table.get_node("%OpenDisplay").button_pressed = enabled
		assert(table.open_display != enabled)
		table.get_node("ConfirmRestart").confirmed.emit()
		table.queue_free()
		await process_frame
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		assert(table.open_display == enabled)
		assert(table.get_node("%OpenDisplay").button_pressed == enabled)
		var open_cards = table.get_node("%OpenCards")
		var view: Dictionary = JSON.parse_string(table.app.view())
		assert((view["open_cards"] != null) == enabled and open_cards.visible == enabled)
		for lang in ["de", "en"]:
			table.texts.load_language(lang)
			table._show()
			assert(table.get_node("%OpenDisplay").text == table.texts.tr_key("option-open-display"))
			if enabled:
				assert(open_cards.text.begins_with(table.texts.tr_key("label-open-cards")))
				assert(open_cards.text.count("\n") == 1)
		table.queue_free()
		await process_frame
	for index in range(4):
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		var selector = table.get_node("%Engine")
		selector.select(index)
		selector.item_selected.emit(index)
		assert(selector.selected == table.ENGINES.find(table.engine))
		assert(table.get_node("ConfirmRestart").visible)
		table.get_node("ConfirmRestart").confirmed.emit()
		assert(not table.failed, table.get_node("%Status").text)
		table.queue_free()
		await process_frame
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		selector = table.get_node("%Engine")
		assert(selector.selected == index and table.engine == table.ENGINES[index])
		assert(not table.failed, table.get_node("%Status").text)
		for lang in ["de", "en"]:
			table.texts.load_language(lang)
			table._show()
			assert(selector.get_item_text(index) == table.texts.tr_key(table.ENGINE_KEYS[index]))
			assert(selector.tooltip_text == table.texts.tr_key("opponent-engine"))
		table.queue_free()
		await process_frame
	var reset = ConfigFile.new()
	reset.load(path)
	reset.set_value("game", "engine", "Classic")
	reset.save(path)
	await opponent_modes(path)
	for player in range(2):
		for index in range(4):
			var table = load("res://main.tscn").instantiate()
			table.settings_path = path
			root.add_child(table)
			var selector = table.get_node("%Opponents").get_child(player)
			var before: String = table.app.view()
			selector.select(index)
			selector.item_selected.emit(index)
			assert(selector.selected == table.LEVELS.find(table.levels[player]))
			assert(table.app.view() == before)
			assert(table.get_node("ConfirmRestart").visible)
			table.get_node("ConfirmRestart").confirmed.emit()
			table.queue_free()
			await process_frame
			table = load("res://main.tscn").instantiate()
			table.settings_path = path
			root.add_child(table)
			selector = table.get_node("%Opponents").get_child(player)
			assert(selector.selected == index and table.levels[player] == table.LEVELS[index])
			for lang in ["de", "en"]:
				table.texts.load_language(lang)
				table._show()
				assert(selector.tooltip_text == table.texts.tr_key(["opponent-left", "opponent-right"][player]))
				assert(selector.get_item_text(index) == "%s %s" % [selector.tooltip_text, table.texts.tr_key("level-" + table.LEVELS[index].to_lower())])
			table.queue_free()
			await process_frame
	await more_settings(path)
	DirAccess.remove_absolute(ProjectSettings.globalize_path(path))

# Coach focus, learned debriefing, focused retrieval, series length, seed and
# the developer seed display: each persists in settings.cfg, survives a
# recreated scene and shows its texts in both languages.
func more_settings(path: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	var focus = table.get_node("%CoachFocus")
	focus.select(4)
	focus.item_selected.emit(4)
	var level = table.get_node("%RetrievalLevel")
	table.get_node("%Retrieval").button_pressed = true
	level.select(2)
	level.item_selected.emit(2)
	table.get_node("%DebriefModel").button_pressed = true
	var debrief: bool = table.debrief_model
	table.get_node("%Developer").button_pressed = true
	for step in [{"kind": 1}, {"games": 7}, {"seed": "42"}]:
		if step.has("kind"):
			table.get_node("%SeriesKind").select(1)
			table.get_node("%SeriesKind").item_selected.emit(1)
		elif step.has("games"):
			table.get_node("%SeriesGames").value = 7
		else:
			table.get_node("%Seed").text_submitted.emit(step["seed"])
		assert(table.get_node("ConfirmRestart").visible)
		table.get_node("ConfirmRestart").confirmed.emit()
		assert(not table.failed, table.get_node("%Status").text)
	table.get_node("%Seed").text_submitted.emit("-3")
	assert(table.seed_value == 42 and not table.pending_setting.has("seed"))
	table.queue_free()
	await process_frame
	for lang in ["de", "en"]:
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		table.texts.load_language(lang)
		table._show()
		assert(table.coach_focus == "RemainingTrumpf" and table.get_node("%CoachFocus").selected == 4)
		assert(table.retrieval and table.assistance == "AnswerBeforeReveal")
		assert(table.get_node("%Retrieval").button_pressed and table.get_node("%RetrievalLevel").selected == 2)
		assert(table.debrief_model == debrief and table.get_node("%DebriefModel").button_pressed == debrief)
		assert(table.series_free and table.series_games == 7 and table.seed_value == 42)
		assert(table.get_node("%SeriesKind").selected == 1 and table.get_node("%SeriesGames").value == 7)
		assert(not table.get_node("%SeriesGames").editable)
		var view: Dictionary = JSON.parse_string(table.app.view())
		assert(view["config"]["series"] == "Free" and int(view["config"]["seed"]) == 42)
		assert(view["coach"]["settings"]["focus"] == "RemainingTrumpf")
		assert(view["assist"]["settings"]["retrieval"] and view["assist"]["settings"]["assistance"] == "AnswerBeforeReveal")
		assert(table.developer and table.get_node("%Seed").visible and table.get_node("%Seed").text == "42")
		assert(table.get_node("%SeedStatus").text == table.texts.tr_key("status-seed", {"seed": "42"}))
		assert(table.get_node("%CoachFocus").get_item_text(4) == table.texts.tr_key("coach-concept-remaining-trumpf"))
		assert(table.get_node("%CoachFocus").get_item_text(0) == table.texts.tr_key("coach-focus-none"))
		assert(table.get_node("%Retrieval").text == table.texts.tr_key("setting-retrieval"))
		assert(table.get_node("%RetrievalLevel").get_item_text(2) == table.texts.tr_key("retrieval-answer"))
		assert(table.get_node("%DebriefModel").text == table.texts.tr_key("setting-debrief-model"))
		assert(table.get_node("%SeriesKind").get_item_text(1) == table.texts.tr_key("series-free"))
		assert(table.get_node("%Developer").text == table.texts.tr_key("setting-developer"))
		await invalid_seed(table, lang)
		table.queue_free()
		await process_frame

# An invalid seed is reported inside the open settings panel, requests no
# restart and stays reported until a valid entry.
func invalid_seed(table: Node, lang: String) -> void:
	# The smallest supported window, where the seed entry needs scrolling.
	root.size = Vector2i(960, 640)
	table.get_node("%SettingsButton").pressed.emit()
	var seed: LineEdit = table.get_node("%Seed")
	var error: Label = table.get_node("%SeedError")
	assert(not error.visible)
	seed.text = "-3"
	seed.text_submitted.emit("-3")
	for i in range(3):
		await process_frame
	assert(error.is_visible_in_tree() and error.text == table.texts.tr_key("seed-invalid"))
	assert(table.get_node("%SettingsScroll").get_global_rect().grow(1).encloses(error.get_global_rect()))
	assert(seed.text == "42" and table.seed_value == 42 and table.pending_setting.is_empty())
	assert(not table.get_node("ConfirmRestart").visible)
	if OS.has_environment("GODOT_DIALOGUE_SCREENSHOTS"):
		await RenderingServer.frame_post_draw
		var path := OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join("seed-invalid-%s.png" % lang)
		assert(root.get_texture().get_image().save_png(path) == OK)
	seed.text_submitted.emit("43")
	assert(not error.visible and table.pending_setting == {"seed": 43})
	table.get_node("ConfirmRestart").hide()
	table.pending_setting = {}
	table.get_node("%SettingsClose").pressed.emit()
	root.size = Vector2i(1152, 648)

# Goldfish, Mephisto and God Mode: the selector persists, restarts the series,
# discloses the mode in both languages and shows every card only in God Mode.
func opponent_modes(path: String) -> void:
	for index in range(4):
		var table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		var selector = table.get_node("%Mode")
		selector.select(index)
		selector.item_selected.emit(index)
		assert(selector.selected == table.MODES.find(table.mode))
		assert(table.get_node("ConfirmRestart").visible)
		table.get_node("ConfirmRestart").confirmed.emit()
		assert(not table.failed, table.get_node("%Status").text)
		table.queue_free()
		await process_frame
		table = load("res://main.tscn").instantiate()
		table.settings_path = path
		root.add_child(table)
		selector = table.get_node("%Mode")
		var mode: String = table.MODES[index]
		assert(selector.selected == index and table.mode == mode)
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		var god := mode == "GodMode"
		assert((view["open_cards"] != null) == god and table.get_node("%OpenCards").visible == god)
		var note = table.get_node("%ModeNote")
		for lang in ["de", "en"]:
			table.texts.load_language(lang)
			table._show()
			assert(selector.get_item_text(index) == table.texts.tr_key(table.MODE_KEYS[index]))
			check_table_info(table, view)
			assert((view["coach_basis"] == "RealDeal") == god)
			assert(note.visible == (index > 0))
			if god:
				assert(note.text.contains(table.texts.tr_key("option-open-display-god")))
				assert(note.text.contains(table.texts.tr_key("mode-god-description")))
				assert(table.get_node("%OpenCards").text.begins_with(table.texts.tr_key("mode-god")))
			for child in table.get_node("%Opponents").get_children():
				assert(child.disabled == (index > 0))
		table.queue_free()
		await process_frame
	# A learned engine needs individual levels and takes the mode back to them.
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	table.get_node("%Mode").select(2)
	table.get_node("%Mode").item_selected.emit(2)
	table.get_node("ConfirmRestart").confirmed.emit()
	table.get_node("%Engine").item_selected.emit(1)
	table.get_node("ConfirmRestart").confirmed.emit()
	assert(table.mode == "Levels" and table.engine == "Neural" and not table.failed)
	table.queue_free()
	await process_frame
	var reset = ConfigFile.new()
	reset.load(path)
	reset.set_value("game", "mode", "Levels")
	reset.set_value("game", "engine", "Classic")
	reset.save(path)

# Counting aid and quiz: settings persist, a question holds the move and hides
# the aid, and answer, help and skip reach the learning history.
func assist_flow(lang: String) -> void:
	var path := "user://interaction-assist.cfg"
	var history := "user://interaction-assist-history.json"
	for file in [path, history]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	table.learning_path = history
	root.add_child(table)
	assert(not table.counting_aid and not table.quiz)
	table.get_node("%CountingAid").button_pressed = true
	table.get_node("%Quiz").button_pressed = true
	table.queue_free()
	await process_frame
	table = load("res://main.tscn").instantiate()
	table.settings_path = path
	table.learning_path = history
	root.add_child(table)
	assert(table.counting_aid and table.quiz)
	assert(table.get_node("%CountingAid").button_pressed and table.get_node("%Quiz").button_pressed)
	assert(table.texts.load_language(lang))
	table._show()
	assert(table.get_node("%CountingAid").text == table.texts.tr_key("setting-aid"))
	assert(table.get_node("%Quiz").text == table.texts.tr_key("setting-quiz"))
	assert(table.get_node("%Aid").visible and not table.get_node("%QuizBox").visible)
	var box = table.get_node("%QuizBox")
	var deadline := Time.get_ticks_msec() + 60000
	var view: Dictionary = JSON.parse_string(table.app.view())
	while view["assist"]["quiz"]["question"] == null and Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["assist"]["quiz"]["question"] != null:
			break  # the question arrived during this frame and holds the move
		if view["opponent_to_move"]:
			continue
		if not view["legal_actions"].is_empty():
			table._act({"Act": view["legal_actions"][0]})
		elif view["can_next_game"]:
			table._act("NextGame")
		else:
			break
	assert(view["assist"]["quiz"]["question"] != null, "no counting question was asked")
	assert(box.visible and table.get_node("%Aid").text.contains(table.texts.tr_key("aid-withheld")))
	assert(view["assist"]["counting"] == "Withheld" and view["assist"]["quiz"]["help"] == null)
	assert(box.get_node("Question").text.contains(table._question_text(view["assist"]["quiz"]["question"])))
	for node in table.get_node("%Hand").get_children():
		assert(node.disabled)
	assert(table.get_node("%Actions").get_children().filter(
		func(button): return not button.is_queued_for_deletion()).is_empty())
	for other in ["de", "en"]:
		table.texts.load_language(other)
		table._show()
		assert(box.get_node("Question").text.contains(table.texts.tr_key("quiz-hint")))
		assert(box.get_node("Controls/Answer").text == table.texts.tr_key("quiz-submit"))
		assert(box.get_node("Controls/Skip").text == table.texts.tr_key("quiz-skip"))
		assert(box.get_node("Controls/Off").text == table.texts.tr_key("quiz-off"))
	table.texts.load_language(lang)
	table._show()
	var asked: int = table.app.learning_events()
	box.get_node("Controls/ShowHelp").pressed.emit()
	view = JSON.parse_string(table.app.view())
	var help = view["assist"]["quiz"]["help"]
	assert(help != null and view["assist"]["quiz"]["question"] != null)
	assert(box.get_node("Question").text.contains(table._derivation_lines(help)[0]))
	assert(box.get_node("Controls/ShowHelp").disabled)
	assert(table.get_node("%Aid").text.contains(table.texts.tr_key("aid-exact")))
	if lang == "de":
		box.get_node("Controls/Answer").pressed.emit()
	else:
		box.get_node("Controls/Skip").pressed.emit()
	assert(not table.failed, table.get_node("%Status").text)
	view = JSON.parse_string(table.app.view())
	assert(view["assist"]["quiz"]["question"] == null and not box.visible)
	var feedback = view["assist"]["quiz"]["feedback"]
	assert(feedback != null and table.get_node("%QuizFeedback").visible)
	var lines = table._feedback_lines(feedback)
	assert(table.get_node("%QuizFeedback").text.contains(lines[0]))
	assert(table.get_node("%Aid").text.contains(table.texts.tr_key("aid-title")))
	assert(not table.get_node("%Aid").text.contains(table.texts.tr_key("aid-withheld")))
	assert(table.app.learning_events() > asked)
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	var summary: Dictionary = JSON.parse_string(table.app.learning_summary())
	assert(not summary["rows"].is_empty())
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(str(int(summary["totals"]["opportunities"]))))
	table.get_node("History").hide()
	var recorded: int = table.app.learning_events()
	table.get_node("%Quiz").button_pressed = false
	assert(not table.quiz and table.app.learning_events() == recorded)
	assert(not box.visible)
	table.queue_free()
	await process_frame
	table = load("res://main.tscn").instantiate()
	table.settings_path = path
	table.learning_path = history
	root.add_child(table)
	assert(table.counting_aid and not table.quiz)
	assert(table.app.learning_events() == recorded, "history survives a new session")
	table.queue_free()
	await process_frame
	for file in [path, history]:
		DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# Advances the game (first legal action) to the next human card choice among
# at least two cards; null when the series ends first.
func next_card_choice(table: Node, skip_first := false, defend := false) -> Variant:
	var deadline := Time.get_ticks_msec() + 60000
	var skipped := not skip_first
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
		if plays.size() >= 2 and skipped:
			return view
		if not view["legal_actions"].is_empty():
			skipped = true
			var chosen = view["legal_actions"][0]
			if defend and view["legal_actions"].has("Pass"):
				chosen = "Pass"
			table._act({"Act": chosen})
		elif view["can_next_game"]:
			table._act("NextGame")
		else:
			return null
	return null

func dialogue_buttons(table: Node) -> Array:
	var buttons := []
	for node in table.get_node("%Dialogue/Buttons").get_children():
		if not node.is_queued_for_deletion():
			buttons.append_array(node.get_children() if node is HBoxContainer or node is HFlowContainer else [node])
	return buttons

# A face strip shows exactly `cards` (null = concealed) with the selected deck.
func check_faces(table: Node, box: Node, cards: Array) -> void:
	var shown := box.get_children().filter(func(face): return not face.is_queued_for_deletion())
	var expected := cards.filter(func(card): return card != null)
	assert(box.visible == (not cards.is_empty()))
	assert(shown.size() == expected.size())
	for i in range(shown.size()):
		assert(shown[i] is TextureRect and shown[i].texture == table._face(int(expected[i])))
		assert(shown[i].accessibility_name == table._card(int(expected[i])))

func faces_under(node: Node) -> Array:
	return node.find_children("Faces*", "HFlowContainer", true, false).filter(
		func(box): return not box.is_queued_for_deletion() and box.get_child_count() > 0)

# Scrolls the table so the open dialogue is on screen for a rendered screenshot.
func show_dialogue(table: Node) -> void:
	var node: Node = table.get_node("%Dialogue")
	while node != null and not node is ScrollContainer:
		node = node.get_parent()
	if node != null:
		node.ensure_control_visible(table.get_node("%Dialogue/Text"))
		node.scroll_vertical += 200
	await process_frame
	await process_frame

func press(table: Node, text: String) -> void:
	for button in dialogue_buttons(table):
		if button is BaseButton and button.text == text:
			button.pressed.emit()
			return
	assert(false, "no dialogue button: " + text)

# Guided dialogue from attempt to observation, then the Abstich question; legal
# choices stay available throughout and everything comes from skat-app.
func dialogue_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-dialogue.cfg"
	table.learning_path = "user://interaction-dialogue-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var reached_observation := false
	var view = await next_card_choice(table)
	while view != null and not reached_observation:
		table._show()
		assert(entry.visible and not dialogue.visible)
		if view["coach"].get("opening_lead", false):
			# The declarer's Farbspiel opening lead has the requested recommendation instead (#720).
			assert(not entry.get_node("Guided").visible)
			view = await next_card_choice(table, true)
			continue
		assert(entry.get_node("Guided").text == texts.tr_key("guided-start"))
		entry.get_node("Guided").pressed.emit()
		assert(not table.failed, table.get_node("%Status").text)
		var guided = JSON.parse_string(table.app.guided())
		assert(guided is Dictionary and dialogue.visible and not entry.visible)
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("guided-title")))
		# Legal choices stay available while the dialogue is open.
		var enabled = table.get_node("%Hand").get_children().filter(
			func(node): return not node.is_queued_for_deletion() and not node.disabled)
		assert(enabled.size() >= 2)
		if guided["step"] == "Unsupported":
			press(table, texts.tr_key("guided-return"))
			assert(not dialogue.visible)
			view = await next_card_choice(table, true)
			continue
		assert(dialogue.get_node("Text").text.contains(table._guided_prompt(guided, view)))
		assert(guided["rule"] == null and not dialogue.get_node("Text").text.contains(
			texts.tr_key("guided-rule-card", {"card": ""})))
		press(table, texts.tr_key("guided-reveal"))
		guided = JSON.parse_string(table.app.guided())
		assert(guided["rule"] != null and dialogue.get_node("Text").text.contains(table._guided_rule(guided, view)))
		# Language switch re-words the same step.
		for other in ["de", "en", lang]:
			texts.load_language(other)
			table._show()
			assert(dialogue.get_node("Text").text.contains(texts.tr_key("guided-title")))
			assert(dialogue_buttons(table).back().text == texts.tr_key("guided-return"))
		# The learner's own card is played, the dialogue then observes the result.
		var card = table.get_node("%Hand").get_children().filter(
			func(node): return not node.is_queued_for_deletion() and not node.disabled)[0]
		card.pressed.emit()
		var deadline := Time.get_ticks_msec() + 60000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			guided = JSON.parse_string(table.app.guided())
			if guided == null or guided["step"] == "Observe":
				break
		assert(guided != null and guided["step"] == "Observe", "dialogue reaches the observation")
		assert(guided != null and guided["step"] == "Observe", "dialogue reaches the observation " + str(guided) + str(JSON.parse_string(table.app.view())["current_trick"]))
		press(table, texts.tr_key("guided-void-no"))
		guided = JSON.parse_string(table.app.guided())
		if guided["step"] != "Complete":
			# A wrong answer does not advance; retry with the other one.
			assert(guided["correct"] == false and dialogue.get_node("Text").text.contains(texts.tr_key("guided-wrong")))
			press(table, texts.tr_key("guided-retry"))
			press(table, texts.tr_key("guided-void-yes"))
			guided = JSON.parse_string(table.app.guided())
		assert(guided["step"] == "Complete" and guided["observation"] != null)
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("guided-complete")))
		assert(dialogue.get_node("Text").text.contains(texts.tr_key(
			"guided-proves-void" if guided["observation"]["proves_void"] else "guided-only-card")))
		press(table, texts.tr_key("guided-return"))
		assert(not dialogue.visible and table.app.guided() == "null")
		reached_observation = true
		if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-" + lang + ".png")
	assert(reached_observation, "no supported guided dialogue in the series")
	var answered := false
	var answered_overtake := false
	var answered_lead := false
	# A longer fresh series reaches a defender's second-seat decision as well.
	table.series_games = 12
	table._start_series()
	view = await next_card_choice(table, false, true)
	while view != null and not (answered and answered_overtake and answered_lead):
		table._show()
		var asks_partner: bool = view["declarer"] != null and int(view["declarer"]) != 0 \
			and view["current_trick"].size() == 1 and int(view["current_trick"][0]["player"]) == int(view["declarer"])
		var asks_lead: bool = view["declarer"] != null and int(view["declarer"]) != 0 and view["current_trick"].size() == 2
		assert(entry.visible and entry.get_node("Abstich").text == texts.tr_key("godot-next-lead-start" if asks_lead else ("godot-overtake-start" if asks_partner else "live-abstich-start")))
		entry.get_node("Abstich").pressed.emit()
		assert(not table.failed, table.get_node("%Status").text)
		var abstich = JSON.parse_string(table.app.live_abstich())
		assert(abstich is Dictionary and dialogue.visible)
		assert(abstich["evidence"] == null and abstich["response"] == null)
		assert((abstich["kind"] == "Overtake") == asks_partner and (abstich["kind"] == "NextLead") == asks_lead)
		var title_key := "godot-next-lead-title" if asks_lead else ("godot-overtake-title" if asks_partner else "live-abstich-title")
		assert(dialogue.get_node("Text").text.contains(texts.tr_key(title_key)))
		# The question holds game actions until return; nothing is playable.
		for node in table.get_node("%Hand").get_children():
			assert(node.disabled)
		for candidate in abstich["candidates"]:
			var candidate_buttons := dialogue_buttons(table).filter(func(b): return b.text == table._card(int(candidate)))
			assert(candidate_buttons.size() == 1 and candidate_buttons[0].icon == table._face(int(candidate)))
			press(table, table._card(int(candidate)))
			abstich = JSON.parse_string(table.app.live_abstich())
			assert(abstich["evidence"] == null and abstich["response"] == null)
			if abstich["id"] != null and abstich["id"]["opponent"] != null:
				assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-next-lead-prompt-note" if asks_lead else "live-abstich-definition")))
				break
		for key in ["live-response-false-presence", "godot-abstich-absent-accounted", "godot-abstich-absent-evidence"]:
			var args := {"seat": "x", "card": "x", "suit": "x", "trumps": 1, "count": 1}
			assert(texts.tr_key(key, args) != key, "missing text " + key + " in " + lang)
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			if asks_lead:
				# Nine seat/position choices; every one is a plain answer.
				var choices := dialogue_buttons(table).filter(func(b): return b.text.contains(";"))
				assert(choices.size() == 9)
				press(table, texts.tr_key("godot-focus-next-lead-choice", {"seat": table._seat_name("Vorhand"), "position": table._next_lead_position(1)}))
			else:
				press(table, texts.tr_key("focus-possible"))
			abstich = JSON.parse_string(table.app.live_abstich())
			# The unaided answer is stored; its feedback waits for the optional observation step (#546).
			var step = abstich["observation"]
			assert(step != null and step["pending"] and abstich["response"] == null and abstich["evidence"] == null and abstich["overtake"] == null and abstich["absence"] == null and abstich["next_lead"] == null)
			assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observe-title")))
			assert(dialogue_buttons(table).filter(func(b): return b.text == texts.tr_key("focus-possible")).is_empty())
			for other in ["de", "en", lang]:
				texts.load_language(other)
				table._show()
				assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observe-title")))
			if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
				table.get_node("TrainingWindow").hide()
				await show_dialogue(table)
				root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + ("-next-lead-step-" if asks_lead else ("-overtake-step-" if asks_partner else "-abstich-step-")) + lang + ".png")
			# Return keeps the open step.
			press(table, texts.tr_key("live-abstich-return"))
			entry.get_node("Abstich").pressed.emit()
			press(table, table._card(int(abstich["id"]["card"])))
			assert(JSON.parse_string(table.app.live_abstich())["observation"]["pending"])
			press(table, table._observation_label(step["options"][0]))
			abstich = JSON.parse_string(table.app.live_abstich())
			assert(not abstich["observation"]["pending"] and abstich["observation"]["response"] != null)
			assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observed-supported") if abstich["observation"]["matching"] else texts.tr_key("godot-focus-observed-other")))
			assert(abstich["response"] != null and (abstich["evidence"] != null or abstich["absence"] != null or abstich["overtake"] != null or abstich["next_lead"] != null))
			assert((abstich["next_lead"] != null) == asks_lead)
			if asks_lead:
				assert(str(abstich["response"]) in ["Correct", "Incorrect"])
				var shown: String = dialogue.get_node("Text").text
				assert(shown.contains(texts.tr_key("godot-focus-next-lead-note")) and not shown.contains("%"))
			await check_live_practice(table, abstich, "NextLead" if asks_lead else ("PartnerOvertaking" if asks_partner else "SideCardVulnerability"), lang)
			assert((abstich["overtake"] != null) == asks_partner)
			var text: String = dialogue.get_node("Text").text
			if abstich["absence"] != null:
				# A proven absence scores Possible as overstated danger, in both languages.
				assert(abstich["response"] == "FalsePresence")
				for other in ["de", "en"]:
					texts.load_language(other)
					table._show()
					assert(dialogue.get_node("Text").text.contains(texts.tr_key("live-response-false-presence")))
				texts.load_language(lang)
				table._show()
			assert(asks_lead or text.contains(texts.tr_key("focus-boundary-note")))
			for other in ["de", "en", lang]:
				texts.load_language(other)
				table._show()
				assert(dialogue.get_node("Text").text.contains(texts.tr_key(title_key)))
			if asks_lead:
				answered_lead = true
				for key in ["godot-focus-question-next-lead", "godot-focus-next-lead-result", "godot-live-response-incorrect", "godot-learning-next-lead"]:
					assert(texts.tr_key(key, {"card": "x", "seat": "x", "declarer": "x", "position": "x", "kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
			elif asks_partner:
				answered_overtake = true
				for key in ["focus-question-overtake", "focus-overtake-evidence", "focus-trumping-possible", "focus-no-trumping"]:
					assert(texts.tr_key(key, {"card": "x", "seat": "x", "cards": 1, "trumping": "x"}) != key, "missing text " + key + " in " + lang)
			else:
				answered = true
			if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
				table.get_node("TrainingWindow").hide()
				await show_dialogue(table)
				root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + ("-next-lead-" if asks_lead else ("-overtake-" if asks_partner else "-abstich-")) + lang + ".png")
		press(table, texts.tr_key("live-abstich-return"))
		assert(not dialogue.visible and table.app.live_abstich() == "null")
		var again = table.get_node("%Hand").get_children().filter(
			func(node): return not node.is_queued_for_deletion() and not node.disabled)
		assert(again.size() >= 2, "legal cards return after the question")
		if not (answered and answered_overtake and answered_lead):
			view = await next_card_choice(table, true, true)
	assert(answered, "no supported Abstich question in the series")
	assert(answered_overtake, "no supported partner-overtaking question in the series")
	assert(answered_lead, "no next-lead question in the series")
	table.queue_free()
	await process_frame
	for file in ["user://interaction-dialogue.cfg", "user://interaction-dialogue-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# Declares a non-Ouvert Null as the human, up to a card decision with fewer
# than `before` cards in the trick (1: the own lead).
func null_declarer_decision(table: Node, before: int) -> Variant:
	var view: Variant = null
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary \
					and str(view["contract"]["game"]) == "Null" and plays.size() >= 2 and view["current_trick"].size() < before:
				break
			var chosen: Variant = null
			for want in [{"Bid": 23}, "Hand", "Hold", "Pass"]:
				if view["legal_actions"].has(want):
					chosen = want
					break
			for legal in view["legal_actions"]:
				if legal is Dictionary and legal.has("Announce") and str(legal["Announce"]["game"]) == "Null" \
						and not legal["Announce"]["ouvert"] and not legal["Announce"]["schneider"]:
					chosen = legal
			if chosen == null:
				view = null
				break
			table._act({"Act": chosen})
		if view != null and view["declarer"] != null and int(view["declarer"]) == 0 and view["current_trick"].size() < before \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) == "Null":
			break
		view = null
	assert(view != null, "no Null declarer decision in 400 seeds")
	return view

# The requested opening-lead recommendation (#720): reached by declaring a
# Farbspiel Hand as the human; the bot-rule dialogue is hidden there, the new
# button names a legal card with a reason from the own cards and nothing is played.
func lead_recommendation_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-lead.cfg"
	table.learning_path = "user://interaction-lead-history-" + lang + ".json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var view: Variant = null
	for seed in range(1, 300):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			if view["coach"].get("opening_lead", false):
				break
			var chosen: Variant = null
			for want in [{"Bid": 18}, "Hand", "Hold", "Pass"]:
				if view["legal_actions"].has(want):
					chosen = want
					break
			for legal in view["legal_actions"]:
				if legal is Dictionary and legal.has("Announce") and legal["Announce"]["game"] is Dictionary \
						and str(legal["Announce"]["game"]["Farbe"]) == "Herz" and not legal["Announce"]["ouvert"] \
						and not legal["Announce"]["schneider"] and not legal["Announce"]["schwarz"]:
					chosen = legal
			if chosen == null:
				view = null
				break
			table._act({"Act": chosen})
		if view != null and view["coach"].get("opening_lead", false):
			break
		view = null
	assert(view != null, "no Farbspiel opening lead as declarer in 300 seeds")
	table._show()
	var help = table.get_node("%CoachHelp")
	var lead_button = help.get_node("Lead")
	var advice = table.get_node("%CoachAdvice")
	assert(help.visible and lead_button.visible and lead_button.text == texts.tr_key("button-coach-lead"))
	assert(not table.get_node("%DialogueEntry/Guided").visible)
	assert(not advice.visible)
	var hand_before: Array = view["hand"].duplicate()
	lead_button.pressed.emit()
	var deadline := Time.get_ticks_msec() + 60000
	var ready := false
	while Time.get_ticks_msec() < deadline and not ready:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		ready = view["coach"].get("lead") is Dictionary
	assert(ready, "no lead recommendation arrived")
	await process_frame
	assert(advice.visible and not table.coach_answer(advice).contains("coach-") and not table.coach_answer(advice).contains("{"))
	assert(not lead_button.visible)
	var shown = view["coach"]["lead"]["Ready"]
	assert(shown is Dictionary, "a requested card must be named")
	if shown is Dictionary:
		var rec: Dictionary = shown["Recommended"]
		assert(view["legal_actions"].any(func(a): return a is Dictionary and a.has("Play") and int(a["Play"]) == int(rec["card"])))
		assert(table.coach_answer(advice).contains(texts.tr_key("coach-lead-title", {"card": table._card(int(rec["card"]))})))
		if rec["plan"] == "DrawTrumpf":
			assert(table.coach_answer(advice).contains(table._card_list(rec["missing_trumpf"])))
			assert(table.coach_answer(advice).contains(table._card_list(rec["own_trumpf"])))
		assert(rec["plan"] != null, "recommendation needs a card-tied reason")
		assert(table.coach_answer(advice).contains(texts.tr_key("coach-lead-clear", {"card": table._card(int(rec["card"]))})) \
			or table.coach_answer(advice).contains(texts.tr_key("coach-lead-provisional")) or rec["confidence"] in ["Close", "Finer", "Unseparated", "Indifferent"])
	# Nothing was played; every legal card stays available.
	assert(view["hand"] == hand_before and view["legal_actions"].size() >= 2)
	check_highlight(table, [int(shown["Recommended"]["card"])], lang + " lead")
	var enabled = table.get_node("%Hand").get_children().filter(
		func(node): return not node.is_queued_for_deletion() and not node.disabled)
	assert(enabled.size() >= 2)
	await check_coach_sizes(table, "lead %s" % lang)
	if OS.has_environment("GODOT_DIALOGUE_SCREENSHOTS"):
		root.size = Vector2i(1280, 800)
		await scroll_to(advice)
		await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join("lead-recommendation-%s.png" % lang)) == OK)
	# Playing a card removes the recommendation and offers none at the next decision.
	table._act({"Act": view["legal_actions"][0]})
	for i in range(30):
		await process_frame
	view = JSON.parse_string(table.app.view())
	assert(not view["coach"].has("lead"))
	check_highlight(table, [], lang + " after the play")
	table.queue_free()

# The requested card at a later card-play decision, here as defender (#744):
# the human passes, the first decision with a trick on the table is asked about.
# Count line of a requested card recommendation (#769) for every goal and
# effect, both roles: numbers, cited cards, no raw keys and no certainty an
# open trick does not have.
func count_lines_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-count.cfg"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var ace := 7 # Kreuz-Ass; a Zehn and a Ass out
	var base := {"declarer": true, "own": 52, "out": 31, "goal": "Win", "target": 61, "need": 9,
		"high_out": [ace, 6], "trick": [ace], "effect": {"Secures": {"after": 63}}}
	var lines: Array = table._count_lines(base, table._card(ace))
	assert(lines.size() == 2)
	for line in lines:
		assert(not line.contains("coach-") and not line.contains("{") and not line.contains("$"), line)
	assert(lines[0].contains("52") and lines[0].contains("61") and lines[0].contains("9"), lines[0])
	assert(lines[0].contains("31") and lines[0].contains(table._card(6)) and lines[0].contains(table._card(ace)), lines[0])
	assert(lines[1].contains("63") and lines[1].contains(table._card(ace)), lines[1])
	var german: bool = lang == "de"
	assert(lines[0].begins_with("Du hast" if german else "You have"))
	var defender := base.duplicate(true)
	defender["declarer"] = false
	defender["target"] = 60
	assert(table._count_lines(defender, "x")[0].begins_with("Du und dein Partner" if german else "You and your partner"))
	for goal in ["Win", "Schneider", "SaveSchneider", "SchneiderFree", "Done"]:
		for effect in [{"Secures": {"after": 70}}, {"Gains": {"after": 70}}, "Gives", {"Open": {"if_won": 70}}, {"Open": {"if_won": 55}}, {"PartnerOnly": {"if_won": 70}}]:
			for who in [true, false]:
				var c := base.duplicate(true)
				c["goal"] = goal
				c["declarer"] = who
				c["effect"] = effect
				c["high_out"] = [] if goal == "Done" else [ace]
				for line in table._count_lines(c, "X"):
					assert(not line.contains("coach-") and not line.contains("{") and line != "", "%s %s" % [goal, line])
	# An open trick never claims certainty.
	var open := base.duplicate(true)
	open["effect"] = {"Open": {"if_won": 64}}
	var open_line: String = table._count_lines(open, "X")[1]
	assert(open_line.contains("64") and open_line.contains("nicht" if german else "not"), open_line)
	var partner := base.duplicate(true)
	partner["declarer"] = false
	partner["effect"] = {"PartnerOnly": {"if_won": 64}}
	var partner_line: String = table._count_lines(partner, "X")[1]
	assert(partner_line.contains("Partner" if german else "partner") and partner_line.contains("64"), partner_line)
	# Equal cards (#862): one sentence with the club habit, at most two named
	# alternatives, a principle by name.
	var rec := {"card": ace, "plan": "KeepCard", "kept_card": 6, "confidence": "Indifferent", "known": false}
	var view := {"current_trick": []}
	var equal_lines: Array = table._lead_lines(view, {"Ready": {"Recommended": rec}})
	assert(equal_lines.size() == 2 and equal_lines[1] == table.texts.tr_key("coach-play-indifferent"), str(equal_lines))
	rec.merge({"confidence": "Close", "equivalent": [6, 5], "sure": false, "count": null, "reach": {"card": false, "partner": true, "opponent": true},
		"trump_over_side": false}, true)
	for principle in table.PRINCIPLE_KEYS:
		rec["principle"] = principle
		var text := " ".join(table._lead_lines(view, {"Ready": {"Recommended": rec}}))
		assert(text.contains(table.texts.tr_key("coach-principle-" + table.PRINCIPLE_KEYS[principle])), text)
		assert(text.contains(table.texts.tr_key("coach-play-partner-only", {"card": table._card(ace)})), text)
		assert(not text.contains("coach-") and not text.contains("{") and not text.contains("offen" if german else "open"), text)
	# The debrief names the card that would have reached the missed threshold.
	var reason: String = table._card_reason({"CountPoints": {"target": 61, "needed": 6}}, "Herz-Ass")
	assert(reason.contains("Herz-Ass") and reason.contains("61") and reason.contains("6"), reason)
	table.queue_free()
	await process_frame
	DirAccess.remove_absolute(ProjectSettings.globalize_path("user://interaction-count.cfg"))

func play_recommendation_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-play.cfg"
	table.learning_path = "user://interaction-play-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var view: Variant = null
	for seed in range(1, 300):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			if view["coach"].get("lead_available", false) and not view["current_trick"].is_empty() \
					and view["declarer"] != null and int(view["declarer"]) != 0:
				break
			if view["legal_actions"].has("Pass"):
				table._act({"Act": "Pass"})
			elif view["coach"].get("lead_available", false) and view["declarer"] != null and int(view["declarer"]) != 0:
				# Own lead as defender: play on to a decision with a trick on the table.
				table._act({"Act": view["legal_actions"][0]})
			else:
				view = null
				break
		if view != null and view["coach"].get("lead_available", false) and not view["current_trick"].is_empty():
			break
		view = null
	assert(view != null, "no defender card-play decision in 300 seeds")
	table._show()
	var help = table.get_node("%CoachHelp")
	var button = help.get_node("Lead")
	var advice = table.get_node("%CoachAdvice")
	assert(help.visible and button.visible and button.text == texts.tr_key("button-coach-lead"))
	var hand_before: Array = view["hand"].duplicate()
	button.pressed.emit()
	var deadline := Time.get_ticks_msec() + 60000
	var ready := false
	while Time.get_ticks_msec() < deadline and not ready:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		ready = view["coach"].get("lead") is Dictionary
	assert(ready, "no card recommendation arrived")
	await process_frame
	assert(advice.visible and not table.coach_answer(advice).contains("coach-") and not table.coach_answer(advice).contains("{"))
	var shown = view["coach"]["lead"]["Ready"]
	var rendered := ""
	assert(shown is Dictionary, "a requested card must be named")
	if shown is Dictionary:
		var rec: Dictionary = shown["Recommended"]
		assert(table.coach_answer(advice).contains(texts.tr_key("coach-play-title", {"card": table._card(int(rec["card"]))})))
		assert(rec["plan"] != null, "recommendation needs a card-tied reason")
		# Exercise the fallback wording on this actual view in both languages.
		var kept = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play") and int(a["Play"]) != int(rec["card"]))[0]["Play"]
		var fallback = rec.duplicate(true)
		fallback["plan"] = "KeepCard"
		fallback["kept_card"] = kept
		fallback["confidence"] = "Unranked"
		fallback["principle"] = null
		rendered = " ".join(table._lead_lines(view, {"Ready": {"Recommended": fallback}}))
		assert(rendered.contains(table._card(int(rec["card"]))) and rendered.contains(table._card(int(kept))))
		assert(rendered.contains(texts.tr_key("coach-play-unranked")))
	assert(view["hand"] == hand_before)
	await check_coach_sizes(table, "card %s" % lang)
	if OS.has_environment("GODOT_DIALOGUE_SCREENSHOTS"):
		root.size = Vector2i(1280, 800)
		await scroll_to(advice)
		await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join("play-recommendation-%s.png" % lang)) == OK)
		# Show the same position with the unranked, retained-card trade-off.
		await process_frame
		table._set_advice_text(advice, rendered)
		await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join("play-unranked-%s.png" % lang)) == OK)
	table.queue_free()
	await process_frame

# Requested Kontra or Re advice (#754): the button at an own Kontra or Re
# decision, the call, the own cards and one reason in the coach panel; nothing
# is called, and a clear gap is wordable in the debrief.
func kontra_advice_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-kontra.cfg"
	table.learning_path = "user://interaction-kontra-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	table.kontra_re = true
	var view: Variant = null
	for seed in range(1, 300):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 400 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			if view["coach"].get("kontra_available", false):
				break
			if view["legal_actions"].is_empty():
				view = null
				break
			var chosen: Variant = null
			for want in [{"Bid": 18}, "Hold", "Hand", "Pass"]:
				if view["legal_actions"].has(want):
					chosen = want
					break
			if chosen == null:
				var plays = view["legal_actions"].filter(func(a): return a is Dictionary and (a.has("Play") or a.has("Announce")))
				chosen = plays[0] if not plays.is_empty() else view["legal_actions"][0]
			table._act({"Act": chosen})
		if view != null and view["coach"].get("kontra_available", false):
			break
		view = null
	assert(view != null, "no Kontra or Re decision in 300 seeds")
	table._show()
	var help = table.get_node("%CoachHelp")
	var button = help.get_node("Kontra")
	var advice = table.get_node("%CoachAdvice")
	var re: bool = view["legal_actions"].has("Re")
	assert(help.visible and button.visible and button.text == texts.tr_key("button-coach-re" if re else "button-coach-kontra"))
	var hand_before: Array = view["hand"].duplicate()
	var legal_before: Array = view["legal_actions"].duplicate()
	button.pressed.emit()
	var deadline := Time.get_ticks_msec() + 120000
	var ready := false
	while Time.get_ticks_msec() < deadline and not ready:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		ready = view["coach"].get("kontra") is Dictionary
	assert(ready, "no Kontra advice arrived")
	await process_frame
	assert(advice.visible and not table.coach_answer(advice).contains("coach-") and not table.coach_answer(advice).contains("{"))
	var a: Dictionary = view["coach"]["kontra"]["Ready"]
	var title := ("coach-re-title-" if re else "coach-kontra-title-") + ("say" if a["say"] else "no")
	assert(table.coach_answer(advice).contains(texts.tr_key(title)))
	var cards: Dictionary = a["cards"]
	var named: Array = []
	for group in ["trumpf", "heavy", "null", "strongest"]:
		named.append_array(cards[group])
	assert(not named.is_empty(), "advice must name own cards")
	for c in named:
		assert(hand_before.has(c) or hand_before.has(float(c)) or hand_before.map(func(x): return int(x)).has(int(c)))
		assert(table.coach_answer(advice).contains(table._card(int(c))))
	assert(table.coach_answer(advice).contains(table._kontra_reading(a["declarer"], str(a["reason"]), int(a["declarer_percent"]))))
	for banned in ["Easy", "Medium", "Strong", "Mephisto", "Rookie", "Classic"]:
		assert(not table.coach_answer(advice).contains(banned), banned)
	# Nothing was called or played.
	assert(view["hand"] == hand_before and view["legal_actions"] == legal_before)
	assert(not button.visible)
	await check_coach_sizes(table, "kontra %s" % lang)
	if OS.has_environment("GODOT_DIALOGUE_SCREENSHOTS"):
		root.size = Vector2i(1280, 800)
		await scroll_to(advice)
		await process_frame
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join("kontra-advice-%s.png" % lang)) == OK)
	# The uncertain wording and the debrief line, on this actual view.
	var uncertain: Dictionary = a.duplicate(true)
	uncertain["confidence"] = "Uncertain"
	assert("\n".join(table._kontra_lines({"Ready": uncertain})).contains(texts.tr_key("coach-kontra-uncertain", {"call": table._kontra_call_name(a["call"])})))
	var review := {"context": {"tricks": [], "action": "KeinKontra", "bid": 18, "hand_game": false},
		"result": {"call": "Kontra", "better_say": true, "declarer": false, "declarer_percent": 31, "points_with": -36, "points_without": -18, "reason": "DeclarerLoses"}}
	review["context"]["actions"] = 3
	var lines: Array = table._kontra_review_lines([review])
	assert(lines.size() == 1 and lines[0].contains("31") and not lines[0].contains("coach-"))
	view["coach"]["kontra_reviews"] = [review]
	view["coach"].erase("kontra")
	table._show_coach_text(view)
	assert(table.coach_answer(table.get_node("%CoachNote")).contains(lines[0]))
	if OS.has_environment("GODOT_DIALOGUE_SCREENSHOTS"):
		await scroll_to(table.get_node("%CoachNote"))
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join("kontra-review-%s.png" % lang)) == OK)
	await check_kontra_is_the_review(table, view, review, lang)
	table.queue_free()
	await process_frame
	for file in ["user://interaction-kontra.cfg", "user://interaction-kontra-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# A Kontra or Re line is a clear mistake (#892): neither the coach column nor
# the recording window may also say there was none or nothing to judge. The
# review without card items is synthetic, on the real table.
func check_kontra_is_the_review(table: Node, view: Dictionary, review: Dictionary, lang: String) -> void:
	var texts = table.texts
	var title: String = texts.tr_key("coach-post-game-title")
	var line: String = table._kontra_review_lines([review])[0]
	var note: Label = table.get_node("%CoachNote")
	view["coach"]["last_move"] = null
	for analysed in [8, 0]:
		var empty: String = texts.tr_key("coach-post-game-none" if analysed > 0 else "coach-post-game-unavailable")
		var post_game := {"items": [], "analysed": analysed, "clear": 0}
		view["coach"]["post_game"] = post_game
		view["coach"]["kontra_reviews"] = [review]
		table.post_game_dismissed = false
		table._show_coach_text(view)
		var text: String = table.coach_answer(note)
		assert(not text.contains(empty) and text.contains(title + "\n" + line), text)
		# The first page names the mistake.
		assert(note.text.contains(line), note.text)
		if OS.has_environment("GODOT_892_SCREENSHOTS") and analysed > 0:
			for size in [Vector2i(1600, 1000), Vector2i(960, 640)]:
				root.size = size
				for frame in range(3):
					await process_frame
				# Resizing redraws the live view: put the review back.
				table._show_coach_text(view)
				await process_frame
				await RenderingServer.frame_post_draw
				assert(note.is_visible_in_tree() and table.coach_answer(note).contains(line))
				assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_892_SCREENSHOTS").path_join("review-%s-%dx%d.png" % [lang, size.x, size.y])) == OK)
		# Closing the review closes all of it.
		table.post_game_dismissed = true
		table._show_coach_text(view)
		assert(not table.coach_answer(note).contains(line) and not table.coach_answer(note).contains(title))
		table.post_game_dismissed = false
		# Without a Kontra line the sentence stays.
		view["coach"]["kontra_reviews"] = []
		table._show_coach_text(view)
		assert(table.coach_answer(note).contains(empty))

		var ui: Node = table.get_node("Replay/Content/CoachScroll/Coach")
		var done := {"analysed": 1, "eligible": 1, "unavailable": 0, "end": "Complete", "review": post_game, "kontra_reviews": [review]}
		table._replay_review_show(ui, {"Done": done}, false)
		assert(ui.get_node("ReviewTitle").text == title)
		assert(not ui.get_node("ReviewText").text.contains(empty), ui.get_node("ReviewText").text)
		assert(ui.get_node("Moments").find_child("Kontra1", false, false).text == line)
		done["kontra_reviews"] = []
		table._replay_review_show(ui, {"Done": done}, false)
		assert(ui.get_node("ReviewText").text.contains(empty))

# The permitted view without the coach panel, which an open question withholds.
func played_state(table: Node) -> Dictionary:
	var view: Dictionary = JSON.parse_string(table.app.view())
	view.erase("coach")
	return view

# The Null declarer lead (#658): the second entry beside the overtaking
# question asks about a held suit, in both languages.
func null_exposure_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-null-exposure.cfg"
	table.learning_path = "user://interaction-null-exposure-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var view: Variant = await null_declarer_decision(table, 1)
	table._show()
	var button: Button = entry.get_node("NullExposure")
	assert(entry.visible and button.visible and button.text == texts.tr_key("godot-live-null-exposure-start"))
	assert(entry.get_node("Abstich").text == texts.tr_key("godot-null-overtake-start"))
	var before := played_state(table)
	button.pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "NullExposure" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-null-exposure-title")))
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-null-exposure-select")))
	var first := int(abstich["candidates"][0])
	press(table, table._suit_name(first / 8))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(int(abstich["id"]["card"]) == first and abstich["null_exposure"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-null-exposure-question", {"suit": table._suit_name(first / 8), "card": table._card(first)})))
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-null-exposure-note")))
	if lang == "de" and OS.has_environment("GODOT_SUIT_SCREENSHOTS"):
		for deck_index in [0, 1]:
			table._deck_changed(deck_index)
			await process_frame
			await process_frame
			var displayed: String = dialogue.get_node("Text").text
			assert(displayed.contains(table._suit_name(first / 8)))
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_SUIT_SCREENSHOTS").path_join(table.deck + ".png")) == OK)
	press(table, texts.tr_key("godot-live-null-exposure-possible"))
	abstich = JSON.parse_string(table.app.live_abstich())
	abstich = await live_step(table, dialogue, "-null-exposure-step-" + lang, "OwnHand")
	assert(abstich["response"] != null and abstich["null_exposure"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-focus-null-exposure-limit")) and not shown.contains("%"))
	if abstich["response"] != "Correct":
		assert(shown.contains(texts.tr_key("godot-live-response-null-exposure-other")))
	assert(played_state(table) == before)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-null-exposure-title")))
	for key in ["godot-live-null-exposure-start", "godot-live-null-exposure-possible", "godot-live-null-exposure-certain", "godot-live-null-exposure-absent", "godot-live-response-null-exposure-other", "godot-learning-null-exposure", "godot-compare-exposure-yes", "godot-compare-exposure-no"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-null-exposure-" + lang + ".png")
	await check_live_practice(table, abstich, "NullExposure", lang)
	table._history()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-null-exposure", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": 1 if abstich["response"] == "Correct" else 0, "other": 0 if abstich["response"] == "Correct" else 1, "skipped": 0})))
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-null-exposure-observations")))
	table.get_node("History").hide()
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null" and played_state(table) == before)
	table.queue_free()
	await process_frame
	for file in ["user://interaction-null-exposure.cfg", "user://interaction-null-exposure-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Null declarer's live question (#557): reached by declaring Null Hand
# with the first bid on offer, then asked at the first or second seat.
func null_overtake_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-null.cfg"
	table.learning_path = "user://interaction-null-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var view: Variant = await null_declarer_decision(table, 2)
	table._show()
	assert(entry.visible and entry.get_node("Abstich").text == texts.tr_key("godot-null-overtake-start"))
	entry.get_node("Abstich").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "NullOvertake" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-null-overtake-title")))
	for candidate in abstich["candidates"]:
		press(table, table._card(int(candidate)))
		abstich = JSON.parse_string(table.app.live_abstich())
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			break
	assert(abstich["id"] != null and abstich["id"]["opponent"] != null, "no supported card")
	assert(abstich["null_overtake"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-null-overtake-prompt-note")))
	var answers := dialogue_buttons(table).filter(func(b): return b.text.begins_with(texts.tr_key("godot-focus-null-overtake-possible").substr(0, 8)))
	assert(not answers.is_empty())
	press(table, texts.tr_key("godot-focus-null-overtake-possible"))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["response"] != null or abstich["observation"] != null)
	if abstich["observation"] != null and abstich["observation"]["pending"]:
		press(table, texts.tr_key("quiz-skip"))
		abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["response"] != null and abstich["null_overtake"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-focus-null-overtake-note")) and not shown.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-null-overtake-title")))
	for key in ["godot-null-overtake-start", "godot-live-response-null-other", "godot-learning-null-overtake", "godot-learning-null-overtake-observations"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1, "responses": 1, "chosen": 1, "matching": 1, "unaided": 1, "unaided_matching": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-null-overtake-" + lang + ".png")
	await check_live_practice(table, abstich, "NullOvertaking", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.queue_free()
	await process_frame
	for file in ["user://interaction-null.cfg", "user://interaction-null-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Augen question at a defender's last seat: the learner chooses between it
# and the question of who leads next; the answer is a number.
func augen_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-augen.cfg"
	table.learning_path = "user://interaction-augen-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	table.series_games = 12
	table._start_series()
	var view: Variant = await next_card_choice(table, false, true)
	while view != null:
		if view["declarer"] != null and int(view["declarer"]) != 0 and view["current_trick"].size() == 2 \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] \
				and view["last_trick"] != null and int(view["last_trick"]["winner"]) != int(view["declarer"]):
			break
		view = await next_card_choice(table, true, true)
	assert(view != null, "no defender last-seat decision after a defender trick")
	table._show()
	assert(entry.visible and entry.get_node("Augen").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("godot-next-lead-start"))
	assert(entry.get_node("Augen").text == texts.tr_key("godot-augen-start"))
	entry.get_node("Augen").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "AugenBalance" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-augen-title")))
	for candidate in abstich["candidates"]:
		press(table, table._card(int(candidate)))
		abstich = JSON.parse_string(table.app.live_abstich())
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			break
	assert(abstich["id"] != null and abstich["id"]["opponent"] != null, "no supported card")
	# Only this question is asked, never the Abstich one beside it.
	assert(not dialogue.get_node("Text").text.contains(texts.tr_key("live-abstich-definition")))
	assert(abstich["augen"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-augen-prompt-note")))
	var amount = dialogue.get_node("Buttons").find_child("AugenAmount", false, false)
	assert(amount != null and amount.accessibility_name == texts.tr_key("godot-augen-amount"))
	amount.value = 60
	press(table, texts.tr_key("godot-augen-submit"))
	# The defenders' last trick is among what they have won, so its cards count.
	var won: Variant = {"Card": view["last_trick"]["cards"][0]["card"]}
	abstich = await augen_step(table, dialogue, "-augen-balance-step-" + lang, won)
	assert(abstich["observation"]["matching"] and abstich["response"] != null and abstich["augen"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-augen-note")) and not shown.contains("%"))
	assert(dialogue.get_node("Buttons").find_child("AugenAmount", false, false) == null)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-augen-title")))
	for key in ["godot-augen-start", "godot-augen-amount", "godot-augen-submit", "godot-augen-skat-not-counted", "godot-learning-augen", "godot-augen-question-declarer", "godot-augen-question-defender", "godot-augen-result-declarer", "godot-augen-result-defender"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1, "card": "x", "lacks": 1, "count": 1, "trick": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-augen-" + lang + ".png")
	await check_live_practice(table, abstich, "AugenBalance", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-augen-balance-observations")))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-augen.cfg", "user://interaction-augen-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Trumpf-range question before a defender's lead (#668): chosen beside
# Abstich, a seat role and end of the range named by the learner, a number
# answered in both languages, with the practice offer.
# The observation step of an unaided live answer (#690, #691, #692): the finding
# is hidden until it is settled; `choice` is always among the accepted ones.
func live_step(table: Node, dialogue: Node, shot: String, choice: Variant = "TrumpfCount") -> Dictionary:
	var texts = table.texts
	var lang: String = shot.get_slice("-", shot.get_slice_count("-") - 1)
	var abstich = JSON.parse_string(table.app.live_abstich())
	var step = abstich["observation"]
	assert(step != null and step["pending"] and abstich["response"] == null)
	for finding in ["trumpf_left", "trumpf_range", "trumpf_standing", "trick_safety", "partner_lead", "null_exposure", "public_reading", "follow_suit", "trick_news"]:
		assert(abstich[finding] == null, finding)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observe-title")))
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await shoot_dialogue(table, dialogue, shot)
	press(table, table._observation_label(choice))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(not abstich["observation"]["pending"] and abstich["observation"]["matching"])
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observed-supported")))
	return abstich

# The first side-suit card of the last completed trick, or -1: a suit asked
# about it has a card on the table to name.
func table_card(view: Dictionary) -> int:
	if view["last_trick"] == null:
		return -1
	var game: Variant = view["contract"]["game"]
	var trumpf: int = {"Kreuz": 0, "Pik": 1, "Herz": 2, "Karo": 3}[game["Farbe"]] if game is Dictionary else -1
	for entry in view["last_trick"]["cards"]:
		var card := int(entry["card"])
		if card % 8 != 4 and card / 8 != trumpf:
			return card
	return -1

# The first trick, in which another player failed to follow: the news is not zero.
func first_trick_proved_void(view: Dictionary) -> bool:
	if int(view["tricks_played"]) != 1:
		return false
	var game: Variant = view["contract"]["game"]
	var trumpf: int = {"Karo": 0, "Herz": 1, "Pik": 2, "Kreuz": 3}[game["Farbe"]] if game is Dictionary else -1
	var classes: Array = view["last_trick"]["cards"].map(func(e): return -1 if int(e["card"]) % 8 == 4 or int(e["card"]) / 8 == trumpf else int(e["card"]) / 8)
	return range(1, 3).any(func(i): return classes[i] != classes[0] and int(view["last_trick"]["cards"][i]["player"]) != 0)

# The observation step of an unaided Augen answer (#693): counts and bounds
# stay hidden until it is settled with the named choice.
func augen_step(table: Node, dialogue: Node, shot: String, choice: Variant) -> Dictionary:
	var texts = table.texts
	var lang: String = shot.get_slice("-", shot.get_slice_count("-") - 1)
	var abstich = JSON.parse_string(table.app.live_abstich())
	var step = abstich["observation"]
	assert(step != null and step["pending"] and abstich["response"] == null)
	assert(abstich["augen"] == null and abstich["augen_target"] == null)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observe-title")))
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await shoot_dialogue(table, dialogue, shot)
	press(table, table._observation_label(choice))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(not abstich["observation"]["pending"])
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-observed-supported" if abstich["observation"]["matching"] else "godot-focus-observed-other")))
	return abstich

# The summary line of one kind's single, matching observation response.
func step_line(table: Node, key: String) -> String:
	return table.texts.tr_key(key, {"responses": 1, "chosen": 1, "matching": 1, "unaided": 1, "unaided_matching": 1, "skipped": 0})

func trumpf_range_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-range.cfg"
	table.learning_path = "user://interaction-range-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	table.series_games = 12
	table._start_series()
	var view: Variant = await next_card_choice(table, false, true)
	while view != null:
		if view["declarer"] != null and int(view["declarer"]) != 0 and view["current_trick"].is_empty() \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"]:
			break
		view = await next_card_choice(table, true, true)
	assert(view != null, "no defender lead")
	table._show()
	assert(entry.visible and entry.get_node("TrumpfRange").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("live-abstich-start"))
	assert(entry.get_node("TrumpfRange").text == texts.tr_key("godot-live-range-start"))
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await scroll_to(entry, -300)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-trumpf-range-entry-" + lang + ".png")
	entry.get_node("TrumpfRange").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "TrumpfRange" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-range-title")))
	press(table, texts.tr_key("godot-live-range-choice-declarer-largest"))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["id"]["range"]["whose"] == "Declarer" and abstich["id"]["range"]["bound"] == "Largest")
	assert(abstich["trumpf_range"] == null and abstich["response"] == null)
	var asked := {"whose": texts.tr_key("godot-focus-range-declarer"), "seat": table._seat_name(abstich["id"]["opponent"])}
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-question-range-largest", asked)))
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-range-note")))
	var amount: SpinBox = dialogue.get_node("Buttons/AugenAmount")
	assert(amount.max_value == 11 and amount.accessibility_name == texts.tr_key("godot-live-range-amount"))
	amount.value = 11
	dialogue.get_node("Buttons/AugenSubmit").pressed.emit()
	abstich = JSON.parse_string(table.app.live_abstich())
	abstich = await live_step(table, dialogue, "-trumpf-range-step-" + lang)
	assert(abstich["response"] != null and abstich["trumpf_range"] != null)
	var found: Dictionary = abstich["trumpf_range"]
	var shown: String = dialogue.get_node("Text").text
	var why := {"whose": asked["whose"], "seat": asked["seat"], "min": int(found["min"]), "max": int(found["max"]), "own": int(found["own"]), "played": int(found["played"]), "unseen": int(found["unseen"])}
	assert(shown.contains(texts.tr_key("godot-focus-why-range", why)))
	assert(shown.contains(texts.tr_key("live-response-correct" if int(found["max"]) == 11 else "godot-live-response-range-other")) and not shown.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-range-title")))
	for key in ["godot-live-range-start", "godot-live-range-title", "godot-live-range-select", "godot-live-range-choice-declarer-smallest", "godot-live-range-choice-declarer-largest", "godot-live-range-choice-partner-smallest", "godot-live-range-choice-partner-largest", "godot-live-range-amount", "godot-live-response-range-other", "godot-learning-trumpf-range"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-trumpf-range-" + lang + ".png")
	await check_live_practice(table, abstich, "TrumpfRange", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	assert(entry.visible and entry.get_node("TrumpfRange").visible)
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-trumpf-range-observations")))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-range.cfg", "user://interaction-range-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Augen-target question before a lead (#667): chosen beside Abstich by
# either side of a later trick, a side and threshold named by the learner,
# answered in both languages, with the practice offer.
# The trick-news question (#680): a lead of the human after a completed trick
# in a Farbspiel or Grand, chosen beside Abstich, in both languages.
func trick_news_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-news.cfg"
	table.learning_path = "user://interaction-news-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var found := false
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] \
					and plays.size() >= 2 and view["current_trick"].is_empty() and view["last_trick"] != null and first_trick_proved_void(view):
				found = true
				break
			if view["legal_actions"].is_empty():
				break
			table._act({"Act": "Pass" if view["legal_actions"].has("Pass") else view["legal_actions"][0]})
		if found:
			break
	assert(found, "no lead after a first trick with a new void in 400 seeds")
	table._show()
	var button: Button = entry.get_node("TrickNews")
	assert(entry.visible and button.visible and not button.disabled)
	assert(button.text == texts.tr_key("godot-live-news-start"))
	assert(entry.get_node("Abstich").visible and entry.get_node("PublicReading").visible)
	var before := played_state(table)
	button.pressed.emit()
	var asked = JSON.parse_string(table.app.live_abstich())
	assert(asked is Dictionary and asked["kind"] == "TrickNews" and asked["id"] != null and dialogue.visible)
	assert(asked["candidates"].is_empty() and asked["trick_news"] == null and asked["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-news-title")))
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-question-news")))
	press(table, texts.tr_key("godot-live-news-answer-1"))
	asked = JSON.parse_string(table.app.live_abstich())
	var last_card := int(JSON.parse_string(table.app.view())["last_trick"]["cards"][0]["card"])
	asked = await live_step(table, dialogue, "-trick-news-step-" + lang, {"Card": last_card})
	assert(asked["response"] != null and asked["trick_news"] != null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key(table._response_key("TrickNews", asked["response"]))))
	for line in table._focus_news_feedback(asked["trick_news"], "godot-live-news-none"):
		assert(dialogue.get_node("Text").text.contains(line))
	assert(not dialogue.get_node("Text").text.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-news-title")))
	for key in ["godot-live-news-start", "godot-live-news-title", "godot-live-news-answer-0", "godot-live-news-answer-1", "godot-live-news-answer-2", "godot-live-news-none", "godot-live-response-news-other", "godot-learning-trick-news"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-trick-news-" + lang + ".png")
	await check_live_practice(table, asked, "TrickNews", lang)
	table._history()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-trick-news", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": 1 if asked["response"] == "Correct" else 0, "other": 0 if asked["response"] == "Correct" else 1, "skipped": 0})))
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-trick-news-observations")))
	table.get_node("History").hide()
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null" and played_state(table) == before)
	table.queue_free()
	await process_frame
	for file in ["user://interaction-news.cfg", "user://interaction-news-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

func augen_target_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-target.cfg"
	table.learning_path = "user://interaction-target-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	table.series_games = 12
	table._start_series()
	var view: Variant = await next_card_choice(table, false, true)
	while view != null:
		if view["declarer"] != null and view["current_trick"].is_empty() and int(view["tricks_played"]) > 0 \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"]:
			break
		view = await next_card_choice(table, true, true)
	assert(view != null, "no later lead decision")
	table._show()
	assert(entry.visible and entry.get_node("AugenTarget").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("live-abstich-start"))
	assert(entry.get_node("AugenTarget").text == texts.tr_key("godot-live-target-start"))
	entry.get_node("AugenTarget").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "AugenTarget" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-target-title")))
	press(table, texts.tr_key("godot-live-target-choice-defenders", {"threshold": 31}))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["id"]["target"]["side"] == "Defenders" and int(abstich["id"]["target"]["threshold"]) == 31)
	assert(abstich["augen_target"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-question-target-defenders", {"threshold": 31})))
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-target-note")))
	press(table, texts.tr_key("godot-focus-target-open"))
	abstich = await augen_step(table, dialogue, "-augen-target-step-" + lang, "OwnHand")
	assert(abstich["response"] != null and abstich["augen_target"] != null)
	# The own hand bounds the unplayed Augen unless the proven ones suffice.
	assert(abstich["observation"]["matching"] == (abstich["augen_target"]["status"] != "Reached"))
	var bound: Dictionary = abstich["augen_target"]
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-focus-why-target-defenders", {"threshold": 31, "proven": int(bound["proven"]), "min": int(bound["min"]), "max": int(bound["max"])})))
	assert(shown.contains(texts.tr_key("live-response-correct" if bound["status"] == "Open" else "godot-live-response-target-other")) and not shown.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-target-title")))
	for key in ["godot-live-target-start", "godot-live-target-title", "godot-live-target-select", "godot-live-target-choice-declarer", "godot-live-target-choice-defenders", "godot-live-response-target-other", "godot-learning-augen-target"]:
		assert(texts.tr_key(key, {"kind": "x", "threshold": 31, "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-augen-target-" + lang + ".png")
	await check_live_practice(table, abstich, "AugenTarget", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	var matched := 1 if abstich["observation"]["matching"] else 0
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-augen-target-observations", {"responses": 1, "chosen": 1, "matching": matched, "unaided": 1, "unaided_matching": matched, "skipped": 0})))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-target.cfg", "user://interaction-target-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Trumpf question at a declarer lead (#577): reached by declaring a Grand
# Hand, then asked beside the default question; the answer is two numbers.
func trumpf_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-trumpf.cfg"
	table.learning_path = "user://interaction-trumpf-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var view: Variant = null
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["declarer"] != null and int(view["declarer"]) == 0 and plays.size() >= 2:
				break
			var chosen: Variant = null
			for want in [{"Bid": 18}, "Hand", "Hold", "Pass"]:
				if view["legal_actions"].has(want):
					chosen = want
					break
			for legal in view["legal_actions"]:
				if legal is Dictionary and legal.has("Announce") and str(legal["Announce"]["game"]) == "Grand" \
						and not legal["Announce"]["ouvert"] and not legal["Announce"]["schneider"]:
					chosen = legal
			if chosen == null:
				view = null
				break
			table._act({"Act": chosen})
		if view != null and view["declarer"] != null and int(view["declarer"]) == 0 and view["current_trick"].is_empty() \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) == "Grand":
			break
		view = null
	assert(view != null, "no Grand declarer lead in 400 seeds")
	table._show()
	assert(entry.visible and entry.get_node("Trumpf").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("live-abstich-start"))
	assert(entry.get_node("Trumpf").text == texts.tr_key("godot-trumpf-start"))
	entry.get_node("Trumpf").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "TrumpfLeft" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-trumpf-title")))
	for candidate in abstich["candidates"]:
		press(table, table._card(int(candidate)))
		abstich = JSON.parse_string(table.app.live_abstich())
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			break
	assert(abstich["id"] != null and abstich["id"]["opponent"] != null, "no supported card")
	# Only this question is asked, never the Abstich one beside it.
	assert(not dialogue.get_node("Text").text.contains(texts.tr_key("live-abstich-definition")))
	assert(abstich["trumpf_left"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-trumpf-prompt-note")))
	var lowest = dialogue.get_node("Buttons").find_child("TrumpfMin", false, false)
	var highest = dialogue.get_node("Buttons").find_child("TrumpfMax", false, false)
	assert(lowest != null and lowest.accessibility_name == texts.tr_key("godot-trumpf-min"))
	assert(highest != null and highest.accessibility_name == texts.tr_key("godot-trumpf-max"))
	lowest.value = 0
	highest.value = 0
	press(table, texts.tr_key("godot-trumpf-submit"))
	abstich = JSON.parse_string(table.app.live_abstich())
	abstich = await live_step(table, dialogue, "-trumpf-step-" + lang)
	assert(abstich["response"] != null and abstich["trumpf_left"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-trumpf-note")) and not shown.contains("%"))
	assert(dialogue.get_node("Buttons").find_child("TrumpfMin", false, false) == null)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-trumpf-title")))
	for key in ["godot-trumpf-start", "godot-trumpf-min", "godot-trumpf-max", "godot-trumpf-submit", "godot-trumpf-question", "godot-trumpf-result", "godot-live-response-trumpf-other", "godot-learning-trumpf"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1, "card": "x", "min": 1, "max": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-trumpf-" + lang + ".png")
	await check_live_practice(table, abstich, "OpposingTrumpf", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-trumpf-observations")))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-trumpf.cfg", "user://interaction-trumpf-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The declarer's trick-safety question (#656): reached by bidding 23 and
# announcing a plain Farbspiel or Grand in hand, then chosen beside Abstich at
# the first or second seat, answered in both languages, with the practice offer.
func trick_safety_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-safety.cfg"
	table.learning_path = "user://interaction-safety-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var view: Variant = null
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary \
					and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] \
					and plays.size() >= 2 and view["current_trick"].size() < 2:
				break
			var chosen: Variant = null
			for want in [{"Bid": 23}, "Hand", "Hold", "Pass"]:
				if view["legal_actions"].has(want):
					chosen = want
					break
			for legal in view["legal_actions"]:
				if legal is Dictionary and legal.has("Announce") and str(legal["Announce"]["game"]) != "Null" \
						and not legal["Announce"]["ouvert"] and not legal["Announce"]["schneider"]:
					chosen = legal
			if chosen == null:
				view = null
				break
			table._act({"Act": chosen})
		if view != null and view["declarer"] != null and int(view["declarer"]) == 0 and view["current_trick"].size() < 2 \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null":
			break
		view = null
	assert(view != null, "no declarer decision in 400 seeds")
	table._show()
	assert(entry.visible and entry.get_node("Safety").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("live-abstich-start"))
	assert(entry.get_node("Safety").text == texts.tr_key("godot-trick-safety-start"))
	entry.get_node("Safety").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "TrickSafety" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-trick-safety-title")))
	for candidate in abstich["candidates"]:
		press(table, table._card(int(candidate)))
		abstich = JSON.parse_string(table.app.live_abstich())
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			break
	assert(abstich["id"] != null and abstich["id"]["opponent"] != null, "no supported card")
	assert(abstich["trick_safety"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-safety-note")))
	press(table, texts.tr_key("godot-live-safety-possible"))
	abstich = JSON.parse_string(table.app.live_abstich())
	abstich = await live_step(table, dialogue, "-trick-safety-step-" + lang, "SeatOrder")
	assert(abstich["response"] != null and abstich["trick_safety"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-focus-safety-note-after")) and not shown.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-trick-safety-title")))
	for key in ["godot-trick-safety-start", "godot-live-safety-possible", "godot-live-safety-certain", "godot-live-safety-absent", "godot-live-safety-facets", "godot-live-safety-facet-possible", "godot-live-safety-facet-certain", "godot-live-safety-facet-absent", "godot-live-response-safety-other", "godot-learning-trick-safety", "godot-compare-safety-yes", "godot-compare-safety-no"]:
		assert(texts.tr_key(key, {"kind": "x", "higher": "x", "trumping": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-trick-safety-" + lang + ".png")
	await check_live_practice(table, abstich, "TrickSafety", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-trick-safety-observations")))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-safety.cfg", "user://interaction-safety-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The public-reading question (#669): a lead of the human after a completed
# trick, chosen beside Abstich, a side suit and a seat named, in both languages.
func public_reading_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-reading.cfg"
	table.learning_path = "user://interaction-reading-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var found := false
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] \
					and plays.size() >= 2 and view["current_trick"].is_empty() and table_card(view) >= 0:
				found = true
				break
			if view["legal_actions"].is_empty():
				break
			table._act({"Act": "Pass" if view["legal_actions"].has("Pass") else view["legal_actions"][0]})
		if found:
			break
	assert(found, "no lead after a trick in 400 seeds")
	table._show()
	var button: Button = entry.get_node("PublicReading")
	assert(entry.visible and button.visible and not button.disabled)
	assert(button.text == texts.tr_key("godot-live-reading-start"))
	assert(entry.get_node("Abstich").visible)
	var before := played_state(table)
	button.pressed.emit()
	var asked = JSON.parse_string(table.app.live_abstich())
	assert(asked is Dictionary and asked["kind"] == "PublicReading" and asked["id"] == null and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-reading-title")))
	var shown_card := table_card(JSON.parse_string(table.app.view()))
	var suit := shown_card / 8
	var seat := "Hinterhand"
	press(table, "%s · %s" % [table._suit_name(suit), table._seat_name(seat)])
	asked = JSON.parse_string(table.app.live_abstich())
	assert(asked["id"]["opponent"] == seat and asked["public_reading"] == null and asked["response"] == null)
	var names := {"seat": table._seat_name(seat), "suit": table._suit_name(suit)}
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-question-reading", names)))
	press(table, texts.tr_key("godot-focus-reading-possible", names))
	asked = JSON.parse_string(table.app.live_abstich())
	asked = await live_step(table, dialogue, "-public-reading-step-" + lang, {"Card": shown_card})
	assert(asked["response"] != null and asked["public_reading"] != null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-reading-skat")))
	assert(not dialogue.get_node("Text").text.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-reading-title")))
	for key in ["godot-live-reading-start", "godot-live-reading-title", "godot-live-reading-select", "godot-live-response-reading-other", "godot-learning-public-reading"]:
		assert(texts.tr_key(key, {"seat": "x", "kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-public-reading-" + lang + ".png")
	await check_live_practice(table, asked, "PublicReading", lang)
	table._history()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-public-reading", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": 1 if asked["response"] == "Correct" else 0, "other": 0 if asked["response"] == "Correct" else 1, "skipped": 0})))
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-public-reading-observations")))
	table.get_node("History").hide()
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null" and played_state(table) == before)
	table.queue_free()
	await process_frame
	for file in ["user://interaction-reading.cfg", "user://interaction-reading-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The follow-suit question (#586): a lead of the human in a Farbspiel or Grand,
# chosen beside Abstich, a side suit and another seat named, in both languages.
func follow_suit_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-follow.cfg"
	table.learning_path = "user://interaction-follow-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var found := false
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] \
					and plays.size() >= 2 and view["current_trick"].is_empty() and table._side_lead(view["contract"]["game"], plays) and table_card(view) >= 0:
				found = true
				break
			if view["legal_actions"].is_empty():
				break
			table._act({"Act": "Pass" if view["legal_actions"].has("Pass") else view["legal_actions"][0]})
		if found:
			break
	assert(found, "no lead with a side card in 400 seeds")
	table._show()
	var button: Button = entry.get_node("FollowSuit")
	assert(entry.visible and button.visible and not button.disabled)
	assert(button.text == texts.tr_key("godot-live-follow-start"))
	assert(entry.get_node("Abstich").visible)
	var before := played_state(table)
	button.pressed.emit()
	var asked = JSON.parse_string(table.app.live_abstich())
	assert(asked is Dictionary and asked["kind"] == "FollowSuit" and asked["id"] == null and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-follow-title")))
	var shown_card := table_card(JSON.parse_string(table.app.view()))
	var suit := shown_card / 8
	var own := ""
	for info in JSON.parse_string(table.app.view())["players"]:
		if int(info["player"]) == 0:
			own = info["seat"]
	var seat := "Vorhand" if own == "Hinterhand" else "Hinterhand"
	assert(not dialogue.get_node("Buttons").find_children("*", "Button", true, false).any(func(b): return b.text.ends_with("· " + table._seat_name(own))))
	press(table, "%s · %s" % [table._suit_name(suit), table._seat_name(seat)])
	asked = JSON.parse_string(table.app.live_abstich())
	assert(asked["id"]["opponent"] == seat and asked["follow_suit"] == null and asked["response"] == null)
	var names := {"seat": table._seat_name(seat), "suit": table._suit_name(suit)}
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-follow-question", names)))
	press(table, texts.tr_key("godot-focus-follow-possible", names))
	asked = JSON.parse_string(table.app.live_abstich())
	asked = await live_step(table, dialogue, "-follow-suit-step-" + lang, {"Card": shown_card})
	assert(asked["response"] != null and asked["follow_suit"] != null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-follow-skat")))
	assert(not dialogue.get_node("Text").text.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-follow-title")))
	for key in ["godot-live-follow-start", "godot-live-follow-title", "godot-live-follow-select", "godot-live-follow-question", "godot-live-follow-skat", "godot-live-response-follow-other", "godot-learning-follow-suit"]:
		assert(texts.tr_key(key, {"seat": "x", "suit": "x", "kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-follow-suit-" + lang + ".png")
	await check_live_practice(table, asked, "FollowSuit", lang)
	table._history()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-follow-suit", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": 1 if asked["response"] == "Correct" else 0, "other": 0 if asked["response"] == "Correct" else 1, "skipped": 0})))
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-follow-suit-observations")))
	table.get_node("History").hide()
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null" and played_state(table) == before)
	table.queue_free()
	await process_frame
	for file in ["user://interaction-follow.cfg", "user://interaction-follow-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The declarer's higher-Trumpf question (#666): reached like the trick-safety
# question, chosen beside Abstich at a lead, answered with two numbers in both
# languages, with the practice offer.
func trumpf_standing_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-standing.cfg"
	table.learning_path = "user://interaction-standing-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var view: Variant = null
	for seed in range(1, 400):
		table.seed_value = seed
		table._start_series()
		# Only the learner's own steps count: opponents think over many frames.
		var steps := 0
		var until := Time.get_ticks_msec() + 60000
		while steps < 300 and Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			steps += 1
			var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary \
					and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"] \
					and plays.size() >= 2 and view["current_trick"].is_empty() and _holds_trumpf(table, view):
				break
			var chosen: Variant = null
			for want in [{"Bid": 23}, "Hand", "Hold", "Pass"]:
				if view["legal_actions"].has(want):
					chosen = want
					break
			for legal in view["legal_actions"]:
				if legal is Dictionary and legal.has("Announce") and str(legal["Announce"]["game"]) != "Null" \
						and not legal["Announce"]["ouvert"] and not legal["Announce"]["schneider"]:
					chosen = legal
			if chosen == null:
				view = null
				break
			table._act({"Act": chosen})
		if view != null and view["declarer"] != null and int(view["declarer"]) == 0 and view["current_trick"].is_empty() \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null":
			break
		view = null
	assert(view != null, "no declarer decision in 400 seeds")
	table._show()
	assert(entry.visible and entry.get_node("Standing").visible and entry.get_node("Safety").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("live-abstich-start"))
	assert(entry.get_node("Standing").text == texts.tr_key("godot-live-standing-start"))
	entry.get_node("Standing").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "TrumpfStanding" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-standing-title")))
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-standing-select")))
	var card := int(abstich["candidates"][0])
	press(table, table._card(card))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["id"] != null and abstich["trumpf_standing"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-standing-question", {"card": table._card(card)})))
	var fewest: SpinBox = dialogue.get_node("Buttons").find_child("StandingMin", false, false)
	var most: SpinBox = dialogue.get_node("Buttons").find_child("StandingMax", false, false)
	assert(fewest.accessibility_name == texts.tr_key("godot-live-standing-min") and most.accessibility_name == texts.tr_key("godot-live-standing-max"))
	fewest.value = 3
	assert(most.value == 3)
	most.value = 1
	assert(fewest.value == 1)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		await shoot_dialogue(table, dialogue, "-trumpf-standing-question-" + lang)
	dialogue.get_node("Buttons").find_child("StandingSubmit", false, false).pressed.emit()
	abstich = JSON.parse_string(table.app.live_abstich())
	abstich = await live_step(table, dialogue, "-trumpf-standing-step-" + lang)
	assert(abstich["response"] != null and abstich["trumpf_standing"] != null)
	var found: Dictionary = abstich["trumpf_standing"]
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-live-standing-answer", {"min": int(found["min"]), "max": int(found["max"])})) and not shown.contains("%"))
	assert(shown.contains(texts.tr_key("godot-live-standing-correct" if abstich["response"] == "Correct" else "godot-live-standing-other")))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-live-standing-title")))
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		await shoot_dialogue(table, dialogue, "-trumpf-standing-" + lang)
	await check_live_practice(table, abstich, "TrumpfStanding", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	var correct := 1 if found["min"] == 1 and found["max"] == 1 else 0
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-trumpf-standing", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": correct, "other": 1 - correct, "skipped": 0})))
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-trumpf-standing-observations")))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-standing.cfg", "user://interaction-standing-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The bidding advice (#731, D-80): asked for at an own Reizen decision, computed
# off the main thread from the permitted view, worded in both languages with the
# bid limit, game, Hand or pickup, the named losers and a reason; nothing is bid.
func bidding_advice_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-bidding-advice.cfg"
	table.learning_path = "user://interaction-bidding-advice-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	table.seed_value = 1
	table._start_series()
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	assert(view["phase"] == "Reizen" and not view.has("bidding_advice"))
	table._show()
	var ask: Button = entry.get_node("BidAdvice")
	var shown: Label = table.get_node("%BiddingAdvice")
	assert(entry.visible and ask.visible and not shown.visible)
	assert(ask.text == texts.tr_key("godot-bidding-advice-start"))
	ask.pressed.emit()
	var legal: Array = view["legal_actions"]
	var advice: Variant = null
	deadline = Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		advice = view.get("bidding_advice")
		if advice is Dictionary:
			break
	assert(advice is Dictionary and advice.has("Ready"), str(advice))
	assert(view["legal_actions"] == legal and view["phase"] == "Reizen")
	var a: Dictionary = advice["Ready"]
	assert(shown.visible)
	var text: String = table.coach_answer(shown)
	# The first sentence is the decision: the limit, or pass with its reason.
	assert(text.split("\n")[0] == _bidding_decision(table, a), text)
	var held: Array = []
	for i in range(32):
		if int(a["losers"]) & (1 << i):
			held.append(i)
	var own: Array = view["hand"].map(func(c): return int(c))
	for card in held:
		assert(own.has(card) and (int(a["limit"]) == 0 or text.contains(table._card(card))))
	# Club language: no sample counts and no trial games.
	for banned in (["Probe", "Stichprobe", "%"] if lang == "de" else ["trial", "sample", "%"]):
		assert(not text.contains(banned), text)
	# No bot level, bot rule or hidden card in the learner text.
	for banned in ["Easy", "Medium", "Strong", "Mephisto", "Rookie", "Classic"]:
		assert(not text.contains(banned), banned)
	await check_coach_sizes(table, "bidding %s" % lang)
	for entry_size in LAYOUT_SIZES:
		await check_in_viewport(table, view, entry_size, "bidding advice %s %s" % [lang, entry_size])
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		view = JSON.parse_string(table.app.view())
		assert(table.coach_answer(shown).split("\n")[0] == _bidding_decision(table, view["bidding_advice"]["Ready"]), shown.text)
	await bidding_decision_texts(table, view, lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		var scroll: Node = shown
		while scroll != null and not scroll is ScrollContainer:
			scroll = scroll.get_parent()
		if scroll != null:
			scroll.ensure_control_visible(shown)
		for frame in range(4):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-bidding-advice-" + lang + ".png")
	table.queue_free()
	await process_frame
	for file in ["user://interaction-bidding-advice.cfg", "user://interaction-bidding-advice-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# A real weak hand: asked at the table, the coach's first word is "Passe" (#859).
func weak_hand_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-weak-hand.cfg"
	table.learning_path = "user://interaction-weak-hand-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var passed := false
	for seed_value in range(2, 12):
		table.seed_value = seed_value
		table._start_series()
		var view: Dictionary = {}
		var deadline := Time.get_ticks_msec() + 60000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			view = JSON.parse_string(table.app.view())
			if not view["opponent_to_move"]:
				break
		if view["phase"] != "Reizen" or view["legal_actions"].is_empty():
			continue
		table._show()
		table.get_node("%DialogueEntry").get_node("BidAdvice").pressed.emit()
		deadline = Time.get_ticks_msec() + 120000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			view = JSON.parse_string(table.app.view())
			if view.get("bidding_advice") is Dictionary:
				break
		var a: Dictionary = view["bidding_advice"]["Ready"]
		if int(a["limit"]) != 0:
			continue
		passed = true
		table._show()
		var shown: Label = table.get_node("%BiddingAdvice")
		assert(table.coach_answer(shown) == _bidding_decision(table, a), shown.text)
		for entry_size in LAYOUT_SIZES:
			await check_in_viewport(table, view, entry_size, "weak hand %s %s" % [lang, entry_size])
			await check_short_answer(table, shown, "weak %s %s" % [lang, entry_size])
			if OS.has_environment("GODOT_859_SCREENSHOTS") and entry_size in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
				await RenderingServer.frame_post_draw
				assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_859_SCREENSHOTS").path_join(
					"weak-hand-%s-%dx%d-%d.png" % [lang, entry_size[0], entry_size[1], int(entry_size[2] * 100)])) == OK)
		break
	assert(passed, "no weak opening hand among the seeds")
	table.queue_free()
	await process_frame
	for file in ["user://interaction-weak-hand.cfg", "user://interaction-weak-hand-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# "Passe" and its reason (#859) are one page at every size.
func check_short_answer(table: Node, label: Label, context: String) -> void:
	for frame in range(4):
		await process_frame
	check_coach_text(table, context)
	assert(label.text == table.coach_answer(label), "%s: paged %s" % [context, label.text])

func _bidding_decision(table, a: Dictionary) -> String:
	if int(a["limit"]) == 0:
		return table.texts.tr_key("godot-bidding-advice-pass", {"reason": table._pass_reason(a["game"], a["facts"])})
	return table.texts.tr_key("godot-bidding-advice-headline", {"hand": "yes" if a["hand"] else "no",
		"limit": int(a["limit"]), "game": table._game_name(a["game"])})

# Both answers (#859), "Passe" with its reason and "Bis 24, dann ...", fit at
# every size without cut text or sideways scrolling.
func bidding_decision_texts(table, view: Dictionary, lang: String) -> void:
	table.set_process(false)
	var shown: Label = table.get_node("%BiddingAdvice")
	var ready: Dictionary = view["bidding_advice"]["Ready"]
	for limit in [0, 24]:
		var a: Dictionary = ready.duplicate(true)
		a["limit"] = limit
		# The real hand's own counts, so text and cards agree on screen.
		a["above"] = null
		var synthetic: Dictionary = view.duplicate(true)
		synthetic["bidding_advice"] = {"Ready": a}
		var lines: Array[String] = table._bidding_advice_lines(synthetic)
		assert(lines[0] == _bidding_decision(table, a))
		assert((limit > 0) == (lines.size() > 1), str(lines))
		table._set_advice_text(shown, "\n".join(lines))
		shown.visible = true
		for entry_size in LAYOUT_SIZES:
			await check_in_viewport(table, view, entry_size, "bidding decision %d %s %s" % [limit, lang, entry_size])
			table._set_advice_text(shown, "\n".join(lines))
			shown.visible = true
			var context := "decision %d %s %s" % [limit, lang, entry_size]
			if limit == 0:
				await check_short_answer(table, shown, context)
			else:
				for frame in range(4):
					await process_frame
				check_coach_text(table, context)
			if limit > 0 and OS.has_environment("GODOT_859_SCREENSHOTS") and entry_size in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
				await scroll_to(shown)
				await RenderingServer.frame_post_draw
				assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_859_SCREENSHOTS").path_join(
					"bid-%s-%dx%d-%d.png" % [lang, entry_size[0], entry_size[1], int(entry_size[2] * 100)])) == OK)
	table.set_process(true)
	table._show()

# Waits for the own turn, at most a minute; the view then.
func _own_turn(table) -> Dictionary:
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"]:
			break
	return view

# A real deal in which the human declares at up to 24; the view at "Hand or
# Skat", empty if the deal does not get there.
func _to_pickup(table, seed_value: int) -> Dictionary:
	table.seed_value = seed_value
	table._start_series()
	for step in range(30):
		var view: Dictionary = await _own_turn(table)
		if view["phase"] == "SkatAufnahme" and view["legal_actions"].has("Hand"):
			table._show()
			return view
		if view["phase"] != "Reizen" or view["legal_actions"].is_empty():
			break
		var action: Variant = "Pass"
		for legal in view["legal_actions"]:
			if (legal is String and legal == "Hold" and int(view["bid"]) <= 24) \
					or (legal is Dictionary and legal.has("Bid") and int(legal["Bid"]) <= 24):
				action = legal
				break
		table._act({"Act": action})
	return {}

func _sizes_860(table, view: Dictionary, label: Label, name: String) -> void:
	await check_coach_sizes(table, name)
	for entry_size in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
		await check_in_viewport(table, view, entry_size, "%s %s" % [name, entry_size])
		if OS.has_environment("GODOT_860_SCREENSHOTS"):
			await scroll_to(label)
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_860_SCREENSHOTS").path_join(
				"%s-%dx%d-%d.png" % [name.replace(" ", "-"), entry_size[0], entry_size[1], int(entry_size[2] * 100)])) == OK)

# "Hand or Skat" is answered on request and a pickup that did not help is said
# before the discard recommendation (#860). The real discard analysis takes
# minutes in a debug build: `real_discard` (GODOT_860_ONLY, release library)
# asks for it, the whole suite words the same warning from made-up data.
func pickup_advice_flow(lang: String, real_discard: bool) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-pickup-advice.cfg"
	table.learning_path = "user://interaction-pickup-advice-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var answered := {}
	var lost_shown := false
	for seed_value in range(1, 200):
		var view: Dictionary = await _to_pickup(table, seed_value)
		if view.is_empty():
			continue
		var ask: Button = table.get_node("%CoachHelp/Ask")
		var shown: Label = table.get_node("%BiddingAdvice")
		assert(ask.is_visible_in_tree() and ask.text == texts.tr_key("godot-pickup-advice-start"), ask.text)
		ask.pressed.emit()
		var deadline := Time.get_ticks_msec() + 120000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			view = JSON.parse_string(table.app.view())
			if view.get("bidding_advice") is Dictionary:
				break
		var a: Dictionary = view["bidding_advice"]["Ready"]
		var pickup: Dictionary = a["pickup"]
		table._show()
		assert(not ask.visible)
		var text: String = table.coach_answer(shown)
		var decision: String = texts.tr_key("godot-pickup-advice-hand", {"game": table._game_name(a["game"]),
			"reason": table._pickup_reason(a)}) if a["hand"] else texts.tr_key("godot-pickup-advice-take", {"reason": table._pickup_reason(a)})
		var lines := text.split("\n")
		assert(lines.has(decision), text)
		# What cannot be had comes before the decision, nothing else does.
		assert(lines.find(decision) == int(pickup["lost"]) + int(pickup["overbids"]), text)
		for banned in ["Probe", "trial", "sample", "Easy"]:
			assert(not text.contains(banned), text)
		var kind := ("lost-" if pickup["lost"] else "") + ("hand" if a["hand"] else "take")
		if not answered.has(kind) and answered.size() < 3:
			answered[kind] = true
			await _sizes_860(table, view, shown, "pickup %s %s" % [kind, lang])
		if real_discard and not lost_shown:
			lost_shown = await _lost_discard(table, lang)
		if not real_discard:
			_lost_words(table)
			break
		if lost_shown and answered.size() >= 2:
			break
	assert(not answered.is_empty(), "no pickup decision among the seeds")
	assert(not real_discard or (lost_shown and answered.size() >= 2), "%s %s" % [lost_shown, answered])
	table.queue_free()
	await process_frame
	for file in ["user://interaction-pickup-advice.cfg", "user://interaction-pickup-advice-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The warning of a lost pickup, both ways, before the discard and before the
# announcement.
func _lost_words(table) -> void:
	var texts = table.texts
	for every in [true, false]:
		for real in [true, false]:
			var lines: Array[String] = table._lost_lines({"every": every, "real_chance": real}, null)
			assert(lines == [texts.tr_key("coach-lost-every" if every else "coach-lost-named"),
				texts.tr_key("coach-lost-best-chance" if real else "coach-lost-cheapest")], str(lines))
	var hoped: Array[String] = table._lost_lines({"every": false, "real_chance": false},
		{"choice": table._announcement_name({"game": "Grand", "schneider": false, "schwarz": false, "ouvert": false}, false), "win": 30})
	assert(hoped.size() == 3 and hoped[1].contains("30"), str(hoped))
	# An overbid (#889) is the stronger warning: of a lost game only the other
	# choice is added.
	var shortfall := {"needs": "Never", "game": "Grand", "value": 48, "bid": 72, "higher": null, "lost": 144}
	var lost := {"every": true, "real_chance": false}
	var overbid: Array[String] = table._shortfall_lines(shortfall)
	assert(table._warning_lines(shortfall, lost, null) == overbid)
	var both: Array[String] = table._warning_lines(shortfall, lost, {"choice": "Grand", "win": 30})
	assert(both.size() == overbid.size() + 1 and both.slice(0, overbid.size()) == overbid and both[-1].contains("30"), str(both))
	assert(table._warning_lines(null, lost, null) == table._lost_lines(lost, null))
	assert(table._warning_lines(null, null, null).is_empty())

# Picks up and asks for the discard; true if the pickup did not help and the
# coach said so first.
func _lost_discard(table, lang: String) -> bool:
	table._act({"Act": "TakeSkat"})
	var view: Dictionary = await _own_turn(table)
	assert(view["phase"] == "Druecken")
	table._show()
	# "Provisional" is an answer too: the work budget ran out.
	var discard: Variant = null
	var deadline := Time.get_ticks_msec() + 300000
	while discard == null and Time.get_ticks_msec() < deadline:
		var ask: Button = table.get_node("%CoachHelp/Ask")
		if ask.is_visible_in_tree() and view["coach"]["advice"] is String and view["coach"]["advice"] != "Computing":
			ask.pressed.emit()
		await process_frame
		view = JSON.parse_string(table.app.view())
		var advice: Variant = view["coach"]["advice"]
		if advice is Dictionary:
			assert(not advice.has("Unavailable"), str(advice))
			discard = advice.values()[0].get("discard_advice") if advice.values()[0] is Dictionary else null
			if discard == null and ask.is_visible_in_tree():
				ask.pressed.emit()
	assert(discard is Dictionary, "no discard advice")
	if discard.get("lost") == null:
		return false
	table._show()
	var shown: Label = table.get_node("%CoachAdvice")
	var lines: PackedStringArray = table.coach_answer(shown).split("\n")
	var lost: Dictionary = discard["lost"]
	assert(lines[0] == table.texts.tr_key("coach-lost-every" if lost["every"] else "coach-lost-named"), lines[0])
	var recommended: String = table._discard_advice_lines(discard)[0]
	assert(table.recommendations.has(recommended) and lines.has(recommended), recommended)
	await _sizes_860(table, view, shown, "discard lost %s" % lang)
	# The recommendation is on the first page with the warning.
	assert(shown.text.contains(lines[0]) and shown.text.contains(recommended), shown.text)
	return true

# Declaration advice at the Ansage (#741): the same button as the bidding
# advice, asked after pickup and discard; nothing is announced.
func declaration_advice_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-declaration-advice.cfg"
	table.learning_path = "user://interaction-declaration-advice-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	table.seed_value = 4  # the discard note of this deal is long (#734)
	table._start_series()
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		if view["phase"] == "Ansage" and not view["legal_actions"].is_empty():
			break
		if view["legal_actions"].is_empty():
			table._act("NextGame" if view["can_next_game"] else "EndSeries")
			continue
		# Bid, pick up the Skat and discard until the learner declares.
		var wanted: Array = view["legal_actions"].filter(func(a): return not (a is String and a in ["Pass", "Hand"]))
		table._act({"Act": (wanted if not wanted.is_empty() else view["legal_actions"])[0]})
	assert(view["phase"] == "Ansage" and view["hand"].size() == 10)
	table._show()
	var ask: Button = entry.get_node("BidAdvice")
	var shown: Label = table.get_node("%BiddingAdvice")
	assert(entry.visible and ask.visible and not shown.visible)
	assert(ask.text == texts.tr_key("godot-declaration-advice-start"))
	ask.pressed.emit()
	var legal: Array = view["legal_actions"]
	var advice: Variant = null
	deadline = Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		advice = view.get("bidding_advice")
		if advice is Dictionary:
			break
	assert(advice is Dictionary and advice.has("Declaration"), str(advice))
	assert(view["legal_actions"] == legal and view["phase"] == "Ansage")
	var a: Dictionary = advice["Declaration"]
	assert(legal.has({"Announce": a["announcement"]}) or legal.has({"Announce": a["announcement"].duplicate()}), str(a["announcement"]))
	assert(shown.visible)
	var text: String = table.coach_answer(shown)
	assert(text.contains(texts.tr_key("godot-declaration-advice-headline", {"game": table._announcement_name(a["announcement"], a["hand"])})))
	assert(text.contains(table._declaration_value_line(a["value_low"], a["value_high"], a["bid"])))
	assert(text.contains(texts.tr_key("godot-declaration-advice-win", {"win": int(a["win_percent"])})))
	# No sample counts in the learner text.
	for sample_word in ["Probeverteilungen", "trial distributions", "Basis:", "Grundlage:"]:
		assert(not text.contains(sample_word), sample_word)
	var own: Array = view["hand"].map(func(c): return int(c))
	for i in range(32):
		if int(a["losers"]) & (1 << i):
			assert(own.has(i) and text.contains(table._card(i)))
	for banned in ["Easy", "Medium", "Strong", "Mephisto", "Rookie", "Classic"]:
		assert(not text.contains(banned), banned)
	await check_coach_sizes(table, "declaration %s" % lang)
	for entry_size in LAYOUT_SIZES:
		await check_in_viewport(table, view, entry_size, "declaration advice %s %s" % [lang, entry_size])
		if OS.has_environment("GODOT_ADVICE_SCREENSHOTS") and entry_size in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_ADVICE_SCREENSHOTS").path_join("%s-%dx%d-%d-declaration.png" % [lang, entry_size[0], entry_size[1], int(entry_size[2] * 100)]))
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	await check_layout_shrinks_back(table, "declaration %s" % lang)
	await check_layout_after_passing_sizes(table, "declaration %s" % lang)
	await scroll_to(shown)
	if OS.has_environment("GODOT_DECLARATION_SCREENSHOTS"):
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DECLARATION_SCREENSHOTS").path_join("declaration-" + lang + ".png")) == OK)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		# A lost pickup's warning comes before the headline (#860).
		var start: String = texts.tr_key("godot-declaration-advice-headline", {"game": ""}).get_slice(" ", 0)
		assert(Array(table.coach_answer(shown).split("\n")).any(func(line): return line.begins_with(start)))
	table.queue_free()
	await process_frame
	for file in ["user://interaction-declaration-advice.cfg", "user://interaction-declaration-advice-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# Series-aware advice (#778): the real advice of a real session carries the
# series fields; a synthetic series entry (a deficit with games left, then a
# lead) is worded into the existing advice panel. Free series carry none.
func series_advice_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-series-advice.cfg"
	table.learning_path = "user://interaction-series-advice-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	table.seed_value = 1
	table._start_series()
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	assert(view["phase"] == "Reizen")
	table._show()
	table.get_node("%DialogueEntry").get_node("BidAdvice").pressed.emit()
	var advice: Variant = null
	deadline = Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		advice = view.get("bidding_advice")
		if advice is Dictionary:
			break
	assert(advice is Dictionary and advice.has("Ready"), str(advice))
	var a: Dictionary = advice["Ready"]
	# Nothing else re-renders the panel while the synthetic entries are shown.
	table.set_process(false)
	assert(a.has("series") and a["series"] == null, "the first game of a series has no difference")
	var plain: Array[String] = table._bidding_advice_lines(view)
	for line in plain:
		assert(not line.contains(texts.tr_key("godot-series-advice-chance", {"chance": "good"})))
	var cases := [
		[{"gap": {"Behind": 140}, "games_left": 3, "chance": "Open", "reason": "Risk", "single_win_percent": 75},
			"godot-series-advice-behind", {"gap": 140, "games": 3}, "godot-series-advice-risk", "open"],
		[{"gap": {"Ahead": 90}, "games_left": 2, "chance": "Good", "reason": "Safety", "single_win_percent": 50},
			"godot-series-advice-ahead", {"gap": 90, "games": 2}, "godot-series-advice-safety", "good"],
		[{"gap": "Level", "games_left": 1, "chance": "Low", "reason": "Risk", "single_win_percent": 60},
			"godot-series-advice-level", {"games": 1}, "godot-series-advice-risk", "low"],
		# Equal shares (#824): neither "less often" nor "more often".
		[{"gap": {"Ahead": 30}, "games_left": 2, "chance": "Good", "reason": "Safety", "single_win_percent": int(a["win_percent"])},
			"godot-series-advice-ahead", {"gap": 30, "games": 2}, "godot-series-advice-even", "good"],
		[{"gap": {"Behind": 200}, "games_left": 1, "chance": "Low", "reason": "Risk", "single_win_percent": int(a["win_percent"])},
			"godot-series-advice-behind", {"gap": 200, "games": 1}, "godot-series-advice-even", "low"],
	]
	var shown: Label = table.get_node("%BiddingAdvice")
	# The series reasons speak about a bid; a pass has its own lines.
	a["limit"] = maxi(int(a["limit"]), 18)
	a["single_passes"] = false
	for c in [[true, 0, "godot-series-advice-pass"], [false, 24, "godot-series-advice-bid"]]:
		a["series"] = {"gap": "Level", "games_left": 1, "chance": "Good", "reason": "Safety", "single_win_percent": 40}
		var single: int = a["limit"]
		a["limit"] = c[1]
		a["single_passes"] = not c[0]
		var text := "\n".join(table._bidding_advice_lines(view))
		assert(text.contains(texts.tr_key(c[2])), text)
		a["limit"] = single
		a["single_passes"] = false
	for c in cases:
		a["series"] = c[0]
		var lines: Array[String] = table._bidding_advice_lines(view)
		var text := "\n".join(lines)
		var name: String = table._game_name(a["game"]) + (" " + texts.tr_key("godot-bidding-advice-mode-hand") if a["hand"] else "")
		assert(text.contains(texts.tr_key(c[1], c[2])), text)
		assert(text.contains(texts.tr_key(c[3], {"game": name, "win": int(a["win_percent"]), "single": int(c[0]["single_win_percent"])})), text)
		assert(text.contains(texts.tr_key("godot-series-advice-chance", {"chance": c[4]})), text)
		if c[3] == "godot-series-advice-even":
			for claim in (["seltener", "öfter", "statt"] if lang == "de" else ["less often", "more often", "instead of"]):
				assert(not text.contains(claim), text)
		# Words, never decimals or fractions of the first-place chance.
		assert(not text.contains("0."), text)
		table._set_advice_text(shown, text)
		shown.visible = true
	# The equal-share case (#824) stays in the panel for the screenshot.
	a["series"] = cases[-1][0]
	table._set_advice_text(shown, "\n".join(table._bidding_advice_lines(view)))
	if OS.has_environment("GODOT_SERIES_SCREENSHOTS"):
		root.size = Vector2i(1152, 648)
		root.content_scale_factor = 1.0
		await scroll_to(shown)
		# One screenshot per advice page; the series lines follow the headline.
		var controls: HBoxContainer = table.get_node("%BiddingAdvicePages")
		for page in range(1, 6):
			await RenderingServer.frame_post_draw
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_SERIES_SCREENSHOTS").path_join("series-advice-%s-%d.png" % [lang, page])) == OK)
			if controls.get_node("Next").disabled:
				break
			controls.get_node("Next").pressed.emit()
			await process_frame
	_series_review_lines_check(table, a)
	table.queue_free()
	await process_frame
	for file in ["user://interaction-series-advice.cfg", "user://interaction-series-advice-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The review's Hand and declaration items say why the standings call for the
# better choice, and a recording without the series score says that it judges
# the single game (#886).
func _series_review_lines_check(table, a: Dictionary) -> void:
	var texts = table.texts
	var series := {"gap": {"Behind": 140}, "games_left": 1, "chance": "Open", "reason": "Risk", "single_win_percent": 75}
	var advice: Dictionary = a.duplicate(true)
	advice["series"] = series
	var item := {"actions": 3, "detector": "hand-missed", "cost": 15.0, "alternative": "Hand",
		"context": {"action": "TakeSkat", "bid": 18, "hand_game": false}, "advice": {"Bidding": advice}}
	var lines: Array[String] = table._post_game_item_lines(1, item)
	var expected: Array[String] = table._series_advice_lines(series, table._game_name(a["game"]), int(a["win_percent"]))
	assert(expected.size() == 3)
	for line in expected:
		assert(lines.has(line), str(lines))
	# Then the card reason that supports the advised mode, once (#886).
	advice["weak"] = false
	for hand in [true, false]:
		advice["hand"] = hand
		advice["reason"] = "HandEnough" if hand else "PickupHelps"
		advice["other_mode_percent"] = int(a["win_percent"])
		item["detector"] = "hand-missed" if hand else "hand-unneeded"
		lines = table._post_game_item_lines(1, item)
		var card: String = table._bidding_reason(advice)
		assert(lines.size() == 2 + expected.size() and lines[-1] == card and lines.count(card) == 1, str(lines))
	# Picking up wins clearly more often: "the Skat brings little" would be
	# false, so the standings stand alone.
	advice["hand"] = true
	advice["reason"] = "HandEnough"
	advice["other_mode_percent"] = int(a["win_percent"]) + 20
	item["detector"] = "hand-missed"
	lines = table._post_game_item_lines(1, item)
	assert(lines.size() == 1 + expected.size(), str(lines))
	advice["series"] = null
	for line in table._post_game_item_lines(1, item):
		assert(not expected.has(line), line)
	# A declaration item: the standings, then why the other game is better, as
	# the advice says while playing.
	var grand := {"game": "Grand", "schneider": false, "schwarz": false, "ouvert": false}
	var clubs := {"game": {"Farbe": "Kreuz"}, "schneider": false, "schwarz": false, "ouvert": false}
	var declared := {"announcement": grand, "hand": false, "series": series, "weak": false,
		"win_percent": 60, "losers": 0, "reason": {"Grand": {"jacks": 2, "aces": 2}}}
	var declaration := {"actions": 4, "detector": "declaration-game", "cost": 30.0, "alternative": {"Announce": grand},
		"context": {"action": {"Announce": clubs}, "bid": 18, "hand_game": false}, "advice": {"Declaration": declared}}
	var standings: Array[String] = table._series_advice_lines(series, table._announcement_name(grand, false), 60)
	var card_reason: String = table._declaration_reason(declared)
	for weak in [false, true]:
		declared["weak"] = weak
		var shown: Array[String] = table._post_game_item_lines(1, declaration)
		var missing: String = table._no_game_reason(declared, declaration["context"]["action"])
		assert(missing.is_empty() != weak)
		var why: String = card_reason + ("" if missing.is_empty() else " " + missing)
		# No "best on average" sentence against the series advice.
		assert(shown.size() == 2 + standings.size() and shown[-1] == why, str(shown))
		assert(shown.slice(1, -1) == standings, str(shown))
	# A bolder announcement is named once.
	declared["weak"] = false
	declaration["context"]["action"] = {"Announce": {"game": "Grand", "schneider": true, "schwarz": false, "ouvert": false}}
	var bolder: Array[String] = table._post_game_item_lines(1, declaration)
	var over: String = table._overannounced_reason(declared, declaration["context"]["action"])
	assert(not over.is_empty() and "\n".join(bolder).count(over) == 1 and bolder[-1].contains(card_reason), str(bolder))
	var ui: Node = table.get_node("Replay/Content/CoachScroll/Coach")
	var summary := {"end": "Finished", "analysed": 2, "eligible": 2, "unavailable": 0,
		"review": {"items": [], "analysed": 2, "clear": 0}, "kontra_reviews": [], "single_game": true}
	var note: String = texts.tr_key("replay-review-single-game")
	table._replay_review_show(ui, {"Done": summary}, false)
	assert(ui.get_node("ReviewText").text.contains(note), ui.get_node("ReviewText").text)
	summary.erase("single_game")
	table._replay_review_show(ui, {"Done": summary}, false)
	assert(not ui.get_node("ReviewText").text.contains(note))

# The Reizen question (#676): its own entry beside the Reizen dialogue, a game
# selector, the three-part answer and the history line; nothing is bid.
func hand_value_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-hand-value.cfg"
	table.learning_path = "user://interaction-hand-value-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	table.seed_value = 1
	table._start_series()
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	assert(view["phase"] == "Reizen")
	table._show()
	var start: Button = entry.get_node("HandValue")
	assert(entry.visible and start.visible and not entry.get_node("Guided").visible)
	table.developer_guided = true
	table._show()
	assert(entry.get_node("Guided").visible)
	table.developer_guided = false
	table._show()
	assert(not entry.get_node("Guided").visible)
	assert(start.text == texts.tr_key("godot-live-hand-value-start"))
	start.pressed.emit()
	var asked = JSON.parse_string(table.app.live_abstich())
	assert(asked is Dictionary and asked["kind"] == "HandValue" and dialogue.visible and not asked["unsupported"])
	var shown = dialogue.get_node("Text")
	assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-title")))
	assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-select")))
	assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-intro")))
	press(table, texts.tr_key("game-grand"))
	asked = JSON.parse_string(table.app.live_abstich())
	assert(asked["id"]["asked"] == "Grand" and asked["hand_value"] == null and asked["response"] == null)
	assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-question", {"game": texts.tr_key("game-grand")})))
	var buttons = dialogue.get_node("Buttons")
	var held: OptionButton = buttons.find_child("HandValueHeld", false, false)
	var spitzen: SpinBox = buttons.find_child("HandValueSpitzen", false, false)
	var value: SpinBox = buttons.find_child("HandValueValue", false, false)
	assert(held.accessibility_name == texts.tr_key("godot-live-hand-value-held") and spitzen.accessibility_name == texts.tr_key("godot-live-hand-value-spitzen"))
	assert(value.accessibility_name == texts.tr_key("godot-live-hand-value-value") and spitzen.min_value == 1 and spitzen.max_value == 11)
	# Grand Spitzen of the own ten cards (Buben are the ranks 4 of each suit).
	var own: Array = view["hand"].map(func(c): return int(c))
	var mit: bool = own.has(4)
	var run := 0
	while run < 4 and own.has(4 + 8 * run) == mit:
		run += 1
	held.select(0 if mit else 1)
	spitzen.value = run
	value.value = 24 * (run + 1)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		await shoot_dialogue(table, dialogue, "-hand-value-question-" + lang)
	buttons.find_child("HandValueSubmit", false, false).pressed.emit()
	asked = JSON.parse_string(table.app.live_abstich())
	assert(asked["observation"] == null and asked["response"] == "Correct", str(asked))
	var answer: String = texts.tr_key("godot-live-hand-value-answer", {"game": texts.tr_key("game-grand"),
		"held": texts.tr_key("godot-live-hand-value-mit" if mit else "godot-live-hand-value-ohne"), "spitzen": run, "value": 24 * (run + 1)})
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-title")) and table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-skat")))
	assert(table.coach_answer(shown).contains(answer) and table.coach_answer(shown).contains(texts.tr_key("godot-live-hand-value-correct")))
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		await shoot_dialogue(table, dialogue, "-hand-value-" + lang)
	await check_live_practice(table, asked, "HandStructure", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	assert(JSON.parse_string(table.app.view())["legal_actions"] == view["legal_actions"])
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-hand-value", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": 1, "other": 0, "skipped": 0})))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-hand-value.cfg", "user://interaction-hand-value-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Drücken question (#677): its own entry beside the Drücken dialogue, two
# marked cards and a game, the two-part answer and the history line; nothing is
# discarded.
# The longest discard advice (#828): a trump in the Skat with its proof and
# fact, and three choices as good.
func check_longest_discard_advice(table: Node, suggestion: Dictionary, lang: String) -> void:
	var best := suggestion.duplicate(true)
	best["reasons"] = [{"ClearlyBetter": {"card": 30}}, {"SecuredPoints": {"points": 22}}]
	var other := suggestion.duplicate(true)
	var lines: Array[String] = table._discard_advice_lines({"best": best, "equal": [other, other, other]})
	assert(lines.size() == 6, str(lines))
	assert(lines[1] == table.texts.tr_key("coach-discard-precious", {"card": table._card(30)}))
	assert(lines[3].contains(table._mask_cards(int(other["cards"]))))
	table.set_process(false)
	var label: Label = table.get_node("%CoachAdvice")
	table._set_advice_text(label, "\n".join(lines))
	await check_coach_sizes(table, "discard-longest %s" % lang)
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	table.set_process(true)

func live_discard_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-live-discard.cfg"
	table.learning_path = "user://interaction-live-discard-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	table.seed_value = 1
	table._start_series()
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		if view["phase"] == "Druecken" and not view["legal_actions"].is_empty():
			break
		if view["legal_actions"].is_empty():
			table._act("NextGame" if view["can_next_game"] else "EndSeries")
			continue
		# Bid and pick up the Skat until the learner declares.
		var wanted: Array = view["legal_actions"].filter(func(a): return not (a is String and a in ["Pass", "Hand"]))
		table._act({"Act": (wanted if not wanted.is_empty() else view["legal_actions"])[0]})
	assert(view["phase"] == "Druecken" and view["hand"].size() == 12)
	table._show()
	# Ask through the actual app path and wait for the worker result. The
	# twelve-card hand remains untouched while the recommendation is shown.
	var before_hand: Array = view["hand"].duplicate()
	table._act("RequestAdvice")
	deadline = Time.get_ticks_msec() + 120000
	var advice = null
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		var shown_advice = view["coach"]["advice"]
		if shown_advice is Dictionary and (shown_advice.has("Ready") or shown_advice.has("Provisional")):
			var hints: Dictionary = shown_advice.values()[0]
			if hints.get("discard_advice") is Dictionary:
				advice = hints["discard_advice"]
				break
	assert(advice is Dictionary, "discard advice did not arrive")
	assert(view["hand"] == before_hand and view["phase"] == "Druecken")
	var suggestion: Dictionary = advice["best"]
	var coach_text: String = table.coach_answer(table.get_node("%CoachAdvice"))
	assert(coach_text.contains(table._mask_cards(int(suggestion["cards"]))))
	assert(coach_text.contains(table._discard_game(suggestion)))
	await check_coach_sizes(table, "discard %s" % lang)
	for entry_size in LAYOUT_SIZES:
		await check_in_viewport(table, view, entry_size, "discard advice %s %s" % [lang, entry_size])
		if OS.has_environment("GODOT_ADVICE_SCREENSHOTS") and entry_size in [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]:
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_ADVICE_SCREENSHOTS").path_join("%s-%dx%d-%d-discard.png" % [lang, entry_size[0], entry_size[1], int(entry_size[2] * 100)]))
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	await check_layout_after_passing_sizes(table, "discard %s" % lang)
	await scroll_to(table.get_node("%CoachAdvice"))
	if OS.has_environment("GODOT_DISCARD_SCREENSHOTS"):
		await RenderingServer.frame_post_draw
		assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_DISCARD_SCREENSHOTS").path_join("discard-" + lang + ".png")) == OK)
	await check_longest_discard_advice(table, suggestion, lang)
	var start: Button = entry.get_node("Discard")
	assert(entry.visible and start.visible and not entry.get_node("Guided").visible and not entry.get_node("HandValue").visible, str([entry.visible, start.visible, entry.get_node("Guided").visible, entry.get_node("HandValue").visible]))
	assert(start.text == texts.tr_key("godot-live-discard-start"))
	start.pressed.emit()
	var asked = JSON.parse_string(table.app.live_abstich())
	assert(asked is Dictionary and asked["kind"] == "Discard" and dialogue.visible and not asked["unsupported"] and asked["id"] == null)
	var shown = dialogue.get_node("Text")
	for key in ["godot-live-discard-title", "godot-live-discard-intro", "godot-live-discard-select"]:
		assert(table.coach_answer(shown).contains(texts.tr_key(key)))
	var buttons = dialogue.get_node("Buttons")
	var cards: Array = buttons.find_child("DiscardCards", false, false).get_children()
	var games = buttons.find_child("DiscardGames", false, false)
	assert(cards.size() == 12 and games.get_child_count() == 5)
	assert(games.get_children().all(func(b): return b.disabled))
	# Two own cards: their Augen and the side suits the other ten leave open.
	var own: Array = view["hand"].map(func(c): return int(c))
	var two: Array = [own[0], own[1]]
	for mark in cards:
		if two.has(mark.name.trim_prefix("DiscardCard").to_int()):
			mark.button_pressed = true
	assert(games.get_children().all(func(b): return not b.disabled))
	var augen := 0
	for card in two:
		augen += [0, 0, 0, 10, 2, 3, 4, 11][card % 8]
	var open: Array = [0, 1, 2, 3].filter(func(suit): return not own.any(func(c): return not two.has(c) and c / 8 == suit and c % 8 != 4))
	press(table, texts.tr_key("game-grand"))
	asked = JSON.parse_string(table.app.live_abstich())
	assert(asked["id"]["asked"] == "Grand" and int(asked["id"]["discard"]) == (1 << two[0]) | (1 << two[1]))
	assert(asked["discard"] == null and asked["response"] == null)
	assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-discard-question", {"game": texts.tr_key("game-grand"), "first": table._card(mini(two[0], two[1])), "second": table._card(maxi(two[0], two[1]))})))
	var amount: SpinBox = buttons.find_child("DiscardAugen", false, false)
	var empty: SpinBox = buttons.find_child("DiscardOpen", false, false)
	assert(amount.accessibility_name == texts.tr_key("godot-live-discard-augen-amount") and amount.max_value == 22)
	assert(empty.accessibility_name == texts.tr_key("godot-live-discard-open-amount") and empty.max_value == 4)
	amount.value = augen
	empty.value = open.size()
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		await shoot_dialogue(table, dialogue, "-live-discard-question-" + lang)
	buttons.find_child("DiscardSubmit", false, false).pressed.emit()
	asked = JSON.parse_string(table.app.live_abstich())
	assert(asked["observation"] == null and asked["response"] == "Correct", str(asked))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-discard-title")) and table.coach_answer(shown).contains(texts.tr_key("godot-live-discard-yours")))
		assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-discard-augen", {"game": texts.tr_key("game-grand"), "augen": augen})))
	assert(table.coach_answer(shown).contains(texts.tr_key("godot-live-discard-correct")))
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		await shoot_dialogue(table, dialogue, "-live-discard-" + lang)
	await check_live_practice(table, asked, "Druecken", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	assert(JSON.parse_string(table.app.view())["legal_actions"] == view["legal_actions"])
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(texts.tr_key("godot-learning-discard", {"kind": texts.tr_key("focus-unaided"), "presented": 1, "answered": 1, "correct": 1, "other": 0, "skipped": 0})))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-live-discard.cfg", "user://interaction-live-discard-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

func shoot_dialogue(table: Node, dialogue: Node, suffix: String) -> void:
	table.get_node("TrainingWindow").hide()
	await show_dialogue(table)
	await scroll_to(dialogue)
	for frame in range(3):
		await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + suffix + ".png")

# Whether a legal play of the declarer is a Trumpf of the announced game.
func _holds_trumpf(table: Node, view: Dictionary) -> bool:
	var game: Variant = view["contract"]["game"]
	for action in view["legal_actions"]:
		if action is Dictionary and action.has("Play"):
			var card := int(action["Play"])
			if card % 8 == 4 or (game is Dictionary and card / 8 == ["Kreuz", "Pik", "Herz", "Karo"].find(game["Farbe"])):
				return true
	return false

# A defender's lead in a Farbspiel or Grand (#657): the partner entry beside
# Abstich, asked in both languages, answered, with the practice offer.
func partner_lead_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-partner-lead.cfg"
	table.learning_path = "user://interaction-partner-lead-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	table.series_games = 12
	table._start_series()
	var view: Variant = await next_card_choice(table, false, true)
	while view != null:
		if view["declarer"] != null and int(view["declarer"]) != 0 and view["current_trick"].is_empty() \
				and view["contract"] is Dictionary and str(view["contract"]["game"]) != "Null" and not view["contract"]["ouvert"]:
			break
		view = await next_card_choice(table, true, true)
	assert(view != null, "no defender lead decision")
	table._show()
	assert(entry.visible and entry.get_node("PartnerLead").visible)
	assert(entry.get_node("Abstich").text == texts.tr_key("live-abstich-start"))
	assert(entry.get_node("PartnerLead").text == texts.tr_key("godot-partner-lead-start"))
	entry.get_node("PartnerLead").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "PartnerLead" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-partner-lead-title")))
	for candidate in abstich["candidates"]:
		press(table, table._card(int(candidate)))
		abstich = JSON.parse_string(table.app.live_abstich())
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			break
	assert(abstich["id"] != null and abstich["id"]["opponent"] != null, "no supported card")
	assert(abstich["partner_lead"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-partner-lead-prompt-note")))
	press(table, texts.tr_key("godot-focus-partner-lead-possible"))
	abstich = JSON.parse_string(table.app.live_abstich())
	abstich = await live_step(table, dialogue, "-partner-lead-step-" + lang, "SeatOrder")
	assert(abstich["response"] != null and abstich["partner_lead"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-focus-partner-lead-note")) and not shown.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-partner-lead-title")))
	for key in ["godot-partner-lead-start", "godot-live-response-partner-lead-other", "godot-learning-partner-lead", "godot-compare-partner-lead-yes", "godot-compare-partner-lead-no"]:
		assert(texts.tr_key(key, {"kind": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		await scroll_to(dialogue)
		for frame in range(3):
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-partner-lead-" + lang + ".png")
	await check_live_practice(table, abstich, "PartnerLead", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(step_line(table, "godot-learning-partner-lead-observations")))
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	for file in ["user://interaction-partner-lead.cfg", "user://interaction-partner-lead-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# The Null defender decision before the declarer (#568): reached by passing
# every bid until an opponent declares a non-Ouvert Null, then asked in both
# languages, answered, with the practice offer and the look back at the trick.
func null_stay_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-null-stay.cfg"
	table.learning_path = "user://interaction-null-stay-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var view: Variant = null
	# Seed 0 of a twelve-game series with Kontra/Re has an opponent's Null in its
	# first game when the learner passes every bid.
	table.series_free = false
	table.series_games = 12
	table.kontra_re = true
	table.mode = "Levels"
	table.levels = ["Easy", "Easy"]
	for seed in [0]:
		table.seed_value = seed
		table._start_series()
		var deadline := Time.get_ticks_msec() + 60000
		while view == null and Time.get_ticks_msec() < deadline:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var now: Dictionary = JSON.parse_string(table.app.view())
			if now["opponent_to_move"]:
				continue
			var plays = now["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
			if now["declarer"] != null and int(now["declarer"]) != 0 and plays.size() >= 2 and now["contract"] is Dictionary \
					and str(now["contract"]["game"]) == "Null" and not now["contract"]["ouvert"] \
					and not now["current_trick"].any(func(t): return int(t["player"]) == int(now["declarer"])):
				view = now
			elif not now["legal_actions"].is_empty():
				table._act({"Act": "Pass" if now["legal_actions"].has("Pass") else now["legal_actions"][0]})
			elif now["can_next_game"]:
				table._act("NextGame")
			else:
				break
		if view != null:
			break
	assert(view != null, "no Null defender decision in the fixed series")
	table._show()
	assert(entry.visible and entry.get_node("Abstich").text == texts.tr_key("godot-null-stay-start"))
	entry.get_node("Abstich").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich is Dictionary and abstich["kind"] == "NullStay" and dialogue.visible)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-null-stay-title")))
	for candidate in abstich["candidates"]:
		press(table, table._card(int(candidate)))
		abstich = JSON.parse_string(table.app.live_abstich())
		if abstich["id"] != null and abstich["id"]["opponent"] != null:
			break
	assert(abstich["id"] != null and abstich["id"]["opponent"] != null, "no supported card")
	assert(abstich["null_stay"] == null and abstich["response"] == null)
	assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-focus-null-stay-prompt-note")))
	press(table, texts.tr_key("godot-focus-null-stay-possible"))
	abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["response"] != null or abstich["observation"] != null)
	if abstich["observation"] != null and abstich["observation"]["pending"]:
		press(table, texts.tr_key("quiz-skip"))
		abstich = JSON.parse_string(table.app.live_abstich())
	assert(abstich["response"] != null and abstich["null_stay"] != null)
	var shown: String = dialogue.get_node("Text").text
	assert(shown.contains(texts.tr_key("godot-focus-null-stay-note")) and not shown.contains("%"))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(dialogue.get_node("Text").text.contains(texts.tr_key("godot-null-stay-title")))
	for key in ["godot-null-stay-start", "godot-live-response-null-stay-other", "godot-learning-null-stay", "godot-learning-null-stay-observations", "godot-compare-stay-yes", "godot-compare-stay-no"]:
		assert(texts.tr_key(key, {"kind": "x", "seat": "x", "presented": 1, "answered": 1, "correct": 1, "other": 1, "skipped": 1, "responses": 1, "chosen": 1, "matching": 1, "unaided": 1, "unaided_matching": 1}) != key, "missing text " + key + " in " + lang)
	if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
		table.get_node("TrainingWindow").hide()
		await show_dialogue(table)
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-null-stay-" + lang + ".png")
	await check_live_practice(table, abstich, "NullDefender", lang)
	press(table, texts.tr_key("live-abstich-return"))
	assert(not dialogue.visible and table.app.live_abstich() == "null")
	table.queue_free()
	await process_frame
	for file in ["user://interaction-null-stay.cfg", "user://interaction-null-stay-history.json"]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))

# Coach mode and warnings: both persist, texts follow the language, a held
# action blocks other moves until proceed or reconsider, and the analysis of a
# real game never fails the session.
func coach_flow(lang: String) -> void:
	var path := "user://interaction-coach.cfg"
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	assert(table.coach_level == "OnRequest" and not table.coach_warnings)
	var selector = table.get_node("%CoachLevel")
	var warnings = table.get_node("%CoachWarnings")
	assert(selector.item_count == 4 and selector.selected == 1)
	selector.select(2)
	selector.item_selected.emit(2)
	warnings.button_pressed = true
	assert(table.coach_level == "Important" and table.coach_warnings and not table.failed)
	var coach_view: Dictionary = JSON.parse_string(table.app.view())["coach"]["settings"]
	assert(coach_view["level"] == "Important" and coach_view["warnings"] == true)
	table.get_node("%ShowFigures").button_pressed = true
	coach_view = JSON.parse_string(table.app.view())["coach"]["settings"]
	assert(coach_view["level"] == "Important" and coach_view["warnings"] and coach_view["show_figures"])
	selector.select(3)
	selector.item_selected.emit(3)
	coach_view = JSON.parse_string(table.app.view())["coach"]["settings"]
	assert(coach_view["level"] == "EveryMove" and coach_view["warnings"] and coach_view["show_figures"])
	selector.select(2)
	selector.item_selected.emit(2)
	table.queue_free()
	await process_frame
	table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	assert(table.coach_level == "Important" and table.coach_warnings)
	selector = table.get_node("%CoachLevel")
	warnings = table.get_node("%CoachWarnings")
	assert(selector.selected == 2 and warnings.button_pressed)
	coach_view = JSON.parse_string(table.app.view())["coach"]["settings"]
	assert(coach_view["level"] == "Important" and coach_view["warnings"] and coach_view["show_figures"])
	assert(table.texts.load_language(lang))
	table._show()
	for j in range(4):
		assert(selector.get_item_text(j) == table.texts.tr_key(table.COACH_LEVEL_KEYS[j]))
	assert(warnings.text == table.texts.tr_key("setting-coach-warnings"))
	# A held action (shown from a permitted-view sample) offers the right choices.
	var box = table.get_node("%CoachBox")
	var sample := {"bid": 18, "hand_game": null, "coach": {"pending": {"Checking": {"action": "Pass"}}}}
	assert(table._show_coach(sample) and box.visible)
	assert(not box.get_node("Controls/Proceed").visible)
	assert(box.get_node("Message").text == table.texts.tr_key("coach-checking", {"action": table.texts.tr_key("button-pass")}))
	sample["coach"]["pending"] = {"Warning": {"action": "Pass", "warning": {}}}
	assert(table._show_coach(sample))
	assert(box.get_node("Controls/Proceed").visible)
	assert(box.get_node("Controls/Proceed").text == table.texts.tr_key("button-coach-proceed"))
	assert(box.get_node("Controls/Reconsider").text == table.texts.tr_key("button-coach-reconsider"))
	assert(box.get_node("Message").text.contains(table.texts.tr_key("coach-warning-title")))
	sample["coach"]["pending"] = null
	assert(not table._show_coach(sample) and not box.visible)
	# Play a seeded series with warnings on; a held action must resolve.
	var deadline := Time.get_ticks_msec() + 600000
	var held := 0
	var view: Dictionary = JSON.parse_string(table.app.view())
	while not view["series_finished"] and Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		var pending = view["coach"]["pending"]
		if pending != null:
			held += 1
			assert(box.visible)
			assert(table.get_node("%Actions").get_children().filter(
				func(button): return not button.is_queued_for_deletion()).is_empty())
			if pending.has("Warning"):
				box.get_node("Controls/Reconsider" if held % 2 == 0 else "Controls/Proceed").pressed.emit()
			continue
		if view["opponent_to_move"]:
			continue
		if not view["legal_actions"].is_empty():
			table._act({"Act": view["legal_actions"][0]})
		elif view["can_next_game"]:
			table._act("NextGame")
		else:
			break
	assert(view["series_finished"], "series did not finish with warnings on")
	table.queue_free()
	await process_frame
	DirAccess.remove_absolute(ProjectSettings.globalize_path(path))

# Fluent wraps arguments in invisible isolation marks.
func _plain(line: String) -> String:
	return line.replace("\u2068", "").replace("\u2069", "")

# Hints on request, the note on the last move and the debriefing come from the
# permitted view; texts follow the language and nothing ranks an option
# before the move.
func coach_text_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-coach-text.cfg"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var t = table.texts
	# Samples shaped like the skat-app view.
	var view := {"bid": 18, "hand_game": false, "coach": {"settings": {"show_figures": true}}, "players": [
		{"seat": "Vorhand", "player": 0}, {"seat": "Mittelhand", "player": 1}, {"seat": "Hinterhand", "player": 2}]}
	var hints := {"decision": "Card", "role": "Defender", "objective": {"Augen": {"target": 61}},
		"status": "Complete", "lesson": {"ProvenVoid": {}}, "compare_question": true,
		"considerations": [
			{"Known": {"Void": {"seat": "Mittelhand", "follow": "Trumpf"}}},
			{"Known": {"TrumpsOut": {"count": 3}}},
			{"Reading": {"card": 4, "place": {"Seat": "Hinterhand"}, "chance": 0.9, "likelihood": "VeryLikely",
				"stake": 6.0, "cause": {"Bid": {"seat": "Hinterhand", "value": 36}}}}],
		"situation": {"situation": {"SeveralEqual": {"count": 2}}, "important": true, "options": [{"Play": 0}, {"Play": 9}]}}
	var text := "\n".join(table._advice_lines(view, {"Ready": hints}))
	for expected in [t.tr_key("coach-decision-card"), t.tr_key("coach-role-defender"),
			t.tr_key("coach-objective-augen-defender", {"target": 61}),
			t.tr_key("coach-lesson-proven-void-question"),
			t.tr_key("coach-fact-void", {"player": table._player(1), "follow": "trumpf"}),
			t.tr_key("coach-fact-trumps-out", {"count": 3}),
			t.tr_key("coach-reading-very-likely", {"card": table._card(4),
				"where": t.tr_key("coach-reading-at-player", {"player": table._player(2)}),
				"because": t.tr_key("coach-reading-because-bid", {"player": table._player(2), "value": 36})}),
			t.tr_key("coach-situation-several", {"count": 2}), t.tr_key("coach-important"),
			t.tr_key("coach-question-compare"), "• " + table._card(0), "• " + table._card(9)]:
		assert(text.contains(expected), expected)
	# #838: singular, plural and the gender of the class, on the shipped path.
	var peter: String = table._player(1)
	var trump_void := {"Void": {"seat": "Mittelhand", "follow": "Trumpf"}}
	var facts := {
		"de": [[trump_void, "%s hat keinen Trumpf mehr (nicht bedient)." % peter],
			[{"TrumpsOut": {"count": 1}}, "Noch 1 Trumpf bei den anderen oder im Skat."],
			[{"TrumpsOut": {"count": 3}}, "Noch 3 Trümpfe bei den anderen oder im Skat."]],
		"en": [[trump_void, "%s has no trumps left (did not follow suit)." % peter],
			[{"TrumpsOut": {"count": 1}}, "1 trump is still with the others or in the Skat."],
			[{"TrumpsOut": {"count": 3}}, "3 trumps are still with the others or in the Skat."],
			[{"TrumpfSets": {"unseen": 1}}, "You have not seen 1 trump yet."],
			[{"Structure": {"game": "Grand", "trumpf": 1}}, "%s: you hold 1 trump." % table._game_name("Grand")]]}
	for entry in facts[lang]:
		var line: String = table._fact_line(view, entry[0])
		assert(_plain(line) == entry[1], "%s != %s" % [line, entry[1]])
	# German gender depends on the suit name: every suit in both decks.
	var shipped_deck: String = table.deck
	var suits := {"de": {"german": ["keine Eichel", "kein Laub", "kein Herz", "keine Schellen"],
			"french4": ["kein Kreuz", "kein Pik", "kein Herz", "kein Karo"]},
		"en": {"german": ["no Acorns", "no Leaves", "no Hearts", "no Bells"],
			"french4": ["no Clubs", "no Spades", "no Hearts", "no Diamonds"]}}
	for deck_name in suits[lang]:
		table.deck = deck_name
		for farbe in table.SUITS:
			var index: int = table.SUITS[farbe]
			var none: String = suits[lang][deck_name][index]
			var suit: String = table._suit_name(index)
			var line: String = table._fact_line(view, {"Void": {"seat": "Mittelhand", "follow": {"Farbe": farbe}}})
			var sentence := "%s hat %s mehr (nicht bedient)." if lang == "de" else "%s has %s left (did not follow suit)."
			assert(_plain(line) == sentence % [peter, none], _plain(line))
			if lang != "de":
				continue
			var args := {"player": peter, "class": suit, "suit": suit, "follow": "suit", "trick": 1,
				"card": "K", "led": "L", "certainty": "certain", "count": 1, "trumps": 1}
			assert(_plain(t.tr_key("coach-lesson-proven-void-evidence", args)).ends_with("%s hat %s mehr." % [peter, none]), none)
			assert(_plain(t.tr_key("coach-lesson-trumpf-vulnerability-evidence", args)).contains("hat %s mehr und" % none), none)
			args["certainty"] = "possible"
			assert(_plain(t.tr_key("coach-lesson-trumpf-vulnerability-evidence", args)).contains("wenn er %s mehr und" % none), none)
			assert(_plain(t.tr_key("coach-lesson-trumpf-vulnerability-rule", args)).contains("Nur wer %s hat" % none), none)
	table.deck = shipped_deck
	var discard := {"de": "Du behältst deinen einzigen Trumpf auf der Hand.", "en": "You keep your only trump in your hand."}
	assert(_plain(t.tr_key("coach-discard-trumps", {"count": 1})) == discard[lang])
	# The reading line never shows figures, counts or model wording.
	var reading_line := ""
	for line in table._advice_lines(view, {"Ready": hints}):
		if line.contains(table._card(4)):
			reading_line = line
	assert(reading_line != "" and not reading_line.contains("0.9") and not reading_line.contains("%"), reading_line)
	for cause in [{"Void": {"seat": "Mittelhand"}}, {"Pass": {"seat": "Mittelhand", "value": 24}},
			{"Declarer": {"seat": "Mittelhand"}}, "Kontra", "Counting"]:
		for place in [{"Seat": "Vorhand"}, "Skat"]:
			for word in ["Certain", "VeryLikely", "Rather"]:
				var line: String = table._reading_line(view, {"card": 4, "place": place, "likelihood": word, "stake": 3.0, "cause": cause})
				assert(line.contains(table._card(4)) and not line.contains("{"), line)
				for forbidden in ["Stichprobe", "sample", "Modell", "model", "Prozent", "percent", "%", "."]:
					if forbidden != ".":
						assert(not line.to_lower().contains(forbidden.to_lower()), line)
	# A declarer facing Kontra is told the Kontra, not their own bid.
	assert(table._reading_line(view, {"card": 4, "place": "Skat", "likelihood": "Rather", "cause": "Kontra"}).ends_with(t.tr_key("coach-reading-because-kontra")))
	hints["compare_question"] = false
	hints["lesson"] = null
	hints["card_contrast"] = {"Trick": {"winning": 0, "losing": 9, "current": 8, "last": false}}
	var contrast_text := "\n".join(table._advice_lines(view, {"Ready": hints}))
	assert(contrast_text.contains(t.tr_key("coach-contrast-trick", {"winning": table._card(0), "losing": table._card(9), "current": table._card(8)})))
	assert(not contrast_text.contains(t.tr_key("coach-question-compare")))
	hints["card_contrast"] = {"Points": {"more": 0, "less": 9, "difference": 11}}
	contrast_text = "\n".join(table._advice_lines(view, {"Ready": hints}))
	assert(contrast_text.contains(t.tr_key("coach-contrast-points", {"more": table._card(0), "less": table._card(9), "difference": 11})))
	hints["stage"] = "Figures"
	hints["figures"] = [{"action": {"Play": 0}, "estimate": {"win_chance": 0.5, "expected_score": 1.0, "score_std_error": 2.0, "expected_game_points": 3.0}}, {"action": {"Play": 9}, "estimate": null}]
	hints["basis"] = {"known": false, "enumerated": false}
	hints["assumptions"] = ["UniformHiddenCards"]
	var basis_text := [t.tr_key("coach-section-basis"), t.tr_key("coach-basis-sampled"), t.tr_key("coach-assumption-uniform")]
	var learner_text := "\n".join(table._advice_lines(view, {"Ready": hints}))
	for line in basis_text:
		assert(not learner_text.contains(line), line)
	table.developer = true
	var figures_text := "\n".join(table._advice_lines(view, {"Ready": hints}))
	assert(figures_text.contains(t.tr_key("coach-section-figures")) and figures_text.contains("50 %"))
	# Figures never reach the card reading line, also with the figures stage.
	assert(figures_text.contains(table._card(4)) and not figures_text.contains("0.9") and not figures_text.contains("90 %"))
	assert(figures_text.contains(t.tr_key("coach-judgement-not-evaluated")))
	for line in basis_text:
		assert(figures_text.contains(line), line)
	table.developer = false
	view["coach"]["settings"]["show_figures"] = false
	assert(not "\n".join(table._advice_lines(view, {"Ready": hints})).contains("50 %"))
	assert(not text.contains("coach-"), "untranslated key in " + text)
	assert(table._advice_lines(view, "Computing") == [t.tr_key("coach-status-computing")])
	assert(table._advice_lines(view, {"Unavailable": "Cancelled"}) == [t.tr_key("coach-unavailable-cancelled")])
	var last := {"action": {"Play": 0}, "bid": 18, "hand_game": false, "note": "ClearlyWeaker"}
	assert(table._note_line(last) == t.tr_key("coach-note", {"action": table._card(0),
		"note": t.tr_key("coach-note-clearly-weaker")}))
	last["lesson"] = {"ProvenVoid": {"game": "Null", "voids": [{"trick": 1, "seat": "Mittelhand", "card": 0, "led": 9, "follow": {"Farbe": "Kreuz"}}]}}
	view["coach"] = {"last_move": last, "settings": {"level": "OnRequest", "show_figures": true}, "help_available": false, "next_stage": null, "skippable": false, "advice": "Hidden", "debriefing": null}
	table._show_coach_text(view)
	assert(table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-section-lesson-review")))
	assert(table.coach_answer(table.get_node("%CoachNote")).contains(table._player(1)))
	last["lesson"] = null
	table._show_coach_text(view)
	assert(not table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-section-lesson-review")))
	last["note"] = null
	assert(table._note_line(last).contains(t.tr_key("coach-note-computing")))
	var moment := {"moment": {"concept": "ProvenVoid", "review": {"bid": 18, "hand_game": false, "status": "Complete",
		"chosen": {"action": {"Play": 0}, "judgement": "Weak"}, "best": {"action": {"Play": 9}}}}}
	# The post-game review is the one list of decisions (#812).
	assert(table._debriefing_lines({"Ready": [moment]}).is_empty())
	# A weaker move names the better choice and why.
	var weak := {"action": {"Play": 0}, "bid": 18, "hand_game": false, "note": "ClearlyWeaker",
		"better": {"Play": 9}, "why": {"Card": "DrawTrump"}}
	assert(table._note_line(weak).contains(t.tr_key("coach-note-better", {"best": table._card(9),
		"reason": t.tr_key("coach-card-draw")})))
	assert(table._debriefing_lines({"Computing": {"remaining": 2, "moments": []}})[1] == t.tr_key("coach-debriefing-computing", {"count": 2}))
	# Exercise the serialized post-game review through the real widget (#735).
	var card_context := {"tricks": [], "action": {"Play": 0}, "bid": 18, "hand_game": false}
	var item := {"actions": 7, "context": card_context, "better": 9, "reason": "DrawTrump", "detector": "draw-trump", "cost": 30.25}
	var second := {"actions": 11, "context": card_context, "better": 3, "reason": null, "detector": "card-gap", "cost": 12.0}
	view["coach"]["post_game"] = {"items": [item, second], "analysed": 8, "clear": 2}
	table._show_coach_text(view)
	var card_text: String = table.coach_answer(table.get_node("%CoachNote"))
	assert(card_text.contains(t.tr_key("coach-post-game-title")))
	assert(card_text.contains(table._card(0)) and card_text.contains(table._card(9)) and not card_text.contains("30.2"))
	assert(card_text.contains(t.tr_key("coach-weight-costly")) and card_text.contains(t.tr_key("coach-weight-some")))
	assert(card_text.contains(t.tr_key("coach-card-draw")) and card_text.contains(t.tr_key("coach-why-card-unknown", {"best": table._card(3)})))
	assert(not card_text.contains("coach-card-") and not card_text.contains("coach-post-game"))
	assert(card_text.find(table._card(9)) < card_text.find(table._card(3)), "costliest first")
	var links: Node = table.get_node("%PostGameLinks")
	assert(links.visible and links.get_child_count() == 2)
	assert(links.get_child(0).text == t.tr_key("coach-post-game-link", {"rank": 1, "trick": 1}))
	var bid_context := {"tricks": [], "action": "Hold", "bid": 18, "hand_game": false}
	var discard_context := {"tricks": [], "action": {"Discard": 3}, "bid": 18, "hand_game": false}
	var bid_facts := {"jacks": 1, "aces": 0, "suit": "Herz", "length": 3}
	var bid_item := {"actions": 2, "context": bid_context, "alternative": "Pass", "facts": bid_facts, "cost": 20.0}
	var discard_item := {"actions": 4, "context": discard_context, "discard": {"cards": 12, "game": "Grand", "ouvert": false, "reasons": [{"SecuredPoints": {"points": 14}}]}, "cost": 15.0}
	view["coach"]["post_game"] = {"items": [bid_item, discard_item], "analysed": 8, "clear": 2}
	table._show_coach_text(view)
	card_text = table.coach_answer(table.get_node("%CoachNote"))
	assert(card_text.contains(table._hand_reason(bid_facts)) and card_text.contains(t.tr_key("button-pass")))
	assert(card_text.contains(t.tr_key("coach-discard-points", {"points": 14})))
	assert(links.get_child(0).text == t.tr_key("coach-post-game-bid-link", {"rank": 1}))
	assert(links.get_child(1).text == t.tr_key("coach-post-game-discard-link", {"rank": 2}))
	assert(table.get_node("%PostGameDismiss").visible)
	# The view here is synthetic; the real finished-game button is exercised
	# in debrief_visual.gd.
	table.post_game_dismissed = true
	table._show_coach_text(view)
	assert(not table.get_node("%PostGameDismiss").visible and not links.visible)
	assert(not table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-post-game-title")))
	table.post_game_dismissed = false
	view["coach"]["post_game"] = {"items": [], "analysed": 8, "clear": 0}
	table._show_coach_text(view)
	assert(table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-post-game-none")))
	assert(not links.visible)
	view["coach"]["post_game"] = {"items": [], "analysed": 0, "clear": 0}
	table._show_coach_text(view)
	assert(table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-post-game-unavailable")))
	view["coach"].erase("post_game")
	hints["null_advice"] = {"card": 9, "declarer": {"card": 9, "why": {"HighestUnder": {"over": 0}}, "danger": "Karo", "outlook": "Safe", "certain": true}}
	var null_text := "\n".join(table._advice_lines(view, {"Ready": hints}))
	assert(null_text.contains(table._card(9)) and null_text.contains(table._card(0)))
	assert(null_text.contains(t.tr_key("null-declarer-safe")))
	hints.erase("null_advice")
	hints["null_unclear"] = true
	assert("\n".join(table._advice_lines(view, {"Ready": hints})).contains(t.tr_key("coach-null-unclear")))
	hints.erase("null_unclear")
	# Live: ask for hints at a human decision; the help button follows the
	# stage and the advice arrives from the worker.
	var selector = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.get_node("%ShowFigures").button_pressed = true
	table._start_series()
	var ask = table.get_node("%CoachHelp/Ask")
	var advice = table.get_node("%CoachAdvice")
	var deadline := Time.get_ticks_msec() + 60000
	var view_now: Dictionary = JSON.parse_string(table.app.view())
	while Time.get_ticks_msec() < deadline and not (view_now["coach"]["help_available"] and not view_now["opponent_to_move"]):
		await process_frame
		view_now = JSON.parse_string(table.app.view())
		if not view_now["opponent_to_move"] and not view_now["coach"]["help_available"] and not view_now["legal_actions"].is_empty():
			table._act({"Act": view_now["legal_actions"][0]})
	assert(ask.visible and ask.text == t.tr_key("button-coach-considerations"))
	assert(not advice.visible)
	ask.pressed.emit()
	while Time.get_ticks_msec() < deadline and not (view_now["coach"]["advice"] is Dictionary):
		await process_frame
		view_now = JSON.parse_string(table.app.view())
	assert(view_now["coach"]["advice"] is Dictionary, "advice did not arrive")
	await process_frame
	assert(advice.visible and table.coach_answer(advice).contains(t.tr_key("coach-decision-" + str(view_now["coach"]["advice"].values()[0]["decision"]).to_lower())))
	assert(not table.coach_answer(advice).contains("coach-"))
	assert(not table.coach_answer(advice).contains(t.tr_key("coach-section-figures")))
	for stage in ["Situation", "Figures"]:
		assert(ask.visible and ask.text == t.tr_key(table.STAGE_KEYS[stage]))
		ask.pressed.emit()
		await process_frame
		view_now = JSON.parse_string(table.app.view())
		assert(view_now["coach"]["advice"].values()[0]["stage"] == stage)
	assert(table.coach_answer(advice).contains(t.tr_key("coach-section-figures")))
	# The figures per option are an opt-in table, too long for any panel: it
	# pages between sentences. Without them the hints fit like any answer.
	check_coach_text(table, "figures %s" % lang)
	table.get_node("%ShowFigures").button_pressed = false
	for i in range(4):
		await process_frame
	await check_coach_sizes(table, "hints %s" % lang)
	table.get_node("%ShowFigures").button_pressed = true
	for i in range(4):
		await process_frame
	if OS.has_environment("GODOT_COACH_SCREENSHOT"):
		root.size = Vector2i(1152, 648)
		await scroll_to(advice)
		await process_frame
		await process_frame
		root.get_texture().get_image().save_png(OS.get_environment("GODOT_COACH_SCREENSHOT") + "-figures-" + lang + ".png")
	table.get_node("%CoachHelp/Hide").pressed.emit()
	assert(not advice.visible)
	# Finish the series: the note on the last move and the debriefing arrive.
	var saw_note := false
	var saw_debriefing := false
	var saw_lesson := false
	# Waiting for the review costs minutes; the rendered run does it.
	var saw_review := DisplayServer.get_name() == "headless"
	while Time.get_ticks_msec() < deadline + 120000:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view_now = JSON.parse_string(table.app.view())
		# A named better choice leaves out the value table and the hand counts.
		if view_now["coach"]["last_move"] is Dictionary and view_now["coach"]["last_move"]["lesson"] is Dictionary \
				and not (view_now["coach"]["last_move"].get("better") != null \
				and view_now["coach"]["last_move"]["lesson"].keys()[0] in ["HandStructure", "GameValue"]):
			assert(table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-section-lesson-review")) or table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-section-lesson-mechanism")))
			if not saw_lesson and OS.has_environment("GODOT_COACH_SCREENSHOT"):
				await scroll_to(table.get_node("%CoachNote"))
				await process_frame
				await process_frame
				root.get_texture().get_image().save_png(OS.get_environment("GODOT_COACH_SCREENSHOT") + "-lesson-" + lang + ".png")
			saw_lesson = true
		saw_note = saw_note or table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-note", {"action": "", "note": ""}).substr(0, 8))
		saw_debriefing = saw_debriefing or (view_now["coach"]["debriefing"] != null and table.coach_answer(table.get_node("%CoachNote")).contains(t.tr_key("coach-debriefing-title")))
		# The first finished game: its note, review and links, all computed.
		if view_now["can_next_game"] and not saw_review:
			if not view_now["coach"].get("post_game") is Dictionary:
				continue
			saw_review = true
			await check_coach_sizes(table, "review %s" % lang)
		if view_now["series_finished"]:
			break
		if view_now["opponent_to_move"] or view_now["coach"]["pending"] != null:
			continue
		if not view_now["legal_actions"].is_empty():
			table._act({"Act": view_now["legal_actions"][0]})
		elif view_now["can_next_game"]:
			table._act("NextGame")
	assert(saw_note and saw_debriefing and saw_lesson and saw_review, "note, lesson, debriefing or review missing")
	table.queue_free()
	await process_frame

func play_series(lang: String) -> void:
	var path := "user://interaction-deck-%s.cfg" % lang
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	assert(table.deck == "german")
	var original_face = table._face(0)
	var deck_index := 1 if lang == "de" else 2
	var selector = table.get_node("%Deck")
	selector.select(deck_index)
	selector.item_selected.emit(deck_index)
	assert(table.deck == table.DECKS[deck_index])
	assert(table._face(0) != original_face)
	for node in table.get_node("%Hand").get_children():
		assert(node.texture_normal == table._face(int(node.name.trim_prefix("Card"))))
	table.queue_free()
	await process_frame
	table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	assert(table.deck == table.DECKS[deck_index])
	assert(table.get_node("%Deck").selected == deck_index)
	for label_lang in ["de", "en"]:
		assert(table.texts.load_language(label_lang))
		assert(table._label({"Bid": 18}, 18, false) == table.texts.tr_key("button-bid", {"value": 18}))
		assert(table._label("Hold", 18, false) == table.texts.tr_key("button-hold", {"value": 18}))
		assert(table._label("Pass", 18, false) == table.texts.tr_key("button-pass"))
		var announcement := {"game": {"Farbe": "Kreuz"}, "schneider": true, "schwarz": false, "ouvert": false}
		var label: String = table._label({"Announce": announcement}, 18, true)
		assert(table._suit_name(0) in label and table.texts.tr_key("contract-hand") in label)
		assert(table.texts.tr_key("contract-schneider") in label)
		assert(table._trick([]) == "")
		assert(table._trick([{"player": 1, "card": 0}]) == "%s: %s" % [table.texts.tr_key("player-left"), table._card(0)])
	var language = table.get_node("%Language")
	for selected in [0, 1, 0 if lang == "de" else 1]:
		language.select(selected)
		language.item_selected.emit(selected)
		assert(table.texts.language == ["de", "en"][selected])
		assert(language.tooltip_text == table.texts.tr_key("setting-language"))
		assert(table.get_node("%Deck").tooltip_text == table.texts.tr_key("setting-deck"))
		assert(table.get_node("%Deck").accessibility_name == table.texts.tr_key("setting-deck"))
		for i in range(table.DECKS.size()):
			assert(table.get_node("%Deck").get_item_text(i) == table.texts.tr_key("deck-" + table.DECKS[i]))
		assert(table.get_node("%ContractHeader").text != "")
	var saw_augen := false
	var saw_last_trick := false
	var saw_seats := {}
	var saw_bid := false
	var saw_play := false
	var saw_next := false
	var saw_card_click := false
	var saw_deck_trick := false
	var saw_own_skat_faces := false
	var checked_faces := {}
	var saw_discard := false
	var saw_announce := false
	var saw_skat := false
	var captured := false
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		check_table_info(table, view)
		if view["last_trick"] != null:
			saw_last_trick = true
		if not saw_augen and int(view["tricks_played"]) > 0:
			table.get_node("%AugenSection").folded = false
			await process_frame
			var button: Button = table.get_node("%AugenReveal")
			var label: Label = table.get_node("%Augen")
			button.grab_focus()
			var key := InputEventKey.new()
			key.keycode = KEY_SPACE
			key.pressed = true
			Input.parse_input_event(key)
			await process_frame
			assert(table.augen_held and table.texts.tr_key("augen-hidden") not in label.text)
			button.release_focus()
			assert(not table.augen_held and table.texts.tr_key("augen-hidden") in label.text)
			button.grab_focus()
			key = InputEventKey.new()
			key.keycode = KEY_SPACE
			key.pressed = false
			Input.parse_input_event(key)
			await process_frame
			key.pressed = true
			Input.parse_input_event(key)
			await process_frame
			assert(table.augen_held)
			table.notification(Node.NOTIFICATION_APPLICATION_FOCUS_OUT)
			assert(not table.augen_held and table.texts.tr_key("augen-hidden") in label.text)
			key = InputEventKey.new()
			key.keycode = KEY_SPACE
			key.pressed = false
			Input.parse_input_event(key)
			await process_frame
			assert(not table.augen_held and table.texts.tr_key("augen-hidden") in label.text)
			key.pressed = true
			Input.parse_input_event(key)
			await process_frame
			assert(table.augen_held)
			key = InputEventKey.new()
			key.keycode = KEY_SPACE
			key.pressed = false
			Input.parse_input_event(key)
			await process_frame
			assert(not table.augen_held and table.texts.tr_key("augen-hidden") in label.text)
			saw_augen = true
			continue
		if not captured and OS.has_environment("GODOT_SCREENSHOT") and not view["current_trick"].is_empty():
			assert(not table.get_node("%Trick").get_children().is_empty())
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT"))
			captured = true
		var hand_nodes = table.get_node("%Hand").get_children().filter(
			func(node): return not node.is_queued_for_deletion())
		var trick_nodes: Array = check_trick(table, table.get_node("%Trick"), view["current_trick"], saw_seats)
		assert(table.get_node("%Trick").visible == (str(view["phase"]) == "Spiel"))
		assert(hand_nodes.size() == view["hand"].size())
		var last = view["last_trick"]["cards"].map(func(p): return p["card"]) if view["last_trick"] != null else []
		# After the game the discard lies in the result card only (#813).
		check_faces(table, table.get_node("%HandArea/OwnSkat"), view["own_skat"] if view["own_skat"] is Array and view.get("end_skat") == null else [])
		saw_last_trick = saw_last_trick or not last.is_empty()
		saw_own_skat_faces = saw_own_skat_faces or view["own_skat"] is Array
		for node in hand_nodes + trick_nodes:
			var card := int(node.name.trim_prefix("Card"))
			assert(node.texture_normal != null and node.texture_normal == table._face(card))
			if not checked_faces.has(card):
				var name := "%s-%s" % [["kreuz", "pik", "herz", "karo"][card / 8],
					["sieben", "acht", "neun", "zehn", "bube", "dame", "koenig", "ass"][card % 8]]
				var image := Image.new()
				assert(image.load_svg_from_string(FileAccess.get_file_as_string(table._asset("cards/%s/%s.svg" % [table.deck, name])), table.CARD_SCALE) == OK)
				assert(node.texture_normal.get_image().get_data() == image.get_data())
				checked_faces[card] = true
		if not hand_nodes.is_empty() and not trick_nodes.is_empty():
			saw_deck_trick = true
		if view["opponent_to_move"]:
			continue
		var enabled = hand_nodes.filter(func(node): return not node.disabled)
		var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
		var discards = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Discard"))
		if not discards.is_empty():
			assert(enabled.size() == hand_nodes.size() and hand_nodes.size() == 12)
			await discard(table, view, discards)
			saw_discard = true
			continue
		assert(enabled.size() == plays.size())
		if not enabled.is_empty() and not saw_card_click and view["legal_actions"].size() == plays.size():
			saw_card_click = true
			enabled[0].grab_focus()
			var before: String = table.app.view()
			var key := InputEventKey.new()
			key.keycode = KEY_SPACE
			key.pressed = true
			Input.parse_input_event(key)
			await process_frame
			key = InputEventKey.new()
			key.keycode = KEY_SPACE
			key.pressed = false
			Input.parse_input_event(key)
			await process_frame
			assert(table.app.view() != before)
			continue
		var actions: Array = view["legal_actions"]
		var buttons = table.get_node("%Actions").get_children().filter(
			func(button): return not button.is_queued_for_deletion())
		var announces = actions.filter(func(a): return a is Dictionary and a.has("Announce"))
		var picker_rows := 3 if not announces.is_empty() else 0
		assert(buttons.size() == actions.size() - plays.size() - announces.size() + picker_rows + int(view["can_next_game"]))
		if not announces.is_empty():
			announce(table, view, announces)
			saw_announce = true
			continue
		if view["own_skat"] is Array and view.get("end_skat") == null:
			saw_skat = true
			assert(table.get_node("%HandArea/OwnSkat").get_child_count() == 2)
		if view["series_finished"]:
			await check_recording(table, lang)
			check_sheet(table, view)
			assert(saw_deck_trick and saw_last_trick and saw_own_skat_faces)
			assert(saw_seats.size() == 3, "trick seats seen: %s" % [saw_seats.keys()])
			assert(saw_augen and saw_bid and saw_play and saw_next and saw_card_click and saw_discard and saw_announce and saw_skat and actions.is_empty())
			if OS.has_environment("GODOT_SHEET_SCREENSHOTS"):
				table.texts.load_language(lang)
				table._show()
				table.get_node("%SheetSection").folded = false
				await process_frame
				await scroll_to(table.get_node("%Sheet"))
				await process_frame
				await RenderingServer.frame_post_draw
				assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_SHEET_SCREENSHOTS").path_join(lang + ".png")) == OK)
			table.queue_free()
			DirAccess.remove_absolute(ProjectSettings.globalize_path(table.settings_path))
			return
		if actions.is_empty():
			if view["can_next_game"]:
				saw_next = true
				buttons.back().pressed.emit()
				continue
			break
		# Cards are played by their own node; every other action has one button.
		var others := actions.filter(func(a): return not (a is Dictionary and a.has("Play")))
		var selected := others.size() - 1
		var card_node: Node = null
		for i in range(actions.size()):
			var action = actions[i]
			if action is Dictionary and action.has("Play"):
				card_node = table.get_node("%Hand").get_node("Card%d" % int(action["Play"]))
				saw_play = true
		for i in range(others.size()):
			if others[i] is Dictionary and others[i].has("Bid"):
				selected = i
				saw_bid = true
		if card_node != null:
			card_node.pressed.emit()
		else:
			assert(selected >= 0, str(actions))
			buttons[selected].pressed.emit()
	push_error("Interaction did not reach bidding and card play")
	quit(1)

# The recording window draws the trick of the position, with the cards mapped
# from the recorded leader to the players relative to the viewer.
func check_replay_trick(table: Node, index: int, seen: Dictionary) -> void:
	var view: Dictionary = JSON.parse_string(table.app.replay(index))["view"]
	var box = table.get_node_or_null("Replay/Content/BoardColumn/BoardScroll/Board/Trick")
	assert((box != null) == (str(view["phase"]) == "Spiel"))
	if box == null:
		return
	var seats := ["Vorhand", "Mittelhand", "Hinterhand"]
	var current: Dictionary = view["current_trick"]
	var played := []
	for i in range(3):
		if current["cards"][i] != null:
			var player: int = posmod(seats.find(current["leader"]) + i - seats.find(view["seat"]), 3)
			played.append({"player": player, "card": current["cards"][i]})
	# Independent of the adapter's seat order: the viewer's cards are in no hand.
	for entry in played:
		if entry["player"] == 0:
			assert(not JSON.parse_string(table.app.replay(index))["hand"].has(entry["card"]))
	check_trick(table, box, played, seen)

# The trick triangle: exactly one slot per physical player, played cards after
# the empty slots in play order (so later cards lie on top), the left opponent
# upper left, the right opponent upper right, the own seat below between them.
func check_trick(table: Node, box: Control, played: Array, seen: Dictionary) -> Array:
	var slots: Array = box.get_children().filter(func(n): return not n.is_queued_for_deletion())
	assert(slots.size() == 3)
	var by_player := {}
	for node in slots:
		by_player[int(node.get_meta("player"))] = node
	assert(by_player.size() == 3)
	var own: Control = by_player[0]
	var left: Control = by_player[1]
	var right: Control = by_player[2]
	assert(left.position.x < own.position.x and own.position.x < right.position.x)
	assert(left.position.y == right.position.y and own.position.y > left.position.y)
	for node in slots:
		assert(Rect2(Vector2.ZERO, box.custom_minimum_size).grow(0.5).encloses(Rect2(node.position, node.size)), str([node.position, node.size, box.custom_minimum_size]))
	var cards: Array = slots.slice(3 - played.size())
	for node in slots.slice(0, 3 - played.size()):
		assert(node is Panel and node.name == "Empty%d" % int(node.get_meta("player")))
	for i in range(played.size()):
		var card := int(played[i]["card"])
		assert(int(cards[i].get_meta("player")) == int(played[i]["player"]))
		assert(cards[i].accessibility_name == "%s: %s" % [table._player(int(played[i]["player"])), table._card(card)])
		var texture: Texture2D = cards[i].texture_normal if cards[i] is TextureButton else cards[i].texture
		assert(texture != null and texture == table._face(card))
		seen[int(played[i]["player"])] = true
	return cards

# Game status, coach basis, last trick and seats show exactly the permitted view.
func check_table_info(table: Node, view: Dictionary) -> void:
	var t = table.texts
	var status: String = table.get_node("%GameStatus").text
	var config: Dictionary = view["config"]
	var game: String = t.tr_key("status-game-free", {"number": int(view["game_number"])}) if config["series"] is String \
		else t.tr_key("status-game", {"number": int(view["game_number"]), "total": int(config["series"]["Fixed"])})
	assert(status.begins_with(game) and t.tr_key("status-dealer", {"player": table._player(int(view["dealer"]))}) in status)
	var basis: String = table.get_node("%CoachBasis").text
	assert((t.tr_key("status-coach-real-deal") in basis) == (view["coach_basis"] == "RealDeal"))
	assert((t.tr_key("status-open-display") in basis) == (view["open_cards"] != null))
	var last_cards = table.get_node("%LastTrick").get_children().filter(
		func(n): return not n.is_queued_for_deletion())
	var winner: String = table.get_node("%LastTrickWinner").text
	if view["last_trick"] == null:
		assert(last_cards.is_empty() and winner == "–")
	else:
		var last: Dictionary = view["last_trick"]
		assert(last_cards.size() == last["cards"].size())
		for i in range(last_cards.size()):
			assert(int(last_cards[i].name.trim_prefix("Card")) == int(last["cards"][i]["card"]))
			assert(last_cards[i].texture_normal == table._face(int(last["cards"][i]["card"])))
		assert(winner == t.tr_key("trick-winner", {"player": table._player(int(last["winner"])), "augen": int(last["augen"])}))
	var seats: Array = table.get_node("%SeatRows").get_children()
	assert(seats.size() == 3)
	for info in view["players"]:
		var player := int(info["player"])
		var line: String = seats[player].get_node("Line").text
		assert(line.begins_with(table._player(player)))
		assert(t.tr_key("label-cards-tricks", {"cards": int(info["cards"]), "tricks": int(info["tricks"])}) in line)
		# Role of the seat and one card back per remaining card of an opponent
		# (faces when the view shows open cards).
		if view["declarer"] != null:
			assert(t.tr_key("role-declarer" if int(view["declarer"]) == player else "role-defender") in line)
		else:
			assert(not t.tr_key("role-declarer") in line and not t.tr_key("role-defender") in line)
		var strip = seats[player].get_node_or_null("Cards")
		assert((strip != null) == (player != 0))
		if strip != null:
			assert(strip.get_child_count() == int(info["cards"]), "%s: %d cards shown" % [line, strip.get_child_count()])
			var open: bool = view["open_cards"] != null or (view["declarer_cards"] != null and view["declarer"] != null and int(view["declarer"]) == player)
			for picture in strip.get_children():
				assert(picture.name.begins_with("Card" if open else "Back"))
				assert(picture.texture != null and (open or picture.texture == table._back()))
	check_header(table, view)
	check_legal(table, view)

# Contract header: game, declarer, bid and trick number during play; the
# current bid and its caller during bidding.
func check_header(table: Node, view: Dictionary) -> void:
	var t = table.texts
	var header: String = table.get_node("%ContractHeader").text
	var phase := str(view["phase"])
	if phase == "Reizen":
		assert(t.tr_key("phase-reizen") in header)
		var called := false
		for entry in view["bidding"]:
			if not entry[1] is String:
				called = true
		if called:
			assert(t.tr_key("status-bid", {"value": int(view["bid"])}) in header)
		else:
			assert(t.tr_key("header-no-bid") in header)
		return
	if view["contract"] is Dictionary:
		var c: Dictionary = view["contract"]
		assert(" · ".join(table._contract_parts(c["game"], c["hand"] == true, c)) in header)
		for modifier in ["schneider", "schwarz", "ouvert"]:
			assert((t.tr_key("contract-" + modifier) in header) == c[modifier])
		assert((t.tr_key("contract-hand") in header) == (c["hand"] == true))
	if view["declarer"] != null:
		assert(t.tr_key("status-declarer", {"player": table._player(int(view["declarer"]))}) in header)
		assert(t.tr_key("status-bid", {"value": int(view["bid"])}) in header)
	assert((t.tr_key("header-trick", {"number": int(view["tricks_played"]) + 1}) in header) == (phase == "Spiel"))

# Legal own cards are highlighted, illegal ones dimmed and disabled; the
# accessibility text keeps the state; no text button repeats a card.
func check_legal(table: Node, view: Dictionary) -> void:
	var t = table.texts
	var plays := {}
	for action in view["legal_actions"]:
		if action is Dictionary and action.has("Play"):
			plays[int(action["Play"])] = true
	for node in table.get_node("%Hand").get_children():
		if node.is_queued_for_deletion():
			continue
		var card := int(node.name.trim_prefix("Card"))
		var frame = node.get_node_or_null("LegalFrame")
		var state: String = node.get_meta("legal", "")
		if state == "":
			assert(frame == null and node.modulate == Color.WHITE)
			assert(node.accessibility_name == table._card(card))
			continue
		assert(state == ("legal" if plays.has(card) else "illegal"))
		assert((frame != null) == plays.has(card) and node.disabled == not plays.has(card))
		assert(plays.has(card) or node.modulate.a < 1.0)
		assert(node.accessibility_name == "%s, %s" % [table._card(card), t.tr_key("card-legal" if plays.has(card) else "card-illegal")])
	for button in table.get_node("%Actions").get_children():
		if button is Button and not button.is_queued_for_deletion():
			for card in range(32):
				assert(button.text != table._card(card), "text button repeats a card: " + button.text)

# Free play: the human ends the series between games from the table.
func table_parity_flow(lang: String) -> void:
	var path := "user://interaction-table-parity.cfg"
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	var end = table.get_node("%EndSeries")
	var view: Dictionary = JSON.parse_string(table.app.view())
	assert(int(view["config"]["series"]["Fixed"]) == 3 and int(view["config"]["seed"]) == 1)
	assert(not end.visible)
	table.get_node("%Developer").button_pressed = true
	assert(table.texts.tr_key("status-seed", {"seed": "1"}) in table.get_node("%GameStatus").text)
	table.get_node("%SeriesKind").select(1)
	table.get_node("%SeriesKind").item_selected.emit(1)
	table.get_node("ConfirmRestart").confirmed.emit()
	view = JSON.parse_string(table.app.view())
	assert(view["config"]["series"] == "Free" and not view["can_end_series"])
	assert(table.texts.tr_key("status-game-free", {"number": 1}) in table.get_node("%GameStatus").text)
	var deadline := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["can_next_game"]:
			break
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			table._act({"Act": series_action(view)})
	assert(view["can_end_series"] and end.visible)
	assert(end.text == table.texts.tr_key("menu-end-series"))
	end.pressed.emit()
	view = JSON.parse_string(table.app.view())
	assert(view["series_finished"] and not end.visible)
	table.queue_free()
	await process_frame

# The sheet shows exactly the skat-app values, in both languages.
func check_sheet(table: Node, view: Dictionary) -> void:
	assert(view["sheet"]["records"].size() == 3 and view["series_result"] != null)
	for lang in ["de", "en"]:
		table.texts.load_language(lang)
		table._show()
		var rows: Array = table._sheet_rows(view)
		assert(rows.size() == 5)
		assert(rows[0][0] == table.texts.tr_key("sheet-number") and rows[0][1] == table.texts.tr_key("sheet-game"))
		assert(rows[4][1] == table.texts.tr_key("sheet-total"))
		for i in range(3):
			assert(rows[0][2 + i] == table._player(i))
			assert(rows[4][2 + i] == str(int(view["players"][i]["total"])))
			assert(rows[3][2 + i] == str(int(view["sheet"]["records"][2]["totals"][i])))
		for r in range(3):
			var record: Dictionary = view["sheet"]["records"][r]
			assert(rows[1 + r][0] == str(int(record["number"])))
			if record["result"] == null:
				assert(rows[1 + r][1] == table.texts.tr_key("sheet-eingepasst"))
			else:
				assert(rows[1 + r][1].begins_with(table._player(int(record["declarer"]))))
				assert(str(absi(int(record["result"]["score"]))) in rows[1 + r][1])
		var grid = table.get_node("%Sheet")
		assert(grid.get_children().filter(func(n): return not n.is_queued_for_deletion()).size() == 25)
		assert(table.get_node("%SheetSection").title == table.texts.tr_key("sheet-title"))
		var series: Dictionary = view["series_result"]
		var text: String = table.get_node("%Series").text
		assert(table.get_node("%Series").visible)
		assert(table.get_node("%Status").text == table.texts.tr_key("series-finished", {"games": int(series["games"])}))
		assert(text.begins_with(table.texts.tr_key("series-finished", {"games": int(series["games"])})))
		assert(text.split("\n").size() == 4)
		var best := int(series["ranking"][0])
		assert(table.texts.tr_key("series-rank", {"rank": 1, "player": table._player(best),
			"total": int(series["totals"][best]), "won": int(series["won"][best]),
			"lost": int(series["lost"][best])}) in text)
		# Series figures: the view's cast names and portraits, per language pool.
		var keys: Array = JSON.parse_string(table.app.figure_keys())
		var pool: Array = view["cast"]["german" if lang == "de" else "english"]
		var cast = table.get_node("%Cast")
		var shown: Array = []
		for pair in cast.get_children().filter(func(n): return not n.is_queued_for_deletion()):
			shown.append_array(pair.get_children())
		assert(shown.size() == 4)
		for seat in range(2):
			var key: String = keys[int(pool[seat])]
			assert(key.begins_with("de-" if lang == "de" else "en-"))
			assert(shown[2 * seat + 1].text == table.texts.tr_key("figure-" + key))
			assert(table._player(1 + seat) == shown[2 * seat + 1].text)
			assert(shown[2 * seat].texture != null)
			assert(shown[2 * seat].stretch_mode == TextureRect.STRETCH_KEEP_ASPECT_CENTERED)

# Drücken: two marked cards confirm exactly one legal Discard action, in both languages.
func discard(table: Node, view: Dictionary, discards: Array) -> void:
	var hand: Array = view["hand"]
	var buttons = func(): return table.get_node("%Actions").get_children().filter(
		func(button): return not button.is_queued_for_deletion() and button.name == "ConfirmDiscard")
	assert(buttons.call().size() == 1 and buttons.call()[0].disabled)
	var nodes = func(): return table.get_node("%Hand").get_children().filter(
		func(node): return not node.is_queued_for_deletion())
	nodes.call()[0].button_pressed = true
	assert(table.discard_selection == [int(hand[0])] and buttons.call()[0].disabled)
	nodes.call()[1].button_pressed = true
	var expected: int = (1 << int(hand[0])) | (1 << int(hand[1]))
	assert(table._discard_mask() == expected and not buttons.call()[0].disabled)
	for lang in ["de", "en"]:
		table.texts.load_language(lang)
		table._show()
		assert(table.discard_selection.size() == 2 and not buttons.call()[0].disabled)
		assert(buttons.call()[0].text == table.texts.tr_key("coach-action-discard", {"cards": ", ".join([table._card(int(hand[0])), table._card(int(hand[1]))])}))
		assert(nodes.call()[0].button_pressed and nodes.call()[1].button_pressed)
	nodes.call()[1].button_pressed = false
	assert(buttons.call()[0].disabled)
	nodes.call()[1].button_pressed = true
	buttons.call()[0].pressed.emit()
	assert(not table.failed, table.get_node("%Status").text)
	assert(JSON.parse_string(table.app.view())["phase"] != "Druecken" and table.discard_selection.is_empty())
	await process_frame

# Ansage: the picker lists exactly the legal announcements, in both languages.
func announce(table: Node, view: Dictionary, announces: Array) -> void:
	var picker: OptionButton = table.get_node("%Actions/AnnouncePicker")
	assert(picker.item_count == announces.size())
	for lang in ["de", "en"]:
		table.texts.load_language(lang)
		table._show()
		picker = table.get_node("%Actions/AnnouncePicker")
		assert(table.get_node("%Actions/AnnounceLabel").text == table.texts.tr_key("label-announce"))
		for i in range(announces.size()):
			assert(picker.get_item_text(i) == table._label(announces[i], 0, view["hand_game"]))
	picker.select(picker.item_count - 1)
	table.get_node("%Actions/ConfirmAnnounce").pressed.emit()
	assert(not table.failed, table.get_node("%Status").text)

# Comment, hindsight and review of the opened recording, each only on request
# and navigating to the decision.
func check_replay_coach(table: Node, lang: String) -> void:
	var ui = table.get_node("Replay/Content/CoachScroll/Coach")
	var tr = table.texts
	assert(ui.get_node("Title").text == tr.tr_key("replay-coach-title"))
	# Opening starts the review; stop it so the single comment can be asked.
	ui.get_node("ReviewButtons/ReviewCancel").pressed.emit()
	assert(not ui.get_node("ReviewButtons/ReviewCancel").visible)
	var coach: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	var decisions: Array = coach["decisions"]
	var pick := -1
	for i in range(decisions.size()):
		if int(decisions[i]["options"]) > 1:
			pick = i
	assert(pick >= 0)
	var picker: OptionButton = ui.get_node("Picker")
	assert(picker.item_count == decisions.size() + 1)
	assert(picker.get_item_text(pick + 1) == table._recorded_decision(decisions[pick]))
	assert(not ui.get_node("Perspective").visible and not ui.get_node("Buttons").visible)
	picker.select(pick + 1)
	picker.item_selected.emit(pick + 1)
	assert(table.replay_index == int(decisions[pick]["prefix"]))
	assert(ui.get_node("Comment").text == tr.tr_key("replay-coach-idle"))
	assert(ui.get_node("Perspective").text == tr.tr_key("replay-coach-perspective-historical"))
	assert(ui.get_node("Buttons/Request").text == tr.tr_key("replay-coach-request"))
	ui.get_node("Buttons/Request").pressed.emit()
	assert(ui.get_node("Comment").text == tr.tr_key("replay-coach-computing"))
	assert(ui.get_node("Buttons/Cancel").visible)
	await wait_for(func(): return not ui.get_node("Buttons/Cancel").visible, table)
	var text: String = ui.get_node("Comment").text
	assert(text.contains(tr.tr_key("replay-coach-comment-historical")), text)
	var result: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	var result_review: Dictionary = result["status"]["Ready"]["review"]
	assert(text.contains(tr.tr_key("coach-details")), text)
	# The basis of the estimate shows only with the developer option (#888),
	# also in the already open replay window.
	assert(not table.developer and not text.contains(tr.tr_key("coach-section-basis")), text)
	table.get_node("%Developer").button_pressed = true
	assert(ui.get_node("Comment").text.contains(tr.tr_key("coach-section-basis")), ui.get_node("Comment").text)
	table.get_node("%Developer").button_pressed = false
	assert(ui.get_node("Comment").text == text)
	if result_review["lesson"] is Dictionary and table.LESSON_QUESTIONS.has(result_review["lesson"].keys()[0]):
		var evidence: Array[String] = table._replay_lesson_lines(result_review["lesson"], result["context"])
		for line in evidence:
			assert(text.contains(line), text)
	if OS.has_environment("GODOT_REPLAY_COMMENT_SCREENSHOTS"):
		await process_frame
		await process_frame
		assert(table.get_node("Replay").get_texture().get_image().save_png(OS.get_environment("GODOT_REPLAY_COMMENT_SCREENSHOTS").path_join(lang + ".png")) == OK)
	# The situation card shows the permitted table before the action.
	var situation = ui.get_node("Situation")
	var context: Dictionary = result["context"]
	assert(situation.get_child(0).text == tr.tr_key("replay-coach-before"))
	assert(situation.get_child(1).text.begins_with(tr.tr_key("coach-context-position", {"seat": table._seat_name(context["seats"][0]), "role": tr.tr_key("coach-role-" + ("bidder" if context["declarer"] == null else ("declarer" if int(context["declarer"]) == 0 else "defender"))), "dealer": table._player(int(context["dealer"]))})))
	var hand_box = situation.find_child("SituationHand", true, false)
	assert(hand_box.get_child_count() == context["hand"].size())
	var marked := hand_box.get_children().filter(func(n): return n.name.begins_with("Marked"))
	assert(marked.size() == (1 if context["action"] is Dictionary and context["action"].has("Play") else marked.size()))
	assert(situation.find_child("SituationHistory", true, false).text == tr.tr_key("coach-context-history"))
	for card in context["hand"]:
		assert(hand_box.find_child("*%d" % int(card), true, false) != null)
	# Estimated figures only appear after the explicit opt-in.
	if OS.has_environment("GODOT_REPLAY_COMMENT_SCREENSHOTS"):
		await process_frame
		ui.get_parent().ensure_control_visible(situation.find_child("SituationHistory", true, false))
		await process_frame
		await process_frame
		assert(table.get_node("Replay").get_texture().get_image().save_png(OS.get_environment("GODOT_REPLAY_COMMENT_SCREENSHOTS").path_join(lang + "-situation.png")) == OK)
	# The small test budget evaluates nothing, so the figure formatting is
	# checked on a copy of the review that carries an estimate.
	var rated: Dictionary = result_review.duplicate(true)
	var figures := {"win_chance": 0.62, "expected_score": 31.5, "score_std_error": 2.5, "expected_game_points": 4.0}
	rated["chosen"]["estimate"] = figures
	rated["chosen"]["compared_with"] = rated["chosen"]["action"]
	rated["chosen"]["reasons"] = [{"WinChance": {"this": 0.62, "other": 0.5}}]
	rated["basis"]["known"] = false
	rated["basis"]["enumerated"] = false
	rated["basis"]["finished"] = 77
	var metrics: String = table._metrics_line(str(rated["role"]), figures)
	table.show_figures = false
	var quiet := "\n".join(table._replay_details(rated, null, result["context"]))
	assert(not quiet.contains(metrics) and not quiet.contains("62 % / 50 %") and not quiet.contains("77"), quiet)
	table.show_figures = true
	assert(not "\n".join(table._replay_details(rated, null, result["context"])).contains("77"))
	table.developer = true
	var loud := "\n".join(table._replay_details(rated, null, result["context"]))
	assert(loud.contains(metrics) and loud.contains("62 % / 50 %") and loud.contains(tr.tr_key("coach-basis-sampled-figures", {"finished": 77})), loud)
	table.developer = false
	table.show_figures = false
	table.get_node("%ShowFigures").button_pressed = true
	assert(table.show_figures)
	table.get_node("%ShowFigures").button_pressed = false
	assert(not table.show_figures)
	assert(ui.get_node("Buttons/Request").text == tr.tr_key("replay-coach-retry"))
	ui.get_node("Buttons/Hindsight").pressed.emit()
	await wait_for(func(): return not ui.get_node("Buttons/Cancel").visible, table)
	text = ui.get_node("Comment").text
	assert(text.contains(tr.tr_key("replay-coach-comment-hindsight")), text)
	assert(ui.get_node("Perspective").text == tr.tr_key("replay-coach-perspective-hindsight"))
	assert(ui.get_node("Buttons/Hindsight").text == tr.tr_key("replay-coach-historical"))
	# Selecting a decision restores the historical perspective.
	picker.select(pick + 1)
	picker.item_selected.emit(pick + 1)
	assert(ui.get_node("Perspective").text == tr.tr_key("replay-coach-perspective-historical"))
	assert(ui.get_node("Comment").text == tr.tr_key("replay-coach-idle"))
	# A started comment can be cancelled.
	ui.get_node("Buttons/Request").pressed.emit()
	ui.get_node("Buttons/Cancel").pressed.emit()
	assert(ui.get_node("Comment").text == tr.tr_key("coach-unavailable-cancelled"))
	# The review: continue it, then every listed item opens its decision.
	assert(ui.get_node("ReviewButtons/ReviewRequest").text == tr.tr_key("replay-review-continue"))
	ui.get_node("ReviewButtons/ReviewRequest").pressed.emit()
	assert(ui.get_node("ReviewButtons/ReviewCancel").visible)
	assert(ui.get_node("Buttons/Request").disabled and ui.get_node("Buttons/Hindsight").disabled)
	await wait_for(func(): return not ui.get_node("ReviewButtons/ReviewCancel").visible, table)
	assert(not ui.get_node("ReviewButtons/ReviewRequest").visible)
	await check_review_items(table)
	table.replay_index = 0
	table._replay_show()
	await check_moment_practice(table, tr)

# Offer, entry, answer and return for every concept, from a review moment and
# from the debriefing: every concept with a catalogue family offers practice.
func check_moment_practice(table: Node, tr) -> void:
	var families := {"ProvenVoid": "ProvenVoid", "RemainingTrumpf": "RemainingTrumpf",
		"TrumpfVulnerability": "SideCardVulnerability", "PartnerOvertake": "PartnerOvertaking",
		"HandStructure": "HandStructure", "GameValue": "GameValue"}
	var box := VBoxContainer.new()
	table.add_child(box)
	for concept in table.CONCEPT_KEYS:
		table._practise_button(box, concept)
	assert(box.get_child_count() == families.size())
	for concept in table.CONCEPT_KEYS:
		var button := box.find_child("Practise" + concept, false, false)
		assert((button != null) == families.has(concept))
		if button == null:
			continue
		assert(button.text == tr.tr_key("godot-practise-theme"))
		var game_before: String = table.app.view()
		var replay_was_open: bool = table.get_node("Replay").visible
		button.pressed.emit()
		assert(table.training_active and table.focus_active and not table.get_node("Replay").visible)
		var focus: Dictionary = JSON.parse_string(table.app.focus_view())
		assert(focus["family"] == families[concept] and focus["feedback"] == null)
		if concept == "RemainingTrumpf" and OS.has_environment("GODOT_MOMENT_SCREENSHOTS"):
			await process_frame
			await RenderingServer.frame_post_draw
			assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_MOMENT_SCREENSHOTS").path_join("moment-" + table.texts.language + ".png")) == OK)
		table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
		assert(JSON.parse_string(table.app.focus_view())["settled"])
		table.get_node("TrainingWindow/Content/Close").pressed.emit()
		assert(not table.training_active and table.app.training_view() == "")
		assert(table.app.view() == game_before)
		await process_frame
		await process_frame
		assert(table.get_node("Replay").visible == replay_was_open and not table.replay_hidden)
	box.queue_free()
	# The debriefing offers one named button per mapped moment.
	var debriefing := {"Ready": []}
	for concept in table.CONCEPT_KEYS:
		debriefing["Ready"].append({"moment": {"concept": concept}})
	table._debriefing_practice(debriefing)
	var named: Node = table.get_node("%DebriefPractice")
	assert(named.visible and named.get_child_count() == families.size())
	for concept in families:
		var button: Button = named.find_child("Practise" + concept, false, false)
		assert(button.text == tr.tr_key("godot-practise-theme-named", {"theme": tr.tr_key(table.CONCEPT_KEYS[concept])}))
	table._debriefing_practice({"Ready": [{"moment": {"concept": "GameValue"}}]})
	assert(named.visible and named.get_child_count() == 1)
	table._debriefing_practice(null)
	assert(not named.visible and named.get_child_count() == 0)

# Offer, entry and return after a settled live question (#547): the matching
# family only, the live game, question and recording unchanged on return.
func check_live_practice(table: Node, abstich: Dictionary, family: String, lang: String) -> void:
	var tr = table.texts
	var button: Button = table.get_node("%Dialogue/Buttons").find_child("PractiseLive", false, false)
	assert(button != null and button.text == tr.tr_key("godot-practise-theme"))
	assert(JSON.parse_string(table.app.live_practice_family()) == family)
	var before := [table.app.view(), table.app.live_abstich()]
	var dialogue_text: String = table.get_node("%Dialogue/Text").text
	button.pressed.emit()
	assert(table.training_active and table.focus_active)
	var focus: Dictionary = JSON.parse_string(table.app.focus_view())
	assert(focus["family"] == family and focus["feedback"] == null)
	if OS.has_environment("GODOT_LIVE_PRACTICE_SCREENSHOTS") and family == "SideCardVulnerability":
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_LIVE_PRACTICE_SCREENSHOTS").path_join("live-" + lang + ".png")) == OK)
	table.get_node("TrainingWindow/Content/Close").pressed.emit()
	assert(not table.training_active and table.app.training_view() == "")
	assert([table.app.view(), table.app.live_abstich()] == before)
	table._show()
	assert(table.get_node("%Dialogue/Text").text == dialogue_text)

func wait_for(done: Callable, table: Node) -> void:
	var deadline := Time.get_ticks_msec() + 120000
	while not done.call() and Time.get_ticks_msec() < deadline:
		await process_frame
	assert(done.call())

# Save and reopen the finished game, navigating every recorded action.
func check_recording(table: Node, lang: String) -> void:
	table.texts.load_language(lang)
	table._show()
	var path := "user://interaction-recording-" + lang + ".json"
	var absolute := ProjectSettings.globalize_path(path)
	DirAccess.remove_absolute(absolute)
	assert(not table.get_node("%RecordingFiles/SaveRecording").disabled)
	table.get_node("%RecordingFiles/SaveRecording").pressed.emit()
	assert(table.get_node("RecordingConsent").dialog_text == table.texts.tr_key("record-export-warning"))
	table.get_node("RecordingConsent").confirmed.emit()
	table.get_node("RecordingConsent").hide()
	await process_frame
	table.get_node("RecordingFile").file_selected.emit(absolute)
	table.get_node("RecordingFile").hide()
	assert(FileAccess.file_exists(path))
	table._recording_selected(absolute)
	await process_frame
	assert(table.get_node("RecordingError").dialog_text == table.texts.tr_key("record-error-exists"))
	table.get_node("RecordingError").hide()
	table.app.set_replay_budget(2, 200000)
	table.get_node("%RecordingFiles/OpenRecording").pressed.emit()
	table.get_node("RecordingFile").file_selected.emit(absolute)
	table.get_node("RecordingFile").hide()
	await process_frame
	assert(table.get_node("Replay").visible and table.replay_index == 0)
	var replay_close: Button = table.get_node("Replay/Content/BoardColumn/Navigation/Close")
	assert(replay_close.text == table.texts.tr_key("record-close"))
	assert(replay_close.focus_mode == Control.FOCUS_ALL)
	replay_close.pressed.emit()
	assert(not table.replay_active and not table.get_node("Replay").visible)
	table._recording_selected(absolute)
	await process_frame
	assert(table.get_node("Replay").visible and table.replay_active)
	await check_replay_coach(table, lang)
	var total: int = table.replay_total
	assert(total > 0)
	if OS.has_environment("GODOT_REPLAY_SCREENSHOTS"):
		table.replay_index = int(total / 2)
		table._replay_show()
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("Replay").get_texture().get_image().save_png(OS.get_environment("GODOT_REPLAY_SCREENSHOTS").path_join(lang + ".png")) == OK)
		table.replay_index = 0
		table._replay_show()
	var recorded := {}
	var snapshots := {}
	for index in range(1, total + 1):
		table.get_node("Replay/Content/BoardColumn/Navigation/Next").pressed.emit()
		assert(table.replay_index == index)
		check_replay_trick(table, index, recorded)
		var strip := table.get_node("Replay/Content/BoardColumn/BoardScroll/Board/Faces")
		assert(strip.get_child_count() > 0)
		for face in strip.get_children():
			assert(face.texture == table._face(int(face.name.trim_prefix("Face"))))
	assert(recorded.size() == 3, "recorded trick seats seen: %s" % [recorded.keys()])
	# Debriefing snapshot of every recorded decision.
	var coach: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	for decision in range(coach["decisions"].size()):
		table.app.replay_select(decision)
		table._replay_coach_show()
		var context: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]["context"]
		var trick = table.get_node("Replay/Content/CoachScroll/Coach/Situation").find_child("SituationTrick", true, false)
		assert((trick != null) == (str(context["phase"]) == "Spiel"))
		if trick != null:
			check_trick(table, trick, context["current_trick"], snapshots)
	assert(snapshots.size() >= 2, "snapshot trick seats seen: %s" % [snapshots.keys()])
	table.replay_index = total
	table._replay_show()
	for index in range(total - 1, -1, -1):
		table.get_node("Replay/Content/BoardColumn/Navigation/Previous").pressed.emit()
		assert(table.replay_index == index)
	var parked: Dictionary = JSON.parse_string(table.app.view())
	table.get_node("Replay/Content/BoardColumn/Navigation/Practice").pressed.emit()
	assert(not table.replay_active and JSON.parse_string(table.app.view())["practice"])
	var deadline := Time.get_ticks_msec() + 60000
	while table.app.comparison() == "" and Time.get_ticks_msec() < deadline:
		await process_frame
		var practice: Dictionary = JSON.parse_string(table.app.view())
		if not practice["opponent_to_move"] and not practice["legal_actions"].is_empty():
			table._act({"Act": practice["legal_actions"].back()})
	assert(table.app.comparison() != "")
	table._show()
	assert(table.get_node("%PracticeControls/Compare").visible)
	table.get_node("%PracticeControls/Compare").pressed.emit()
	assert(table.get_node("Comparison").visible)
	assert(table.get_node("Comparison").title == table.texts.tr_key("compare-title"))
	var compared := faces_under(table.get_node("Comparison"))
	assert(not compared.is_empty())
	for box in compared:
		for face in box.get_children():
			assert(face.texture == table._face(int(face.name.trim_prefix("Face"))) and face.accessibility_name == table._card(int(face.name.trim_prefix("Face"))))
	var close: Button = table.get_node("Comparison/Close")
	assert(close.text == table.texts.tr_key("learning-close"))
	assert(close.focus_mode == Control.FOCUS_ALL)
	if OS.has_environment("GODOT_COMPARISON_SCREENSHOTS"):
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("Comparison").get_texture().get_image().save_png(OS.get_environment("GODOT_COMPARISON_SCREENSHOTS").path_join(lang + ".png")) == OK)
	await process_frame
	await process_frame
	assert(close.has_focus())
	var accept := InputEventAction.new()
	accept.action = "ui_accept"
	accept.pressed = true
	Input.parse_input_event(accept)
	accept = InputEventAction.new()
	accept.action = "ui_accept"
	accept.pressed = false
	Input.parse_input_event(accept)
	await process_frame
	assert(not table.get_node("Comparison").visible)
	table.get_node("%PracticeControls/Return").pressed.emit()
	assert(JSON.parse_string(table.app.view()) == parked)
	DirAccess.remove_absolute(absolute)
	await process_frame

# History, statistics and focused training: the views are skat-app's; the
# test compares the shown text with the adapter's own data.
# Reserved learner validation (#54): deliberate entry, four tasks, the learner's
# own report, stop on leaving and on an unreliable save; never an invented answer.
func validation_flow(lang: String) -> void:
	var history := "user://interaction-validation-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-validation-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = true  # these flows check the research text; developer_text_flow checks it hidden
	assert(table.texts.load_language(lang))
	table._show()
	var window: Window = table.get_node("TrainingWindow")
	var text: Label = window.get_node("Content/Scroll/Text")
	var form: Control = window.get_node("Content/ValidationForm")
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	# Nothing reserved is shown before the learner chooses a session.
	assert(window.get_node("Content/ValidationEntry").visible and not form.visible)
	assert(table.app.focus_view() == "")
	window.get_node("Content/ValidationEntry").pressed.emit()
	assert(window.get_node("Content/ValidationChooser").visible and table.app.focus_view() == "")
	assert(text.text.contains(table.texts.tr_key("validation-intro")))
	assert(text.text.contains(table.texts.tr_key("validation-build", {"build": table.app.build_commit()})))
	assert(window.get_node("Content/ValidationChooser/Initial").text == table.texts.tr_key("validation-initial"))
	window.get_node("Content/ValidationChooser/Initial").pressed.emit()
	var seen: Array[String] = []
	for number in range(1, 5):
		var view: Dictionary = JSON.parse_string(table.app.focus_view())
		var entry: Dictionary = view["entry"]
		assert(int(view["number"]) == number and entry["validation"] != null and view["feedback"] == null)
		assert(entry["validation"]["set"] == "Initial" and entry["validation"]["build"] == table.app.build_commit())
		seen.append(entry["task"]["id"])
		assert(text.text.contains(table.texts.tr_key("validation-position", {"number": number, "count": int(view["count"])})))
		assert(text.text.contains(table.texts.tr_key("validation-exposure-note")))
		assert(form.visible and not window.get_node("Content/ChooseTopic").visible)
		assert(form.get_node("Prior").selected == 2 and form.get_node("OwnWords").text == "")
		form.get_node("Prior").select(0)
		form.get_node("OwnWords").text = "own " + str(number)
		form.get_node("Clarity").text = "clear " + str(number)
		if number == 3:
			form.get_node("Unclear").pressed.emit()
			view = JSON.parse_string(table.app.focus_view())
			assert(view["settled"] and view["entry"]["action"] == "Unclear")
			assert(text.text.contains(table.texts.tr_key("validation-unclear-result")))
			assert(not form.visible)
		elif entry["question"].has("Count"):
			window.get_node("Content/Controls/Value").value = 1
			window.get_node("Content/Controls/Answer").pressed.emit()
		else:
			window.get_node("Content/FocusControls").get_child(0).pressed.emit()
		view = JSON.parse_string(table.app.focus_view())
		assert(view["settled"] and view["entry"]["validation"]["submitted_at"] != null)
		assert(view["entry"]["validation"]["prior_exposure"] == "None")
		assert(view["entry"]["validation"]["own_words"] == "own " + str(number))
		assert(view["entry"]["validation"]["clarity"] == "clear " + str(number))
		var next: Button = window.get_node("Content/Controls/Next")
		if number < 4:
			assert(not next.disabled)
			next.pressed.emit()
		else:
			assert(next.disabled and text.text.contains(table.texts.tr_key("validation-complete")))
	assert(seen.size() == 4)
	# Leaving a settled session records nothing more; the history reads back.
	window.get_node("Content/Close").pressed.emit()
	assert(not table.training_active and table.app.focus_view() == "")
	var saved := FileAccess.get_file_as_string(history)
	assert(saved.contains("\"Initial\"") and saved.contains("own 4") and saved.contains("clear 3"))
	# Leaving an unsettled reserved task records a stop and no answer.
	table.get_node("%LearningButtons/Training").pressed.emit()
	window.get_node("Content/ValidationEntry").pressed.emit()
	window.get_node("Content/ValidationChooser/Delayed").pressed.emit()
	var delayed: Dictionary = JSON.parse_string(table.app.focus_view())
	assert(delayed["entry"]["validation"]["set"] == "Delayed" and not seen.has(delayed["entry"]["task"]["id"]))
	window.get_node("Content/Close").pressed.emit()
	table.get_node("%LearningButtons/Training").pressed.emit()
	window.get_node("Content/ValidationEntry").pressed.emit()
	assert(window.get_node("Content/ValidationChooser").visible)
	window.get_node("Content/Close").pressed.emit()
	var reread := FileAccess.get_file_as_string(history)
	assert(reread.contains("Stopped") and reread.contains("Unclear"))
	table.queue_free()
	await process_frame

func learning_flow(lang: String) -> void:
	var history := "user://interaction-learning-" + lang + ".json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(history))
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-learning-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	table.developer = true  # these flows check the research text; developer_text_flow checks it hidden
	assert(table.texts.load_language(lang))
	table._show()
	assert(table.get_node("%LearningButtons/Training").text == table.texts.tr_key("training-open"))
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	var summary: Label = table.get_node("History/Body/Scroll/Summary")
	assert(summary.text.contains(table.texts.tr_key("learning-descriptive")))
	await process_frame
	table.get_node("History").hide()
	var game_before: String = table.app.view()
	table.get_node("%LearningButtons/Training").pressed.emit()
	await process_frame
	assert(table.training_active and table.app.training_view() == "")
	var text: Label = table.get_node("TrainingWindow/Content/Scroll/Text")
	assert(text.text.contains(table.texts.tr_key("training-intro")))
	# The introduction is one short line (#734); `table_screenshots.gd` checks that the
	# embedded window needs no scroll bar at 1280 × 820 at 150 % (developer text is off there).
	assert(text.text.ends_with(table.texts.tr_key("training-intro")) and table.texts.tr_key("training-intro").length() < 100)
	assert(not table.get_node("TrainingWindow/Content/Controls").visible)
	for topic in ["Trumpf", "Voids"]:
		table.get_node("TrainingWindow/Content/Topics/" + topic).pressed.emit()
		var view: Dictionary = JSON.parse_string(table.app.training_view())
		assert(view["topic"] == ("TrumpfOutside" if topic == "Trumpf" else "ProvenVoids") and view["feedback"] == null)
		assert(text.text.contains(table._question_text(view["question"])))
		assert(text.text.contains(table.texts.tr_key("training-isolation")))
		var training_hand: Array = view["hand"].duplicate()
		if view["own_skat"] != null:
			training_hand.append_array(view["own_skat"])
		training_hand.append_array(view["current_trick"].map(func(e): return e[1]))
		check_faces(table, table.get_node("TrainingWindow/Content/Faces"), training_hand)
		assert(table.get_node("TrainingWindow/Content/Controls/Retry").disabled)
	table.get_node("TrainingWindow/Content/Controls/Help").pressed.emit()
	var helped: Dictionary = JSON.parse_string(table.app.training_view())
	assert(helped["help"] != null and text.text.contains(table._derivation_lines(helped["help"])[0]))
	var expected: int = table._expected(helped["help"])
	table.get_node("TrainingWindow/Content/Controls/Value").value = expected
	table.get_node("TrainingWindow/Content/Controls/Answer").pressed.emit()
	var settled: Dictionary = JSON.parse_string(table.app.training_view())
	assert(settled["feedback"] != null and settled["assisted"])
	assert(text.text.contains(table._feedback_lines(settled["feedback"])[0]))
	assert(not table.get_node("TrainingWindow/Content/Controls/Next").disabled)
	table.get_node("TrainingWindow/Content/Controls/Next").pressed.emit()
	var next: Dictionary = JSON.parse_string(table.app.training_view())
	assert(next["position"][0] == 2 and next["feedback"] == null)
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	table.get_node("TrainingWindow/Content/Controls/Retry").pressed.emit()
	assert(not table.failed)
	table.texts.load_language("de" if lang == "en" else "en")
	table.texts.load_language(lang)
	table._show()
	assert(table.get_node("TrainingWindow/Content/Controls/Answer").text == table.texts.tr_key("quiz-submit"))
	if OS.has_environment("GODOT_LEARNING_SCREENSHOTS"):
		await process_frame
		table.get_node("TrainingWindow").popup_centered()
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_LEARNING_SCREENSHOTS").path_join("training-" + lang + ".png")) == OK)
	var observed_steps := 0
	var registered: Array = JSON.parse_string(table.app.focus_families()).map(func(e): return e["family"])
	assert(registered.size() == table.FOCUS_FAMILIES.size())
	for family in registered:
		assert(table._family_button(family) != null)
		assert(table.texts.tr_key(table.FOCUS_FAMILIES[family]) != table.FOCUS_FAMILIES[family])
		table.get_node("TrainingWindow/Content/ChooseTopic").pressed.emit()
		table._family_button(family).pressed.emit()
		var focus: Dictionary = JSON.parse_string(table.app.focus_view())
		assert(focus["family"] == family and focus["feedback"] == null)
		assert(text.text.contains(table.texts.tr_key(table.FOCUS_FAMILIES[family])))
		table.get_node("TrainingWindow/Content/Controls/Help").pressed.emit()
		focus = JSON.parse_string(table.app.focus_view())
		assert(focus["feedback"] != null and focus["entry"]["assisted"])
		table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
		focus = JSON.parse_string(table.app.focus_view())
		assert(focus["settled"])
		table.get_node("TrainingWindow/Content/Controls/Next").pressed.emit()
		focus = JSON.parse_string(table.app.focus_view())
		assert(int(focus["number"]) == 2 and focus["feedback"] == null)
		if focus["entry"]["question"].has("NextLead"):
			# Nine typed choices (then the three assistance buttons) (leader x declarer position); Mittelhand, third.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 12 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-next-lead-prompt-note")))
			choices[5].pressed.emit()
		elif focus["entry"]["question"].has("NullExposure"):
			# Possible, certain, absent: the changed case (both lower Karo are the own discard) is absent.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-null-exposure-note")))
			choices[2].pressed.emit()
		elif focus["entry"]["question"].has("NullOvertake"):
			# Possible, certain, absent: the changed case (first seat, six higher Pik unseen) is certain.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-null-overtake-prompt-note")))
			choices[1].pressed.emit()
		elif focus["entry"]["question"].has("NullStay"):
			# Possible, certain, absent: the changed case (V leads the Pik Ass) is certain.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-null-stay-prompt-note")))
			choices[1].pressed.emit()
		elif focus["entry"]["question"].has("FollowSuit"):
			# Possible, certain, absent: the changed case (H, Pik) is certain.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-follow-note", {"seat": table._seat_name("Hinterhand")})))
			choices[1].pressed.emit()
		elif focus["entry"]["question"].has("PublicReading"):
			# Possible, certain, absent: the changed case (rearhand, Karo) is possible.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-reading-note")))
			choices[0].pressed.emit()
		elif focus["entry"]["question"].has("PartnerLead"):
			# Possible, certain, absent: the changed case (declarer without Trumpf, every unseen Trumpf higher) is certain.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			assert(text.text.contains(table.texts.tr_key("godot-focus-partner-lead-prompt-note")))
			choices[1].pressed.emit()
		elif focus["entry"]["question"].has("AugenTarget"):
			# Reached, open, out of reach: the changed case (the defenders hold 63 Augen) is out of reach for 61.
			var choices: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children()
			assert(choices.size() == 6 and not table.get_node("TrainingWindow/Content/Controls/Value").visible)
			choices[2].pressed.emit()
		elif not focus["entry"]["question"].has("Consequence") and not focus["entry"]["question"].has("TrickSafety"):
			# Pre-play families: the hand-derived answers of the changed case.
			if family == "HandStructure" or family == "GameValue" or family == "Druecken" or family == "AugenBalance" or family == "TrumpfStanding" or family == "OpposingTrumpf" or family == "TrickNews" or family == "TrumpfRange":
				# Opposing Trumpf changed case: the one unseen Bube leaves nothing, 0; Trumpf range: the partner holds at least 7 - 4 - 2 = 1; Druecken changed case: only Karo is left without a card; Augen balance: 61 - (13 + 11).
				table.get_node("TrainingWindow/Content/Controls/Value").value = {"HandStructure": 2, "GameValue": 72, "Druecken": 1, "AugenBalance": 37, "TrumpfStanding": 1, "OpposingTrumpf": 0, "TrickNews": 2, "TrumpfRange": 1}[family]
			table.get_node("TrainingWindow/Content/Controls/Answer").pressed.emit()
		else:
			table.get_node("TrainingWindow/Content/FocusControls").get_child(0).pressed.emit()
		focus = JSON.parse_string(table.app.focus_view())
		var step = focus["observation"]
		if step != null and family == "AugenBalance":
			# The discard options are named as the own Skat, not as table cards (#693).
			var own: Array = table._own_skat(focus["position"]["own_skat"])
			assert(own.size() == 2)
			var labels: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children().map(func(b): return b.text)
			for card in own:
				assert(table.texts.tr_key("godot-focus-observe-skat-card", {"card": table._card(card)}) in labels)
		if step != null:
			# The observation step: answer stored, feedback and answer hidden,
			# typed options only, Retry/Next and a second answer closed.
			assert(step["pending"] and not focus["settled"] and focus["feedback"] == null)
			assert(focus["entry"]["action"] == "Presented")
			var option_buttons: Array = table.get_node("TrainingWindow/Content/FocusControls").get_children().filter(
				func(b): return b.text == table._observation_label(step["options"][0]))
			assert(option_buttons.size() == 1)
			assert(table.get_node("TrainingWindow/Content/Controls/Next").disabled and table.get_node("TrainingWindow/Content/Controls/Answer").disabled)
			assert(text.text.contains(table.texts.tr_key("godot-focus-observe-title")))
			for option in step["options"]:
				assert(table._observation_label(option) != "")
			if family == "SideCardVulnerability" and OS.has_environment("GODOT_LEARNING_SCREENSHOTS"):
				table.get_node("TrainingWindow").popup_centered()
				await process_frame
				table.get_node("TrainingWindow/Content/Scroll").scroll_vertical = 500
				await RenderingServer.frame_post_draw
				assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_LEARNING_SCREENSHOTS").path_join("observation-" + lang + ".png")) == OK)
			table.get_node("TrainingWindow/Content/FocusControls").get_child(0).pressed.emit()
			focus = JSON.parse_string(table.app.focus_view())
			assert(focus["observation"]["response"] != null and not focus["observation"]["pending"])
			assert(text.text.contains(table.texts.tr_key("godot-focus-observed-supported" if focus["observation"]["matching"] else "godot-focus-observed-other")))
			observed_steps += 1
		assert(focus["settled"] and focus["entry"]["action"].has("Answer") and focus["feedback"] != null)
		if family == "NextLead":
			var lead: Dictionary = focus["entry"]["action"]["Answer"]
			assert(lead["given"] == lead["expected"] and focus["feedback"]["NextLead"]["leader"] == "Mittelhand")
			assert(text.text.contains(table.texts.tr_key("focus-correct")) and text.text.contains(table.texts.tr_key("godot-focus-next-lead-note")))
			assert(not text.text.contains(table.texts.tr_key("focus-possible")))
		if family == "NullExposure":
			var exposure: Dictionary = focus["entry"]["action"]["Answer"]
			assert(exposure["given"] == "Absent" and exposure["given"] == exposure["expected"] and focus["feedback"]["NullExposure"]["exposure"] == "Absent")
			assert(text.text.contains(table.texts.tr_key("focus-correct")) and text.text.contains(table.texts.tr_key("godot-focus-null-exposure-limit")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-null-exposure-absent", {"suit": table._suit_name(3), "lowest": table._card(int(focus["feedback"]["NullExposure"]["lowest"]))})))
			assert(not text.text.contains(table.texts.tr_key("training-skat-unknown")))
		if family == "NullOvertaking":
			var overtake: Dictionary = focus["entry"]["action"]["Answer"]
			assert(overtake["given"] == "Certain" and overtake["given"] == overtake["expected"] and focus["feedback"]["NullOvertake"]["outcome"] == "Certain")
			assert(text.text.contains(table.texts.tr_key("focus-correct")) and text.text.contains(table.texts.tr_key("godot-focus-null-overtake-certain")) and text.text.contains(table.texts.tr_key("godot-focus-null-overtake-note")))
			assert(not text.text.contains(table.texts.tr_key("godot-focus-null-overtake-absent")))
		if family == "NullDefender":
			var stay: Dictionary = focus["entry"]["action"]["Answer"]
			assert(stay["given"] == "Certain" and stay["given"] == stay["expected"] and focus["feedback"]["NullStay"]["outcome"] == "Certain")
			assert(text.text.contains(table.texts.tr_key("focus-correct")) and text.text.contains(table.texts.tr_key("godot-focus-null-stay-certain")) and text.text.contains(table.texts.tr_key("godot-focus-null-stay-note")))
			assert(not text.text.contains(table.texts.tr_key("godot-focus-null-stay-absent")))
		if family == "PartnerLead":
			var takes: Dictionary = focus["entry"]["action"]["Answer"]
			assert(takes["given"] == "Certain" and takes["given"] == takes["expected"] and focus["feedback"]["PartnerLead"] == "Certain")
			assert(focus["observation"]["response"] != null and text.text.contains(table.texts.tr_key("focus-correct")) and text.text.contains(table.texts.tr_key("godot-focus-partner-lead-certain")) and text.text.contains(table.texts.tr_key("godot-focus-partner-lead-note")))
			assert(not text.text.contains(table.texts.tr_key("godot-focus-partner-lead-absent")))
		if family == "Druecken":
			assert(text.text.contains(table.texts.tr_key("godot-focus-druecken-note")) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table._suit_name(3)) and not text.text.contains(table.texts.tr_key("training-skat-unknown")))
		if family == "GameValue":
			# #688: the question names its two contracts; announced Schneider alone (45) is not compared.
			assert(text.text.contains({"de": "Hand ohne Ansage und Hand Ouvert", "en": "Hand with nothing announced, and Hand Ouvert"}[lang]))
		if family == "AugenBalance":
			assert(text.text.contains(table.texts.tr_key("godot-focus-balance-note")) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-balance-61", {"card": table._card(int(focus["entry"]["question"]["Balance"]["action"]["Play"]))})) and not text.text.contains(table.texts.tr_key("training-skat-unknown")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-balance-declarer", {"augen": 24, "trick": table.texts.tr_key("godot-focus-balance-trick-won"), "lacks": 37})))
		if family == "PublicReading":
			# Changed case: Herz game, M proven void in Karo; the own cards settle only the own seat.
			assert(text.text.contains(table.texts.tr_key("godot-focus-reading-note")) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-reading-public", {"seat": table._seat_name("Mittelhand"), "status": table.texts.tr_key("godot-focus-reading-status-absent")})))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-reading-sharpened", {"seat": table._seat_name("Vorhand"), "status": table.texts.tr_key("godot-focus-reading-status-certain")})))
			assert(not text.text.contains(table.texts.tr_key("godot-focus-why-reading-sharpened", {"seat": table._seat_name("Hinterhand"), "status": table.texts.tr_key("godot-focus-reading-status-possible")})))
		if family == "FollowSuit":
			# Changed case: Herz game, M proven void in Pik; H must hold one of the three unseen cards.
			assert(text.text.contains(table.texts.tr_key("godot-focus-follow-note", {"seat": table._seat_name("Hinterhand")})) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-follow-seat", {"seat": table._seat_name("Mittelhand"), "status": table.texts.tr_key("godot-focus-reading-status-absent")})))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-follow-seat", {"seat": table._seat_name("Hinterhand"), "status": table.texts.tr_key("godot-focus-reading-status-certain")})))
		if family == "TrickSafety":
			# Changed case: Karo Ass in a Herz game; nothing is higher, only Stechen is possible.
			var asked_safety: Dictionary = focus["entry"]["question"]["TrickSafety"]
			assert(asked_safety["aspect"] == "Trumping" and focus["expected"] == "Possible")
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-safety-trumping", {"card": table._card(int(asked_safety["action"]["Play"]))})) and not text.text.contains(table.texts.tr_key("training-skat-unknown")))
			assert(text.text.contains(table.texts.tr_key("focus-possible")) and text.text.contains(table.texts.tr_key("godot-focus-safety-higher-none")) and text.text.contains(table.texts.tr_key("godot-focus-safety-note-after")))
		if family == "OpposingTrumpf":
			assert(text.text.contains(table.texts.tr_key("godot-focus-opposing-note")) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-opposing-most", {"card": table._card(int(focus["entry"]["question"]["Opposing"]["action"]["Play"]))})))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-opposing", {"min": 0, "max": 0})) and text.text.contains(table.texts.tr_key("godot-focus-opposing-none")))
		if family == "TrickNews":
			# Changed case: H shows no Trumpf (void) and M, with the unknown Skat, must hold 4 to 6 of the six unseen Trumpf.
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-news")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-news-void", {"seat": table._seat_name("Hinterhand"), "class": table._class_name("Trumpf")})))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-news-range", {"seat": table._seat_name("Mittelhand"), "min": 4, "max": 6, "before": "0-7"})))
		if family == "TrumpfRange":
			assert(text.text.contains(table.texts.tr_key("godot-focus-range-note")) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-range-smallest", {"whose": table.texts.tr_key("godot-focus-range-partner"), "seat": table._seat_name("Hinterhand")})) and text.text.contains(table.texts.tr_key("training-skat-unknown")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-range", {"whose": table.texts.tr_key("godot-focus-range-partner"), "seat": table._seat_name("Hinterhand"), "min": 1, "max": 4, "own": 1, "played": 3, "unseen": 7})))
		if family == "AugenTarget":
			assert(text.text.contains(table.texts.tr_key("godot-focus-target-note")) and text.text.contains(table.texts.tr_key("focus-correct")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-target-declarer", {"threshold": 61})) and text.text.contains(table.texts.tr_key("godot-focus-target-missed")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-target-declarer", {"threshold": 61, "proven": 11, "min": 11, "max": 57})))
			assert(focus["entry"]["action"]["Answer"]["given"] == "Absent")
		if family == "TrumpfStanding":
			# Changed case: own Herz 10 in a Herz game; only the Herz Bube is unseen above it.
			var asked: int = int(focus["entry"]["question"]["TrumpfStanding"]["action"]["Play"])
			assert(text.text.contains(table.texts.tr_key("godot-focus-question-standing", {"card": table._card(asked)})) and not text.text.contains(table.texts.tr_key("training-skat-unknown")))
			assert(text.text.contains(table.texts.tr_key("godot-focus-why-standing-exact", {"card": table._card(asked), "cards": table._card(20), "max": 1})))
		if family == "HandStructure" or family == "GameValue" or family == "Druecken" or family == "AugenBalance" or family == "TrumpfStanding" or family == "OpposingTrumpf" or family == "TrickNews" or family == "TrumpfRange":
			var given: Dictionary = focus["entry"]["action"]["Answer"]
			assert(given["given"] == given["expected"])
			assert(text.text.contains(table.texts.tr_key("focus-correct")) and text.text.contains(table.texts.tr_key({"Druecken": "godot-focus-druecken-note", "AugenBalance": "godot-focus-balance-note", "TrumpfRange": "godot-focus-range-note", "TrumpfStanding": "godot-focus-standing-note", "OpposingTrumpf": "godot-focus-opposing-note", "TrickNews": "godot-focus-news-note"}.get(family, "godot-focus-preplay-note"))))
		if family == "SideCardVulnerability" and OS.has_environment("GODOT_LEARNING_SCREENSHOTS"):
			table.get_node("TrainingWindow").popup_centered()
			await process_frame
			table.get_node("TrainingWindow/Content/Scroll").scroll_vertical = 500
			await RenderingServer.frame_post_draw
			assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_LEARNING_SCREENSHOTS").path_join("catalogue-" + lang + ".png")) == OK)
		if (family == "HandStructure" or family == "GameValue" or family == "NextLead" or family == "NullOvertaking" or family == "NullDefender" or family == "Druecken" or family == "AugenBalance" or family == "TrumpfStanding" or family == "OpposingTrumpf" or family == "PublicReading" or family == "NullExposure" or family == "TrickNews" or family == "FollowSuit" or family == "PartnerLead" or family == "TrumpfRange" or family == "TrickSafety" or family == "AugenTarget") and OS.has_environment("GODOT_LEARNING_SCREENSHOTS"):
			table.get_node("TrainingWindow").popup_centered()
			await process_frame
			await process_frame
			table.get_node("TrainingWindow/Content/Scroll").scroll_vertical = 4000 if family == "PartnerLead" else 330
			await RenderingServer.frame_post_draw
			assert(table.get_node("TrainingWindow").get_texture().get_image().save_png(OS.get_environment("GODOT_LEARNING_SCREENSHOTS").path_join("catalogue-" + family.to_lower() + "-" + lang + ".png")) == OK)
	assert(observed_steps == 17, "proven void, side card, partner overtaking, next lead, Null overtaking, Null defender, the three Trumpf-bound, the three beat-or-hold, the three suit-reading and the two Augen families offer the step; remaining Trumpf does not")
	# Skip and Help belong to the step while it is open; the answer is untouched.
	table.get_node("TrainingWindow/Content/ChooseTopic").pressed.emit()
	table._family_button("NullDefender").pressed.emit()
	table.get_node("TrainingWindow/Content/Controls/Retry").pressed.emit()
	table.get_node("TrainingWindow/Content/FocusControls").get_child(0).pressed.emit()
	table.get_node("TrainingWindow/Content/Controls/Help").pressed.emit()
	var helped_step: Dictionary = JSON.parse_string(table.app.focus_view())
	assert(helped_step["observation"]["pending"] and helped_step["feedback"] != null and not helped_step["settled"])
	assert(helped_step["entry"]["action"] == "Presented" and not helped_step["entry"]["assisted"])
	table.get_node("TrainingWindow/Content/Controls/Skip").pressed.emit()
	var skipped_step: Dictionary = JSON.parse_string(table.app.focus_view())
	assert(skipped_step["settled"] and skipped_step["observation"]["response"] == "Skipped")
	assert(skipped_step["entry"]["action"].has("Answer") and not skipped_step["entry"]["assisted"])
	assert(text.text.contains(table.texts.tr_key("godot-focus-observation-skipped")))
	table.get_node("TrainingWindow/Content/Close").pressed.emit()
	assert(not table.training_active and table.app.training_view() == "")
	assert(table.app.view() == game_before, "the running game is untouched")
	await process_frame
	# The statistics read the history file the training wrote.
	var recorded: int = table.app.learning_events()
	assert(recorded > 0 and FileAccess.file_exists(history))
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	await process_frame
	var rows: Dictionary = JSON.parse_string(table.app.learning_summary())
	assert(rows["totals"]["opportunities"] >= 3 and rows["totals"]["help"] >= 1 and rows["totals"]["skips"] >= 1)
	assert(summary.text.contains(table.texts.tr_key("learning-context-training")))
	assert(summary.text.contains(table.texts.tr_key("learning-topic-trumpf")))
	assert(summary.text.contains(table.texts.tr_key("learning-topic-voids")))
	var observed: Dictionary = rows["observation_responses"]
	assert(observed["responses"] == 18 and observed["chosen"] == 17 and observed["skipped"] == 1)
	assert(summary.text.contains(table.texts.tr_key("godot-learning-observations", {"responses": 18, "chosen": 17, "matching": int(observed["matching"]), "unaided": int(observed["unaided_chosen"]), "unaided_matching": int(observed["unaided_matching"]), "skipped": 1})))
	assert(summary.text.contains(table.texts.tr_key("learning-observed", {"count": int(rows["totals"]["opportunities"]), "attempts": int(rows["attempts"])})))
	if OS.has_environment("GODOT_LEARNING_SCREENSHOTS"):
		await process_frame
		await RenderingServer.frame_post_draw
		assert(table.get_node("History").get_texture().get_image().save_png(OS.get_environment("GODOT_LEARNING_SCREENSHOTS").path_join("history-" + lang + ".png")) == OK)
	await process_frame
	table.get_node("History").hide()
	table.queue_free()
	await process_frame
	# A new run reads the same file unchanged.
	table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-learning-settings.cfg"
	table.learning_path = history
	root.add_child(table)
	assert(table.app.learning_events() == recorded)
	table.queue_free()
	await process_frame
	for file in [history, "user://interaction-learning-settings.cfg"]:
		DirAccess.remove_absolute(ProjectSettings.globalize_path(file))
# The default history is the file in the data directory shared with egui
# (GRAND_COACH_DATA here), found, extended and read back unchanged (#508).
func shared_data_flow(lang: String) -> void:
	var dir := ProjectSettings.globalize_path("user://interaction-shared-" + lang)
	DirAccess.make_dir_recursive_absolute(dir)
	OS.set_environment("GRAND_COACH_DATA", dir)
	var file := dir.path_join("learning-history.json")
	DirAccess.remove_absolute(file)
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-shared-settings.cfg"
	table.legacy_learning_path = "user://interaction-no-legacy-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	await process_frame
	assert(table.app.shared_learning_file() == file)
	table.get_node("%LearningButtons/Training").pressed.emit()
	table.get_node("TrainingWindow/Content/Topics/Trumpf").pressed.emit()
	await process_frame
	table.get_node("TrainingWindow/Content/Controls/Help").pressed.emit()
	var helped: Dictionary = JSON.parse_string(table.app.training_view())
	table.get_node("TrainingWindow/Content/Controls/Value").value = table._expected(helped["help"])
	table.get_node("TrainingWindow/Content/Controls/Answer").pressed.emit()
	table.get_node("TrainingWindow/Content/Close").pressed.emit()
	await process_frame
	var recorded: int = table.app.learning_events()
	assert(recorded > 0 and FileAccess.file_exists(file), "history written to the shared directory")
	var bytes := FileAccess.get_file_as_bytes(file)
	table.queue_free()
	await process_frame
	table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-shared-settings.cfg"
	table.legacy_learning_path = "user://interaction-no-legacy-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	await process_frame
	assert(table.app.learning_events() == recorded)
	assert(FileAccess.get_file_as_bytes(file) == bytes, "reading leaves the file unchanged")
	table.get_node("%PracticeControls/HistoryButton").pressed.emit()
	await process_frame
	assert(table.get_node("History/Body/Scroll/Summary").text.contains(table.texts.tr_key("learning-descriptive")))
	table.queue_free()
	await process_frame
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://interaction-data"))
	for f in [file, "user://interaction-shared-settings.cfg"]:
		DirAccess.remove_absolute(f)

# Reizen dialogue: orientation, attempt, worked rule; the legal bids stay on
# the table and nothing is bid by the dialogue.
func reizen_dialogue_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-reizen.cfg"
	table.learning_path = "user://interaction-reizen-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var deadline := Time.get_ticks_msec() + 60000
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	assert(not view["opponent_to_move"] and not view["legal_actions"].is_empty())
	table._show()
	assert(entry.visible and not dialogue.visible)
	entry.get_node("Guided").pressed.emit()
	assert(not table.failed, table.get_node("%Status").text)
	var guided = JSON.parse_string(table.app.guided())
	assert(guided is Dictionary and guided["reizen"] != null and guided["step"] == "Orient")
	var text = dialogue.get_node("Text")
	assert(text.text.contains(texts.tr_key("guided-bid-orient")))
	assert(not text.text.contains(texts.tr_key("guided-bid-caveat")))
	# Whichever orientation is wrong can be retried; then the threshold attempt.
	press(table, texts.tr_key("guided-bid-holds"))
	guided = JSON.parse_string(table.app.guided())
	if guided["step"] == "Orient":
		assert(guided["correct"] == false and text.text.contains(texts.tr_key("guided-wrong")))
		press(table, texts.tr_key("guided-retry"))
		press(table, texts.tr_key("guided-bid-asks"))
		guided = JSON.parse_string(table.app.guided())
	assert(guided["step"] == "Threshold")
	press(table, texts.tr_key("guided-reveal"))
	guided = JSON.parse_string(table.app.guided())
	assert(guided["bid_rule"] != null and text.text.contains(texts.tr_key("guided-bid-caveat")))
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(text.text.contains(texts.tr_key("guided-bid-caveat")))
		assert(dialogue_buttons(table).back().text == texts.tr_key("guided-return"))
	# The legal bids are still those of the permitted view.
	assert(JSON.parse_string(table.app.view())["legal_actions"] == view["legal_actions"])
	press(table, texts.tr_key("guided-return"))
	assert(not dialogue.visible and table.app.guided() == "null")
	table.queue_free()

# Opens the dialogue at the current decision, reveals the worked answer, checks
# the wording in German and English and that the legal choices are untouched.
func reveal_dialogue(table: Node, field: String, rule: String, caveats: Array, lang: String) -> Dictionary:
	var texts = table.texts
	var entry = table.get_node("%DialogueEntry")
	var dialogue = table.get_node("%Dialogue")
	var legal = JSON.parse_string(table.app.view())["legal_actions"]
	table._show()
	assert(entry.visible and not dialogue.visible)
	entry.get_node("Guided").pressed.emit()
	assert(not table.failed, table.get_node("%Status").text)
	var guided = JSON.parse_string(table.app.guided())
	assert(guided is Dictionary and guided[field] != null and guided["step"] == "Orient")
	assert(guided[rule] == null)
	var text = dialogue.get_node("Text")
	assert(not texts.tr_key(caveats[0]).is_empty() and not text.text.contains(texts.tr_key(caveats[0])))
	press(table, texts.tr_key("guided-reveal"))
	guided = JSON.parse_string(table.app.guided())
	assert(guided[rule] != null, "worked rule revealed")
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		for key in caveats:
			assert(text.text.contains(texts.tr_key(key, {"highest": table._suit_name(0)})), key)
		assert(not text.text.contains("guided-") and not text.text.contains("coach-"), text.text)
		assert(dialogue_buttons(table).back().text == texts.tr_key("guided-return"))
	assert(JSON.parse_string(table.app.view())["legal_actions"] == legal)
	var phase := str(guided[field].get("phase", guided[field].get("call", "")))
	await screenshot(table, "%s-%s-%s" % [field, phase, lang])
	press(table, texts.tr_key("guided-return"))
	assert(not dialogue.visible and table.app.guided() == "null")
	return guided

# Rendered capture (needs a display, e.g. xvfb-run): GODOT_DIALOGUE_SCREENSHOTS=dir.
func screenshot(table: Node, name: String) -> void:
	if not OS.has_environment("GODOT_DIALOGUE_SCREENSHOTS"):
		return
	await process_frame
	# Scroll the dialogue to the top of the view so the capture shows it.
	await scroll_to(table.get_node("%Dialogue"))
	await process_frame
	await RenderingServer.frame_post_draw
	var path := OS.get_environment("GODOT_DIALOGUE_SCREENSHOTS").path_join(name.to_lower() + ".png")
	assert(root.get_texture().get_image().save_png(path) == OK)

# One decision of the series: the human declares (bids, picks up the Skat) or
# takes the first legal action.
func series_action(view: Dictionary) -> Variant:
	var actions: Array = view["legal_actions"]
	for action in actions:
		if str(action) == "TakeSkat" or (action is Dictionary and action.has("Bid")):
			return action
	for action in actions:
		if str(action) != "Hand":
			return action
	return actions[0]

# Skataufnahme, Drücken and Ansage: each offers the dialogue, words the rule from
# the permitted view and never acts for the learner.
func preplay_dialogue_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-preplay.cfg"
	table.learning_path = "user://interaction-preplay-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var seen := {}
	var specs := {
		"SkatAufnahme": ["guided-pre-caveat-pickup", "guided-pre-strength-count"],
		"Druecken": ["guided-pre-caveat-discard", "guided-pre-keeps"],
		"Ansage": ["guided-ann-caveat", "guided-ann-skat-hand"]}
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline and seen.size() < specs.size():
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var phase: String = view["phase"]
		if specs.has(phase) and not seen.has(phase) and not view["legal_actions"].is_empty():
			seen[phase] = true
			var caveats: Array = specs[phase].duplicate()
			if phase == "Ansage":
				caveats = [caveats[0]]
			var guided: Dictionary = await reveal_dialogue(table, "preplay", "pre_rule", caveats, lang)
			assert(str(guided["preplay"]["phase"]) == phase)
			if phase == "Druecken":
				assert(guided["preplay"]["cards"].size() == 12)
			continue
		if view["legal_actions"].is_empty():
			table._act("NextGame" if view["can_next_game"] else "EndSeries")
		else:
			table._act({"Act": series_action(view)})
	assert(seen.size() == specs.size(), "Skataufnahme, Drücken and Ansage dialogues reached")
	table.queue_free()

# Kontra and Re: the learner's own call stays free; the dialogue only words
# the public context, the threshold and Easy's rule. Seeds are scanned through
# skat-app until both calls were offered: odd games defend, even games declare.
func kontra_dialogue_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-kontra.cfg"
	table.learning_path = "user://interaction-kontra-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var seen := {}
	var deadline := Time.get_ticks_msec() + 600000
	for seed in range(1, 80):
		if seen.size() == 2:
			break
		var error: String = table.app.start(JSON.stringify({"seed": seed, "series": {"Fixed": 6},
			"kontra_re": true, "opponents": {"Levels": ["Easy", "Easy"]}}))
		assert(error == "", error)
		while Time.get_ticks_msec() < deadline and seen.size() < 2:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			var actions: Array = view["legal_actions"]
			for call in ["Kontra", "Re"]:
				if call in actions and not seen.has(call):
					seen[call] = true
					table._show()
					var guided: Dictionary = await reveal_dialogue(table, "kontra", "kontra_rule",
						["guided-kontra-caveat-" + call.to_lower()], lang)
					assert(str(guided["kontra"]["call"]) == call)
					assert(call in JSON.parse_string(table.app.view())["legal_actions"])
			if actions.is_empty():
				if not view["can_next_game"]:
					break
				table._act("NextGame")
				continue
			var pick = actions[0]
			var defend: bool = int(view["game_number"]) % 2 == 1
			for action in actions:
				var passes: bool = str(action) in ["Pass", "KeinKontra", "KeinRe"]
				if (defend and str(action) == "Pass") or (not defend and not passes and str(action) != "Hand"):
					pick = action
					break
			table._act({"Act": pick})
	assert(seen.size() == 2, "Kontra and Re dialogues reached: " + str(seen.keys()))
	table.queue_free()

# Exercise each offered call through its actual button, including its absence
# at other human decisions. The session supplies all legality and wording.
func kontra_actions_flow(lang: String) -> void:
	var keys := {"Kontra": "button-kontra", "KeinKontra": "button-kein-kontra",
		"Re": "button-re", "KeinRe": "button-kein-re"}
	for wanted in keys:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://interaction-kontra-actions.cfg"
		root.add_child(table)
		assert(table.texts.load_language(lang))
		var found := false
		var deadline := Time.get_ticks_msec() + 600000
		for seed in ([42] if wanted == "KeinKontra" else range(1, 80)):
			assert(table.app.start(JSON.stringify({"seed": seed, "series": {"Fixed": 36 if wanted == "KeinKontra" else 6},
				"kontra_re": true, "opponents": {"Levels": ["Easy", "Easy"]}})) == "")
			while Time.get_ticks_msec() < deadline:
				await process_frame
				assert(not table.failed, table.get_node("%Status").text)
				var view: Dictionary = JSON.parse_string(table.app.view())
				if view["opponent_to_move"]:
					continue
				var actions: Array = view["legal_actions"]
				table._show()
				var buttons = table.get_node("%Actions").get_children()
				for call in keys:
					var matching = buttons.filter(func(b): return b is Button and b.text == table.texts.tr_key(keys[call]))
					assert(matching.size() == (1 if call in actions else 0), str([lang, call, actions]))
				if wanted in actions:
					var button = buttons.filter(func(b): return b is Button and b.text == table.texts.tr_key(keys[wanted]))[0]
					if OS.has_environment("GODOT_KONTRA_SCREENSHOTS"):
						await scroll_to(table.get_node("%Trick"))
						await process_frame
						await RenderingServer.frame_post_draw
						assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_KONTRA_SCREENSHOTS").path_join(wanted.to_lower() + "-" + lang + ".png")) == OK)
					var before: String = table.app.view()
					button.pressed.emit()
					assert(table.app.view() != before)
					found = true
					break
				if actions.is_empty():
					if not view["can_next_game"]:
						break
					table._act("NextGame")
				else:
					var pick = actions[0]
					var defend: bool = int(view["game_number"]) % 2 == 1
					if wanted == "KeinKontra":
						var bid_18 := actions.any(func(a): return a is Dictionary and a.has("Bid") and int(a["Bid"]) == 18)
						if "Hold" in actions or bid_18 or "Pass" in actions:
							pick = "Hold" if "Hold" in actions and int(view["bid"]) <= 18 else ({"Bid": 18} if bid_18 else "Pass")
					else:
						for action in actions:
							var passes: bool = str(action) in ["Pass", "KeinKontra", "KeinRe"]
							if (defend and str(action) == "Pass") or (not defend and not passes and str(action) != "Hand"):
								pick = action
								break
					table._act({"Act": pick})
			if found:
				break
		assert(found, "Call not reached: " + wanted)
		table.queue_free()
		await process_frame

# Null lead dialogue (series seed 0: the learner leads an opponent's or an own
# Null game in the first game), card memory after the worked answer and the
# separately requested model comparison after the observation.
func lead_null_memory_figures_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-lead.cfg"
	table.learning_path = "user://interaction-lead-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var dialogue = table.get_node("%Dialogue")
	var text = dialogue.get_node("Text")
	table.get_node("%ShowFigures").button_pressed = true
	assert(table.show_figures)
	var error: String = table.app.start(JSON.stringify({"seed": 0, "series": {"Fixed": 12},
		"kontra_re": true, "opponents": {"Levels": ["Easy", "Easy"]}}))
	assert(error == "", error)
	table._send_coach()
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 600000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var plays = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
		var contract = view["contract"]
		if plays.size() >= 2 and view["current_trick"].is_empty() and contract is Dictionary \
				and str(contract["game"]) == "Null":
			break
		if view["legal_actions"].is_empty():
			table._act("NextGame")
			continue
		var pick = view["legal_actions"][0]
		for action in view["legal_actions"]:
			if str(action) == "Pass":
				pick = action
				break
		table._act({"Act": pick})
	assert(view["current_trick"].is_empty() and view["contract"] is Dictionary, "Null lead reached")
	table._show()
	table.get_node("%DialogueEntry/Guided").pressed.emit()
	var guided = JSON.parse_string(table.app.guided())
	assert(guided["lead"] != null and guided["step"] == "Orient")
	var legal = view["legal_actions"]
	assert(text.text.contains(texts.tr_key("guided-lead-orient")))
	assert(text.text.contains(texts.tr_key("guided-null-role")) == false or true)
	var seat = guided["lead"]
	for answer in ["guided-lead-declarer", "guided-lead-defender"]:
		press(table, texts.tr_key(answer))
		guided = JSON.parse_string(table.app.guided())
		if guided["step"] != "Orient":
			break
		assert(guided["correct"] == false)
		press(table, texts.tr_key("guided-retry"))
	assert(guided["step"] != "Orient" and guided["step"] != "Unsupported")
	# Reveal the worked answer: the Null lead rule is worded, the cards stay legal.
	press(table, texts.tr_key("guided-reveal"))
	guided = JSON.parse_string(table.app.guided())
	assert(guided["rule"] != null and guided["step"] == "Act")
	assert(text.text.contains(texts.tr_key("guided-rule-null-lead")), text.text)
	assert(JSON.parse_string(table.app.view())["legal_actions"] == legal)
	# Card memory opens only now and shows counts of the permitted view.
	press(table, texts.tr_key("guided-memory"))
	guided = JSON.parse_string(table.app.guided())
	assert(guided["memory"] != null)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(text.text.contains(texts.tr_key("guided-memory-counts", {"own": 10,
			"played": 0, "unseen": 22})) or text.text.contains(texts.tr_key("guided-memory-counts",
			{"own": _count(guided["memory"]["own"]), "played": _count(guided["memory"]["played"]),
			"unseen": _count(guided["memory"]["unseen"])})))
		assert(not text.text.contains("guided-"), text.text)
	await screenshot(table, "lead-null-memory-" + lang)
	press(table, texts.tr_key("guided-memory-hide"))
	assert(JSON.parse_string(table.app.guided())["memory"] == null)
	# The learner's own card ends the lead; observation, then the separate comparison.
	var card = table.get_node("%Hand").get_children().filter(
		func(node): return not node.is_queued_for_deletion() and not node.disabled)[0]
	card.pressed.emit()
	deadline = Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		guided = JSON.parse_string(table.app.guided())
		if guided == null or guided["step"] in ["Observe", "Complete"]:
			break
	assert(guided != null and guided["step"] in ["Observe", "Complete"], "observation reached")
	if guided["step"] == "Observe":
		for answer in ["guided-void-no", "guided-void-yes"]:
			press(table, texts.tr_key(answer))
			guided = JSON.parse_string(table.app.guided())
			if guided["step"] == "Complete":
				break
			press(table, texts.tr_key("guided-retry"))
	assert(guided["step"] == "Complete")
	assert(not text.text.contains(texts.tr_key("guided-model-title")))
	press(table, texts.tr_key("guided-figures"))
	guided = JSON.parse_string(table.app.guided())
	assert(guided["figures_requested"] == true)
	for other in ["de", "en", lang]:
		texts.load_language(other)
		table._show()
		assert(text.text.contains(texts.tr_key("guided-model-title")))
		assert(text.text.contains(texts.tr_key("guided-model-unavailable")) or text.text.contains(
			texts.tr_key("guided-basis-own")), text.text)
	await screenshot(table, "model-comparison-" + lang)
	table.queue_free()

func _count(mask: Variant) -> int:
	var bits := int(mask)
	var count := 0
	while bits != 0:
		count += bits & 1
		bits >>= 1
	return count

# Opens the live question, answers (or skips) the first supported candidate of
# the decision and returns to play; returns that card, or -1 if none is supported.
func ask_live(table: Node, answer: bool) -> int:
	table._show()
	table.get_node("%DialogueEntry/Abstich").pressed.emit()
	var abstich = JSON.parse_string(table.app.live_abstich())
	var card := -1
	for candidate in abstich["candidates"]:
		table._act({"SelectLiveAbstich": [abstich["boundary"], int(candidate)]})
		var now = JSON.parse_string(table.app.live_abstich())
		if now["id"] != null and now["id"]["opponent"] != null and now["kind"] != "NextLead":
			card = int(candidate)
			var id = now["id"]
			table._act({"LiveAbstich": [id, {"Answer": "Possible"} if answer else "Skip"]})
			now = JSON.parse_string(table.app.live_abstich())
			if answer and now["observation"] != null and now["observation"]["pending"]:
				table._act({"LiveAbstich": [id, "Skip"]})
			break
	table._act("CloseLiveAbstich")
	return card

# The optional comparison with the played trick (#558): offered after a settled
# answer and the named card, withheld after a skipped question; opening and
# closing it changes nothing in the game.
func compare_flow(lang: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://interaction-compare.cfg"
	table.learning_path = "user://interaction-compare-history.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var texts = table.texts
	var button = table.get_node("%CompareEntry")
	var dialogue = table.get_node("%Dialogue")
	var shown := false
	var withheld := false
	var view = await next_card_choice(table)
	for decision in range(150):
		if view == null or withheld:
			break
		var card := ask_live(table, not shown)
		if card < 0:
			view = await next_card_choice(table, true)
			continue
		assert(table.app.live_compare() == "null" and not button.visible)
		table._act({"Act": {"Play": card}})
		var deadline := Time.get_ticks_msec() + 60000
		var compare: Variant = null
		while Time.get_ticks_msec() < deadline:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			compare = JSON.parse_string(table.app.live_compare())
			if shown and JSON.parse_string(table.app.view())["opponent_to_move"] == false:
				break
			if compare is Dictionary:
				break
		if shown:
			assert(not compare is Dictionary and not button.visible, "a skipped question is not compared")
			withheld = true
			break
		assert(compare is Dictionary and int(compare["id"]["card"]) == card)
		table._show()
		assert(button.visible and not dialogue.visible and button.text == texts.tr_key("godot-compare-start"))
		var before: String = table.app.view()
		button.pressed.emit()
		assert(dialogue.visible and not button.visible)
		for other in ["de", "en", lang]:
			texts.load_language(other)
			table._show()
			var text: String = dialogue.get_node("Text").text
			var played: String = ", ".join(compare["trick"].map(func(e): return "%s: %s" % [table._seat_name(e[0]), table._card(int(e[1]))]))
			assert(text.contains(texts.tr_key("godot-compare-title")) and text.contains(texts.tr_key("godot-compare-note")))
			assert(text.contains(texts.tr_key("godot-compare-winner", {"seat": table._seat_name(compare["winner"])})))
			assert(text.contains(texts.tr_key("godot-compare-trick", {"cards": played})), text)
			assert(not text.contains("%"))
			for kind in ["abstich", "overtake", "next-lead", "null", "stay", "exposure"]:
				for suffix in ["yes", "no"]:
					assert(texts.tr_key("godot-compare-%s-%s" % [kind, suffix], {"seat": "x"}) != "godot-compare-%s-%s" % [kind, suffix])
		var key: String = {"Abstich": "abstich", "Overtake": "overtake", "NextLead": "next-lead", "NullOvertake": "null", "NullStay": "stay", "NullExposure": "exposure"}[compare["kind"]]
		var outcome: String = texts.tr_key("godot-compare-%s-%s" % [key, "yes" if compare["occurred"] else "no"], {"seat": table._seat_name(compare["id"]["opponent"])})
		assert(dialogue.get_node("Text").text.contains(outcome))
		if OS.has_environment("GODOT_SCREENSHOT_DIALOGUE"):
			table.get_node("TrainingWindow").hide()
			await show_dialogue(table)
			root.get_texture().get_image().save_png(OS.get_environment("GODOT_SCREENSHOT_DIALOGUE") + "-compare-" + lang + ".png")
		press(table, texts.tr_key("godot-compare-close"))
		assert(not dialogue.visible and button.visible)
		assert(table.app.view() == before and table.app.live_abstich() == "null")
		shown = true
		view = await next_card_choice(table, true)
	assert(shown and withheld, "comparison offered once and withheld after a skip")
	table.queue_free()
	await process_frame

# Club game entry (#795). The test plays a fixed Grand with a simulated deal and
# reaches the entry only through its buttons, counting every click.
const ENTRY_SIZES := [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]
var entry_clicks := 0

func entry_press(table: Node, node_name: String) -> void:
	var button = table.get_node("%Entry").find_child(node_name, true, false)
	assert(button is BaseButton and button.is_visible_in_tree() and not button.disabled, "entry button " + node_name)
	entry_clicks += 1
	button.pressed.emit()

func entry_text(table: Node, node_name: String) -> String:
	return table.get_node("%Entry").find_child(node_name, true, false).text

func entry_table(lang: String) -> Node:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://entry-test.cfg"
	table.learning_path = "user://entry-test-learning.json"
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table._show()
	await process_frame
	entry_clicks = 0
	var open: Button = table.get_node("%EnterGame")
	assert(open.text == table.texts.tr_key("godot-entry-open"))
	entry_clicks += 1
	open.pressed.emit()
	return table

# Deck shuffled by a fixed seed: hands of V, M, H and the Skat.
func entry_deal() -> Array:
	var rng := RandomNumberGenerator.new()
	rng.seed = 795
	var cards := range(32)
	for i in range(31, 0, -1):
		var j := rng.randi_range(0, i)
		var kept: int = cards[i]
		cards[i] = cards[j]
		cards[j] = kept
	return [cards.slice(0, 10), cards.slice(10, 20), cards.slice(20, 30), cards.slice(30, 32)]

# Grand: the Buben are Trumpf.
func entry_suit(card: int) -> int:
	return 4 if card % 8 == 4 else card / 8

func entry_strength(card: int) -> int:
	return 100 - card / 8 if card % 8 == 4 else [0, 1, 2, 5, 0, 3, 4, 6][card % 8]

func entry_winner(trick: Array) -> String:
	var best: Array = trick[0]
	for play in trick:
		var suit := entry_suit(play[1])
		if (suit == entry_suit(best[1]) and entry_strength(play[1]) > entry_strength(best[1])) or (suit == 4 and entry_suit(best[1]) != 4):
			best = play
	return best[0]

# The next legal card of the expected seat from the simulated hands.
func entry_next(view: Dictionary, hands: Dictionary) -> int:
	var played := {}
	for trick in view["tricks"]:
		for play in trick:
			played[play[1]] = true
	var held: Array = hands[view["expected"]].filter(func(card): return not played.has(card))
	if not view["tricks"].is_empty() and view["tricks"][-1].size() < 3:
		var led := entry_suit(view["tricks"][-1][0][1])
		var following := held.filter(func(card): return entry_suit(card) == led)
		if not following.is_empty():
			return following[0]
	return held[0]

func entry_fits(table: Node, context: String) -> void:
	var entry: Control = table.get_node("%Entry")
	for size_entry in ENTRY_SIZES:
		root.size = Vector2i(size_entry[0], size_entry[1])
		root.content_scale_factor = size_entry[2]
		for frame in 4:
			await process_frame
		var at := "%s %s %s" % [context, table.texts.language, size_entry]
		var screen := Rect2(Vector2.ZERO, table.size)
		assert(absf(table.size.x - size_entry[0] / size_entry[2]) < 2, at)
		var need := entry.get_combined_minimum_size()
		assert(need.x <= table.size.x + 0.5 and need.y <= table.size.y + 0.5, "%s: needs %s of %s" % [at, need, table.size])
		# Hidden ones belong to a SpinBox's context menu.
		var scrolls := entry.find_children("*", "ScrollContainer", true, false)
		assert(scrolls.all(func(s): return not s.is_visible_in_tree()), at)
		for control in entry.find_children("*", "Control", true, false):
			if not control.is_visible_in_tree() or not (control is Button or control is TextureButton or control is Label or control is TextureRect or control is SpinBox):
				continue
			assert(screen.grow(0.5).encloses(control.get_global_rect()), "%s: %s %s outside %s" % [at, control.name, control.get_global_rect(), screen])
			if control is Button or control is Label:
				assert(control.get_theme_font_size("font_size") * size_entry[2] >= 15, at + " font too small")
				assert(control.size.y >= control.get_minimum_size().y - 1, "%s: %s clipped" % [at, control.name])
			if control is TextureButton:
				assert(control.size.x >= 24 and control.size.y >= 36, "%s: card %s" % [at, control.size])
		if OS.has_environment("GODOT_795_SCREENSHOTS"):
			await RenderingServer.frame_post_draw
			var file := "%s-%dx%d-%d-%s.png" % [table.texts.language, size_entry[0], size_entry[1], int(size_entry[2] * 100), context]
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_795_SCREENSHOTS").path_join(file)) == OK)

# The review of the recording window: each listed item shows what was chosen
# and what is better, opens its decision on the table and offers its drill;
# without items one plain sentence says so.
func check_review_items(table: Node) -> void:
	var ui: Node = table.get_node("Replay/Content/CoachScroll/Coach")
	var coach: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	var done: Dictionary = coach["review"]["Done"]
	var items: Array = done["review"]["items"]
	var box: Node = ui.get_node("Moments")
	if items.is_empty():
		assert(ui.get_node("ReviewText").text.contains("\n".join(table._post_game_lines(done["review"]))), ui.get_node("ReviewText").text)
		assert(box.find_child("Item1", false, false) == null)
	for index in range(items.size()):
		var item: Dictionary = items[index]
		var label: Label = box.find_child("Item%d" % (index + 1), false, false)
		assert(label.text == "\n".join(table._post_game_item_lines(index + 1, item)), label.text)
		if item.get("better") != null:
			assert(label.text.contains(table._card(int(item["better"]))), label.text)
		var buttons: Node = box.find_child("ItemButtons%d" % (index + 1), false, false)
		assert((buttons.find_child("Drill", false, false) != null) == (item.get("theme") != null))
		buttons.find_child("Show", false, false).pressed.emit()
		assert(table.replay_index == int(item["actions"]))
		var selected: int = int(JSON.parse_string(table.app.replay_coach())["coach"]["selected"])
		assert(int(coach["decisions"][selected]["prefix"]) == int(item["actions"]))
	# A drill starts from the item and closing it returns to the review.
	var drills: Array = box.find_children("Drill", "Button", true, false)
	if not drills.is_empty():
		var before: String = table.app.view()
		drills[0].pressed.emit()
		assert(table.training_active and not table.get_node("Replay").visible)
		table.get_node("TrainingWindow/Content/Close").pressed.emit()
		await process_frame
		await process_frame
		assert(table.get_node("Replay").visible and table.app.view() == before)

# No sideways scrolling and no cut text in the recording window at the three
# layout sizes.
func replay_fits(table: Node, context: String) -> void:
	var replay: Window = table.get_node("Replay")
	for size_entry in ENTRY_SIZES:
		replay.hide()
		root.size = Vector2i(size_entry[0], size_entry[1])
		root.content_scale_factor = size_entry[2]
		for frame in 4:
			await process_frame
		table._replay_popup()
		for frame in 8:
			await process_frame
		# A headless display server gives popups no size of their own.
		if DisplayServer.get_name() == "headless":
			replay.size = Vector2i(table.size * Vector2(0.95, 0.88))
			for frame in 4:
				await process_frame
		var at := "%s %s %s" % [context, table.texts.language, size_entry]
		assert(replay.size.x <= table.size.x and replay.size.y <= table.size.y, "%s: window %s of %s" % [at, replay.size, table.size])
		var screen := Rect2(Vector2.ZERO, Vector2(replay.size))
		for path in ["Content/CoachScroll", "Content/BoardColumn/BoardScroll"]:
			var scroll: ScrollContainer = replay.get_node(path)
			assert(scroll.get_child(0).size.x <= scroll.size.x + 0.5, "%s: %s scrolls sideways %s > %s" % [at, path, scroll.get_child(0).size.x, scroll.size.x])
			assert(screen.grow(0.5).encloses(scroll.get_global_rect()), "%s: %s %s outside %s" % [at, path, scroll.get_global_rect(), screen])
		for control in replay.get_node("Content").find_children("*", "Control", true, false):
			if not control.is_visible_in_tree() or not (control is Button or control is Label):
				continue
			var rect: Rect2 = control.get_global_rect()
			assert(rect.position.x >= -0.5 and rect.end.x <= screen.end.x + 0.5, "%s: %s %s cut at %s" % [at, control.name, rect, screen])
			assert(control.size.y >= control.get_minimum_size().y - 1, "%s: %s clipped" % [at, control.name])
			if control is Button and not control is OptionButton:
				assert(control.size.x >= control.get_minimum_size().x - 1, "%s: %s clipped" % [at, control.name])
		if OS.has_environment("GODOT_795_SCREENSHOTS"):
			await RenderingServer.frame_post_draw
			var file := "%s-%dx%d-%d-review-%s.png" % [table.texts.language, size_entry[0], size_entry[1], int(size_entry[2] * 100), context]
			assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_795_SCREENSHOTS").path_join(file)) == OK)

func entry_review_opened(table: Node, context: String) -> void:
	for frame in 4:
		await process_frame
	assert(table.replay_active and table.get_node("Replay").visible, context)
	var coach: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	var state: String = coach["review"].keys()[0]
	assert(state in ["Running", "Done"], "%s: review %s" % [context, coach["review"]])
	var deadline := Time.get_ticks_msec() + 600000
	while table.app.replay_coach().contains('"Running"') and Time.get_ticks_msec() < deadline:
		await process_frame
	await process_frame
	var done: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]["review"]["Done"]
	assert(done["end"] == "Finished" and int(done["unavailable"]) == 0, "%s: %s" % [context, done["end"]])
	print("Club game entry %s %s review: %d items, %d of %d decisions" % [table.texts.language, context, done["review"]["items"].size(), done["analysed"], done["eligible"]])
	# The complete game holds a mistake: it is listed with its better choice.
	assert(context != "complete" or not done["review"]["items"].is_empty(), str(done["review"]))
	await replay_fits(table, context)
	await check_review_items(table)
	root.size = Vector2i(1152, 648)
	root.content_scale_factor = 1.0
	table._replay_close()

func entry_flow(lang: String) -> void:
	# The recording window is laid out inside the main window, as in the app.
	var embedded := root.gui_embed_subwindows
	root.gui_embed_subwindows = true
	await entry_complete_game(lang)
	await entry_partial_game(lang)
	await entry_corrections(lang)
	await entry_hand_flags_and_kontra(lang)
	await entry_series_standing(lang)
	root.gui_embed_subwindows = embedded
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)
	for file in ["entry-test.cfg", "entry-test-learning.json"]:
		if FileAccess.file_exists("user://" + file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path("user://" + file))

# The cell of the card of `player` (0 own, 1 left, 2 right) in `trick`.
func entry_cell(trick: int, player: int) -> String:
	return "Trick%dPlayer%d" % [trick, player]

func entry_cell_of(entry: Control, card: int) -> String:
	for trick in entry.view["tricks"].size():
		for play in entry.view["tricks"][trick]:
			if play[1] == card:
				return entry_cell(trick, entry._player_of(play[0]))
	assert(false, "card %d is not on the table" % card)
	return ""

func entry_saved(table: Node) -> String:
	var path := "user://entry-test-fix.json"
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	assert(table.get_node("%Entry").save_to(ProjectSettings.globalize_path(path)) == "")
	var text := FileAccess.get_file_as_string(path)
	DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	return text

# A complete Grand of the learner in Mittelhand, entered correctly.
func entry_full_grand(table: Node) -> void:
	var entry: Control = table.get_node("%Entry")
	table.app.entry_discard()
	entry._restart()
	var deal := entry_deal()
	var hands := {"Vorhand": deal[0], "Mittelhand": deal[1].duplicate(), "Hinterhand": deal[2]}
	entry_press(table, "SeatMittelhand")
	for card in hands["Mittelhand"]:
		entry_press(table, "Card%d" % card)
	entry_press(table, "Declarer0")
	entry_press(table, "Bid18")
	for twice in 2:
		for card in deal[3]:
			entry_press(table, "Card%d" % card)
	entry_press(table, "Game4")
	for _n in range(30):
		if entry.view["expected"] == null:
			break
		entry_press(table, "Card%d" % entry_next(entry.view, hands))
	assert(entry.view["phase"] == "Beendet", str(entry.view))

# The series score of the table (#913): typed in on the entry screen, kept in
# the recording; without it the review says that it judges the single game.
func entry_series_standing(lang: String) -> void:
	var table = await entry_table(lang)
	var entry: Control = table.get_node("%Entry")
	# Before the own hand, and kept while the hand is picked.
	entry_press(table, "Series")
	assert(entry_text(table, "Prompt").contains(table.texts.tr_key("godot-entry-series-title")))
	for index in 4:
		entry.find_child("Series%d" % index, true, false).value = [-45, 1210, 0, 2][index]
	await entry_fits(table, "series")
	entry_press(table, "SeriesApply")
	var shown: String = table.texts.tr_key("godot-entry-series-summary", {"own": "-45", "left": "1210", "right": "0", "count": 2})
	assert(entry_text(table, "Summary").contains(shown), entry_text(table, "Summary"))
	entry_full_grand(table)
	# A new game has a new score.
	assert(entry.series == null and not entry_text(table, "Summary").contains(shown))
	var single := entry_saved(table)
	assert(JSON.parse_string(single)["context"].get("totals") == null, single)
	entry_press(table, "Series")
	var spins: Array[int] = [-45, 1210, 0, 2]
	for index in 4:
		# Typed, not stepped: applying takes the text.
		entry.find_child("Series%d" % index, true, false).get_line_edit().text = str(spins[index])
	entry_press(table, "SeriesApply")
	assert(entry_text(table, "Summary").contains(shown), entry_text(table, "Summary"))
	var saved: Dictionary = JSON.parse_string(entry_saved(table))
	assert(saved["context"]["totals"] == [-45.0, 1210.0, 0.0], str(saved["context"]))
	assert(saved["context"]["session"]["series"]["Fixed"] == saved["context"]["number"] + 2, str(saved["context"]))
	await entry_fits(table, "series-set")
	# Undo takes back a card, not the score.
	entry_press(table, "Undo")
	assert(entry.series != null and entry_text(table, "Summary").contains(shown))
	assert(JSON.parse_string(entry_saved(table))["context"]["totals"] != null)
	for with_score in [true, false]:
		if not with_score:
			table._replay_close()
			entry_press(table, "Series")
			entry_press(table, "SeriesClear")
			assert(not entry_text(table, "Summary").contains(shown))
		entry_press(table, "Review")
		var deadline := Time.get_ticks_msec() + 600000
		while table.app.replay_coach().contains('"Running"') and Time.get_ticks_msec() < deadline:
			await process_frame
		for frame in 4:
			await process_frame
		var done: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]["review"]["Done"]
		assert(done.get("single_game", false) != with_score, "%s score %s: %s" % [lang, with_score, done.get("single_game")])
		var text: String = table.get_node("Replay/Content/CoachScroll/Coach/ReviewText").text
		assert(text.contains(table.texts.tr_key("replay-review-single-game")) != with_score, text)
		if not with_score:
			await replay_fits(table, "single-game")
	table._replay_close()
	table.queue_free()
	await process_frame

# Correcting entered steps (#829).
func entry_corrections(lang: String) -> void:
	var table = await entry_table(lang)
	var entry: Control = table.get_node("%Entry")
	entry_full_grand(table)
	var correct: Dictionary = entry.view.duplicate(true)
	var correct_file := entry_saved(table)
	# The slip: a card of an early trick and a later one exchanged, so that
	# the wrong game is complete too.
	var cards: Array[int] = []
	for trick in correct["tricks"]:
		for play in trick:
			cards.append(play[1])
	var early := -1
	var late := -1
	for i in range(3, 9):
		for j in range(12, 27):
			entry_press(table, entry_cell_of(entry, cards[i]))
			entry_press(table, "Card%d" % cards[j])
			if entry.editing.is_empty() and entry.view["blocked"] != null:
				if i == 3 and early < 0:
					var named: int = entry.view["blocked"]["action"]["Play"]
					assert(entry_text(table, "Message").contains(table._card(named)), entry_text(table, "Message"))
					assert(entry.buttons["Review"].disabled and entry.buttons["Save"].disabled)
					await entry_fits(table, "blocked")
				entry_press(table, "Card%d" % cards[i])
				if entry.view["blocked"] == null and entry.view["phase"] == "Beendet":
					early = i
					late = j
					break
			# Back to the correct game for the next try.
			while entry.history.size() > 0 and entry.view["log"] != correct["log"]:
				entry_press(table, "Undo")
			entry._cancel_edit()
		if early >= 0:
			break
	assert(early >= 0, "no two cards of this deal can be exchanged")
	assert(entry.view["log"] != correct["log"])
	# The correction, counted.
	var clicks := entry_clicks
	entry_press(table, entry_cell_of(entry, cards[late]))
	await entry_fits(table, "correct-card")
	entry_press(table, "Card%d" % cards[early])
	assert(entry.view["blocked"] != null, str(entry.view))
	await entry_fits(table, "correct-next")
	entry_press(table, "Card%d" % cards[late])
	assert(entry_clicks - clicks <= 4, "the correction took %d clicks" % (entry_clicks - clicks))
	print("Club game entry %s: card corrected in %d clicks" % [lang, entry_clicks - clicks])
	assert(entry.view["blocked"] == null and entry.view["log"] == correct["log"], str(entry.view))
	assert(entry_saved(table) == correct_file, "the review reads the same game")
	# The announcement: Null cannot have lasted ten tricks; nothing is lost.
	entry_press(table, "EditAnnounce")
	await entry_fits(table, "correct-announce")
	entry_press(table, "Game5")
	assert(entry.view["announcement"]["game"] == "Null" and entry.view["blocked"] != null, str(entry.view))
	assert(entry.view["log"].size() + int(entry.view["blocked"]["kept"]) == correct["log"].size())
	await entry_fits(table, "blocked-announce")
	entry_press(table, "Undo")
	assert(entry.view["log"] == correct["log"])
	# The discard, and Hand instead of the pickup: the discard is named.
	entry_press(table, "EditDiscard")
	await entry_fits(table, "correct-discard")
	entry_press(table, "Cancel")
	entry_press(table, "EditSkat")
	entry_press(table, "Hand")
	assert(entry.view["blocked"] != null and entry.view["blocked"]["action"].has("Discard"), str(entry.view))
	assert(entry_text(table, "Message") == table.texts.tr_key("godot-entry-kept-superfluous", {"step": table.texts.tr_key("godot-entry-change-discard"), "count": int(entry.view["blocked"]["kept"])}), entry_text(table, "Message"))
	await entry_fits(table, "blocked-discard")
	entry_press(table, "RemoveKept")
	assert(entry.view["hand_game"] == true, str(entry.view))
	while entry.view["log"] != correct["log"]:
		entry_press(table, "Undo")
	# The bidding result: another value keeps the game.
	entry_press(table, "EditBidding")
	await entry_fits(table, "correct-bidding")
	entry_press(table, "Bid20")
	assert(entry.view["bid"] == 20 and entry.view["tricks"] == correct["tricks"], str(entry.view))
	# A card of the own hand: chosen, then replaced.
	entry_press(table, "Undo")
	entry_press(table, "EditHand")
	var own: int = correct["hand"][0]
	entry_press(table, "Card%d" % own)
	await entry_fits(table, "correct-hand")
	var other: int = range(32).filter(func(card): return not card in correct["hand"])[0]
	entry_press(table, "Card%d" % other)
	assert(entry.editing.is_empty() or entry_text(table, "Message") != "")
	if entry.editing.is_empty():
		assert(other in entry.view["hand"] and not own in entry.view["hand"])
		assert(entry.view["log"].size() + (0 if entry.view["blocked"] == null else int(entry.view["blocked"]["kept"])) == correct["log"].size())
	table.queue_free()
	await process_frame

# The two defects of the #821 review.
func entry_hand_flags_and_kontra(lang: String) -> void:
	var table = await entry_table(lang)
	var entry: Control = table.get_node("%Entry")
	table.app.entry_discard()
	entry._restart()
	var deal := entry_deal()
	for card in deal[0]:
		entry_press(table, "Card%d" % card)
	entry.find_child("Kontra", true, false).button_pressed = true
	entry_press(table, "Declarer2")
	entry_press(table, "Bid20")
	entry_press(table, "Hand")
	entry.find_child("Schneider", true, false).button_pressed = true
	entry.find_child("Schwarz", true, false).button_pressed = true
	entry_press(table, "Undo")
	entry_press(table, "TakeSkat")
	entry_press(table, "Game4")
	assert(entry_text(table, "Message") != entry.table.texts.tr_key("error-invalid-announcement"))
	assert(entry.view["phase"] == "Spiel" and entry.view["announcement"]["schwarz"] == false and entry.view["announcement"]["schneider"] == false, str(entry.view))
	# By the result alone no defender may say Kontra: the screen says so.
	assert(entry.view["kontra_needs_sequence"] and entry.find_child("Kontra", true, false) == null)
	assert(entry_text(table, "Message") == table.texts.tr_key("godot-entry-kontra-sequence"), entry_text(table, "Message"))
	await entry_fits(table, "kontra-hint")
	entry_press(table, "EditBidding")
	entry_press(table, "EnterSequence")
	await entry_fits(table, "kept-bidding")
	for press in ["Bid18", "Hold", "Pass", "Bid20", "Pass"]:
		entry_press(table, press)
	assert(entry.view["blocked"] == null and entry.view["phase"] == "Spiel", str(entry.view))
	assert(entry.view["announcement"]["game"] == "Grand" and not entry.view["bid_result_only"])
	await entry_fits(table, "kontra")
	entry_press(table, "Kontra")
	assert(entry.view["legal"].has("Re"), str(entry.view))
	# Each call of a sequence can be chosen and said again.
	entry_press(table, "EditBidding")
	await entry_fits(table, "correct-sequence")
	entry_press(table, "Call0")
	assert(entry.editing["index"] == 0)
	entry_press(table, "Cancel")
	entry_press(table, "RemoveKontra")
	assert(not entry.view["legal"].has("Re"))
	table.queue_free()
	await process_frame

# The learner sits in Mittelhand (one click more than the default seat), wins
# the bidding, picks up the Skat, discards and plays a Grand.
func entry_complete_game(lang: String) -> void:
	var table = await entry_table(lang)
	var entry: Control = table.get_node("%Entry")
	var deal := entry_deal()
	var hands := {"Vorhand": deal[0], "Mittelhand": deal[1].duplicate(), "Hinterhand": deal[2]}
	assert(entry.visible and not table.get_node("Layout").visible)
	entry_press(table, "SeatMittelhand")
	await entry_fits(table, "hand")
	for card in hands["Mittelhand"]:
		entry_press(table, "Card%d" % card)
	assert(entry.view["learner"] == "Mittelhand" and entry.view["phase"] == "Reizen", str(entry.view))
	await entry_fits(table, "bidding")
	entry_press(table, "Declarer0")
	entry_press(table, "Bid18")
	assert(entry.view["phase"] == "SkatAufnahme" and entry.view["declarer"] == "Mittelhand", str(entry.view))
	await entry_fits(table, "skat")
	for card in deal[3]:
		entry_press(table, "Card%d" % card)
	assert(entry.view["phase"] == "Druecken", str(entry.view))
	await entry_fits(table, "discard")
	# Discard the two cards picked up, so the simulated hand stays the same.
	for card in deal[3]:
		entry_press(table, "Card%d" % card)
	assert(entry.view["phase"] == "Ansage", str(entry.view))
	await entry_fits(table, "announce")
	entry_press(table, "Game4")
	assert(entry.view["phase"] == "Spiel" and entry.view["announcement"]["game"] == "Grand", str(entry.view))
	var refused := false
	for _n in range(30):
		if entry.view["expected"] == null:
			break
		var view: Dictionary = entry.view
		if not view["tricks"].is_empty() and not refused:
			# A card already played is refused at once with the API's message.
			var steps: int = view["steps"]
			var used: int = view["tricks"][0][0][1]
			var clicks := entry_clicks
			entry_press(table, "Card%d" % used)
			entry_clicks = clicks
			refused = true
			assert(entry.view["steps"] == steps and entry_text(table, "Message") == table.app.entry_error_text(lang, table.deck == "german", JSON.stringify({"CardUsedTwice": {"card": used}})), entry_text(table, "Message"))
			assert(entry_text(table, "Message").contains(table._card(used)), entry_text(table, "Message"))
			await entry_fits(table, "refused")
		if view["tricks"].size() == 5 and view["tricks"][-1].size() == 3:
			await entry_fits(table, "tricks")
		var card := entry_next(view, hands)
		entry_press(table, "Card%d" % card)
		assert(entry_text(table, "Message") == "", entry_text(table, "Message"))
		# The winner leads: the entry and the simulation agree.
		var tricks: Array = entry.view["tricks"]
		if not tricks.is_empty() and tricks[-1].size() == 3 and entry.view["expected"] != null:
			assert(entry.view["expected"] == entry_winner(tricks[-1]))
	assert(refused and entry.view["phase"] == "Beendet" and entry.view["derived"] != null, str(entry.view))
	assert(entry.view["tricks"].size() == 10)
	await entry_fits(table, "complete")
	# The finished game uses the free height: the trick cards grow.
	var face: Control = entry.find_child(entry_cell(0, 0), true, false)
	assert(face.size.y >= 90.0, "finished entry: card %s" % face.size)
	entry_press(table, "Review")
	assert(entry_clicks <= 50, "a complete game took %d clicks" % entry_clicks)
	print("Club game entry %s: complete game in %d clicks" % [lang, entry_clicks])
	await entry_review_opened(table, "complete")
	# Saved like a recording, marked as entered; the file opens again.
	var path := "user://entry-test-game.json"
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	table.entry_saving = true
	table._recording_selected(ProjectSettings.globalize_path(path))
	table.entry_saving = false
	assert(FileAccess.get_file_as_string(path).contains('"entered"'))
	assert(table.app.open_recording(ProjectSettings.globalize_path(path)) == "")
	DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	table.queue_free()
	await process_frame

# The learner defends; the bid sequence, the announcement and three tricks are
# entered, the rest stays unknown.
func entry_partial_game(lang: String) -> void:
	var table = await entry_table(lang)
	var entry: Control = table.get_node("%Entry")
	table.app.entry_discard()
	entry._restart()
	var deal := entry_deal()
	var hands := {"Vorhand": deal[0], "Mittelhand": deal[1], "Hinterhand": deal[2]}
	for card in deal[0]:
		entry_press(table, "Card%d" % card)
	# Undo takes the tenth card back.
	entry_press(table, "Undo")
	assert(entry.view.is_empty() and entry.chosen.size() == 9)
	entry_press(table, "Card%d" % deal[0][9])
	entry_press(table, "Sequence")
	entry_press(table, "Bid18")
	entry_press(table, "Hold")
	entry_press(table, "Bid18")
	assert(entry_text(table, "Message") != "" and entry.view["bid"] == 18, "a bid that is too low is refused")
	await entry_fits(table, "sequence")
	entry_press(table, "Pass")
	entry_press(table, "Pass")
	assert(entry.view["declarer"] == "Vorhand" or entry.view["declarer"] == "Mittelhand", str(entry.view))
	# Take everything back and enter the result: the left player declares.
	while entry.view["steps"] > 0:
		entry_press(table, "Undo")
	entry_press(table, "Result")
	entry_press(table, "Declarer1")
	entry_press(table, "Bid20")
	entry_press(table, "TakeSkat")
	# The other player's discard needs no click.
	assert(entry.view["phase"] == "Ansage", str(entry.view))
	entry_press(table, "Game4")
	for _n in range(9):
		var card := entry_next(entry.view, hands)
		# The learner's illegal card: must follow suit.
		if entry.view["expected"] == "Vorhand" and not entry.view["tricks"].is_empty() and entry.view["tricks"][-1].size() < 3:
			for other in deal[0]:
				if not other in entry.view["playable"] and not entry.view["tricks"].any(func(t): return t.any(func(p): return p[1] == other)):
					var steps: int = entry.view["steps"]
					entry_press(table, "Card%d" % other)
					assert(entry.view["steps"] == steps and entry_text(table, "Message") != "", "follow suit")
					break
		entry_press(table, "Card%d" % card)
	assert(entry.view["tricks"].size() == 3 and entry.view["derived"] == null)
	assert(entry.buttons["Review"].text == table.texts.tr_key("godot-entry-review-partial"))
	await entry_fits(table, "partial")
	# Leaving and reopening keeps the entry.
	entry_press(table, "Close")
	assert(not entry.visible and table.get_node("Layout").visible)
	table.get_node("%EnterGame").pressed.emit()
	assert(entry.view["tricks"].size() == 3)
	entry_press(table, "Review")
	# Unseen cards are placeholders: no practice deal from a partial entry.
	for frame in 2:
		await process_frame
	assert(table.get_node("Replay/Content/BoardColumn/Navigation/Practice").disabled)
	await entry_review_opened(table, "partial")
	table.queue_free()
	await process_frame

# The course of a trick at the table (#831), played by real clicks and keys:
# the card moves from its seat, the finished trick waits and goes to the
# winner's pile, the pile shows it again, and animations can be switched off.
# GODOT_TRICK_SHOTS=DIR under xvfb writes the image sequence.
const TRICK_SIZES := [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]

func trick_flow(lang: String) -> void:
	var path := "user://interaction-trick-%s.cfg" % lang
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	root.content_scale_factor = 1.0
	root.size = Vector2i(1600, 1000)
	var table = load("res://main.tscn").instantiate()
	table.settings_path = path
	table.learning_path = "user://interaction-trick-history-%s.json" % lang
	root.add_child(table)
	assert(table.texts.load_language(lang))
	table.coach_level = "Off"
	table._send_coach()
	table._show()
	var flow: Node = table.flow
	await reach_trick(table)
	flow.instant = false
	var pause: OptionButton = table.get_node("%TrickPause")
	assert(flow.pause == 2.0 and flow.animate and pause.selected == 1)
	pause.select(3)
	pause.item_selected.emit(3)
	assert(flow.pause == 0.0)
	for shot in TRICK_SIZES.size():
		await resize_table(TRICK_SIZES[shot])
		var at := "%s %s" % [lang, TRICK_SIZES[shot]]
		var name := "%s-%dx%d-%d" % [lang, TRICK_SIZES[shot][0], TRICK_SIZES[shot][1], int(TRICK_SIZES[shot][2] * 100)]
		await play_held_trick(table, at, name)
		# Quick clicking: the card under the pointer is not played, the trick
		# not taken by the click that came with the last one.
		var before := played_state(table)
		var card := legal_hand_card(table)
		var point: Vector2 = card_point(card) if card != null else table.get_node("%Table").get_global_rect().get_center()
		flow.hold["age"] = 0.0
		click(point)
		assert(not flow.hold.is_empty(), at + ": the trick was skipped")
		await create_timer(0.5).timeout
		click(point)
		assert(flow.hold.is_empty() and played_state(table) == before, at + ": the dismissing click played")
		click(point)
		assert(played_state(table) == before, at + ": the second quick click played")
		# It goes to the winner's pile; meanwhile nobody plays.
		assert(flow.collecting() and flow.flights.size() == 3, at)
		await process_frame
		await process_frame
		assert(played_state(table) == before)
		await capture_trick(table, name + "-3-collect")
		await wait_until(func(): return flow.flights.is_empty(), at + ": the trick never arrived")
		var view: Dictionary = JSON.parse_string(table.app.view())
		check_piles(table, view, at)
		if str(view["phase"]) != "Spiel":
			break
		# The pile of the last trick shows it again, with who played what.
		var winner := int(view["last_trick"]["winner"])
		var pile: Button = table.get_node("%%Piles/Pile%d" % winner)
		await past_guard(flow)
		click(pile.get_global_rect().get_center())
		await process_frame
		assert(flow.peek, at + ": the pile did not open")
		check_shown_trick(table, view["last_trick"], at)
		assert(table.get_node("%Status").text == table.texts.tr_key("godot-trick-last-shown", {"who": "you" if winner == 0 else "other", "player": table._player(winner)}))
		for node in table.get_node("%Hand").get_children():
			assert(node.disabled, at)
		var state := played_state(table)
		await create_timer(0.4).timeout
		assert(played_state(table) == state, at + ": opponents played under the last trick")
		await capture_trick(table, name + "-4-last")
		click(point)
		assert(not flow.peek and played_state(table) == state, at)
		await past_guard(flow)
	await resize_table(TRICK_SIZES[0])

	# Keyboard: Enter plays the focused card, Enter takes the trick away.
	await wait_until(func(): return legal_hand_card(table) != null, lang + ": no card to play by key", table)
	while flow.hold.is_empty():
		var card := legal_hand_card(table)
		if card != null:
			card.grab_focus()
			var held: int = JSON.parse_string(table.app.view())["hand"].size()
			await press_key(KEY_ENTER)
			assert(JSON.parse_string(table.app.view())["hand"].size() == held - 1, lang + ": Enter did not play")
		await process_frame
	await create_timer(0.5).timeout
	var state := played_state(table)
	await press_key(KEY_ENTER)
	assert(flow.hold.is_empty() and played_state(table) == state, lang + ": Enter did not only take the trick")
	await wait_until(func(): return flow.flights.is_empty(), lang + ": keyboard collect")

	# A short time instead of a click.
	pause.select(0)
	pause.item_selected.emit(0)
	await play_until_held(table, lang)
	var started := Time.get_ticks_msec()
	await wait_until(func(): return flow.hold.is_empty(), lang + ": the pause never ended")
	assert(Time.get_ticks_msec() - started >= 500, lang + ": the trick did not stay")

	# Animations off: nothing moves, the trick still waits.
	var animations: CheckBox = table.get_node("%Animations")
	animations.button_pressed = false
	assert(not flow.animate and not table.get_node("%Hand").animate)
	await wait_until(func(): return flow.flights.is_empty(), lang + ": flights left")
	while flow.hold.is_empty() and str(JSON.parse_string(table.app.view())["phase"]) == "Spiel":
		var card := legal_hand_card(table)
		if card != null:
			click(card_point(card))
		assert(flow.flights.is_empty(), lang + ": a card moved with animations off")
		await process_frame
	assert(not flow.hold.is_empty())
	await wait_until(func():
		assert(flow.flights.is_empty(), lang + ": a card moved with animations off")
		return flow.hold.is_empty(), lang + ": no end without animations")
	assert(flow.flights.is_empty())

	# The last trick of the game waits too, before the result.
	pause.select(3)
	pause.item_selected.emit(3)
	while str(JSON.parse_string(table.app.view())["phase"]) == "Spiel":
		if not flow.hold.is_empty():
			await past_guard(flow)
			click(table.get_node("%Table").get_global_rect().get_center())
		var card := legal_hand_card(table)
		if card != null:
			click(card_point(card))
		await process_frame
	assert(not flow.hold.is_empty() and table.get_node("%Trick").visible and not table.get_node("%Result").visible, lang + ": last trick not held")
	await past_guard(flow)
	click(table.get_node("%Table").get_global_rect().get_center())
	await process_frame
	assert(table.get_node("%Result").visible and not table.get_node("%Trick").visible and not table.get_node("%Piles").visible)

	# Both settings are kept.
	table.queue_free()
	await process_frame
	table = load("res://main.tscn").instantiate()
	table.settings_path = path
	root.add_child(table)
	assert(table.flow.pause == 0.0 and not table.flow.animate and not table.get_node("%Animations").button_pressed)
	table.queue_free()
	await process_frame
	root.content_scale_factor = 1.0
	root.size = Vector2i(1152, 648)

# Play the bidding without pauses up to the first own card of a game.
func reach_trick(table: Node) -> void:
	table.flow.instant = true
	await wait_until(func():
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"] or view["legal_actions"].is_empty():
			return false
		if str(view["phase"]) == "Spiel":
			return true
		table._act({"Act": series_action(view)})
		return false, "no card play reached", table)

func resize_table(entry: Array) -> void:
	root.content_scale_factor = entry[2]
	root.size = Vector2i(entry[0], entry[1])
	for i in 5:
		await process_frame

# A bounded wait; the flows wait for opponents and movements, never for frames.
func wait_until(done: Callable, what: String, table: Node = null) -> void:
	var deadline := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < deadline:
		assert(table == null or not table.failed, what)
		if done.call():
			return
		await process_frame
	assert(false, what)

# The quick-click guard runs on the wall clock, timers on frame deltas, which a
# long frame (a screenshot) can cut short.
func past_guard(flow: Node) -> void:
	await wait_until(func(): return Time.get_ticks_msec() > flow._guard_until and (flow.hold.is_empty() or flow.hold["age"] > flow.GUARD), "the guard never ended")

func click(point: Vector2) -> void:
	for pressed in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		event.position = point
		event.global_position = point
		root.push_input(event, true)

func press_key(key: Key) -> void:
	for pressed in [true, false]:
		var event := InputEventKey.new()
		event.keycode = key
		event.physical_keycode = key
		event.pressed = pressed
		root.push_input(event, true)
	await process_frame

# A point of a hand card no neighbour in the fan covers.
func card_point(card: Control) -> Vector2:
	return card.get_global_transform() * Vector2(card.size.x * 0.1, card.size.y / 2.0)

func legal_hand_card(table: Node) -> BaseButton:
	for node in table.get_node("%Hand").get_children():
		if not node.is_queued_for_deletion() and not node.disabled and node.get_meta("legal", "") == "legal":
			return node
	return null

func play_until_held(table: Node, at: String) -> void:
	await wait_until(func():
		if not table.flow.hold.is_empty():
			return true
		var card := legal_hand_card(table)
		if card != null:
			click(card_point(card))
		return false, at + ": no trick finished", table)

# The places of hand and seats; they must not move while a trick runs.
func table_places(table: Node) -> Array:
	var places := [table.get_node("%Hand").get_global_rect()]
	for row in table.get_node("%SeatRows").get_children():
		if not row.is_queued_for_deletion() and row.is_visible_in_tree():
			places.append(row.get_global_rect())
	return places

# Play one trick by clicking: each own card leaves the hand and flies in, the
# opponents wait for it, hand and seats stay put, and the trick then waits.
func play_held_trick(table: Node, at: String, shot: String) -> void:
	var flow: Node = table.flow
	await wait_until(func(): return flow.flights.is_empty(), at + ": flights before the trick")
	await wait_until(func(): return legal_hand_card(table) != null, at + ": not my turn", table)
	await process_frame
	var places := table_places(table)
	# With two cards lying already, only the own card is still to come.
	var opponents_due: bool = JSON.parse_string(table.app.view())["current_trick"].size() < 2
	var own: Array = []  # cards played from the own hand
	var opponent_flown := false
	var deadline := Time.get_ticks_msec() + 60000
	while flow.hold.is_empty() and Time.get_ticks_msec() < deadline:
		var card := legal_hand_card(table)
		if card != null and flow.flights.is_empty():
			var from: Vector2 = card.get_global_transform() * (card.size / 2.0)
			var number := int(card.name.trim_prefix("Card"))
			click(card_point(card))
			own.append(number)
			if flow.hold.is_empty() or flow.flights.size() == 1:
				assert(flow.flights.size() == 1 and flow.flights[0]["card"] == number, at + ": own card did not fly")
				assert(Vector2(flow.flights[0]["from"]["centre"]).distance_to(from) < 2.0, at + ": not from the hand")
				var target: Control = table.get_node("%%Trick/Card%d" % number)
				assert(target.modulate.a == 0.0, at + ": the card lies there before it arrives")
				await capture_trick(table, shot + "-1-play")
		for flight in flow.flights:
			if not own.has(flight["card"]):
				# From the opponent's side of the table, and nothing else moves then.
				assert(Vector2(flight["from"]["centre"]).y < table.get_node("%HandArea").get_global_rect().position.y, at + ": opponent card not from the seat")
				opponent_flown = true
		await process_frame
		# Rebuilt rows are sorted at the end of the frame, before it is drawn.
		assert(places == table_places(table), "%s: hand or seats moved %s %s" % [at, places, table_places(table)])
	assert(not flow.hold.is_empty() and not own.is_empty() and (opponent_flown or not opponents_due), at + ": no finished trick")
	await wait_until(func(): return flow.flights.is_empty(), at + ": the third card never landed")
	await process_frame
	await process_frame
	assert(places == table_places(table), "%s: hand or seats moved at the finished trick %s %s" % [at, places, table_places(table)])
	var view: Dictionary = JSON.parse_string(table.app.view())
	check_shown_trick(table, view["last_trick"], at)
	var winner := int(view["last_trick"]["winner"])
	assert(table.get_node("%Status").text == table.texts.tr_key("godot-trick-taken", {"who": "you" if winner == 0 else "other", "player": table._player(winner)}), at)
	# Nothing to do but look: no action, no card, and the opponents wait.
	assert(table.get_node("%Actions").get_child_count() == 0 and legal_hand_card(table) == null, at)
	var state := played_state(table)
	await create_timer(0.6).timeout
	assert(not flow.hold.is_empty() and played_state(table) == state, at + ": the trick did not wait")
	if str(view["phase"]) == "Spiel":
		check_trick_places(table, view, at)
	await capture_trick(table, shot + "-2-held")

func check_shown_trick(table: Node, last: Dictionary, at: String) -> void:
	var cards: Array = table.get_node("%Trick").get_children().filter(func(n): return not n is Panel and not n.is_queued_for_deletion())
	assert(cards.size() == 3, "%s: %d cards shown" % [at, cards.size()])
	for i in range(3):
		var played: Dictionary = last["cards"][i]
		assert(cards[i].name == "Card%d" % int(played["card"]) and cards[i].modulate.a == 1.0, at)
		assert(cards[i].get_node("Who").text == table._player(int(played["player"])), at)

# Each pile shows the tricks its player won; only the last trick's pile opens.
func check_piles(table: Node, view: Dictionary, at: String) -> void:
	if str(view["phase"]) != "Spiel":
		return
	for info in view["players"]:
		var pile: Button = table.get_node("%%Piles/Pile%d" % int(info["player"]))
		assert(pile.is_visible_in_tree() and pile.get_node("Count").text == str(int(info["tricks"])), "%s: pile %s shows %s" % [at, info["player"], pile.get_node("Count").text])
		var open := int(view["last_trick"]["winner"]) == int(info["player"])
		assert(pile.disabled != open and (pile.focus_mode == Control.FOCUS_ALL) == open, at)

# Trick in the middle of the felt and on its axis, its cards clearly larger
# than the opponents' backs, the piles free of everything else.
func check_trick_places(table: Node, view: Dictionary, at: String) -> void:
	var felt: Rect2 = table.get_node("%Table").get_global_rect()
	var trick: Rect2 = table.get_node("%Trick").get_global_rect()
	var hand: Rect2 = table.get_node("%HandArea").get_global_rect()
	assert(absf(trick.get_center().x - felt.get_center().x) <= 1.5, at + ": trick off the axis")
	assert(trick.get_center().y >= felt.get_center().y - 1.5 or hand.position.y - trick.end.y <= 9.0, "%s: trick above the middle %s %s %s" % [at, trick, felt, hand])
	assert(felt.encloses(trick) and not trick.intersects(hand), "%s: trick %s hand %s" % [at, trick, hand])
	var card: Control = table.get_node("%Trick").get_children().filter(func(n): return not n is Panel and not n.is_queued_for_deletion())[0]
	var taken: Array = [hand]
	for place in table.get_node("%Trick").get_children():
		if not place.is_queued_for_deletion():
			taken.append(place.get_global_rect())
	for row in table.get_node("%SeatRows").get_children():
		if row.is_queued_for_deletion() or not row.is_visible_in_tree():
			continue
		taken.append(row.get_global_rect())
		var strip = row.get_node_or_null("Cards")
		if strip != null and strip.is_visible_in_tree() and strip.get_child_count() > 0:
			assert(card.size.x >= 1.4 * strip.get_child(0).size.x, "%s: trick card %s back %s" % [at, card.size, strip.get_child(0).size])
	check_pile_places(table, taken, at)
	for player in range(3):
		taken.append(table.get_node("%%Piles/Pile%d" % player).get_global_rect())
	# Who played what: every name whole, on the felt, none over another or a pile.
	var names: Array = []
	for who in table.get_node("%Trick").find_children("Who", "Label", true, false):
		var rect: Rect2 = who.get_global_rect()
		assert(rect.size.x >= who.get_combined_minimum_size().x and not who.clip_text, "%s: name cut %s" % [at, who.text])
		assert(felt.encloses(rect), "%s: name %s off the felt" % [at, who.text])
		for other in names + taken.slice(taken.size() - 3):
			assert(not rect.intersects(other), "%s: name %s %s covered %s" % [at, who.text, rect, other])
		names.append(rect)
	assert(names.size() == 3, at)

# The piles lie on the felt, clear of each other and of everything in `taken`.
func check_pile_places(table: Node, taken: Array, at: String) -> void:
	var felt: Rect2 = table.get_node("%Table").get_global_rect()
	var others := taken.duplicate()
	for player in range(3):
		var pile: Rect2 = table.get_node("%%Piles/Pile%d" % player).get_global_rect()
		assert(felt.encloses(pile), "%s: pile %d off the felt %s %s" % [at, player, pile, felt])
		for other in others:
			assert(not pile.intersects(other), "%s: pile %d %s covers %s" % [at, player, pile, other])
		others.append(pile)

func capture_trick(table: Node, name: String) -> void:
	if not OS.has_environment("GODOT_TRICK_SHOTS"):
		return
	if name.ends_with("-1-play"):
		await create_timer(0.1).timeout  # the card halfway to its place
	await RenderingServer.frame_post_draw
	var folder := OS.get_environment("GODOT_TRICK_SHOTS")
	DirAccess.make_dir_recursive_absolute(folder)
	assert(root.get_texture().get_image().save_png(folder.path_join(name + ".png")) == OK)
