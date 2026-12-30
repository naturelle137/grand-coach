# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	var path := OS.get_environment("GRAND_COACH_PROMPT_TRACE")
	assert(not path.is_empty() and FileAccess.file_exists(path), "missing 20-game trace")
	var records = JSON.parse_string(FileAccess.get_file_as_string(path))
	assert(records is Array and records.size() >= 100)
	OS.set_environment("GRAND_COACH_SERIES", "off")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://coach-text-trace.cfg"
	root.add_child(table)
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		for record in records:
			var output: String = "\n".join(table._advice_lines(record["view"], record["advice"]))
			for forbidden in ["easy", "tie-break", "tie break", "legal order", "erlaubten reihenfolge", "erster exakter gleichstand", "letzter exakter gleichstand"]:
				assert(not output.to_lower().contains(forbidden), "%s: %s: %s" % [lang, forbidden, output])
	print("Coach text trace: %d decisions in German and English" % records.size())
	table.queue_free()
	quit(0)
