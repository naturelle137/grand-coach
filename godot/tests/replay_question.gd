# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# #576: a supported recorded decision offers its live question on request; the
# answer is shown only after the attempt and never reaches the history.

func _initialize() -> void:
	call_deferred("run")

func _buttons(table: Node) -> Dictionary:
	var found := {}
	for child in table.get_node("Replay/Content/CoachScroll/Coach/Question").get_children():
		found[child.name] = child
	return found

func _text(table: Node) -> String:
	var label = table.get_node("Replay/Content/CoachScroll/Coach/Question").find_child("QuestionText", false, false)
	return "" if label == null else label.text

func run() -> void:
	# The herz fixture as game 2 with the human in Hinterhand: its decisions
	# support the next-lead and the Abstich question.
	var source := ProjectSettings.globalize_path("res://../crates/skat-app/tests/fixtures/recordings/herz.json")
	# Text edit: a JSON round trip would turn the integers into floats.
	var recording := FileAccess.get_file_as_string(source).replace('"number": 1', '"number": 2').replace('"dealer": 2', '"dealer": 0')
	assert(recording.contains('"dealer": 0'))
	var path := ProjectSettings.globalize_path("user://replay-question.json")
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(recording)
	file.close()
	for lang in ["de", "en"]:
		OS.set_environment("GRAND_COACH_SERIES", "off")
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://replay-question-settings.cfg"
		table.learning_path = "user://replay-question-history.json"
		root.add_child(table)
		table.texts.load_language(lang)
		table.app.set_replay_budget(2, 200000)
		assert(table.app.open_recording(path) == "")
		var history_before: String = table.app.learning_summary()
		var decisions: Array = JSON.parse_string(table.app.replay_coach())["coach"]["decisions"]
		var offered := {}
		var unsupported := -1
		for i in range(decisions.size()):
			table.app.replay_select(i)
			var kind = JSON.parse_string(table.app.replay_coach())["coach"]["question_offer"]
			if kind == null:
				unsupported = i
			else:
				offered[kind] = i
		assert(unsupported >= 0 and offered.has("NextLead") and offered.has("Abstich"))
		# Unsupported decisions offer nothing.
		table.app.replay_select(unsupported)
		table._replay_coach_show()
		assert(_buttons(table).is_empty())
		assert(not table.app.replay_question_open())
		for kind in ["NextLead", "Abstich"]:
			table.app.replay_select(offered[kind])
			table._replay_coach_show()
			var buttons := _buttons(table)
			assert(buttons.size() == 1 and buttons.has("QuestionOpen"), str(buttons.keys()))
			assert(buttons["QuestionOpen"].text == table.texts.tr_key("godot-replay-question-offer"))
			buttons["QuestionOpen"].pressed.emit()
			buttons = _buttons(table)
			var text := _text(table)
			assert(text.contains(table.texts.tr_key("godot-replay-question-note")), text)
			assert(not text.contains(table.texts.tr_key("focus-boundary-note")), "no evidence before the attempt")
			assert(not text.contains(table.texts.tr_key("godot-focus-next-lead-note")), text)
			assert(buttons.has("QuestionHelp") and buttons.has("QuestionSkip") and buttons.has("QuestionClose"))
			buttons["QuestionClose"].pressed.emit()
			assert(_buttons(table).size() == 1 and _buttons(table).has("QuestionOpen"))
			_buttons(table)["QuestionOpen"].pressed.emit()
			buttons = _buttons(table)
			var answer = buttons["AnswerPossible"] if kind == "Abstich" else buttons["AnswerVorhand1"]
			answer.pressed.emit()
			text = _text(table)
			assert(text.contains(table.texts.tr_key("godot-replay-question-note")), text)
			assert(text.contains(table.texts.tr_key("godot-focus-next-lead-note" if kind == "NextLead" else "focus-boundary-note")) or text.contains(table.texts.tr_key("godot-abstich-absent-accounted")) or kind == "Abstich", text)
			assert(not _buttons(table).has("AnswerPossible") and not _buttons(table).has("QuestionHelp"))
			if OS.has_environment("GODOT_REPLAY_QUESTION_SCREENSHOTS") and kind == "Abstich":
				table.replay_index = int(decisions[offered[kind]]["prefix"])
				table._replay_show()
				root.size = Vector2i(1000, 1000)
				table.get_node("Replay").popup_centered(Vector2i(900, 900))
				await process_frame
				var scroll: ScrollContainer = table.get_node("Replay/Content/CoachScroll")
				scroll.scroll_vertical = int(table.get_node("Replay/Content/CoachScroll/Coach/Question").position.y) - 40
				await process_frame
				await RenderingServer.frame_post_draw
				assert(table.get_node("Replay").get_texture().get_image().save_png(OS.get_environment("GODOT_REPLAY_QUESTION_SCREENSHOTS").path_join(lang + ".png")) == OK)
		# Nothing was stored or counted.
		assert(table.app.learning_summary() == history_before)
		assert(table.app.learning_events() == 0)
		table.queue_free()
		await process_frame
	print("Replay question passed in German and English")
	quit()
