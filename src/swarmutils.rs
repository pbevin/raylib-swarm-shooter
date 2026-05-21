use rand::RngExt;
use raylib::math::Vector2;

pub fn direction(angle_degrees: f32) -> Vector2 {
    let radians = angle_degrees.to_radians();
    Vector2::new(radians.cos(), radians.sin())
}

pub fn random_float(min: f32, max: f32) -> f32 {
    rand::rng().random_range(min..max)
}

pub fn angle_to_target_degrees(from: Vector2, to: Vector2) -> f32 {
    let delta = to - from;
    (delta.y.atan2(delta.x)).to_degrees()
}
