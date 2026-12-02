use crate::vec2::Vec2;

pub struct Player {
    position: Vec2,
    direction: Vec2,
    speed: f32,
}

impl Player {
    pub fn new(position: Vec2, direction: Vec2, speed: f32) -> Self {
        Self {
            position,
            direction,
            speed,
        }
    }

    pub fn get_position(&self) -> Vec2 {
        self.position
    }

    pub fn get_direction(&self) -> Vec2 {
        self.direction
    }
    
    pub fn get_speed(&self) -> f32 {
        self.speed
    }
    
    pub fn update_speed(&mut self, speed: f32) {
        self.speed = speed;
    }
}