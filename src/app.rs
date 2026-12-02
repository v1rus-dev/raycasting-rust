use input::input_system::InputSystem;
use player::player::Player;
use player::player_controller::PlayerController;
use world::map::Map;
use crate::debug::Debug;

pub struct App {
    input_system: InputSystem,
    player: Player,
    player_controller: PlayerController,
    map: Map,
    debug: Debug,
}

impl App {
    pub fn  new(input_system: InputSystem, player: Player, player_controller: PlayerController, map: Map, debug: Debug) -> Self {
        Self {
            input_system,
            player,
            player_controller,
            map,
            debug,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        self.input_system.read_inputs();
        
        self.player_controller.update(&mut self.player, &self.input_system, delta_time);
    }
    
    pub fn get_player(&self) -> &Player {
        &self.player
    }
    
    pub fn get_mut_player(&mut self) -> &mut Player {
        &mut self.player
    }
    
    pub fn get_map(&self) -> &Map {
        &self.map
    }

    
    pub fn get_debug(&self) -> &Debug {
        &self.debug
    }

    
    pub fn get_input_system(&self) -> &InputSystem {
        &self.input_system
    }
}