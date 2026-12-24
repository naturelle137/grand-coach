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
var error_text := ""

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
	var bar := HFlowContainer.new()
	bar.name = "Bar"
	box.add_child(bar)
	for entry in [["Undo", _undo], ["New", _restart], ["Save", _save], ["Review", _review], ["Close", close]]:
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
	table.get_node("Layout").hide()
	show()
	refresh()
	buttons["Close"].grab_focus.call_deferred()

func close() -> void:
	hide()
	table.get_node("Layout").show()
	table.get_node("%RecordingFiles/EnterGame").grab_focus.call_deferred()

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
	sequence = false
	seat = "Vorhand"
	kontra_re = table.kontra_re
	toggles = {"schneider": false, "schwarz": false, "ouvert": false}
	error_text = ""
	refresh()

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
	if _answer(table.app.entry_start(JSON.stringify(seat), JSON.stringify(chosen), kontra_re)):
		history = []
		picks = []

# One click: one step, followed by the steps that leave no choice.
func _step(action: Variant) -> void:
	if view.is_empty() or view["expected"] == null:
		return
	var step := {"seat": view["expected"], "action": action}
	if _answer(table.app.entry_step(JSON.stringify(step))):
		history.append(1)
		picks = []
		_forced_steps()
	refresh()

# Another player's discard carries no choice; neither does a single card left.
func _forced_steps() -> void:
	for _n in range(40):
		if view["expected"] == null:
			return
		var action: Variant = null
		if view["phase"] == "Druecken" and view["expected"] != view["learner"]:
			action = {"Discard": null}
		elif view["phase"] == "Spiel" and view["legal"].is_empty() and view["playable"].size() == 1:
			action = {"Play": view["playable"][0]}
		else:
			return
		if not _answer(table.app.entry_step(JSON.stringify({"seat": view["expected"], "action": action}))):
			return
		history[-1] += 1

func _bid_result(value: int) -> void:
	if result_declarer < 0:
		error_text = table.texts.tr_key("godot-entry-pick-declarer")
	elif _answer(table.app.entry_bid_result(JSON.stringify(_seat_of(result_declarer)), value)):
		history.append(1)
	refresh()

func _undo() -> void:
	error_text = ""
	if not picks.is_empty():
		picks.pop_back()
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
	if view.is_empty():
		if card in chosen:
			chosen.erase(card)
		else:
			chosen.append(card)
			if chosen.size() == 10:
				_start()
		refresh()
		return
	match str(view["phase"]):
		"SkatAufnahme", "Druecken":
			if view["expected"] != view["learner"]:
				return
			if card in picks:
				picks.erase(card)
			else:
				picks.append(card)
			error_text = ""
			if picks.size() == 2:
				var pair := picks.duplicate()
				picks = []
				_step({"TakeSkat": pair} if view["phase"] == "SkatAufnahme" else {"Discard": pair})
			else:
				refresh()
		"Spiel", "Beendet":
			if view["expected"] == null:
				error_text = table.app.entry_error_text(table.texts.language, table.deck == "german", JSON.stringify("GameOver"))
				refresh()
			else:
				_step({"Play": card})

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
	var schwarz: bool = toggles["schwarz"]
	var ouvert: bool = toggles["ouvert"]
	# Above Null, Ouvert announces Schwarz, and Schwarz announces Schneider.
	if ouvert and not (game is String and game == "Null"):
		schwarz = true
	_step({"Announce": {"game": game, "schneider": toggles["schneider"] or schwarz, "schwarz": schwarz, "ouvert": ouvert}})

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
	buttons["Review"].text = tr.call("godot-entry-review" if not view.is_empty() and view["phase"] == "Beendet" else "godot-entry-review-partial")
	buttons["Close"].text = tr.call("godot-entry-close")
	buttons["Undo"].disabled = view.is_empty() and chosen.is_empty()
	var reviewable: bool = not view.is_empty() and view["steps"] > 0 and view["phase"] != "Eingepasst"
	buttons["Save"].disabled = not reviewable
	buttons["Review"].disabled = not reviewable
	table._clear(controls)
	table._clear(bids)
	table._clear(grid)
	table._clear(bottom)
	bids.visible = false
	grid.visible = false
	if view.is_empty() or view["steps"] == 0:
		_label(tr.call("godot-entry-seat"))
		for value in SEATS:
			_choice(table._seat_name(value), "Seat" + value, _set_seat.bind(value), seat == value)
		var kontra := CheckBox.new()
		kontra.name = "Kontra"
		kontra.text = tr.call("option-kontra-re")
		kontra.button_pressed = kontra_re
		kontra.toggled.connect(_set_kontra)
		controls.add_child(kontra)
	var phase := "" if view.is_empty() else str(view["phase"])
	var expected: int = -1 if view.is_empty() or view["expected"] == null else _player_of(view["expected"])
	var cards := true
	match phase:
		"":
			prompt.text = tr.call("godot-entry-hand", {"count": chosen.size()})
		"Reizen":
			cards = false
			prompt.text = _bidding(tr, expected)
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
			_announcements(tr)
		"Spiel":
			var tricks: Array = view["tricks"]
			var trick := tricks.size() if not tricks.is_empty() and tricks[-1].size() < 3 else tricks.size() + 1
			var calls := {"Kontra": "button-kontra", "KeinKontra": "button-kein-kontra", "Re": "button-re", "KeinRe": "button-kein-re"}
			for action in view["legal"]:
				if action is String and calls.has(action):
					_button(tr.call(calls[action]), action, _step.bind(action))
			var only_call: bool = view["playable"].is_empty()
			cards = not only_call
			prompt.text = tr.call("godot-entry-call" if only_call else "godot-entry-play", {"player": _name(expected), "trick": mini(trick, 10)})
		"Beendet":
			cards = false
			prompt.text = tr.call("godot-entry-complete")
		"Eingepasst":
			cards = false
			prompt.text = tr.call("godot-entry-passed-in")
	grid.visible = cards
	if cards:
		_card_grid()
	message.text = error_text
	summary.text = _summary(tr)
	_bottom(tr)
	if focus_name != "":
		var again := find_child(focus_name, true, false)
		if again is Control and again.is_visible_in_tree():
			again.grab_focus()

func _bidding(tr: Callable, expected: int) -> String:
	if view["steps"] == 0:
		_choice(tr.call("godot-entry-result"), "Result", _set_sequence.bind(false), not sequence)
		_choice(tr.call("godot-entry-sequence"), "Sequence", _set_sequence.bind(true), sequence)
		for action in view["legal"]:
			if action is Dictionary and action.has("Bid") and not action["Bid"] in bid_values:
				bid_values.append(action["Bid"])
		bid_values.sort()
	bids.visible = true
	var legal := {}
	for action in view["legal"]:
		if action is Dictionary and action.has("Bid"):
			legal[action["Bid"]] = true
	if not sequence:
		_label(tr.call("godot-entry-declarer"))
		for player in 3:
			_choice(_name(player), "Declarer%d" % player, _set_declarer.bind(player), result_declarer == player)
		for value in bid_values:
			_bid_button(value, _bid_result.bind(value), true)
		return tr.call("godot-entry-bid-result")
	for action in view["legal"]:
		if action is String and action == "Hold":
			_button(tr.call("button-hold", {"value": int(view["bid"])}), "Hold", _step.bind("Hold"))
		elif action is String and action == "Pass":
			_button(tr.call("button-pass"), "Pass", _step.bind("Pass"))
	for value in bid_values:
		_bid_button(value, _step.bind({"Bid": value}), legal.has(value))
	return tr.call("godot-entry-bid-turn", {"player": _name(expected)})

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

func _announcements(tr: Callable) -> void:
	var hand: bool = view["hand_game"] == true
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
func _card_height() -> float:
	return clampf(floorf(size.y * 0.11), 40.0, 108.0)

func _face_button(card: int, height: float) -> TextureButton:
	var node: TextureButton = table._card_node(card, table._card(card))
	node.ignore_texture_size = true
	node.stretch_mode = TextureButton.STRETCH_KEEP_ASPECT_CENTERED
	node.custom_minimum_size = Vector2(floorf(height * 2.0 / 3.0), height)
	return node

func _frame(node: Control) -> void:
	var frame := ReferenceRect.new()
	frame.name = "Frame"
	frame.editor_only = false
	frame.border_color = Color(1.0, 0.85, 0.2)
	frame.border_width = 3.0
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	frame.set_anchors_preset(Control.PRESET_FULL_RECT)
	node.add_child(frame)

# Every card stays clickable; the dimmed ones let the API say why not.
func _card_grid() -> void:
	var played := {}
	var playable := {}
	var own := {}
	var discardable := {}
	var phase := "" if view.is_empty() else str(view["phase"])
	if not view.is_empty():
		for trick in view["tricks"]:
			for play in trick:
				played[play[1]] = true
		for card in view["playable"]:
			playable[card] = true
		for card in view["hand"]:
			own[card] = true
		for card in view["discard_from"]:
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
	return " · ".join(parts)

# The tricks entered so far, one column per trick, one row per player; during
# bidding and announcing the own hand instead.
func _bottom(tr: Callable) -> void:
	if view.is_empty():
		return
	var height := clampf(floorf(size.y * 0.06), 30.0, 60.0)
	if view["tricks"].is_empty() and view["phase"] != "Spiel":
		if not grid.visible:
			var row := HBoxContainer.new()
			row.name = "OwnHand"
			for card in view["hand"]:
				row.add_child(_face_picture(card, _card_height()))
			bottom.add_child(row)
		return
	var rows := GridContainer.new()
	rows.name = "Tricks"
	rows.columns = 11
	bottom.add_child(rows)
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
						cell = _face_picture(plays[index][1], height)
						if index == 0:
							_frame(cell)
			cell.custom_minimum_size = Vector2(floorf(height * 2.0 / 3.0), height)
			cell.name = "Trick%dPlayer%d" % [trick, player]
			rows.add_child(cell)
	if view["derived"] != null:
		var skat: Array[String] = []
		for card in view["derived"]["skat"]:
			skat.append(table._card(card))
		var label := Label.new()
		label.name = "Skat"
		label.text = tr.call("godot-entry-skat", {"cards": ", ".join(skat)})
		bottom.add_child(label)

func _face_picture(card: int, height: float) -> TextureRect:
	var face := TextureRect.new()
	face.texture = table._face(card)
	face.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	face.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	face.custom_minimum_size = Vector2(floorf(height * 2.0 / 3.0), height)
	face.tooltip_text = table._card(card)
	face.accessibility_name = face.tooltip_text
	return face
