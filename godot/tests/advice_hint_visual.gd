# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

# Actual game (#881): asks for a card at a Farbspiel Hand decision, plays
# another card and checks that the after-move note names the advised card.
# GODOT_ADVICE_SCREENSHOTS names the output directory.
func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://advice-hint-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://advice-hint.cfg"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	var out := OS.get_environment("GODOT_ADVICE_SCREENSHOTS")
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		var named := false
		for seed in range(1, 120):
			table.seed_value = seed
			table._start_series()
			var view := await to_lead(table)
			if view.is_empty():
				continue
			table._show()
			table.get_node("%CoachHelp").get_node("Lead").pressed.emit()
			view = await until(table, func(v): return v["coach"].get("lead") is Dictionary)
			if view.is_empty() or not view["coach"]["lead"].get("Ready") is Dictionary:
				continue
			var card := int(view["coach"]["lead"]["Ready"]["Recommended"]["card"])
			var others: Array = view["legal_actions"].filter(func(a): return a is Dictionary and a.has("Play") and int(a["Play"]) != card)
			if others.is_empty():
				continue
			await capture(table, out, "%s-seed%d-advice" % [lang, seed])
			var advice_text: String = table.coach_answer(table.get_node("%CoachAdvice"))
			table._act({"Act": {"Play": int(others[-1]["Play"])}})
			view = await until(table, func(v): return v["coach"].get("last_move") is Dictionary and v["coach"]["last_move"].get("note") != null)
			if view.is_empty() or not view["coach"]["last_move"].get("better") is Dictionary:
				continue
			assert(int(view["coach"]["last_move"]["better"]["Play"]) == card, "hint and advice differ at seed %d" % seed)
			table._show()
			var note: String = table._note_line(view["coach"]["last_move"])
			assert(note.contains(table._card(card)), note)
			await capture(table, out, "%s-seed%d-hint" % [lang, seed])
			print("seed %d (%s)\n%s\n%s" % [seed, lang, advice_text, note])
			named = true
			break
		assert(named, "no after-move hint with a better card")
	quit(0)

# Plays as declarer of a Herz Hand game up to the first own card decision.
func to_lead(table: Node) -> Dictionary:
	for step in range(400):
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"]:
			continue
		if view["coach"].get("lead_available", false) and view["contract"] != null:
			return view
		var chosen: Variant = null
		for want in [{"Bid": 18}, "Hand", "Hold", "Pass"]:
			if view["legal_actions"].has(want):
				chosen = want
				break
		for legal in view["legal_actions"]:
			if legal is Dictionary and legal.has("Announce") and legal["Announce"]["game"] is Dictionary \
					and str(legal["Announce"]["game"]["Farbe"]) == "Herz" and not legal["Announce"]["ouvert"] \
					and not legal["Announce"]["schneider"] and not legal["Announce"]["schwarz"]:
				chosen = legal
		if chosen == null:
			break
		table._act({"Act": chosen})
	return {}

func until(table: Node, done: Callable) -> Dictionary:
	var deadline := Time.get_ticks_msec() + 180000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if done.call(view):
			return view
	return {}

func capture(table: Node, out: String, name: String) -> void:
	table._show()
	for size in [Vector2i(1600, 1000), Vector2i(960, 640)]:
		root.size = size
		for i in range(4):
			await process_frame
		await RenderingServer.frame_post_draw
		if out != "":
			assert(root.get_texture().get_image().save_png(out.path_join("%s-%dx%d.png" % [name, size.x, size.y])) == OK)
