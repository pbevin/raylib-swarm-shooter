use raylib::prelude::*;

use crate::game_config;
use crate::movement_state::MovementState;

// Translation note: I haven't used the singleton pattern here; instead,
// the code passes the GameInput object around as a parameter.

#[derive(Debug, Default, Clone, Copy)]
pub struct GameInput {
    movement_state: MovementState,
}

impl GameInput {
    pub fn state(&self) -> &MovementState {
        &self.movement_state
    }

    pub fn update(&mut self, rl: &mut RaylibHandle) {
        // Movement controls
        self.movement_state.move_dir.x = (rl.is_key_down(KeyboardKey::KEY_D) as i32
            - rl.is_key_down(KeyboardKey::KEY_A) as i32)
            as f32;
        self.movement_state.move_dir.y = (rl.is_key_down(KeyboardKey::KEY_S) as i32
            - rl.is_key_down(KeyboardKey::KEY_W) as i32)
            as f32;

        self.movement_state.move_dir.normalize();

        let screen_width = rl.get_screen_width() as f32;
        self.movement_state.aim_angle += rl.get_mouse_delta().x
            * (game_config::BASE_W as f32 / screen_width)
            * game_config::AIM_SENSITIVITY;

        self.movement_state.shoot = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    }
}
