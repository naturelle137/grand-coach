# SPDX-License-Identifier: EUPL-1.2
extends Control

# A card drill played on the felt (#870): the position of a card-play theme or
# of an own mistake lies on the table, the learner plays a card from the own
# hand, the trick is played to its end and the coach answers beside it. The
# table is the game's own (a copy of its nodes, filled and laid out by the same
# functions of main.gd); the position and the trick's end come from skat-app.

const STEP := 0.7     # seconds between two cards of the trick
const BETWEEN := 2.0  # between the own line and the better one
const SEATS := ["Vorhand", "Mittelhand", "Hinterhand"]

var host: Control  # main.gd
var flow := preload("res://trick_flow.gd").new()
var kind := ""     # "theme" or "mistakes"
var data: Dictionary = {}
var lines: Array = []  # the lines being shown: [{"line", "card", "label"}]
var at_line := 0
var shown := 0         # cards of the line added to the trick
var wait := 0.0

func setup(main: Control) -> void:
	host = main
	# The game's table, not yet filled: its nodes and scripts, once more.
	var felt_table: Control = host.get_node("%Table").duplicate(Node.DUPLICATE_SCRIPTS | Node.DUPLICATE_GROUPS)
	%Centre.add_child(felt_table)
	_adopt(felt_table)
	felt_table.name = "Table"
	felt_table.unique_name_in_owner = true
	%Felt.material = %Felt.material.duplicate()
	%EndSeries.visible = false
	%Result.visible = false
	# Wrapping, never letter by letter before the first layout.
	%Status.custom_minimum_size.x = 300
	flow.name = "TrickFlow"
	flow.table = self
	add_child(flow)
	# Set here, not only in the scene: the export applies the full-rect preset
	# after the scene's values, so there the layout grew to both sides and a
	# tall first layout pushed the drill out of the window for good.
	$Layout.grow_horizontal = Control.GROW_DIRECTION_END
	$Layout.grow_vertical = Control.GROW_DIRECTION_END
	for player in range(3):
		%Piles.get_node("Pile%d" % player).pressed.connect(flow.show_last)
	%Skip.pressed.connect(_command.bind("Skip"))
	%Next.pressed.connect(_command.bind("Next"))
	%End.pressed.connect(host._training_close)
	%Other.pressed.connect(_compare)
	%Older.toggled.connect(func(_on): _older())
	%DrillCoach.add_theme_stylebox_override("panel", host._coach_panel_style())
	%OlderTricks.add_theme_stylebox_override("panel", host._coach_panel_style())
	resized.connect(_fit)

# Unique names of the copy resolve from this scene.
func _adopt(node: Node) -> void:
	node.owner = self
	if node.unique_name_in_owner:
		node.unique_name_in_owner = true
	for child in node.get_children():
		_adopt(child)

func open(what: String) -> void:
	kind = what
	visible = true
	flow.instant = host.flow.instant
	flow.animate = host.flow.animate
	flow.pause = host.flow.pause
	%Hand.animate = flow.animate
	_load()

func close() -> void:
	visible = false
	lines = []
	flow.forget()

func table_in_front() -> bool:
	return visible

func _face(card: int) -> Texture2D:
	return host._face(card)

# A new position, or the same one after the language or deck changed.
func refresh() -> void:
	_show()

func _view_json() -> String:
	return host.app.theme_view() if kind == "theme" else host.app.mistake_view()

func _command(command: Variant) -> void:
	var json := JSON.stringify(host._integers(command))
	var result: String = host.app.theme_command(json) if kind == "theme" else host.app.mistake_command(json)
	if result != "":
		%Text.text = host.texts.tr_key("focus-unavailable")
		return
	if command is String and command == "Next":
		_load()
		return
	data = JSON.parse_string(_view_json())
	var feedback: Dictionary = data["feedback"]
	var continuation: Variant = feedback["continuation"]
	lines = []
	if continuation is Dictionary:
		var own: bool = continuation["own"] is Dictionary
		lines = [_entry(continuation["own"], feedback["given"], "drill-line-own") if own
			else _entry(continuation["better"], feedback["better"], "drill-line-better")]
	_play()
	if visible:
		%Next.grab_focus.call_deferred()

func _entry(line: Dictionary, card: Variant, label: String) -> Dictionary:
	return {"line": line, "card": int(card), "label": label}

# "Andere Karte zeigen": the own card and the better one, one after the other.
func _compare() -> void:
	var feedback: Dictionary = data["feedback"]
	var continuation: Dictionary = feedback["continuation"]
	lines = [_entry(continuation["own"], feedback["given"], "drill-line-own"),
		_entry(continuation["better"], feedback["better"], "drill-line-better")]
	_play()

func _load() -> void:
	data = JSON.parse_string(_view_json())
	lines = []
	at_line = 0
	shown = 0
	%Older.button_pressed = false
	flow.forget()
	_show()
	_focus_card.call_deferred()

# Starts the lines from the position as it was.
func _play() -> void:
	at_line = 0
	shown = 0
	flow.forget()
	_show()
	_step()
	if flow.instant:
		while not lines.is_empty() and (shown < _added() or at_line + 1 < lines.size()):
			_step()

# Cards the current line adds to the trick.
func _added() -> int:
	return 3 - _lying().size()

func _step() -> void:
	if lines.is_empty():
		return
	if shown < _added():
		shown += 1
		wait = STEP if shown < _added() else BETWEEN
	elif at_line + 1 < lines.size():
		at_line += 1
		shown = 0
		wait = STEP
		flow.forget()
	_show()

func _process(delta: float) -> void:
	# Wrapping plates ask for a great height until they have their width, and
	# the layout does not shrink again by itself.
	var room := size - Vector2(16, 16)
	if visible and not $Layout.size.is_equal_approx(room):
		$Layout.size = room
	if not visible or lines.is_empty() or flow.held() or (shown >= _added() and at_line + 1 >= lines.size()):
		return
	wait -= delta
	if wait <= 0.0:
		_step()

func _player_of(seat: String) -> int:
	return posmod(SEATS.find(seat) - SEATS.find(str(data["position"]["seat"])), 3)

# The position's trick as [{player, card}].
func _lying() -> Array:
	var trick: Dictionary = data["position"]["current_trick"]
	var played := []
	if trick["leader"] == null:
		return played
	for i in range(3):
		if trick["cards"][i] != null:
			played.append({"player": (_player_of(trick["leader"]) + i) % 3, "card": int(trick["cards"][i])})
	return played

func _trick_entries(trick: Dictionary) -> Array:
	var played := []
	for i in range(3):
		played.append({"player": (_player_of(trick["leader"]) + i) % 3, "card": int(trick["cards"][i])})
	return played

# The position as the table functions of main.gd read it.
func _table_view() -> Dictionary:
	var pos: Dictionary = data["position"]
	var tricks: Array = pos["tricks"]
	var current := _lying()
	if not lines.is_empty():
		var line: Dictionary = lines[at_line]["line"]
		var all := _trick_entries(line)
		current = all.slice(0, current.size() + shown)
	var last: Variant = null
	if not tricks.is_empty():
		var trick: Dictionary = tricks.back()
		var augen := 0
		for card in trick["cards"]:
			augen += [0, 0, 0, 10, 2, 3, 4, 11][int(card) % 8]
		last = {"cards": _trick_entries(trick), "winner": _player_of(trick["winner"]), "augen": augen}
	var declarer: Variant = null if pos["declarer"] == null else _player_of(pos["declarer"])
	var players := []
	for player in range(3):
		var seat: String = SEATS[(SEATS.find(str(pos["seat"])) + player) % 3]
		var won := tricks.filter(func(t): return str(t["winner"]) == seat).size()
		var cards := int(pos["hand_sizes"][SEATS.find(seat)])
		if current.any(func(e): return e["player"] == player) and not _lying().any(func(e): return e["player"] == player):
			cards -= 1
		players.append({"player": player, "cards": cards, "tricks": won, "last_call": null,
			"position": host.texts.tr_key("seat-" + seat.to_lower())})
	var open: Variant = null
	if pos["declarer_cards"] != null and declarer != 0:
		var played := current.map(func(e): return e["card"])
		open = host._mask_indices(int(pos["declarer_cards"])).filter(func(c): return not played.has(c))
	return {"config": {"drill": [kind, int(data["number"])]}, "game_number": 0, "practice": false,
		"players": players, "declarer": declarer, "declarer_cards": open, "open_cards": null,
		"contract": pos["contract"], "bid": int(pos["bid"]), "bidding": [], "phase": "Spiel",
		"tricks_played": tricks.size(), "current_trick": current, "last_trick": last}

func _show() -> void:
	if not visible or data.is_empty():
		return
	var tr = host.texts
	var view := _table_view()
	flow.observe(view)
	var table_view: Dictionary = flow.shown(view)
	var settled: bool = data["feedback"] != null
	_bar(settled)
	host._show_cast(self)
	host._show_seats(table_view, self)
	host._show_header(table_view, %ContractHeader)
	_show_hand(view)
	host._fill_trick(%Trick, table_view["current_trick"], func(card: int, label: String) -> Control:
		var node: TextureButton = host._card_node(card, label)
		node.disabled = true
		return node)
	if table_view["current_trick"].size() == 3:
		host._name_trick_cards(%Trick)
	host._show_piles(table_view, self)
	_show_skat(table_view)
	%Status.text = _status(view)
	%Status.visible = %Status.text != ""
	%Status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	%Status.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	%CoachTitle.text = tr.tr_key("coach-panel-title")
	%Text.text = "\n".join(_coach_lines())
	var feedback: Variant = data["feedback"]
	%Other.visible = settled and feedback["continuation"] is Dictionary and feedback["continuation"]["own"] is Dictionary
	%Other.text = tr.tr_key("drill-other")
	%Older.text = tr.tr_key("drill-older")
	%Older.disabled = data["position"]["tricks"].is_empty()
	_older()
	_fit()
	flow.launch()

func _bar(settled: bool) -> void:
	var tr = host.texts
	if kind == "theme":
		var theme_name := ""
		for theme in host.CARD_THEMES:
			if str(data["theme"]) == host._theme_wire(theme[0]):
				theme_name = tr.tr_key(theme[1])
		%Heading.text = tr.tr_key("theme-banner", {"theme": theme_name, "number": int(data["number"]), "count": int(data["count"])})
	else:
		%Heading.text = tr.tr_key("mistakes-banner", {"number": int(data["number"]), "count": int(data["count"])})
	%Skip.text = tr.tr_key("quiz-skip")
	%Skip.visible = not settled
	%Next.text = tr.tr_key("training-next")
	%Next.disabled = not settled
	%End.text = tr.tr_key("drill-end")

# The own hand: before the answer the legal cards are played by click or key;
# after it the better card stands out; the own other card on the felt is dimmed.
func _show_hand(view: Dictionary) -> void:
	var focus := get_viewport().gui_get_focus_owner()
	var focused := str(focus.name) if focus != null and focus.get_parent() == %Hand else ""
	host._clear(%Hand)
	var settled: bool = data["feedback"] != null
	for card in data["hand"]:
		var node: TextureButton = host._card_node(int(card), host._card(int(card)))
		node.disabled = settled or flow.held()
		node.add_child(host._card_shadow())
		if not settled:
			node.pressed.connect(_answer.bind(int(card)))
		%Hand.add_child(node)
	var actions := []
	if not settled:
		for card in data["legal"]:
			actions.append({"Play": int(card)})
	host._mark_legal({"legal_actions": actions, "opponent_to_move": false}, false, %Hand)
	for node in %Hand.get_children():
		if node.is_queued_for_deletion():
			continue
		var card := int(node.name.trim_prefix("Card"))
		if not settled:
			node.disabled = node.disabled or node.get_meta("legal", "") == "illegal"
		elif card != int(data["feedback"]["better"]) and view["current_trick"].any(func(e): return e["card"] == card):
			node.modulate = Color(1, 1, 1, 0.4)
	if settled:
		var better: Array[int] = [int(data["feedback"]["better"])]
		host._mark_recommended(better, %Hand)
	if focused != "":
		_focus_card.call_deferred(focused)

# The hand is rebuilt with every step: the card is looked up when focus moves.
# Without a name the first card that can be played gets it.
func _focus_card(card := "") -> void:
	for node in %Hand.get_children():
		if not node.is_queued_for_deletion() and not node.disabled and (card == "" or str(node.name) == card):
			node.grab_focus()
			return

func _answer(card: int) -> void:
	if data["feedback"] == null and not flow.held():
		_command({"Answer": card})

# The Skat: face up for the declarer who knows it.
func _show_skat(view: Dictionary) -> void:
	host._show_skat(view, self)
	var own: Variant = data["position"]["own_skat"]
	if own == null:
		return
	var cards: Array = host._mask_indices(int(own))
	var backs: Array = %Skat.get_children().filter(func(n): return n is TextureRect and not n.is_queued_for_deletion())
	for i in range(mini(cards.size(), backs.size())):
		backs[i].texture = host._face(cards[i])
		backs[i].tooltip_text = host.texts.tr_key("drill-skat", {"card": host._card(cards[i])})
		backs[i].accessibility_name = backs[i].tooltip_text

# What lies on the felt: which line, that it is an example, who takes it.
func _status(view: Dictionary) -> String:
	var tr = host.texts
	if flow.peek:
		var last: Dictionary = view["last_trick"]
		return tr.tr_key("godot-trick-last-shown", {"who": "you" if int(last["winner"]) == 0 else "other", "player": host._player(int(last["winner"]))})
	if lines.is_empty():
		return tr.tr_key("training-you-lead") if view["current_trick"].is_empty() else ""
	var entry: Dictionary = lines[at_line]
	var line: Dictionary = entry["line"]
	var parts: Array[String] = [tr.tr_key(entry["label"], {"card": host._card(entry["card"])})]
	if true in line["example"]:
		parts.append(tr.tr_key("drill-example"))
	if shown >= _added():
		var winner := _player_of(line["winner"])
		parts.append(tr.tr_key("drill-trick-to", {"who": "you" if winner == 0 else "other",
			"player": host._player(winner), "augen": int(line["augen"])}))
	return " · ".join(parts)

# The coach beside the table: the question, or the answer in at most three
# sentences.
func _coach_lines() -> Array[String]:
	var tr = host.texts
	var feedback: Variant = data["feedback"]
	var out: Array[String] = []
	if feedback == null:
		if data.get("own", false):
			out.append(tr.tr_key("theme-own"))
		out.append(tr.tr_key("theme-question"))
	elif kind == "theme":
		var better: String = host._card(int(feedback["better"]))
		var args := {"better": better}
		var key := "theme-skipped"
		if feedback["given"] != null:
			args["given"] = host._card(int(feedback["given"]))
			key = "theme-correct" if feedback["correct"] else ("theme-close" if feedback["close"] else "theme-other")
		out.append(tr.tr_key(key, args))
		out.append(host._theme_reason(feedback["reason"]) if feedback["null"] == null else host._theme_null(feedback["null"]))
		if feedback["played"] != null:
			_add_if_short(out, tr.tr_key("theme-played", {"card": host._card(int(feedback["played"]))}))
		else:
			_add_if_short(out, tr.tr_key("theme-deciding", {"cards": host._card_list(feedback["deciding"])}))
	else:
		if feedback["given"] == null:
			out.append(tr.tr_key("theme-skipped", {"better": host._card(int(feedback["better"]))}))
		else:
			out.append(tr.tr_key("mistakes-correct" if feedback["correct"] else "mistakes-other",
				{"given": host._card(int(feedback["given"])), "better": host._card(int(feedback["better"]))}))
		out.append(host._card_reason(feedback["reason"]))
		_add_if_short(out, tr.tr_key("theme-played", {"card": host._card(int(feedback["chosen"]))}))
		out.append_array(host._dev_lines(["mistakes-limits"]))
	return out

# The third sentence only where verdict and reason leave room for it.
func _add_if_short(out: Array[String], sentence: String) -> void:
	var ends := RegEx.create_from_string("[.!?](\\s|$)")
	if ends.search_all(" ".join(out)).size() < 3:
		out.append(sentence)

# Older tricks stay hidden until asked for: who led them and who took them.
func _older() -> void:
	%OlderTricks.visible = visible and %Older.button_pressed and not %Older.disabled
	if not %OlderTricks.visible:
		return
	var tr = host.texts
	host._clear(%Grid)
	var tricks: Array = data["position"]["tricks"]
	for number in range(tricks.size()):
		var row := HBoxContainer.new()
		row.name = "Trick%d" % (number + 1)
		var label := Label.new()
		var winner := _player_of(tricks[number]["winner"])
		label.text = "%d. %s" % [number + 1, tr.tr_key("drill-older-winner", {"who": "you" if winner == 0 else "other", "player": host._player(winner)})]
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(label)
		for entry in _trick_entries(tricks[number]):
			var face := TextureRect.new()
			face.name = "Card%d" % entry["card"]
			face.texture = host._face(entry["card"])
			face.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			face.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			face.custom_minimum_size = Vector2(28, 42)
			face.tooltip_text = "%s: %s" % [host._player(entry["player"]), host._card(entry["card"])]
			face.accessibility_name = face.tooltip_text
			row.add_child(face)
		%Grid.add_child(row)
	_place_older.call_deferred()

func _place_older() -> void:
	var over: Rect2 = %Table.get_global_rect()
	%OlderTricks.reset_size()
	var card: Vector2 = %OlderTricks.get_combined_minimum_size()
	%OlderTricks.size = card
	%OlderTricks.global_position = over.position + ((over.size - card) / 2.0).max(Vector2.ZERO)

func _fit() -> void:
	if not visible or host == null:
		return
	var coach_width: float = host._coach_width()
	%DrillCoach.custom_minimum_size.x = coach_width
	%Heading.add_theme_font_size_override("font_size", host._info_font() + 4)
	%CoachTitle.add_theme_font_size_override("font_size", host._info_font() + 2)
	%ContractHeader.add_theme_font_size_override("font_size", host._header_font())
	for label in [%Text, %Status]:
		label.add_theme_font_size_override("font_size", host._info_font())
	host._fit_table(self, host.size.x - 16.0 - coach_width - 4.0)
	# The declarer's open hand is part of the position, however small the window.
	for strip in %SeatRows.find_children("Cards", "HBoxContainer", true, false):
		if strip.get_meta("open"):
			strip.visible = true
	if %OlderTricks.visible:
		_place_older.call_deferred()
