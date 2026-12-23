//! 按钮样式与 UI 动作枚举。

use macroquad::prelude::*;

use crate::game::{ConsumableType, WeaponType};

/// 按钮样式配置。
pub struct ButtonStyle {
    pub bg_color: Color,
    pub bg_color_hover: Option<Color>,
    pub border_color: Option<Color>,
    pub text_color: Color,
    pub text_size: f32,
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            bg_color: Color::new(0.2, 0.2, 0.2, 1.0),
            bg_color_hover: Some(Color::new(0.3, 0.3, 0.3, 1.0)),
            border_color: Some(WHITE),
            text_color: WHITE,
            text_size: 30.0,
        }
    }
}

/// UI 动作：把界面上的点击/选择事件回传给主循环。
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum UiAction {
    None,
    StartGame,
    StartSpectate,
    CycleSpeed,
    OpenSettings,
    OpenShop,
    Quit,
    Back,
    Continue,
    ToMainMenu,
    BuyWeapon(WeaponType),
    SwitchWeapon(WeaponType),
    BuyConsumable(ConsumableType),
}
