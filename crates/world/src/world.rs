use map::map::Map;
use math::vec2::Vec2;
use player::player::Player;
use raycasting::cast_result::CastResult;

pub struct World {
    pub map: Map,
    pub player: Player,
    pub sight_rays: Vec<Option<CastResult>>
}

impl World {
    pub fn new(map: Map) -> Self {
        let player = Player::new(
            Vec2::from_grid(map.get_spawn_position()),
            0.0,
            2.0,
            2.0
        );
        Self { map, player, sight_rays: vec![] }
    }
    
}