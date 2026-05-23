use raylib::prelude::*;

use crate::enemy::Enemy;

pub struct EnemyManager {
    enemies: Vec<Enemy>,
}

impl EnemyManager {
    pub fn new() -> Self {
        Self {
            enemies: Vec::new(),
        }
    }

    pub fn spawn(&mut self, position: Vector2) {
        for enemy in self.enemies.iter_mut() {
            if !enemy.is_alive() {
                enemy.activate(position);
                return;
            }
        }
        let mut enemy = Enemy::new();
        enemy.activate(position);
        self.enemies.push(enemy);
    }

    pub fn update(&mut self, dt: f32, player_position: Vector2) {
        self.enemies
            .iter_mut()
            .for_each(|enemy| enemy.update(dt, player_position));
    }

    pub fn draw(&self, d: &mut impl RaylibDraw) {
        self.enemies.iter().for_each(|enemy| enemy.draw(d));
    }

    pub fn deactivate_all(&mut self) {
        self.enemies.iter_mut().for_each(|enemy| enemy.deactivate());
    }

    pub fn len(&self) -> usize {
        self.enemies.len()
    }

    pub fn count_alive(&self) -> usize {
        self.enemies.iter().filter(|enemy| enemy.is_alive()).count()
    }
}
