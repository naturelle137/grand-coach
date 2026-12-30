# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# #793 on the real path: a seeded series against Easy opponents replays fixed
# own actions up to a decision where the requested advice places a hidden card
# by a play signal. Shown in German and English. Nothing is synthetic.
const SEED := 152
const MINE: Array = ["Pass", 0, 9, 24, 1, 5]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://signal-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://signal-visual.cfg"
	table.learning_path = "user://signal-visual-history.json"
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
		if view["opponent_to_move"] or view["legal_actions"].is_empty():
			continue
		if next == MINE.size():
			break
		var action: Variant = MINE[next] if MINE[next] is String else {"Play": MINE[next]}
		next += 1
		table._act({"Act": action})
	assert(next == MINE.size(), "script not used up: %d" % next)
	table._act("RequestAdvice")
	var reading: Dictionary = {}
	while Time.get_ticks_msec() < deadline and reading.is_empty():
		await process_frame
		view = JSON.parse_string(table.app.view())
		var advice: Variant = view["coach"]["advice"]
		if not advice is Dictionary or advice.has("Unavailable"):
			continue
		for consideration in advice.values()[0].get("considerations", []):
			if consideration.has("Reading") and consideration["Reading"]["cause"] is Dictionary and consideration["Reading"]["cause"].has("Play"):
				reading = consideration["Reading"]
		# A finished answer without the reading fails now, not after the deadline.
		if reading.is_empty() and table.app.workers_running() == 0:
			break
	assert(not reading.is_empty(), "no signal-based reading: %s" % JSON.stringify(view["coach"]["advice"]))
	print("Signal reading: %s" % JSON.stringify(reading))
	table.set_process(false)
	var played := int(reading["cause"]["Play"]["card"])
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			table._show()
			await process_frame
			await process_frame
			var advice: Label = table.get_node("%CoachAdvice")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(advice.visible and table.coach_answer(advice).contains(table._card(int(reading["card"]))) and table.coach_answer(advice).contains(table._card(played)), table.coach_answer(advice))
			assert(not table.coach_answer(advice).contains("coach-") and not table.coach_answer(advice).contains("%"), table.coach_answer(advice))
			assert(advice.size.x <= column.size.x + 1.0 and advice.get_theme_font_size("font_size") >= 14)
			var at: int = table.coach_answer(advice).find(table._card(played))
			var from: int = table.coach_answer(advice).rfind("\n", at) + 1
			var to: int = table.coach_answer(advice).find("\n", at)
			await _pages(table, advice, table.get_node("%CoachAdvicePages"), table.coach_answer(advice).substr(from, -1 if to < 0 else to - from), "signal-%s-%dx%d" % [lang, size.x, size.y])
		print(table.coach_answer(table.get_node("%CoachAdvice")))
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
