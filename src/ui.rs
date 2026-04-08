//! UI 渲染模块
//! 存放所有与界面显示相关的绘制函数
//! 通过 Ui 上下文自动处理缩放，调用方只需传入设计空间尺寸

use macroquad::prelude::*;

use crate::constants::*;
use crate::models::GameSettings;
use crate::utils::{is_mouse_in_rect, Scale};

/// UI 绘制上下文，封装缩放和字体
///
/// 所有绘制方法接受设计空间（未缩放）的尺寸参数，内部自动应用缩放。
/// 调用方无需手动调用缩放函数。
pub struct Ui<'a> {
    sc: &'a Scale,
    font: &'a Font,
}

impl<'a> Ui<'a> {
    pub fn new(sc: &'a Scale, font: &'a Font) -> Self {
        Self { sc, font }
    }

    /// 绘制按钮（接受设计空间尺寸，内部自动缩放）
    pub fn draw_button(
        &self,
        x: f32,
        y: f32,
        design_w: f32,
        design_h: f32,
        text: &str,
        is_hovered: bool,
    ) {
        let w = self.sc.s(design_w);
        let h = self.sc.s(design_h);
        let color = if is_hovered {
            Color::new(0.3, 0.3, 0.3, 1.0)
        } else {
            Color::new(0.2, 0.2, 0.2, 1.0)
        };

        draw_rectangle(x, y, w, h, color);
        draw_rectangle_lines(x, y, w, h, self.sc.s(2.0), WHITE);

        let text_size = self.sc.font_size(30.0);
        let text_dim = measure_text(text, Some(self.font), text_size, 1.0);
        draw_text_ex(
            text,
            x + (w - text_dim.width) / 2.0,
            y + (h - text_size as f32) / 2.0 + text_size as f32 * 0.7,
            TextParams {
                font: Some(self.font),
                font_size: text_size,
                color: WHITE,
                ..Default::default()
            },
        );
    }

    /// 绘制背景平铺滚动
    pub fn draw_scrolling_background(&self, bg_tex: &Texture2D, bg_scroll_y: f32) {
        let bg_w = bg_tex.width();
        let bg_h = bg_tex.height();

        let mut y = bg_scroll_y - bg_h;
        while y < screen_height() {
            let mut x = 0.0;
            while x < screen_width() {
                draw_texture(bg_tex, x, y, WHITE);
                x += bg_w;
            }
            y += bg_h;
        }
    }

    /// 绘制滑动条（接受设计空间尺寸，内部自动缩放）
    ///
    /// `value` 范围为 `[min, max]`，返回值是否被修改
    pub fn draw_slider(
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
        let w = self.sc.s(design_w);
        let h = self.sc.s(design_h);

        let label_size = self.sc.font_size(24.0);
        draw_text_ex(
            label,
            x,
            y - self.sc.s(10.0),
            TextParams {
                font: Some(self.font),
                font_size: label_size,
                color: WHITE,
                ..Default::default()
            },
        );

        // 背景槽
        draw_rectangle(x, y, w, h, GRAY);
        // 填充部分
        let fill_ratio = if (max - min).abs() > f32::EPSILON {
            (*value - min) / (max - min)
        } else {
            0.0
        };
        draw_rectangle(x, y, w * fill_ratio, h, SKYBLUE);
        // 边框
        draw_rectangle_lines(x, y, w, h, self.sc.s(2.0), WHITE);

        // 数值文本
        let val_text = format!("{:.0}%", *value * 100.0);
        let val_size = self.sc.font_size(20.0);
        draw_text_ex(
            &val_text,
            x + w + self.sc.s(10.0),
            y + h * 0.8,
            TextParams {
                font: Some(self.font),
                font_size: val_size,
                color: WHITE,
                ..Default::default()
            },
        );

        let mut changed = false;
        if is_mouse_button_down(MouseButton::Left) {
            if is_mouse_in_rect(x, y, w, h) {
                let mouse_pos = mouse_position();
                let ratio = ((mouse_pos.0 - x) / w).clamp(0.0, 1.0);
                let new_value = min + ratio * (max - min);
                if (new_value - *value).abs() > f32::EPSILON {
                    *value = new_value;
                    changed = true;
                }
            }
        }
        changed
    }

    /// 绘制设置菜单界面
    pub fn draw_settings_menu(
        &self,
        settings: &mut GameSettings,
        bg_tex: &Texture2D,
        bg_scroll_y: f32,
    ) -> bool {
        self.draw_scrolling_background(bg_tex, bg_scroll_y);
        let menu_x = (screen_width() - self.sc.s(SETTINGS_MENU_WIDTH)) / 2.0;
        let menu_y = (screen_height() - self.sc.s(SETTINGS_MENU_HEIGHT)) / 2.0;

        draw_rectangle(
            menu_x,
            menu_y,
            self.sc.s(SETTINGS_MENU_WIDTH),
            self.sc.s(SETTINGS_MENU_HEIGHT),
            Color::new(0.0, 0.0, 0.0, 0.9),
        );
        draw_rectangle_lines(
            menu_x,
            menu_y,
            self.sc.s(SETTINGS_MENU_WIDTH),
            self.sc.s(SETTINGS_MENU_HEIGHT),
            self.sc.s(3.0),
            GRAY,
        );

        let title = "游戏设置";
        let title_size = self.sc.font_size(40.0);
        let title_dim = measure_text(title, Some(self.font), title_size, 1.0);
        draw_text_ex(
            title,
            menu_x + (self.sc.s(SETTINGS_MENU_WIDTH) - title_dim.width) / 2.0,
            menu_y + self.sc.s(50.0),
            TextParams {
                font: Some(self.font),
                font_size: title_size,
                color: WHITE,
                ..Default::default()
            },
        );

        let slider_x = menu_x + (self.sc.s(SETTINGS_MENU_WIDTH) - self.sc.s(SLIDER_WIDTH)) / 2.0
            - self.sc.s(20.0);

        let master_changed = self.draw_slider(
            slider_x,
            menu_y + self.sc.s(120.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.master_volume,
            0.0,
            1.0,
            "主音量",
        );

        let bgm_changed = self.draw_slider(
            slider_x,
            menu_y + self.sc.s(190.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.bgm_volume,
            0.0,
            1.0,
            "BGM音量",
        );

        let scale_changed = self.draw_slider(
            slider_x,
            menu_y + self.sc.s(260.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.ui_scale,
            UI_SCALE_MIN,
            UI_SCALE_MAX,
            "界面缩放",
        );

        let button_x = (screen_width() - self.sc.s(MENU_BUTTON_WIDTH)) / 2.0;
        let back_y = menu_y + self.sc.s(330.0);
        let back_hovered = is_mouse_in_rect(
            button_x,
            back_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            back_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
            back_hovered,
        );

        master_changed || bgm_changed || scale_changed
    }

    /// 绘制主菜单界面
    pub fn draw_main_menu(&self, bg_tex: &Texture2D, bg_scroll_y: f32) {
        self.draw_scrolling_background(bg_tex, bg_scroll_y);
        let title = "刘子铜飞机大战";
        let title_size = self.sc.font_size(60.0);
        let title_dim = measure_text(title, Some(self.font), title_size, 1.0);
        draw_text_ex(
            title,
            (screen_width() - title_dim.width) / 2.0,
            screen_height() * 0.25,
            TextParams {
                font: Some(self.font),
                font_size: title_size,
                color: YELLOW,
                ..Default::default()
            },
        );

        let button_x = (screen_width() - self.sc.s(MENU_BUTTON_WIDTH)) / 2.0;
        let start_y = screen_height() * 0.45;
        let settings_y = start_y + self.sc.s(MENU_BUTTON_HEIGHT) + self.sc.s(MENU_BUTTON_SPACING);
        let quit_y = settings_y + self.sc.s(MENU_BUTTON_HEIGHT) + self.sc.s(MENU_BUTTON_SPACING);

        // 开始游戏按钮
        let start_hovered = is_mouse_in_rect(
            button_x,
            start_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            start_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "开始游戏",
            start_hovered,
        );

        // 设置按钮
        let settings_hovered = is_mouse_in_rect(
            button_x,
            settings_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            settings_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "游戏设置",
            settings_hovered,
        );

        // 退出游戏按钮
        let quit_hovered = is_mouse_in_rect(
            button_x,
            quit_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            quit_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "退出游戏",
            quit_hovered,
        );
    }

    /// 绘制暂停菜单界面
    pub fn draw_pause_menu(&self, bg_tex: &Texture2D, bg_scroll_y: f32) {
        self.draw_scrolling_background(bg_tex, bg_scroll_y);
        let menu_x = (screen_width() - self.sc.s(PAUSE_MENU_WIDTH)) / 2.0;
        let menu_y = (screen_height() - self.sc.s(PAUSE_MENU_HEIGHT)) / 2.0;

        draw_rectangle(
            menu_x,
            menu_y,
            self.sc.s(PAUSE_MENU_WIDTH),
            self.sc.s(PAUSE_MENU_HEIGHT),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );
        draw_rectangle_lines(
            menu_x,
            menu_y,
            self.sc.s(PAUSE_MENU_WIDTH),
            self.sc.s(PAUSE_MENU_HEIGHT),
            self.sc.s(3.0),
            GRAY,
        );

        let pause_text = "暂停中";
        let text_size = self.sc.font_size(40.0);
        let text_dim = measure_text(pause_text, Some(self.font), text_size, 1.0);
        draw_text_ex(
            pause_text,
            menu_x + (self.sc.s(PAUSE_MENU_WIDTH) - text_dim.width) / 2.0,
            menu_y + self.sc.s(40.0),
            TextParams {
                font: Some(self.font),
                font_size: text_size,
                color: WHITE,
                ..Default::default()
            },
        );

        let button_x = menu_x + (self.sc.s(PAUSE_MENU_WIDTH) - self.sc.s(MENU_BUTTON_WIDTH)) / 2.0;
        let continue_y = menu_y + self.sc.s(80.0);
        let settings_y = continue_y + self.sc.s(MENU_BUTTON_HEIGHT) + self.sc.s(10.0);
        let menu_y_btn = settings_y + self.sc.s(MENU_BUTTON_HEIGHT) + self.sc.s(10.0);

        let continue_hovered = is_mouse_in_rect(
            button_x,
            continue_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            continue_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "继续游戏",
            continue_hovered,
        );

        let settings_hovered = is_mouse_in_rect(
            button_x,
            settings_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            settings_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "游戏设置",
            settings_hovered,
        );

        let menu_hovered = is_mouse_in_rect(
            button_x,
            menu_y_btn,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            menu_y_btn,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
            menu_hovered,
        );
    }

    /// 绘制游戏结束菜单
    pub fn draw_game_over_menu(&self, score: i32, bg_tex: &Texture2D, bg_scroll_y: f32) {
        self.draw_scrolling_background(bg_tex, bg_scroll_y);
        let menu_x = (screen_width() - self.sc.s(PAUSE_MENU_WIDTH)) / 2.0;
        let menu_y = (screen_height() - self.sc.s(PAUSE_MENU_HEIGHT)) / 2.0;

        draw_rectangle(
            menu_x,
            menu_y,
            self.sc.s(PAUSE_MENU_WIDTH),
            self.sc.s(PAUSE_MENU_HEIGHT),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );
        draw_rectangle_lines(
            menu_x,
            menu_y,
            self.sc.s(PAUSE_MENU_WIDTH),
            self.sc.s(PAUSE_MENU_HEIGHT),
            self.sc.s(3.0),
            GRAY,
        );

        let over_text = "游戏结束";
        let text_size = self.sc.font_size(40.0);
        let text_dim = measure_text(over_text, Some(self.font), text_size, 1.0);
        draw_text_ex(
            over_text,
            menu_x + (self.sc.s(PAUSE_MENU_WIDTH) - text_dim.width) / 2.0,
            menu_y + self.sc.s(30.0),
            TextParams {
                font: Some(self.font),
                font_size: text_size,
                color: RED,
                ..Default::default()
            },
        );

        let score_text = format!("最终分数: {}", score);
        let score_size = self.sc.font_size(24.0);
        let score_dim = measure_text(&score_text, Some(self.font), score_size, 1.0);
        draw_text_ex(
            &score_text,
            menu_x + (self.sc.s(PAUSE_MENU_WIDTH) - score_dim.width) / 2.0,
            menu_y + self.sc.s(75.0),
            TextParams {
                font: Some(self.font),
                font_size: score_size,
                color: YELLOW,
                ..Default::default()
            },
        );

        let button_x = menu_x + (self.sc.s(PAUSE_MENU_WIDTH) - self.sc.s(MENU_BUTTON_WIDTH)) / 2.0;
        let restart_y = menu_y + self.sc.s(110.0);
        let menu_y_btn = restart_y + self.sc.s(MENU_BUTTON_HEIGHT) + self.sc.s(10.0);

        let restart_hovered = is_mouse_in_rect(
            button_x,
            restart_y,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            restart_y,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "再来一场",
            restart_hovered,
        );

        let menu_hovered = is_mouse_in_rect(
            button_x,
            menu_y_btn,
            self.sc.s(MENU_BUTTON_WIDTH),
            self.sc.s(MENU_BUTTON_HEIGHT),
        );
        self.draw_button(
            button_x,
            menu_y_btn,
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
            menu_hovered,
        );
    }

    /// 绘制右上角暂停按钮
    pub fn draw_pause_button(&self) {
        let pause_btn_x = screen_width() - self.sc.s(PAUSE_BTN_SIZE) - self.sc.s(PAUSE_BTN_MARGIN);
        let pause_btn_y = self.sc.s(PAUSE_BTN_MARGIN);
        draw_rectangle(
            pause_btn_x,
            pause_btn_y,
            self.sc.s(PAUSE_BTN_SIZE),
            self.sc.s(PAUSE_BTN_SIZE),
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        let pause_text = "⏸";
        let pause_font_size = self.sc.font_size(30.0);
        let pause_dim = measure_text(pause_text, Some(self.font), pause_font_size, 1.0);
        draw_text_ex(
            pause_text,
            pause_btn_x + (self.sc.s(PAUSE_BTN_SIZE) - pause_dim.width) / 2.0,
            pause_btn_y
                + (self.sc.s(PAUSE_BTN_SIZE) - pause_font_size as f32) / 2.0
                + pause_font_size as f32 * 0.7,
            TextParams {
                font: Some(self.font),
                font_size: pause_font_size,
                color: WHITE,
                ..Default::default()
            },
        );
    }

    /// 绘制敌人血条
    pub fn draw_enemy_health_bar(
        &self,
        enemy_x: f32,
        enemy_y: f32,
        enemy_w: f32,
        current_hp: i32,
        max_hp: i32,
    ) {
        if current_hp < max_hp {
            let bar_width = enemy_w;
            let bar_height = self.sc.s(5.0);
            let bar_x = enemy_x;
            let bar_y = enemy_y - self.sc.s(8.0);

            draw_rectangle(bar_x, bar_y, bar_width, bar_height, RED);
            let health_width = bar_width * (current_hp as f32 / max_hp as f32);
            draw_rectangle(bar_x, bar_y, health_width, bar_height, GREEN);
            draw_rectangle_lines(bar_x, bar_y, bar_width, bar_height, self.sc.s(1.0), WHITE);
        }
    }
}
