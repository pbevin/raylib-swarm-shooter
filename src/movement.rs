use raylib::prelude::*;

use crate::collision_map::CollisionMap;
use crate::transform_2d::Transform2D;

pub struct Movement {
    pub speed: f32,
}

impl Movement {
    pub fn update(
        &self,
        transform: &mut Transform2D,
        move_dir: Vector2,
        dt: f32,
        collision_map: Option<&CollisionMap>,
    ) {
        let new_position = transform.position + move_dir * self.speed * dt;
        if let Some(collision_map) = collision_map {
            if collision_map.is_walkable(new_position.x, transform.position.y) {
                transform.position.x = new_position.x;
            }
            if collision_map.is_walkable(transform.position.x, new_position.y) {
                transform.position.y = new_position.y;
            }
        } else {
            transform.position = new_position;
        }
    }
}
