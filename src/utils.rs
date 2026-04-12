//! 工具函数模块
//! 存放碰撞检测、输入辅助、缩放等通用工具

use macroquad::input::mouse_position;
use macroquad::window::screen_width;

use crate::constants::DESIGN_WIDTH;

/// 获取当前设备建议的 UI 初始缩放比例
pub fn get_recommended_ui_scale() -> f32 {
    let sys_scale: f32 = macroquad::miniquad::window::dpi_scale();
    let recommended = 1.0 + (sys_scale - 1.0) * 0.25;
    recommended.clamp(
        crate::constants::UI_SCALE_MIN,
        crate::constants::UI_SCALE_MAX,
    )
}

/// 缩放上下文，每帧构造一次
///
/// 封装了物理适配缩放和 UI 自定义缩放。
pub struct Scale {
    /// 基础游戏缩放（物理、实体大小适配）
    game_factor: f32,
    /// 最终 UI 缩放（游戏缩放 * 用户设置缩放）
    ui_factor: f32,
}

impl Scale {
    pub fn new(ui_scale_setting: f32) -> Self {
        let game_factor = screen_width() / DESIGN_WIDTH;
        let ui_factor = game_factor * ui_scale_setting;
        Self {
            game_factor,
            ui_factor,
        }
    }

    /// 游戏逻辑缩放（物理、实体大小）：不随用户设置改变，仅随窗口适配
    pub fn gs(&self, v: f32) -> f32 {
        v * self.game_factor
    }

    /// UI 缩放：随用户设置改变
    pub fn us(&self, v: f32) -> f32 {
        v * self.ui_factor
    }

    /// 获取物理缩放因子（用于速度计算）
    pub fn game_factor(&self) -> f32 {
        self.game_factor
    }

    /// 获取 UI 字号
    pub fn font_size(&self, design_size: f32) -> u16 {
        (design_size * self.ui_factor) as u16
    }
}

/// 矩形碰撞检测函数
///
/// 检查两个矩形区域是否有重叠
pub fn check_collision(
    x1: f32,
    y1: f32,
    w1: f32,
    h1: f32,
    x2: f32,
    y2: f32,
    w2: f32,
    h2: f32,
) -> bool {
    x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
}

/// 检测鼠标是否在矩形区域内
///
/// 常用于按钮点击检测
pub fn is_mouse_in_rect(x: f32, y: f32, width: f32, height: f32) -> bool {
    let mouse_pos = mouse_position();
    mouse_pos.0 >= x && mouse_pos.0 <= x + width && mouse_pos.1 >= y && mouse_pos.1 <= y + height
}
