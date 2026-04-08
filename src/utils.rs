//! 工具函数模块
//! 存放碰撞检测、输入辅助、缩放等通用工具

use macroquad::input::mouse_position;
use macroquad::window::screen_width;

use crate::constants::DESIGN_WIDTH;

/// 全局缩放倍率，基于当前屏幕宽度与设计宽度的比值
pub fn scale() -> f32 {
    #[cfg(target_os = "android")]
    return (screen_width() / DESIGN_WIDTH) * 1.3;

    #[cfg(not(target_os = "android"))]
    return screen_width() / DESIGN_WIDTH;
}

/// 将设计像素值缩放到实际屏幕像素值
pub fn s(v: f32) -> f32 {
    v * scale()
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
