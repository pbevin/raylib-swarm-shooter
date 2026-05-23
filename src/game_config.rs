use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use raylib::math::Vector2;

pub const OFFSCREEN_POSITION
: Vector2 = Vector2::new(-9999.0, -9999.0);
pub const BOUNDS_MARGIN: f32 = 100.0;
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

static MAP_W: AtomicI32 = AtomicI32::new(0);
static MAP_H: AtomicI32 = AtomicI32::new(0);

pub fn set_map_size(w: i32, h: i32) {
    MAP_W.store(w, Ordering::Relaxed);
    MAP_H.store(h, Ordering::Relaxed);
}

pub fn get_map_size() -> Vector2 {
    Vector2::new(
        MAP_W.load(Ordering::Relaxed) as f32,
        MAP_H.load(Ordering::Relaxed) as f32,
    )
}

pub fn is_outside_map(position: Vector2) -> bool {
    position.x < -BOUNDS_MARGIN
        || position.x > get_map_size().x + BOUNDS_MARGIN
        || position.y < -BOUNDS_MARGIN
        || position.y > get_map_size().y + BOUNDS_MARGIN
}

static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

pub fn toggle_debug() {
    DEBUG_MODE.fetch_xor(true, Ordering::Relaxed);
}


pub fn is_debug_mode() -> bool {
    DEBUG_MODE.load(Ordering::Relaxed)
}
