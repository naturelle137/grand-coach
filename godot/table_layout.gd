# SPDX-License-Identifier: EUPL-1.2
extends Container

# The Skat table seen from above. The two opponents sit in the upper corners,
# mirrored; the Skat lies at the top centre; the trick lies in the middle of
# the felt; the own hand lies on the felt along the lower edge, with the own
# name plate beneath it. After the game the result lies in the middle instead
# of Skat and trick. Children (by node name): Felt, Cast, SeatRows, Skat,
# Trick, Result, HandArea, Piles. Cast pairs and seat rows are laid out from here, so the
# nodes the logic fills keep their places in the tree.
const GAP := 8.0
const MIN_SEAT := 96.0
const MAX_SEAT := 250.0
# Widths of the result card: below MIN_RESULT it no longer fits between the seats.
const MIN_RESULT := 330.0
const MAX_RESULT := 500.0

# Pixels between control edge and felt edge (shadow, rim and a little padding).
var inset := 30.0

func _cast_pairs() -> Array:
	return $Cast.get_children().filter(func(n): return n is Control and not n.is_queued_for_deletion())

func _seat_rows() -> Array:
	return $SeatRows.get_children().filter(func(n): return n is Control and not n.is_queued_for_deletion())

func _min_of(node: Control) -> Vector2:
	return node.get_combined_minimum_size() if node.visible else Vector2.ZERO

func _pair_height(pair: Control) -> float:
	return pair.get_combined_minimum_size().y if $Cast.visible and pair.visible else 0.0

# A new or moved line has an old width yet and would be measured wrapped letter
# by letter; both keep that height until they are told to measure again.
func _settle_line(row: Control, width: float) -> void:
	var line: Control = row.get_node_or_null("Line")
	if line != null and not is_equal_approx(line.size.x, width):
		line.size.x = width
		line.update_minimum_size()
		row.update_minimum_size()

func _plate_height(pair: Control, row: Control, width: float) -> float:
	row.size.x = width
	_settle_line(row, width)
	return _pair_height(pair) + row.get_combined_minimum_size().y

# Narrowest an opponent's plate can be (the card backs do not wrap).
func _seat_min() -> float:
	var rows := _seat_rows()
	var narrowest := MIN_SEAT
	for seat in [1, 2]:
		if rows.size() > seat:
			narrowest = maxf(narrowest, rows[seat].get_combined_minimum_size().x)
	return narrowest

# Seat width, band height and mode for the current width.
func _plan(width: float) -> Dictionary:
	var trick: Vector2 = _min_of($Trick)
	var skat: Vector2 = _min_of($Skat)
	var centre_w := maxf(trick.x, skat.x)
	var seat_min := _seat_min()
	var seat_w := clampf((width - centre_w - 2.0 * GAP) / 2.0, seat_min, maxf(MAX_SEAT, seat_min))
	var beside := width - 2.0 * seat_w - 2.0 * GAP >= centre_w - 0.5
	if not beside:
		seat_w = clampf((width - GAP) / 2.0, seat_min, maxf(MAX_SEAT, seat_min))
	var band := 0.0
	var pairs := _cast_pairs()
	var rows := _seat_rows()
	for seat in [1, 2]:
		if rows.size() > seat and pairs.size() >= seat:
			band = maxf(band, _plate_height(pairs[seat - 1], rows[seat], seat_w))
	return {"seat_w": seat_w, "beside": beside, "band": band}

func _own_plate_height(width: float) -> float:
	var rows := _seat_rows()
	if rows.is_empty() or not rows[0].visible:
		return 0.0
	rows[0].size.x = width
	_settle_line(rows[0], width)
	return rows[0].get_combined_minimum_size().y

# Where the result goes: between the seats, else below them; where neither
# holds it, the opponents' plates make room. Returns its size and mode.
func _plan_result(inner_w: float, plan: Dictionary, room: float) -> Dictionary:
	var result: Control = $Result
	var between: float = inner_w - 2.0 * plan["seat_w"] - 2.0 * GAP
	var beside := between >= MIN_RESULT
	var width := minf(between if beside else inner_w, MAX_RESULT)
	result.size.x = width
	var height := result.get_combined_minimum_size().y
	var below: bool = not beside and plan["band"] + GAP + height <= room
	return {"size": Vector2(width, height), "beside": beside, "below": below}

func _piles() -> Array:
	return $Piles.get_children() if $Piles.visible else []

func _pile_height() -> float:
	var height := 0.0
	for pile in _piles():
		height = maxf(height, pile.custom_minimum_size.y)
	return height

func _get_minimum_size() -> Vector2:
	var inner_w := maxf(size.x - 2.0 * inset, 1.0)
	var plan := _plan(inner_w)
	var trick: Vector2 = _min_of($Trick)
	var skat: Vector2 = _min_of($Skat)
	# Beside the trick the piles need either room below the plates or, where the
	# plates are tall, above the trick: whichever makes the lower table.
	var pile_h := _pile_height()
	var middle := maxf(plan["band"], trick.y)
	if pile_h > 0.0:
		middle = minf(maxf(plan["band"] + GAP + pile_h, trick.y), maxf(plan["band"], trick.y + GAP + pile_h))
	if not plan["beside"]:
		middle = plan["band"] + GAP + (skat.y + GAP if skat.y > 0.0 else 0.0) + trick.y
	var hand: float = _min_of($HandArea).y
	if $Result.visible:
		var placed := _plan_result(inner_w, plan, 0.0)
		middle = maxf(plan["band"], placed["size"].y) if placed["beside"] else placed["size"].y
	return Vector2(0, 2.0 * inset + middle + hand + _own_plate_height(inner_w) + 3.0 * GAP)

func _notification(what: int) -> void:
	if what == NOTIFICATION_SORT_CHILDREN:
		_sort()

# The plates lie in SeatRows, a plain Control, so Godot does not ask the table
# for its height again when one changes: a line that had no width yet would
# leave the table taller than the window (#906).
func _plate_changed() -> void:
	update_minimum_size()
	queue_sort()

# The result's height follows the wrapping of its lines. Its minimum can drop
# and come back within one frame; Godot then signals no change and the panel
# would keep the lower height (#879), so the table compares them itself.
func _process(_delta: float) -> void:
	var result: Control = $Result
	if result.visible and absf(result.size.y - result.get_combined_minimum_size().y) > 0.5:
		update_minimum_size()
		queue_sort()

func _sort() -> void:
	$Felt.position = Vector2.ZERO
	$Felt.size = size
	var area := Rect2(Vector2(inset, inset), (size - Vector2(2.0 * inset, 2.0 * inset)).max(Vector2.ONE))
	var plan := _plan(area.size.x)
	var seat_w: float = plan["seat_w"]
	var pairs := _cast_pairs()
	var rows := _seat_rows()
	# A plate changes height once its text has wrapped to its width; the piles
	# lie below it.
	for row in rows:
		if not row.minimum_size_changed.is_connected(_plate_changed):
			row.minimum_size_changed.connect(_plate_changed, CONNECT_DEFERRED)
	# Own name plate on the bottom edge, the hand above it.
	var plate_h := _own_plate_height(area.size.x)
	if not rows.is_empty():
		rows[0].position = Vector2(area.position.x, area.end.y - plate_h)
		rows[0].size = Vector2(area.size.x, plate_h)
	var hand: Control = $HandArea
	var hand_h := minf(_min_of(hand).y, maxf(area.size.y - plate_h - GAP, 0.0))
	var hand_top := area.end.y - plate_h - GAP - hand_h
	hand.position = Vector2(area.position.x, hand_top)
	hand.size = Vector2(area.size.x, hand_h)
	# Opponents, mirrored about the vertical axis of the table.
	var band := 0.0
	for seat in [1, 2]:
		if rows.size() <= seat or pairs.size() < seat:
			continue
		var pair: Control = pairs[seat - 1]
		var row: Control = rows[seat]
		var x := area.position.x if seat == 1 else area.end.x - seat_w
		var pair_h := _pair_height(pair)
		row.size = Vector2(seat_w, row.get_combined_minimum_size().y)
		pair.size = Vector2(seat_w, pair_h)
		pair.position = Vector2(x, area.position.y)
		row.position = Vector2(x, area.position.y + pair_h)
		band = maxf(band, pair_h + row.size.y)
	# Mirror images: both opponents' text blocks get the same height.
	if rows.size() > 2:
		var lines: Array = [rows[1].get_node_or_null("Line"), rows[2].get_node_or_null("Line")]
		if lines[0] != null and lines[1] != null:
			var h := maxf(lines[0].get_minimum_size().y, lines[1].get_minimum_size().y)
			for line in lines:
				if not is_equal_approx(line.custom_minimum_size.y, h):
					line.custom_minimum_size.y = h
					queue_sort.call_deferred()
	var result_shown: bool = $Result.visible
	var placed := {}
	if result_shown:
		placed = _plan_result(area.size.x, plan, hand_top - GAP - area.position.y)
	# The seats keep their places unless the result needs their room.
	var seats_shown: bool = not result_shown or placed["beside"] or placed["below"]
	$Cast.modulate.a = 1.0 if seats_shown else 0.0
	for seat in [1, 2]:
		if rows.size() > seat:
			rows[seat].modulate.a = 1.0 if seats_shown else 0.0
	if result_shown:
		var result: Control = $Result
		var card: Vector2 = placed["size"]
		var from := area.position.y + (band + GAP if placed["below"] else 0.0)
		var y := from + maxf((hand_top - GAP - from - card.y) / 2.0, 0.0)
		result.position = Vector2(area.position.x + (area.size.x - card.x) / 2.0, y)
		result.size = card
	# Skat and trick in the middle column, centred on the table's axis.
	var trick: Control = $Trick
	var skat: Control = $Skat
	var skat_size := _min_of(skat)
	var trick_size := _min_of(trick)
	var top := area.position.y
	var bottom := hand_top - GAP
	var cx := area.position.x + area.size.x / 2.0
	var pile_h := _pile_height()
	var crowded: bool = pile_h > 0.0 and plan["beside"] and top + float(plan["band"]) + GAP + pile_h > bottom + 0.5
	var room := true
	if plan["beside"]:
		# Crowded piles lie above the trick, one on each side of the Skat.
		var upper := maxf(skat_size.y if skat.visible else 0.0, pile_h if crowded else 0.0)
		var column := trick_size.y + (upper + GAP if skat.visible else 0.0)
		room = column <= bottom - top + 0.5
		# The Skat lies at the top, the trick in the middle of the felt, as far
		# as the hand below leaves room.
		var above := top
		if skat.visible and room:
			skat.position = Vector2(cx - skat_size.x / 2.0, top)
			above += upper + GAP
		elif crowded:
			above += pile_h + GAP
		var y := clampf((size.y - trick_size.y) / 2.0, above, maxf(bottom - trick_size.y, above))
		trick.position = Vector2(cx - trick_size.x / 2.0, y)
	else:
		var y := top + band + GAP
		if skat.visible:
			skat.position = Vector2(cx - skat_size.x / 2.0, y)
			y += skat_size.y + GAP
		y += maxf((bottom - y - trick_size.y) / 2.0, 0.0)
		trick.position = Vector2(cx - trick_size.x / 2.0, y)
	skat.size = skat_size
	skat.modulate.a = 1.0 if room else 0.0
	trick.size = trick_size
	# Each pile lies before its player: the opponents' below their plates, the
	# own one beside the trick above the hand.
	$Piles.position = Vector2.ZERO
	$Piles.size = size
	for player in range($Piles.get_child_count()):
		var pile: Control = $Piles.get_child(player)
		var pile_size := pile.custom_minimum_size
		var x: float = [minf(trick.position.x + trick_size.x + GAP, area.end.x - pile_size.x), area.position.x, area.end.x - pile_size.x][player]
		var y: float = bottom - pile_size.y if player == 0 else minf(top + band + GAP, bottom - pile_size.y)
		if not plan["beside"]:
			# Below the plates: the opponents' piles level with the top of the
			# trick, the own one level with its foot.
			x = [area.end.x - pile_size.x, area.position.x, area.end.x - pile_size.x][player]
			y = trick.position.y + (trick_size.y - pile_size.y if player == 0 else 0.0)
		elif crowded:
			# The opponents' piles above the trick, the own one in the free lower
			# right corner of the trick's triangle.
			var card := trick_size.x / 2.5
			x = [trick.position.x + 1.75 * card + 1.0, trick.position.x, trick.position.x + trick_size.x - pile_size.x][player]
			y = trick.position.y + trick_size.y - pile_size.y if player == 0 else top
		pile.position = Vector2(x, y)
		pile.size = pile_size
	# Seat heights may change once their width is known; settle next frame.
	if absf(band - float(get_meta("band", 0.0))) > 0.5:
		set_meta("band", band)
		update_minimum_size.call_deferred()
		queue_sort.call_deferred()
