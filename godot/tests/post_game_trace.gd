# SPDX-License-Identifier: EUPL-1.2
# Wording of the post-game review and the debrief after a move over 20 seeded
# games (#812), through the table's own formatter. The views come from
# crates/skat-app/tests/post_game_words.rs.
extends "res://tests/test_case.gd"

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	var path := OS.get_environment("GRAND_COACH_POST_GAME_TRACE")
	assert(not path.is_empty() and FileAccess.file_exists(path), "missing 20-game trace")
	var records = JSON.parse_string(FileAccess.get_file_as_string(path))
	assert(records is Array and records.size() >= 20)
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://post-game-trace.cfg"
	root.add_child(table)
	var forbidden := RegEx.create_from_string("(?i)modell|stichprobe|model|sample|\\d[.,]\\d")
	var rank_line := RegEx.create_from_string("^\\d\\. ")
	var listed := 0
	var notes := 0
	# Hand and declaration decisions that name why the other choice is better.
	var reasoned := {"hand": 0, "declaration": 0, "against": 0}
	# Notes whose view carries a lesson that would deny the named better choice.
	var silenced := {"HandStructure": 0, "GameValue": 0}
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		var better := "esser" if lang == "de" else "etter"
		for record in records:
			var view: Dictionary = record["view"]
			var coach: Dictionary = view["coach"]
			# The coach column as the table fills it.
			table._show_coach_text(view)
			table._debriefing_practice(coach["debriefing"])
			var note: Label = table.get_node("%CoachNote")
			var output: String = table.coach_answer(note) if note.visible else ""
			var review := PackedStringArray(output.split("\n"))
			var post_game = coach.get("post_game")
			var last = coach["last_move"]
			if coach["debriefing"] == null and last is Dictionary and last.get("better") != null:
				assert(review[0].contains(better), "%s: %s" % [lang, output])
				notes += 1
				_check_lesson(table, view, output, silenced)
				if OS.has_environment("GODOT_812_PRINT") and post_game == null:
					print(output, "\n---")
			var hit := forbidden.search(output)
			assert(hit == null, "%s: forbidden '%s': %s" % [lang, hit.get_string() if hit else "", output])
			assert(not output.contains("coach-") and not output.contains("{"), "%s: untranslated: %s" % [lang, output])
			# One practice button per theme.
			var labels: Array[String] = []
			for button in table.get_node("%DebriefPractice").get_children():
				if not button.is_queued_for_deletion():
					assert(not labels.has(button.text), "%s: two buttons '%s'" % [lang, button.text])
					labels.append(button.text)
			# The discard suggestion is not repeated below the review.
			if post_game is Dictionary and post_game["items"].any(func(i): return i.get("discard") is Dictionary):
				assert(not output.contains(table.texts.tr_key("coach-discard-review")), "%s: %s" % [lang, output])
			if last is Dictionary and last.get("better") != null and last["why"].has("Advice") \
					and coach["debriefing"] == null:
				var advice: Dictionary = last["why"]["Advice"]
				if advice.has("Declaration") or str(last["action"]) in ["Hand", "TakeSkat"]:
					var why: String = _why(table, advice, last["action"])
					assert(review[0].contains(why), "%s: note without '%s': %s" % [lang, why, output])
			if not post_game is Dictionary:
				continue
			for item in post_game["items"]:
				var kind: String = str(item["detector"]).get_slice("-", 0)
				if reasoned.has(kind):
					var why: String = _why(table, item["advice"], item["context"]["action"])
					assert(output.contains(why), "%s: %s without '%s': %s" % [lang, item["detector"], why, output])
					if item["advice"].has("Declaration"):
						var missing: String = table._no_game_reason(item["advice"]["Declaration"], item["context"]["action"])
						assert(missing.is_empty() or output.contains(missing), "%s: %s" % [lang, output])
						reasoned["against"] += int(not missing.is_empty())
					reasoned[kind] += 1
			check_no_repeat(table, output, lang)
			# Every listed decision once, each with a better choice.
			var heads: Array[String] = []
			for line in review:
				if rank_line.search(line) != null:
					assert(line.contains(better), "%s: no better choice: %s" % [lang, line])
					assert(not heads.has(line.substr(3)), "%s: listed twice: %s" % [lang, output])
					heads.append(line.substr(3))
			assert(heads.size() == post_game["items"].size(), "%s: %s" % [lang, output])
			listed += heads.size()
			if OS.has_environment("GODOT_812_PRINT"):
				print(output, "\n---")
	assert(listed > 0 and notes > 0)
	assert(reasoned.values().all(func(n): return n > 0), str(reasoned))
	assert(silenced["GameValue"] > 0, str(silenced))
	print("Post-game trace: lessons left out %s" % str(silenced))
	print("Post-game trace: reasons %s" % str(reasoned))
	print("Post-game trace: %d listed decisions and %d notes in German and English" % [listed, notes])
	table.queue_free()
	quit(0)

# No sentence stands twice in one review (#884).
func check_no_repeat(table: Node, output: String, lang: String) -> void:
	var said := {}
	for part in table.coach_pages.sentences(output):
		assert(not said.has(part[1]), "%s: said twice '%s': %s" % [lang, part[1], output])
		said[part[1]] = true

# The reason for the better Hand or declaration choice, as the table words it.
# The weak-hand sentence alone is no reason.
func _why(table: Node, advice: Dictionary, chosen: Variant) -> String:
	if advice.has("Declaration"):
		var a: Dictionary = advice["Declaration"]
		var over: String = table._overannounced_reason(a, chosen)
		return table._declaration_reason(a) if over.is_empty() else over
	var bidding: Dictionary = advice["Bidding"]
	if bidding["weak"]:
		return table.texts.tr_key("coach-why-weak-hand" if bidding["hand"] else "coach-why-weak-pickup")
	return table._bidding_reason(bidding)

# Below a named better choice stands no value table and nothing that says no
# choice is better.
func _check_lesson(table: Node, view: Dictionary, output: String, silenced: Dictionary) -> void:
	assert(not output.contains(table.texts.tr_key("coach-lesson-game-value-exception")), output)
	for key in ["coach-lesson-hand-structure-exception", "coach-lesson-trumpf-vulnerability-exception",
			"coach-lesson-partner-overtake-exception"]:
		assert(not output.contains(table.texts.tr_key(key)), "%s: %s" % [key, output])
	var lesson = view["coach"]["last_move"].get("lesson")
	if not lesson is Dictionary or not silenced.has(lesson.keys()[0]):
		return
	var context := {"seats": [null, null, null]}
	for player in view["players"]:
		context["seats"][int(player["player"])] = player["seat"]
	for line in table._replay_lesson_lines(lesson, context).slice(1):
		assert(not output.contains(line), "lesson line '%s': %s" % [line, output])
	silenced[lesson.keys()[0]] += 1
