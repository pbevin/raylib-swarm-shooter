use std::sync::atomic::{AtomicBool, Ordering};

use raylib::prelude::*;

use crate::transform_2d::Transform2D;

static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

pub struct Sprite {
    pub texture: Texture2D,
    pub pivot: Vector2,
}

impl Sprite {
    pub fn new(texture: Texture2D) -> Self {
        Self {
            texture,
            pivot: Vector2::new(0.5, 0.5),
        }
    }

    pub fn toggle_debug_mode() {
        DEBUG_MODE.fetch_xor(true, Ordering::Relaxed);
    }

    pub fn draw(&self, transform: Transform2D, d: &mut impl RaylibDraw) {
        let w = self.texture.width() as f32 * transform.scale;
        let h = self.texture.height() as f32 * transform.scale;
        let draw_pos = Vector2::new(
            transform.position.x - w * self.pivot.x,
            transform.position.y - h * self.pivot.y,
        );
        d.draw_texture_ex(
            &self.texture,
            draw_pos,
            transform.rotation,
            transform.scale,
            Color::WHITE,
        );

        let debug_mode = DEBUG_MODE.load(Ordering::Relaxed);
        if debug_mode {
            d.draw_circle(
                transform.position.x as i32,
                transform.position.y as i32,
                2.0,
                Color::RED,
            );
        }
    }
}
