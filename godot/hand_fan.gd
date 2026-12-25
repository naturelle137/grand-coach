# SPDX-License-Identifier: EUPL-1.2
extends Container

# The own hand lying on the felt: a row of overlapping cards on a shallow arc,
# each tilted a little. Enabled cards rise under the pointer. The cards stay
# ordinary child buttons, so hit tests, focus and accessibility are the
# controls' own.
const MAX_TILT := 6.0
const ARC := 8.0
const LIFT := 10.0
const PAD := 16.0   # the tilted outer cards stay on the felt
const MIN_VISIBLE := 0.34   # fraction of a card that stays visible when overlapped

var lifts := {}
var animate := true
var reserve := Vector2.ZERO  # card size whose room stays without cards

func _ready() -> void:
	child_entered_tree.connect(_child_entered)
	for child in get_children():
		_child_entered(child)

func _child_entered(child: Node) -> void:
	if child is BaseButton and not child.mouse_entered.is_connected(_hover.bind(child, true)):
		child.mouse_entered.connect(_hover.bind(child, true))
		child.mouse_exited.connect(_hover.bind(child, false))
		child.focus_entered.connect(_hover.bind(child, true))
		child.focus_exited.connect(_hover.bind(child, false))

func _hover(child: Control, on: bool) -> void:
	if not is_instance_valid(child) or (on and child is BaseButton and child.disabled):
		return
	if not animate:
		_set_lift(LIFT if on else 0.0, child)
		return
	var tween := child.create_tween()   # ends with the card when the hand is rebuilt
	tween.tween_method(_set_lift.bind(child), float(lifts.get(child, 0.0)), LIFT if on else 0.0, 0.12)

func _set_lift(value: float, child: Control) -> void:
	if is_instance_valid(child):
		lifts[child] = value
		queue_sort()

func _cards() -> Array:
	return get_children().filter(func(c): return c is Control and c.visible and not c.is_queued_for_deletion())

func _card_size() -> Vector2:
	var best := Vector2.ZERO
	for card in _cards():
		best = best.max(card.get_combined_minimum_size())
	return best

func _get_minimum_size() -> Vector2:
	return Vector2(0, maxf(_card_size().y, reserve.y) + ARC + LIFT)

func _notification(what: int) -> void:
	if what != NOTIFICATION_SORT_CHILDREN:
		return
	for key in lifts.keys():
		if not is_instance_valid(key):
			lifts.erase(key)
	var cards := _cards()
	var count := cards.size()
	if count == 0:
		return
	var card := _card_size()
	var step := card.x * 1.06
	if count > 1:
		step = minf(step, maxf((size.x - card.x) / (count - 1), card.x * 0.2))
	var room := maxf(size.x - 2.0 * PAD, card.x)
	if count > 1:
		step = minf(step, maxf((room - card.x) / (count - 1), card.x * 0.2))
	var total := card.x + step * (count - 1)
	var left := (size.x - total) / 2.0
	var half := (count - 1) / 2.0
	var spread := minf(MAX_TILT, 0.9 * count)
	for i in range(count):
		var node: Control = cards[i]
		var t := (i - half) / maxf(half, 1.0)
		node.size = card
		node.pivot_offset = Vector2(card.x / 2.0, card.y * 2.2)
		node.rotation = deg_to_rad(spread * t)
		# The coach's recommended card (#755) stays raised.
		var lift := maxf(float(lifts.get(node, 0.0)), LIFT if node.has_meta("recommended") else 0.0)
		node.position = Vector2(left + step * i, LIFT + ARC * t * t - lift)
