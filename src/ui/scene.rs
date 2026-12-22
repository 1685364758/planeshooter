//! 游戏进行中的画面：背景、实体与左上角 HUD。

use macroquad::prelude::*;

use super::Ui;
use crate::constants::*;
use crate::game::GameWorld;
use crate::runtime::{draw_text_ex, TextParams};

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
        // 敌弹画在最上层，避免被敌人或玩家遮挡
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

    fn draw_hud(&self, game: &GameWorld) {
        let lines = [
            (format!("分数: {}", game.score()), YELLOW),
            (format!("击杀: {}", game.kills()), ORANGE),
            (format!("生命: {}", game.player().hp), RED),
            (format!("勋章: {}", game.medals()), GOLD),
            (format!("武器: {}", game.weapon().current.name()), SKYBLUE),
        ];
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
