# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# Real advice request at the first decision of a seeded game; the card reading
# lines are synthetic (labelled in the PR) and inserted into those real hints so
# the layout and wording of the advice line can be inspected in DE and EN.
func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://reading-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://reading-visual.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = 1
	table._start_series()
	var deadline := time_limit(300000)
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if not view["opponent_to_move"] and not view["legal_actions"].is_empty():
			break
	table._act("RequestAdvice")
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		if view["coach"]["advice"] is Dictionary and not view["coach"]["advice"].has("Unavailable"):
			break
	assert(view["coach"]["advice"] is Dictionary and not view["coach"]["advice"].has("Unavailable"), "advice did not arrive")
	table.set_process(false)
	var readings := [
		{"Reading": {"card": 7, "place": {"Seat": "Mittelhand"}, "chance": 0.7, "likelihood": "Rather", "stake": 2.0,
			"cause": "Kontra"}},
		{"Reading": {"card": 4, "place": {"Seat": "Hinterhand"}, "chance": 0.9, "likelihood": "VeryLikely", "stake": 6.0,
			"cause": {"Bid": {"seat": "Hinterhand", "value": 36}}}},
		{"Reading": {"card": 15, "place": {"Seat": "Mittelhand"}, "chance": 0.7, "likelihood": "Rather", "stake": 3.0,
			"cause": {"Void": {"seat": "Hinterhand"}}}}]
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		for size in [Vector2i(1152, 648), Vector2i(960, 640)]:
			root.size = size
			var example: Dictionary = view.duplicate(true)
			var hints: Dictionary = example["coach"]["advice"].values()[0]
			hints["considerations"] = readings.duplicate(true)
			hints["lesson"] = null
			hints["situation"] = null
			table._show_coach_text(example)
			await process_frame
			await process_frame
			var advice: Label = table.get_node("%CoachAdvice")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(advice.visible and table.coach_answer(advice).contains(table._card(4)) and table.coach_answer(advice).contains(table._card(15)) and table.coach_answer(advice).contains(table.texts.tr_key("coach-reading-because-kontra")), table.coach_answer(advice))
			assert(not table.coach_answer(advice).contains("coach-") and not table.coach_answer(advice).contains("0.9") and not table.coach_answer(advice).contains("%"), table.coach_answer(advice))
			assert(advice.size.x <= column.size.x + 1.0 and advice.get_theme_font_size("font_size") >= 14)
			await process_frame
			await RenderingServer.frame_post_draw
			# The answer as the panel shows it, page by page where it pages.
			var pager: HBoxContainer = table.get_node("%CoachAdvicePages")
			var page := 1
			while true:
				assert(advice.get_visible_line_count() == advice.get_line_count(), "cut: " + table.coach_answer(advice))
				if OS.has_environment("GODOT_READING_SCREENSHOTS"):
					await RenderingServer.frame_post_draw
					var path := OS.get_environment("GODOT_READING_SCREENSHOTS").path_join("reading-%s-%dx%d-page%d.png" % [lang, size.x, size.y, page])
					assert(root.get_texture().get_image().save_png(path) == OK)
				if not pager.visible or pager.get_node("Next").disabled:
					break
				pager.get_node("Next").pressed.emit()
				page += 1
				await process_frame
				await process_frame
	print("Card reading line: German and English")
	quit(0)
