# SPDX-License-Identifier: EUPL-1.2
extends ColorRect

# The table seen from above, drawn by one canvas shader: soft drop shadow on
# the floor, a wood rim with grain and bevel, and green felt with fibres, a
# light pool in the middle and a shadowed inner edge. No texture files.
const SHADER := """
shader_type canvas_item;

uniform vec2 rect_size = vec2(400.0, 300.0);
uniform float margin = 14.0;
uniform float rim = 14.0;
uniform float radius = 30.0;
uniform vec4 felt_light : source_color = vec4(0.10, 0.46, 0.29, 1.0);
uniform vec4 felt_dark : source_color = vec4(0.03, 0.20, 0.12, 1.0);
uniform vec4 wood_light : source_color = vec4(0.52, 0.31, 0.15, 1.0);
uniform vec4 wood_dark : source_color = vec4(0.25, 0.13, 0.06, 1.0);

float hash(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

float box(vec2 p, vec2 half_size, float r) {
	vec2 q = abs(p) - half_size + r;
	return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void fragment() {
	vec2 px = UV * rect_size;
	vec2 c = px - rect_size * 0.5;
	vec2 half_size = rect_size * 0.5 - vec2(margin);
	float d = box(c, half_size, radius);
	// Shadow on the floor: wide and soft, pushed down a little.
	float shadow = (1.0 - smoothstep(-4.0, margin, box(c - vec2(0.0, 4.0), half_size, radius))) * 0.6;
	vec4 col = vec4(0.0, 0.0, 0.0, shadow);
	float edge = 1.0 - smoothstep(-1.0, 0.0, d);
	// Wood rim: grain runs along the rim, a light bevel outside, a dark one inside.
	float t = clamp(-d / rim, 0.0, 1.0);
	bool along_x = abs(c.y) / half_size.y > abs(c.x) / half_size.x;
	vec2 g = along_x ? vec2(px.x * 0.02, px.y * 0.45) : vec2(px.y * 0.02, px.x * 0.45);
	float grain = noise(g) * 0.6 + noise(g * 3.1 + 7.0) * 0.4;
	vec3 wood = mix(wood_dark.rgb, wood_light.rgb, grain);
	wood *= 0.85 + 0.3 * (1.0 - abs(t * 2.0 - 1.0));
	wood += vec3(0.16) * (1.0 - smoothstep(0.0, 0.18, t));
	wood -= vec3(0.14) * smoothstep(0.82, 1.0, t);
	// Felt inside the rim.
	float inner = -d - rim;
	vec2 n = c / half_size;
	float pool = 1.0 - clamp(dot(n, n) * 0.55, 0.0, 1.0);
	vec3 felt = mix(felt_dark.rgb, felt_light.rgb, pool);
	float fibre = noise(px * 0.9) * 0.55 + noise(px * 0.23) * 0.45;
	felt *= 0.9 + 0.2 * fibre;
	felt *= 0.62 + 0.38 * smoothstep(0.0, 26.0, inner);
	vec3 surface = inner > 0.0 ? felt : wood;
	col = mix(col, vec4(surface, 1.0), edge);
	COLOR = col;
}
"""

@export var margin := 14.0
@export var rim := 14.0

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	color = Color.WHITE
	var shader := Shader.new()
	shader.code = SHADER
	var shader_material := ShaderMaterial.new()
	shader_material.shader = shader
	material = shader_material
	resized.connect(_sync)

func _ready() -> void:
	_sync()

func _sync() -> void:
	var shader_material := material as ShaderMaterial
	shader_material.set_shader_parameter("rect_size", size)
	shader_material.set_shader_parameter("margin", margin)
	shader_material.set_shader_parameter("rim", rim)

# Distance from the control edge to the felt, for the layout inside.
func felt_inset() -> float:
	return margin + rim
