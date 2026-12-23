//! 各个菜单界面的绘制：主菜单、暂停、设置、游戏结束。

use macroquad::prelude::*;

use super::{menu_buttons_height, Ui};
use crate::constants::*;
use crate::game::GameSettings;
use crate::ui::UiAction;

const SETTINGS_PANEL_WIDTH: f32 = 400.0;
/// 设置面板中第一条滑动条的位置，上方留给它的标签。
const FIRST_SLIDER_Y: f32 = 50.0;
/// 每条滑动条（含标签）占用的高度。
const SLIDER_ROW_HEIGHT: f32 = 60.0;

impl Ui<'_> {
    /// 绘制主菜单界面并返回用户的操作结果。
    pub fn draw_main_menu(&self, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        self.centered_text("刘子铜飞机大战", CANVAS.h * 0.25, 60.0, YELLOW);
        self.menu_buttons(
            CANVAS.h * 0.45,
            &[
                ("开始游戏", UiAction::StartGame),
                ("Bot vs. 刘子铜", UiAction::StartSpectate),
                ("游戏设置", UiAction::OpenSettings),
                ("退出游戏", UiAction::Quit),
            ],
        )
    }

    /// 绘制设置界面并处理参数修改。返回用户的操作结果，音量由上层统一同步。
    pub fn draw_settings(&self, settings: &mut GameSettings, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);

        let sliders = [
            ("主音量", &mut settings.master_volume, 0.0..=1.0),
            ("BGM音量", &mut settings.bgm_volume, 0.0..=1.0),
            (
                "界面缩放",
                &mut settings.ui_scale,
                UI_SCALE_MIN..=UI_SCALE_MAX,
            ),
        ];
        let buttons_y = FIRST_SLIDER_Y + SLIDER_ROW_HEIGHT * sliders.len() as f32;
        let panel = self.draw_centered_panel(
            SETTINGS_PANEL_WIDTH,
            buttons_y + menu_buttons_height(1) + PANEL_PADDING,
            0.9,
        );

        for (i, (label, value, range)) in sliders.into_iter().enumerate() {
            let slider_y = FIRST_SLIDER_Y + SLIDER_ROW_HEIGHT * i as f32;
            self.slider(
                panel.x + self.layout.ui(PANEL_PADDING),
                panel.y + self.layout.ui(slider_y),
                label,
                value,
                range,
            );
        }
        self.menu_buttons(
            panel.y + self.layout.ui(buttons_y),
            &[("返回", UiAction::Back)],
        )
    }

    /// 绘制暂停菜单。
    pub fn draw_pause_menu(&self) -> UiAction {
        // 整屏变暗
        let shade = Color::new(0.0, 0.0, 0.0, 0.5);
        draw_rectangle(0.0, 0.0, CANVAS.w, CANVAS.h, shade);

        let entries = [
            ("继续游戏", UiAction::Continue),
            ("商店", UiAction::OpenShop),
            ("游戏设置", UiAction::OpenSettings),
            ("返回主菜单", UiAction::ToMainMenu),
        ];
        let height = PANEL_PADDING * 2.0 + menu_buttons_height(entries.len());
        let panel = self.draw_centered_panel(MENU_PANEL_WIDTH, height, 0.8);
        self.menu_buttons(panel.y + self.layout.ui(PANEL_PADDING), &entries)
    }

    /// 绘制游戏结束界面。
    pub fn draw_game_over(&self, score: i32, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);

        let entries = [
            ("再来一场", UiAction::StartGame),
            ("返回主菜单", UiAction::ToMainMenu),
        ];
        let buttons_y = 105.0;
        let panel = self.draw_centered_panel(
            MENU_PANEL_WIDTH,
            buttons_y + menu_buttons_height(entries.len()) + PANEL_PADDING,
            0.8,
        );
        self.centered_text("游戏结束", panel.y + self.layout.ui(50.0), 40.0, RED);
        self.centered_text(
            &format!("最终分数: {score}"),
            panel.y + self.layout.ui(85.0),
            24.0,
            YELLOW,
        );
        self.menu_buttons(panel.y + self.layout.ui(buttons_y), &entries)
    }
}
