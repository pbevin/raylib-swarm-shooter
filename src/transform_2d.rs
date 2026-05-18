use raylib::prelude::*;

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
