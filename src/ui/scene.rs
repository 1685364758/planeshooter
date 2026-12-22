//! 游戏进行中的画面：背景、实体与左上角 HUD。

use macroquad::prelude::*;

use super::Ui;
use crate::constants::*;
use crate::game::{GameWorld, RewardPopup};
use crate::runtime::{draw_text_ex, measure_text, TextParams};

/// 把贴图拉伸绘制到指定矩形。
fn draw_sprite(texture: &Texture2D, rect: Rect, tint: Color) {
    draw_texture_ex(
        texture,
        rect.x,
        rect.y,
        tint,
        DrawTextureParams {
            dest_size: Some(rect.size()),
            ..Default::default()
        },
    );
}

impl Ui<'_> {
    /// 绘制游戏运行中的实体（敌人、子弹、玩家）与 HUD。
    pub fn draw_game_scene(&self, game: &GameWorld) {
        self.draw_background(game.bg_scroll_y(), DEFAULT_BACKGROUND_MODE);
        self.draw_enemies(game);
        for bullet in game.player_bullets() {
            draw_sprite(&self.assets.bullet_tex, bullet.rect, WHITE);
        }
        self.draw_player(game);
        for popup in game.reward_popups() {
            self.draw_reward_popup(popup);
        }
        // 敌弹画在最上层，避免被敌人、玩家或飘字遮挡
        for bullet in game.enemy_bullets() {
            let center = bullet.rect.center();
            let radius = bullet.rect.w / 2.0;
            draw_circle(center.x, center.y, radius, MAGENTA);
            draw_circle(center.x, center.y, radius * 0.5, WHITE);
        }
        self.draw_hud(game);
    }

    fn draw_enemies(&self, game: &GameWorld) {
        for enemy in game.enemies() {
            let rect = enemy.rect;
            let texture = self.assets.enemy_texture(enemy.enemy_type.sprite());
            draw_sprite(texture, rect, WHITE);

            // 受伤后才显示血条
            let ratio = enemy.hp_ratio();
            if ratio < 1.0 {
                let bar_y = rect.y - self.layout.world(8.0);
                let bar_h = self.layout.world(5.0);
                draw_rectangle(rect.x, bar_y, rect.w, bar_h, RED);
                draw_rectangle(rect.x, bar_y, rect.w * ratio, bar_h, GREEN);
            }
        }
    }

    /// 绘制玩家，无敌期间闪烁。
    fn draw_player(&self, game: &GameWorld) {
        let player = game.player();
        let flashing =
            player.invincible_timer > 0.0 && (player.invincible_timer * 10.0) as i32 % 2 == 0;
        let tint = if flashing { RED } else { WHITE };
        draw_sprite(&self.assets.player_tex, player.rect, tint);
    }

    /// 绘制击杀奖励飘字：上浮，后半段淡出。
    fn draw_reward_popup(&self, popup: &RewardPopup) {
        let progress = popup.progress();
        let alpha = (2.0 * (1.0 - progress)).min(1.0);
        let font_size = self.layout.font_size(28.0);
        let line_h = font_size as f32;

        let mut lines = vec![(format!("+{}", popup.reward.score), YELLOW)];
        if popup.reward.medals > 0 {
            lines.push((format!("+{} 勋章", popup.reward.medals), GREEN));
        }

        // 敌人可能在屏幕边缘被击杀，把文字限制在屏幕内
        let rise = self.layout.world(REWARD_POPUP_RISE) * progress;
        let top = (popup.position.y - rise).max(line_h);
        let shadow = self.layout.ui(2.0);
        for (i, (text, color)) in lines.iter().enumerate() {
            let text_w = measure_text(text, &self.assets.font, font_size);
            let max_x = (screen_width() - text_w).max(0.0);
            let x = (popup.position.x - text_w / 2.0).clamp(0.0, max_x);
            let y = top + line_h * i as f32;
            // 先画一层黑色阴影，保证在杂乱背景上看得清
            for (offset, color) in [(shadow, BLACK), (0.0, *color)] {
                draw_text_ex(
                    text,
                    x + offset,
                    y + offset,
                    TextParams {
                        font: &self.assets.font,
                        font_size,
                        color: Color { a: alpha, ..color },
                    },
                );
            }
        }
    }

    fn draw_hud(&self, game: &GameWorld) {
        let mut lines = vec![
            (format!("分数: {}", game.score()), YELLOW),
            (format!("击杀: {}", game.kills()), ORANGE),
            (format!("生命: {}", game.player().hp), RED),
            (format!("勋章: {}", game.medals()), GOLD),
            (format!("武器: {}", game.weapon().current.name()), SKYBLUE),
        ];
        let combo = game.combo();
        if combo.count() >= 2 {
            let text = format!("连杀: {} (分数+{}%)", combo.count(), combo.bonus_percent());
            lines.push((text, GREEN));

            // 连杀剩余时间条，位于连杀文字下方
            let bar_y = self.layout.ui(35.0 * lines.len() as f32 + 3.0);
            let bar_w = self.layout.ui(150.0) * combo.time_ratio();
            draw_rectangle(self.layout.ui(10.0), bar_y, bar_w, self.layout.ui(5.0), GREEN);
        }
        for (i, (text, color)) in lines.into_iter().enumerate() {
            draw_text_ex(
                &text,
                self.layout.ui(10.0),
                self.layout.ui(30.0 + 35.0 * i as f32),
                TextParams {
                    font: &self.assets.font,
                    font_size: self.layout.font_size(30.0),
                    color,
                },
            );
        }
    }
}
