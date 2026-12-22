/// 界面布局：把界面设计尺寸按用户设置的缩放倍率换算为画布尺寸。
pub struct LayoutContext {
    ui_scale: f32,
}

impl LayoutContext {
    pub fn new(ui_scale: f32) -> Self {
        Self { ui_scale }
    }

    pub fn ui(&self, v: f32) -> f32 {
        v * self.ui_scale
    }
}
