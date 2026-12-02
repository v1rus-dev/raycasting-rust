use crate::map::render_map;
use crate::player::render_player;
use macroquad::color::WHITE;
use macroquad::shapes::draw_line;
use player::player::Player;
use world::map::Map;

pub fn render(window_width: i32, window_height: i32, map: &Map, player: &Player, is_draw_sight_direction: bool) {
    let scale = process_scale(map, window_width, window_height);

    render_map(map, scale);
    render_player(player, scale);

    if is_draw_sight_direction {
        render_sight_direction(player, scale)
    }
}

pub fn raycast(window_width: u16, player: &Player) -> Vec<(f32, f32)> {
    let result = vec![(0.0, 0.0); window_width as usize];
    let center_line = window_width / 2;
    // let plane_size = ((player.get_angle_view() / 2) as f32).tan();
    for i in 0..window_width {
        // Подсчет под каждый столбик
    }
    result
}


pub fn render_sight_direction(player: &Player, scale: f32) {
    let player_position = player.get_position() * scale;
    let end_of_ray = player_position + (player.get_vector_direction().normalized() * 30.0);
    draw_line(
        player_position.x,
        player_position.y,
        end_of_ray.x,
        end_of_ray.y,
        1.0,
        WHITE,
    );
}

// fn get_end_of_raycast(player: &Player, map: &Map, scale: f32) -> (usize, usize) {
//     let mut tile_type: TileType = TileType::Empty;
//     let mut end_of_line: (usize, usize) = (0, 0);
//
//     while tile_type == TileType::Empty {
//         let tile = map.get_tile(end_of_line.0, end_of_line.1);
//     }
//
//     end_of_line
// }

fn process_scale(map: &Map, window_width: i32, window_height: i32) -> f32 {
    let scale_x = window_width as f32 / map.get_width() as f32;
    let scale_y = window_height as f32 / map.get_height() as f32;
    scale_x.min(scale_y)
}

/*
std::vector<std::pair<int, int>> ddaLine(double x1, double y1, double x2, double y2) {
    double dx = x2 - x1;
    double dy = y2 - y1;

    int steps = static_cast<int>(std::max(std::abs(dx), std::abs(dy)));
    std::vector<std::pair<int, int>> points;

    if (steps == 0) {
        points.emplace_back(static_cast<int>(std::round(x1)), static_cast<int>(std::round(y1)));
        return points;
    }

    double xInc = dx / steps;
    double yInc = dy / steps;

    double x = x1;
    double y = y1;
    points.reserve(steps + 1);

    for (int i = 0; i <= steps; ++i) {
        points.emplace_back(static_cast<int>(std::round(x)), static_cast<int>(std::round(y)));
        x += xInc;
        y += yInc;
    }

    return points;
}
*/
