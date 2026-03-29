//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::audio::{PlaySoundParams, load_sound, play_sound};
use macroquad::prelude::*;

mod constants;
mod models;
mod ui;
mod utils;

use constants::*;
use models::*;
use ui::*;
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
    // 加载游戏资源
    let bg_tex = load_texture("asset/background.png").await.unwrap();
    let player_tex = load_texture("asset/player.png").await.unwrap();
    let enemy_tex = load_texture("asset/enemy_1.png").await.unwrap();
    let bullet_tex = load_texture("asset/player_bullet.png").await.unwrap();
    let bgm = load_sound("asset/bgm.ogg").await.unwrap();

    // 加载自定义中文字体
    let font = load_ttf_font("asset/unifont.otf").await.unwrap();

    let bg_h = bg_tex.height().max(10.0);

    println!(
        "资源加载完成：背景({}x{}), 敌人({}x{})",
        bg_tex.width(),
        bg_tex.height(),
        enemy_tex.width(),
        enemy_tex.height()
    );

    let mut player = Player {
        x: screen_width() / 2.0 - PLAYER_W / 2.0,
        y: screen_height() - PLAYER_H - 20.0,
        w: PLAYER_W,
        h: PLAYER_H,
        hp: 3,
        invincible_timer: 0.0,
        fire_cooldown: 0.0,
    };

    let mut bullets = [Entity::new(); MAX_BULLETS];
    let mut enemies: [Enemy; MAX_ENEMIES] = core::array::from_fn(|_| Enemy::new());

    let mut score = 0;
    let mut bg_scroll_y = 0.0;
    let mut enemy_spawn_timer = 0.0;
    let mut game_state = GameState::MainMenu;

    play_sound(
        &bgm,
        PlaySoundParams {
            looped: true,
            volume: 0.5,
        },
    );

    loop {
        let dt = get_frame_time();
        bg_scroll_y = (bg_scroll_y + 100.0 * dt) % bg_h;
        let mut is_game_over = false;

        match game_state {
            GameState::MainMenu => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    let button_x = (screen_width() - MENU_BUTTON_WIDTH) / 2.0;
                    let button_y = screen_height() * 0.5;
                    if is_mouse_in_rect(button_x, button_y, MENU_BUTTON_WIDTH, MENU_BUTTON_HEIGHT) {
                        game_state = GameState::Playing;
                        player.hp = 3;
                        score = 0;
                        for e in enemies.iter_mut() {
                            e.active = false;
                        }
                        for b in bullets.iter_mut() {
                            b.active = false;
                        }
                        player.x = screen_width() / 2.0 - player.w / 2.0;
                        player.y = screen_height() - player.h - 20.0;
                    }
                    let quit_y = button_y + MENU_BUTTON_HEIGHT + MENU_BUTTON_SPACING;
                    if is_mouse_in_rect(button_x, quit_y, MENU_BUTTON_WIDTH, MENU_BUTTON_HEIGHT) {
                        break;
                    }
                }

                clear_background(BLACK);
                draw_main_menu(&font, &bg_tex, bg_scroll_y);
            }

            GameState::GameOver => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    let menu_x = (screen_width() - PAUSE_MENU_WIDTH) / 2.0;
                    let menu_y = (screen_height() - PAUSE_MENU_HEIGHT) / 2.0;
                    let button_x = menu_x + (PAUSE_MENU_WIDTH - MENU_BUTTON_WIDTH) / 2.0;
                    let restart_y = menu_y + 110.0;
                    if is_mouse_in_rect(button_x, restart_y, MENU_BUTTON_WIDTH, MENU_BUTTON_HEIGHT)
                    {
                        game_state = GameState::Playing;
                        player.hp = 3;
                        score = 0;
                        for e in enemies.iter_mut() {
                            e.active = false;
                        }
                        for b in bullets.iter_mut() {
                            b.active = false;
                        }
                        player.x = screen_width() / 2.0 - player.w / 2.0;
                        player.y = screen_height() - player.h - 20.0;
                    }
                    let menu_y_btn = restart_y + MENU_BUTTON_HEIGHT + 10.0;
                    if is_mouse_in_rect(button_x, menu_y_btn, MENU_BUTTON_WIDTH, MENU_BUTTON_HEIGHT)
                    {
                        game_state = GameState::MainMenu;
                    }
                }

                clear_background(BLACK);
                draw_game_over_menu(score, &font, &bg_tex, bg_scroll_y);
            }

            GameState::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    game_state = GameState::Playing;
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let menu_x = (screen_width() - PAUSE_MENU_WIDTH) / 2.0;
                    let menu_y = (screen_height() - PAUSE_MENU_HEIGHT) / 2.0;
                    let button_x = menu_x + (PAUSE_MENU_WIDTH - MENU_BUTTON_WIDTH) / 2.0;
                    let continue_y = menu_y + 90.0;
                    if is_mouse_in_rect(button_x, continue_y, MENU_BUTTON_WIDTH, MENU_BUTTON_HEIGHT)
                    {
                        game_state = GameState::Playing;
                    }
                    let menu_y_btn = continue_y + MENU_BUTTON_HEIGHT + 10.0;
                    if is_mouse_in_rect(button_x, menu_y_btn, MENU_BUTTON_WIDTH, MENU_BUTTON_HEIGHT)
                    {
                        game_state = GameState::MainMenu;
                    }
                }

                clear_background(BLACK);
                draw_pause_menu(&font, &bg_tex, bg_scroll_y);
            }

            GameState::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    game_state = GameState::Paused;
                }

                // 状态更新
                if is_key_down(KeyCode::W) {
                    player.y -= PLAYER_SPEED * dt;
                }
                if is_key_down(KeyCode::S) {
                    player.y += PLAYER_SPEED * dt;
                }
                if is_key_down(KeyCode::A) {
                    player.x -= PLAYER_SPEED * dt;
                }
                if is_key_down(KeyCode::D) {
                    player.x += PLAYER_SPEED * dt;
                }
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
                            bullet.x = player.x + player.w / 2.0 - bullet.w / 2.0;
                            bullet.y = player.y;
                            player.fire_cooldown = FIRE_RATE;
                            break;
                        }
                    }
                }

                for bullet in bullets.iter_mut() {
                    if bullet.active {
                        bullet.y -= BULLET_SPEED * dt;
                        if bullet.y < -bullet.h {
                            bullet.active = false;
                        }
                    }
                }

                enemy_spawn_timer -= dt;
                if enemy_spawn_timer <= 0.0 {
                    for enemy in enemies.iter_mut() {
                        if !enemy.active {
                            enemy.active = true;
                            let is_elite = rand::gen_range(0, 100) < 20;
                            if is_elite {
                                enemy.w = 150.0;
                                enemy.h = 150.0;
                                enemy.hp = 5;
                                enemy.max_hp = 5;
                                enemy.speed = 150.0;
                                enemy.score_value = 50;
                                enemy.enemy_type = EnemyType::Elite;
                            } else {
                                enemy.w = 100.0;
                                enemy.h = 100.0;
                                enemy.hp = 2;
                                enemy.max_hp = 2;
                                enemy.speed = 250.0;
                                enemy.score_value = 10;
                                enemy.enemy_type = EnemyType::Minion;
                            }
                            enemy.x = rand::gen_range(0.0, screen_width() - enemy.w);
                            enemy.y = -enemy.h;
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
                draw_scrolling_background(&bg_tex, bg_scroll_y);

                for enemy in enemies.iter() {
                    if enemy.active {
                        draw_texture_ex(
                            &enemy_tex,
                            enemy.x,
                            enemy.y,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(enemy.w, enemy.h)),
                                ..Default::default()
                            },
                        );
                        draw_enemy_health_bar(enemy.x, enemy.y, enemy.w, enemy.hp, enemy.max_hp);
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
                    10.0,
                    30.0,
                    TextParams {
                        font: Some(&font),
                        font_size: 30,
                        color: YELLOW,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    &format!("生命: {}", player.hp),
                    10.0,
                    60.0,
                    TextParams {
                        font: Some(&font),
                        font_size: 30,
                        color: RED,
                        ..Default::default()
                    },
                );
            }
        }
        next_frame().await
    }
}
