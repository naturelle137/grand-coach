# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://debrief-visual-data"))
	OS.set_environment("GRAND_COACH_SERIES", "off")
	OS.set_environment("GRAND_COACH_SEED", "1")
	var table = load("res://main.tscn").instantiate()
	table.settings_path = "user://debrief-visual.cfg"
	table.learning_path = "user://debrief-visual-history.json"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(table.learning_path))
	root.add_child(table)
	var selector: OptionButton = table.get_node("%CoachLevel")
	selector.select(1)
	selector.item_selected.emit(1)
	table._start_series()
	var deadline := Time.get_ticks_msec() + 240000
	var view: Dictionary = {}
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		view = JSON.parse_string(table.app.view())
		if view["can_next_game"] or view["series_finished"]:
			break
		if view["opponent_to_move"]:
			continue
		if view["coach"]["pending"] != null:
			table._act("ProceedAnyway")
		elif not view["legal_actions"].is_empty():
			table._act({"Act": view["legal_actions"][0]})
	assert(view.get("can_next_game", false) or view.get("series_finished", false), "game did not finish")
	while Time.get_ticks_msec() < deadline:
		await process_frame
		view = JSON.parse_string(table.app.view())
		# The post-game review also waits for the bidding, Hand and declaration
		# comparisons (#760), which run after the card reviews.
		if view["coach"]["debriefing"] is Dictionary and view["coach"]["debriefing"].has("Ready") and view["coach"].get("post_game") is Dictionary:
			break
	assert(view["coach"]["debriefing"].has("Ready"), "card reviews did not finish")
	assert(view["coach"].get("post_game") is Dictionary, "no post-game review reached")
	assert(int(view["coach"]["post_game"]["analysed"]) > 0, "no card decision compared")
	# The comparison below is synthetic, so the visual result is deterministic;
	# it is displayed over the actual finished game and its real containers.
	table.set_process(false)
	for variant in ["card", "pre-play", "weak"]:
		for lang in ["de", "en"]:
			assert(table.texts.load_language(lang))
			table._show()
			for size in [Vector2i(1600, 1000), Vector2i(960, 640)]:
				root.size = size
				root.content_scale_factor = 1.0
				var context := {"tricks": [], "action": {"Play": 0}, "bid": 18, "hand_game": false}
				var bidding := {"tricks": [], "action": "Hold", "bid": 18, "hand_game": false}
				var discard := {"tricks": [], "action": {"Discard": 3}, "bid": 18, "hand_game": false}
				view["coach"]["last_move"] = null
				view["coach"]["debriefing"] = {"Ready": []}
				view["coach"]["post_game"] = _pre_play_review(context) if variant == "pre-play" else _weak_review() if variant == "weak" else {"analysed": 9, "clear": 3, "items": [
					{"actions": 2, "context": bidding, "alternative": "Pass", "facts": {"jacks": 1, "aces": 0, "suit": "Herz", "length": 3}, "cost": 30.0},
					{"actions": 5, "context": discard, "discard": {"cards": 12, "game": "Grand", "ouvert": false, "reasons": [{"SecuredPoints": {"points": 14}}]}, "cost": 25.0},
					{"actions": 11, "context": context, "better": 4, "reason": "DrawTrump", "detector": "draw-trump", "cost": 24.3}]}
				table._show_coach_text(view)
				table._debriefing_practice(view["coach"]["debriefing"])
				await process_frame
				await process_frame
				var note: Label = table.get_node("%CoachNote")
				var column: ScrollContainer = table.get_node("%CoachColumn")
				assert(note.visible)
				if variant == "weak":
					# A weak hand still says why the other choice is better.
					assert(table.coach_answer(note).contains(table.texts.tr_key("coach-why-weak-pickup")), table.coach_answer(note))
					assert(table.coach_answer(note).contains(table.texts.tr_key("coach-why-announced-schwarz")), table.coach_answer(note))
				elif variant == "pre-play":
					# Chosen and better bid limit, Hand decision and game, with the
					# losers of the advice and the cost.
					assert(table.coach_answer(note).contains("33") and table.coach_answer(note).contains("27") and table.coach_answer(note).contains(table._game_name({"Farbe": "Karo"})), table.coach_answer(note))
					assert(table.coach_answer(note).contains(table._game_name("Grand")) and not table.coach_answer(note).contains("12.5"), table.coach_answer(note))
					assert(table.coach_answer(note).contains(table._announcement_name(_pre_play_announcement(false), false)), table.coach_answer(note))
					assert(table.coach_answer(note).contains(table._announcement_name(_pre_play_announcement(true), false)), table.coach_answer(note))
					assert(table.coach_answer(note).contains(table._card_list([4, 5])), table.coach_answer(note))
				else:
					assert(table.coach_answer(note).contains(table._card(0)) and table.coach_answer(note).contains(table._card(4)))
					assert(table.coach_answer(note).contains(table.texts.tr_key("coach-card-draw")))
				var links: Node = table.get_node("%PostGameLinks")
				assert(links.visible and links.get_child_count() == (2 if variant == "weak" else 3) and links.get_child(0).size.x <= column.size.x + 1.0)
				assert(table.get_node("%PostGameDismiss").visible)
				assert(not table.coach_answer(note).contains(table.texts.tr_key("coach-debriefing-none")))
				assert(note.size.x <= column.size.x + 1.0, "card review overflows coach column")
				assert(size.x < 1600 or not column.get_v_scroll_bar().visible, "coach column scrolls at %s %s %s" % [size, lang, variant])
				assert(note.get_theme_font_size("font_size") >= 14, "card review font too small")
				column.scroll_vertical = 0
				await process_frame
				await RenderingServer.frame_post_draw
				if OS.has_environment("GODOT_DEBRIEF_SCREENSHOTS"):
					var path := OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("%s%s-%dx%d.png" % ["" if variant == "card" else variant + "-", lang, size.x, size.y])
					assert(root.get_texture().get_image().save_png(path) == OK)
	# Rendering is not needed after this: the exclusive recording window
	# stops frame_post_draw, so the link is exercised last.
	table._show()
	assert(table.get_node("%PostGameDismiss").visible)
	table.get_node("%PostGameDismiss").pressed.emit()
	assert(not table.get_node("%PostGameDismiss").visible)
	table._show()
	assert(not table.get_node("%PostGameDismiss").visible, "dismissal survives a refresh")
	# The link: the finished game opens as a recording at an own decision.
	assert(table.app.open_current_recording(0) == "")
	var decisions: Array = JSON.parse_string(table.app.replay_coach())["coach"]["decisions"]
	assert(not decisions.is_empty(), "the finished game has own decisions")
	var prefix := int(decisions[decisions.size() / 2]["prefix"])
	table._post_game_open(prefix)
	await process_frame
	await process_frame
	assert(table.get_node("Replay").visible, "recording window opened")
	var opened: Dictionary = JSON.parse_string(table.app.replay_coach())["coach"]
	assert(table.replay_active and table.replay_index == prefix)
	assert(opened["selected"] != null and int(decisions[int(opened["selected"])]["prefix"]) == prefix, "link selects its decision")
	table._replay_close()
	table.set_process(true)
	await _declaration_note(table)
	table.queue_free()
	await process_frame
	print("Card debrief visual: real finished game, German and English at 1600x1000 and 960x640")
	quit()

# The note right after a poor announcement, from a real game: bid, pick up the
# Skat and announce Null Ouvert. A seed whose bidding leaves the learner out, or
# whose cards make that right, is skipped.
func _declaration_note(table: Node) -> void:
	var view := {}
	for game_seed in range(1, 30):
		table.seed_value = game_seed
		table._start_series()
		view = await _announce_poorly(table)
		if not view.is_empty():
			break
	assert(not view.is_empty(), "no seed led to a noted announcement")
	var last: Dictionary = view["coach"]["last_move"]
	assert(last["lesson"] is Dictionary and last["lesson"].has("GameValue"), str(last))
	table.set_process(false)
	for lang in ["de", "en"]:
		assert(table.texts.load_language(lang))
		for size in [Vector2i(1600, 1000), Vector2i(960, 640)]:
			root.size = size
			root.content_scale_factor = 1.0
			table._show()
			await process_frame
			await process_frame
			var note: Label = table.get_node("%CoachNote")
			var column: ScrollContainer = table.get_node("%CoachColumn")
			assert(note.visible)
			assert(table.coach_answer(note).contains(table._label(last["better"], int(last["bid"]), last["hand_game"])), table.coach_answer(note))
			assert(table.coach_answer(note).contains(table.texts.tr_key("coach-why-announced-ouvert")), table.coach_answer(note))
			assert(not table.coach_answer(note).contains(table.texts.tr_key("coach-section-lesson-review")), table.coach_answer(note))
			assert(not table.coach_answer(note).contains(table.texts.tr_key("coach-lesson-game-value-exception")), table.coach_answer(note))
			assert(not column.get_v_scroll_bar().visible, "coach column scrolls at %s %s" % [size, lang])
			await RenderingServer.frame_post_draw
			if OS.has_environment("GODOT_DEBRIEF_SCREENSHOTS"):
				var shot := OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("declaration-%s-%dx%d.png" % [lang, size.x, size.y])
				assert(root.get_texture().get_image().save_png(shot) == OK)
				# Where the note pages: the rest of it, page by page.
				var next: Button = table.get_node("%CoachNotePages/Next")
				var page := 1
				while next.is_visible_in_tree() and not next.disabled and page < 8:
					next.pressed.emit()
					page += 1
					await process_frame
					await RenderingServer.frame_post_draw
					shot = OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("declaration-%s-%dx%d-page%d.png" % [lang, size.x, size.y, page])
					assert(root.get_texture().get_image().save_png(shot) == OK)
	table.set_process(true)

# The view with the judged announcement, or nothing for an unsuitable game.
func _announce_poorly(table: Node) -> Dictionary:
	var deadline := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await process_frame
		assert(not table.failed, table.get_node("%Status").text)
		var view: Dictionary = JSON.parse_string(table.app.view())
		var last = view["coach"]["last_move"]
		if last is Dictionary and last["action"] is Dictionary and last["action"].has("Announce"):
			if last["note"] == null or str(last["note"]) == "Computing" or view["coach"]["pending"] != null:
				if view["coach"]["pending"] != null:
					table._act("ProceedAnyway")
				continue
			if last.get("better") == null:
				return {}
			# The counts of the hand are shown until its advice arrives.
			if last["why"].has("Advice"):
				return view
			continue
		if view["opponent_to_move"]:
			continue
		if view["coach"]["pending"] != null:
			table._act("ProceedAnyway")
			continue
		var legal: Array = view["legal_actions"]
		if view["can_next_game"] or view["series_finished"]:
			return {}
		if legal.is_empty():
			continue
		var choice: Variant = legal[0]
		for action in legal:
			if view["phase"] == "Reizen" and str(action) != "Pass":
				choice = action
				break
			if str(action) == "TakeSkat":
				choice = action
			if action is Dictionary and action.has("Announce") and str(action["Announce"]["game"]) == "Null" and action["Announce"]["ouvert"]:
				choice = action
		table._act({"Act": choice})
	assert(false, "no announcement and no game end within two minutes")
	return {}

func _pre_play_announcement(grand: bool) -> Dictionary:
	return {"game": "Grand" if grand else {"Farbe": "Kreuz"}, "schneider": false, "schwarz": false, "ouvert": false}

# Synthetic advice of the same shape as `PrePlayAdvice` on the wire.
func _pre_play_review(_context: Dictionary) -> Dictionary:
	var bid_advice := {"seat": "Vorhand", "game": {"Farbe": "Karo"}, "hand": false, "limit": 27, "spitzen": {"mit": false, "count": 1},
		"trumpf": 5, "standing": 3, "losers": 48, "reason": {"PickupGap": "Pik"}, "win_percent": 55, "other_mode_percent": 41,
		"weak": false, "close": null, "counting_differs": false, "partial": false, "samples": 32}
	var hand_advice := bid_advice.duplicate()
	hand_advice["game"] = "Grand"
	hand_advice["hand"] = true
	hand_advice["limit"] = 48
	hand_advice["reason"] = "HandEnough"
	hand_advice["losers"] = 0
	var declaration := {"seat": "Vorhand", "announcement": _pre_play_announcement(true), "hand": false, "bid": 24, "value_low": 48, "value_high": 72,
		"overbid_percent": 0, "spitzen": {"mit": true, "count": 3}, "trumpf": 4, "standing": 15, "losers": 48,
		"reason": {"Grand": {"jacks": 3, "aces": 2}}, "win_percent": 81, "plain_percent": null, "weak": false, "other": null, "partial": false, "samples": 32}
	var over := {"tricks": [], "action": {"Bid": 33}, "bid": 30, "hand_game": null}
	var hand := {"tricks": [], "action": "TakeSkat", "bid": 24, "hand_game": null}
	var declare := {"tricks": [], "action": {"Announce": _pre_play_announcement(false)}, "bid": 24, "hand_game": false}
	return {"analysed": 9, "clear": 3, "items": [
		{"actions": 2, "context": over, "alternative": "Pass", "advice": {"Bidding": bid_advice}, "detector": "bid-over-limit", "cost": 31.0},
		{"actions": 6, "context": hand, "alternative": "Hand", "advice": {"Bidding": hand_advice}, "detector": "hand-missed", "cost": 12.5},
		{"actions": 8, "context": declare, "alternative": {"Announce": _pre_play_announcement(true)}, "advice": {"Declaration": declaration},
			"detector": "declaration-game", "cost": 22.0}]}

# A hand that loses either way, with the longest loser lists: Hand played
# instead of picking up, and Schwarz announced on top.
func _weak_review() -> Dictionary:
	var review := _pre_play_review({})
	var hand: Dictionary = review["items"][1]
	hand["detector"] = "hand-unneeded"
	hand["context"] = {"tricks": [], "action": "Hand", "bid": 24, "hand_game": null}
	hand["alternative"] = "TakeSkat"
	var bidding: Dictionary = hand["advice"]["Bidding"]
	bidding["weak"] = true
	bidding["hand"] = false
	bidding["losers"] = 127
	var declare: Dictionary = review["items"][2]
	declare["context"]["action"]["Announce"]["schwarz"] = true
	declare["advice"]["Declaration"]["weak"] = true
	declare["advice"]["Declaration"]["losers"] = 127
	return {"analysed": 9, "clear": 2, "items": [hand, declare]}
