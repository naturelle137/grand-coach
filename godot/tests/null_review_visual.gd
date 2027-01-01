# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# Actual Null game and request; the labelled review comparison is synthetic.
func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://null-review-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://null-review-visual.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = 1
	table._start_series()
	var deadline := time_limit(300000)
	var view: Dictionary = {}
	var reached := false
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var plays: Array = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play"))
		if view["declarer"] != null and int(view["declarer"]) == 0 and view["contract"] is Dictionary and str(view["contract"]["game"]) == "Null" and plays.size() >= 2:
			reached = true
			break
		var chosen: Variant = null
		for want in [{"Bid": 23}, "Hand", "Hold", "Pass"]:
			if view["legal_actions"].has(want):
				chosen = want
				break
		for legal in view["legal_actions"]:
			if legal is Dictionary and legal.has("Announce") and str(legal["Announce"]["game"]) == "Null" and not legal["Announce"]["ouvert"]:
				chosen = legal
		assert(chosen != null, "could not reach Null decision")
		table._act({"Act": chosen})
	assert(reached, "Null decision was not reached")
	table._act("RequestAdvice")
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"]["advice"] is Dictionary and not view["coach"]["advice"].has("Unavailable"):
			break
	assert(view["coach"]["advice"] is Dictionary and not view["coach"]["advice"].has("Unavailable"), "Null advice did not arrive")
	assert(view["coach"]["advice"].values()[0].get("null_unclear", false) or view["coach"]["advice"].values()[0].has("null_advice"))
	# Capture real advice from this game in both languages and sizes.
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			await process_frame
			await process_frame
			var advice: Label = table.get_node("%CoachAdvice")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(advice.visible and not table.coach_answer(advice).contains("coach-"))
			assert(advice.size.x <= column.size.x + 1.0 and advice.get_theme_font_size("font_size") >= 14)
			column.ensure_control_visible(advice)
			await process_frame
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_NULL_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_NULL_SCREENSHOTS").path_join("advice-%s-%dx%d.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(path) == OK)
	# A synthetic supported comparison uses cards from this dealt hand, so the
	# actionable recommendation and its layout can also be inspected.
	# No live update may replace the example while it is measured.
	table.set_process(false)
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			for frame in 6:
				await process_frame
			var example: Dictionary = view.duplicate(true)
			var hints: Dictionary = example["coach"]["advice"].values()[0]
			hints["null_advice"] = {"card": 22, "declarer": {"card": 22, "why": {"HighestUnder": {"over": 8}}, "danger": "Karo", "outlook": "Open", "certain": false}}
			hints["null_unclear"] = false
			table._show_coach_text(example)
			await process_frame
			await process_frame
			var advice: Label = table.get_node("%CoachAdvice")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(advice.visible and table.coach_answer(advice).contains(table._card(22)) and table.coach_answer(advice).contains(table._card(8)))
			assert(advice.size.x <= column.size.x + 1.0 and advice.get_theme_font_size("font_size") >= 14)
			column.ensure_control_visible(advice)
			await process_frame
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_NULL_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_NULL_SCREENSHOTS").path_join("example-%s-%dx%d.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(path) == OK)
		root.size = Vector2i(960, 640)
		for scale in [1.0, 1.25, 1.5]:
			root.content_scale_factor = scale
			await process_frame
			await process_frame
			var advice: Label = table.get_node("%CoachAdvice")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(advice.visible and advice.size.x <= column.size.x + 1.0, "Null advice overflows at scale %s" % scale)
			assert(advice.get_theme_font_size("font_size") >= 14)
		root.content_scale_factor = 1.0
	table.set_process(true)
	# Finish the same game and wait for its real review.
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["can_next_game"] or view["series_finished"]:
			break
		if view["opponent_to_move"]:
			continue
		if view["coach"]["pending"] != null:
			table._act("ProceedAnyway")
		elif not view["legal_actions"].is_empty():
			table._act({"Act": view["legal_actions"][0]})
	assert(view.get("can_next_game", false) or view.get("series_finished", false))
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"]["debriefing"] is Dictionary and view["coach"]["debriefing"].has("Ready"):
			break
	assert(view["coach"]["debriefing"].has("Ready"))
	# The Null is lost with a trick that either legal card takes: the ranking
	# behind the advice calls the card as good as the other, so nothing is listed.
	assert(view["coach"]["last_move"]["note"] == "AboutEqual", str(view["coach"]["last_move"]))
	assert(view["coach"].get("card_reviews", []).is_empty())
	table.set_process(false)
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			for frame in 6:
				await process_frame
			var context := {"tricks": [], "action": {"Play": 8}, "bid": 18, "hand_game": false}
			view["coach"]["last_move"] = null
			view["coach"]["debriefing"] = {"Ready": []}
			view["coach"]["post_game"] = {"analysed": 1, "clear": 1, "items": [{"actions": 0, "context": context,
				"better": 22, "reason": {"NullKeepGuard": {"guard": 8, "high": 14}}, "cost": 20.0}]}
			table._show_coach_text(view)
			await process_frame
			await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(note.visible and table.coach_answer(note).contains(table._card(8)) and table.coach_answer(note).contains(table._card(14)) and table.coach_answer(note).contains(table._card(22)))
			assert(table.coach_answer(note).contains(table.texts.tr_key("coach-card-null-guard", {"guard": table._card(8), "high": table._card(14)})))
			assert(note.size.x <= column.size.x + 1.0 and note.get_theme_font_size("font_size") >= 14)
			column.ensure_control_visible(note)
			await process_frame
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_NULL_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_NULL_SCREENSHOTS").path_join("review-%s-%dx%d.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(path) == OK)
		root.size = Vector2i(960, 640)
		for scale in [1.0, 1.25, 1.5]:
			root.content_scale_factor = scale
			for frame in 12:
				await process_frame
			# A resize redraws from the live game; show the review again.
			table._show_coach_text(view)
			for frame in 12:
				await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(note.visible and note.size.x <= column.size.x + 1.0, "Null review overflows at scale %s" % scale)
			assert(note.get_theme_font_size("font_size") >= 14)
		root.content_scale_factor = 1.0
	table.queue_free()
	await process_frame
	print("Null visual: real advice and finished game, synthetic review, German and English")
	quit()
