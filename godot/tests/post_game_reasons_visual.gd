# SPDX-License-Identifier: EUPL-1.2
# Screenshots of reviews with announcement and card reasons (#895). Replays the
# games of crates/skat-app/tests/post_game_reasons.rs named in GODOT_895_SEEDS
# in the app and shoots each finished table with its review at 1600x1000.
extends SceneTree

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	var out := OS.get_environment("GODOT_895_SHOTS")
	var records = JSON.parse_string(FileAccess.get_file_as_string(OS.get_environment("GRAND_COACH_REASON_TRACE")))
	assert(not out.is_empty() and records is Array)
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://reasons-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var seeds := Array(OS.get_environment("GODOT_895_SEEDS").split(","))
	for lang in ["de", "en"]:
		for record in records:
			var seed := int(record["seed"])
			if not seeds.has(str(seed)):
				continue
			await game(record["actions"], seed, lang, out)
	quit(0)

func game(actions: Array, seed: int, lang: String, out: String) -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://reasons-visual.cfg"
	table.learning_path = "user://reasons-visual-history.json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(table.learning_path))
	root.add_child(table)
	root.size = Vector2i(1600, 1000)
	root.content_scale_factor = 1.0
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = seed
	table.series_free = true
	table.kontra_re = false
	table.mode = "Levels"
	table.levels = ["Easy", "Easy"]
	table._start_series()
	assert(table.texts.load_language(lang))
	var next := 0
	var view: Dictionary = {}
	var deadline := Time.get_ticks_msec() + 300000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["can_next_game"]:
			break
		if view["opponent_to_move"]:
			continue
		if view["coach"]["pending"] != null:
			table._act("ProceedAnyway")
		elif not view["legal_actions"].is_empty():
			assert(next < actions.size(), "seed %d: more decisions than recorded" % seed)
			var action = actions[next]
			if action is Dictionary and action.has("Play"):
				action = {"Play": int(action["Play"])}
			elif action is Dictionary and action.has("Bid"):
				action = {"Bid": int(action["Bid"])}
			elif action is Dictionary and action.has("Discard"):
				action = {"Discard": int(action["Discard"])}
			table._act({"Act": action})
			next += 1
	assert(view["can_next_game"], "seed %d: game did not finish" % seed)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"].get("post_game") is Dictionary:
			break
	assert(view["coach"].get("post_game") is Dictionary, "seed %d: no review" % seed)
	table._show()
	for frame in 8:
		await process_frame
	await create_timer(0.8).timeout
	await RenderingServer.frame_post_draw
	var note: Label = table.get_node("%CoachNote")
	print("seed %d %s\n%s\nON PAGE:\n%s\n---" % [seed, lang, table.coach_answer(note), note.text])
	root.get_texture().get_image().save_png(out.path_join("%s-seed%d.png" % [lang, seed]))
	table.queue_free()
	await process_frame
