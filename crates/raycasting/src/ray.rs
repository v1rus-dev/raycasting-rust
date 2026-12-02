use math::vec2::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec2,
    pub dir: Vec2, // нормализованный
}

impl Ray {
    pub fn new(origin: Vec2, dir: Vec2) -> Self {
        Self { origin, dir: dir.normalized() }
    }

    pub fn at(&self, t: f32) -> Vec2 {
        self.origin + self.dir * t
    }
}