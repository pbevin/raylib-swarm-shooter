use raylib::math::Vector2;

pub fn direction(angle_degrees: f32) -> Vector2 {
    let radians = angle_degrees.to_radians();
    Vector2::new(radians.cos(), radians.sin())
}
