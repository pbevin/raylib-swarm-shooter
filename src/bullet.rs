use raylib::prelude::*;

use crate::circle_collider::CircleCollider;
use crate::game_config;
use crate::resource_keys::ResourceKey;
use crate::sprite::Sprite;
use crate::swarmutils::direction;
use crate::transform_2d::Transform2D;

pub struct Bullet {
    pub transform: Transform2D,
    pub sprite: Sprite,
    pub velocity: Vector2,
    pub alive: bool,
    pub collision_radius: f32,
}

impl Bullet {
    pub fn new() -> Self {
        let mut transform = Transform2D::default();
        transform.scale = 0.6;
        let mut sprite = Sprite::new_animated(ResourceKey::Bullet, 32, 17, 2, 5.0);
        sprite.frame_width = 32;
        sprite.frame_height = 17;
        Self {
            transform,
            sprite,
            velocity: Vector2::zero(),
            alive: false,
            collision_radius: 6.0,
        }
    }

    pub fn activate(&mut self, pos: Vector2, angle: f32, speed: f32) {
        self.alive = true;
        self.transform.position = pos;
        self.transform.rotation = angle;
        self.velocity = direction(angle) * speed;
        self.sprite.reset();
    }

    pub fn deactivate(&mut self) {
        self.alive = false;
        self.transform.position = game_config::OFFSCREEN_POSITION;
        self.velocity = Vector2::zero();
    }

    pub fn update(&mut self, dt: f32) {
        if !self.alive {
            return;
        }
        self.transform.translate(self.velocity * dt);
        self.sprite.update(dt);
        if game_config::is_outside_map(self.transform.position) {
            self.deactivate();
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw) {
        if !self.alive {
            return;
        }
        self.sprite.draw(self.transform, d);
        // Rust note: Instead of keeping a persistent collider object, we create a new one each
        // time, which is cheap and doesn't risk dangling pointers.
        self.collider().draw_debug(d);
    }

    pub fn collider(&self) -> CircleCollider {
        CircleCollider::new(self.collision_radius, self.transform)
    }
}
