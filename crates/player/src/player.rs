use std::f32::consts::TAU;
use math::vec2::Vec2;

pub struct Player {
    position: Vec2,
    rotation: f32,
    speed: f32,
    rotation_speed: f32,
}

impl Player {
    pub fn new(position: Vec2, rotation: f32, speed: f32, rotation_speed: f32) -> Self {
        Self {
            position,
            rotation,
            speed,
            rotation_speed,
        }
    }

    pub fn get_position(&self) -> Vec2 {
        self.position
    }

    pub fn update_position(&mut self, new_position: Vec2) {
        println!("New position: {:?}", new_position);
        self.position = new_position;
    }

    pub fn get_rotation(&self) -> f32 {
        self.rotation
    }

    pub fn get_direction(&self) -> Vec2 {
        Vec2::new(self.rotation.cos(), self.rotation.sin())
    }

    pub fn update_rotation(&mut self, rotation: f32) {
        self.rotation = rotation.rem_euclid(TAU)
    }

    pub fn get_speed(&self) -> f32 {
        self.speed
    }

    pub fn update_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    pub fn get_rotation_speed(&self) -> f32 {
        self.rotation_speed
    }

    pub fn update_rotation_speed(&mut self, rotation_speed: f32) {
        self.rotation_speed = rotation_speed;
    }
}