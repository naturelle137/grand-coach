# SPDX-License-Identifier: EUPL-1.2
extends SceneTree
# Base of every script in godot/tests: a failed assert, a script error or an
# engine error ends the run with exit code 1, also when the script is started
# directly. Godot itself goes on after a failed assert and exits 0 or hangs.
# A script that does not parse never gets here; Godot exits 1 for it itself.

class Watch extends Logger:
	var tree: SceneTree
	var failed := false
	var expires := 0
	var limit := 0

	# May be called from any thread.
	func _log_error(_function: String, _file: String, _line: int, _code: String, _rationale: String, _editor_notify: bool, error_type: int, _backtraces: Array[ScriptBacktrace]) -> void:
		if error_type == ERROR_TYPE_WARNING or failed:
			return
		failed = true
		if expires > 0 and Time.get_ticks_msec() >= expires:
			print("TIME LIMIT: a wait of %d s expired; on a busy machine raise GODOT_TIME_SCALE (docs/testing.md)" % (limit / 1000))
		tree.call_deferred("quit", 1)

var _watch := Watch.new()

func _init() -> void:
	_watch.tree = self
	OS.add_logger(_watch)

# A quit(0) after the error must not turn the run green again.
func _finalize() -> void:
	if _watch.failed:
		print("Godot test failed: see the first ERROR above")
		quit(1)
	OS.remove_logger(_watch)

# End of a bounded wait: `milliseconds` on an idle machine, stretched by
# GODOT_TIME_SCALE (scripts/godot-headless.sh sets it from the host load).
func time_limit(milliseconds: int) -> int:
	_watch.limit = int(milliseconds * maxf(1.0, OS.get_environment("GODOT_TIME_SCALE").to_float()))
	_watch.expires = Time.get_ticks_msec() + _watch.limit
	return _watch.expires

var _busy := 0

# True once nothing has computed for 10 s (stretched like time_limit): what is
# missing now will not come. Between two jobs no worker runs for a moment.
func settled(table: Node) -> bool:
	var now := Time.get_ticks_msec()
	if table.app.workers_running() > 0 or _busy == 0:
		_busy = now
	return now - _busy > 10000 * maxf(1.0, OS.get_environment("GODOT_TIME_SCALE").to_float())
