use macroquad::prelude::*;

use crate::constants::*;
use crate::game::{ConsumableType, WeaponType};
use crate::runtime::{FrameInput, LayoutContext};
use crate::utils::{check_collision, is_point_in_rect};

/// 武器库存：当前装备的武器 + 已拥有的武器列表。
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

/// 玩家飞机。位置/尺寸随布局缩放，统一由 `new` / `reset` 初始化，避免重复计算。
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

impl Player {
    /// 根据布局创建一名处于初始状态的玩家。
    pub fn new(layout: &LayoutContext) -> Self {
        let w = layout.world(PLAYER_W);
        let h = layout.world(PLAYER_H);
        Self {
            x: screen_width() / 2.0 - w / 2.0,
            y: screen_height() - h - layout.world(20.0),
            w,
            h,
            hp: 3,
            invincible_timer: 0.0,
            fire_cooldown: 0.0,
            is_dragging: false,
            drag_offset_x: 0.0,
            drag_offset_y: 0.0,
        }
    }

    /// 重置玩家到初始状态（位置、尺寸、生命、计时器），保留已拥有的武器。
    pub fn reset(&mut self, layout: &LayoutContext) {
        let w = layout.world(PLAYER_W);
        let h = layout.world(PLAYER_H);
        self.w = w;
        self.h = h;
        self.x = screen_width() / 2.0 - w / 2.0;
        self.y = screen_height() - h - layout.world(20.0);
        self.hp = 3;
        self.invincible_timer = 0.0;
        self.fire_cooldown = 0.0;
        self.is_dragging = false;
        self.drag_offset_x = 0.0;
        self.drag_offset_y = 0.0;
    }
}

/// 单颗子弹，对象池中的一个元素，`active` 标记是否正在使用。
#[derive(Copy, Clone)]
pub struct Bullet {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
}

impl Bullet {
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

/// 游戏世界：持有玩家、子弹池、敌人池、分数与商店状态。
/// 字段对外私有，UI 通过只读访问器读取，购买逻辑通过 `try_*` 方法修改。
pub struct GameWorld {
    player: Player,
    bullets: [Bullet; MAX_BULLETS],
    enemies: [Enemy; MAX_ENEMIES],
    score: i32,
    medals: i32,
    bg_scroll_y: f32,
    enemy_spawn_timer: f32,
    weapon: WeaponInventory,
}

impl GameWorld {
    pub fn new(layout: &LayoutContext) -> Self {
        Self {
            player: Player::new(layout),
            bullets: [Bullet::new(); MAX_BULLETS],
            enemies: core::array::from_fn(|_| Enemy::new()),
            score: 0,
            medals: 0,
            bg_scroll_y: 0.0,
            enemy_spawn_timer: 0.0,
            weapon: WeaponInventory::new(),
        }
    }

    /// 开始新一局：重置玩家、清空敌人/子弹与分数。
    /// 勋章与已购武器跨局保留（商店购买长期生效）。
    pub fn reset(&mut self, layout: &LayoutContext) {
        self.player.reset(layout);
        for enemy in self.enemies.iter_mut() {
            enemy.active = false;
        }
        for bullet in self.bullets.iter_mut() {
            bullet.active = false;
        }
        self.score = 0;
    }

    // ---- 只读访问器（供 UI 与状态机读取，不直接暴露内部可变状态）----
    pub fn player(&self) -> &Player {
        &self.player
    }
    pub fn bullets(&self) -> &[Bullet] {
        &self.bullets
    }
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }
    pub fn score(&self) -> i32 {
        self.score
    }
    pub fn medals(&self) -> i32 {
        self.medals
    }
    pub fn bg_scroll_y(&self) -> f32 {
        self.bg_scroll_y
    }
    pub fn weapon(&self) -> &WeaponInventory {
        &self.weapon
    }

    // ---- 购买 / 装备（集中校验，避免散落在状态机各处）----
    pub fn try_buy_weapon(&mut self, weapon_type: WeaponType) -> bool {
        let price = weapon_type.price();
        if self.medals >= price && !self.weapon.owns(weapon_type) {
            self.medals -= price;
            self.weapon.buy(weapon_type);
            self.weapon.switch_to(weapon_type);
            true
        } else {
            false
        }
    }

    pub fn try_buy_consumable(&mut self, consumable_type: ConsumableType) -> bool {
        let price = consumable_type.price();
        if self.medals < price {
            return false;
        }
        self.medals -= price;
        match consumable_type {
            ConsumableType::RepairKit => self.player.hp += 1,
        }
        true
    }

    pub fn switch_weapon(&mut self, weapon_type: WeaponType) {
        self.weapon.switch_to(weapon_type);
    }

    pub fn update_background(&mut self, dt: f32, layout: &LayoutContext) {
        self.bg_scroll_y += layout.world_factor() * BG_SCROLL_SPEED * dt;
    }

    /// 推进一帧游戏逻辑。返回 `true` 表示玩家阵亡、游戏结束。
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
                // 配置只计算一次，并直接交给 spawn，避免重复解析。
                let config = enemy_type.get_config(layout);
                let x = rand::gen_range(0.0, screen_width() - config.w);
                enemy.spawn(x, -config.h, enemy_type, &config);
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
                        enemy.award_kill(&mut self.score, &mut self.medals);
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
                // 撞死敌人也算击杀奖励（与子弹击杀一致）。
                enemy.active = false;
                enemy.award_kill(&mut self.score, &mut self.medals);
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

/// 敌人配置：尺寸、血量、速度、分值与勋章掉落概率。集中在一处便于调整。
pub struct EnemyConfig {
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub speed: f32,
    pub score_value: i32,
    pub drop_chance: f32,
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
                drop_chance: 0.05,
            },
            EnemyType::Elite => EnemyConfig {
                w: layout.world(150.0),
                h: layout.world(150.0),
                hp: 5,
                speed: layout.world_factor() * 150.0,
                score_value: 50,
                drop_chance: 0.5,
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
    pub drop_chance: f32,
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
            drop_chance: 0.0,
        }
    }

    pub fn spawn(&mut self, x: f32, y: f32, enemy_type: EnemyType, config: &EnemyConfig) {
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
        self.drop_chance = config.drop_chance;
    }

    /// 击杀奖励：累加分值与勋章掉落（子弹击杀与撞死敌人共用）。
    pub fn award_kill(&self, score: &mut i32, medals: &mut i32) {
        *score += self.score_value;
        *medals += self.calculate_medal_drop();
    }

    /// 按配置的掉落概率掷骰，命中返回 1 枚勋章，否则 0。
    pub fn calculate_medal_drop(&self) -> i32 {
        if rand::gen_range(0.0, 1.0) < self.drop_chance {
            1
        } else {
            0
        }
    }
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
