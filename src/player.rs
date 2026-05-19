use std::sync::Arc;

use raylib::prelude::*;

use crate::collision_map::CollisionMap;
use crate::game_config;
use crate::movement::Movement;
use crate::movement_state::MovementState;
use crate::resource_keys::ResourceKey;
use crate::sprite::Sprite;
use crate::transform_2d::Transform2D;

pub struct Player {
    pub transform: Transform2D,
    pub sprite: Sprite,
    pub movement: Movement,
    pub collision_map: Option<Arc<CollisionMap>>,
    pub muzzle_offset: Vector2,
}

impl Player {
    pub fn new(resource_key: ResourceKey) -> Self {
        let mut sprite = Sprite::new(resource_key);
        sprite.pivot = game_config::PLAYER_PIVOT;
        let transform = Transform2D {
            scale: game_config::PLAYER_SCALE,
            ..Default::default()
        };
        let movement = Movement {
            speed: game_config::PLAYER_SPEED,
        };
        Self {
            transform,
            sprite,
            movement,
            collision_map: None,
            muzzle_offset: game_config::PLAYER_MUZZLE_OFFSET,
        }
    }

    pub fn set_collision_map(&mut self, collision_map: Arc<CollisionMap>) {
        self.collision_map = Some(collision_map);
    }

    pub fn set_position(&mut self, position: Vector2) {
        self.transform.position = position;
    }

    pub fn position(&self) -> Vector2 {
        self.transform.position
    }

    pub fn firing_position(&self) -> Vector2 {
        let rotate_radians = self.transform.rotation.to_radians();
        let rotated_offset = self.muzzle_offset.rotated(rotate_radians);
        self.transform.position + rotated_offset
    }

    pub fn draw(&self, d: &mut impl RaylibDraw) {
        self.sprite.draw(self.transform, d);
    }

    pub fn update(&mut self, movement_state: &MovementState, dt: f32) {
        self.movement.update(
            &mut self.transform,
            movement_state,
            dt,
            self.collision_map.as_deref(),
        );
    }
}
