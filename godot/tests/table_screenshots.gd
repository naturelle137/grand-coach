# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# Captures the bidding table, the card-play table with a trick under way, the
# closed settings panel and the grouped training catalogue with real containers
# at desktop, scaled and phone sizes. Not a gate; set GODOT_TABLE_SCREENSHOTS to
# the output directory and optionally GODOT_TABLE_PARTS to a comma list of
# bidding, table, settings, training.
const SIZES := [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0], [390, 844, 1.0]]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	root.gui_embed_subwindows = true  # the training window is drawn into the captured root
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://table-shots-data"))
	OS.set_environment("GRAND_COACH_SEED", "1")
	DirAccess.make_dir_recursive_absolute(OS.get_environment("GODOT_TABLE_SCREENSHOTS"))
	for lang in ["de", "en"]:
		OS.set_environment("GRAND_COACH_SERIES", "off")
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://table-shots.cfg"
		table.learning_path = "user://table-shots-learning.json"
		root.add_child(table)
		assert(table.texts.load_language(lang))
		table._show()
		var bidding_shot := false
		var played := 0
		var deadline := time_limit(60000)
		while Time.get_ticks_msec() < deadline:
			await process_frame
			var view: Dictionary = JSON.parse_string(table.app.view())
			if view["opponent_to_move"] or view["legal_actions"].is_empty():
				continue
			if str(view["phase"]) == "Reizen" and not bidding_shot:
				bidding_shot = true
				await capture(table, lang, ["bidding"])
			if str(view["phase"]) == "Spiel":
				if played == 4:
					break
				played += 1
			if view["coach"]["pending"] != null:
				table._act("ProceedAnyway")
			else:
				table._act({"Act": view["legal_actions"][0]})
		await capture(table, lang, ["table", "settings", "training"])
		table.queue_free()
		await process_frame
	print("Table screenshots written")
	quit(0)

func capture(table: Node, lang: String, parts: Array) -> void:
	var out := OS.get_environment("GODOT_TABLE_SCREENSHOTS")
	var wanted := OS.get_environment("GODOT_TABLE_PARTS").split(",") if OS.has_environment("GODOT_TABLE_PARTS") else PackedStringArray(parts)
	for entry in SIZES:
		root.size = Vector2i(entry[0], entry[1])
		root.content_scale_factor = entry[2]
		for part in parts:
			if not wanted.has(part):
				continue
			table._settings_show(part == "settings")
			if part == "training":
				table._training_open()
			for frame in 5:
				await process_frame
			await create_timer(0.5).timeout  # tweens settle; frame_post_draw never returns with the popup open
			if part != "training":
				await RenderingServer.frame_post_draw
			if part == "training":
				var bar: ScrollBar = table.get_node("TrainingWindow/Content/Scroll").get_v_scroll_bar()
				assert(bar.max_value <= bar.page + 1, "training intro scrolls %s of %s" % [bar.max_value, bar.page])
			var image: Image = root.get_texture().get_image()
			image.save_png(out.path_join("%s-%dx%d-%d-%s.png" % [lang, entry[0], entry[1], int(entry[2] * 100), part]))
			if part == "training":
				table._training_close()
