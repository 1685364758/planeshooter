//! 游戏模型模块
//! 定义游戏中使用的各种实体结构和状态枚举

use macroquad::audio::Sound;
use macroquad::prelude::*;
use std::collections::HashMap;

use crate::constants::*;
use crate::utils::{check_collision, is_point_in_rect, FrameInput, Scale};

/// 商店商品枚举
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ShopItemType {
    Weapon(WeaponType),
    Consumable(ConsumableType),
}

/// 消耗品类型枚举
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ConsumableType {
    RepairKit,
}

impl ConsumableType {
    /// 获取消耗品名称
    pub fn name(&self) -> &'static str {
        match self {
            ConsumableType::RepairKit => "战机维修",
        }
    }

    /// 获取消耗品描述
    pub fn description(&self) -> &'static str {
        match self {
            ConsumableType::RepairKit => "恢复1点生命值",
        }
    }

    /// 获取消耗品价格
    pub fn price(&self) -> i32 {
        match self {
            ConsumableType::RepairKit => REPAIR_KIT_PRICE,
        }
    }

    /// 获取所有可用的消耗品列表
    pub fn all() -> &'static [ConsumableType] {
        &[ConsumableType::RepairKit]
    }
}

/// 获取所有商店商品（武器 + 消耗品）
pub fn all_shop_items() -> Vec<ShopItemType> {
    let mut items = Vec::new();
    for weapon in WeaponType::all() {
        items.push(ShopItemType::Weapon(*weapon));
    }
    for consumable in ConsumableType::all() {
        items.push(ShopItemType::Consumable(*consumable));
    }
    items
}

impl ShopItemType {
    /// 获取商品唯一标识符
    pub fn id(&self) -> &'static str {
        match self {
            ShopItemType::Weapon(w) => w.id(),
            ShopItemType::Consumable(c) => match c {
                ConsumableType::RepairKit => "consumable_repair_kit",
            },
        }
    }

    /// 获取商品名称
    pub fn name(&self) -> &'static str {
        match self {
            ShopItemType::Weapon(w) => w.name(),
            ShopItemType::Consumable(c) => c.name(),
        }
    }

    /// 获取商品描述
    pub fn description(&self) -> &'static str {
        match self {
            ShopItemType::Weapon(w) => w.description(),
            ShopItemType::Consumable(c) => c.description(),
        }
    }

    /// 获取商品价格
    pub fn price(&self) -> i32 {
        match self {
            ShopItemType::Weapon(w) => w.price(),
            ShopItemType::Consumable(c) => c.price(),
        }
    }

    /// 检查是否为武器
    pub fn is_weapon(&self) -> bool {
        matches!(self, ShopItemType::Weapon(_))
    }

    /// 检查是否为消耗品
    pub fn is_consumable(&self) -> bool {
        matches!(self, ShopItemType::Consumable(_))
    }
}

/// 武器类型枚举
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum WeaponType {
    Basic,
    Rapid,
    Spread,
    RapidSpread,
}

impl WeaponType {
    /// 获取武器唯一标识符
    pub fn id(&self) -> &'static str {
        match self {
            WeaponType::Basic => "weapon_basic",
            WeaponType::Rapid => "weapon_rapid",
            WeaponType::Spread => "weapon_spread",
            WeaponType::RapidSpread => "weapon_rapid_spread",
        }
    }

    /// 获取武器名称
    pub fn name(&self) -> &'static str {
        match self {
            WeaponType::Basic => "基础武器",
            WeaponType::Rapid => "快速武器",
            WeaponType::Spread => "葡萄弹",
            WeaponType::RapidSpread => "快速葡萄弹",
        }
    }

    /// 获取武器描述
    pub fn description(&self) -> &'static str {
        match self {
            WeaponType::Basic => "基础射击",
            WeaponType::Rapid => "射速翻倍",
            WeaponType::Spread => "范围打击",
            WeaponType::RapidSpread => "范围打击+射速翻倍",
        }
    }

    /// 获取武器射击频率
    pub fn fire_rate(&self) -> f32 {
        match self {
            WeaponType::Basic => WEAPON_BASIC_FIRE_RATE,
            WeaponType::Rapid => WEAPON_RAPID_FIRE_RATE,
            WeaponType::Spread => WEAPON_SPREAD_FIRE_RATE,
            WeaponType::RapidSpread => WEAPON_SPREAD_FIRE_RATE / 2.0,
        }
    }

    /// 获取武器价格（勋章）
    pub fn price(&self) -> i32 {
        match self {
            WeaponType::Basic => 0,
            WeaponType::Rapid => WEAPON_RAPID_PRICE,
            WeaponType::Spread => WEAPON_SPREAD_PRICE,
            WeaponType::RapidSpread => WEAPON_RAPID_SPREAD_PRICE,
        }
    }

    /// 获取所有可用的武器列表
    pub fn all() -> &'static [WeaponType] {
        &[
            WeaponType::Basic,
            WeaponType::Rapid,
            WeaponType::Spread,
            WeaponType::RapidSpread,
        ]
    }
}



/// 武器系统
pub struct Weapon {
    pub weapon_type: WeaponType,
    pub owned_weapons: Vec<WeaponType>,
}

impl Weapon {
    /// 创建一个新的武器系统，默认装备基础武器
    pub fn new() -> Self {
        Self {
            weapon_type: WeaponType::Basic,
            owned_weapons: vec![WeaponType::Basic],
        }
    }

    /// 检查玩家是否拥有指定的武器类型
    pub fn owns(&self, weapon_type: WeaponType) -> bool {
        self.owned_weapons.contains(&weapon_type)
    }

    /// 购买新武器并将其添加到拥有列表中
    pub fn buy(&mut self, weapon_type: WeaponType) {
        if !self.owns(weapon_type) {
            self.owned_weapons.push(weapon_type);
        }
    }

    /// 切换当前装备的武器（必须已拥有）
    pub fn switch_to(&mut self, weapon_type: WeaponType) {
        if self.owns(weapon_type) {
            self.weapon_type = weapon_type;
        }
    }
}

/// 基础实体结构，用于表示游戏中的基本对象（如子弹）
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
    /// 创建一个默认的空实体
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

/// 资源管理结构
pub struct Assets {
    pub bg_tex: Texture2D,
    pub player_tex: Texture2D,
    pub bullet_tex: Texture2D,
    pub enemy_textures: HashMap<EnemyType, Texture2D>,
    pub bgm: Sound,
    pub font: Font,
}

/// 游戏核心引擎
pub struct Game {
    pub player: Player,
    pub bullets: [Entity; MAX_BULLETS],
    pub enemies: [Enemy; MAX_ENEMIES],
    pub score: i32,
    pub medals: i32,
    pub bg_scroll_y: f32,
    pub enemy_spawn_timer: f32,
    pub state: GameState,
    pub previous_state: GameState,
    pub settings: GameSettings,
    pub weapon: Weapon,
}

impl Game {
    /// 创建一个新的游戏实例并初始化玩家、实体及设置
    pub fn new(sc: &Scale, initial_ui_scale: f32) -> Self {
        let settings = GameSettings::new(initial_ui_scale);
        let player_w = sc.gs(PLAYER_W);
        let player_h = sc.gs(PLAYER_H);

        Self {
            player: Player {
                x: screen_width() / 2.0 - player_w / 2.0,
                y: screen_height() - player_h - sc.gs(20.0),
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
            state: GameState::MainMenu,
            previous_state: GameState::MainMenu,
            settings,
            weapon: Weapon::new(),
        }
    }

    /// 重置游戏状态
    pub fn reset(&mut self, sc: &Scale) {
        self.player.hp = 3;
        self.score = 0;
        self.player.w = sc.gs(PLAYER_W);
        self.player.h = sc.gs(PLAYER_H);
        self.player.x = screen_width() / 2.0 - self.player.w / 2.0;
        self.player.y = screen_height() - self.player.h - sc.gs(20.0);
        self.player.invincible_timer = 0.0;
        self.player.fire_cooldown = 0.0;

        for e in self.enemies.iter_mut() {
            e.active = false;
        }
        for b in self.bullets.iter_mut() {
            b.active = false;
        }
    }

    /// 发射子弹（武器系统）
    /// 处理子弹的发射逻辑，根据当前武器类型生成子弹
    fn fire_bullets(&mut self, sc: &Scale) {
        let bullet_w = sc.gs(BULLET_W);
        let bullet_h = sc.gs(BULLET_H);
        let bullet_speed = sc.gs(BULLET_SPEED);
        let start_x = self.player.x + self.player.w / 2.0;
        let start_y = self.player.y;

        match self.weapon.weapon_type {
            WeaponType::Basic | WeaponType::Rapid => {
                if let Some(bullet) = self.bullets.iter_mut().find(|b| !b.active) {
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
                    if let Some(bullet) = self.bullets.iter_mut().find(|b| !b.active) {
                        let angle = -std::f32::consts::FRAC_PI_2 
                            + (i as f32 - (WEAPON_SPREAD_COUNT - 1) as f32 / 2.0) 
                            * WEAPON_SPREAD_ANGLE / (WEAPON_SPREAD_COUNT - 1).max(1) as f32;
                        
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

    /// 处理游戏逻辑更新
    pub fn update(&mut self, dt: f32, sc: &Scale, input: &FrameInput) {
        self.update_background(dt, sc);

        if self.state != GameState::Playing {
            return;
        }

        self.update_player_movement(dt, sc, input);
        self.update_player_timers(dt);
        self.update_player_fire(sc);
        self.update_bullets(dt);
        self.update_enemy_spawning(dt, sc);
        self.update_enemy_positions(dt);
        self.handle_bullet_enemy_collisions();
        self.handle_enemy_player_collisions();
    }

    /// 更新背景滚动偏移
    fn update_background(&mut self, dt: f32, sc: &Scale) {
        self.bg_scroll_y += sc.game_factor() * BG_SCROLL_SPEED * dt;
    }

    /// 更新玩家位置，支持键盘移动和鼠标拖拽
    fn update_player_movement(&mut self, dt: f32, sc: &Scale, input: &FrameInput) {
        let mut dx = input.move_x * sc.gs(PLAYER_SPEED) * dt;
        let mut dy = input.move_y * sc.gs(PLAYER_SPEED) * dt;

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

    /// 更新玩家的各项计时器（如攻击冷却、无敌时间）
    fn update_player_timers(&mut self, dt: f32) {
        if self.player.fire_cooldown > 0.0 {
            self.player.fire_cooldown -= dt;
        }
        if self.player.invincible_timer > 0.0 {
            self.player.invincible_timer -= dt;
        }
    }

    /// 检查并触发玩家射击
    fn update_player_fire(&mut self, sc: &Scale) {
        if self.player.fire_cooldown <= 0.0 {
            self.fire_bullets(sc);
            self.player.fire_cooldown = self.weapon.weapon_type.fire_rate();
        }
    }

    /// 更新所有活动子弹的位置并处理边界销毁
    fn update_bullets(&mut self, dt: f32) {
        for bullet in self.bullets.iter_mut().filter(|b| b.active) {
            bullet.x += bullet.vx * dt;
            bullet.y += bullet.vy * dt;
            if bullet.y < -bullet.h || bullet.y > screen_height() 
                || bullet.x < -bullet.w || bullet.x > screen_width() {
                bullet.active = false;
            }
        }
    }

    /// 处理敌人的生成逻辑
    fn update_enemy_spawning(&mut self, dt: f32, sc: &Scale) {
        self.enemy_spawn_timer -= dt;
        if self.enemy_spawn_timer <= 0.0 {
            if let Some(enemy) = self.enemies.iter_mut().find(|e| !e.active) {
                let etype = if rand::gen_range(0, 100) < 20 {
                    EnemyType::Elite
                } else {
                    EnemyType::Minion
                };
                let config = etype.get_config(sc);
                enemy.spawn(
                    rand::gen_range(0.0, screen_width() - config.w),
                    -config.h,
                    etype,
                    sc,
                );
            }
            self.enemy_spawn_timer = rand::gen_range(0.5, 1.5);
        }
    }

    /// 更新所有活动敌人的位置
    fn update_enemy_positions(&mut self, dt: f32) {
        for enemy in self.enemies.iter_mut().filter(|e| e.active) {
            enemy.y += enemy.speed * dt;
            if enemy.y > screen_height() {
                enemy.active = false;
            }
        }
    }

    /// 处理子弹与敌人的碰撞检测及伤害结算
    fn handle_bullet_enemy_collisions(&mut self) {
        for enemy in self.enemies.iter_mut().filter(|e| e.active) {
            for bullet in self.bullets.iter_mut().filter(|b| b.active) {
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

    /// 处理敌人与玩家的碰撞检测及生命值扣减
    fn handle_enemy_player_collisions(&mut self) {
        for enemy in self.enemies.iter_mut().filter(|e| e.active) {
            if enemy.active
                && self.player.invincible_timer <= 0.0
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
                    self.state = GameState::GameOver;
                }
            }
        }
    }
}

/// 敌人配置结构
pub struct EnemyConfig {
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub speed: f32,
    pub score_value: i32,
}

/// 敌人类型枚举
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum EnemyType {
    Minion,
    Elite,
}

impl EnemyType {
    /// 根据敌人类型返回其对应的配置参数（缩放后）
    pub fn get_config(&self, sc: &Scale) -> EnemyConfig {
        match self {
            EnemyType::Minion => EnemyConfig {
                w: sc.gs(100.0),
                h: sc.gs(100.0),
                hp: 2,
                speed: sc.game_factor() * 250.0,
                score_value: 10,
            },
            EnemyType::Elite => EnemyConfig {
                w: sc.gs(150.0),
                h: sc.gs(150.0),
                hp: 5,
                speed: sc.game_factor() * 150.0,
                score_value: 50,
            },
        }
    }
}

/// 敌人类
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
    /// 创建一个默认的空敌人实体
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

    /// 在指定位置生成敌人并初始化属性
    pub fn spawn(&mut self, x: f32, y: f32, enemy_type: EnemyType, sc: &Scale) {
        let config = enemy_type.get_config(sc);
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

    /// 计算敌人被击败时掉落的勋章数量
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

/// 玩家结构体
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

/// 游戏状态枚举
#[derive(PartialEq, Copy, Clone, Debug)]
pub enum GameState {
    MainMenu,
    Playing,
    Paused,
    GameOver,
    Settings,
    Shop,
}

/// 游戏设置结构，用于控制音量和 UI 缩放
pub struct GameSettings {
    pub master_volume: f32,
    pub bgm_volume: f32,
    pub ui_scale: f32,
}

impl GameSettings {
    /// 创建默认的游戏设置
    pub fn new(ui_scale: f32) -> Self {
        Self {
            master_volume: 1.0,
            bgm_volume: 0.5,
            ui_scale,
        }
    }

    /// 计算最终的 BGM 音量（主音量 * BGM音量）
    pub fn get_actual_bgm_volume(&self) -> f32 {
        self.master_volume * self.bgm_volume
    }
}
