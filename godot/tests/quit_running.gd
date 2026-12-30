# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"
# Closing the app while an analysis thread computes (#900): the extension is
# unloaded at exit, so no thread of it may be left. One case per process, chosen
# by QUIT_CASE; the exit code of that process is part of the result
# (scripts/godot-headless.sh repeats every case). No teardown wait.
#   opponent, bidding, play: the app is closed while that analysis runs.
#   QUIT_FREE=1: the table is freed first, and then the process has no more
#   threads than before it was started (Linux).

func _initialize() -> void:
	run.call_deferred()

# Threads that can still run code: all but those inside the kernel's exit
# (PF_EXITING in the flags of /proc/.../stat). A joined thread has that flag set,
# but under load it can stay listed for a moment.
func threads() -> int:
	var count := 0
	for task in DirAccess.get_directories_at("/proc/self/task"):
		var stat := FileAccess.open("/proc/self/task/%s/stat" % task, FileAccess.READ)
		if stat == null:
			continue
		var line := stat.get_line()
		# After "tid (name)": state ppid pgrp session tty tpgid flags.
		var fields := line.substr(line.rfind(")") + 2).split(" ")
		if fields.size() > 6 and fields[6].to_int() & 4 == 0:
			count += 1
	return count

# The app (a RefCounted) is only touched in these functions: a coroutine keeps
# temporary values alive, and a second reference would outlive the freed table.
func view_of(table: Node) -> Dictionary:
	return JSON.parse_string(table.app.view())

func running(table: Node) -> int:
	return table.app.workers_running()

func app_of(table: Node) -> WeakRef:
	return weakref(table.app)

func run() -> void:
	var case := OS.get_environment("QUIT_CASE")
	assert(case in ["opponent", "bidding", "play"], "QUIT_CASE: " + case)
	var base := ProjectSettings.globalize_path("user://quit-data")
	DirAccess.make_dir_recursive_absolute(base)
	OS.set_environment("GRAND_COACH_DATA", base)
	OS.set_environment("GRAND_COACH_SERIES", "off")
	OS.set_environment("GRAND_COACH_INSTANT_TABLE", "1")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://quit.cfg"
	table.learning_path = "user://quit-history.json"
	var before := threads()
	root.add_child(table)
	table.seed_value = 4  # the learner can declare this deal
	table._start_series()
	var reached := false
	var deadline := time_limit(120000)
	while not reached and Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view := view_of(table)
		if view["opponent_to_move"]:
			# A card of an opponent: the longest computation.
			reached = case == "opponent" and view["phase"] == "Spiel"
		elif case == "bidding" and view["phase"] == "Reizen":
			table._act("RequestBiddingAdvice")
			reached = true
		elif case == "play" and view["coach"].get("lead_available", false):
			table._act("RequestAdvice")
			reached = true
		elif not view["legal_actions"].is_empty():
			table._act({"Act": choose(view["legal_actions"])})
	assert(reached, "no analysis to interrupt: " + case)
	while running(table) == 0 and Time.get_ticks_msec() < deadline:
		await process_frame
	assert(running(table) > 0, "nothing computes: " + case)
	if OS.get_environment("QUIT_FREE") == "1":
		var app := app_of(table)
		table.free()
		assert(app.get_ref() == null, "the freed table left its app alive")
		if OS.get_name() == "Linux":
			var after := threads()
			assert(after <= before, "%d threads left, %d before the table" % [after, before])
	print("Quit while computing: ", case)
	quit(0)

func choose(legal: Array) -> Variant:
	for want in [{"Bid": 18}, "Hand", "Hold"]:
		if legal.has(want):
			return want
	for action in legal:
		if action is Dictionary and action.has("Announce"):
			return action
	return legal[0]
