use std::sync::Arc;

use crate::game_config;
use crate::pixel_map::PixelMap;

pub struct CollisionMap {
    image: Arc<PixelMap>,
}

impl CollisionMap {
    pub fn new(image: Arc<PixelMap>) -> Self {
        Self { image }
    }

    pub fn is_walkable(&self, x: f32, y: f32) -> bool {
        let color = self.image.get_color(x as i32, y as i32);
        color.r >= game_config::COLLISION_THRESHOLD
    }
}
