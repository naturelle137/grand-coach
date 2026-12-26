# SPDX-License-Identifier: EUPL-1.2
extends Control

# The course of a trick as at a real table (#831): a played card moves from its
# seat into the trick, the finished trick stays until a click or a short time,
# then goes to the winner's pile, and the pile of the last trick shows it again.
# The game in skat-app has already moved on; this only delays what is shown and
# holds back the opponents meanwhile. It is the overlay the moving cards fly on.

const PAUSES := [1.0, 2.0, 4.0, 0.0]  # seconds; 0 = until the learner clicks
const PLAY_TIME := 0.25
const COLLECT_TIME := 0.35
# A click that follows the previous one faster than this is the same quick
# clicking: it neither takes the trick away nor plays a card.
const GUARD := 0.35

var table: Node
var pause := 2.0
var animate := true
var instant := false  # test harnesses: no pause, no movement

var hold := {}  # {"age": seconds} while a finished trick lies on the felt
var peek := false  # the last trick is shown again
var flights: Array = []
var winner := -1  # winner of the finished trick still on its way to the pile
var _game := ""
var _tricks := 0
var _cards: Array = []  # the trick in progress as last shown
var _new: Array = []  # cards to fly in after the next rebuild
var _guard_until := 0

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)

# The finished trick or the last one lies on the felt instead of the game's.
func held() -> bool:
	return not hold.is_empty() or peek

# The opponents wait while anything of a trick is still being shown.
func busy() -> bool:
	return held() or not flights.is_empty()

# Another session is shown: what was on the felt does not lead into it.
func forget() -> void:
	_reset()
	_game = ""

# Called before the table is rebuilt: what changed since it was last shown.
func observe(view: Dictionary) -> void:
	var game := JSON.stringify([view["config"], view["game_number"], view["practice"]])
	var tricks := int(view["tricks_played"])
	var current: Array = view["current_trick"]
	var last: Variant = view["last_trick"]
	var played: Array = []
	if game != _game:
		_reset()
	elif tricks == _tricks + 1 and _cards.size() == 2 and last is Dictionary and last["cards"].slice(0, 2) == _cards:
		_reset()
		if not instant:
			hold = {"age": 0.0}
			winner = int(last["winner"])
			played = last["cards"].slice(2)
	elif tricks == _tricks and current.size() == _cards.size() + 1 and current.slice(0, _cards.size()) == _cards:
		# The next card lands: a trick still being collected is in its pile.
		_reset()
		played = current.slice(_cards.size())
	elif tricks != _tricks or current != _cards:
		_reset()
	_game = game
	_tricks = tricks
	_cards = current
	if animate and not instant:
		for entry in played:
			var origin := _origin(int(entry["player"]), int(entry["card"]))
			if not origin.is_empty():
				_new.append({"card": int(entry["card"]), "from": origin})

# The view the table draws: while a trick is held or shown again, its cards
# stand in the middle, and the end of the game waits until they are gone.
func shown(view: Dictionary) -> Dictionary:
	if not held() or not view["last_trick"] is Dictionary:
		return view
	var result := view.duplicate(true)
	result["current_trick"] = view["last_trick"]["cards"]
	if not hold.is_empty():
		result["phase"] = "Spiel"
		result["tricks_played"] = int(view["tricks_played"]) - 1
		result["end_skat"] = null
		result["result"] = null
		result["series_finished"] = false
		result["series_result"] = null
		for info in result["players"]:
			if int(info["player"]) == winner:
				info["tricks"] = int(info["tricks"]) - 1
	return result

# Tricks in a player's pile: a trick in the air is not yet there (a held one is
# already left out of the shown view).
func pile_count(player: int, tricks: int) -> int:
	return tricks - (1 if winner == player and collecting() else 0)

func collecting() -> bool:
	return flights.any(func(f): return f["collect"])

# Called after the table is rebuilt and laid out.
func launch() -> void:
	for entry in _new:
		_fly(entry["card"], entry["from"], false, PLAY_TIME)
	_new.clear()
	_cover()

# Where a card starts: the own hand, or the opponent's cards (their plate on
# small windows, which show no card backs).
func _origin(player: int, card: int) -> Dictionary:
	if player == 0:
		var node: Control = table.get_node("%Hand").get_node_or_null("Card%d" % card)
		if node != null:
			return {"centre": node.get_global_transform() * (node.size / 2.0), "size": node.size}
	var rows: Node = table.get_node("%SeatRows")
	var row: Control = rows.get_node_or_null("Seat%d" % player)
	if row == null:
		return {}
	var strip: Control = row.get_node_or_null("Cards")
	if strip != null and strip.visible and strip.get_child_count() > 0:
		return _rect_of(strip.get_child(strip.get_child_count() / 2))
	return {"centre": row.get_global_rect().get_center(), "size": Vector2(24, 36)}

func _rect_of(node: Control) -> Dictionary:
	return {"centre": node.get_global_rect().get_center(), "size": node.size}

func _trick_card(card: int) -> Control:
	for node in table.get_node("%Trick").get_children():
		if not node.is_queued_for_deletion() and node.name == "Card%d" % card:
			return node
	return null

func _fly(card: int, from: Dictionary, collect: bool, time: float) -> void:
	var ghost := TextureRect.new()
	ghost.name = "Flight%d" % card
	ghost.texture = table._face(card)
	ghost.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	ghost.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(ghost)
	var flight := {"card": card, "from": from, "collect": collect, "time": time, "at": 0.0, "ghost": ghost}
	flights.append(flight)
	_move(flight)

func _move(flight: Dictionary) -> void:
	var target := {}
	if flight["collect"]:
		var pile: Control = table.get_node("%Piles").get_node("Pile%d" % winner)
		target = {"centre": pile.get_global_rect().get_center(), "size": pile.get_meta("card", Vector2(24, 36))}
	else:
		var node := _trick_card(flight["card"])
		if node == null:
			return
		target = _rect_of(node)
	var t := smoothstep(0.0, 1.0, flight["at"] / flight["time"])
	var ghost: Control = flight["ghost"]
	ghost.size = Vector2(flight["from"]["size"]).lerp(target["size"], t)
	ghost.global_position = Vector2(flight["from"]["centre"]).lerp(target["centre"], t) - ghost.size / 2.0

# A card in flight does not lie in its place yet.
func _cover() -> void:
	var flying := flights.filter(func(f): return not f["collect"]).map(func(f): return "Card%d" % f["card"])
	for node in table.get_node("%Trick").get_children():
		if not node is Panel and not node.is_queued_for_deletion():
			node.modulate.a = 0.0 if flying.has(str(node.name)) else 1.0

# The finished trick goes to its winner.
func release() -> void:
	if hold.is_empty():
		return
	var lying: Array = []
	if animate:
		for node in table.get_node("%Trick").get_children():
			if not node is Panel and not node.is_queued_for_deletion():
				lying.append([int(node.name.trim_prefix("Card")), _rect_of(node)])
	_clear_flights()
	hold = {}
	for entry in lying:
		_fly(entry[0], entry[1], true, COLLECT_TIME)
	table._show()

# Also while the next card is still moving (an opponent who took the trick
# leads at once): it lands, and lies on the felt again afterwards.
func show_last() -> void:
	if held() or collecting():
		return
	_clear_flights()
	peek = true
	table._show()

func _dismiss() -> void:
	if peek:
		peek = false
		table._show()
	elif float(hold["age"]) >= GUARD:
		release()
	else:
		return
	_guard_until = Time.get_ticks_msec() + int(GUARD * 1000.0)

func _reset() -> void:
	hold = {}
	peek = false
	winner = -1
	_new.clear()
	_clear_flights()

func _clear_flights() -> void:
	for flight in flights:
		flight["ghost"].queue_free()
	flights.clear()

# The table is in front: not behind settings, a window or the club game entry.
func _at_table() -> bool:
	return table.get_node("%Table").is_visible_in_tree() and not table.replay_active \
		and not table.training_active and not table.get_node("%Entry").visible

func _process(delta: float) -> void:
	if not _at_table():
		return
	if not hold.is_empty():
		hold["age"] += delta
		if pause > 0.0 and hold["age"] >= pause:
			release()
	if flights.is_empty():
		return
	var collected := false
	for flight in flights.duplicate():
		flight["at"] = minf(flight["at"] + delta, flight["time"])
		_move(flight)
		if flight["at"] >= flight["time"]:
			collected = collected or flight["collect"]
			flight["ghost"].queue_free()
			flights.erase(flight)
	_cover()
	if collected and not collecting():
		table._show()

# A click on the table, or Enter/Space/Escape there, takes the shown trick away
# and does nothing else.
func _input(event: InputEvent) -> void:
	var click: bool = event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT
	var felt: Control = table.get_node("%Table")
	if click and not (_at_table() and felt.get_global_rect().has_point(event.global_position)):
		return
	if not held():
		if click and Time.get_ticks_msec() < _guard_until:
			get_viewport().set_input_as_handled()
		return
	if not click:
		if not (event is InputEventKey and event.pressed and _at_table()):
			return
		if not (event.is_action("ui_accept") or event.is_action("ui_cancel")):
			return
		var focus := get_viewport().gui_get_focus_owner()
		if focus != null and not felt.is_ancestor_of(focus):
			return
	get_viewport().set_input_as_handled()
	if click or not event.echo:
		_dismiss()
