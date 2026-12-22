//! 敌人的种类、属性与攻击方式。
//!
//! 新增一种敌人：在 [`EnemyType`] 加一个变体并写入 `ALL`，再按编译器提示补全
//! `stats` / `sprite` / `attack` / `spawn_rule` 即可。

use std::f32::consts::FRAC_PI_2;

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::bullet::{fan_angles, BulletPool};
use crate::game::difficulty::{Difficulty, SpawnRule};
use crate::runtime::LayoutContext;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EnemyType {
    /// 突袭者：不开火，速度快。
    Raider,
    /// 打手：不开火，体型大、血厚。
    Bruiser,
    /// 枪手：向正下方射击。
    Gunner,
    /// 狙击手：瞄准玩家射击。
    Sniper,
    /// 散射者：扇形弹幕。
    Spreader,
}

/// 敌人贴图。与 [`EnemyType`] 分离，多种敌人可以共用同一张。
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EnemySprite {
    Face,
}

/// 敌人基础属性（设计像素，速度为 像素/秒）。
pub struct EnemyStats {
    pub size: f32,
    pub hp: i32,
    pub speed: f32,
    pub score: i32,
    /// 被击杀时掉落勋章的概率。
    pub drop_chance: f32,
}

#[derive(Copy, Clone)]
pub enum FirePattern {
    Down,
    Aimed,
    Fan { count: usize, spread: f32 },
}

/// 敌人攻击配置（设计像素，`interval` 为秒）。
pub struct Attack {
    pub pattern: FirePattern,
    pub interval: f32,
    pub bullet_speed: f32,
    pub bullet_size: f32,
}

impl EnemyType {
    pub const ALL: [EnemyType; 5] = [
        EnemyType::Raider,
        EnemyType::Bruiser,
        EnemyType::Gunner,
        EnemyType::Sniper,
        EnemyType::Spreader,
    ];

    #[rustfmt::skip]
    pub fn stats(self) -> EnemyStats {
        match self {
            EnemyType::Raider   => EnemyStats { size: 100.0, hp: 2, speed: 250.0, score: 10, drop_chance: 0.05 },
            EnemyType::Bruiser  => EnemyStats { size: 150.0, hp: 5, speed: 150.0, score: 50, drop_chance: 0.5 },
            EnemyType::Gunner   => EnemyStats { size: 100.0, hp: 3, speed: 180.0, score: 25, drop_chance: 0.15 },
            EnemyType::Sniper   => EnemyStats { size: 80.0,  hp: 2, speed: 130.0, score: 35, drop_chance: 0.2 },
            EnemyType::Spreader => EnemyStats { size: 130.0, hp: 6, speed: 110.0, score: 70, drop_chance: 0.5 },
        }
    }

    pub fn sprite(self) -> EnemySprite {
        match self {
            EnemyType::Raider
            | EnemyType::Bruiser
            | EnemyType::Gunner
            | EnemyType::Sniper
            | EnemyType::Spreader => EnemySprite::Face,
        }
    }

    /// 攻击方式，`None` 表示不开火。
    #[rustfmt::skip]
    pub fn attack(self) -> Option<Attack> {
        match self {
            EnemyType::Raider | EnemyType::Bruiser => None,
            EnemyType::Gunner   => Some(Attack { pattern: FirePattern::Down, interval: 1.5, bullet_speed: 380.0, bullet_size: 16.0 }),
            EnemyType::Sniper   => Some(Attack { pattern: FirePattern::Aimed, interval: 2.2, bullet_speed: 340.0, bullet_size: 16.0 }),
            EnemyType::Spreader => Some(Attack { pattern: FirePattern::Fan { count: 5, spread: 1.0 }, interval: 2.5, bullet_speed: 280.0, bullet_size: 18.0 }),
        }
    }

    /// 何时开始出现、出现得多频繁。
    #[rustfmt::skip]
    pub fn spawn_rule(self) -> SpawnRule {
        match self {
            EnemyType::Raider   => SpawnRule { unlock_kills: 0,  weight: 80.0 },
            EnemyType::Bruiser  => SpawnRule { unlock_kills: 0,  weight: 20.0 },
            EnemyType::Gunner   => SpawnRule { unlock_kills: 15, weight: 45.0 },
            EnemyType::Sniper   => SpawnRule { unlock_kills: 35, weight: 30.0 },
            EnemyType::Spreader => SpawnRule { unlock_kills: 60, weight: 20.0 },
        }
    }
}

/// 场上的一个敌人。
pub struct Enemy {
    pub enemy_type: EnemyType,
    pub rect: Rect,
    pub hp: i32,
    max_hp: i32,
    speed: f32,
    fire_cooldown: f32,
}

impl Enemy {
    /// 在屏幕上沿外侧的随机水平位置生成。
    pub fn spawn(enemy_type: EnemyType, layout: &LayoutContext, difficulty: &Difficulty) -> Self {
        let stats = enemy_type.stats();
        let size = layout.world(stats.size);
        let x = rand::gen_range(0.0, layout.screen().w - size);
        let max_hp = difficulty.scale_hp(stats.hp);
        // 首发延迟随机，避免同类敌人齐射。
        let fire_cooldown = enemy_type
            .attack()
            .map_or(0.0, |attack| attack.interval * rand::gen_range(0.2, 0.6));
        Self {
            enemy_type,
            rect: Rect::new(x, -size, size, size),
            hp: max_hp,
            max_hp,
            speed: layout.world(stats.speed) * difficulty.enemy_speed_factor(),
            fire_cooldown,
        }
    }

    /// 剩余血量比例，0.0 ~ 1.0。
    pub fn hp_ratio(&self) -> f32 {
        self.hp as f32 / self.max_hp as f32
    }

    pub fn velocity(&self) -> Vec2 {
        vec2(0.0, self.speed)
    }

    pub fn update_position(&mut self, dt: f32) {
        self.rect = self.rect.offset(self.velocity() * dt);
    }

    /// 推进射击冷却，就绪时向 `bullets` 发射。
    /// 只在完全进入屏幕且未过开火线时射击，避免屏幕外偷袭与贴脸射击。
    pub fn update_fire(
        &mut self,
        dt: f32,
        layout: &LayoutContext,
        difficulty: &Difficulty,
        target: Vec2,
        bullets: &mut BulletPool,
    ) {
        let Some(attack) = self.enemy_type.attack() else {
            return;
        };
        if self.rect.top() < 0.0 || self.rect.bottom() > layout.screen().h * ENEMY_FIRE_ZONE {
            return;
        }
        self.fire_cooldown -= dt;
        if self.fire_cooldown > 0.0 {
            return;
        }
        self.fire_cooldown = attack.interval * difficulty.fire_interval_factor();

        let muzzle = vec2(self.rect.center().x, self.rect.bottom());
        let (center, count, spread) = match attack.pattern {
            FirePattern::Down => (FRAC_PI_2, 1, 0.0),
            FirePattern::Aimed => ((target - muzzle).to_angle(), 1, 0.0),
            FirePattern::Fan { count, spread } => (FRAC_PI_2, count, spread),
        };
        let size = layout.world(attack.bullet_size);
        let speed = layout.world(attack.bullet_speed) * difficulty.bullet_speed_factor();
        bullets.fire(
            Rect::new(muzzle.x - size / 2.0, muzzle.y - size / 2.0, size, size),
            speed,
            fan_angles(center, count, spread),
        );
    }
}
