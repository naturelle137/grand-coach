# SPDX-License-Identifier: EUPL-1.2
extends AcceptDialog
## "Mein Skat" (#867): what costs most at the moment with its drill, the last
## games against the ones before, the evenings and entered club games (#869),
## and the drill results per theme. An evening opens its score sheet, a game
## the recording with the teacher review. skat-app decides what is true and
## what counts as progress; this only words it.

# Evenings listed before "show older".
const RECENT_EVENINGS := 5

var table: Control
var developer_summary := ""

@onready var body: VBoxContainer = $Body
@onready var headline: Label = $Body/Headline
@onready var practise: Button = $Body/Practise
@onready var scroll: ScrollContainer = $Body/ThemesScroll
@onready var rows: VBoxContainer = $Body/ThemesScroll/Themes

var _drill: Variant = null
var _delete: Button
var _delete_one: Button
var _evening := -1  # the evening whose score sheet is shown; -1 = the overview
var _all_evenings := false
var _doomed := -1  # what the open question deletes; -1 = everything
var _confirm := ConfirmationDialog.new()

func setup(main: Control) -> void:
	table = main
	practise.pressed.connect(_practise)
	_delete = add_button("", true, "delete")
	_delete_one = add_button("", true, "delete_evening")
	custom_action.connect(_custom_action)
	_confirm.confirmed.connect(_forget)
	_confirm.dialog_autowrap = true
	add_child(_confirm)

func open() -> void:
	_evening = -1
	_all_evenings = false
	_reopen()

func _reopen() -> void:
	_fill()
	popup_centered(Vector2i(1000, 640) if table.developer else Vector2i(820, 0))
	_fit()

func _t(key: String, args := {}) -> String:
	return table.texts.tr_key(key, args)

func _fill() -> void:
	title = _t("learning-title")
	_delete.text = _t("progress-delete")
	_delete.disabled = table.app.learning_locked()
	_delete_one.text = _t("evening-delete")
	_delete_one.disabled = table.app.learning_locked()
	for child in rows.get_children():
		rows.remove_child(child)
		child.queue_free()
	scroll.scroll_vertical = 0
	_delete.visible = _evening < 0
	_delete_one.visible = _evening >= 0
	headline.visible = _evening < 0
	practise.visible = false
	if _evening >= 0:
		_sheet()
		return
	var data: Dictionary = JSON.parse_string(table.app.progress())
	var progress: Dictionary = data["progress"]
	_fill_headline(progress["headline"])
	if data["damaged"]:
		_line("Damaged", _t("progress-damaged"))
	_results(progress)
	_mistakes(progress)
	var kept: Dictionary = JSON.parse_string(table.app.evenings())
	if kept["damaged"]:
		_line("EveningsDamaged", _t("evening-damaged"))
	_evening_rows(kept["evenings"])
	_club_rows(progress["club"], kept["club"])
	_heading(_t("progress-drills"))
	_theme_rows()

func _fill_headline(value: Variant) -> void:
	_drill = null
	if value is String:
		headline.text = _t("progress-empty" if value == "Empty" else "progress-unjudged")
	elif value.has("NoRepeat"):
		headline.text = _t("progress-no-repeat", {"games": int(value["NoRepeat"]["games"])})
	else:
		var costliest: Dictionary = value["Costliest"]
		var who := "" if costliest["role"] == null else _t("progress-who-" + str(costliest["role"]).to_lower())
		headline.text = _t("progress-top-" + str(costliest["detector"]),
			{"who": who, "count": int(costliest["count"]), "games": int(costliest["games"])})
		_drill = costliest["drill"]
	practise.text = _t("progress-practise")
	practise.visible = _drill != null

func _practise() -> void:
	if _drill == null:
		return
	if _drill.has("Theme"):
		table._themes_again(str(_drill["Theme"]))
	elif _drill.has("PreTheme"):
		table._pre_again(str(_drill["PreTheme"]))
	else:
		hide()
		table._series_drill(JSON.stringify(_drill["Own"]))

func _results(progress: Dictionary) -> void:
	var now: Dictionary = progress["now"]
	if int(now["games"]) == 0:
		return
	var before: Variant = progress["before"]
	_heading(_t("progress-compare") if before != null else _t("progress-games", {"games": int(now["games"])}))
	if before == null:
		_line("TooFew", _t("progress-too-few"))
	_result_line("Declarer", _t("progress-declarer", {"won": int(now["declared_won"]), "played": int(now["declared"])}),
		"" if before == null else _t("progress-before-won", {"won": int(before["declared_won"]), "played": int(before["declared"])}),
		progress["declarer_trend"])
	_result_line("Defender", _t("progress-defender", {"won": int(now["defended_won"]), "played": int(now["defended"])}),
		"" if before == null else _t("progress-before-won", {"won": int(before["defended_won"]), "played": int(before["defended"])}),
		progress["defender_trend"])
	_result_line("Points", _t("progress-points", {"points": int(now["points_per_game"])}),
		"" if before == null else _t("progress-before-points", {"points": int(before["points_per_game"])}),
		progress["points_trend"])
	_result_line("Share", _t("progress-share", {"played": int(now["declared"]), "games": int(now["games"])}),
		"" if before == null else _t("progress-before-share", {"played": int(before["declared"]), "games": int(before["games"])}),
		null)

func _date(unix: int) -> String:
	var bias := int(Time.get_time_zone_from_system()["bias"])
	var date := Time.get_datetime_dict_from_unix_time(unix + bias * 60)
	return _t("evening-date", {"day": "%02d" % date["day"], "month": "%02d" % date["month"], "year": str(date["year"])})

# A line of a list: the whole text is the button.
func _link(node_name: String, text: String, action := Callable()) -> Button:
	var button := Button.new()
	button.name = node_name
	button.text = text
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.disabled = not action.is_valid()
	if action.is_valid():
		button.pressed.connect(action)
	return button

# One line per series, latest first.
func _evening_rows(evenings: Array) -> void:
	if evenings.is_empty():
		return
	_heading(_t("evening-list"))
	var shown := evenings.size() if _all_evenings else mini(RECENT_EVENINGS, evenings.size())
	for i in range(shown):
		var evening: Dictionary = evenings[i]
		var names: Array = table._cast_names(evening["cast"])
		var totals: Array = evening["totals"]
		rows.add_child(_link("Evening%d" % i, _t("evening-line", {"date": _date(int(evening["date"])),
			"games": int(evening["games"]), "place": int(evening["place"]), "points": str(int(totals[0])),
			"left": names[1], "leftpoints": str(int(totals[1])),
			"right": names[2], "rightpoints": str(int(totals[2]))}), _show_evening.bind(int(evening["id"]))))
	if shown < evenings.size():
		rows.add_child(_link("OlderEvenings", _t("evening-older", {"count": evenings.size() - shown}), _show_older))
	_line("KeptNote", _t("evening-kept-note"))

# The club games: their figures and one line per kept game.
func _club_rows(figures: Variant, games: Array) -> void:
	if figures == null and games.is_empty():
		return
	_heading(_t("progress-club"))
	if figures != null:
		_line("Club", _t("progress-club-line", {"games": int(figures["games"]),
			"won": int(figures["declared_won"]), "played": int(figures["declared"]),
			"defwon": int(figures["defended_won"]), "defplayed": int(figures["defended"])}))
	for i in range(games.size()):
		var entry: Dictionary = games[i]
		var game: Dictionary = entry["game"]
		var text := _date(int(game["date"])) + " · "
		if game["role"] == null:
			text += _t("sheet-eingepasst")
		else:
			var contract: Dictionary = game["contract"]
			text += "%s, %s – %s" % [_t("series-role-" + str(game["role"]).to_lower()),
				" ".join(table._contract_parts(contract["game"], contract["hand"], contract)),
				_t("evening-won" if game["won"] else "evening-lost")]
		var id := int(entry["id"])
		var line := HBoxContainer.new()
		line.add_child(_link("ClubGame%d" % i, text, _open_club.bind(id) if entry["kept"] else Callable()))
		var remove := Button.new()
		remove.name = "ClubDelete%d" % i
		remove.text = _t("evening-club-delete")
		remove.disabled = table.app.learning_locked()
		remove.pressed.connect(_ask.bind(id, "evening-club-delete", "evening-club-delete-confirm"))
		line.add_child(remove)
		rows.add_child(line)

func _show_older() -> void:
	_all_evenings = true
	_fill()
	_fit()

func _show_evening(id: int) -> void:
	_evening = id
	_fill()
	_fit()

# The score sheet as it stood at the end; a game opens its recording.
func _sheet() -> void:
	var evening: Variant = JSON.parse_string(table.app.evening(_evening))
	rows.add_child(_link("Back", _t("evening-back"), _show_evening.bind(-1)))
	if not evening is Dictionary:
		return
	_heading(_t("evening-title", {"date": _date(int(evening["date"]))}))
	var names: Array = table._cast_names(evening["cast"])
	var grid := GridContainer.new()
	grid.name = "Sheet"
	grid.columns = 4
	grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	grid.add_theme_constant_override("h_separation", 16)
	_cell(grid, _t("sheet-game")).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for name in names:
		_cell(grid, name)
	var records: Array = evening["sheet"]["records"]
	var gone := false
	for i in range(records.size()):
		var record: Dictionary = records[i]
		var kept: bool = evening["kept"][i]
		gone = gone or not kept
		grid.add_child(_link("Game%d" % i, "%d · %s" % [int(record["number"]), table._sheet_game(record, names)],
			_open_game.bind(_evening, i) if kept else Callable()))
		for total in record["totals"]:
			_cell(grid, str(int(total)))
	_cell(grid, _t("sheet-total"))
	for total in records.back()["totals"]:
		_cell(grid, str(int(total)))
	rows.add_child(grid)
	_line("Hint", _t("evening-gone" if gone else "evening-hint"))

func _cell(grid: GridContainer, text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if grid.get_child_count() % 4 == 0 else HORIZONTAL_ALIGNMENT_RIGHT
	grid.add_child(label)
	return label

func _open_game(id: int, index: int) -> void:
	_open_recording(table.app.open_evening_game.bind(id, index), _show_evening_again.bind(id))

func _open_club(id: int) -> void:
	_open_recording(table.app.open_club_game.bind(id), _show_evening_again.bind(-1))

# The recording window with the teacher review; closing it comes back here.
func _open_recording(open_it: Callable, back: Callable) -> void:
	var error: String = open_it.call()
	if error != "":
		_line("OpenError", _t("record-error-io"))
		return
	hide()
	table.replay_return = back
	table.show_replay_review()

func _show_evening_again(id: int) -> void:
	_evening = id
	_reopen()

# "Now · before – what that means". Only skat-app's trend names a change.
func _result_line(node_name: String, now: String, before: String, trend: Variant) -> void:
	var text := now
	if before != "":
		text += " · " + before
	if trend != null:
		text += " – " + _t("progress-" + str(trend).to_lower())
	_line(node_name, text)

func _mistakes(progress: Dictionary) -> void:
	var headline_value: Variant = progress["headline"]
	if headline_value is String:
		return
	_heading(_t("progress-mistakes"))
	if progress["themes"].is_empty():
		_line("NoMistakes", _t("progress-mistakes-none"))
	var index := 0
	for theme in progress["themes"]:
		var detector := str(theme["detector"])
		var mistake := _t("progress-pattern-kontra-gap" if detector == "kontra-gap" else "series-pattern-" + detector)
		if theme["role"] != null:
			mistake += " (%s)" % _t("series-role-" + str(theme["role"]).to_lower())
		var trend: Variant = theme["trend"]
		var before := "" if theme["before"] == null else _t("progress-mistake-before", {"count": int(theme["before"])})
		var word: Variant = null
		if trend != null:
			word = {"Better": "rarer", "Worse": "oftener", "Same": "same"}[trend]
		_result_line("Mistake%d" % index, _t("progress-mistake", {"mistake": mistake, "count": int(theme["now"])}), before, word)
		index += 1

func _heading(text: String) -> void:
	var label := Label.new()
	label.text = text
	label.theme_type_variation = "HeaderSmall"
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	rows.add_child(label)

func _line(node_name: String, text: String) -> void:
	var label := Label.new()
	label.name = node_name
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	rows.add_child(label)

# Each card-play theme with how many of the learner's recent answers matched
# the coach's card, and a button to practise it again.
func _theme_rows() -> void:
	var group := Label.new()
	group.text = _t("theme-group-cards")
	rows.add_child(group)
	for row in JSON.parse_string(table.app.theme_recent()):
		var line := HBoxContainer.new()
		var label := Label.new()
		label.name = "Theme_" + str(row["theme"])
		var theme_name := ""
		for theme in table.CARD_THEMES:
			if str(row["theme"]) == table._theme_wire(theme[0]):
				theme_name = _t(theme[1])
				label.name = "Theme_" + str(theme[0])
				var again := Button.new()
				again.name = "Again_" + str(theme[0])
				again.text = _t("theme-again")
				again.pressed.connect(table._themes_again.bind(theme[0]))
				line.add_child(label)
				line.add_child(again)
		if int(row["answered"]) == 0:
			label.text = _t("theme-recent-none", {"theme": theme_name})
		else:
			label.text = _t("theme-recent", {"theme": theme_name, "matched": int(row["matched"]), "answered": int(row["answered"])})
		_fit_label(label)
		_add_recent_marks(label, row)
		rows.add_child(line)
	_pre_rows()

func _fit_label(label: Label) -> void:
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size = Vector2(320, 0)

func _add_recent_marks(label: Label, row: Dictionary) -> void:
	if int(row["answered"]) == 0:
		return
	var marks: Array[String] = []
	for matched in row["latest_first"]:
		marks.append("✓" if matched else "✗")
	label.text += "\n" + _t("theme-recent-latest", {"marks": " ".join(marks)})

# The pre-play themes are counted the same way (#797).
func _pre_rows() -> void:
	var group := Label.new()
	group.text = _t("pre-group")
	rows.add_child(group)
	for row in JSON.parse_string(table.app.pre_theme_recent())["recent"]:
		for theme in table.PRE_THEMES:
			if str(row["theme"]) != theme[2]:
				continue
			var line := HBoxContainer.new()
			var label := Label.new()
			label.name = "PreTheme_" + str(theme[0])
			var theme_name := _t(theme[1])
			if int(row["answered"]) == 0:
				label.text = _t("pre-recent-none", {"theme": theme_name})
			else:
				label.text = _t("pre-recent", {"theme": theme_name, "matched": int(row["matched"]), "answered": int(row["answered"])})
			_fit_label(label)
			_add_recent_marks(label, row)
			var again := Button.new()
			again.name = "PreAgain_" + str(theme[0])
			again.text = _t("pre-again")
			again.pressed.connect(table._pre_again.bind(theme[0]))
			line.add_child(label)
			line.add_child(again)
			rows.add_child(line)

func _custom_action(action: StringName) -> void:
	if action == "delete":
		_ask(-1, "progress-delete", "progress-delete-confirm")
	elif action == "delete_evening":
		_ask(_evening, "evening-delete", "evening-delete-confirm")

# The one question before anything is deleted.
func _ask(id: int, title_key: String, text_key: String) -> void:
	_doomed = id
	_confirm.title = _t(title_key)
	_confirm.dialog_text = _t(text_key)
	_confirm.ok_button_text = _t(title_key)
	_confirm.cancel_button_text = _t("learning-close")
	_confirm.popup_centered(Vector2i(480, 0))

func _forget() -> void:
	var error: String = table.app.forget_progress() if _doomed < 0 else table.app.delete_evening(_doomed)
	if error != "":
		headline.text = _t("progress-delete-failed")
		headline.visible = true
		practise.visible = false
		return
	table._show()
	open.call_deferred()

# The lines take the height they need; in a small window or at a large UI
# scale they scroll, so the dialog and its buttons stay on screen.
func _fit() -> void:
	await get_tree().process_frame
	var view: Vector2 = table.get_viewport_rect().size
	var developer: bool = table.developer
	var width := mini(1000 if developer else 820, int(view.x) - 32)
	size.x = width
	headline.custom_minimum_size.x = width - 48 if headline.visible else 0
	await get_tree().process_frame
	# The title bar is drawn above the window: keep it on screen too.
	var title_height := get_theme_constant("title_height")
	var around: float = 90.0 + title_height
	for control in [headline, practise]:
		if control.visible:
			around += control.get_combined_minimum_size().y
	var room := view.y * 0.3 if developer else view.y - around
	scroll.custom_minimum_size.y = minf(rows.get_combined_minimum_size().y, room)
	reset_size()
	size.x = width
	move_to_center()
	position.y = maxi(position.y, title_height)
