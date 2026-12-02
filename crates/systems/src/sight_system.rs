use player::player::Player;
use raycasting::cast_result::CastResult;

pub struct SightSystem {}

impl SightSystem {
    pub fn new() -> Self {
        Self { }
    }

    pub fn update(&self, player: &Player, sight_buffer: &mut [Option<CastResult>]) {
        
    }
}