# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# Actual game: plays on to an own card decision from the fourth trick on,
# requests the card recommendation and captures the coach panel with its
# count line (#769). GODOT_COUNT_SCREENSHOTS names the output directory.
func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://count-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://count-visual.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	var view: Dictionary = {}
	var reached := false
	for seed in range(1, 40):
		table.seed_value = seed
		table._start_series()
		# Bounded by time: frames pass at any speed while an opponent computes.
		var until := time_limit(120000)
		while Time.get_ticks_msec() < until:
			await process_frame
			assert(not table.failed, table.get_node("%Status").text)
			view = JSON.parse_string(table.app.view())
			if view["opponent_to_move"]:
				continue
			if view["coach"].get("lead_available", false) and int(view["tricks_played"]) >= 3:
				reached = true
				break
			if view["legal_actions"].is_empty():
				break
			table._act({"Act": "Pass" if view["legal_actions"].has("Pass") else view["legal_actions"][0]})
		if reached:
			break
	assert(reached, "no decision from the fourth trick on")
	table._show()
	table.get_node("%CoachHelp").get_node("Lead").pressed.emit()
	var deadline := time_limit(120000)
	var ready := false
	while Time.get_ticks_msec() < deadline and not ready:
		await process_frame
		view = JSON.parse_string(table.app.view())
		ready = view["coach"].get("lead") is Dictionary
	assert(ready, "no recommendation arrived")
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		root.size = Vector2i(1152, 648)
		await process_frame
		await process_frame
		var advice: Label = table.get_node("%CoachAdvice")
		var column: ScrollContainer = table.get_node("%CoachColumn")
		assert(advice.visible and not table.coach_answer(advice).contains("coach-") and not table.coach_answer(advice).contains("{"))
		var count: Dictionary = view["coach"]["lead"]["Ready"]["Recommended"]["count"]
		assert(table.coach_answer(advice).contains(str(int(count["own"]))), table.coach_answer(advice))
		print(table.coach_answer(advice))
		var pages: Control = table.get_node("%CoachAdvicePages")
		var next: Button = pages.get_node("Next")
		var page := 0
		while true:
			column.ensure_control_visible(advice)
			# The page and the column settle over several frames.
			for frame in 12:
				await process_frame
			assert(advice.get_visible_line_count() == advice.get_line_count(), "cut %s page %d: %d of %d lines, label %s column %s: %s" % [lang, page, advice.get_visible_line_count(), advice.get_line_count(), advice.size, column.size, advice.text])
			await process_frame
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_COUNT_SCREENSHOTS"):
				var path := OS.get_environment("GODOT_COUNT_SCREENSHOTS").path_join("count-line-%s-page%d.png" % [lang, page])
				assert(root.get_texture().get_image().save_png(path) == OK)
			if not next.visible or next.disabled or page >= 5:
				break
			next.pressed.emit()
			page += 1
			await process_frame
	quit(0)
