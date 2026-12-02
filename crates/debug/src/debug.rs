pub struct Debug {
    draw_sight_direction: bool
}

impl Debug {
    pub fn new(draw_sight_direction: bool) -> Self {
        Self {
            draw_sight_direction
        }
    }
    
    pub fn default() -> Self {
        Self::new(false)
    }
    
    pub fn get_draw_sight_direction(&self) -> bool {
        self.draw_sight_direction
    }
}
