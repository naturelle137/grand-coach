# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# Actual game (#881): asks for a card, plays another one and checks that the
# after-move note names the advised card. It replays a game of
# skat-app tests/advice_consistency.rs that is known to reach such a note.
# GODOT_ADVICE_SCREENSHOTS names the output directory.
const SEED := 16

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://advice-hint-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://advice-hint.cfg"
	table.learning_path = "user://advice-hint-history.json"
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	var out := OS.get_environment("GODOT_ADVICE_SCREENSHOTS")
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		table.mode = "Levels"
		table.levels = ["Easy", "Easy"]
		table.series_free = true
		table.kontra_re = false
		table.seed_value = SEED
		table._start_series()
		var named := false
		for decision in range(30):
			var view := await to_decision(table)
			if view.is_empty():
				break
			named = await try_hint(table, out, lang, view)
			if named:
				break
		assert(named, "no after-move note with a better card")
	quit(0)

# Asks for a card where offered, plays the last other legal card and, if the
# note then names a better one, checks that it is the advised card.
func try_hint(table: Node, out: String, lang: String, view: Dictionary) -> bool:
	var card := -1
	var advice_text := ""
	if view["coach"].get("lead_available", false):
		table._show()
		table.get_node("%CoachHelp").get_node("Lead").pressed.emit()
		view = await until(table, func(v): return v["coach"].get("lead") is Dictionary)
		assert(not view.is_empty() and view["coach"]["lead"].get("Ready") is Dictionary, "no advice")
		card = int(view["coach"]["lead"]["Ready"]["Recommended"]["card"])
		table._show()
		advice_text = table.coach_answer(table.get_node("%CoachAdvice"))
		await capture(table, out, lang + "-advice")
	var other: Variant = view["legal_actions"][0]
	for a in view["legal_actions"]:
		if not (a is Dictionary and a.has("Play") and int(a["Play"]) == card):
			other = a
	table._act({"Act": other})
	if card < 0:
		return false
	view = await until(table, func(v): return v["coach"].get("last_move") is Dictionary and v["coach"]["last_move"].get("note") != null)
	if view.is_empty() or not view["coach"]["last_move"].get("better") is Dictionary:
		return false
	assert(int(view["coach"]["last_move"]["better"]["Play"]) == card, "note and advice differ")
	table._show()
	var note: String = table._note_line(view["coach"]["last_move"])
	assert(note.contains(table._card(card)), note)
	await capture(table, out, lang + "-hint")
	print("%s: decision answered\n%s\n%s" % [lang, advice_text, note])
	return true

# Bids and holds as long as it can, plays Hand, announces the seed's suit and
# stops at the next own card decision.
func to_decision(table: Node) -> Dictionary:
	# Bounded by time: frames pass at any speed while an opponent computes.
	var until := time_limit(120000)
	while Time.get_ticks_msec() < until:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		if view["opponent_to_move"] or view["legal_actions"].is_empty():
			continue
		if view["phase"] == "Spiel":
			return view
		var chosen: Variant = view["legal_actions"][0]
		for want in ["Pass", "Hand", "Hold"]:
			if view["legal_actions"].has(want):
				chosen = want
		# JSON numbers are floats, so a Bid is not found by equality.
		for legal in view["legal_actions"]:
			if legal is Dictionary and legal.has("Bid") and int(legal["Bid"]) == 18:
				chosen = legal
		for legal in view["legal_actions"]:
			if legal is Dictionary and legal.has("Announce") and legal["Announce"]["game"] is Dictionary \
					and str(legal["Announce"]["game"].get("Farbe")) == SUITS[SEED % 4] and not legal["Announce"]["ouvert"] \
					and not legal["Announce"]["schneider"] and not legal["Announce"]["schwarz"]:
				chosen = legal
		table._act({"Act": chosen})
	return {}

const SUITS := ["Kreuz", "Pik", "Herz", "Karo"]

func until(table: Node, done: Callable) -> Dictionary:
	var deadline := time_limit(600000)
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
