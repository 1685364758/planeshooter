use macroquad::miniquad;
use macroquad::window::screen_width;

use crate::constants::{DESIGN_WIDTH, UI_SCALE_MAX, UI_SCALE_MIN};

pub fn get_recommended_ui_scale() -> f32 {
    let sys_scale = miniquad::window::dpi_scale();
    let recommended = 1.0 + (sys_scale - 1.0) * 0.25;
    recommended.clamp(UI_SCALE_MIN, UI_SCALE_MAX)
}

pub struct LayoutContext {
    world_factor: f32,
    ui_factor: f32,
}

impl LayoutContext {
    pub fn new(ui_scale_setting: f32) -> Self {
        let world_factor = screen_width() / DESIGN_WIDTH;
        let ui_factor = world_factor * ui_scale_setting;
        Self {
            world_factor,
            ui_factor,
        }
    }

    pub fn world(&self, v: f32) -> f32 {
        v * self.world_factor
    }

    pub fn ui(&self, v: f32) -> f32 {
        v * self.ui_factor
    }

    pub fn world_factor(&self) -> f32 {
        self.world_factor
    }

    pub fn font_size(&self, design_size: f32) -> u16 {
        // 钳制到合法范围：至少为 1，避免 0 尺寸导致除零/绘制异常。
        let px = design_size * self.ui_factor;
        px.clamp(1.0, u16::MAX as f32) as u16
    }
}
