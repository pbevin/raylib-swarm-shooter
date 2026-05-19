use std::sync::Arc;

use anyhow::Result;
use raylib::prelude::*;

use self::collision_map::CollisionMap;
use self::player::Player;
use self::sprite::Sprite;

mod collision_map;
mod game_config;
mod movement;
mod player;
mod sprite;
mod transform_2d;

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
    let collision_texture = Image::load_image("assets/images/gameBgCollision.png")?;

    let collision_map = Arc::new(CollisionMap::new(collision_texture));

    let map_w = walls.width() as f32;
    let map_h = walls.height() as f32;

    let mut render_texture =
        rl.load_render_texture(&thread, game_config::BASE_W, game_config::BASE_H)?;

    let mut player = Player::new(player_texture);
    player.set_position(Vector2::new(map_w * 0.5, map_h * 0.5));
    player.set_collision_map(collision_map.clone());

    let mut camera = Camera2D {
        zoom: 1.0,
        target: player.position(),
        offset: Vector2::new(game_config::HALF_W as f32, game_config::HALF_H as f32),
        ..Default::default()
    };

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        // Movement controls
        let move_x = (rl.is_key_down(KeyboardKey::KEY_D) as i32
            - rl.is_key_down(KeyboardKey::KEY_A) as i32) as f32;
        let move_y = (rl.is_key_down(KeyboardKey::KEY_S) as i32
            - rl.is_key_down(KeyboardKey::KEY_W) as i32) as f32;

        if rl.is_key_pressed(KeyboardKey::KEY_F1) {
            Sprite::toggle_debug_mode();
        }

        let move_dir = Vector2::new(move_x, move_y).normalized();
        player.update(move_dir, dt);

        camera.target = player.position();
        camera.target.x = camera.target.x.clamp(
            game_config::HALF_W as f32,
            map_w - game_config::HALF_W as f32,
        );
        camera.target.y = camera.target.y.clamp(
            game_config::HALF_H as f32,
            map_h - game_config::HALF_H as f32,
        );

        let mut d: RaylibTextureMode<'_, RaylibHandle> =
            rl.begin_texture_mode(&thread, &mut render_texture);
        let mut d_camera: RaylibMode2D<'_, RaylibTextureMode<'_, RaylibHandle>> =
            d.begin_mode2D(camera);
        d_camera.clear_background(Color::BLACK);
        d_camera.draw_texture(&background, 0, 0, Color::WHITE);
        d_camera.draw_texture(&walls, 0, 0, Color::WHITE);
        player.draw(&mut d_camera);
        drop(d_camera);

        // Status bar / debug text
        d.draw_rectangle(
            0,
            game_config::BASE_H as i32 - 32,
            game_config::BASE_W as i32,
            32,
            Color::DARKBLUE.alpha(0.6),
        );
        d.draw_text(
            &format!(
                "Player: {}, {}",
                player.position().x as i32,
                player.position().y as i32
            ),
            10,
            game_config::BASE_H as i32 - 24,
            20,
            Color::LIME,
        );
        d.draw_text(
            &format!(
                "Camera:{}, {}",
                camera.target.x as i32, camera.target.y as i32
            ),
            256,
            game_config::BASE_H as i32 - 24,
            20,
            Color::LIME,
        );
        d.draw_text(
            &format!("Map: {}, {}", map_w as i32, map_h as i32),
            512,
            game_config::BASE_H as i32 - 24,
            20,
            Color::LIME,
        );
        drop(d);

        // Figure out the scale and offset to fit the render texture to the screen
        let scale = min(
            rl.get_screen_width() as f32 / game_config::BASE_W as f32,
            rl.get_screen_height() as f32 / game_config::BASE_H as f32,
        );
        let offset_x = (rl.get_screen_width() as f32 - game_config::BASE_W as f32 * scale) * 0.5;
        let offset_y = (rl.get_screen_height() as f32 - game_config::BASE_H as f32 * scale) * 0.5;
        let src = Rectangle {
            x: 0.0,
            y: 0.0,
            width: game_config::BASE_W as f32,
            height: -(game_config::BASE_H as f32),
        };
        let dest = Rectangle {
            x: offset_x,
            y: offset_y,
            width: game_config::BASE_W as f32 * scale,
            height: game_config::BASE_H as f32 * scale,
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
