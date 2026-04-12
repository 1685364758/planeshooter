//! UI 渲染模块
//! 存放所有与界面显示相关的绘制函数

use macroquad::prelude::*;

use crate::constants::*;
use crate::models::{Assets, Game, GameSettings};
use crate::utils::{is_mouse_in_rect, Scale};

/// UI 操作枚举，用于将点击事件传回主循环
pub enum UiAction {
    None,
    StartGame,
    OpenSettings,
    Quit,
    Back,
    Continue,
    ToMainMenu,
}

pub struct Ui<'a> {
    sc: &'a Scale,
    assets: &'a Assets,
}

impl<'a> Ui<'a> {
    pub fn new(sc: &'a Scale, assets: &'a Assets) -> Self {
        Self { sc, assets }
    }

    /// 基础按钮：处理绘制并返回是否被点击
    pub fn button(&self, x: f32, y: f32, design_w: f32, design_h: f32, text: &str) -> bool {
        let w = self.sc.us(design_w);
        let h = self.sc.us(design_h);
        let hovered = is_mouse_in_rect(x, y, w, h);

        let color = if hovered {
            Color::new(0.3, 0.3, 0.3, 1.0)
        } else {
            Color::new(0.2, 0.2, 0.2, 1.0)
        };

        draw_rectangle(x, y, w, h, color);
        draw_rectangle_lines(x, y, w, h, self.sc.us(2.0), WHITE);

        let font_size = self.sc.font_size(30.0);
        let text_dim = measure_text(text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            text,
            x + (w - text_dim.width) / 2.0,
            y + (h - font_size as f32) / 2.0 + font_size as f32 * 0.7,
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: WHITE,
                ..Default::default()
            },
        );

        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    /// 绘制滑动条并处理逻辑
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
        let w = self.sc.us(design_w);
        let h = self.sc.us(design_h);

        let label_size = self.sc.font_size(24.0);
        draw_text_ex(
            label,
            x,
            y - self.sc.us(10.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size: label_size,
                color: WHITE,
                ..Default::default()
            },
        );

        draw_rectangle(x, y, w, h, GRAY);
        let fill_ratio = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        draw_rectangle(x, y, w * fill_ratio, h, SKYBLUE);
        draw_rectangle_lines(x, y, w, h, self.sc.us(2.0), WHITE);

        let val_text = format!("{:.0}%", *value * 100.0);
        draw_text_ex(
            &val_text,
            x + w + self.sc.us(10.0),
            y + h * 0.8,
            TextParams {
                font: Some(&self.assets.font),
                font_size: self.sc.font_size(20.0),
                color: WHITE,
                ..Default::default()
            },
        );

        if is_mouse_button_down(MouseButton::Left) && is_mouse_in_rect(x, y, w, h) {
            let (mx, _) = mouse_position();
            let new_val = min + ((mx - x) / w).clamp(0.0, 1.0) * (max - min);
            if (new_val - *value).abs() > 0.001 {
                *value = new_val;
                return true;
            }
        }
        false
    }

    /// 绘制滚动背景
    pub fn draw_background(&self, bg_scroll_y: f32) {
        let bg_w = self.assets.bg_tex.width();
        let bg_h = self.assets.bg_tex.height();

        // 动态计算第一个瓦片的渲染位置，确保其始终在屏幕上方外一点点
        let mut y = (bg_scroll_y % bg_h) - bg_h;

        while y < screen_height() {
            let mut x = 0.0;
            while x < screen_width() {
                draw_texture(&self.assets.bg_tex, x, y, WHITE);
                x += bg_w;
            }
            y += bg_h;
        }
    }

    /// 绘制游戏运行中的实体
    pub fn draw_game_scene(&self, game: &Game) {
        self.draw_background(game.bg_scroll_y);

        // 绘制敌人
        for enemy in game.enemies.iter().filter(|e| e.active) {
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
                let bar_y = enemy.y - self.sc.gs(8.0);
                draw_rectangle(enemy.x, bar_y, enemy.w, self.sc.gs(5.0), RED);
                draw_rectangle(
                    enemy.x,
                    bar_y,
                    enemy.w * (enemy.hp as f32 / enemy.max_hp as f32),
                    self.sc.gs(5.0),
                    GREEN,
                );
            }
        }

        // 绘制子弹
        for bullet in game.bullets.iter().filter(|b| b.active) {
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

        // 绘制玩家
        let player_color = if game.player.invincible_timer > 0.0
            && (game.player.invincible_timer * 10.0) as i32 % 2 == 0
        {
            RED
        } else {
            WHITE
        };
        draw_texture_ex(
            &self.assets.player_tex,
            game.player.x,
            game.player.y,
            player_color,
            DrawTextureParams {
                dest_size: Some(vec2(game.player.w, game.player.h)),
                ..Default::default()
            },
        );

        // HUD
        let font_size = self.sc.font_size(30.0);
        draw_text_ex(
            &format!("分数: {}", game.score),
            self.sc.us(10.0),
            self.sc.us(30.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: YELLOW,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("生命: {}", game.player.hp),
            self.sc.us(10.0),
            self.sc.us(65.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: RED,
                ..Default::default()
            },
        );
    }

    pub fn draw_main_menu(&self, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y);
        let title = "刘子铜飞机大战";
        let title_size = self.sc.font_size(60.0);
        let title_dim = measure_text(title, Some(&self.assets.font), title_size, 1.0);
        draw_text_ex(
            title,
            (screen_width() - title_dim.width) / 2.0,
            screen_height() * 0.25,
            TextParams {
                font: Some(&self.assets.font),
                font_size: title_size,
                color: YELLOW,
                ..Default::default()
            },
        );

        let btn_w = MENU_BUTTON_WIDTH;
        let btn_h = MENU_BUTTON_HEIGHT;
        let x = (screen_width() - self.sc.us(btn_w)) / 2.0;
        let start_y = screen_height() * 0.45;

        if self.button(x, start_y, btn_w, btn_h, "开始游戏") {
            return UiAction::StartGame;
        }

        let settings_y = start_y + self.sc.us(btn_h + MENU_BUTTON_SPACING);
        if self.button(x, settings_y, btn_w, btn_h, "游戏设置") {
            return UiAction::OpenSettings;
        }

        let quit_y = settings_y + self.sc.us(btn_h + MENU_BUTTON_SPACING);
        if self.button(x, quit_y, btn_w, btn_h, "退出游戏") {
            return UiAction::Quit;
        }

        UiAction::None
    }

    pub fn draw_settings(&self, settings: &mut GameSettings, bg_scroll_y: f32) -> (UiAction, bool) {
        self.draw_background(bg_scroll_y);
        let menu_w = SETTINGS_MENU_WIDTH;
        let menu_h = SETTINGS_MENU_HEIGHT;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.9),
        );

        let mut changed = false;
        let slider_x = x + self.sc.us(20.0);
        changed |= self.slider(
            slider_x,
            y + self.sc.us(100.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.master_volume,
            0.0,
            1.0,
            "主音量",
        );
        changed |= self.slider(
            slider_x,
            y + self.sc.us(170.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.bgm_volume,
            0.0,
            1.0,
            "BGM音量",
        );
        changed |= self.slider(
            slider_x,
            y + self.sc.us(240.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.ui_scale,
            UI_SCALE_MIN,
            UI_SCALE_MAX,
            "界面缩放",
        );

        let mut action = UiAction::None;
        if self.button(
            x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0,
            y + self.sc.us(310.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        (action, changed)
    }

    pub fn draw_pause_menu(&self, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y);
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        let menu_w = PAUSE_MENU_WIDTH;
        let menu_h = PAUSE_MENU_HEIGHT;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );

        let btn_x = x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0;
        if self.button(
            btn_x,
            y + self.sc.us(60.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "继续游戏",
        ) {
            return UiAction::Continue;
        }
        if self.button(
            btn_x,
            y + self.sc.us(120.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "游戏设置",
        ) {
            return UiAction::OpenSettings;
        }
        if self.button(
            btn_x,
            y + self.sc.us(180.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
        ) {
            return UiAction::ToMainMenu;
        }

        UiAction::None
    }

    pub fn draw_game_over(&self, score: i32, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y);
        let menu_w = PAUSE_MENU_WIDTH;
        let menu_h = PAUSE_MENU_HEIGHT;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );

        let over_text = "游戏结束";
        let font_size = self.sc.font_size(40.0);
        let dim = measure_text(over_text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            over_text,
            x + (self.sc.us(menu_w) - dim.width) / 2.0,
            y + self.sc.us(40.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: RED,
                ..Default::default()
            },
        );

        let score_text = format!("最终分数: {}", score);
        let s_dim = measure_text(
            &score_text,
            Some(&self.assets.font),
            self.sc.font_size(24.0),
            1.0,
        );
        draw_text_ex(
            &score_text,
            x + (self.sc.us(menu_w) - s_dim.width) / 2.0,
            y + self.sc.us(80.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size: self.sc.font_size(24.0),
                color: YELLOW,
                ..Default::default()
            },
        );

        let btn_x = x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0;
        if self.button(
            btn_x,
            y + self.sc.us(120.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "再来一场",
        ) {
            return UiAction::StartGame;
        }
        if self.button(
            btn_x,
            y + self.sc.us(180.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
        ) {
            return UiAction::ToMainMenu;
        }

        UiAction::None
    }

    pub fn draw_pause_button(&self) -> bool {
        let btn_size = PAUSE_BTN_SIZE;
        let x = screen_width() - self.sc.us(btn_size + PAUSE_BTN_MARGIN);
        let y = self.sc.us(PAUSE_BTN_MARGIN);

        let hovered = is_mouse_in_rect(x, y, self.sc.us(btn_size), self.sc.us(btn_size));
        draw_rectangle(
            x,
            y,
            self.sc.us(btn_size),
            self.sc.us(btn_size),
            Color::new(0.0, 0.0, 0.0, 0.5),
        );

        let text = "⏸";
        let font_size = self.sc.font_size(30.0);
        let dim = measure_text(text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            text,
            x + (self.sc.us(btn_size) - dim.width) / 2.0,
            y + (self.sc.us(btn_size) - font_size as f32) / 2.0 + font_size as f32 * 0.7,
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: WHITE,
                ..Default::default()
            },
        );

        hovered && is_mouse_button_pressed(MouseButton::Left)
    }
}
