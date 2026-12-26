# SPDX-License-Identifier: EUPL-1.2
extends Node

# Fits the coach answers into the free height of the coach column (#830).
# An answer that fits is shown whole. One that does not is split into pages
# at sentence ends only. The text of an answer's Label is what is on screen;
# `full_text` is the whole answer. Earlier answers come first: the later ones
# keep at least their first sentence and page in what is left.

const HIGHLIGHT := Color(0.16, 0.34, 0.55, 0.55)
const LEAST_LINES := 8

var column: ScrollContainer
var items: VBoxContainer
var texts  # i18n, for the page buttons
# [Label, HBoxContainer with "Previous" and "Next"], in reading order.
var answers: Array = []
var _probe := Label.new()
var _queued := false
var _sentence_end := RegEx.create_from_string("[.!?…][\"”“)]?( +)(?=[A-ZÄÖÜ0-9„\"“(•♣♠♥♦])")
var _rank := RegEx.create_from_string("^[0-9]+\\.$")

func setup(scroll: ScrollContainer, box: VBoxContainer, pairs: Array, i18n) -> void:
	column = scroll
	items = box
	answers = pairs
	texts = i18n
	_probe.visible = false
	_probe.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(_probe)
	for pair in answers:
		var label: Label = pair[0]
		var mark := Panel.new()
		mark.name = "Recommendation"
		var style := StyleBoxFlat.new()
		style.bg_color = HIGHLIGHT
		style.set_corner_radius_all(4)
		style.set_expand_margin_all(2)
		mark.add_theme_stylebox_override("panel", style)
		mark.show_behind_parent = true
		mark.mouse_filter = Control.MOUSE_FILTER_IGNORE
		mark.visible = false
		label.add_child(mark)
		pair[1].get_node("Previous").pressed.connect(_turn.bind(label, -1))
		pair[1].get_node("Next").pressed.connect(_turn.bind(label, 1))
	column.resized.connect(queue_layout)
	items.minimum_size_changed.connect(queue_layout)

# A new answer starts on its first page. `recommendation` is the line of it
# that says what to do, if any; it is marked. `lead` is the start of the answer
# that stays together on the first page, even if the column has to scroll.
func set_text(label: Label, value: String, recommendation := "", lead := "") -> void:
	if not label.has_meta("full") or label.get_meta("full") != value:
		label.set_meta("full", value)
		label.set_meta("page", 0)
		label.text = value
	label.set_meta("recommendation", recommendation)
	label.set_meta("lead", lead)
	queue_layout()

static func full_text(label: Label) -> String:
	return label.get_meta("full", label.text)

func queue_layout() -> void:
	if not _queued:
		_queued = true
		layout.call_deferred()

func _turn(label: Label, direction: int) -> void:
	label.set_meta("page", int(label.get_meta("page", 0)) + direction)
	layout()

# The sentences of a text, each with the separator that precedes it. A heading
# stays with the list item it introduces.
func sentences(value: String) -> Array:
	var parts: Array = []  # [separator, sentence]
	var separator := ""
	for line in value.split("\n"):
		var from := 0
		for found in _sentence_end.search_all(line):
			var end := found.get_start(1)
			var sentence := line.substr(from, end - from)
			# "1. Stich" is a rank, not the end of a sentence.
			if _rank.search(sentence) != null:
				continue
			parts.append([separator, sentence])
			separator = " "
			from = found.get_end(1)
		parts.append([separator, line.substr(from)])
		separator = "\n"
	var index := 0
	while index < parts.size() - 1:
		var head: String = parts[index][1]
		var next: String = parts[index + 1][1]
		if next.begins_with("•") and not head.begins_with("•"):
			parts[index][1] = head + "\n" + next
			parts.remove_at(index + 1)
		else:
			index += 1
	return parts

func _height(label: Label, value: String, width: float) -> float:
	_probe.add_theme_font_override("font", label.get_theme_font("font"))
	_probe.add_theme_font_size_override("font_size", label.get_theme_font_size("font_size"))
	_probe.text = value
	_probe.size = Vector2(width, 0)
	var lines := _probe.get_line_count()
	return ceilf(lines * _probe.get_line_height() + maxi(0, lines - 1) * _probe.get_theme_constant("line_spacing"))

# Pages of whole sentences, each at most `room` high (one sentence at least;
# the first page holds at least `lead` sentences and `lead_length` characters).
func _pages(label: Label, parts: Array, width: float, room: float, lead: int, lead_length: int) -> Array[String]:
	var pages: Array[String] = []
	var page := ""
	var count := 0
	for part in parts:
		var longer: String = part[1] if count == 0 else page + part[0] + part[1]
		var leading := pages.is_empty() and (count < lead or page.length() < lead_length)
		if count > 0 and not leading and _height(label, longer, width) > room:
			pages.append(page)
			page = part[1]
			count = 1
		else:
			page = longer
			count += 1
	pages.append(page)
	return pages

func layout() -> void:
	_queued = false
	# Measured as if the scroll bar were there: text that only fits without it
	# would keep it, and with it the narrower wrap.
	var width := column.size.x - column.get_v_scroll_bar().get_combined_minimum_size().x
	if width < 1.0:
		return
	# Named before any height is taken: an unnamed button is lower.
	for pair in answers:
		pair[1].get_node("Previous").text = texts.tr_key("coach-page-previous")
		pair[1].get_node("Next").text = texts.tr_key("coach-page-next")
	var shown: Array = answers.filter(func(pair): return pair[0].visible)
	var separation := items.get_theme_constant("separation")
	# What the column holds besides the answers and their page buttons.
	var own: Array = []
	for pair in answers:
		own.append_array(pair)
	var free := column.size.y
	# Of that, what lies below the last answer: links and buttons.
	var below := 0.0
	for child in items.get_children():
		if child is Control and child.visible:
			if own.has(child):
				below = 0.0
				continue
			free -= child.get_combined_minimum_size().y + separation
			below += child.get_combined_minimum_size().y + separation
	free -= maxi(0, shown.size() - 1) * separation
	# They never squeeze the text to a few lines: the column scrolls to them.
	if not shown.is_empty():
		var label: Label = shown.back()[0]
		var least: float = LEAST_LINES * (label.get_line_height() + label.get_theme_constant("line_spacing"))
		free = maxf(free, minf(free + below, least))
	# Phones scroll one list under the table: nothing to page there.
	var scrolls_all := column.vertical_scroll_mode == ScrollContainer.SCROLL_MODE_DISABLED
	var whole: Array = []
	var total := 0.0
	for pair in shown:
		whole.append(_height(pair[0], full_text(pair[0]), width))
		total += whole.back()
	var all_fit := scrolls_all or shown.is_empty() or total <= free
	var pager_height := 0.0
	if not all_fit:
		pager_height = shown[0][1].get_combined_minimum_size().y + separation
	var used := 0.0
	for i in range(shown.size()):
		var label: Label = shown[i][0]
		var pager: HBoxContainer = shown[i][1]
		var parts := sentences(full_text(label))
		var pages: Array[String] = [full_text(label)]
		if not all_fit:
			var reserved := 0.0
			for j in range(i + 1, shown.size()):
				var later: Label = shown[j][0]
				reserved += minf(whole[j], _height(later, sentences(full_text(later))[0][1], width) + pager_height)
			var room := free - used - reserved
			if whole[i] > room:
				# The first answer's first page says what to do and why.
				var lead: String = label.get_meta("lead", "")
				pages = _pages(label, parts, width, room - pager_height, 2 if i == 0 else 1, lead.length())
		var page := clampi(int(label.get_meta("page", 0)), 0, pages.size() - 1)
		label.set_meta("page", page)
		label.set_meta("pages", pages)
		if label.text != pages[page]:
			label.text = pages[page]
		var paged := pages.size() > 1
		pager.visible = paged
		used += _height(label, pages[page], width) + (pager_height if paged else 0.0)
		var previous: Button = pager.get_node("Previous")
		var next: Button = pager.get_node("Next")
		previous.disabled = page == 0
		next.disabled = page == pages.size() - 1
		_mark(label, page, width)
	for pair in answers:
		if not pair[0].visible:
			pair[1].visible = false

func _mark(label: Label, page: int, width: float) -> void:
	var mark: Panel = label.get_node("Recommendation")
	var line: String = label.get_meta("recommendation", "")
	var at := label.text.find(line) if not line.is_empty() else -1
	mark.visible = page == 0 and at >= 0
	if mark.visible:
		var above := 0.0
		if at > 0:
			above = _height(label, label.text.substr(0, at).strip_edges(false, true), label.size.x) + label.get_theme_constant("line_spacing")
		mark.position = Vector2(0, above)
		mark.size = Vector2(label.size.x, _height(label, line, label.size.x))
