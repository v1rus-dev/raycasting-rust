use crate::player::Player;
use input::input_system::{InputSystem, InputType};
use math::vec2::Vec2;

pub struct PlayerController;

impl PlayerController {
    pub fn update(&self, player: &mut Player, input_system: &InputSystem, delta_time: f32) {
        let mut result_direction: Vec2 = Vec2::ZERO;

        let sight_direction = player.get_direction();
        let perpendicular_direction = sight_direction.perpendicular();

        if input_system.is_active(InputType::KeyDownW) {
            result_direction = result_direction + sight_direction;
        }
        if input_system.is_active(InputType::KeyDownA) {
            result_direction = result_direction - perpendicular_direction;
        }
        if input_system.is_active(InputType::KeyDownS) {
            result_direction = result_direction - sight_direction;
        }
        if input_system.is_active(InputType::KeyDownD) {
            result_direction = result_direction + perpendicular_direction;
        }
        result_direction = result_direction.normalized();

        println!("Result direction: {:?}", result_direction);

        let translate = result_direction * player.get_speed() * delta_time;

        let updated_pos = player.get_position() + translate;

        if updated_pos != player.get_position() {
            player.update_position(updated_pos);
        }
    }
}
