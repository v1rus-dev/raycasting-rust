use macroquad::color::WHITE;
use macroquad::prelude::draw_rectangle;
use world::map::{Map, TileType};

pub fn render_map(map: &Map, scale: f32) {
    render_2d_map(map, scale);
}

fn render_2d_map(map: &Map, scale: f32) {
    for (row_index, tile_rows) in map.get_tiles().chunks(map.get_width()).enumerate() {
        for (index, tile_type) in tile_rows.iter().enumerate() {
            if tile_type == &TileType::Wall {
                draw_rectangle(
                    index as f32 * scale,
                    row_index as f32 * scale,
                    scale,
                    scale,
                    WHITE,
                );
            }
        }
    }
}