# SPDX-License-Identifier: EUPL-1.2
extends Container

# Coach, table and side sections: columns side by side, where the table takes
# the width the others leave; in an upright window rows one below the other.
# The rows share the height there is and ask for none of their own, so a text
# that grows never pushes another row off the window.
const GAP := 4.0
const LEAST_COACH := 72.0
const LEAST_SIDE := 40.0

var vertical := false:
	set(value):
		if vertical != value:
			vertical = value
			update_minimum_size()
			queue_sort()
# Rows: the height the coach keeps while the side sections grow, and the most they take.
var coach_height := 120.0
var side_height := 300.0

func _shown() -> Array:
	return get_children().filter(func(part): return part is Control and part.visible)

func _get_minimum_size() -> Vector2:
	if vertical:
		return Vector2.ZERO
	var least := Vector2.ZERO
	for part in _shown():
		var need: Vector2 = part.get_combined_minimum_size()
		least = Vector2(least.x + floorf(need.x), maxf(least.y, need.y))
	return least + Vector2(GAP * maxi(_shown().size() - 1, 0), 0)

# Heights of coach, table and side sections.
func _heights() -> Array[float]:
	var room := size.y - 2.0 * GAP
	var table: float = %Centre.get_combined_minimum_size().y
	var side := minf(%SideItems.get_combined_minimum_size().y, side_height)
	side = minf(side, maxf(room - table - coach_height, LEAST_SIDE))
	var shared := room - side
	# The table gets two thirds, more where it needs it.
	var coach := roundf(maxf(shared - maxf(table, shared * 2.0 / 3.0), LEAST_COACH))
	return [coach, shared - coach, side]

func _notification(what: int) -> void:
	if what != NOTIFICATION_SORT_CHILDREN:
		return
	var parts := _shown()
	var at := 0.0
	if vertical:
		var heights := _heights()
		for index in parts.size():
			fit_child_in_rect(parts[index], Rect2(0, at, size.x, heights[index]))
			at += heights[index] + GAP
		return
	# Whole pixels, as Godot's own boxes count: the table is tight at 960x640.
	var others := GAP * maxi(parts.size() - 1, 0)
	for part in parts:
		if part != %Centre:
			others += floorf(part.get_combined_minimum_size().x)
	for part in parts:
		var width := size.x - others if part == %Centre else floorf(part.get_combined_minimum_size().x)
		fit_child_in_rect(part, Rect2(at, 0, width, size.y))
		at += width + GAP

# A height can change and come back within one frame, and Godot then signals
# nothing: the rows compare it themselves.
func _process(_delta: float) -> void:
	if not vertical:
		return
	var heights := _heights()
	var parts := _shown()
	for index in parts.size():
		if absf(parts[index].size.y - heights[index]) > 0.5:
			queue_sort()
			return
