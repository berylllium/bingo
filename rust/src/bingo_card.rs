use godot::{
    classes::{Font, ISprite2D, Sprite2D, TileSet, TileSetAtlasSource},
    prelude::*,
};

use crate::bingo_state::BingoState;

#[derive(GodotClass)]
#[class(base=Sprite2D)]
struct BingoCard {
    #[export(range=(3.0, 50.0))]
    grid_width: i32,
    #[export(range=(3.0, 50.0))]
    grid_height: i32,

    #[export]
    font: OnEditor<Gd<Font>>,

    #[export]
    #[var(set)]
    tileset: OnEditor<Gd<TileSet>>,

    tileset_source: Option<Gd<TileSetAtlasSource>>,

    base: Base<Sprite2D>,
}

const EDGE_TOP: Vector2i = Vector2i { x: 0, y: 0 };
const EDGE_RIGHT: Vector2i = Vector2i { x: 1, y: 0 };
const EDGE_BOTTOM: Vector2i = Vector2i { x: 2, y: 0 };
const EDGE_LEFT: Vector2i = Vector2i { x: 3, y: 0 };

const CORNER_TOP_LEFT: Vector2i = Vector2i { x: 0, y: 1 };
const CORNER_TOP_RIGHT: Vector2i = Vector2i { x: 1, y: 1 };
const CORNER_BOTTOM_RIGHT: Vector2i = Vector2i { x: 2, y: 1 };
const CORNER_BOTTOM_LEFT: Vector2i = Vector2i { x: 3, y: 1 };

const GRID: Vector2i = Vector2i { x: 0, y: 2 };

#[godot_api]
impl BingoCard {
    #[func]
    pub fn set_tileset(&mut self, value: Gd<TileSet>) {
        Var::var_pub_set(&mut self.tileset, value);
        self.update_tileset_source();
    }
}

#[godot_api]
impl ISprite2D for BingoCard {
    fn init(base: Base<Sprite2D>) -> Self {
        return Self {
            grid_width: 3,
            grid_height: 3,
            tileset: OnEditor::default(),
            tileset_source: None,
            font: OnEditor::default(),
            base,
        };
    }

    fn ready(&mut self) {
        self.tileset_source = Some(self.tileset.get_source(0).unwrap().clone().cast());

        let bingo_state = BingoState::new(1);

        // self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let width = self.grid_width + 2;
        let height = self.grid_height + 2;

        godot_print!("{}", self.grid_width);
        godot_print!("{}", self.grid_height);

        let root_pos = Vector2i::new(width, height) * self.tileset.get_tile_size().x / -2;

        self.base_mut().draw_set_transform(root_pos.cast_float());

        for y in 0..height {
            for x in 0..width {
                let at = Vector2i::new(x, y);

                let coord = match (x, y) {
                    // Top row.
                    (0, 0) => CORNER_TOP_LEFT,
                    (x, 0) if x == width - 1 => CORNER_TOP_RIGHT,
                    (_, 0) => EDGE_TOP,

                    // Bottom row.
                    (0, y) if y == height - 1 => CORNER_BOTTOM_LEFT,
                    (x, y) if x == width - 1 && y == height - 1 => CORNER_BOTTOM_RIGHT,
                    (_, y) if y == height - 1 => EDGE_BOTTOM,

                    // Between rows.
                    (0, _) => EDGE_LEFT,
                    (x, _) if x == width - 1 => EDGE_RIGHT,
                    _ => GRID,
                };

                self.draw_tile(at, coord);

                if coord == GRID {
                    let tile_size = self.tileset.get_tile_size().cast_float().x;
                    let symbol = "7";

                    let symbol_size = self.font.get_string_size(symbol) + Vector2::new(0.0, 4.0);

                    godot_print!("{symbol_size}");

                    let symbol_offset = Vector2::new(0.0, 1.0) * tile_size
                        + Vector2::splat(tile_size / 2.0)
                        - Vector2::new(symbol_size.x / 2.0, symbol_size.y / 2.0);

                    let start_pos = at.cast_float() * tile_size + symbol_offset;

                    self.base().draw_string(&*self.font, start_pos, symbol);
                }
            }
        }
    }
}

impl BingoCard {
    fn update_tileset_source(&mut self) {
        self.tileset_source = Some(self.tileset.get_source(0).unwrap().clone().cast());

        self.base_mut().queue_redraw();
    }

    fn draw_tile(&mut self, at: Vector2i, tile_coord: Vector2i) {
        let tileset_size = self.tileset.get_tile_size().cast_float();
        let scalar = tileset_size.x as f32;

        let tileset_texture = self
            .tileset_source
            .as_ref()
            .unwrap()
            .get_texture()
            .unwrap()
            .clone();

        self.base_mut().draw_texture_rect_region(
            &tileset_texture,
            Rect2 {
                position: at.cast_float() * scalar,
                size: tileset_size,
            },
            Rect2 {
                position: tile_coord.cast_float() * scalar,
                size: tileset_size,
            },
        );
    }
}
