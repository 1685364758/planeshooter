//! UI 渲染模块
//! 存放所有与界面显示相关的绘制函数

use macroquad::prelude::*;

use crate::constants::*;
use crate::models::GameSettings;
use crate::utils::{is_mouse_in_rect, s, scale};

/// 绘制按钮
///
/// 在指定位置绘制一个交互式按钮
pub fn draw_button(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    text: &str,
    is_hovered: bool,
    font: &Font,
) {
    let color = if is_hovered {
        Color::new(0.3, 0.3, 0.3, 1.0)
    } else {
        Color::new(0.2, 0.2, 0.2, 1.0)
    };

    draw_rectangle(x, y, width, height, color);
    draw_rectangle_lines(x, y, width, height, s(2.0), WHITE);

    let text_size = (30.0 * scale()) as u16;
    let text_dim = measure_text(text, Some(font), text_size, 1.0);
    draw_text_ex(
        text,
        x + (width - text_dim.width) / 2.0,
        y + (height - text_size as f32) / 2.0 + text_size as f32 * 0.7,
        TextParams {
            font: Some(font),
            font_size: text_size,
            color: WHITE,
            ..Default::default()
        },
    );
}

/// 绘制背景
///
/// 实现背景的平铺滚动效果
pub fn draw_scrolling_background(bg_tex: &Texture2D, bg_scroll_y: f32) {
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

/// 绘制滑动条
/// 返回滑动条是否正在被操作
pub fn draw_slider(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    value: &mut f32,
    label: &str,
    font: &Font,
) -> bool {
    let label_size = (24.0 * scale()) as u16;
    draw_text_ex(
        label,
        x,
        y - s(10.0),
        TextParams {
            font: Some(font),
            font_size: label_size,
            color: WHITE,
            ..Default::default()
        },
    );

    // 背景槽
    draw_rectangle(x, y, width, height, GRAY);
    // 填充部分
    draw_rectangle(x, y, width * (*value), height, SKYBLUE);
    // 边框
    draw_rectangle_lines(x, y, width, height, s(2.0), WHITE);

    // 数值文本
    let val_text = format!("{:.0}%", *value * 100.0);
    draw_text_ex(
        &val_text,
        x + width + s(10.0),
        y + height * 0.8,
        TextParams {
            font: Some(font),
            font_size: (20.0 * scale()) as u16,
            color: WHITE,
            ..Default::default()
        },
    );

    let mut changed = false;
    if is_mouse_button_down(MouseButton::Left) {
        if is_mouse_in_rect(x, y, width, height) {
            let mouse_pos = mouse_position();
            *value = ((mouse_pos.0 - x) / width).clamp(0.0, 1.0);
            changed = true;
        }
    }
    changed
}

/// 绘制设置菜单界面
pub fn draw_settings_menu(
    settings: &mut GameSettings,
    font: &Font,
    bg_tex: &Texture2D,
    bg_scroll_y: f32,
) -> bool {
    draw_scrolling_background(bg_tex, bg_scroll_y);
    let menu_x = (screen_width() - s(SETTINGS_MENU_WIDTH)) / 2.0;
    let menu_y = (screen_height() - s(SETTINGS_MENU_HEIGHT)) / 2.0;

    draw_rectangle(
        menu_x,
        menu_y,
        s(SETTINGS_MENU_WIDTH),
        s(SETTINGS_MENU_HEIGHT),
        Color::new(0.0, 0.0, 0.0, 0.9),
    );
    draw_rectangle_lines(
        menu_x,
        menu_y,
        s(SETTINGS_MENU_WIDTH),
        s(SETTINGS_MENU_HEIGHT),
        s(3.0),
        GRAY,
    );

    let title = "游戏设置";
    let title_size = (40.0 * scale()) as u16;
    let title_dim = measure_text(title, Some(font), title_size, 1.0);
    draw_text_ex(
        title,
        menu_x + (s(SETTINGS_MENU_WIDTH) - title_dim.width) / 2.0,
        menu_y + s(50.0),
        TextParams {
            font: Some(font),
            font_size: title_size,
            color: WHITE,
            ..Default::default()
        },
    );

    let slider_x = menu_x + (s(SETTINGS_MENU_WIDTH) - s(SLIDER_WIDTH)) / 2.0 - s(20.0);
    let master_changed = draw_slider(
        slider_x,
        menu_y + s(120.0),
        s(SLIDER_WIDTH),
        s(SLIDER_HEIGHT),
        &mut settings.master_volume,
        "主音量",
        font,
    );

    let bgm_changed = draw_slider(
        slider_x,
        menu_y + s(190.0),
        s(SLIDER_WIDTH),
        s(SLIDER_HEIGHT),
        &mut settings.bgm_volume,
        "BGM音量",
        font,
    );

    let button_x = (screen_width() - s(MENU_BUTTON_WIDTH)) / 2.0;
    let back_y = menu_y + s(260.0);
    let back_hovered = is_mouse_in_rect(button_x, back_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        back_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "返回",
        back_hovered,
        font,
    );

    master_changed || bgm_changed
}

/// 绘制主菜单界面
pub fn draw_main_menu(font: &Font, bg_tex: &Texture2D, bg_scroll_y: f32) {
    draw_scrolling_background(bg_tex, bg_scroll_y);
    let title = "刘子铜飞机大战";
    let title_size = (60.0 * scale()) as u16;
    let title_dim = measure_text(title, Some(font), title_size, 1.0);
    draw_text_ex(
        title,
        (screen_width() - title_dim.width) / 2.0,
        screen_height() * 0.25,
        TextParams {
            font: Some(font),
            font_size: title_size,
            color: YELLOW,
            ..Default::default()
        },
    );

    let button_x = (screen_width() - s(MENU_BUTTON_WIDTH)) / 2.0;
    let start_y = screen_height() * 0.45;
    let settings_y = start_y + s(MENU_BUTTON_HEIGHT) + s(MENU_BUTTON_SPACING);
    let quit_y = settings_y + s(MENU_BUTTON_HEIGHT) + s(MENU_BUTTON_SPACING);

    // 开始游戏按钮
    let start_hovered = is_mouse_in_rect(button_x, start_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        start_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "开始游戏",
        start_hovered,
        font,
    );

    // 设置按钮
    let settings_hovered =
        is_mouse_in_rect(button_x, settings_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        settings_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "游戏设置",
        settings_hovered,
        font,
    );

    // 退出游戏按钮
    let quit_hovered = is_mouse_in_rect(button_x, quit_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        quit_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "退出游戏",
        quit_hovered,
        font,
    );
}

/// 绘制暂停菜单界面
pub fn draw_pause_menu(font: &Font, bg_tex: &Texture2D, bg_scroll_y: f32) {
    draw_scrolling_background(bg_tex, bg_scroll_y);
    let menu_x = (screen_width() - s(PAUSE_MENU_WIDTH)) / 2.0;
    let menu_y = (screen_height() - s(PAUSE_MENU_HEIGHT)) / 2.0;

    draw_rectangle(
        menu_x,
        menu_y,
        s(PAUSE_MENU_WIDTH),
        s(PAUSE_MENU_HEIGHT),
        Color::new(0.0, 0.0, 0.0, 0.8),
    );
    draw_rectangle_lines(
        menu_x,
        menu_y,
        s(PAUSE_MENU_WIDTH),
        s(PAUSE_MENU_HEIGHT),
        s(3.0),
        GRAY,
    );

    let pause_text = "暂停中";
    let text_size = (40.0 * scale()) as u16;
    let text_dim = measure_text(pause_text, Some(font), text_size, 1.0);
    draw_text_ex(
        pause_text,
        menu_x + (s(PAUSE_MENU_WIDTH) - text_dim.width) / 2.0,
        menu_y + s(40.0),
        TextParams {
            font: Some(font),
            font_size: text_size,
            color: WHITE,
            ..Default::default()
        },
    );

    let button_x = menu_x + (s(PAUSE_MENU_WIDTH) - s(MENU_BUTTON_WIDTH)) / 2.0;
    let continue_y = menu_y + s(80.0);
    let settings_y = continue_y + s(MENU_BUTTON_HEIGHT) + s(10.0);
    let menu_y_btn = settings_y + s(MENU_BUTTON_HEIGHT) + s(10.0);

    let continue_hovered =
        is_mouse_in_rect(button_x, continue_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        continue_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "继续游戏",
        continue_hovered,
        font,
    );

    let settings_hovered =
        is_mouse_in_rect(button_x, settings_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        settings_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "游戏设置",
        settings_hovered,
        font,
    );

    let menu_hovered =
        is_mouse_in_rect(button_x, menu_y_btn, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        menu_y_btn,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "返回主菜单",
        menu_hovered,
        font,
    );
}

/// 绘制游戏结束菜单
pub fn draw_game_over_menu(score: i32, font: &Font, bg_tex: &Texture2D, bg_scroll_y: f32) {
    draw_scrolling_background(bg_tex, bg_scroll_y);
    let menu_x = (screen_width() - s(PAUSE_MENU_WIDTH)) / 2.0;
    let menu_y = (screen_height() - s(PAUSE_MENU_HEIGHT)) / 2.0;

    draw_rectangle(
        menu_x,
        menu_y,
        s(PAUSE_MENU_WIDTH),
        s(PAUSE_MENU_HEIGHT),
        Color::new(0.0, 0.0, 0.0, 0.8),
    );
    draw_rectangle_lines(
        menu_x,
        menu_y,
        s(PAUSE_MENU_WIDTH),
        s(PAUSE_MENU_HEIGHT),
        s(3.0),
        GRAY,
    );

    let over_text = "游戏结束";
    let text_size = (40.0 * scale()) as u16;
    let text_dim = measure_text(over_text, Some(font), text_size, 1.0);
    draw_text_ex(
        over_text,
        menu_x + (s(PAUSE_MENU_WIDTH) - text_dim.width) / 2.0,
        menu_y + s(30.0),
        TextParams {
            font: Some(font),
            font_size: text_size,
            color: RED,
            ..Default::default()
        },
    );

    let score_text = format!("最终分数: {}", score);
    let score_size = (24.0 * scale()) as u16;
    let score_dim = measure_text(&score_text, Some(font), score_size, 1.0);
    draw_text_ex(
        &score_text,
        menu_x + (s(PAUSE_MENU_WIDTH) - score_dim.width) / 2.0,
        menu_y + s(75.0),
        TextParams {
            font: Some(font),
            font_size: score_size,
            color: YELLOW,
            ..Default::default()
        },
    );

    let button_x = menu_x + (s(PAUSE_MENU_WIDTH) - s(MENU_BUTTON_WIDTH)) / 2.0;
    let restart_y = menu_y + s(110.0);
    let menu_y_btn = menu_y + s(110.0) + s(MENU_BUTTON_HEIGHT) + s(10.0);

    let restart_hovered =
        is_mouse_in_rect(button_x, restart_y, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        restart_y,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "再来一场",
        restart_hovered,
        font,
    );

    let menu_hovered =
        is_mouse_in_rect(button_x, menu_y_btn, s(MENU_BUTTON_WIDTH), s(MENU_BUTTON_HEIGHT));
    draw_button(
        button_x,
        menu_y_btn,
        s(MENU_BUTTON_WIDTH),
        s(MENU_BUTTON_HEIGHT),
        "返回主菜单",
        menu_hovered,
        font,
    );
}

/// 绘制右上角暂停按钮
pub fn draw_pause_button(font: &Font) {
    let pause_btn_x = screen_width() - s(PAUSE_BTN_SIZE) - s(PAUSE_BTN_MARGIN);
    let pause_btn_y = s(PAUSE_BTN_MARGIN);
    draw_rectangle(
        pause_btn_x,
        pause_btn_y,
        s(PAUSE_BTN_SIZE),
        s(PAUSE_BTN_SIZE),
        Color::new(0.0, 0.0, 0.0, 0.5),
    );
    let pause_text = "⏸";
    let pause_font_size = (30.0 * scale()) as u16;
    let pause_dim = measure_text(pause_text, Some(font), pause_font_size, 1.0);
    draw_text_ex(
        pause_text,
        pause_btn_x + (s(PAUSE_BTN_SIZE) - pause_dim.width) / 2.0,
        pause_btn_y + (s(PAUSE_BTN_SIZE) - pause_font_size as f32) / 2.0 + pause_font_size as f32 * 0.7,
        TextParams {
            font: Some(font),
            font_size: pause_font_size,
            color: WHITE,
            ..Default::default()
        },
    );
}

/// 绘制敌人血条
pub fn draw_enemy_health_bar(
    enemy_x: f32,
    enemy_y: f32,
    enemy_w: f32,
    current_hp: i32,
    max_hp: i32,
) {
    if current_hp < max_hp {
        let bar_width = enemy_w;
        let bar_height = s(5.0);
        let bar_x = enemy_x;
        let bar_y = enemy_y - s(8.0);

        draw_rectangle(bar_x, bar_y, bar_width, bar_height, RED);
        let health_width = bar_width * (current_hp as f32 / max_hp as f32);
        draw_rectangle(bar_x, bar_y, health_width, bar_height, GREEN);
        draw_rectangle_lines(bar_x, bar_y, bar_width, bar_height, s(1.0), WHITE);
    }
}
