# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://debrief-visual-data"))
	OS.set_environment("GRAND_COACH_SEED", "1")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://debrief-visual.cfg"
	table.learning_path = "user://debrief-visual-history.json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(table.learning_path))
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
	assert(view["coach"].get("post_game") is Dictionary, "no post-game review reached")
	assert(int(view["coach"]["post_game"]["analysed"]) > 0, "no card decision compared")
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
			var bidding := {"tricks": [], "action": "Hold", "bid": 18, "hand_game": false}
			var discard := {"tricks": [], "action": {"Discard": 3}, "bid": 18, "hand_game": false}
			view["coach"]["last_move"] = null
			view["coach"]["debriefing"] = {"Ready": []}
			view["coach"]["post_game"] = {"analysed": 9, "clear": 3, "items": [
				{"actions": 2, "context": bidding, "alternative": "Pass", "bid_reason": {"Points": {"this": -10.0, "other": 10.0}}, "cost": 30.0},
				{"actions": 5, "context": discard, "discard": {"cards": 12, "game": "Grand", "ouvert": false, "reasons": [{"SecuredPoints": {"points": 14}}]}, "cost": 25.0},
				{"actions": 11, "context": context, "better": 4, "reason": "DrawTrump", "detector": "draw-trump", "cost": 24.3}]}
			table._show_coach_text(view)
			await process_frame
			await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(note.visible and note.text.contains(table._card(0)) and note.text.contains(table._card(4)))
			assert(note.text.contains(table.texts.tr_key("coach-card-draw")))
			var links: Node = table.get_node("%PostGameLinks")
			assert(links.visible and links.get_child_count() == 3 and links.get_child(0).size.x <= column.size.x + 1.0)
			assert(table.get_node("%PostGameDismiss").visible)
			assert(not note.text.contains(table.texts.tr_key("coach-debriefing-none")))
			assert(note.size.x <= column.size.x + 1.0, "card review overflows coach column")
			assert(note.get_theme_font_size("font_size") >= 14, "card review font too small")
			column.scroll_vertical = 0
			await process_frame
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_DEBRIEF_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("%s-%dx%d.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(path) == OK)
				column.ensure_control_visible(links.get_child(2))
				await process_frame
				await RenderingServer.frame_post_draw
				var bottom_path := OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("%s-%dx%d-bottom.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(bottom_path) == OK)
	# Rendering is not needed after this: the exclusive recording window
	# stops frame_post_draw, so the link is exercised last.
	table._show()
	assert(table.get_node("%PostGameDismiss").visible)
	table.get_node("%PostGameDismiss").pressed.emit()
	assert(not table.get_node("%PostGameDismiss").visible)
	table._show()
	assert(not table.get_node("%PostGameDismiss").visible, "dismissal survives a refresh")
	# The link: the finished game opens as a recording at an own decision.
	assert(table.app.open_current_recording(0) == "")
	var decisions: Array = JSON.parse_string(table.app.replay_coach())["coach"]["decisions"]
	assert(not decisions.is_empty(), "the finished game has own decisions")
	var prefix := int(decisions[decisions.size() / 2]["prefix"])
	table._post_game_open(prefix)
	await process_frame
	await process_frame
	assert(table.get_node("Replay").visible, "recording window opened")
	var opened: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	assert(table.replay_active and table.replay_index == prefix)
	assert(opened["selected"] != null and int(decisions[int(opened["selected"])]["prefix"]) == prefix, "link selects its decision")
	table._replay_close()
	table.queue_free()
	await process_frame
	print("Card debrief visual: real finished game, German and English at 1152x648 and 960x640")
	quit()
