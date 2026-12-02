use crate::map::render_map;
use crate::player::render_player;
use macroquad::color::{BLACK, WHITE};
use macroquad::shapes::draw_line;
use macroquad::window::clear_background;
use debug::debug::Debug;
use map::map::Map;
use player::player::Player;
use world::world::World;

pub fn render(window_width: i32, window_height: i32, world: &World, debug: &Debug) {
    clear_background(BLACK);
    let scale = process_scale(&world.map, window_width, window_height);

    render_map(&world.map, scale);
    render_player(&world.player, scale);

    if debug.get_draw_sight_direction() {
        render_sight_direction(&world.player, scale)
    }
}


pub fn render_sight_direction(player: &Player, scale: f32) {
    let player_position = player.get_position() * scale;
    let end_of_ray = player_position + (player.get_direction().normalized() * 30.0);
    draw_line(
        player_position.x,
        player_position.y,
        end_of_ray.x,
        end_of_ray.y,
        1.0,
        WHITE,
    );
}
fn process_scale(map: &Map, window_width: i32, window_height: i32) -> f32 {
    let scale_x = window_width as f32 / map.get_width() as f32;
    let scale_y = window_height as f32 / map.get_height() as f32;
    scale_x.min(scale_y)
}
