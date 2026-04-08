//! 游戏模型模块
//! 定义游戏中使用的各种实体结构和状态枚举

use crate::utils::Scale;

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
    /// 初始化基础实体对象（尺寸在激活时由调用方设置）
    pub const fn new() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        }
    }
}

/// 敌人配置结构，用于定义每种敌人类型的固有属性
pub struct EnemyConfig {
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub speed: f32,
    pub score_value: i32,
}

/// 敌人类型枚举
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum EnemyType {
    /// 普通小怪
    Minion,
    /// 精英敌人
    Elite,
}

impl EnemyType {
    /// 获取该类型的配置信息（已缩放到当前屏幕尺寸）
    pub fn get_config(&self, sc: &Scale) -> EnemyConfig {
        match self {
            EnemyType::Minion => EnemyConfig {
                w: sc.s(100.0),
                h: sc.s(100.0),
                hp: 2,
                speed: sc.factor() * 250.0,
                score_value: 10,
            },
            EnemyType::Elite => EnemyConfig {
                w: sc.s(150.0),
                h: sc.s(150.0),
                hp: 5,
                speed: sc.factor() * 150.0,
                score_value: 50,
            },
        }
    }

    /// 获取该类型对应的贴图资源路径
    pub fn texture_path(&self) -> &'static str {
        match self {
            EnemyType::Minion => "enemy_1.png",
            EnemyType::Elite => "enemy_1.png", // 暂时共用，未来可替换为 assets/enemy_2.png
        }
    }
}

/// 敌人类，包含状态属性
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

    /// 在指定位置以指定类型重生/初始化敌人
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
    pub is_dragging: bool,
    pub drag_offset_x: f32,
    pub drag_offset_y: f32,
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
    /// 设置菜单
    Settings,
}

/// 游戏设置结构体
pub struct GameSettings {
    /// 主音量 (0.0 - 1.0)
    pub master_volume: f32,
    /// BGM音量 (0.0 - 1.0)
    pub bgm_volume: f32,
    /// 界面缩放倍率 (UI_SCALE_MIN ~ UI_SCALE_MAX)
    pub ui_scale: f32,
}

impl GameSettings {
    pub fn new(ui_scale: f32) -> Self {
        Self {
            master_volume: 1.0,
            bgm_volume: 0.5,
            ui_scale,
        }
    }

    /// 获取实际的BGM播放音量（主音量 * BGM分音量）
    pub fn get_actual_bgm_volume(&self) -> f32 {
        self.master_volume * self.bgm_volume
    }
}
