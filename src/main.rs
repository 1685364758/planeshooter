//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::audio::{load_sound, play_sound, PlaySoundParams};
use macroquad::prelude::*;

mod constants;
mod models;
mod ui;
mod utils;

use models::*;
use ui::{ScrollViewState, Ui, UiAction};
use utils::*;

/// 绘制启动界面的一帧
fn draw_splash_frame() {
    let game_title = "The Shitty Plane Shooter Game";
    let author_text = "Heob8r Present";

    clear_background(BLACK);

    let sw = screen_width();
    let sh = screen_height();

    // 绘制游戏标题
    let title_font_size = 70.0;
    let title_dim = measure_text(game_title, None, title_font_size as u16, 1.0);
    let title_x = (sw - title_dim.width) / 2.0;
    let title_y = sh * 0.4;
    draw_text_ex(
        game_title,
        title_x,
        title_y,
        TextParams {
            font_size: title_font_size as u16,
            color: YELLOW,
            ..Default::default()
        },
    );

    // 绘制作者名
    let author_font_size = 60.0;
    let author_dim = measure_text(author_text, None, author_font_size as u16, 1.0);
    let author_x = (sw - author_dim.width) / 2.0;
    let author_y = title_y + title_font_size + 60.0;
    draw_text_ex(
        author_text,
        author_x,
        author_y,
        TextParams {
            font_size: author_font_size as u16,
            color: GREEN,
            ..Default::default()
        },
    );

    // 绘制加载提示
    let loading_text = "Loading...";
    let loading_font_size = 50.0;
    let loading_dim = measure_text(loading_text, None, loading_font_size as u16, 1.0);
    let loading_x = (sw - loading_dim.width) / 2.0;
    let loading_y = sh * 0.8;
    draw_text_ex(
        loading_text,
        loading_x,
        loading_y,
        TextParams {
            font_size: loading_font_size as u16,
            color: RED,
            ..Default::default()
        },
    );
}

/// 提交一帧启动界面
async fn present_splash_frame() {
    draw_splash_frame();
    next_frame().await;
}

/// 加载游戏资源
async fn load_assets() -> Assets {
    present_splash_frame().await;
    let bg_tex = load_texture("background_2.png").await.unwrap();

    present_splash_frame().await;
    let player_tex = load_texture("player.png").await.unwrap();

    present_splash_frame().await;
    let bullet_tex = load_texture("player_bullet.png").await.unwrap();

    present_splash_frame().await;
    let minion_tex = load_texture("enemy_1.png").await.unwrap();

    present_splash_frame().await;
    let elite_tex = load_texture("enemy_1.png").await.unwrap();

    present_splash_frame().await;
    let bgm = load_sound("bgm.ogg").await.unwrap();

    present_splash_frame().await;
    let font = load_ttf_font("font_ui.otf").await.unwrap();

    let mut enemy_textures = std::collections::HashMap::new();
    enemy_textures.insert(EnemyType::Minion, minion_tex);
    enemy_textures.insert(EnemyType::Elite, elite_tex);

    Assets {
        bg_tex,
        player_tex,
        bullet_tex,
        enemy_textures,
        bgm,
        font,
    }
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

    // --- 启动界面与资源加载 ---
    let start_time = get_time();
    let assets = load_assets().await;
    while get_time() - start_time < 1.0 {
        present_splash_frame().await;
    }

    let initial_ui_scale = get_recommended_ui_scale();
    let mut sc = Scale::new(initial_ui_scale);
    let mut game = Game::new(&sc, initial_ui_scale);
    let mut shop_scroll_state = ScrollViewState::new();

    play_sound(
        &assets.bgm,
        PlaySoundParams {
            looped: true,
            volume: game.settings.get_actual_bgm_volume(),
        },
    );

    // --- 主循环 ---
    loop {
        let dt = get_frame_time(); // 获取当前帧时间间隔
        let frame_input = capture_frame_input();
        sc = Scale::new(game.settings.ui_scale);
        let ui = Ui::new(&sc, &assets);

        // 处理全局按键
        if is_key_pressed(KeyCode::Escape) {
            match game.state {
                GameState::Playing => game.state = GameState::Paused,
                GameState::Paused => game.state = GameState::Playing,
                GameState::Settings => game.state = game.previous_state,
                GameState::Shop => game.state = game.previous_state,
                _ => {}
            }
        }

        // 逻辑更新
        game.update(dt, &sc, &frame_input);

        // 渲染与交互
        clear_background(BLACK);

        match game.state {
            GameState::MainMenu => match ui.draw_main_menu(game.bg_scroll_y) {
                UiAction::StartGame => {
                    game.reset(&sc);
                    game.state = GameState::Playing;
                }
                UiAction::OpenSettings => {
                    game.previous_state = GameState::MainMenu;
                    game.state = GameState::Settings;
                }
                UiAction::Quit => std::process::exit(0),
                _ => {}
            },
            GameState::Playing => {
                ui.draw_game_scene(&game);
                if ui.draw_pause_button() {
                    game.state = GameState::Paused;
                }
            }
            GameState::Paused => {
                ui.draw_game_scene(&game); // 暂停时也绘制背景和实体
                match ui.draw_pause_menu() {
                    UiAction::Continue => game.state = GameState::Playing,
                    UiAction::OpenSettings => {
                        game.previous_state = GameState::Paused;
                        game.state = GameState::Settings;
                    }
                    UiAction::OpenShop => {
                        game.previous_state = GameState::Paused;
                        game.state = GameState::Shop;
                    }
                    UiAction::ToMainMenu => game.state = GameState::MainMenu,
                    _ => {}
                }
            }
            GameState::Shop => {
                match ui.draw_shop(
                    game.medals,
                    &game.weapon.owned_weapons,
                    game.weapon.weapon_type,
                    game.bg_scroll_y,
                    &mut shop_scroll_state,
                ) {
                    UiAction::Back => {
                        game.state = game.previous_state;
                    }
                    UiAction::BuyWeapon(weapon_type) => {
                        let price = weapon_type.price();
                        if game.medals >= price && !game.weapon.owns(weapon_type) {
                            game.medals -= price;
                            game.weapon.buy(weapon_type);
                            game.weapon.switch_to(weapon_type);
                        }
                    }
                    UiAction::SwitchWeapon(weapon_type) => {
                        if game.weapon.owns(weapon_type) {
                            game.weapon.switch_to(weapon_type);
                        }
                    }
                    UiAction::BuyConsumable(consumable_type) => {
                        let price = consumable_type.price();
                        if game.medals >= price {
                            game.medals -= price;
                            match consumable_type {
                                models::ConsumableType::RepairKit => {
                                    game.player.hp += 1;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            GameState::Settings => {
                let (action, changed) = ui.draw_settings(&mut game.settings, game.bg_scroll_y);
                if changed {
                    macroquad::audio::set_sound_volume(
                        &assets.bgm,
                        game.settings.get_actual_bgm_volume(),
                    );
                }
                if let UiAction::Back = action {
                    game.state = game.previous_state;
                }
            }
            GameState::GameOver => match ui.draw_game_over(game.score, game.bg_scroll_y) {
                UiAction::StartGame => {
                    game.reset(&sc);
                    game.state = GameState::Playing;
                }
                UiAction::ToMainMenu => game.state = GameState::MainMenu,
                _ => {}
            },
        }

        next_frame().await
    }
}
