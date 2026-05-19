use raylib::prelude::*;

use crate::resource_keys::ResourceKey;
use crate::sprite::Sprite;
use crate::transform_2d::Transform2D;

pub struct Bullet {
    pub transform: Transform2D,
    pub sprite: Sprite,
    pub velocity: Vector2,
}

impl Bullet {
    pub fn new(pos: Vector2, angle: f32, speed: f32) -> Self {
        let transform = Transform2D {
            position: pos,
            rotation: angle,
            scale: 0.5,
            ..Default::default()
        };
        let mut sprite = Sprite::new(ResourceKey::Bullet);
        sprite.frame_width = 32;
        sprite.frame_height = 17;
        let rad = angle.to_radians();
        let velocity = Vector2::new(rad.cos(), rad.sin()) * speed;
        Self {
            transform,
            sprite,
            velocity,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.transform.position += self.velocity * dt;
    }

    pub fn draw(&self, d: &mut impl RaylibDraw) {
        self.sprite.draw(self.transform, d);
    }
}
