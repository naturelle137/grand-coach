# SPDX-License-Identifier: EUPL-1.2
extends AcceptDialog
## "Mein Skat" (#867): what costs most at the moment with its drill, the last
## games against the ones before, and the drill results per theme. skat-app
## decides what is true and what counts as progress; this only words it.

var table: Control
var developer_summary := ""

@onready var body: VBoxContainer = $Body
@onready var headline: Label = $Body/Headline
@onready var practise: Button = $Body/Practise
@onready var scroll: ScrollContainer = $Body/ThemesScroll
@onready var rows: VBoxContainer = $Body/ThemesScroll/Themes

var _drill: Variant = null
var _delete: Button
var _confirm := ConfirmationDialog.new()

func setup(main: Control) -> void:
	table = main
	practise.pressed.connect(_practise)
	_delete = add_button("", true, "delete")
	custom_action.connect(_custom_action)
	_confirm.confirmed.connect(_forget)
	_confirm.dialog_autowrap = true
	add_child(_confirm)

func open() -> void:
	_fill()
	popup_centered(Vector2i(1000, 640) if table.developer else Vector2i(820, 0))
	_fit()

func _t(key: String, args := {}) -> String:
	return table.texts.tr_key(key, args)

func _fill() -> void:
	title = _t("learning-title")
	_delete.text = _t("progress-delete")
	_delete.disabled = table.app.learning_locked()
	var data: Dictionary = JSON.parse_string(table.app.progress())
	var progress: Dictionary = data["progress"]
	_fill_headline(progress["headline"])
	for child in rows.get_children():
		rows.remove_child(child)
		child.queue_free()
	if data["damaged"]:
		_line("Damaged", _t("progress-damaged"))
	_results(progress)
	_mistakes(progress)
	if progress["club"] != null:
		var club: Dictionary = progress["club"]
		_heading(_t("progress-club"))
		_line("Club", _t("progress-club-line", {"games": int(club["games"]),
			"won": int(club["declared_won"]), "played": int(club["declared"]),
			"defwon": int(club["defended_won"]), "defplayed": int(club["defended"])}))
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
	label.custom_minimum_size = Vector2(minf(320.0, table.size.x - 190.0), 0)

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
	if action != "delete":
		return
	_confirm.title = _t("progress-delete")
	_confirm.dialog_text = _t("progress-delete-confirm")
	_confirm.ok_button_text = _t("progress-delete")
	_confirm.cancel_button_text = _t("learning-close")
	_confirm.popup_centered(Vector2i(480, 0))

func _forget() -> void:
	var error: String = table.app.forget_progress()
	if error != "":
		headline.text = _t("progress-delete-failed")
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
	headline.custom_minimum_size.x = width - 48
	await get_tree().process_frame
	# The title bar is drawn above the window: keep it on screen too.
	var title_height := get_theme_constant("title_height")
	var around: float = headline.get_combined_minimum_size().y + practise.get_combined_minimum_size().y + 90 + title_height
	var room := view.y * 0.3 if developer else view.y - around
	scroll.custom_minimum_size.y = minf(rows.get_combined_minimum_size().y, room)
	reset_size()
	size.x = width
	move_to_center()
	position.y = maxi(position.y, title_height)
