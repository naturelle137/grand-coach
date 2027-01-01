# SPDX-License-Identifier: EUPL-1.2
extends "res://tests/test_case.gd"

func _initialize() -> void:
	call_deferred("run")

func run() -> void:
	for lang in ["de", "en"]:
		OS.set_environment("GRAND_COACH_SERIES", "off")
		var table = load("res://main.tscn").instantiate()
		table.settings_path = "user://replay-evidence-settings.cfg"
		table.learning_path = "user://replay-evidence-history.json"
		root.add_child(table)
		table.texts.load_language(lang)
		table.developer = true  # the basis line is developer text (#888)
		table.app.set_replay_budget(2, 200000)
		var path := ProjectSettings.globalize_path("res://../crates/skat-app/tests/fixtures/recordings/herz.json")
		assert(table.app.open_recording(path) == "")
		var decisions: Array = JSON.parse_string(table.app.replay_coach())["coach"]["decisions"]
		var found := false
		for i in range(decisions.size()):
			if int(decisions[i]["options"]) <= 1:
				continue
			table.app.replay_select(i)
			assert(table.app.replay_request())
			var deadline := time_limit(30000)
			var data: Dictionary = JSON.parse_string(table.app.replay_coach())
			while data["busy"] and Time.get_ticks_msec() < deadline:
				await create_timer(0.01).timeout
				table.app.replay_poll()
				data = JSON.parse_string(table.app.replay_coach())
			assert(not data["busy"])
			var coach: Dictionary = data["coach"]
			if not (coach["status"] is Dictionary and coach["status"].has("Ready")):
				continue
			var result: Dictionary = coach["status"]["Ready"]
			var lesson = result["review"]["lesson"]
			if not (lesson is Dictionary and table.LESSON_QUESTIONS.has(lesson.keys()[0])):
				continue
			assert(lesson.has("HandStructure"))
			var structure: Dictionary = lesson["HandStructure"]["games"][0]
			var spitzen: String = table.texts.tr_key("coach-lesson-spitzen", {"case": "mit" if structure["spitzen"]["mit"] else "ohne", "count": int(structure["spitzen"]["count"])})
			var evidence: String = table.texts.tr_key("coach-lesson-hand-structure-game", {"game": table._game_name(structure["game"]), "kind": "grand" if str(structure["game"]) == "Grand" else "suit", "count": table._popcount(int(structure["trumpf"])), "cards": table._mask_cards(int(structure["trumpf"])), "value": spitzen})
			var lines: Array[String] = table._replay_comment_lines(result, coach["context"])
			var content := "\n".join(lines)
			assert(content.contains(evidence), content)
			assert(content.contains(table.texts.tr_key(table.LESSON_QUESTIONS[lesson.keys()[0]])))
			assert(content.contains(table.texts.tr_key("coach-section-lesson-review")))
			assert(content.contains(table.texts.tr_key("coach-section-basis")))
			assert(content.contains(table.texts.tr_key("coach-details")))
			var chosen: Dictionary = result["review"]["chosen"]
			var rating: String = table.texts.tr_key("coach-details-rating", {"action": table._label(chosen["action"], int(result["review"]["bid"]), result["review"]["hand_game"]), "judgement": table.texts.tr_key("coach-judgement-" + table._kebab(str(chosen["judgement"])))})
			assert(content.contains(rating), content)
			if chosen["compared_with"] != null:
				var comparison: String = table.texts.tr_key("coach-details-comparison", {"action": table._label(chosen["action"], int(result["review"]["bid"]), result["review"]["hand_game"]), "other": table._label(chosen["compared_with"], int(result["review"]["bid"]), result["review"]["hand_game"])})
				assert(content.contains(comparison), content)
			var considerations: Array = result["review"]["considerations"]
			if considerations.any(func(c): return c.has("Known")):
				assert(content.contains(table.texts.tr_key("coach-section-facts")), content)
			if considerations.any(func(c): return c.has("Inferred")):
				assert(content.contains(table.texts.tr_key("coach-section-inferred")), content)
			var basis: Dictionary = result["review"]["basis"]
			assert(content.contains(table.texts.tr_key("coach-basis-exact" if basis["enumerated"] else "coach-basis-sampled")))
			var seat: String = coach["context"]["seats"][1]
			var mechanism := {"TrumpfVulnerability": {"threats": [{"seat": seat, "card": 7, "certainty": "Possible", "suit_unseen": 1, "trumpf_unseen": 16}]}}
			var mechanism_text := "\n".join(table._replay_lesson_lines(mechanism, coach["context"]))
			assert(mechanism_text.contains(table.texts.tr_key("coach-lesson-trumpf-vulnerability-exception")))
			mechanism = {"PartnerOvertake": {"overtake": {"partner": seat, "declarer": coach["context"]["seats"][2], "best": 7, "card": 0, "led": {"Farbe": "Kreuz"}, "higher": 2, "trumping": true, "certainty": "Possible"}}}
			mechanism_text = "\n".join(table._replay_lesson_lines(mechanism, coach["context"]))
			assert(mechanism_text.contains(table.texts.tr_key("coach-lesson-partner-overtake-exception")))
			if OS.has_environment("GODOT_REPLAY_EVIDENCE_SCREENSHOTS"):
				table.replay_index = int(decisions[i]["prefix"])
				table._replay_show()
				table._replay_coach_show()
				table.get_node("Replay").popup_centered(Vector2i(900, 900))
				await process_frame
				var scroll: ScrollContainer = table.get_node("Replay/Content/CoachScroll")
				scroll.scroll_vertical = int(table.get_node("Replay/Content/CoachScroll/Coach/Comment").position.y) + 120
				await process_frame
				await RenderingServer.frame_post_draw
				assert(table.get_node("Replay").get_texture().get_image().save_png(OS.get_environment("GODOT_REPLAY_EVIDENCE_SCREENSHOTS").path_join(lang + ".png")) == OK)
			print("Replay evidence: ", lang, " decision ", i, " ", lesson.keys()[0])
			found = true
			break
		assert(found, "fixture must contain a supported lesson")
		table.queue_free()
		await process_frame
	print("Replay evidence passed in German and English")
	quit()
