use input::input_system::InputSystem;
use macroquad::color::BLACK;
use macroquad::input::{set_cursor_grab, show_mouse};
use macroquad::prelude::get_frame_time;
use macroquad::window::{Conf, clear_background, next_frame};
use math::vec2::Vec2;
use player::player::Player;
use player::player_controller::PlayerController;
use raycaster::app::App;
use raycaster::debug::Debug;
use renderer::render::render;
use world::map::load_map_from_file;

const WINDOW_WIDTH: i32 = 640;
const WINDOW_HEIGHT: i32 = 480;

#[macroquad::main(get_conf)]
async fn main() {
    let input_system = InputSystem::new();
    let map = load_map_from_file("maps/level1.txt").unwrap();
    let player = Player::new(
        Vec2::from_grid(map.get_spawn_position()),
        0.0,
        2.0,
        2.0
    );
    let player_controller = PlayerController;
    let debug = Debug::new(true);
    let mut app = App::new(input_system, player, player_controller, map, debug);

    show_mouse(false);
    set_cursor_grab(true);

    loop {
        app.update(get_frame_time());

        clear_background(BLACK);
        render(
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            app.get_map(),
            app.get_player(),
            true,
        );

        next_frame().await;
    }
}

fn get_conf() -> Conf {
    Conf {
        window_title: String::from("falling-sand"),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        fullscreen: false,
        window_resizable: false,
        ..Default::default()
    }
}
