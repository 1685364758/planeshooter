//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

mod app;
mod constants;
mod game;
mod runtime;
mod ui;
mod utils;

use app::App;
use constants::{CANVAS, WINDOW_HEIGHT, WINDOW_WIDTH};
use runtime::{
    capture_frame_input, draw_text_ex, measure_text, Assets, FullscreenToggle, TextParams, UiFont,
    Viewport,
};

/// 绘制启动界面的一帧
fn draw_splash_frame(font: &UiFont) {
    Viewport::current().begin_draw();
    for (text, y, font_size, color) in [
        ("The Shitty Plane Shooter Game", 0.4, 38.0, YELLOW),
        ("Heob8r Present", 0.47, 36.0, GREEN),
        ("Loading...", 0.8, 32.0, RED),
    ] {
        let x = (CANVAS.w - measure_text(text, font, font_size)) / 2.0;
        draw_text_ex(
            text,
            x,
            CANVAS.h * y,
            TextParams {
                font,
                font_size,
                color,
            },
        );
    }
}

/// Linux 窗口后端，其他平台会忽略。
///
/// 默认使用 X11（Wayland 桌面上经由 XWayland），因为引擎的原生 Wayland 实现
/// 在 GNOME 这类不提供标题栏的桌面上可能卡死在启动阶段。
/// 设置环境变量 `PLANESHOOTER_WAYLAND=1` 可改用原生 Wayland。
fn linux_backend() -> LinuxBackend {
    if std::env::var_os("PLANESHOOTER_WAYLAND").is_some_and(|value| value == "1") {
        LinuxBackend::WaylandWithX11Fallback
    } else {
        LinuxBackend::X11Only
    }
}

/// 窗口配置函数，定义游戏窗口的初始属性
fn window_conf() -> Conf {
    Conf {
        window_title: "刘子铜飞机大战".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        // icon: ,
        fullscreen: false,
        window_resizable: true,
        // 按物理像素渲染，避免系统缩放把画面拉糊
        high_dpi: true,
        platform: Platform {
            linux_backend: linux_backend(),
            ..Default::default()
        },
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

    let mut app = App::new();
    let mut fullscreen = FullscreenToggle::default();
    app.start_audio(&assets);

    // --- 主循环 ---
    loop {
        let dt = get_frame_time(); // 获取当前帧时间间隔
        let frame_input = capture_frame_input();
        if frame_input.fullscreen_pressed {
            fullscreen.toggle();
        }
        app.update(dt, &frame_input);

        Viewport::current().begin_draw();
        app.draw(&assets, &frame_input);

        next_frame().await
    }
}
