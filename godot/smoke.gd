# SPDX-License-Identifier: EUPL-1.2
extends Node
# Launch smoke (scripts/godot-export.sh): started by main.gd with `-- --smoke`.
# Plays one game through the adapter's legal actions until its result stands,
# prints one SMOKE line with startup and frame-time numbers and exits 0.

const DEADLINE_MSEC := 60000
var table: Node
var started_msec := 0
var ready_msec := 0
var frames: Array[float] = []

func _ready() -> void:
	table = get_parent()
	ready_msec = Time.get_ticks_msec()
	started_msec = ready_msec
	var selected: String = table.deck
	for deck in table.DECKS:
		table.deck = deck
		table.faces.clear()
		for card in range(32):
			if table._face(card) == null:
				return _fail("missing card %s/%d" % [deck, card])
	table.deck = selected
	table.faces.clear()
	table._show()
	if OS.get_environment("GRAND_COACH_SMOKE_SCENARIO") == "training":
		_training()

# Package lifecycle scenario: one counting training whose events reach the
# shared learning history (the migration check of scripts/package.py).
func _training() -> void:
	table._training_open()
	table._training_start("TrumpfOutside")
	for command in ["Help", "Skip", "Retry", "Skip"]:
		var result: String = table.app.training_command(JSON.stringify(command))
		if result != "":
			return _fail("training command " + command + ": " + result)
	if table.app.learning_events() < 2:
		return _fail("training events were not recorded")
	print("SMOKE ok training events=", table.app.learning_events())
	get_tree().quit(0)

func _fail(reason: String) -> void:
	printerr("SMOKE failed: ", reason)
	get_tree().quit(1)

func _process(delta: float) -> void:
	if OS.get_environment("GRAND_COACH_SMOKE_SCENARIO") != "":
		return
	frames.append(delta * 1000.0)
	if table.failed:
		return _fail(table.get_node("Layout/Status").text)
	if Time.get_ticks_msec() - started_msec > DEADLINE_MSEC:
		return _fail("no game result within %d ms" % DEADLINE_MSEC)
	var view: Dictionary = JSON.parse_string(table.app.view())
	if view["opponent_to_move"]:
		return
	var records: Array = view["sheet"]["records"]
	var actions: Array = view["legal_actions"]
	if actions.is_empty() and (view["can_next_game"] or view["series_finished"]):
		if records.is_empty() or records[0]["result"] == null:
			return _fail("game ended without a result")
		return _report()
	if actions.is_empty():
		return
	var selected: Variant = actions.back()
	for action in actions:
		if action is Dictionary and (action.has("Bid") or action.has("Play")):
			selected = action
	table._act({"Act": selected})

func _report() -> void:
	var sorted := frames.duplicate()
	sorted.sort()
	var total := 0.0
	for ms in frames:
		total += ms
	print("SMOKE ok startup_ms=%d frames=%d frame_mean_ms=%.2f frame_p95_ms=%.2f frame_max_ms=%.2f game_ms=%d" % [
		ready_msec, frames.size(), total / frames.size(),
		sorted[int(sorted.size() * 0.95)], sorted.back(), Time.get_ticks_msec() - started_msec])
	get_tree().quit(0)
