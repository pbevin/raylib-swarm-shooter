use raylib::prelude::*;

use crate::game_config;
use crate::transform_2d::Transform2D;

pub struct CircleCollider {
    pub radius: f32,
    pub transform: Transform2D,
}

impl CircleCollider {
    pub fn new(radius: f32, transform: Transform2D) -> Self {
        Self { radius, transform }
    }

    pub fn draw_debug(&self, d: &mut impl RaylibDraw) {
        if !game_config::is_debug_mode() {
            return;
        }
        d.draw_circle_lines(
            self.transform.position.x as i32,
            self.transform.position.y as i32,
            self.radius,
            Color::GREEN,
        );
    }

    pub fn collides_with(&self, other: &CircleCollider) -> bool {
        let d2 = (self.transform.position - other.transform.position).length_sqr();
        let r2 = self.radius + other.radius;
        d2 < r2 * r2
    }
}
