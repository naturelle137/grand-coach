# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

# An overbid declarer in the real app (#889): held up to 36 on seed 7 against
# Medium and Rookie (as crates/skat-app/tests/overbid_advice.rs), the
# discard and declaration advice and the review of the lost game, German and
# English, at the minimum and a desktop size. OVERBID_SHOTS=DIR saves the views.
# Run with a release build of gui-godot under xvfb (the debug search is slow).
const SIZES := [Vector2i(960, 640), Vector2i(1600, 1000)]

var table

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://overbid-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	for lang in ["de", "en"]:
		await flow(lang)
	print("Overbid: advice and review, German and English")
	quit(0)

func view() -> Dictionary:
	return JSON.parse_string(table.app.view())

# Plays on until `done` holds for the view; bids and holds up to 36.
func advance(done: Callable, what: String) -> Dictionary:
	var deadline := time_limit(600000)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var v := view()
		if done.call(v):
			return v
		# A finished game with nothing left computing will not get there.
		assert(v["phase"] != "Beendet" or not settled(table), "never reached: " + what)
		if v["opponent_to_move"] or v["legal_actions"].is_empty():
			continue
		if v["coach"]["pending"] != null:
			table._act("ProceedAnyway")
			continue
		var actions: Array = v["legal_actions"]
		var action = actions[0]
		if v["phase"] == "Reizen":
			action = "Pass"
			for a in actions:
				if (a is String and a == "Hold" and int(v["bid"]) <= 36) or (a is Dictionary and int(a["Bid"]) <= 36):
					action = a
		elif v["phase"] == "SkatAufnahme":
			action = "TakeSkat"
		table._act({"Act": action})
	push_error("never reached: " + what)
	quit(1)
	return {}

func check(name: String, lang: String, label_name: String, wanted: Array) -> void:
	for size: Vector2i in SIZES:
		root.size = size
		for frame in range(4):
			await process_frame
		var label: Label = table.get_node(label_name)
		var column: ScrollContainer = table.get_node("%CoachColumn")
		assert(label.is_visible_in_tree(), "%s hidden at %s" % [label_name, size])
		assert(label.size.x <= column.size.x + 1.0, "%s overflows the column at %s" % [label_name, size])
		var whole: String = table.coach_answer(label)
		for text: String in wanted:
			assert(whole.contains(text), "%s: %s" % [text, whole])
		# Said first: the warning is on the page that is on screen.
		assert(label.text.contains(wanted[0]), "first page at %s: %s" % [size, label.text])
		var shots := OS.get_environment("OVERBID_SHOTS")
		if shots != "":
			assert(root.get_texture().get_image().save_png(shots.path_join("%s-%s-%d.png" % [name, lang, size.x])) == OK)

# The first line of a warning, from its translation.
func opening(text: String) -> String:
	return text.get_slice(":", 0) + ":"

func flow(lang: String) -> void:
	table = load("res://main.tscn").instantiate()
	table.settings_path = "user://overbid-%s.cfg" % lang
	table.learning_path = "user://overbid-%s-history.json" % lang
	DirAccess.remove_absolute(ProjectSettings.globalize_path(table.learning_path))
	root.add_child(table)
	assert(table.texts.load_language(lang))
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table.seed_value = 7
	table.levels = ["Medium", "Rookie"]
	table._start_series()
	var v := await advance(func(s): return s["phase"] == "Druecken" and not s["opponent_to_move"], "Druecken")
	assert(int(v["bid"]) == 36, "bid %s" % v["bid"])

	table._act("RequestAdvice")
	v = await advance_idle(func(s): return discard_of(s) != null, "discard advice")
	var discard: Dictionary = discard_of(v)
	assert(discard["shortfall"] != null, str(discard))
	var lines: Array[String] = table._shortfall_lines(discard["shortfall"])
	await check("discard", lang, "%CoachAdvice", [lines[0], table._discard_advice_lines(discard)[0]])
	table._act({"Act": {"Discard": int(discard["best"]["cards"])}})

	await advance_idle(func(s): return s["phase"] == "Ansage", "Ansage")
	table._act("RequestDeclarationAdvice")
	v = await advance_idle(func(s): return s.get("bidding_advice") is Dictionary and s["bidding_advice"].has("Declaration"), "declaration advice")
	var advice: Dictionary = v["bidding_advice"]["Declaration"]
	assert(advice.get("shortfall") != null, str(advice))
	lines = table._shortfall_lines(advice["shortfall"])
	await check("declaration", lang, "%BiddingAdvice", [lines[0],
		table.texts.tr_key("godot-declaration-advice-headline", {"game": table._announcement_name(advice["announcement"], false)})])
	table._act({"Act": {"Announce": advice["announcement"]}})

	v = await advance(func(s): return s["coach"].get("post_game") is Dictionary, "review")
	var post_game: Dictionary = v["coach"]["post_game"]
	assert(post_game.get("overbid") != null, str(post_game))
	lines = table._overbid_lines(post_game)
	var links: Node = table.get_node("%PostGameLinks")
	# The overbidding decision is named once: by the block's second line, or by
	# the listed decision that it leads into.
	var wanted: Array = lines.duplicate()
	var listed: Array = post_game["items"].filter(func(i): return i["detector"] == "bid-over-limit")
	if listed.is_empty():
		assert(lines.size() == 2, str(lines))
	else:
		assert(lines.size() == 1, str(lines))
		var rank: int = post_game["items"].find(listed[0]) + 1
		wanted.append(table._post_game_item_lines(rank, listed[0])[0])
		assert(links.get_node_or_null("PostGameLinkOverbid") == null)
	# The last trick stays on the felt for a moment: shoot the finished table.
	await create_timer(5.0).timeout
	await check("review", lang, "%CoachNote", wanted)
	assert(not table.coach_answer(table.get_node("%CoachNote")).contains(table.texts.tr_key("coach-post-game-none")))
	var button: Button = links.get_node_or_null("PostGameLinkOverbid")
	if button != null:
		button.pressed.emit()
		for frame in range(8):
			await process_frame
		assert(table.replay_active)
	table.queue_free()
	await process_frame

# The finished discard advice, also when the analysis ran out of its budget.
func discard_of(v: Dictionary) -> Variant:
	var advice = v["coach"]["advice"]
	if not advice is Dictionary or v["coach"]["analysing"]:
		return null
	return advice.values()[0].get("discard_advice") if advice.values()[0] is Dictionary else null

# Waits without acting.
func advance_idle(done: Callable, what: String) -> Dictionary:
	var deadline := time_limit(600000)
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var v := view()
		if done.call(v):
			return v
	push_error("never reached: " + what)
	quit(1)
	return {}
