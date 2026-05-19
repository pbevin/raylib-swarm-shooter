use std::cell::UnsafeCell;

use raylib::prelude::*;

use crate::game_config;

pub struct CollisionMap {
    image: UnsafeCell<Image>,
}

impl CollisionMap {
    pub fn new(image: Image) -> Self {
        Self {
            image: UnsafeCell::new(image),
        }
    }

    pub fn is_walkable(&self, x: f32, y: f32) -> bool {
        // SAFETY: GetImageColor doesn't mutate; the &mut requirement is a raylib-rs bug.
        let image = unsafe { &mut *self.image.get() };
        let color = image.get_color(x as i32, y as i32);
        color.r >= game_config::COLLISION_THRESHOLD
    }
}
