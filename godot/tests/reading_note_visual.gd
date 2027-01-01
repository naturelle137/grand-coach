# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# #834 on the real path: a seeded game against Easy opponents replays fixed own
# actions up to a weaker card whose note names the reading mistake right after
# the move, German and English. Nothing is synthetic. The game is the one of
# crates/skat-app/tests/reading_note.rs.
const NOTE_SEED := 74
const NOTE_MINE: Array = ["Pass", 24, 17, 28, 21]

var deadline := 0

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://note-visual-data"))
	deadline = time_limit(900000)
	await note_after_move()
	quit(0)

func start(seed: int, mine: Array) -> Node:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://note-visual-%d.cfg" % seed
	table.learning_path = "user://note-visual-%d.json" % seed
	DirAccess.remove_absolute(ProjectSettings.globalize_path(table.learning_path))
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = seed
	table.series_free = false
	table.series_games = 1
	table.levels = ["Easy", "Easy"]
	table._start_series()
	var next := 0
	while next < mine.size() and Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"] or view["legal_actions"].is_empty():
			continue
		var action: Variant = mine[next] if mine[next] is String else {"Play": mine[next]}
		next += 1
		table._act({"Act": action})
	assert(next == mine.size(), "script not used up: %d" % next)
	return table

func note_after_move() -> void:
	var table = await start(NOTE_SEED, NOTE_MINE)
	var last: Dictionary = {}
	while Time.get_ticks_msec() < deadline and last.is_empty():
		await process_frame
		var view: Dictionary = JSON.parse_string(table.app.view())
		var move: Variant = view["coach"]["last_move"]
		if move is Dictionary and move.get("reading") is Dictionary and view["coach"]["debriefing"] == null:
			last = move
	assert(not last.is_empty(), "no reading in the note")
	table.set_process(false)
	await shoot(table, "note", "%CoachNote", [int(last["reading"]["card"])])
	table.queue_free()

# Both languages at two window sizes: the line is in the label, readable,
# inside the column, and every page that holds it is shown and saved.
func shoot(table: Node, name: String, node: String, cards: Array) -> void:
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		for size in [Vector2i(1600, 1000), Vector2i(960, 640)]:
			root.size = size
			table._show()
			await process_frame
			await process_frame
			var label: Label = table.get_node(node)
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(label.visible)
			var text: String = table.coach_answer(label)
			assert(not text.contains("coach-") and not text.contains("%"), text)
			var start_at := text.find(table.texts.tr_key("coach-reading-note", {"line": ""}).strip_edges())
			assert(start_at >= 0, text)
			for card: int in cards:
				assert(text.contains(table._card(card)), "%s misses %s" % [text, table._card(card)])
			var end := text.find("\n", start_at)
			assert(label.size.x <= column.size.x + 1.0 and label.get_theme_font_size("font_size") >= 14)
			await pages(table.get_node(node + "Pages"), label, text, start_at, text.length() if end < 0 else end, "%s-%s-%dx%d" % [name, lang, size.x, size.y])
			print(text)

# Turns through the answer's pages (#830): each is whole on screen, and
# together they show the text from `from` to `to`.
func pages(pager: HBoxContainer, label: Label, text: String, from: int, to: int, name: String) -> void:
	await process_frame
	var parts: Array = label.get_meta("pages")
	var at := 0
	var covered := from
	for page in range(parts.size()):
		assert(label.text == parts[page] and label.get_visible_line_count() == label.get_line_count(), label.text)
		var found := text.find(parts[page], at)
		assert(found >= 0, "not part of the answer: %s" % parts[page])
		at = found + parts[page].length()
		if found < to and at > from:
			if found <= covered + 1:
				covered = maxi(covered, at)
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_READING_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_READING_SCREENSHOTS").path_join("%s-page%d.png" % [name, page + 1])
				assert(root.get_texture().get_image().save_png(path) == OK)
		if page + 1 < parts.size():
			pager.get_node("Next").pressed.emit()
			for frame in 3:
				await process_frame
	while pager.visible and not pager.get_node("Previous").disabled:
		pager.get_node("Previous").pressed.emit()
		await process_frame
	assert(covered >= to, "never shown: %s" % text.substr(from, to - from))
