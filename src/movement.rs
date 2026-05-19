use raylib::prelude::*;

use crate::collision_map::CollisionMap;
use crate::movement_state::MovementState;
use crate::transform_2d::Transform2D;

pub struct Movement {
    pub speed: f32,
}

impl Movement {
    pub fn update(
        &self,
        transform: &mut Transform2D,
        movement_state: &MovementState,
        dt: f32,
        collision_map: Option<&CollisionMap>,
    ) {
        let _ = movement_state;
        let new_position = transform.position + movement_state.move_dir * self.speed * dt;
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
