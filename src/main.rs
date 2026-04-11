//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::audio::{load_sound, play_sound, PlaySoundParams};
use macroquad::prelude::*;

mod constants;
mod models;
mod ui;
mod utils;

use constants::*;
use models::*;
use ui::Ui;
use utils::*;

/// 窗口配置函数
/// 设置游戏窗口参数，包括标题、尺寸和行为
fn window_conf() -> Conf {
    Conf {
        window_title: "刘子铜飞机大战".to_owned(), // 游戏窗口标题
        window_width: 600,                         // 窗口宽度
        window_height: 900,                        // 窗口高度
        fullscreen: false,                         // 是否全屏
        window_resizable: false,                   // 窗口是否可调整大小
        ..Default::default()
    }
}

/// 游戏主函数
#[macroquad::main(window_conf)]
async fn main() {
    // 为 PC 环境设置资源目录，Android 保持根目录
    #[cfg(not(target_os = "android"))]
    macroquad::file::set_pc_assets_folder("assets");

    // 加载游戏资源
    let bg_tex = load_texture("background.png").await.unwrap();
    let player_tex = load_texture("player.png").await.unwrap();
    let bullet_tex = load_texture("player_bullet.png").await.unwrap();
    let bgm = load_sound("bgm.ogg").await.unwrap();

    // 加载不同类型的敌人贴图
    let mut enemy_textures = std::collections::HashMap::new();
    for etype in [EnemyType::Minion, EnemyType::Elite] {
        enemy_textures.insert(etype, load_texture(etype.texture_path()).await.unwrap());
    }

    // 加载自定义中文字体
    let font = load_ttf_font("unifont_sub.otf").await.unwrap();

    let bg_h = bg_tex.height().max(10.0);

    println!(
        "资源加载完成：背景({}x{}), 敌人类型数量({})",
        bg_tex.width(),
        bg_tex.height(),
        enemy_textures.len()
    );

    // 获取建议的初始 UI 缩放比例
    let initial_ui_scale = get_recommended_ui_scale();
    let mut settings = GameSettings::new(initial_ui_scale);

    // 初始化缩放上下文（后续每帧重新构造以响应设置变化）
    let sc = Scale::new(settings.ui_scale);
    let mut player = Player {
        x: screen_width() / 2.0 - sc.s(PLAYER_W) / 2.0,
        y: screen_height() - sc.s(PLAYER_H) - sc.s(20.0),
        w: sc.s(PLAYER_W),
        h: sc.s(PLAYER_H),
        hp: 3,
        invincible_timer: 0.0,
        fire_cooldown: 0.0,
        is_dragging: false,
        drag_offset_x: 0.0,
        drag_offset_y: 0.0,
    };

    let mut bullets = [Entity::new(); MAX_BULLETS];
    let mut enemies: [Enemy; MAX_ENEMIES] = core::array::from_fn(|_| Enemy::new());

    let mut score = 0;
    let mut bg_scroll_y = 0.0;
    let mut enemy_spawn_timer = 0.0;
    let mut game_state = GameState::MainMenu;
    let mut previous_state = GameState::MainMenu;

    play_sound(
        &bgm,
        PlaySoundParams {
            looped: true,
            volume: settings.get_actual_bgm_volume(),
        },
    );

    loop {
        let dt = get_frame_time();

        // 每帧构造一次缩放上下文，避免重复计算
        let sc = Scale::new(settings.ui_scale);
        let ui = Ui::new(&sc, &font);

        bg_scroll_y = (bg_scroll_y + sc.factor() * BG_SCROLL_SPEED * dt) % bg_h;
        let mut is_game_over = false;

        match game_state {
            GameState::MainMenu => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    let button_x = (screen_width() - sc.s(MENU_BUTTON_WIDTH)) / 2.0;
                    let start_y = screen_height() * 0.45;

                    // 开始游戏
                    if is_mouse_in_rect(
                        button_x,
                        start_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        game_state = GameState::Playing;
                        player.hp = 3;
                        score = 0;
                        player.w = sc.s(PLAYER_W);
                        player.h = sc.s(PLAYER_H);
                        for e in enemies.iter_mut() {
                            e.active = false;
                        }
                        for b in bullets.iter_mut() {
                            b.active = false;
                        }
                        player.x = screen_width() / 2.0 - player.w / 2.0;
                        player.y = screen_height() - player.h - sc.s(20.0);
                    }

                    // 游戏设置
                    let settings_y = start_y + sc.s(MENU_BUTTON_HEIGHT) + sc.s(MENU_BUTTON_SPACING);
                    if is_mouse_in_rect(
                        button_x,
                        settings_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        previous_state = GameState::MainMenu;
                        game_state = GameState::Settings;
                    }

                    // 退出游戏
                    let quit_y = settings_y + sc.s(MENU_BUTTON_HEIGHT) + sc.s(MENU_BUTTON_SPACING);
                    if is_mouse_in_rect(
                        button_x,
                        quit_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        std::process::exit(0);
                    }
                }

                clear_background(BLACK);
                ui.draw_main_menu(&bg_tex, bg_scroll_y);
            }

            GameState::GameOver => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    let menu_x = (screen_width() - sc.s(PAUSE_MENU_WIDTH)) / 2.0;
                    let menu_y = (screen_height() - sc.s(PAUSE_MENU_HEIGHT)) / 2.0;
                    let button_x =
                        menu_x + (sc.s(PAUSE_MENU_WIDTH) - sc.s(MENU_BUTTON_WIDTH)) / 2.0;
                    let restart_y = menu_y + sc.s(110.0);
                    if is_mouse_in_rect(
                        button_x,
                        restart_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        game_state = GameState::Playing;
                        player.hp = 3;
                        score = 0;
                        player.w = sc.s(PLAYER_W);
                        player.h = sc.s(PLAYER_H);
                        for e in enemies.iter_mut() {
                            e.active = false;
                        }
                        for b in bullets.iter_mut() {
                            b.active = false;
                        }
                        player.x = screen_width() / 2.0 - player.w / 2.0;
                        player.y = screen_height() - player.h - sc.s(20.0);
                    }
                    let menu_y_btn = restart_y + sc.s(MENU_BUTTON_HEIGHT) + sc.s(10.0);
                    if is_mouse_in_rect(
                        button_x,
                        menu_y_btn,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        game_state = GameState::MainMenu;
                    }
                }

                clear_background(BLACK);
                ui.draw_game_over_menu(score, &bg_tex, bg_scroll_y);
            }

            GameState::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    game_state = GameState::Playing;
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let menu_x = (screen_width() - sc.s(PAUSE_MENU_WIDTH)) / 2.0;
                    let menu_y = (screen_height() - sc.s(PAUSE_MENU_HEIGHT)) / 2.0;
                    let button_x =
                        menu_x + (sc.s(PAUSE_MENU_WIDTH) - sc.s(MENU_BUTTON_WIDTH)) / 2.0;

                    let continue_y = menu_y + sc.s(80.0);
                    if is_mouse_in_rect(
                        button_x,
                        continue_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        game_state = GameState::Playing;
                    }

                    let settings_y = continue_y + sc.s(MENU_BUTTON_HEIGHT) + sc.s(10.0);
                    if is_mouse_in_rect(
                        button_x,
                        settings_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        previous_state = GameState::Paused;
                        game_state = GameState::Settings;
                    }

                    let menu_y_btn = settings_y + sc.s(MENU_BUTTON_HEIGHT) + sc.s(10.0);
                    if is_mouse_in_rect(
                        button_x,
                        menu_y_btn,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        game_state = GameState::MainMenu;
                    }
                }

                clear_background(BLACK);
                ui.draw_pause_menu(&bg_tex, bg_scroll_y);
            }

            GameState::Settings => {
                if is_key_pressed(KeyCode::Escape) {
                    game_state = previous_state;
                }

                if is_mouse_button_pressed(MouseButton::Left) {
                    let menu_y = (screen_height() - sc.s(SETTINGS_MENU_HEIGHT)) / 2.0;
                    let button_x = (screen_width() - sc.s(MENU_BUTTON_WIDTH)) / 2.0;
                    let back_y = menu_y + sc.s(330.0);
                    if is_mouse_in_rect(
                        button_x,
                        back_y,
                        sc.s(MENU_BUTTON_WIDTH),
                        sc.s(MENU_BUTTON_HEIGHT),
                    ) {
                        game_state = previous_state;
                    }
                }

                clear_background(BLACK);
                if ui.draw_settings_menu(&mut settings, &bg_tex, bg_scroll_y) {
                    // 如果设置发生改变，同步更新音量
                    macroquad::audio::set_sound_volume(&bgm, settings.get_actual_bgm_volume());
                }
            }

            GameState::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    game_state = GameState::Paused;
                }

                // 暂停按钮点击检测（支持触屏）
                if is_mouse_button_pressed(MouseButton::Left) {
                    let btn_x = screen_width() - sc.s(PAUSE_BTN_SIZE) - sc.s(PAUSE_BTN_MARGIN);
                    let btn_y = sc.s(PAUSE_BTN_MARGIN);
                    if is_mouse_in_rect(btn_x, btn_y, sc.s(PAUSE_BTN_SIZE), sc.s(PAUSE_BTN_SIZE)) {
                        game_state = GameState::Paused;
                    }
                }

                // 状态更新 - 支持键盘和触摸/鼠标拖拽
                // 键盘控制
                let mut dx = 0.0;
                let mut dy = 0.0;

                if is_key_down(KeyCode::W) {
                    dy -= sc.factor() * PLAYER_SPEED * dt;
                }
                if is_key_down(KeyCode::S) {
                    dy += sc.factor() * PLAYER_SPEED * dt;
                }
                if is_key_down(KeyCode::A) {
                    dx -= sc.factor() * PLAYER_SPEED * dt;
                }
                if is_key_down(KeyCode::D) {
                    dx += sc.factor() * PLAYER_SPEED * dt;
                }

                // 触摸/鼠标拖拽控制 - 只有在点击飞机时才能拖拽
                if is_mouse_button_down(MouseButton::Left) {
                    let (mouse_x, mouse_y) = mouse_position();
                    if player.is_dragging
                        || (mouse_x >= player.x
                            && mouse_x <= player.x + player.w
                            && mouse_y >= player.y
                            && mouse_y <= player.y + player.h)
                    {
                        if !player.is_dragging {
                            player.drag_offset_x = mouse_x - player.x;
                            player.drag_offset_y = mouse_y - player.y;
                            player.is_dragging = true;
                        }
                        dx = mouse_x - player.drag_offset_x - player.x;
                        dy = mouse_y - player.drag_offset_y - player.y;
                    }
                } else {
                    player.is_dragging = false;
                }

                // 应用移动
                player.x += dx;
                player.y += dy;

                // 边界检查
                player.x = player.x.clamp(0.0, screen_width() - player.w);
                player.y = player.y.clamp(0.0, screen_height() - player.h);

                if player.fire_cooldown > 0.0 {
                    player.fire_cooldown -= dt;
                }
                if player.invincible_timer > 0.0 {
                    player.invincible_timer -= dt;
                }

                if player.fire_cooldown <= 0.0 {
                    for bullet in bullets.iter_mut() {
                        if !bullet.active {
                            bullet.active = true;
                            bullet.w = sc.s(BULLET_W);
                            bullet.h = sc.s(BULLET_H);
                            bullet.x = player.x + player.w / 2.0 - bullet.w / 2.0;
                            bullet.y = player.y;
                            player.fire_cooldown = FIRE_RATE;
                            break;
                        }
                    }
                }

                for bullet in bullets.iter_mut() {
                    if bullet.active {
                        bullet.y -= sc.factor() * BULLET_SPEED * dt;
                        if bullet.y < -bullet.h {
                            bullet.active = false;
                        }
                    }
                }

                enemy_spawn_timer -= dt;
                if enemy_spawn_timer <= 0.0 {
                    for enemy in enemies.iter_mut() {
                        if !enemy.active {
                            let enemy_type = if rand::gen_range(0, 100) < 20 {
                                EnemyType::Elite
                            } else {
                                EnemyType::Minion
                            };
                            let config = enemy_type.get_config(&sc);
                            let spawn_x = rand::gen_range(0.0, screen_width() - config.w);
                            let spawn_y = -config.h;
                            enemy.spawn(spawn_x, spawn_y, enemy_type, &sc);
                            enemy_spawn_timer = rand::gen_range(0.5, 1.5);
                            break;
                        }
                    }
                }

                for enemy in enemies.iter_mut() {
                    if enemy.active {
                        enemy.y += enemy.speed * dt;
                        if enemy.y > screen_height() {
                            enemy.active = false;
                            continue;
                        }
                        for bullet in bullets.iter_mut() {
                            if bullet.active
                                && check_collision(
                                    bullet.x, bullet.y, bullet.w, bullet.h, enemy.x, enemy.y,
                                    enemy.w, enemy.h,
                                )
                            {
                                bullet.active = false;
                                enemy.hp -= BULLET_DAMAGE;
                                if enemy.hp <= 0 {
                                    enemy.active = false;
                                    score += enemy.score_value;
                                }
                                break;
                            }
                        }
                        if enemy.active
                            && player.invincible_timer <= 0.0
                            && check_collision(
                                player.x, player.y, player.w, player.h, enemy.x, enemy.y, enemy.w,
                                enemy.h,
                            )
                        {
                            enemy.active = false;
                            player.hp -= 1;
                            player.invincible_timer = INVINCIBLE_TIME;
                            if player.hp <= 0 {
                                is_game_over = true;
                            }
                        }
                    }
                }

                if is_game_over {
                    game_state = GameState::GameOver;
                }

                // 渲染
                clear_background(BLACK);
                ui.draw_scrolling_background(&bg_tex, bg_scroll_y);

                for enemy in enemies.iter() {
                    if enemy.active {
                        if let Some(tex) = enemy_textures.get(&enemy.enemy_type) {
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
                        ui.draw_enemy_health_bar(enemy.x, enemy.y, enemy.w, enemy.hp, enemy.max_hp);
                    }
                }

                for bullet in bullets.iter() {
                    if bullet.active {
                        draw_texture_ex(
                            &bullet_tex,
                            bullet.x,
                            bullet.y,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(bullet.w, bullet.h)),
                                ..Default::default()
                            },
                        );
                    }
                }

                let mut player_color = WHITE;
                if player.invincible_timer > 0.0 && (player.invincible_timer * 10.0) as i32 % 2 == 0
                {
                    player_color = RED;
                }
                draw_texture_ex(
                    &player_tex,
                    player.x,
                    player.y,
                    player_color,
                    DrawTextureParams {
                        dest_size: Some(vec2(player.w, player.h)),
                        ..Default::default()
                    },
                );

                draw_text_ex(
                    &format!("分数: {}", score),
                    sc.s(10.0),
                    sc.s(30.0),
                    TextParams {
                        font: Some(&font),
                        font_size: sc.font_size(30.0),
                        color: YELLOW,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    &format!("生命: {}", player.hp),
                    sc.s(10.0),
                    sc.s(60.0),
                    TextParams {
                        font: Some(&font),
                        font_size: sc.font_size(30.0),
                        color: RED,
                        ..Default::default()
                    },
                );

                // 绘制右上角暂停按钮
                ui.draw_pause_button();
            }
        }
        next_frame().await
    }
}
