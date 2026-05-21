use raylib::prelude::*;

use crate::resource_keys::ResourceKey;
use crate::sprite::Sprite;
use crate::swarmutils::{angle_to_target_degrees, random_float};
use crate::transform_2d::Transform2D;

#[derive()]
pub struct Enemy {
    transform: Transform2D,
    sprite: Sprite,
    speed: f32,
    retarget_timer: f32,
    retarget_min_time: f32,
    retarget_max_time: f32,
}

impl Enemy {
    pub fn new() -> Self {
        let mut transform = Transform2D::default();
        transform.scale = 1.0;
        let mut sprite = Sprite::new_animated(ResourceKey::CockroachMove, 64, 64, 8, 8.0);
        sprite.rotation_offset = 90.0;

        Self {
            transform,
            sprite,
            speed: 80.0,
            retarget_timer: 0.0,
            retarget_min_time: 1.0,
            retarget_max_time: 2.0,
        }
    }

    pub fn retarget(&mut self, player_position: Vector2) {
        self.transform.look_at(player_position);
        self.retarget_timer = random_float(self.retarget_min_time, self.retarget_max_time);
    }

    pub fn set_position(&mut self, position: Vector2) {
        self.transform.position = position;
    }

    pub fn update(&mut self, dt: f32, player_position: Vector2) {
        self.retarget_timer -= dt;
        if self.retarget_timer < 0.0 {
            self.retarget(player_position);
        }
        self.transform.move_forward(self.speed * dt);
        self.sprite.update(dt);
    }

    pub fn draw(&self, d: &mut impl RaylibDraw) {
        self.sprite.draw(self.transform, d);
    }
}
