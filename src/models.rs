//! 游戏模型模块
//! 定义游戏中使用的各种实体结构和状态枚举

use crate::constants::{BULLET_H, BULLET_W};

/// 基础实体结构，用于表示游戏中的基本对象（如子弹）
#[derive(Copy, Clone)]
pub struct Entity {
    pub active: bool, // 实体是否活跃
    pub x: f32,       // X坐标
    pub y: f32,       // Y坐标
    pub w: f32,       // 宽度
    pub h: f32,       // 高度
}

impl Entity {
    /// 初始化基础实体对象
    pub const fn new() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            w: BULLET_W,
            h: BULLET_H,
        }
    }
}

/// 敌人类型枚举
#[derive(Copy, Clone, PartialEq)]
pub enum EnemyType {
    /// 普通小怪
    Minion,
    /// 精英敌人
    Elite,
}

/// 敌人类，包含额外的属性
#[derive(Clone)]
pub struct Enemy {
    pub active: bool,          // 敌人是否活跃
    pub x: f32,                // X坐标
    pub y: f32,                // Y坐标
    pub w: f32,                // 宽度
    pub h: f32,                // 高度
    pub hp: i32,               // 当前生命值
    pub max_hp: i32,           // 最大生命值
    pub speed: f32,            // 移动速度
    pub score_value: i32,      // 击败此敌人获得的分数
    pub enemy_type: EnemyType, // 敌人类型
}

impl Enemy {
    /// 初始化敌人对象，设置默认值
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
}

/// 玩家结构体，存储玩家相关数据
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub invincible_timer: f32,
    pub fire_cooldown: f32,
}

/// 游戏状态枚举
#[derive(PartialEq, Copy, Clone)]
pub enum GameState {
    /// 主菜单
    MainMenu,
    /// 游戏中
    Playing,
    /// 暂停中
    Paused,
    /// 游戏结束
    GameOver,
}
