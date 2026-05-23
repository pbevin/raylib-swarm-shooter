use raylib::prelude::*;

use crate::bullet::Bullet;

pub struct BulletManager {
    pool: Vec<Bullet>,
    speed: f32,
}

impl BulletManager {
    pub fn new() -> Self {
        Self {
            pool: Vec::new(),
            speed: 600.0,
        }
    }

    pub fn len(&self) -> usize {
        self.pool.len()
    }

    pub fn count_alive(&self) -> usize {
        self.pool.iter().filter(|bullet| bullet.alive).count()
    }

    /// Iterate over the bullets in the manager. Only returns alive bullets.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Bullet> {
        self.pool.iter_mut().filter(|bullet| bullet.alive)
    }

    pub fn spawn_bullet(&mut self, pos: Vector2, angle: f32) {
        for bullet in self.pool.iter_mut() {
            if !bullet.alive {
                bullet.activate(pos, angle, self.speed);
                return;
            }
        }

        // No free bullets, so spawn a new one
        let mut bullet = Bullet::new();
        bullet.activate(pos, angle, self.speed);
        self.pool.push(bullet);
    }

    pub fn update(&mut self, dt: f32) {
        for bullet in self.pool.iter_mut() {
            bullet.update(dt);
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw) {
        for bullet in self.pool.iter() {
            bullet.draw(d);
        }
    }
}
