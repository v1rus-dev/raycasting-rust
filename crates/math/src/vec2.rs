use std::ops::{Add, Sub, Mul, Neg};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn from_grid(position: (usize, usize)) -> Self {
        Self { x: position.0 as f32, y: position.1 as f32 }
    }
}

impl Add for Vec2 { type Output = Vec2; fn add(self, o: Vec2) -> Vec2 { Vec2::new(self.x + o.x, self.y + o.y) } }
impl Sub for Vec2 { type Output = Vec2; fn sub(self, o: Vec2) -> Vec2 { Vec2::new(self.x - o.x, self.y - o.y) } }
impl Mul<f32> for Vec2 { type Output = Vec2; fn mul(self, k: f32) -> Vec2 { Vec2::new(self.x * k, self.y * k) } }
impl Neg for Vec2 { type Output = Vec2; fn neg(self) -> Vec2 { Vec2::new(-self.x, -self.y) } }

impl Vec2 {
    pub fn length_sq(self) -> f32 { self.x * self.x + self.y * self.y }
    pub fn length(self) -> f32 { self.length_sq().sqrt() }

    pub fn normalized(self) -> Vec2 {
        let len = self.length();
        if len > 1e-6 { self * (1.0 / len) } else { Vec2::ZERO } // защита от деления на 0
    }

    pub fn is_normalized(self) -> bool {
        let epsilon = 1e-6;
        let len = self.length();
        (len - 1.0).abs() <= epsilon
    }

    pub fn lerp(self, to: Vec2, t: f32) -> Vec2 { self + (to - self) * t }

    pub fn perpendicular(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }
}
