//! 工具函数模块
//! 存放碰撞检测、输入辅助、缩放等通用工具

use macroquad::input::mouse_position;
use macroquad::window::screen_width;

use crate::constants::DESIGN_WIDTH;

/// Android 平台默认缩放修正因子
/// Android 设备通常 DPI 较高，需要额外放大以保持可读性
#[cfg(target_os = "android")]
pub const DEFAULT_PLATFORM_SCALE: f32 = 1.3;
#[cfg(not(target_os = "android"))]
pub const DEFAULT_PLATFORM_SCALE: f32 = 1.0;

/// 缩放配置，每帧构造一次
///
/// 封装了屏幕缩放因子，避免每帧重复计算。
/// `ui_scale` 可由设置界面动态调整，下一帧生效。
pub struct Scale {
    /// 实际缩放倍率 = screen_width / DESIGN_WIDTH * platform_scale * ui_scale
    factor: f32,
    /// 用户可调节的 UI 缩放乘数（来自设置界面）
    #[allow(dead_code)]
    ui_scale: f32,
}

impl Scale {
    /// 根据当前屏幕尺寸和用户设置构造缩放上下文
    pub fn new(ui_scale: f32) -> Self {
        let factor = screen_width() / DESIGN_WIDTH * DEFAULT_PLATFORM_SCALE * ui_scale;
        Self { factor, ui_scale }
    }

    /// 将设计像素值转换为实际屏幕像素值
    pub fn s(&self, v: f32) -> f32 {
        v * self.factor
    }

    /// 将设计字号转换为实际字号
    pub fn font_size(&self, design_size: f32) -> u16 {
        (design_size * self.factor) as u16
    }

    /// 获取原始缩放倍率（用于速度等需要直接乘的场景）
    pub fn factor(&self) -> f32 {
        self.factor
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
