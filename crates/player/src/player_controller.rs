use crate::player::Player;
use input::input_system::{InputSystem, InputType};
use math::vec2::Vec2;

pub struct PlayerController;

impl PlayerController {
    pub fn update(&self, player: &mut Player, input_system: &InputSystem, delta_time: f32) {
        Self::update_direction(player, input_system, delta_time);
        Self::update_position(player, input_system, delta_time);
    }

    fn update_position(player: &mut Player, input_system: &InputSystem, delta_time: f32) {
        let mut result_direction: Vec2 = Vec2::ZERO;

        let sight_direction = player.get_vector_direction();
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
        if result_direction != Vec2::ZERO {
            result_direction = result_direction.normalized();
        }

        println!("Result direction: {:?}", result_direction);

        let translate = result_direction * player.get_speed() * delta_time;

        let updated_pos = player.get_position() + translate;

        if updated_pos != player.get_position() {
            player.update_position(updated_pos);
        }
    }

    fn update_direction(player: &mut Player, input_system: &InputSystem, delta_time: f32) {
        let mouse_delta_position = input_system.mouse_delta_position();
        println!("Mouse delta position: {:?}", mouse_delta_position);
        let delta_x_position = mouse_delta_position.x;
        let new_direction = player.get_direction() + delta_x_position * player.get_rotation_speed();
        if player.get_direction() != new_direction {
            player.update_direction(new_direction);
        }
    }
}
