//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::audio::{load_sound, play_sound, PlaySoundParams};
use macroquad::prelude::*;

mod constants;
mod models;
mod ui;
mod utils;

use models::*;
use ui::{Ui, UiAction};
use utils::*;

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

#[macroquad::main(window_conf)]
async fn main() {
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    macroquad::file::set_pc_assets_folder("assets");

    // --- 资源加载 ---
    let assets = Assets {
        bg_tex: load_texture("background_2.png").await.unwrap(),
        player_tex: load_texture("player.png").await.unwrap(),
        bullet_tex: load_texture("player_bullet.png").await.unwrap(),
        enemy_textures: {
            let mut m = std::collections::HashMap::new();
            m.insert(
                EnemyType::Minion,
                load_texture("enemy_1.png").await.unwrap(),
            );
            m.insert(EnemyType::Elite,
                load_texture("enemy_1.png").await.unwrap());
            m
        },
        bgm: load_sound("bgm.ogg").await.unwrap(),
        font: load_ttf_font("font_ui.otf").await.unwrap(),
    };

    let initial_ui_scale = get_recommended_ui_scale();
    let mut sc = Scale::new(initial_ui_scale);
    let mut game = Game::new(&sc, initial_ui_scale);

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
        game.update(dt, &sc);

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
                match ui.draw_shop(game.medals, &game.weapon.owned_weapons, game.weapon.weapon_type, game.bg_scroll_y) {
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