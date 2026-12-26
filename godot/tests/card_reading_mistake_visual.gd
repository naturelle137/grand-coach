# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

# #793 on the real path: a seeded series against Easy opponents replays fixed
# own actions, one of them a weaker card whose cost hinged on a card the
# player's view placed very probably. The post-game review must call it a
# reading mistake in German and English. Nothing is synthetic.
const SEED := 49
const MINE: Array = ["Pass", 3, 17, 11, 25, 20, 8, 7, 0, 14, 31]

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
	var deadline := Time.get_ticks_msec() + 600000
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
		assert(next < MINE.size(), "more own decisions than scripted")
		var action: Variant = MINE[next] if MINE[next] is String else {"Play": MINE[next]}
		next += 1
		table._act({"Act": action})
	assert(next == MINE.size(), "script not used up: %d" % next)
	var item: Dictionary = {}
	while Time.get_ticks_msec() < deadline and item.is_empty():
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"].get("post_game") is Dictionary:
			for candidate in view["coach"]["post_game"]["items"]:
				if candidate.get("reading") is Dictionary:
					item = candidate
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
			assert(note.visible and note.text.contains(label) and note.text.contains(table._card(int(reading["card"]))), note.text)
			assert(not note.text.contains("coach-"), note.text)
			assert(note.size.x <= column.size.x + 1.0 and note.get_theme_font_size("font_size") >= 14)
			var from: int = note.text.find(label)
			var to: int = note.text.find("\n", from)
			await _pages(note, from, note.text.length() if to < 0 else to, "mistake-%s-%dx%d" % [lang, size.x, size.y])
		print(table.get_node("%CoachNote").text)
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
