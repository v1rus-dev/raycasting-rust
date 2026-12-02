use debug::debug::Debug;
use input::input::Input;
use renderer::render::render;
use systems::systems::Systems;
use world::world::World;

pub struct App {
    // systems: System
    world: World,
    systems: Systems,
    input: Input,
    debug: Debug,
}

impl App {
    pub fn  new(world: World, systems: Systems, input: Input, debug: Debug) -> Self {
        Self {
            world,
            systems,
            input,
            debug,
        }
    }

    pub fn update(&mut self, window_width: i32, window_height: i32, delta_time: f32) {
        self.input.read_inputs();
        self.systems.get_player_controller().update(self.world.get_player_mut(), &self.input, delta_time);
        self.systems.get_sight_system().update(self.world.get_player(), self.world.get_sight_rays_mut());
        render(window_width, window_height, &self.world, &self.debug);
    }
}