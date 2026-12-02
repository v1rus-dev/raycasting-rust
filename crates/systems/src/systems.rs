use crate::sight_system::SightSystem;
use raycasting::ray_cast_system::RayCastSystem;
use crate::player_controller::PlayerController;

pub struct Systems {
    sight_system: SightSystem,
    ray_cast_system: RayCastSystem,
    player_controller: PlayerController,
}

impl Systems {
    pub fn new() -> Self {
        Self {
            sight_system: SightSystem::new(),
            ray_cast_system: RayCastSystem::new(),
            player_controller: PlayerController
        }
    }

    pub fn get_sight_system(&self) -> &SightSystem {
        &self.sight_system
    }

    pub fn get_ray_cast_system(&self) -> &RayCastSystem {
        &self.ray_cast_system
    }

    pub fn get_player_controller(&self) -> &PlayerController {
        &self.player_controller
    }
}