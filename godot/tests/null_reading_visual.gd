# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

# #834 on the real path: seeded games against Easy opponents replay fixed own
# actions. First a naturally announced Null, where the requested advice places
# a hidden card by a card played under the trick; then a weaker card whose
# note names the reading mistake right after the move. German and English.
# Nothing is synthetic.
const NULL_SEED := 1282
const NULL_MINE: Array = ["Pass", 1]
const NOTE_SEED := 74
const NOTE_MINE: Array = ["Pass", 24, 17, 28, 21]

var deadline := 0

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://null-visual-data"))
	deadline = Time.get_ticks_msec() + 900000
	await null_advice()
	await note_after_move()
	quit(0)

func start(seed: int, mine: Array) -> Node:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://null-visual-%d.cfg" % seed
	table.learning_path = "user://null-visual-%d.json" % seed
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

func null_advice() -> void:
	var table = await start(NULL_SEED, NULL_MINE)
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	table._act("RequestAdvice")
	var reading: Dictionary = {}
	while Time.get_ticks_msec() < deadline and reading.is_empty():
		await process_frame
		view = JSON.parse_string(table.app.view())
		var advice: Variant = view["coach"]["advice"]
		if not advice is Dictionary or not advice.has("Ready"):
			continue
		for consideration in advice["Ready"].get("considerations", []):
			if consideration.has("Reading"):
				var cause: Variant = consideration["Reading"]["cause"]
				if cause is Dictionary and cause.has("Play") and cause["Play"]["signal"] is Dictionary:
					reading = consideration["Reading"]
	assert(not reading.is_empty(), "no Null reading: %s" % JSON.stringify(view["coach"]["advice"]))
	table.set_process(false)
	await shoot(table, "null", "%CoachAdvice", [int(reading["card"]),
		int(reading["cause"]["Play"]["signal"]["Under"]["over"])])
	table.queue_free()
	await process_frame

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
			var start_at := -1
			if name == "note":
				start_at = text.find(table.texts.tr_key("coach-reading-note", {"line": ""}).strip_edges())
			else:
				start_at = text.rfind("\n", text.find(table._card(cards[0]))) + 1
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
