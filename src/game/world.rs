use macroquad::prelude::*;

use crate::constants::*;
use crate::game::WeaponType;
use crate::runtime::{FrameInput, LayoutContext};
use crate::utils::{check_collision, is_point_in_rect};

pub struct WeaponInventory {
    pub current: WeaponType,
    pub owned: Vec<WeaponType>,
}

impl WeaponInventory {
    pub fn new() -> Self {
        Self {
            current: WeaponType::Basic,
            owned: vec![WeaponType::Basic],
        }
    }

    pub fn owns(&self, weapon_type: WeaponType) -> bool {
        self.owned.contains(&weapon_type)
    }

    pub fn buy(&mut self, weapon_type: WeaponType) {
        if !self.owns(weapon_type) {
            self.owned.push(weapon_type);
        }
    }

    pub fn switch_to(&mut self, weapon_type: WeaponType) {
        if self.owns(weapon_type) {
            self.current = weapon_type;
        }
    }
}

#[derive(Copy, Clone)]
pub struct Entity {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
}

impl Entity {
    pub const fn new() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            vx: 0.0,
            vy: 0.0,
        }
    }
}

pub struct GameWorld {
    pub player: Player,
    pub bullets: [Entity; MAX_BULLETS],
    pub enemies: [Enemy; MAX_ENEMIES],
    pub score: i32,
    pub medals: i32,
    pub bg_scroll_y: f32,
    enemy_spawn_timer: f32,
    pub weapon: WeaponInventory,
}

impl GameWorld {
    pub fn new(layout: &LayoutContext) -> Self {
        let player_w = layout.world(PLAYER_W);
        let player_h = layout.world(PLAYER_H);

        Self {
            player: Player {
                x: screen_width() / 2.0 - player_w / 2.0,
                y: screen_height() - player_h - layout.world(20.0),
                w: player_w,
                h: player_h,
                hp: 3,
                invincible_timer: 0.0,
                fire_cooldown: 0.0,
                is_dragging: false,
                drag_offset_x: 0.0,
                drag_offset_y: 0.0,
            },
            bullets: [Entity::new(); MAX_BULLETS],
            enemies: core::array::from_fn(|_| Enemy::new()),
            score: 0,
            medals: 0,
            bg_scroll_y: 0.0,
            enemy_spawn_timer: 0.0,
            weapon: WeaponInventory::new(),
        }
    }

    pub fn reset(&mut self, layout: &LayoutContext) {
        self.player.hp = 3;
        self.score = 0;
        self.player.w = layout.world(PLAYER_W);
        self.player.h = layout.world(PLAYER_H);
        self.player.x = screen_width() / 2.0 - self.player.w / 2.0;
        self.player.y = screen_height() - self.player.h - layout.world(20.0);
        self.player.invincible_timer = 0.0;
        self.player.fire_cooldown = 0.0;
        self.player.is_dragging = false;

        for enemy in self.enemies.iter_mut() {
            enemy.active = false;
        }
        for bullet in self.bullets.iter_mut() {
            bullet.active = false;
        }
    }

    pub fn update_background(&mut self, dt: f32, layout: &LayoutContext) {
        self.bg_scroll_y += layout.world_factor() * BG_SCROLL_SPEED * dt;
    }

    pub fn update_playing(&mut self, dt: f32, layout: &LayoutContext, input: &FrameInput) -> bool {
        self.update_player_movement(dt, layout, input);
        self.update_player_timers(dt);
        self.update_player_fire(layout);
        self.update_bullets(dt);
        self.update_enemy_spawning(dt, layout);
        self.update_enemy_positions(dt);
        self.handle_bullet_enemy_collisions();
        self.handle_enemy_player_collisions()
    }

    fn fire_bullets(&mut self, layout: &LayoutContext) {
        let bullet_w = layout.world(BULLET_W);
        let bullet_h = layout.world(BULLET_H);
        let bullet_speed = layout.world(BULLET_SPEED);
        let start_x = self.player.x + self.player.w / 2.0;
        let start_y = self.player.y;

        match self.weapon.current {
            WeaponType::Basic | WeaponType::Rapid => {
                if let Some(bullet) = self.bullets.iter_mut().find(|bullet| !bullet.active) {
                    bullet.active = true;
                    bullet.w = bullet_w;
                    bullet.h = bullet_h;
                    bullet.x = start_x - bullet_w / 2.0;
                    bullet.y = start_y;
                    bullet.vx = 0.0;
                    bullet.vy = -bullet_speed;
                }
            }
            WeaponType::Spread | WeaponType::RapidSpread => {
                for i in 0..WEAPON_SPREAD_COUNT {
                    if let Some(bullet) = self.bullets.iter_mut().find(|bullet| !bullet.active) {
                        let angle = -std::f32::consts::FRAC_PI_2
                            + (i as f32 - (WEAPON_SPREAD_COUNT - 1) as f32 / 2.0)
                                * WEAPON_SPREAD_ANGLE
                                / (WEAPON_SPREAD_COUNT - 1).max(1) as f32;

                        bullet.active = true;
                        bullet.w = bullet_w;
                        bullet.h = bullet_h;
                        bullet.x = start_x - bullet_w / 2.0;
                        bullet.y = start_y;
                        bullet.vx = bullet_speed * angle.cos();
                        bullet.vy = bullet_speed * angle.sin();
                    }
                }
            }
        }
    }

    fn update_player_movement(&mut self, dt: f32, layout: &LayoutContext, input: &FrameInput) {
        let mut dx = input.move_x * layout.world(PLAYER_SPEED) * dt;
        let mut dy = input.move_y * layout.world(PLAYER_SPEED) * dt;

        if input.mouse_down {
            let (mouse_x, mouse_y) = input.mouse_position;
            if self.player.is_dragging
                || is_point_in_rect(
                    mouse_x,
                    mouse_y,
                    self.player.x,
                    self.player.y,
                    self.player.w,
                    self.player.h,
                )
            {
                if !self.player.is_dragging {
                    self.player.drag_offset_x = mouse_x - self.player.x;
                    self.player.drag_offset_y = mouse_y - self.player.y;
                    self.player.is_dragging = true;
                }
                dx = mouse_x - self.player.drag_offset_x - self.player.x;
                dy = mouse_y - self.player.drag_offset_y - self.player.y;
            }
        } else {
            self.player.is_dragging = false;
        }

        self.player.x = (self.player.x + dx).clamp(0.0, screen_width() - self.player.w);
        self.player.y = (self.player.y + dy).clamp(0.0, screen_height() - self.player.h);
    }

    fn update_player_timers(&mut self, dt: f32) {
        if self.player.fire_cooldown > 0.0 {
            self.player.fire_cooldown -= dt;
        }
        if self.player.invincible_timer > 0.0 {
            self.player.invincible_timer -= dt;
        }
    }

    fn update_player_fire(&mut self, layout: &LayoutContext) {
        if self.player.fire_cooldown <= 0.0 {
            self.fire_bullets(layout);
            self.player.fire_cooldown = self.weapon.current.fire_rate();
        }
    }

    fn update_bullets(&mut self, dt: f32) {
        for bullet in self.bullets.iter_mut().filter(|bullet| bullet.active) {
            bullet.x += bullet.vx * dt;
            bullet.y += bullet.vy * dt;
            if bullet.y < -bullet.h
                || bullet.y > screen_height()
                || bullet.x < -bullet.w
                || bullet.x > screen_width()
            {
                bullet.active = false;
            }
        }
    }

    fn update_enemy_spawning(&mut self, dt: f32, layout: &LayoutContext) {
        self.enemy_spawn_timer -= dt;
        if self.enemy_spawn_timer <= 0.0 {
            if let Some(enemy) = self.enemies.iter_mut().find(|enemy| !enemy.active) {
                let enemy_type = if rand::gen_range(0, 100) < 20 {
                    EnemyType::Elite
                } else {
                    EnemyType::Minion
                };
                let config = enemy_type.get_config(layout);
                enemy.spawn(
                    rand::gen_range(0.0, screen_width() - config.w),
                    -config.h,
                    enemy_type,
                    layout,
                );
            }
            self.enemy_spawn_timer = rand::gen_range(0.5, 1.5);
        }
    }

    fn update_enemy_positions(&mut self, dt: f32) {
        for enemy in self.enemies.iter_mut().filter(|enemy| enemy.active) {
            enemy.y += enemy.speed * dt;
            if enemy.y > screen_height() {
                enemy.active = false;
            }
        }
    }

    fn handle_bullet_enemy_collisions(&mut self) {
        for enemy in self.enemies.iter_mut().filter(|enemy| enemy.active) {
            for bullet in self.bullets.iter_mut().filter(|bullet| bullet.active) {
                if check_collision(
                    bullet.x, bullet.y, bullet.w, bullet.h, enemy.x, enemy.y, enemy.w, enemy.h,
                ) {
                    bullet.active = false;
                    enemy.hp -= BULLET_DAMAGE;
                    if enemy.hp <= 0 {
                        enemy.active = false;
                        self.score += enemy.score_value;
                        self.medals += enemy.calculate_medal_drop();
                    }
                    break;
                }
            }
        }
    }

    fn handle_enemy_player_collisions(&mut self) -> bool {
        let mut game_over = false;
        for enemy in self.enemies.iter_mut().filter(|enemy| enemy.active) {
            if self.player.invincible_timer <= 0.0
                && check_collision(
                    self.player.x,
                    self.player.y,
                    self.player.w,
                    self.player.h,
                    enemy.x,
                    enemy.y,
                    enemy.w,
                    enemy.h,
                )
            {
                enemy.active = false;
                self.score += enemy.score_value;
                self.medals += enemy.calculate_medal_drop();
                self.player.hp -= 1;
                self.player.invincible_timer = INVINCIBLE_TIME;
                if self.player.hp <= 0 {
                    game_over = true;
                }
            }
        }
        game_over
    }
}

pub struct EnemyConfig {
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub speed: f32,
    pub score_value: i32,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum EnemyType {
    Minion,
    Elite,
}

impl EnemyType {
    pub fn get_config(&self, layout: &LayoutContext) -> EnemyConfig {
        match self {
            EnemyType::Minion => EnemyConfig {
                w: layout.world(100.0),
                h: layout.world(100.0),
                hp: 2,
                speed: layout.world_factor() * 250.0,
                score_value: 10,
            },
            EnemyType::Elite => EnemyConfig {
                w: layout.world(150.0),
                h: layout.world(150.0),
                hp: 5,
                speed: layout.world_factor() * 150.0,
                score_value: 50,
            },
        }
    }
}

#[derive(Clone)]
pub struct Enemy {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub speed: f32,
    pub score_value: i32,
    pub enemy_type: EnemyType,
}

impl Enemy {
    pub const fn new() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            hp: 0,
            max_hp: 0,
            speed: 0.0,
            score_value: 0,
            enemy_type: EnemyType::Minion,
        }
    }

    pub fn spawn(&mut self, x: f32, y: f32, enemy_type: EnemyType, layout: &LayoutContext) {
        let config = enemy_type.get_config(layout);
        self.active = true;
        self.x = x;
        self.y = y;
        self.w = config.w;
        self.h = config.h;
        self.hp = config.hp;
        self.max_hp = config.hp;
        self.speed = config.speed;
        self.score_value = config.score_value;
        self.enemy_type = enemy_type;
    }

    pub fn calculate_medal_drop(&self) -> i32 {
        match self.enemy_type {
            EnemyType::Elite => {
                if rand::gen_range(0, 2) == 0 {
                    1
                } else {
                    0
                }
            }
            EnemyType::Minion => {
                if rand::gen_range(0, 100) < 5 {
                    1
                } else {
                    0
                }
            }
        }
    }
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub invincible_timer: f32,
    pub fire_cooldown: f32,
    pub is_dragging: bool,
    pub drag_offset_x: f32,
    pub drag_offset_y: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_inventory_owns_and_equips_basic_weapon() {
        let inventory = WeaponInventory::new();

        assert_eq!(inventory.current, WeaponType::Basic);
        assert!(inventory.owns(WeaponType::Basic));
        assert!(!inventory.owns(WeaponType::Rapid));
    }

    #[test]
    fn buy_adds_weapon_once() {
        let mut inventory = WeaponInventory::new();

        inventory.buy(WeaponType::Rapid);
        inventory.buy(WeaponType::Rapid);

        assert_eq!(
            inventory
                .owned
                .iter()
                .filter(|weapon| **weapon == WeaponType::Rapid)
                .count(),
            1
        );
    }

    #[test]
    fn switch_only_changes_to_owned_weapon() {
        let mut inventory = WeaponInventory::new();

        inventory.switch_to(WeaponType::Rapid);
        assert_eq!(inventory.current, WeaponType::Basic);

        inventory.buy(WeaponType::Rapid);
        inventory.switch_to(WeaponType::Rapid);
        assert_eq!(inventory.current, WeaponType::Rapid);
    }
}
