use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use raylib::prelude::*;

use crate::resource_keys::ResourceKey;
use crate::resource_manager::get_texture;
use crate::transform_2d::Transform2D;

static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

pub struct Sprite {
    pub texture: Arc<Texture2D>,
    pub pivot: Vector2,
}

impl Sprite {
    pub fn new(resource_key: ResourceKey) -> Self {
        let texture = get_texture(resource_key);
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

        let src = Rectangle {
            x: 0.0,
            y: 0.0,
            width: self.texture.width() as f32,
            height: self.texture.height() as f32,
        };

        let dest = Rectangle {
            x: transform.position.x,
            y: transform.position.y,
            width: w,
            height: h,
        };

        let origin = Vector2::new(w * self.pivot.x, h * self.pivot.y);

        d.draw_texture_pro(
            self.texture.as_ref(),
            src,
            dest,
            origin,
            transform.rotation,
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
