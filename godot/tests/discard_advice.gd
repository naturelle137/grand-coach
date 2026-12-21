# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/interaction.gd"

# The same real pickup flow used by the full interaction suite, isolated for
# rendering and diagnosing the requested discard advice.
func run() -> void:
	var base := ProjectSettings.globalize_path("user://interaction-data")
	DirAccess.make_dir_recursive_absolute(base)
	OS.set_environment("GRAND_COACH_DATA", base)
	OS.set_environment("GRAND_COACH_SEED", "1")
	for lang in ["de", "en"]:
		await live_discard_flow(lang)
	print("Discard advice: German and English pickup flow")
	quit(0)
