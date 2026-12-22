//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::prelude::*;

mod app;
mod constants;
mod game;
mod runtime;
mod ui;
mod utils;

use app::App;
use runtime::{
    capture_frame_input, draw_text_ex, get_recommended_ui_scale, measure_text, Assets,
    LayoutContext, TextParams, UiFont,
};

/// 绘制启动界面的一帧
fn draw_splash_frame(font: &UiFont) {
    let game_title = "The Shitty Plane Shooter Game";
    let author_text = "Heob8r Present";

    clear_background(BLACK);

    let sw = screen_width();
    let sh = screen_height();

    // 绘制游戏标题
    let title_font_size = 70.0;
    let title_w = measure_text(game_title, font, title_font_size as u16);
    let title_x = (sw - title_w) / 2.0;
    let title_y = sh * 0.4;
    draw_text_ex(
        game_title,
        title_x,
        title_y,
        TextParams {
            font,
            font_size: title_font_size as u16,
            color: YELLOW,
        },
    );

    // 绘制作者名
    let author_font_size = 60.0;
    let author_w = measure_text(author_text, font, author_font_size as u16);
    let author_x = (sw - author_w) / 2.0;
    let author_y = title_y + title_font_size + 60.0;
    draw_text_ex(
        author_text,
        author_x,
        author_y,
        TextParams {
            font,
            font_size: author_font_size as u16,
            color: GREEN,
        },
    );

    // 绘制加载提示
    let loading_text = "Loading...";
    let loading_font_size = 50.0;
    let loading_w = measure_text(loading_text, font, loading_font_size as u16);
    let loading_x = (sw - loading_w) / 2.0;
    let loading_y = sh * 0.8;
    draw_text_ex(
        loading_text,
        loading_x,
        loading_y,
        TextParams {
            font,
            font_size: loading_font_size as u16,
            color: RED,
        },
    );
}

/// 窗口配置函数，定义游戏窗口的初始属性
fn window_conf() -> Conf {
    Conf {
        window_title: "刘子铜飞机大战".to_owned(),
        window_width: 600,
        window_height: 900,
        // icon: ,
        fullscreen: false,
        window_resizable: false,
        ..Default::default()
    }
}

/// 游戏主入口函数，负责资源加载、初始化及主循环管理
#[macroquad::main(window_conf)]
async fn main() {
    #[cfg(not(any(target_os = "android")))]
    macroquad::file::set_pc_assets_folder("assets");

    // 默认种子固定，不设置的话每次启动的刷怪序列都相同
    rand::srand(macroquad::miniquad::date::now() as u64);

    // --- 启动界面与资源加载 ---
    let font = UiFont::new();
    let start_time = get_time();
    let assets = Assets::load_with_progress(font.clone(), || draw_splash_frame(&font)).await;
    while get_time() - start_time < 1.0 {
        draw_splash_frame(&font);
        next_frame().await;
    }

    let initial_ui_scale = get_recommended_ui_scale();
    let mut layout = LayoutContext::new(initial_ui_scale);
    let mut app = App::new(&layout, initial_ui_scale);
    app.start_audio(&assets);

    // --- 主循环 ---
    loop {
        let dt = get_frame_time(); // 获取当前帧时间间隔
        let frame_input = capture_frame_input();
        layout = LayoutContext::new(app.settings.ui_scale);
        app.update(dt, &layout, &frame_input);

        clear_background(BLACK);
        app.draw(&layout, &assets, &frame_input);

        next_frame().await
    }
}
