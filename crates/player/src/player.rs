use math::vec2::Vec2;

pub struct Player {
    position: Vec2,
    direction: Vec2,
    speed: f32,
}

impl Player {
    pub fn new(position: Vec2, rotation: Vec2, speed: f32) -> Self {
        Self {
            position,
            direction: rotation,
            speed,
        }
    }

    pub fn get_position(&self) -> Vec2 {
        self.position
    }

    pub fn update_position(&mut self, new_position: Vec2) {
        println!("New position: {:?}", new_position);
        self.position = new_position;
    }

    pub fn get_direction(&self) -> Vec2 {
        self.direction
    }

    pub fn update_direction(&mut self, rotation: Vec2) {
        self.direction = rotation;
    }

    pub fn get_speed(&self) -> f32 {
        self.speed
    }

    pub fn update_speed(&mut self, speed: f32) {
        self.speed = speed;
    }
}