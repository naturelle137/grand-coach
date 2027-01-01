# SPDX-License-Identifier: EUPL-1.2
extends PanelContainer

# Entering a real-table game by clicking cards (#795). All rules live in the
# skat-app entry (D-84): every click is one entry step, a refused click shows
# the API's message, and the finished or partial entry opens as a recording.

const SEATS := ["Vorhand", "Mittelhand", "Hinterhand"]
# Skat order inside a suit row: Bube, Ass, Zehn, König, Dame, 9, 8, 7.
const RANK_ORDER := [4, 7, 3, 6, 5, 2, 1, 0]
const DIM := Color(1, 1, 1, 0.35)
const PLAYED := Color(1, 1, 1, 0.15)

var table: Control  # main.gd: faces, texts, names, the replay window
var chosen: Array[int] = []  # own hand while it is being picked
var picks: Array[int] = []  # Skat or discard cards picked so far
var view := {}  # EntryView, empty before the hand is complete
var seat := "Vorhand"
var kontra_re := false
var sequence := false  # bidding as a sequence instead of its result
var result_declarer := -1  # physical player of the bidding result
var history: Array[int] = []  # entry calls per click, so one undo takes one click back
var bid_values: Array = []
var toggles := {"schneider": false, "schwarz": false, "ouvert": false}
# The score sheet before this game (#913): null, or {"totals": [own, left,
# right], "games_after": n}. No step of the game, so undo leaves it.
var series: Variant = null
var error_text := ""
var notice := ""  # said once after a correction
# The correction under way (#829): {} none, {"index": i} a step of the log,
# {"hand": card or -1} a card of the own hand, {"bidding": true}, or
# {"series": [own, left, right, games]} the series score being typed.
var editing := {}

var summary := Label.new()
var prompt := Label.new()
var message := Label.new()
var controls := HFlowContainer.new()
var bids := GridContainer.new()
var grid := GridContainer.new()
var bottom := VBoxContainer.new()
var buttons := {}  # toolbar

func setup(main: Control) -> void:
	table = main
	var margin := MarginContainer.new()
	for side in ["left", "top", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 8)
	add_child(margin)
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 4)
	margin.add_child(box)
	if table.mobile:
		table.Mobile.scroll_page(box)
	var bar := HFlowContainer.new()
	bar.name = "Bar"
	box.add_child(bar)
	for entry in [["Undo", _undo], ["New", _restart], ["Save", _save], ["Series", _edit_series], ["Review", _review], ["Close", close]]:
		var button := Button.new()
		button.name = entry[0]
		button.pressed.connect(entry[1])
		bar.add_child(button)
		buttons[entry[0]] = button
	for pair in [[summary, "Summary"], [prompt, "Prompt"], [message, "Message"]]:
		var label: Label = pair[0]
		label.name = pair[1]
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		box.add_child(label)
	message.add_theme_color_override("font_color", Color(1.0, 0.55, 0.45))
	controls.name = "Controls"
	box.add_child(controls)
	bids.name = "Bids"
	bids.columns = 16
	box.add_child(bids)
	grid.name = "Cards"
	grid.columns = 8
	grid.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	box.add_child(grid)
	bottom.name = "Bottom"
	bottom.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	box.add_child(bottom)
	resized.connect(refresh)

func open() -> void:
	if view.is_empty() and chosen.is_empty():
		kontra_re = table.kontra_re
	error_text = ""
	_cancel_edit()
	table.get_node("Layout").hide()
	show()
	refresh()
	buttons["Close"].grab_focus.call_deferred()

func close() -> void:
	hide()
	table.get_node("Layout").show()
	table.get_node("%EnterGame").grab_focus.call_deferred()

func _unhandled_input(event: InputEvent) -> void:
	if visible and event.is_action_pressed("ui_cancel"):
		close()
		get_viewport().set_input_as_handled()

func _restart() -> void:
	table.app.entry_discard()
	view = {}
	chosen = []
	picks = []
	history = []
	result_declarer = -1
	series = null
	sequence = false
	seat = "Vorhand"
	kontra_re = table.kontra_re
	toggles = {"schneider": false, "schwarz": false, "ouvert": false}
	error_text = ""
	_cancel_edit()
	refresh()

func _cancel_edit() -> void:
	editing = {}
	picks = []
	notice = ""

# Parses an adapter answer; a refusal becomes the shown message.
func _answer(result: String) -> bool:
	var parsed = JSON.parse_string(result)
	if parsed is Dictionary and parsed.has("error"):
		var error = parsed["error"]
		error_text = ""
		if error is Dictionary and error.has("Entry"):
			error_text = table.app.entry_error_text(table.texts.language, table.deck == "german",
				JSON.stringify(table._integers(error["Entry"])))
		if error_text == "":
			error_text = table.texts.tr_key("entry-error-recording")
		return false
	view = table._integers(parsed)
	error_text = ""
	return true

func _start() -> void:
	var hand: Array = chosen if view.is_empty() else view["hand"]
	if _answer(table.app.entry_start(JSON.stringify(seat), JSON.stringify(hand), kontra_re)):
		history = []
		picks = []
		if series != null:
			_send_series()

func _send_series() -> void:
	_answer(table.app.entry_series(JSON.stringify(series)))

func _edit_series() -> void:
	var draft := [0, 0, 0, 0]
	if series != null:
		draft = series["totals"] + [series["games_after"]]
	_edit({"series": draft})

func _series_fields(tr: Callable) -> void:
	var draft: Array = editing["series"]
	var spins: Array[SpinBox] = []
	for index in 4:
		_label((_name(index) if index < 3 else tr.call("godot-entry-series-games")) + ":")
		var spin := SpinBox.new()
		spin.name = "Series%d" % index
		spin.min_value = -99999 if index < 3 else 0
		spin.max_value = 99999 if index < 3 else 99
		spin.value = draft[index]
		# A resize rebuilds the controls: the typed values stay in the draft.
		spin.value_changed.connect(func(value: float): draft[index] = int(value))
		controls.add_child(spin)
		spins.append(spin)
	_button(tr.call("godot-entry-series-apply"), "SeriesApply", func():
		for spin in spins:
			spin.apply()
		_set_series({"totals": draft.slice(0, 3), "games_after": draft[3]}))
	_button(tr.call("godot-entry-series-clear"), "SeriesClear", _set_series.bind(null))

func _set_series(value: Variant) -> void:
	series = value
	_cancel_edit()
	error_text = ""
	if not view.is_empty():
		_send_series()
	refresh()

# The state the controls act on: before the corrected step, or the game's end.
func _shown() -> Dictionary:
	if not editing.has("index"):
		return view
	return table._integers(JSON.parse_string(table.app.entry_view_before(editing["index"])))

# One click: one step or correction, followed by the steps that leave no choice.
func _step(action: Variant) -> void:
	if view.is_empty():
		return
	if editing.has("index"):
		_correct(table.app.entry_replace(editing["index"], JSON.stringify(action)))
		return
	if view["expected"] == null:
		return
	notice = ""
	var step := {"seat": view["expected"], "action": action}
	if _answer(table.app.entry_step(JSON.stringify(step))):
		history.append(1)
		picks = []
		_forced_steps()
	refresh()

# Takes over a changed entry; a refusal leaves the correction open.
func _correct(result: String) -> void:
	var before := _seats()
	if _answer(result):
		history.append(1)
		_cancel_edit()
		_forced_steps()
		var after := _seats()
		for card in after:
			if before.has(card) and before[card] != after[card]:
				notice = table.texts.tr_key("godot-entry-reseated")
	refresh()

# Who played which card.
func _seats() -> Dictionary:
	var seats := {}
	for trick in view["tricks"]:
		for play in trick:
			seats[play[1]] = play[0]
	return seats

# Another player's discard carries no choice; neither does a single card left,
# unless an entered card is still waiting for that place.
func _forced_steps() -> void:
	for _n in range(40):
		if view["expected"] == null:
			return
		var action: Variant = null
		if view["phase"] == "Druecken" and view["expected"] != view["learner"]:
			action = {"Discard": null}
		elif view["blocked"] == null and view["phase"] == "Spiel" and view["legal"].is_empty() and view["playable"].size() == 1:
			action = {"Play": view["playable"][0]}
		else:
			return
		if not _answer(table.app.entry_step(JSON.stringify({"seat": view["expected"], "action": action}))):
			return
		history[-1] += 1

func _bid_result(value: int) -> void:
	notice = ""
	if result_declarer < 0:
		error_text = table.texts.tr_key("godot-entry-pick-declarer")
		refresh()
		return
	var declarer := JSON.stringify(_seat_of(result_declarer))
	if editing.has("bidding"):
		_correct(table.app.entry_replace_bid_result(declarer, value))
		return
	# A bidding taken out keeps later steps; the result brings them back.
	if view["blocked"] != null:
		_correct(table.app.entry_replace_bid_result(declarer, value))
		return
	if _answer(table.app.entry_bid_result(declarer, value)):
		history.append(1)
	refresh()

func _undo() -> void:
	error_text = ""
	notice = ""
	if not picks.is_empty():
		picks.pop_back()
	elif not editing.is_empty():
		_cancel_edit()
	elif view.is_empty():
		if not chosen.is_empty():
			chosen.pop_back()
	elif history.is_empty():
		# Back to picking the own hand; the last card is open again.
		table.app.entry_discard()
		view = {}
		chosen.pop_back()
	else:
		for _n in range(history.pop_back()):
			_answer(table.app.entry_undo())
	refresh()

func _card_pressed(card: int) -> void:
	notice = ""
	if view.is_empty():
		if card in chosen:
			chosen.erase(card)
		else:
			chosen.append(card)
			if chosen.size() == 10:
				_start()
		refresh()
		return
	if editing.has("hand"):
		if card in view["hand"]:
			editing["hand"] = card
			error_text = ""
		elif editing["hand"] >= 0:
			_correct(table.app.entry_replace_hand(editing["hand"], card))
			return
		refresh()
		return
	var shown := _shown()
	match str(shown["phase"]):
		"SkatAufnahme", "Druecken":
			if shown["expected"] != shown["learner"]:
				return
			if card in picks:
				picks.erase(card)
			else:
				picks.append(card)
			error_text = ""
			if picks.size() == 2:
				var pair := picks.duplicate()
				picks = []
				_step({"TakeSkat": pair} if shown["phase"] == "SkatAufnahme" else {"Discard": pair})
			else:
				refresh()
		"Spiel", "Beendet", "Ansage", "Reizen", "Eingepasst":
			if shown["expected"] == null:
				error_text = table.app.entry_error_text(table.texts.language, table.deck == "german", JSON.stringify("GameOver"))
				refresh()
			else:
				_step({"Play": card})

# Opens the correction of one entered step, hand card or the bidding.
func _edit(what: Dictionary) -> void:
	_cancel_edit()
	error_text = ""
	editing = what
	if what.has("bidding"):
		sequence = not view["bid_result_only"]
		result_declarer = -1 if view["declarer"] == null else _player_of(view["declarer"])
	refresh()

func _reopen_bidding() -> void:
	sequence = true
	_correct(table.app.entry_reopen_bidding())

func _set_seat(value: String) -> void:
	seat = value
	if not view.is_empty():
		_start()
	refresh()

func _set_kontra(on: bool) -> void:
	kontra_re = on
	if not view.is_empty():
		_start()
	refresh()

func _announce(game: Variant) -> void:
	# The Schneider and Schwarz boxes only exist in a Hand game.
	var hand: bool = _shown()["hand_game"] == true
	var schneider: bool = hand and toggles["schneider"]
	var schwarz: bool = hand and toggles["schwarz"]
	var ouvert: bool = toggles["ouvert"]
	# Above Null, Ouvert announces Schwarz, and Schwarz announces Schneider.
	if ouvert and not (game is String and game == "Null"):
		schwarz = true
	_step({"Announce": {"game": game, "schneider": schneider or schwarz, "schwarz": schwarz, "ouvert": ouvert}})

func _save() -> void:
	table.entry_save_dialog()

func save_to(path: String) -> String:
	var result: String = table.app.entry_save(path)
	if result == "":
		return ""
	var parsed = JSON.parse_string(result)
	var error = parsed.get("error") if parsed is Dictionary else null
	if error is Dictionary and error.has("Entry"):
		return table.app.entry_error_text(table.texts.language, table.deck == "german", JSON.stringify(table._integers(error["Entry"])))
	return result

func _review() -> void:
	var result: String = table.app.entry_open_review()
	if result != "":
		_answer(result)
		refresh()
		return
	table.show_entered_review()

# Physical player (0 own seat below, 1 left, 2 right) of a skat seat.
func _player_of(skat_seat: String) -> int:
	var learner: String = view["learner"] if not view.is_empty() else seat
	return posmod(SEATS.find(skat_seat) - SEATS.find(learner), 3)

func _seat_of(player: int) -> String:
	var learner: String = view["learner"] if not view.is_empty() else seat
	return SEATS[(SEATS.find(learner) + player) % 3]

func _name(player: int) -> String:
	return table.texts.tr_key(["player-human", "player-left", "player-right"][player])

func _button(text: String, node_name: String, action: Callable, pressed := false) -> Button:
	var button := Button.new()
	button.name = node_name
	button.text = text
	button.toggle_mode = pressed
	button.button_pressed = pressed
	button.pressed.connect(action)
	controls.add_child(button)
	return button

func _choice(text: String, node_name: String, action: Callable, active: bool) -> void:
	var button := _button(text, node_name, action, active)
	button.toggle_mode = true
	button.set_pressed_no_signal(active)

func _label(text: String) -> void:
	var label := Label.new()
	label.text = text
	controls.add_child(label)

func refresh() -> void:
	if table == null or not visible:
		return
	var focus := get_viewport().gui_get_focus_owner()
	var focus_name := str(focus.name) if focus != null and is_ancestor_of(focus) else ""
	var tr := func(key: String, args := {}) -> String: return table.texts.tr_key(key, args)
	buttons["Undo"].text = tr.call("godot-entry-undo")
	buttons["New"].text = tr.call("godot-entry-new")
	buttons["Save"].text = tr.call("godot-entry-save")
	buttons["Series"].text = tr.call("godot-entry-series")
	buttons["Review"].text = tr.call("godot-entry-review" if not view.is_empty() and view["phase"] == "Beendet" else "godot-entry-review-partial")
	buttons["Close"].text = tr.call("godot-entry-close")
	buttons["Undo"].disabled = view.is_empty() and chosen.is_empty()
	var reviewable: bool = not view.is_empty() and view["steps"] > 0 and view["phase"] != "Eingepasst" and view["blocked"] == null
	buttons["Save"].disabled = not reviewable
	buttons["Review"].disabled = not reviewable
	table._clear(controls)
	table._clear(bids)
	table._clear(grid)
	table._clear(bottom)
	bids.columns = clampi(int((table.size.x - 16.0) / 48.0), 6, 16)
	bids.visible = false
	grid.visible = false
	var shown := {} if view.is_empty() else _shown()
	if not editing.has("series") and (view.is_empty() or (view["steps"] == 0 and view["blocked"] == null and editing.is_empty())):
		_label(tr.call("godot-entry-seat"))
		for value in SEATS:
			_choice(table._seat_name(value), "Seat" + value, _set_seat.bind(value), seat == value)
		var kontra := CheckBox.new()
		kontra.name = "Kontra"
		kontra.text = tr.call("option-kontra-re")
		kontra.button_pressed = kontra_re
		kontra.toggled.connect(_set_kontra)
		controls.add_child(kontra)
	var phase := "" if view.is_empty() else str(shown["phase"])
	var expected: int = -1 if view.is_empty() or shown["expected"] == null else _player_of(shown["expected"])
	var cards := true
	# The hand and the bidding have their own correction controls.
	if editing.has("hand") or editing.has("bidding"):
		phase = "Fix"
	if editing.has("series"):
		phase = "Series"
	match phase:
		"":
			prompt.text = tr.call("godot-entry-hand", {"count": chosen.size()})
		"Reizen":
			cards = false
			prompt.text = _bidding(tr, shown, expected)
		"SkatAufnahme":
			cards = expected == 0
			prompt.text = tr.call("godot-entry-skat-own" if expected == 0 else "godot-entry-skat-other", {"player": _name(expected)})
			_button(table.texts.tr_key("godot-entry-hand-game"), "Hand", _step.bind("Hand"))
			if expected != 0:
				_button(tr.call("godot-entry-took-skat"), "TakeSkat", _step.bind({"TakeSkat": null}))
		"Druecken":
			prompt.text = tr.call("godot-entry-discard")
		"Ansage":
			cards = false
			prompt.text = tr.call("godot-entry-announce", {"player": _name(expected)})
			_announcements(tr, shown)
		"Spiel":
			var tricks: Array = shown["tricks"]
			var trick := tricks.size() if not tricks.is_empty() and tricks[-1].size() < 3 else tricks.size() + 1
			var calls := {"Kontra": "button-kontra", "KeinKontra": "button-kein-kontra", "Re": "button-re", "KeinRe": "button-kein-re"}
			for action in shown["legal"]:
				if action is String and calls.has(action):
					_button(tr.call(calls[action]), action, _step.bind(action))
			var only_call: bool = shown["playable"].is_empty()
			cards = not only_call
			var key := "godot-entry-call" if only_call else "godot-entry-play"
			prompt.text = tr.call(key + ("-own" if expected == 0 else ""), {"player": _name(expected), "trick": mini(trick, 10)})
		"Beendet":
			cards = false
			prompt.text = tr.call("godot-entry-complete")
		"Eingepasst":
			cards = false
			prompt.text = tr.call("godot-entry-passed-in")
		"Series":
			cards = false
			prompt.text = "%s. %s" % [tr.call("godot-entry-series-title"), tr.call("godot-entry-series-hint")]
			_series_fields(tr)
		"Fix":
			cards = editing.has("hand")
			if cards:
				prompt.text = tr.call("godot-entry-fix-hand") if editing["hand"] < 0 else tr.call("godot-entry-fix-hand-new", {"card": table._card(editing["hand"])})
			else:
				prompt.text = _bidding_fix(tr)
	if editing.has("index"):
		prompt.text = tr.call("godot-entry-fixing", {"prompt": prompt.text})
	grid.visible = cards
	if cards:
		_card_grid(shown)
	_corrections(tr)
	message.text = _message(tr)
	# Red for what does not fit, plain for a hint.
	var wrong: bool = error_text != "" or (not view.is_empty() and view["blocked"] != null and editing.is_empty() and not view["blocked"]["waiting"])
	message.add_theme_color_override("font_color", Color(1.0, 0.55, 0.45) if wrong else Color(1.0, 0.87, 0.55))
	summary.text = _summary(tr)
	_bottom(tr)
	if focus_name != "":
		var again := find_child(focus_name, true, false)
		if again is Control and again.is_visible_in_tree():
			again.grab_focus()

# The buttons that open a correction, and those for kept steps.
func _corrections(tr: Callable) -> void:
	if view.is_empty() and not editing.has("series"):
		return
	if not editing.is_empty():
		_button(tr.call("godot-entry-cancel"), "Cancel", func():
			_cancel_edit()
			error_text = ""
			refresh())
		return
	if view["blocked"] != null:
		_button(tr.call("godot-entry-remove-step"), "RemoveKept", func(): _correct(table.app.entry_remove(int(view["log"].size()))))
		_button(tr.call("godot-entry-drop-kept", {"count": int(view["blocked"]["kept"])}), "DropKept", func(): _correct(table.app.entry_drop_kept()))
	_label(tr.call("godot-entry-change"))
	_button(tr.call("godot-entry-change-hand"), "EditHand", _edit.bind({"hand": -1}))
	var found := {}
	var calls := []
	for index in view["log"].size():
		var action: Variant = view["log"][index]["action"]
		if action is String:
			if action == "Hand":
				found["skat"] = index
			elif action in ["Kontra", "Re"]:
				calls.append([action, index])
		elif action.has("TakeSkat"):
			found["skat"] = index
		elif action.has("Discard") and action["Discard"] != null:
			found["discard"] = index
		elif action.has("Announce"):
			found["announce"] = index
	if view["declarer"] != null or view["steps"] > 0:
		_button(tr.call("godot-entry-change-bidding"), "EditBidding", _edit.bind({"bidding": true}))
	for entry in [["skat", "EditSkat"], ["discard", "EditDiscard"], ["announce", "EditAnnounce"]]:
		if found.has(entry[0]):
			_button(tr.call("godot-entry-change-" + entry[0]), entry[1], _edit.bind({"index": found[entry[0]]}))
	for call in calls:
		var index: int = call[1]
		_button(tr.call("godot-entry-remove-call", {"call": tr.call("button-" + str(call[0]).to_lower())}), "Remove" + str(call[0]),
			func(): _correct(table.app.entry_remove(index)))

func _message(tr: Callable) -> String:
	if error_text != "" or view.is_empty():
		return error_text
	var block: Variant = view["blocked"]
	if block != null and editing.is_empty():
		if block["waiting"]:
			return tr.call("godot-entry-kept-waiting", {"count": int(block["kept"])})
		# A step the corrected game no longer has, such as a discard in Hand.
		var error: Variant = block["error"]
		if error is Dictionary and error.has("Rule") and error["Rule"] is Dictionary and error["Rule"].has("UnexpectedAction"):
			return tr.call("godot-entry-kept-superfluous", {"step": _step_name(tr, block), "count": int(block["kept"])})
		var reason: String = table.app.entry_error_text(table.texts.language, table.deck == "german", JSON.stringify(block["error"]))
		return tr.call("godot-entry-kept-broken", {"step": _step_name(tr, block), "reason": reason, "count": int(block["kept"])})
	if notice != "":
		return notice
	if view["kontra_needs_sequence"] and editing.is_empty():
		return tr.call("godot-entry-kontra-sequence")
	return ""

func _step_name(tr: Callable, block: Dictionary) -> String:
	var action: Variant = block["action"]
	if action is Dictionary and action.has("Play"):
		return tr.call("godot-entry-step-card", {"trick": int(block["trick"]), "card": table._card(action["Play"])})
	var kind: String = action if action is String else str(action.keys()[0])
	if kind in ["Kontra", "Re", "KeinKontra", "KeinRe"]:
		return tr.call("button-" + {"Kontra": "kontra", "Re": "re", "KeinKontra": "kein-kontra", "KeinRe": "kein-re"}[kind])
	var key: String = {"Discard": "discard", "Announce": "announce", "Hand": "skat", "TakeSkat": "skat"}.get(kind, "bidding")
	return tr.call("godot-entry-change-" + key)

# Result entries are replaced as a whole, sequences bid by bid.
func _bidding_fix(tr: Callable) -> String:
	bids.visible = true
	if view["bid_result_only"]:
		_result_choices(tr)
		_button(tr.call("godot-entry-enter-sequence"), "EnterSequence", _reopen_bidding)
		return tr.call("godot-entry-fix-result")
	bids.visible = false
	for index in view["log"].size():
		var step: Dictionary = view["log"][index]
		var action: Variant = step["action"]
		var said := ""
		if action is String and action in ["Hold", "Pass"]:
			said = tr.call("godot-entry-held") if action == "Hold" else tr.call("button-pass")
		elif action is Dictionary and action.has("Bid"):
			said = str(int(action["Bid"]))
		else:
			continue
		_button("%s: %s" % [_name(_player_of(step["seat"])), said], "Call%d" % index, _edit.bind({"index": index}))
	return tr.call("godot-entry-fix-call")

func _result_choices(tr: Callable) -> void:
	_label(tr.call("godot-entry-declarer"))
	for player in 3:
		_choice(_name(player), "Declarer%d" % player, _set_declarer.bind(player), result_declarer == player)
	for value in bid_values:
		_bid_button(value, _bid_result.bind(value), true)

func _bidding(tr: Callable, shown: Dictionary, expected: int) -> String:
	if shown["steps"] == 0 and editing.is_empty():
		_choice(tr.call("godot-entry-result"), "Result", _set_sequence.bind(false), not sequence)
		_choice(tr.call("godot-entry-sequence"), "Sequence", _set_sequence.bind(true), sequence)
		for action in shown["legal"]:
			if action is Dictionary and action.has("Bid") and not action["Bid"] in bid_values:
				bid_values.append(action["Bid"])
		bid_values.sort()
	bids.visible = true
	var legal := {}
	for action in shown["legal"]:
		if action is Dictionary and action.has("Bid"):
			legal[action["Bid"]] = true
	if not sequence:
		_result_choices(tr)
		return tr.call("godot-entry-bid-result")
	for action in shown["legal"]:
		if action is String and action == "Hold":
			_button(tr.call("button-hold", {"value": int(shown["bid"])}), "Hold", _step.bind("Hold"))
		elif action is String and action == "Pass":
			_button(tr.call("button-pass"), "Pass", _step.bind("Pass"))
	for value in bid_values:
		_bid_button(value, _step.bind({"Bid": value}), legal.has(value))
	return tr.call("godot-entry-bid-turn-own" if expected == 0 else "godot-entry-bid-turn", {"player": _name(expected)})

# A value that is not legal now stays clickable: the API says why.
func _bid_button(value: int, action: Callable, legal: bool) -> void:
	var button := Button.new()
	button.name = "Bid%d" % value
	button.text = str(value)
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if not legal:
		button.modulate = DIM
	button.pressed.connect(action)
	bids.add_child(button)

func _set_sequence(value: bool) -> void:
	sequence = value
	error_text = ""
	refresh()

func _set_declarer(player: int) -> void:
	result_declarer = player
	error_text = ""
	refresh()

func _announcements(tr: Callable, shown: Dictionary) -> void:
	var hand: bool = shown["hand_game"] == true
	var games := [{"Farbe": "Kreuz"}, {"Farbe": "Pik"}, {"Farbe": "Herz"}, {"Farbe": "Karo"}, "Grand", "Null"]
	for index in games.size():
		var game: Variant = games[index]
		_button(table._game_name(game), "Game%d" % index, _announce.bind(game))
	for key in ["schneider", "schwarz", "ouvert"]:
		if key != "ouvert" and not hand:
			continue
		var box := CheckBox.new()
		box.name = key.capitalize()
		box.text = tr.call("godot-entry-" + key)
		box.button_pressed = toggles[key]
		box.toggled.connect(func(on: bool): toggles[key] = on)
		controls.add_child(box)

# Card height follows the window so that nothing needs scrolling.
func _card_height(columns := 8) -> float:
	# A low window also has to hold the correction row and a two-line message.
	# Measured on the table: this screen grows with content that does not fit.
	var high := table.size.y
	# On a touch screen the page scrolls instead of shrinking the cards.
	var height := clampf(floorf(minf(high * 0.11, (high - 330.0) / 4.0)), 66.0 if table.mobile else 40.0, 108.0)
	return minf(height, _width_limit(columns, 20.0))

# Highest card with which `columns` cards fit side by side.
func _width_limit(columns: int, beside: float) -> float:
	return maxf(floorf(((table.size.x - beside) / columns - 4.0) * 1.5), 36.0)

func _face_button(card: int, height: float) -> TextureButton:
	var node: TextureButton = table._card_node(card, table._card(card))
	node.ignore_texture_size = true
	node.stretch_mode = TextureButton.STRETCH_KEEP_ASPECT_CENTERED
	node.custom_minimum_size = Vector2(floorf(height * 2.0 / 3.0), height)
	return node

func _frame(node: Control, colour := Color(1.0, 0.85, 0.2)) -> void:
	var frame := ReferenceRect.new()
	frame.name = "Frame"
	frame.editor_only = false
	frame.border_color = colour
	frame.border_width = 3.0
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	frame.set_anchors_preset(Control.PRESET_FULL_RECT)
	node.add_child(frame)

# Every card stays clickable; the dimmed ones let the API say why not.
func _card_grid(shown: Dictionary) -> void:
	var played := {}
	var playable := {}
	var own := {}
	var discardable := {}
	var phase := "" if view.is_empty() else str(shown["phase"])
	if editing.has("hand"):
		phase = "Fix"
	if not view.is_empty():
		for trick in shown["tricks"]:
			for play in trick:
				played[play[1]] = true
		for card in shown["playable"]:
			playable[card] = true
		for card in shown["hand"]:
			own[card] = true
		for card in shown["discard_from"]:
			discardable[card] = true
	var height := _card_height()
	for suit in 4:
		for rank in RANK_ORDER:
			var card: int = suit * 8 + rank
			var node := _face_button(card, height)
			node.pressed.connect(_card_pressed.bind(card))
			match phase:
				"":
					if card in chosen:
						_frame(node)
					elif not chosen.is_empty():
						node.modulate = Color(1, 1, 1, 0.75)
				"Fix":
					if own.has(card):
						_frame(node, Color(0.4, 0.9, 1.0) if card == editing["hand"] else Color(1.0, 0.85, 0.2))
				"SkatAufnahme":
					if own.has(card):
						node.modulate = DIM
				"Druecken":
					if not discardable.has(card):
						node.modulate = DIM
				_:
					if played.has(card):
						node.modulate = PLAYED
					elif not playable.has(card):
						node.modulate = DIM
			if card in picks:
				_frame(node)
			grid.add_child(node)

func _summary(tr: Callable) -> String:
	var parts: Array[String] = [tr.call("godot-entry-title"),
		"%s: %s" % [_name(0), table._seat_name(view["learner"] if not view.is_empty() else seat)]]
	if series != null:
		var totals: Array = series["totals"]
		parts.append(tr.call("godot-entry-series-summary", {"own": str(totals[0]), "left": str(totals[1]),
			"right": str(totals[2]), "count": int(series["games_after"])}))
	if view.is_empty():
		return " · ".join(parts)
	if view["declarer"] != null:
		parts.append(tr.call("status-declarer", {"player": _name(_player_of(view["declarer"]))}))
	if view["bid"] > 0:
		parts.append(tr.call("status-bid", {"value": int(view["bid"])}))
	if view["announcement"] != null:
		var a: Dictionary = view["announcement"]
		var hand: bool = view["hand_game"] == true
		parts.append(" · ".join(table._contract_parts(a["game"], hand, a)))
	if view["derived"] != null:
		var skat: Array[String] = []
		for card in view["derived"]["skat"]:
			skat.append(table._card(card))
		parts.append(tr.call("godot-entry-skat", {"cards": ", ".join(skat)}))
	return " · ".join(parts)

# The tricks entered so far, one column per trick, one row per player; during
# bidding and announcing the own hand instead.
func _bottom(tr: Callable) -> void:
	if view.is_empty():
		return
	# Played cards open their correction, so they stay large enough to hit.
	var height := clampf(floorf(table.size.y * 0.066), 36.0, 60.0)
	# A finished game has no card grid above: the tricks take the free height,
	# as far as ten of them fit beside the names.
	if view["phase"] == "Beendet" and editing.is_empty() and view["blocked"] == null and not grid.visible:
		height = clampf(floorf(minf((table.size.y - 280.0) / 3.0 - 4.0, (table.size.x - 170.0) / 10.0 * 1.45)), height, 220.0)
	if view["tricks"].is_empty() and view["phase"] != "Spiel":
		if not grid.visible:
			var row := HBoxContainer.new()
			row.name = "OwnHand"
			for card in view["hand"]:
				row.add_child(_face_picture(card, _card_height(10)))
			bottom.add_child(row)
		return
	height = minf(height, _width_limit(10, 90.0))
	var rows := GridContainer.new()
	rows.name = "Tricks"
	rows.columns = 11
	bottom.add_child(rows)
	var steps := {}  # card -> index in the log
	for index in view["log"].size():
		var action: Variant = view["log"][index]["action"]
		if action is Dictionary and action.has("Play"):
			steps[action["Play"]] = index
	for player in 3:
		var label := Label.new()
		label.text = _name(player)
		rows.add_child(label)
		for trick in 10:
			var cell: Control = Control.new()
			if trick < view["tricks"].size():
				var plays: Array = view["tricks"][trick]
				for index in plays.size():
					if _player_of(plays[index][0]) == player:
						var card: int = plays[index][1]
						var button := _face_button(card, height)
						button.pressed.connect(_edit.bind({"index": steps[card]}))
						cell = button
						if editing.get("index", -1) == steps[card]:
							_frame(cell, Color(0.4, 0.9, 1.0))
						elif index == 0:
							_frame(cell)
			cell.custom_minimum_size = Vector2(floorf(height * 2.0 / 3.0), height)
			cell.name = "Trick%dPlayer%d" % [trick, player]
			rows.add_child(cell)

func _face_picture(card: int, height: float) -> TextureRect:
	var face := TextureRect.new()
	face.texture = table._face(card)
	face.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	face.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	face.custom_minimum_size = Vector2(floorf(height * 2.0 / 3.0), height)
	face.tooltip_text = table._card(card)
	face.accessibility_name = face.tooltip_text
	return face
