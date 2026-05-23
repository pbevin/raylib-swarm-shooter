use raylib::prelude::*;

use crate::circle_collider::CircleCollider;
use crate::game_config;
use crate::resource_keys::ResourceKey;
use crate::sprite::Sprite;
use crate::swarmutils::random_float;
use crate::transform_2d::Transform2D;

#[derive()]
pub struct Enemy {
    transform: Transform2D,
    sprite: Sprite,
    speed: f32,
    retarget_timer: f32,
    retarget_min_time: f32,
    retarget_max_time: f32,
    collision_radius: f32,

    alive: bool,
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
            collision_radius: 30.0,
            alive: false,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.alive
    }

    pub fn activate(&mut self, position: Vector2) {
        self.alive = true;
        self.transform.position = position;
        self.retarget_timer = 0.0;
        println!("Enemy activated at {:?}", position);
    }

    pub fn deactivate(&mut self) {
        self.alive = false;
        self.transform.position = game_config::OFFSCREEN_POSITION;
        println!("Enemy deactivated");
    }

    pub fn retarget(&mut self, player_position: Vector2) {
        self.transform.look_at(player_position);
        self.retarget_timer = random_float(self.retarget_min_time, self.retarget_max_time);
    }

    pub fn update(&mut self, dt: f32, player_position: Vector2) {
        if !self.alive {
            return;
        }
        self.retarget_timer -= dt;
        if self.retarget_timer < 0.0 {
            self.retarget(player_position);
        }
        self.transform.move_forward(self.speed * dt);
        self.sprite.update(dt);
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
