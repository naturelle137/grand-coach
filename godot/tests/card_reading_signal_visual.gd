# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

# #793 on the real path: a seeded series against Easy opponents replays fixed
# own actions up to a decision where the requested advice places a hidden card
# by a play signal. Shown in German and English. Nothing is synthetic.
const SEED := 181
const MINE: Array = ["Pass", 12, 25, 20, 15]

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
	var deadline := Time.get_ticks_msec() + 600000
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
			assert(advice.visible and advice.text.contains(table._card(int(reading["card"]))) and advice.text.contains(table._card(played)), advice.text)
			assert(not advice.text.contains("coach-") and not advice.text.contains("%"), advice.text)
			assert(advice.size.x <= column.size.x + 1.0 and advice.get_theme_font_size("font_size") >= 14)
			var at: int = advice.text.find(table._card(played))
			var from: int = advice.text.rfind("\n", at) + 1
			var to: int = advice.text.find("\n", at)
			await _pages(advice, from, advice.text.length() if to < 0 else to, "signal-%s-%dx%d" % [lang, size.x, size.y])
		print(table.get_node("%CoachAdvice").text)
	quit(0)

# The coach panel is paged by `lines_skipped`: save every page that holds part
# of `text[from, to)` and check that the whole passage was on some page.
func _pages(label: Label, from: int, to: int, name: String) -> void:
	var per_page := maxi(1, label.max_lines_visible)
	var seen := {}
	for page in range(ceili(float(label.get_line_count()) / per_page)):
		label.lines_skipped = page * per_page
		await process_frame
		await RenderingServer.frame_post_draw
		var shown := false
		for index in range(from, to):
			if label.text[index] != " " and label.get_character_bounds(index).size.x > 0.0:
				seen[index] = true
				shown = true
		if shown and OS.has_environment("GODOT_READING_SCREENSHOTS"):
			var path := OS.get_environment("GODOT_READING_SCREENSHOTS").path_join("%s-page%d.png" % [name, page + 1])
			assert(root.get_texture().get_image().save_png(path) == OK)
	label.lines_skipped = 0
	for index in range(from, to):
		assert(label.text[index] == " " or seen.has(index), "never shown: %s" % label.text.substr(from, to - from))
