use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use raylib::prelude::*;

use crate::resource_keys::ResourceKey;
use crate::resource_manager::get_texture;
use crate::transform_2d::Transform2D;

static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

pub struct Sprite {
    pub texture: Arc<Texture2D>,
    /// The pivot point of the sprite, where the rotation is applied. 0.5, 0.5 is the center of the sprite.
    pub pivot: Vector2,
    /// An offset to add to the rotation of the sprite to make it point in the positive x direction.
    pub rotation_offset: f32,
    /// The width of each frame in the sprite sheet.
    pub frame_width: usize,
    /// The height of each frame in the sprite sheet.
    pub frame_height: usize,
    /// The number of frames in the sprite sheet.
    pub frame_count: usize,
    /// The current frame of the sprite.
    pub current_frame: usize,
    /// The timer for the current frame; we increment frame_count whenever this reaches frame_duration.
    pub timer: f32,
    /// The duration of each frame in seconds.
    pub frame_duration: f32,
    /// The source rectangle for each frame in the sprite sheet.
    pub src_rects: Vec<Rectangle>,
}

impl Sprite {
    pub fn new(resource_key: ResourceKey) -> Self {
        let texture = get_texture(resource_key);
        let frame_width = texture.width() as usize;
        let frame_height = texture.height() as usize;
        Self {
            texture,
            pivot: Vector2::new(0.5, 0.5),
            frame_width,
            frame_height,
            frame_count: 1,
            current_frame: 0,
            rotation_offset: 0.0,
            frame_duration: 0.0,
            timer: 0.0,
            src_rects: vec![Rectangle {
                x: 0.0,
                y: 0.0,
                width: frame_width as f32,
                height: frame_height as f32,
            }],
        }
    }

    pub fn new_animated(
        resource_key: ResourceKey,
        frame_width: usize,
        frame_height: usize,
        frame_count: usize,
        fps: f32,
    ) -> Self {
        let texture = get_texture(resource_key);
        let mut src_rects = Vec::with_capacity(frame_count);
        let cols = texture.width() as usize / frame_width;
        for i in 0..frame_count {
            let col = i % cols;
            let row = i / cols;
            let src = Rectangle {
                x: col as f32 * frame_width as f32,
                y: row as f32 * frame_height as f32,
                width: frame_width as f32,
                height: frame_height as f32,
            };
            src_rects.push(src);
        }

        Self {
            texture,
            pivot: Vector2::new(0.5, 0.5),
            rotation_offset: 0.0,
            frame_width,
            frame_height,
            frame_count,
            current_frame: 0,
            timer: 0.0,
            frame_duration: if fps > 0.0 { 1.0 / fps } else { 0.0 },
            src_rects,
        }
    }

    pub fn toggle_debug_mode() {
        DEBUG_MODE.fetch_xor(true, Ordering::Relaxed);
    }

    pub fn update(&mut self, dt: f32) {
        if self.frame_duration <= 0.0 || self.frame_count <= 1 {
            return;
        }

        self.timer += dt;

        if self.timer >= self.frame_duration {
            self.current_frame = (self.current_frame + 1) % self.frame_count;
            self.timer = 0.0;
        }
    }

    pub fn draw(&self, transform: Transform2D, d: &mut impl RaylibDraw) {
        let w = self.frame_width as f32 * transform.scale;
        let h = self.frame_height as f32 * transform.scale;

        let src = self.src_rects[self.current_frame];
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
            transform.rotation + self.rotation_offset,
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

    pub fn reset(&mut self) {
        self.current_frame = 0;
        self.timer = 0.0;
    }
}
