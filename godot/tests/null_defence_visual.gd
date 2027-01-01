# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/interaction.gd"

# The card and reason of a Null defender (#864) on the table: a real Null
# Ouvert of an opponent (seed 216, the learner passes), then the longest
# wording of the same shape, DE and EN at the three required window sizes.
# With GODOT_864_SCREENSHOTS the rendered views are kept.
const NULL_SIZES := [[1600, 1000, 1.0], [1280, 820, 1.5], [960, 640, 1.0]]

func run() -> void:
	var base := ProjectSettings.globalize_path("user://interaction-data")
	DirAccess.make_dir_recursive_absolute(base)
	OS.set_environment("GRAND_COACH_DATA", base)
	OS.set_environment("GRAND_COACH_INSTANT_TABLE", "1")
	await null_defence_flow()
	print("Null defence: real advice and longest wording, German and English")
	quit(0)

func null_defence_flow() -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://null-defence-visual.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = 216
	table._start_series()
	var view := {}
	for request in 3:
		view = await _defender_turn(table)
		assert(view["contract"]["game"] == "Null" and int(view["declarer"]) != 0, str(view["contract"]))
		table._act("RequestAdvice")
		var advice := {}
		# Bounded by time: frames pass at any speed while an opponent computes.
		var until := time_limit(120000)
		while Time.get_ticks_msec() < until:
			await process_frame
			view = JSON.parse_string(table.app.view())
			var shown = view["coach"]["advice"]
			if shown is Dictionary and not shown.has("Unavailable") and shown.values()[0].get("null_advice") is Dictionary:
				advice = shown.values()[0]["null_advice"]
				break
		assert(not advice.is_empty(), "no Null advice arrived")
		assert(advice.get("defence") is Dictionary, str(advice))
		var card := int(advice["card"])
		await _check_null_advice(table, view, "real%d" % (request + 1), [card] if not table._null_equal(advice) else [])
		table._act({"Act": {"Play": card}})
	# The longest wording: every open card named, the longest reason, the
	# outlook sentence.
	table.set_process(false)
	for case in [["long-go-over", {"GoOver": {"suit": "Karo", "likelihood": "VeryLikely"}}, "Holds"],
			["long-dont-overtake", {"DontOvertake": {"partner": 30}}, "Beating"],
			["long-keep-high", {"KeepHigh": {"keep": 14, "likelihood": "VeryLikely"}}, "Holds"],
			["long-declarer-void", {"DeclarerVoid": {"suit": "Karo", "likelihood": "VeryLikely"}}, "Holds"]]:
		var example: Dictionary = view.duplicate(true)
		example["coach"]["advice"] = {"Ready": {"decision": "Card", "role": "Defender",
			"null_advice": {"card": 25, "under": null, "reason": null, "defence": {
				"card": 25, "why": case[1], "open": ["Karo", 0x25 << 24], "outlook": case[2], "exact": false}}}}
		await _check_null_advice(table, example, case[0], [25])
	_check_suit_grammar(table)
	table.queue_free()
	await process_frame

# The learner's next card turn with a choice, passing and playing along.
func _defender_turn(table: Node) -> Dictionary:
	var deadline := time_limit(300000)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var legal: Array = view["legal_actions"]
		if legal.has("Pass"):
			table._act({"Act": "Pass"})
		elif view["phase"] == "Spiel" and legal.filter(func(a): return a is Dictionary and a.has("Play")).size() > 1:
			return view
		elif not legal.is_empty():
			table._act({"Act": legal[0]})
	assert(false, "no defender turn")
	return {}

# Both decks' suit names agree with their article.
func _check_suit_grammar(table: Node) -> void:
	assert(table.texts.load_language("de"))
	var deck: String = table.deck
	for entry in ["french", "german"]:
		table.deck = entry
		for index in 4:
			var suit: String = table._suit_name(index)
			var article := "keine" if suit in ["Eichel", "Schellen"] else "kein"
			var wanted := "%s %s mehr" % [article, suit]
			for line in [table.texts.tr_key("null-defence-open-none", {"suit": suit}),
					table.texts.tr_key("null-defence-declarer-void", {"suit": suit}),
					table.texts.tr_key("null-defence-declarer-void-likely", {"suit": suit, "word": "sicher"})]:
				assert(line.contains(wanted), line)
	table.deck = deck

# Every line of the advice can be read at every size: the column neither
# scrolls sideways nor down, long advice pages.
func _check_null_advice(table: Node, view: Dictionary, name: String, contains: Array) -> void:
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		for entry in NULL_SIZES:
			root.size = Vector2i(entry[0], entry[1])
			root.content_scale_factor = entry[2]
			table._show_coach_text(view)
			for frame in 12:
				await process_frame
			var label: Label = table.get_node("%CoachAdvice")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			var pages: HBoxContainer = table.get_node("%CoachAdvicePages")
			var at := "%s %s %s" % [name, lang, entry]
			assert(label.is_visible_in_tree() and not label.text.contains("null-defence") and not label.text.contains("{"), at + label.text)
			for card in contains:
				assert(label.text.contains(table._card(card)), at + label.text)
			assert(not column.get_h_scroll_bar().visible and label.size.x <= column.size.x + 0.5, at + ": sideways")
			assert(label.get_global_rect().end.x <= table.size.x + 0.5, at + ": cut at the edge")
			assert(label.get_theme_font_size("font_size") >= 14, at)
			assert(not column.get_v_scroll_bar().visible, at + ": column scrolls")
			assert(label.get_line_count() == label.get_visible_line_count() or pages.is_visible_in_tree(), at + ": lines lost")
			# The card and its reason are read without turning a page.
			assert(label.get_meta("pages")[0] == table.coach_answer(label), at + ": reason on a later page")
			assert(label.get_visible_line_count() == label.get_line_count(), at + ": lines cut off")
			var page := 1
			while true:
				assert(column.get_global_rect().grow(0.5).encloses(label.get_global_rect()), at + ": advice outside the column")
				if OS.has_environment("GODOT_864_SCREENSHOTS"):
					await RenderingServer.frame_post_draw
					var file := "%s-%s-%dx%d-%d-%d.png" % [name, lang, entry[0], entry[1], int(entry[2] * 100), page]
					assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_864_SCREENSHOTS").path_join(file)) == OK)
				var next: Button = pages.get_node("Next")
				if not pages.is_visible_in_tree() or next.disabled or page > 6:
					break
				next.pressed.emit()
				page += 1
				for frame in 3:
					await process_frame
		root.content_scale_factor = 1.0
