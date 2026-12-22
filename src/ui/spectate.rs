//! 机器人观战画面：在普通游戏画面上叠加机器人信息、倍速与结算。

use macroquad::prelude::*;

use super::Ui;
use crate::constants::*;
use crate::game::BotMatch;
use crate::ui::{ButtonStyle, UiAction};

impl Ui<'_> {
    pub fn draw_spectate(&self, game: &BotMatch) -> UiAction {
        self.draw_game_scene(game.world());
        self.title(
            &format!("Bot: {}", game.personality().name()),
            self.layout.ui(30.0),
            26.0,
            WHITE,
        );
        if let Some(countdown) = game.restart_countdown() {
            self.draw_bot_result(game, countdown);
        }

        if self.corner_button(0, "退出") {
            return UiAction::ToMainMenu;
        }
        if self.corner_button(1, &format!("{}x", game.speed())) {
            return UiAction::CycleSpeed;
        }
        UiAction::None
    }

    /// 右上角自上而下排列的小按钮。
    fn corner_button(&self, row: usize, text: &str) -> bool {
        let x = screen_width() - self.layout.ui(SPECTATE_BTN_WIDTH + PAUSE_BTN_MARGIN);
        let row_h = PAUSE_BTN_SIZE + PAUSE_BTN_MARGIN;
        let y = self.layout.ui(PAUSE_BTN_MARGIN + row_h * row as f32);
        self.button_with_style(
            x,
            y,
            SPECTATE_BTN_WIDTH,
            PAUSE_BTN_SIZE,
            text,
            ButtonStyle {
                bg_color: Color::new(0.0, 0.0, 0.0, 0.5),
                bg_color_hover: Some(Color::new(0.0, 0.0, 0.0, 0.7)),
                border_color: None,
                text_color: WHITE,
                text_size: 26.0,
            },
        )
    }

    fn draw_bot_result(&self, game: &BotMatch, countdown: f32) {
        let (_, y, _, _) = self.draw_centered_panel(PAUSE_MENU_WIDTH, PAUSE_MENU_HEIGHT, 0.8);
        let world = game.world();
        self.title("刘子铜获胜", y + self.layout.ui(50.0), 40.0, RED);
        let lines = [
            (format!("{} 已阵亡", game.personality().name()), WHITE),
            (format!("分数: {}", world.score()), YELLOW),
            (format!("击杀: {}", world.kills()), ORANGE),
            (format!("最高连杀: {}", world.max_combo()), GREEN),
            (format!("{:.0} 秒后下一局", countdown.ceil()), GRAY),
        ];
        for (i, (text, color)) in lines.iter().enumerate() {
            let line_y = y + self.layout.ui(95.0 + 32.0 * i as f32);
            self.title(text, line_y, 24.0, *color);
        }
    }
}
