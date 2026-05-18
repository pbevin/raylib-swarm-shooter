use raylib::prelude::*;

use crate::transform_2d::Transform2D;


pub struct Movement {
    pub speed: f32,
}

impl Movement {
    pub fn update(&self, transform: &mut Transform2D, move_dir: Vector2, dt: f32) {
        transform.position.x += move_dir.x * self.speed * dt;
        transform.position.y += move_dir.y * self.speed * dt;
    }
}
