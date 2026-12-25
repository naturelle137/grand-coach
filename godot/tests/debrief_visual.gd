# SPDX-License-Identifier: EUPL-1.2
extends SceneTree

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	OS.set_environment("GRAND_COACH_DATA", ProjectSettings.globalize_path("user://debrief-visual-data"))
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
	for variant in ["card", "pre-play", "weak", "declaration"]:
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
				if variant == "declaration":
					# The note right after the announcement, during the game.
					view["coach"]["debriefing"] = null
					view["coach"]["post_game"] = null
					var advised: Dictionary = _pre_play_review(context)["items"][2]["advice"]
					view["coach"]["last_move"] = {"action": {"Announce": _pre_play_announcement(false)}, "bid": 24, "hand_game": false,
						"note": "ClearlyWeaker", "better": {"Announce": _pre_play_announcement(true)}, "why": {"Advice": advised}}
				table._show_coach_text(view)
				table._debriefing_practice(view["coach"]["debriefing"])
				await process_frame
				await process_frame
				var note: Label = table.get_node("%CoachNote")
				var column: ScrollContainer = table.get_node("%CoachColumn")
				assert(note.visible)
				if variant == "declaration":
					assert(note.text.contains(table._announcement_name(_pre_play_announcement(true), false)), note.text)
					assert(note.text.contains(table._declaration_reason(_pre_play_review(context)["items"][2]["advice"]["Declaration"])), note.text)
					assert(not column.get_v_scroll_bar().visible, "coach column scrolls at %s %s" % [size, lang])
					await RenderingServer.frame_post_draw
					if OS.has_environment("GODOT_DEBRIEF_SCREENSHOTS"):
						var shot := OS.get_environment("GODOT_DEBRIEF_SCREENSHOTS").path_join("declaration-%s-%dx%d.png" % [lang, size.x, size.y])
						assert(root.get_texture().get_image().save_png(shot) == OK)
					continue
				if variant == "weak":
					# A weak hand still says why the other choice is better.
					assert(note.text.contains(table.texts.tr_key("coach-why-weak-pickup")), note.text)
					assert(note.text.contains(table.texts.tr_key("coach-why-announced-schwarz")), note.text)
				elif variant == "pre-play":
					# Chosen and better bid limit, Hand decision and game, with the
					# losers of the advice and the cost.
					assert(note.text.contains("33") and note.text.contains("27") and note.text.contains(table._game_name({"Farbe": "Karo"})), note.text)
					assert(note.text.contains(table._game_name("Grand")) and not note.text.contains("12.5"), note.text)
					assert(note.text.contains(table._announcement_name(_pre_play_announcement(false), false)), note.text)
					assert(note.text.contains(table._announcement_name(_pre_play_announcement(true), false)), note.text)
					assert(note.text.contains(table._card_list([4, 5])), note.text)
				else:
					assert(note.text.contains(table._card(0)) and note.text.contains(table._card(4)))
					assert(note.text.contains(table.texts.tr_key("coach-card-draw")))
				var links: Node = table.get_node("%PostGameLinks")
				assert(links.visible and links.get_child_count() == (2 if variant == "weak" else 3) and links.get_child(0).size.x <= column.size.x + 1.0)
				assert(table.get_node("%PostGameDismiss").visible)
				assert(not note.text.contains(table.texts.tr_key("coach-debriefing-none")))
				assert(note.size.x <= column.size.x + 1.0, "card review overflows coach column")
				assert(not column.get_v_scroll_bar().visible, "coach column scrolls at %s %s %s" % [size, lang, variant])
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
	table.queue_free()
	await process_frame
	print("Card debrief visual: real finished game, German and English at 1600x1000 and 960x640")
	quit()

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
