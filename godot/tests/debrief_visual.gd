# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://debrief-visual-data"))
	OS.set_environment("GRAND_COACH_SEED", "1")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://debrief-visual.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table._start_series()
	var deadline := Time.get_ticks_msec() + 240000
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["can_next_game"] or view["series_finished"]:
			break
		if view["opponent_to_move"]:
			continue
		if view["coach"]["pending"] != null:
			table._act("ProceedAnyway")
		elif not view["legal_actions"].is_empty():
			table._act({"Act": view["legal_actions"][0]})
	assert(view.get("can_next_game", false) or view.get("series_finished", false), "game did not finish")
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"]["debriefing"] is Dictionary and view["coach"]["debriefing"].has("Ready"):
			break
	assert(view["coach"]["debriefing"].has("Ready"), "card reviews did not finish")
	assert(not view["coach"].get("card_reviews", []).is_empty(), "no real card review reached")
	# The comparison below is synthetic, so the visual result is deterministic;
	# it is displayed over the actual finished game and its real containers.
	table.set_process(false)
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			root.content_scale_factor = 1.0
			var context := {"tricks": [], "action": {"Play": 0}, "bid": 18, "hand_game": false}
			view["coach"]["last_move"] = null
			view["coach"]["debriefing"] = {"Ready": []}
			view["coach"]["card_reviews"] = [{"context": context, "result": {"Better": {"card": 4, "reason": "DrawTrump"}}}]
			table._show_coach_text(view)
			await process_frame
			await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(note.visible and note.text.contains(table._card(0)) and note.text.contains(table._card(4)))
			assert(note.text.contains(table.texts.tr_key("coach-card-draw")))
			assert(not note.text.contains(table.texts.tr_key("coach-debriefing-none")))
			assert(note.size.x <= column.size.x + 1.0, "card review overflows coach column")
			assert(note.get_theme_font_size("font_size") >= 14, "card review font too small")
			column.ensure_control_visible(note)
			await process_frame
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_DEBRIEF_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("%s-%dx%d.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(path) == OK)
	table.queue_free()
	await process_frame
	print("Card debrief visual: real finished game, German and English at 1152x648 and 960x640")
	quit()
