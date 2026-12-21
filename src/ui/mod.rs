//! UI 渲染模块：组合控件（`widgets`）绘制游戏各个界面与 HUD（`menus`）。

mod menus;
mod widgets;

pub use widgets::{ButtonStyle, ScrollView, ScrollViewState, UiAction, VBox};

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::GameWorld;
use crate::runtime::{draw_text_ex, measure_text, Assets, FrameInput, LayoutContext, TextParams};
use crate::utils::is_point_in_rect;

/// UI 渲染器：持有布局、资源与当前帧输入的不可变引用。
pub struct Ui<'a> {
    pub(crate) layout: &'a LayoutContext,
    pub(crate) assets: &'a Assets,
    pub(crate) input: &'a FrameInput,
}

impl<'a> Ui<'a> {
    pub fn new(layout: &'a LayoutContext, assets: &'a Assets, input: &'a FrameInput) -> Self {
        Self {
            layout,
            assets,
            input,
        }
    }

    fn is_mouse_in_rect(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        is_point_in_rect(
            self.input.mouse_position.0,
            self.input.mouse_position.1,
            x,
            y,
            width,
            height,
        )
    }

    /// 在屏幕中心绘制一个半透明底框，返回其 (x, y, width, height)。
    /// 各菜单共用，消除重复的“算居中坐标 + 画底色”代码。
    pub fn draw_centered_panel(
        &self,
        w_design: f32,
        h_design: f32,
        bg_alpha: f32,
    ) -> (f32, f32, f32, f32) {
        let w = self.layout.ui(w_design);
        let h = self.layout.ui(h_design);
        let x = (screen_width() - w) / 2.0;
        let y = (screen_height() - h) / 2.0;
        draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, bg_alpha));
        (x, y, w, h)
    }

    /// 绘制居中标题文本。
    pub fn title(&self, text: &str, y: f32, design_size: f32, color: Color) {
        let font_size = self.layout.font_size(design_size);
        let text_w = measure_text(text, &self.assets.font, font_size);
        draw_text_ex(
            text,
            (screen_width() - text_w) / 2.0,
            y,
            TextParams {
                font: &self.assets.font,
                font_size,
                color,
            },
        );
    }

    /// 基础按钮：处理绘制并返回是否被点击。
    pub fn button(&self, x: f32, y: f32, design_w: f32, design_h: f32, text: &str) -> bool {
        self.button_with_style(x, y, design_w, design_h, text, ButtonStyle::default())
    }

    /// 带自定义样式的按钮。
    pub fn button_with_style(
        &self,
        x: f32,
        y: f32,
        design_w: f32,
        design_h: f32,
        text: &str,
        style: ButtonStyle,
    ) -> bool {
        let w = self.layout.ui(design_w);
        let h = self.layout.ui(design_h);
        let hovered = self.is_mouse_in_rect(x, y, w, h);

        let bg_color = style
            .bg_color_hover
            .filter(|_| hovered)
            .unwrap_or(style.bg_color);

        draw_rectangle(x, y, w, h, bg_color);
        if let Some(border_color) = style.border_color {
            draw_rectangle_lines(x, y, w, h, self.layout.ui(2.0), border_color);
        }

        let font_size = self.layout.font_size(style.text_size);
        let text_w = measure_text(text, &self.assets.font, font_size);
        draw_text_ex(
            text,
            x + (w - text_w) / 2.0,
            y + (h - font_size as f32) / 2.0 + font_size as f32 * 0.7,
            TextParams {
                font: &self.assets.font,
                font_size,
                color: style.text_color,
            },
        );

        hovered && self.input.mouse_released
    }

    /// 滑动条：绘制并处理拖动逻辑，返回时把最新值写回 `value`。
    pub fn slider(
        &self,
        x: f32,
        y: f32,
        design_w: f32,
        design_h: f32,
        value: &mut f32,
        min: f32,
        max: f32,
        label: &str,
    ) -> bool {
        let w = self.layout.ui(design_w);
        let h = self.layout.ui(design_h);

        let label_size = self.layout.font_size(24.0);
        draw_text_ex(
            label,
            x,
            y - self.layout.ui(10.0),
            TextParams {
                font: &self.assets.font,
                font_size: label_size,
                color: WHITE,
            },
        );

        draw_rectangle(x, y, w, h, GRAY);
        let fill_ratio = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        draw_rectangle(x, y, w * fill_ratio, h, SKYBLUE);
        draw_rectangle_lines(x, y, w, h, self.layout.ui(2.0), WHITE);

        let val_text = format!("{:.0}%", *value * 100.0);
        draw_text_ex(
            &val_text,
            x + w + self.layout.ui(10.0),
            y + h * 0.8,
            TextParams {
                font: &self.assets.font,
                font_size: self.layout.font_size(20.0),
                color: WHITE,
            },
        );

        if self.input.mouse_down && self.is_mouse_in_rect(x, y, w, h) {
            let (mx, _) = self.input.mouse_position;
            let new_val = min + ((mx - x) / w).clamp(0.0, 1.0) * (max - min);
            if (new_val - *value).abs() > 0.001 {
                *value = new_val;
                return true;
            }
        }
        false
    }

    /// 绘制滚动背景。
    pub fn draw_background(&self, bg_scroll_y: f32, mode: BackgroundMode) {
        let bg_w = self.assets.bg_tex.width();
        let bg_h = self.assets.bg_tex.height();
        let sw = screen_width();
        let sh = screen_height();

        match mode {
            BackgroundMode::Fill => {
                // 填充模式：保持比例居中，从上往下滚动
                let scale = (sw / bg_w).min(sh / bg_h);
                let draw_w = bg_w * scale;
                let draw_h = bg_h * scale;
                let draw_x = (sw - draw_w) / 2.0;
                let scroll_offset = bg_scroll_y % draw_h;

                // 绘制足够多的副本确保完全覆盖屏幕（从上往下）
                let mut y = -draw_h + scroll_offset;
                while y < sh + draw_h {
                    draw_texture_ex(
                        &self.assets.bg_tex,
                        draw_x,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(draw_w, draw_h)),
                            ..Default::default()
                        },
                    );
                    y += draw_h;
                }
            }
            BackgroundMode::Stretch => {
                // 拉伸模式：拉伸填满，从上往下滚动
                let scroll_offset = bg_scroll_y % sh;

                // 绘制足够多的副本确保完全覆盖屏幕（从上往下）
                let mut y = -sh + scroll_offset;
                while y < sh + sh {
                    draw_texture_ex(
                        &self.assets.bg_tex,
                        0.0,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(sw, sh)),
                            ..Default::default()
                        },
                    );
                    y += sh;
                }
            }
            BackgroundMode::Tile => {
                // 平铺模式：重复平铺（从上往下滚动）
                let mut y = -(bg_scroll_y % bg_h) - bg_h;
                while y < sh + bg_h {
                    let mut x = 0.0;
                    while x < sw + bg_w {
                        draw_texture(&self.assets.bg_tex, x, y, WHITE);
                        x += bg_w;
                    }
                    y += bg_h;
                }
            }
        }
    }

    /// 绘制游戏运行中的实体（敌人、子弹、玩家）与 HUD。
    pub fn draw_game_scene(&self, game: &GameWorld) {
        self.draw_background(game.bg_scroll_y(), DEFAULT_BACKGROUND_MODE);

        // 绘制敌人
        for enemy in game.enemies().iter().filter(|e| e.active) {
            if let Some(tex) = self.assets.enemy_textures.get(&enemy.enemy_type) {
                draw_texture_ex(
                    tex,
                    enemy.x,
                    enemy.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(enemy.w, enemy.h)),
                        ..Default::default()
                    },
                );
            }
            // 血条
            if enemy.hp < enemy.max_hp {
                let bar_y = enemy.y - self.layout.world(8.0);
                draw_rectangle(enemy.x, bar_y, enemy.w, self.layout.world(5.0), RED);
                draw_rectangle(
                    enemy.x,
                    bar_y,
                    enemy.w * (enemy.hp as f32 / enemy.max_hp as f32),
                    self.layout.world(5.0),
                    GREEN,
                );
            }
        }

        // 绘制子弹
        for bullet in game.bullets().iter().filter(|b| b.active) {
            draw_texture_ex(
                &self.assets.bullet_tex,
                bullet.x,
                bullet.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(bullet.w, bullet.h)),
                    ..Default::default()
                },
            );
        }

        // 绘制玩家（无敌闪烁）
        let player = game.player();
        let player_color = if player.invincible_timer > 0.0
            && (player.invincible_timer * 10.0) as i32 % 2 == 0
        {
            RED
        } else {
            WHITE
        };
        draw_texture_ex(
            &self.assets.player_tex,
            player.x,
            player.y,
            player_color,
            DrawTextureParams {
                dest_size: Some(vec2(player.w, player.h)),
                ..Default::default()
            },
        );

        // HUD
        let font_size = self.layout.font_size(30.0);
        draw_text_ex(
            &format!("分数: {}", game.score()),
            self.layout.ui(10.0),
            self.layout.ui(30.0),
            TextParams {
                font: &self.assets.font,
                font_size,
                color: YELLOW,
            },
        );
        draw_text_ex(
            &format!("生命: {}", player.hp),
            self.layout.ui(10.0),
            self.layout.ui(65.0),
            TextParams {
                font: &self.assets.font,
                font_size,
                color: RED,
            },
        );
        draw_text_ex(
            &format!("勋章: {}", game.medals()),
            self.layout.ui(10.0),
            self.layout.ui(100.0),
            TextParams {
                font: &self.assets.font,
                font_size,
                color: GOLD,
            },
        );
        draw_text_ex(
            &format!("武器: {}", game.weapon().current.name()),
            self.layout.ui(10.0),
            self.layout.ui(135.0),
            TextParams {
                font: &self.assets.font,
                font_size,
                color: SKYBLUE,
            },
        );
    }

    /// 绘制右上角的暂停按钮。
    pub fn draw_pause_button(&self) -> bool {
        let btn_size = PAUSE_BTN_SIZE;
        let x = screen_width() - self.layout.ui(btn_size + PAUSE_BTN_MARGIN);
        let y = self.layout.ui(PAUSE_BTN_MARGIN);

        self.button_with_style(
            x,
            y,
            btn_size,
            btn_size,
            "⏸",
            ButtonStyle {
                bg_color: Color::new(0.0, 0.0, 0.0, 0.5),
                bg_color_hover: Some(Color::new(0.0, 0.0, 0.0, 0.7)),
                border_color: None,
                text_color: WHITE,
                text_size: 30.0,
            },
        )
    }
}
