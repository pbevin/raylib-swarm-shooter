use raylib::math::Vector2;

pub const BASE_W: u32 = 1280;
pub const BASE_H: u32 = 720;

pub const HALF_W: u32 = BASE_W / 2;
pub const HALF_H: u32 = BASE_H / 2;

pub const PLAYER_SCALE: f32 = 0.3;
pub const PLAYER_SPEED: f32 = 200.0;
pub const AIM_SENSITIVITY: f32 = 0.15;
pub const PLAYER_PIVOT: Vector2 = Vector2::new(0.31, 0.58);
pub const PLAYER_MUZZLE_OFFSET: Vector2 = Vector2::new(64.0, 8.0);

pub const COLLISION_THRESHOLD: u8 = 240;
