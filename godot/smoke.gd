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
	table.flow.instant = true  # one game within the deadline; trick_flow tests the pause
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
	# Every other bundled picture the table draws; a missing one leaves a blank
	# rectangle, not an error.
	if table._back() == null:
		return _fail("missing card back")
	for key in JSON.parse_string(table.app.figure_keys()):
		if table._portrait(str(key)) == null:
			return _fail("missing portrait " + str(key))
	table._show()
	if not await _drill_stays():
		return _fail("the card drill leaves the window after a tall layout")
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--capture="):
			await _capture(argument.trim_prefix("--capture="))
			return
	if OS.get_environment("GRAND_COACH_SMOKE_SCENARIO") == "training":
		_training()

# The export can differ from the scene source in how a control grows; a card
# drill must be back in the window after a moment of too tall content.
func _drill_stays() -> bool:
	var drill: Control = table.drill
	var layout: Control = drill.get_node("Layout")
	drill.visible = true
	for height in [0, 3000, 0]:
		layout.custom_minimum_size.y = height
		for _frame in range(5):
			await get_tree().process_frame
	var stayed := layout.position.is_equal_approx(Vector2(8, 8))
	drill.visible = false
	return stayed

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

# Launch image (scripts/godot-capture.sh): the real launch scene, drawn by a
# rendering device, saved from the root viewport after a few presented frames.
# Skips the game; the run ends here.
func _capture(path: String) -> void:
	set_process(false)
	if DisplayServer.get_name() == "headless":
		return _fail("capture needs a rendering display server")
	# Render the capture contract even when Windows clamps the physical window.
	get_window().content_scale_size = Vector2i(1152, 648)
	get_window().content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
	for _frame in range(30):
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if image == null or image.save_png(path) != OK:
		return _fail("could not save " + path)
	print("CAPTURE ok ", image.get_width(), "x", image.get_height())
	get_tree().quit(0)

func _fail(reason: String) -> void:
	printerr("SMOKE failed: ", reason)
	get_tree().quit(1)

func _process(delta: float) -> void:
	if OS.get_environment("GRAND_COACH_SMOKE_SCENARIO") != "":
		return
	frames.append(delta * 1000.0)
	if table.failed:
		return _fail(table.get_node("%Status").text)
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
