# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# #793 on the real path: a seeded series against Easy opponents replays fixed
# own actions, one of them a weaker card whose cost hinged on a card the
# player's view placed very probably, then the first legal card. The post-game
# review must call it a reading mistake in German and English. Nothing is
# synthetic. The game is the one of crates/skat-app/tests/reading_note.rs.
const SEED := 74
const MINE: Array = ["Pass", 24, 17, 28, 21]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://mistake-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://mistake-visual.cfg"
	table.learning_path = "user://mistake-visual-history.json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(table.learning_path))
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = SEED
	table.series_free = false
	table.series_games = 1
	table.levels = ["Easy", "Easy"]
	table._start_series()
	var deadline := time_limit(600000)
	var view: Dictionary = {}
	var next := 0
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["can_next_game"] or view["series_finished"]:
			break
		if view["opponent_to_move"] or view["legal_actions"].is_empty():
			continue
		var action: Variant = view["legal_actions"][0]
		if next < MINE.size():
			action = MINE[next] if MINE[next] is String else {"Play": MINE[next]}
		next += 1
		table._act({"Act": action})
	assert(next >= MINE.size(), "script not used up: %d" % next)
	var item: Dictionary = {}
	while Time.get_ticks_msec() < deadline and item.is_empty():
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"].get("post_game") is Dictionary:
			for candidate in view["coach"]["post_game"]["items"]:
				if candidate.get("reading") is Dictionary:
					item = candidate
			if item.is_empty() and table.app.workers_running() == 0:
				break
	assert(not item.is_empty(), "no reading mistake in the review: %s" % JSON.stringify(view["coach"].get("post_game")))
	var reading: Dictionary = item["reading"]
	assert(reading["likelihood"] in ["Certain", "VeryLikely"], str(reading))
	print("Reading mistake: %s" % JSON.stringify(reading))
	table.set_process(false)
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			table._show()
			await process_frame
			await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			var label := "Lesefehler" if lang == "de" else "Reading mistake"
			assert(note.visible and table.coach_answer(note).contains(label) and table.coach_answer(note).contains(table._card(int(reading["card"]))), table.coach_answer(note))
			assert(not table.coach_answer(note).contains("coach-"), table.coach_answer(note))
			assert(note.size.x <= column.size.x + 1.0 and note.get_theme_font_size("font_size") >= 14)
			var from: int = table.coach_answer(note).find(label)
			var to: int = table.coach_answer(note).find("\n", from)
			await _pages(table, note, table.get_node("%CoachNotePages"), table.coach_answer(note).substr(from, -1 if to < 0 else to - from), "mistake-%s-%dx%d" % [lang, size.x, size.y])
		print(table.coach_answer(table.get_node("%CoachNote")))
	quit(0)

# Saves every page of an answer (coach_pages.gd) that holds part of
# `text[from, to)`; together the pages must show the whole passage.
func _pages(table: Node, label: Label, pager: HBoxContainer, passage: String, name: String) -> void:
	var seen := ""
	var page := 1
	while true:
		await process_frame
		await RenderingServer.frame_post_draw
		assert(label.get_visible_line_count() == label.get_line_count(), "cut: " + label.text)
		seen += label.text + " "
		if OS.has_environment("GODOT_READING_SCREENSHOTS"):
			var path := OS.get_environment("GODOT_READING_SCREENSHOTS").path_join("%s-page%d.png" % [name, page])
			assert(root.get_texture().get_image().save_png(path) == OK)
		var next: Button = pager.get_node("Next")
		if not next.is_visible_in_tree() or next.disabled:
			break
		next.pressed.emit()
		page += 1
	while pager.visible and not pager.get_node("Previous").disabled:
		pager.get_node("Previous").pressed.emit()
	for word in passage.split(" ", false):
		assert(seen.contains(word), "never shown: %s" % passage)
