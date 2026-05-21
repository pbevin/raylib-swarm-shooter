use raylib::prelude::*;

use crate::swarmutils::{angle_to_target_degrees, direction};

#[derive(Debug, Clone, Copy)]
pub struct Transform2D {
    pub position: Vector2,
    pub rotation: f32,
    pub scale: f32,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            position: Vector2::new(0.0, 0.0),
            rotation: 0.0,
            scale: 1.0,
        }
    }
}

impl Transform2D {
    pub fn move_forward(&mut self, distance: f32) {
        self.translate(direction(self.rotation) * distance);
    }

    pub fn translate(&mut self, translation: Vector2) {
        self.position += translation;
    }

    pub fn look_at(&mut self, target: Vector2) {
        self.rotation = angle_to_target_degrees(self.position, target);
    }
}
