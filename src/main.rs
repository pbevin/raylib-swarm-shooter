use anyhow::Result;
use raylib::prelude::*;

const BASE_W: u32 = 1280;
const BASE_H: u32 = 720;

const HALF_W: u32 = BASE_W / 2;
const HALF_H: u32 = BASE_H / 2;

fn min(a: f32, b: f32) -> f32 {
    a.min(b)
}

fn main() -> Result<()> {
    let (mut rl, thread) = raylib::init()
        .size(1920, 1080)
        .resizable()
        .title("Shootem")
        .build();

    rl.set_target_fps(60);

    let background = rl.load_texture(&thread, "assets/images/Floor.png")?;
    let walls = rl.load_texture(&thread, "assets/images/Walls.png")?;
    let player_texture = rl.load_texture(&thread, "assets/images/survivor-idle_shotgun_0.png")?;

    let map_w = walls.width() as f32;
    let map_h = walls.height() as f32;

    let mut render_texture = rl.load_render_texture(&thread, BASE_W, BASE_H)?;

    let mut camera = Camera2D {
        zoom: 1.0,
        target: Vector2::new(400.0, 400.0),
        offset: Vector2::new(HALF_W as f32, HALF_H as f32),
        ..Default::default()
    };

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        // Movement controls
        let move_x = (rl.is_key_down(KeyboardKey::KEY_D) as i32
            - rl.is_key_down(KeyboardKey::KEY_A) as i32) as f32;
        let move_y = (rl.is_key_down(KeyboardKey::KEY_S) as i32
            - rl.is_key_down(KeyboardKey::KEY_W) as i32) as f32;
        camera.target.x += move_x as f32 * 300.0 * dt;
        camera.target.y += move_y as f32 * 300.0 * dt;
        camera.target.x = camera.target.x.clamp(HALF_W as f32, map_w - HALF_W as f32);
        camera.target.y = camera.target.y.clamp(HALF_H as f32, map_h - HALF_H as f32);

        let mut d = rl.begin_texture_mode(&thread, &mut render_texture);
        let mut d_camera = d.begin_mode2D(camera);
        d_camera.clear_background(Color::BLACK);
        d_camera.draw_texture(&background, 0, 0, Color::WHITE);
        d_camera.draw_texture(&walls, 0, 0, Color::WHITE);
        d_camera.draw_texture_ex(
            &player_texture,
            Vector2::new(400.0, 400.0),
            0.0,
            0.3,
            Color::WHITE,
        );
        drop(d_camera);

        d.draw_rectangle(
            0,
            BASE_H as i32 - 32,
            BASE_W as i32,
            32,
            Color::DARKBLUE.alpha(0.6),
        );
        d.draw_text(
            &format!(
                "Camera:{}, {}",
                camera.target.x as i32, camera.target.y as i32
            ),
            10,
            BASE_H as i32 - 20,
            20,
            Color::LIME,
        );
        drop(d);

        // Figure out the scale and offset to fit the render texture to the screen
        let scale = min(
            rl.get_screen_width() as f32 / BASE_W as f32,
            rl.get_screen_height() as f32 / BASE_H as f32,
        );
        let offset_x = (rl.get_screen_width() as f32 - BASE_W as f32 * scale) * 0.5;
        let offset_y = (rl.get_screen_height() as f32 - BASE_H as f32 * scale) * 0.5;
        let src = Rectangle {
            x: 0.0,
            y: 0.0,
            width: BASE_W as f32,
            height: -(BASE_H as f32),
        };
        let dest = Rectangle {
            x: offset_x,
            y: offset_y,
            width: BASE_W as f32 * scale,
            height: BASE_H as f32 * scale,
        };

        // Draw the render texture to the screen
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture_pro(
            &render_texture,
            src,
            dest,
            Vector2::zero(),
            0.0,
            Color::WHITE,
        );
    }

    Ok(())
}
