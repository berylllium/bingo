@tool
extends Node2D

class_name BingoCard

const EDGE_TOP := Vector2i(0, 0)
const EDGE_RIGHT := Vector2i(1, 0)
const EDGE_BOTTOM := Vector2i(2, 0)
const EDGE_LEFT := Vector2i(3, 0)

const CORNER_TOP_LEFT := Vector2i(0, 1)
const CORNER_TOP_RIGHT := Vector2i(1, 1)
const CORNER_BOTTOM_RIGHT := Vector2i(2, 1)
const CORNER_BOTTOM_LEFT := Vector2i(3, 1)

const GRID := Vector2i(0, 2)

@export_range(3, 50) var grid_width: int = 5:
	set(value):
		assert(value >= 3)

		grid_width = value
		update_grid_size()

@export_range(3, 50) var grid_height: int = 5:
	set(value):
		assert(value >= 3)

		grid_height = value
		update_grid_size()

@export var tileset: TileSet:
	set(value):
		tileset = value
		update_tileset_source()

var tileset_source: TileSetAtlasSource


func _ready() -> void:
	update_tileset_source()


func update_tileset_source() -> void:
	tileset_source = tileset.get_source(0) as TileSetAtlasSource
	queue_redraw()


func update_grid_size() -> void:
	queue_redraw()


func _draw() -> void:
	draw_set_transform(Vector2(grid_width, grid_height) * tileset.tile_size.x / -2)

	for y in range(grid_height):
		for x in range(grid_width):
			var at := Vector2i(x, y)

			# Top row.
			if y == 0:
				if x == 0:
					draw_tile(at, CORNER_TOP_LEFT)
				elif x == grid_width - 1:
					draw_tile(at, CORNER_TOP_RIGHT)
				else:
					draw_tile(at, EDGE_TOP)
			# Bottom row.
			elif y == grid_height - 1:
				if x == 0:
					draw_tile(at, CORNER_BOTTOM_LEFT)
				elif x == grid_width - 1:
					draw_tile(at, CORNER_BOTTOM_RIGHT)
				else:
					draw_tile(at, EDGE_BOTTOM)
			# Between rows.
			elif x == 0:
				draw_tile(at, EDGE_LEFT)
			elif x == grid_width - 1:
				draw_tile(at, EDGE_RIGHT)
			else:
				draw_tile(at, GRID)


func draw_tile(at: Vector2i, tile_coord: Vector2i) -> void:
	var scalar := tileset.tile_size.x

	draw_texture_rect_region(tileset_source.texture, Rect2(at * scalar, tileset.tile_size), Rect2(tile_coord * scalar, tileset.tile_size))
