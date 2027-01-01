# SPDX-License-Identifier: EUPL-1.2
extends RefCounted

# What Android needs on top of the desktop frontend: the data directory and the
# models as real files for skat-app, a scale from the screen's density, finger-
# sized buttons, the camera cutout, dialogs over the whole screen and the back
# key. On the desktop nothing here changes anything.

# Logical width of a phone's short side; tablets keep the density of Android.
const PHONE_SHORT_SIDE := 480.0
const TABLET_DP := 600.0
const TOUCH_MARGIN := 9.0
const MODELS := ["card-play.gcnn", "card-play.json", "pre-play.gcnn", "pre-play.json"]

static func active() -> bool:
	return OS.has_feature("android")

# Devices with 32-bit Android are about ten years old. Their opponents bid and
# announce with the samples of level Medium; Strong's take four times as long.
const PLAN_SAMPLES := 6

static func slow() -> bool:
	return active() and OS.has_feature("arm32")

# Before SkatApp exists: it reads both variables when it opens files.
static func prepare() -> bool:
	if not active():
		return false
	OS.set_environment("GRAND_COACH_DATA", OS.get_user_data_dir())
	var target := OS.get_user_data_dir().path_join("models")
	DirAccess.make_dir_recursive_absolute(target)
	for file in MODELS:
		_unpack("res://assets/models/" + file, target.path_join(file))
	OS.set_environment("GRAND_COACH_MODELS", target)
	return true

# The pack inside the APK is no directory the Rust side can read.
static func _unpack(from: String, to: String) -> void:
	if not FileAccess.file_exists(from):
		push_warning("Model not bundled: %s" % from)
		return
	if FileAccess.file_exists(to) and FileAccess.get_sha256(from) == FileAccess.get_sha256(to):
		return
	var file := FileAccess.open(to, FileAccess.WRITE)
	if file == null:
		push_warning("Could not unpack %s" % from)
		return
	file.store_buffer(FileAccess.get_file_as_bytes(from))

# Logical pixels per physical pixel, before the learner's own display scale.
static func base_scale() -> float:
	if not active():
		return 1.0
	var screen := DisplayServer.screen_get_size()
	var short_side := float(mini(screen.x, screen.y))
	var density := maxf(DisplayServer.screen_get_dpi() / 160.0, 0.5)
	if short_side / density >= TABLET_DP:
		return density
	return short_side / PHONE_SHORT_SIDE

# Camera cutout and rounded corners, in logical pixels: left, top, right, bottom.
static func insets(scale: float) -> Vector4:
	if not active():
		return Vector4.ZERO
	var safe := DisplayServer.get_display_safe_area()
	var window := DisplayServer.window_get_size()
	if safe.size.x <= 0 or safe.size.y <= 0:
		return Vector4.ZERO
	return Vector4(maxf(safe.position.x, 0), maxf(safe.position.y, 0),
		maxf(window.x - safe.end.x, 0), maxf(window.y - safe.end.y, 0)) / scale

# Height of the on-screen keyboard in logical pixels; 0 while it is hidden.
static func keyboard_height(scale: float) -> float:
	return DisplayServer.virtual_keyboard_get_height() / scale if active() else 0.0

# Buttons as high as a fingertip.
static func touch_theme() -> Theme:
	var base := ThemeDB.get_default_theme()
	var theme := Theme.new()
	for type in ["Button", "OptionButton", "CheckBox", "CheckButton", "MenuButton", "LineEdit"]:
		for style_name in base.get_stylebox_list(type):
			if style_name == "focus":
				continue
			var style: StyleBox = base.get_stylebox(style_name, type).duplicate()
			style.content_margin_top = TOUCH_MARGIN
			style.content_margin_bottom = TOUCH_MARGIN
			style.content_margin_left = maxf(style.get_margin(SIDE_LEFT), 8.0)
			theme.set_stylebox(style_name, type, style)
	for style_name in base.get_stylebox_list("FoldableContainer"):
		if str(style_name).begins_with("title"):
			var style: StyleBox = base.get_stylebox(style_name, "FoldableContainer").duplicate()
			style.content_margin_top = TOUCH_MARGIN
			style.content_margin_bottom = TOUCH_MARGIN
			theme.set_stylebox(style_name, "FoldableContainer", style)
	# List entries far enough apart, and arrows of number fields wide enough, for a finger.
	theme.set_constant("v_separation", "PopupMenu", 20)
	theme.set_constant("v_separation", "ItemList", 20)
	theme.set_constant("buttons_min_width", "AcceptDialog", 96)
	theme.set_constant("buttons_width", "SpinBox", 40)
	theme.set_constant("set_min_buttons_width_from_icons", "SpinBox", 0)
	theme.set_constant("close_h_offset", "Window", 30)
	return theme

# Puts `content` with its margins into a scrolled page over the same area.
static func scroll_page(content: Control) -> ScrollContainer:
	var parent := content.get_parent()
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.follow_focus = true
	parent.add_child(scroll)
	scroll.set_anchors_preset(Control.PRESET_FULL_RECT)
	scroll.offset_left = 8
	scroll.offset_top = 8
	scroll.offset_right = -8
	scroll.offset_bottom = -8
	content.reparent(scroll, false)
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.size_flags_vertical = Control.SIZE_EXPAND_FILL
	return scroll

# Android lets an app write only to its own folder without asking: recordings
# live there, and the file dialog shows nothing else.
static func own_folder(dialog: FileDialog) -> void:
	DirAccess.make_dir_recursive_absolute("user://recordings")
	dialog.access = FileDialog.ACCESS_USERDATA
	dialog.root_subfolder = "recordings"
	dialog.display_mode = FileDialog.DISPLAY_LIST
	dialog.mode_overrides_title = false
	for part in ["hidden_files_toggle", "file_filter_toggle", "file_sort_options", "folder_creation", "favorites", "recent_list", "layout_toggle"]:
		dialog.set(part + "_enabled", false)
	# A file that was just saved is still marked; a tap on it has to select it too.
	for list in dialog.find_children("*", "ItemList", true, false):
		list.allow_reselect = true

static func recording_name() -> String:
	return "skat-%s.json" % Time.get_datetime_string_from_system().replace("T", "-").replace(":", "")

# A finger that starts on a button or text still scrolls the list around it.
static func let_scroll(node: Node) -> void:
	if not (node is BaseButton or node is Label or node is BoxContainer or node is FlowContainer or node is PanelContainer or node is FoldableContainer):
		return
	var control := node as Control
	if control.mouse_filter != Control.MOUSE_FILTER_STOP:
		return
	var parent := control.get_parent()
	while parent is Control:
		if parent is ScrollContainer:
			control.mouse_filter = Control.MOUSE_FILTER_PASS
			return
		parent = parent.get_parent()
