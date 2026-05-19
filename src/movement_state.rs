use raylib::prelude::*;

#[derive(Debug, Default, Clone, Copy)]
pub struct MovementState {
    pub move_dir: Vector2,
    pub aim_angle: f32,
    pub shoot: bool,
}
