//! 游戏常量模块
//! 存放游戏中使用的各种配置参数和固定数值

use macroquad::math::Rect;

/// 固定画布（9:20）。所有游戏逻辑与界面都使用画布坐标，与窗口大小无关，
/// 由 `runtime::viewport` 负责缩放到窗口中。
pub const CANVAS: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 600.0,
    h: 600.0 * 20.0 / 9.0,
};
/// 默认窗口宽度
pub const WINDOW_WIDTH: i32 = 432;
/// 默认窗口高度
pub const WINDOW_HEIGHT: i32 = 960;

/// 玩家移动速度（画布单位/秒）
pub const PLAYER_SPEED: f32 = 400.0;
/// 子弹移动速度（画布单位/秒）
pub const BULLET_SPEED: f32 = 700.0;
/// 被击中后无敌时间（秒）
pub const INVINCIBLE_TIME: f32 = 3.0;
/// 玩家子弹最大数量
pub const MAX_PLAYER_BULLETS: usize = 100;
/// 敌人子弹最大数量
pub const MAX_ENEMY_BULLETS: usize = 200;
/// 敌人最大数量
pub const MAX_ENEMIES: usize = 50;
/// 玩家初始生命值
pub const PLAYER_INITIAL_HP: i32 = 3;
/// 玩家子弹伤害值
pub const BULLET_DAMAGE: i32 = 1;
/// 敌人子弹伤害值
pub const ENEMY_BULLET_DAMAGE: i32 = 1;
/// 撞机伤害值
pub const RAM_DAMAGE: i32 = 1;
/// 敌人开火线（屏幕高度比例），越过此线后不再射击
pub const ENEMY_FIRE_ZONE: f32 = 0.6;

// ================== 击杀奖励常量 ==================
/// 首杀后的连杀时限（秒），超过该时间没有击杀则中断
pub const COMBO_WINDOW_START: f32 = 2.5;
/// 连杀时限的下限（秒），连杀越高越接近
pub const COMBO_WINDOW_MIN: f32 = 1.2;
/// 时限收紧到一半所需的连杀数，越小收紧越快
pub const COMBO_WINDOW_HALFWAY: f32 = 20.0;
/// 每多一连杀增加的分数加成（百分比，无上限）
pub const COMBO_BONUS_PERCENT: i32 = 10;
/// 每满多少连杀额外奖励 1 枚勋章
pub const COMBO_MEDAL_STEP: u32 = 10;
/// 奖励飘字持续时间（秒）
pub const REWARD_POPUP_TIME: f32 = 1.0;
/// 奖励飘字上浮距离
pub const REWARD_POPUP_RISE: f32 = 60.0;

// ================== 武器系统常量 ==================
/// 基础武器射击频率
pub const WEAPON_BASIC_FIRE_RATE: f32 = 0.25;
/// 快速武器射击频率
pub const WEAPON_RAPID_FIRE_RATE: f32 = 0.12;
/// 葡萄弹射击频率
pub const WEAPON_SPREAD_FIRE_RATE: f32 = 0.30;

/// 葡萄弹子弹数量
pub const WEAPON_SPREAD_COUNT: usize = 5;
/// 葡萄弹扩散角度（弧度）
pub const WEAPON_SPREAD_ANGLE: f32 = 0.35;

/// 快速武器价格（勋章）
pub const WEAPON_RAPID_PRICE: i32 = 10;
/// 葡萄弹武器价格（勋章）
pub const WEAPON_SPREAD_PRICE: i32 = 20;
/// 快速葡萄弹武器价格（勋章）
pub const WEAPON_RAPID_SPREAD_PRICE: i32 = 40;
/// 消耗品价格（勋章）
pub const REPAIR_KIT_PRICE: i32 = 15;

/// 玩家宽度
pub const PLAYER_W: f32 = 100.0;
/// 玩家高度
pub const PLAYER_H: f32 = 100.0;
/// 子弹宽度
pub const BULLET_W: f32 = 12.0;
/// 子弹高度
pub const BULLET_H: f32 = 24.0;

/// 暂停菜单宽度
pub const PAUSE_MENU_WIDTH: f32 = 300.0;
/// 暂停菜单高度
pub const PAUSE_MENU_HEIGHT: f32 = 250.0;

/// 设置菜单宽度
pub const SETTINGS_MENU_WIDTH: f32 = 400.0;
/// 设置菜单高度
pub const SETTINGS_MENU_HEIGHT: f32 = 350.0;

/// 商店菜单宽度
pub const SHOP_MENU_WIDTH: f32 = 450.0;
/// 商店菜单高度
pub const SHOP_MENU_HEIGHT: f32 = 400.0;

/// 菜单按钮宽度
pub const MENU_BUTTON_WIDTH: f32 = 200.0;
/// 菜单按钮高度
pub const MENU_BUTTON_HEIGHT: f32 = 50.0;
/// 菜单按钮间距
pub const MENU_BUTTON_SPACING: f32 = 20.0;

/// 滑动条宽度
pub const SLIDER_WIDTH: f32 = 250.0;
/// 滑动条高度
pub const SLIDER_HEIGHT: f32 = 20.0;

/// 暂停按钮大小
pub const PAUSE_BTN_SIZE: f32 = 50.0;
/// 暂停按钮距右边距
pub const PAUSE_BTN_MARGIN: f32 = 15.0;

/// 观战界面右上角按钮宽度
pub const SPECTATE_BTN_WIDTH: f32 = 70.0;
/// 机器人阵亡后到下一局开始的时间（秒）
pub const BOT_MATCH_RESTART_DELAY: f32 = 3.0;

/// 滚动条宽度
pub const SCROLLBAR_WIDTH: f32 = 15.0;
/// 滚动条滑块最小高度
pub const SCROLLBAR_THUMB_MIN_HEIGHT: f32 = 30.0;
/// 滚动条边距
pub const SCROLLBAR_PADDING: f32 = 5.0;

/// 商店商品项高度
pub const SHOP_ITEM_HEIGHT: f32 = 60.0;
/// 商店商品项间距
pub const SHOP_ITEM_SPACING: f32 = 10.0;

/// 背景滚动速度（画布单位/秒）
pub const BG_SCROLL_SPEED: f32 = 100.0;

/// 界面缩放最小值
pub const UI_SCALE_MIN: f32 = 0.5;
/// 界面缩放最大值
pub const UI_SCALE_MAX: f32 = 2.0;

/// 背景填充模式
#[allow(dead_code)]
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum BackgroundMode {
    /// 填充模式：保持比例居中显示，可能有黑边
    Fill,
    /// 拉伸模式：不保持比例，拉伸填满整个屏幕
    Stretch,
    /// 平铺模式：重复平铺（默认模式）
    Tile,
}
/// 默认背景模式
pub const DEFAULT_BACKGROUND_MODE: BackgroundMode = BackgroundMode::Fill;
