use macroquad::color::RED;
use macroquad::prelude::draw_circle;
use player::player::Player;

pub fn render_player(player: &Player, scale: f32) {
    let position_x = player.get_position().x * scale;
    let position_y = player.get_position().y * scale;
    draw_circle(position_x, position_y, 6.0, RED);
}