use std::sync::Arc;

use anyhow::Result;
use raylib::prelude::*;

use self::bullet_manager::BulletManager;
use self::collision_map::CollisionMap;
use self::enemy_manager::EnemyManager;
use self::game_input::GameInput;
use self::player::Player;
use self::resource_keys::ResourceKey;
use self::resource_manager::{get_image, get_texture, init_resource_manager};
use self::swarmutils::random_float;

mod bullet;
mod bullet_manager;
mod circle_collider;
mod collision_map;
mod enemy;
mod enemy_manager;
mod game_config;
mod game_input;
mod movement;
mod movement_state;
mod pixel_map;
mod player;
mod resource_keys;
mod resource_manager;
mod sprite;
mod swarmutils;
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
    rl.disable_cursor();

    init_resource_manager(&mut rl, &thread)?;

    let background = get_texture(ResourceKey::GameBg);
    let collision_image = get_image(ResourceKey::GameBgCollision);
    let collision_map = Arc::new(CollisionMap::new(collision_image));

    game_config::set_map_size(background.width(), background.height());
    let map_size = game_config::get_map_size();

    let mut render_texture =
        rl.load_render_texture(&thread, game_config::BASE_W, game_config::BASE_H)?;

    let mut player = Player::new(ResourceKey::Player);
    player.set_position(map_size * 0.5);
    player.set_collision_map(collision_map.clone());

    let mut gi = GameInput::default();

    let mut camera = Camera2D {
        zoom: 1.0,
        target: player.position(),
        offset: Vector2::new(game_config::HALF_W as f32, game_config::HALF_H as f32),
        ..Default::default()
    };

    let mut bullets = BulletManager::new();

    // NB: In this Rust code, the enemy doesn't keep track of the player object; we
    // pass it in as a parameter to the update method. This means we don't have to
    // think about object ownership and lifetimes.
    let mut enemies = EnemyManager::new();
    enemies.spawn(map_size * 0.5 + Vector2::new(200.0, 0.0));

    while !rl.window_should_close() {
        if rl.is_key_pressed(KeyboardKey::KEY_F1) {
            game_config::toggle_debug();
        }
        if rl.is_key_pressed(KeyboardKey::KEY_L) {
            // deploy the swarm!
            for _ in 0..12 {
                enemies.spawn(Vector2::new(
                    random_float(0.0, map_size.x),
                    random_float(0.0, map_size.y),
                ));
            }
        }

        let dt = rl.get_frame_time();

        gi.update(&mut rl);
        if gi.state().shoot {
            bullets.spawn_bullet(player.firing_position(), gi.state().aim_angle);
        }
        player.update(gi.state(), dt);
        enemies.update(dt, player.position());
        bullets.update(dt);

        for bullet in bullets.iter_mut() {
            for enemy in enemies.iter_mut() {
                if bullet.collider().collides_with(&enemy.collider()) {
                    bullet.deactivate();
                    enemy.deactivate();
                    break;
                }
            }
        }

        camera.target = player.position();
        camera.target.x = camera.target.x.clamp(
            game_config::HALF_W as f32,
            map_size.x - game_config::HALF_W as f32,
        );
        camera.target.y = camera.target.y.clamp(
            game_config::HALF_H as f32,
            map_size.y - game_config::HALF_H as f32,
        );

        let mut d = rl.begin_texture_mode(&thread, &mut render_texture);
        let mut d_camera = d.begin_mode2D(camera);
        d_camera.clear_background(Color::BLACK);
        d_camera.draw_texture(background.as_ref(), 0, 0, Color::WHITE);
        d_camera.draw_texture(
            get_texture(ResourceKey::GameFg).as_ref(),
            0,
            0,
            Color::WHITE,
        );
        player.draw(&mut d_camera);
        bullets.draw(&mut d_camera);
        enemies.draw(&mut d_camera);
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
            &format!("Aim: {:.1}", player.transform.rotation),
            512,
            game_config::BASE_H as i32 - 24,
            20,
            Color::LIME,
        );
        d.draw_text(
            &format!(
                "Bullets: {}/{}, Enemies: {}/{}",
                bullets.count_alive(),
                bullets.len(),
                enemies.count_alive(),
                enemies.len()
            ),
            768,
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
