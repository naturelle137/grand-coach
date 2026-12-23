# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

# Captures the table, the closed settings panel and the grouped training
# catalogue with real containers at the sizes of #734. Not a gate; set
# GODOT_TABLE_SCREENSHOTS to the output directory.
const SIZES := [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	root.gui_embed_subwindows = true  # the training window is drawn into the captured root
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://table-shots-data"))
	OS.set_environment("GRAND_COACH_SEED", "1")
	var out := OS.get_environment("GODOT_TABLE_SCREENSHOTS")
	DirAccess.make_dir_recursive_absolute(out)
	for lang in ["de", "en"]:
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://table-shots.cfg"
		table.learning_path = "user://table-shots-learning.json"
		root.add_child(table)
		assert(table.texts.load_language(lang))
		table._show()
		var deadline := Time.get_ticks_msec() + 60000
		while Time.get_ticks_msec() < deadline:
			await process_frame
			var view: Dictionary = JSON.parse_string(table.app.view())
			if str(view["phase"]) == "Spiel" and not view["opponent_to_move"] and not view["legal_actions"].is_empty():
				break
			if view["opponent_to_move"] or view["legal_actions"].is_empty():
				continue
			if view["coach"]["pending"] != null:
				table._act("ProceedAnyway")
			else:
				table._act({"Act": view["legal_actions"][0]})
		for entry in SIZES:
			root.size = Vector2i(entry[0], entry[1])
			root.content_scale_factor = entry[2]
			for part in ["table", "settings", "training"]:
				table._settings_show(part == "settings")
				if part == "training":
					table._training_open()
				for frame in 5:
					await process_frame
				if part == "training":
					await create_timer(0.5).timeout  # frame_post_draw never returns with the popup open
				else:
					await RenderingServer.frame_post_draw
				if part == "training":
					var bar: ScrollBar = table.get_node("TrainingWindow/Content/Scroll").get_v_scroll_bar()
					assert(bar.max_value <= bar.page + 1, "training intro scrolls %s of %s" % [bar.max_value, bar.page])
				var image: Image = root.get_texture().get_image()
				image.save_png(out.path_join("%s-%dx%d-%d-%s.png" % [lang, entry[0], entry[1], int(entry[2] * 100), part]))
				if part == "training":
					table._training_close()
		table.queue_free()
		await process_frame
	print("Table screenshots written")
	quit(0)
