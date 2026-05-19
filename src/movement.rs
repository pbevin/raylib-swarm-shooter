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
        let new_x = transform.position.x + movement_state.move_dir.x * self.speed * dt;
        let new_y = transform.position.y + movement_state.move_dir.y * self.speed * dt;

        transform.rotation = movement_state.aim_angle;

        if let Some(collision_map) = collision_map {
            if collision_map.is_walkable(new_x, transform.position.y) {
                transform.position.x = new_x;
            }
            if collision_map.is_walkable(transform.position.x, new_y) {
                transform.position.y = new_y;
            }
        } else {
            transform.position.x = new_x;
            transform.position.y = new_y;
        }
    }
}
