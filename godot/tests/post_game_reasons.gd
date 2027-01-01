# SPDX-License-Identifier: EUPL-1.2
# Share of general reasons among the listed card and announcement mistakes of
# 64 seeded games (#895), counted in the text the table shows. The views come
# from crates/skat-app/tests/post_game_reasons.rs.
extends SceneTree

# Sentences that name no fact about the later play or the own cards.
const GENERAL := ["coach-contrast-wins-more", "coach-contrast-points-more", "coach-why-card-unknown", "coach-card-reason-unknown",
	"coach-card-better-trick", "coach-card-later-trick", "coach-card-null-avoid-trick",
	"coach-card-null-force-trick"]
const MARK := "§"
const LIMIT := 0.1

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	var path := OS.get_environment("GRAND_COACH_REASON_TRACE")
	assert(not path.is_empty() and FileAccess.file_exists(path), "missing reason trace")
	var records = JSON.parse_string(FileAccess.get_file_as_string(path))
	assert(records is Array and records.size() >= 60)
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://post-game-reasons.cfg"
	root.add_child(table)
	var over := []
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		var listed := {"card": 0, "announcement": 0}
		var general := {}
		var total := 0
		for record in records:
			var view: Dictionary = record["view"]
			table._show_coach_text(view)
			var post_game = view["coach"].get("post_game")
			if not post_game is Dictionary:
				continue
			for index in range(post_game["items"].size()):
				var item: Dictionary = post_game["items"][index]
				var action = item["context"]["action"]
				var kind := "card" if action is Dictionary and action.has("Play") else \
					"announcement" if action is Dictionary and action.has("Announce") else ""
				if kind.is_empty():
					continue
				listed[kind] += 1
				var text := "\n".join(table._post_game_item_lines(index + 1, item))
				assert(not text.contains("coach-") and not text.contains("{"), text)
				var found := GENERAL.filter(func(key): return _says(table, text, key))
				if OS.has_environment("GODOT_895_PRINT"):
					print("seed %d %s\n%s" % [int(record["seed"]), item["detector"], text])
				if not found.is_empty():
					total += 1
					for key in found:
						var name := "%s %s" % [kind, key]
						general[name] = int(general.get(name, 0)) + 1
		var mistakes: int = listed["card"] + listed["announcement"]
		assert(listed["card"] >= 20 and listed["announcement"] >= 5, str(listed))
		var share := float(total) / float(mistakes)
		print("Post-game reasons %s: %d listed %s, %d general (%.1f %%) %s" % [
			lang, mistakes, str(listed), total, 100.0 * share, str(general)])
		if share > LIMIT:
			over.append("%s %.3f" % [lang, share])
	table.queue_free()
	assert(over.is_empty() or OS.has_environment("GODOT_895_MEASURE"), "general reasons: %s" % str(over))
	quit(0)

# Whether `text` holds the sentence of `key`, whatever its cards and games are.
func _says(table: Node, text: String, key: String) -> bool:
	var args := {}
	for name in ["best", "chosen", "card"]:
		args[name] = MARK
	for part in table.texts.tr_key(key, args).split(MARK):
		if not text.contains(part):
			return false
	return true
