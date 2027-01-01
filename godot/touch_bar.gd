# SPDX-License-Identifier: EUPL-1.2
extends HBoxContainer

# The toolbar where its buttons do not fit in one row of a touch screen: the
# three most used stay, the others lie behind one menu button. Every entry
# stands for a button of the toolbar and presses it.

var table: Control
var direct := {}  # shown button -> toolbar button
var others: Array[BaseButton] = []
var menu := MenuButton.new()

func setup(main: Control) -> void:
	table = main
	name = "TouchBar"
	visible = false
	for path in ["%PracticeControls/Return", "%PracticeControls/HistoryButton", "%LearningButtons/Training"]:
		var source: Button = table.get_node(path)
		var button := Button.new()
		button.name = source.name
		button.pressed.connect(func(): source.pressed.emit())
		add_child(button)
		direct[button] = source
	for path in ["%PracticeControls/Practice", "%PracticeControls/Compare", "%RecordingFiles/SaveRecording",
			"%RecordingFiles/OpenRecording", "%EnterGame", "%SettingsButton"]:
		others.append(table.get_node(path))
	menu.name = "Menu"
	menu.flat = false
	menu.size_flags_horizontal = Control.SIZE_EXPAND | Control.SIZE_SHRINK_END
	menu.about_to_popup.connect(_fill)
	menu.get_popup().index_pressed.connect(func(index: int): others[menu.get_popup().get_item_id(index)].pressed.emit())
	add_child(menu)
	var layout := table.get_node("Layout")
	layout.add_child(self)
	layout.move_child(self, 0)

func _fill() -> void:
	var popup := menu.get_popup()
	popup.clear()
	for index in others.size():
		if others[index].visible:
			popup.add_item(others[index].text, index)
			popup.set_item_disabled(-1, others[index].disabled)

# Texts and states follow the toolbar; it is shown itself where it fits.
func fit() -> void:
	var bar: Control = table.get_node("Layout/TopBar")
	var width := 0.0
	for part in bar.get_children():
		if part.visible:
			width += part.get_combined_minimum_size().x + 4.0
	visible = width > table.size.x - 16.0
	bar.visible = not visible
	menu.text = table.texts.tr_key("godot-menu")
	for button in direct:
		button.text = direct[button].text
		button.visible = direct[button].visible
