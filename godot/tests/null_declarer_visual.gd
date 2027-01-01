# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/null_defence_visual.gd"

# The card and reason of a Null declarer (#865) on the table: the learner's own
# Null from the first lead, then the longest wording, DE and EN at the three
# required window sizes; a wrong card gets a note naming the advised one.
# With GODOT_864_SCREENSHOTS the rendered views are kept.

func run() -> void:
	var base := ProjectSettings.globalize_path("user://interaction-data")
	DirAccess.make_dir_recursive_absolute(base)
	OS.set_environment("GRAND_COACH_DATA", base)
	OS.set_environment("GRAND_COACH_INSTANT_TABLE", "1")
	await null_declarer_flow()
	print("Null declarer: real advice, note and longest wording, German and English")
	quit(0)

func null_declarer_flow() -> void:
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://null-declarer-visual.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	var view := {}
	for seed in 200:
		table.seed_value = seed
		table._start_series()
		view = await _declarer_turn(table)
		if not view.is_empty():
			break
	assert(not view.is_empty(), "no seed reaches a Null of the learner")
	print("seed ", table.seed_value)
	var noted := false
	var first := {}
	for request in 4:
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
		assert(advice.get("declarer") is Dictionary, "no Null declarer advice: " + str(advice))
		var card := int(advice["card"])
		if first.is_empty():
			first = view
		await _check_null_advice(table, view, "own%d" % (request + 1), [card] if not table._null_equal(advice) else [])
		# Once, play the highest other card and read the note.
		var other := -1
		for legal in view["legal_actions"]:
			if legal is Dictionary and legal.has("Play") and int(legal["Play"]) != card \
					and (other < 0 or int(legal["Play"]) % 8 > other % 8):
				other = int(legal["Play"])
		table._act({"Act": {"Play": other if not noted and other >= 0 else card}})
		if not noted and other >= 0:
			noted = true
			view = await _noted(table)
			await _check_note(table, view, card)
		view = await _card_turn(table)
		if view.is_empty():
			break
	table.set_process(false)
	# A card turn: the advice stands alone, without the debriefing.
	view = first
	for case in [["long-highest-under", {"HighestUnder": {"over": 30}}, "Lost"],
			["long-lead-safe", {"LeadSafe": {"suit": "Karo", "risky": "Herz"}}, "Lost"],
			["long-throw-risk", {"ThrowRisk": {"suit": "Karo"}}, "Lost"],
			["long-lead-under", {"LeadUnder": {"suit": "Karo", "below": 3}}, "Lost"],
			["long-over", {"Over": {"lowest": true}}, "Lost"]]:
		var example: Dictionary = view.duplicate(true)
		example["coach"]["advice"] = {"Ready": {"decision": "Card", "role": "Declarer",
			"null_advice": {"card": 25, "declarer": {"card": 25, "why": case[1], "danger": "Herz",
				"outlook": case[2], "certain": true}}}}
		await _check_null_advice(table, example, case[0], [25])
	table.queue_free()
	await process_frame

# The learner bids for and announces a Null; empty if the deal goes elsewhere.
func _declarer_turn(table: Node) -> Dictionary:
	var deadline := time_limit(300000)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		var legal: Array = view["legal_actions"]
		if view["phase"] == "Spiel" and str(view["contract"]["game"]) == "Null" and int(view["declarer"]) == 0 and legal.size() > 1:
			return view
		var chosen: Variant = null
		if view["phase"] == "Reizen":
			chosen = "Pass"
			for want in ["Hold", {"Bid": 23}, {"Bid": 20}, {"Bid": 18}]:
				if legal.has(want) and int(view["bid"]) <= 23:
					chosen = want
					break
		elif view["phase"] == "SkatAufnahme":
			chosen = "TakeSkat"
		elif view["phase"] == "Druecken":
			var best := -1
			for action in legal:
				var sum := 0
				for card in table._mask_indices(int(action["Discard"])):
					sum += int(card) % 8
				if sum > best:
					best = sum
					chosen = action
		elif view["phase"] == "Ansage":
			for action in legal:
				if action is Dictionary and str(action["Announce"]["game"]) == "Null" and not action["Announce"]["ouvert"]:
					chosen = action
		if chosen == null or not legal.has(chosen):
			return {}
		table._act({"Act": chosen})
	return {}

# The next own card turn with a choice; empty once the game is over.
func _card_turn(table: Node) -> Dictionary:
	var deadline := time_limit(300000)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["phase"] != "Spiel":
			return {}
		if not view["opponent_to_move"] and view["legal_actions"].size() > 1:
			return view
		if not view["opponent_to_move"] and view["legal_actions"].size() == 1:
			table._act({"Act": view["legal_actions"][0]})
	return {}

func _noted(table: Node) -> Dictionary:
	var deadline := time_limit(300000)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		var view: Dictionary = JSON.parse_string(table.app.view())
		var last = view["coach"]["last_move"]
		if last is Dictionary and last["note"] != null:
			return view
	assert(false, "no note arrived")
	return {}

# A note that names a better card names the advised one.
func _check_note(table: Node, view: Dictionary, card: int) -> void:
	var last: Dictionary = view["coach"]["last_move"]
	print("note ", last["note"], " better ", last.get("better"))
	if last.get("better") != null:
		assert(int(last["better"]["Play"]) == card, str(last))
	# The running table would redraw over the noted view.
	table.set_process(false)
	# A wrong card can end the Null at once; the note is then read with the
	# review of the game closed.
	var closed: Dictionary = view.duplicate(true)
	closed["coach"]["debriefing"] = null
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table._show()
		for entry in NULL_SIZES:
			root.size = Vector2i(entry[0], entry[1])
			root.content_scale_factor = entry[2]
			for frame in 12:
				await process_frame
			table._show_coach_text(closed)
			for frame in 12:
				await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			var at := "note %s %s" % [lang, entry]
			assert(note.is_visible_in_tree() and not note.text.contains("null-declarer") and not note.text.contains("{"), at + note.text)
			assert(not column.get_h_scroll_bar().visible and note.size.x <= column.size.x + 0.5, at + ": sideways")
			if OS.has_environment("GODOT_864_SCREENSHOTS"):
				await RenderingServer.frame_post_draw
				var file := "note-%s-%dx%d-%d.png" % [lang, entry[0], entry[1], int(entry[2] * 100)]
				assert(root.get_texture().get_image().save_png(OS.get_environment("GODOT_864_SCREENSHOTS").path_join(file)) == OK)
		root.content_scale_factor = 1.0
	table.set_process(true)
