use map::map::Map;
use math::vec2::Vec2;
use crate::cast_result::CastResult;
use crate::ray_cast::cast;

pub struct RayCastSystem {}

impl RayCastSystem {
    
    pub fn new() -> Self {
        Self {}
    }

    pub fn cast(map: &Map, from: Vec2, direction: Vec2, max_length: f32) -> Option<CastResult> {
        let direction = if direction.is_normalized() { direction } else { direction.normalized() };
        
        None
    }

    pub fn cast_list(map: &Map, result: &mut Vec<Option<CastResult>>, from: Vec2, directions: &[Vec2], max_length: f32) {
        result.clear();
        for direction in directions {
            result.push(cast(from, map, *direction, max_length));
        }
    }

}