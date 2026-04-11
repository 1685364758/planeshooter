//! 工具函数模块
//! 存放碰撞检测、输入辅助、缩放等通用工具

use macroquad::input::mouse_position;
use macroquad::window::screen_width;

use crate::constants::DESIGN_WIDTH;

/// 获取当前设备建议的 UI 初始缩放比例
/// 使用系统提供的 DPI 缩放因子 (dpi_scale) 进行温和补偿
pub fn get_recommended_ui_scale() -> f32 {
    // macroquad 底层使用 miniquad，其 window 模块提供了 dpi_scale
    let sys_scale: f32 = macroquad::miniquad::window::dpi_scale();

    // 由于 factor 已经包含了 screen_width / DESIGN_WIDTH 的适配，
    // 此处的 ui_scale 仅作为针对“物理密度”的可读性补偿。
    // 我们采用温和公式：1.0 系统缩放对应 1.0；3.0 系统缩放（常见手机）对应 1.5
    let recommended = 1.0 + (sys_scale - 1.0) * 0.25;

    // 限制在常量定义的范围内
    recommended.clamp(
        crate::constants::UI_SCALE_MIN,
        crate::constants::UI_SCALE_MAX,
    )
}

/// 缩放配置，每帧构造一次
///
/// 封装了屏幕缩放因子，避免每帧重复计算。
/// `ui_scale` 可由设置界面动态调整，下一帧生效。
pub struct Scale {
    /// 实际缩放倍率 = screen_width / DESIGN_WIDTH * ui_scale
    factor: f32,
    /// 用户可调节的 UI 缩放乘数（来自设置界面）
    #[allow(dead_code)]
    ui_scale: f32,
}

impl Scale {
    /// 根据当前屏幕尺寸和用户设置构造缩放上下文
    pub fn new(ui_scale: f32) -> Self {
        let factor = screen_width() / DESIGN_WIDTH * ui_scale;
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
