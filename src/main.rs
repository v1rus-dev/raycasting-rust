
use macroquad::color::BLACK;
use macroquad::input::{set_cursor_grab, show_mouse};
use macroquad::prelude::get_frame_time;
use macroquad::window::{Conf, clear_background, next_frame};
use debug::debug::Debug;
use input::input::Input;
use map::map::load_map_from_file;
use raycaster::app::App;
use systems::systems::Systems;
use world::world::World;

const WINDOW_WIDTH: i32 = 640;
const WINDOW_HEIGHT: i32 = 480;

#[macroquad::main(get_conf)]
async fn main() {
    let systems = Systems::new();
    let map = load_map_from_file("maps/level1.txt").unwrap();
    let input = Input::new();
    let world = World::new(map);
    let debug = Debug::new(true);
    let mut app = App::new(world, systems, input, debug);

    show_mouse(false);
    set_cursor_grab(true);

    loop {
        app.update(WINDOW_WIDTH, WINDOW_HEIGHT, get_frame_time());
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
