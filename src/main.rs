// --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::prelude::*;

// --- 窗口配置函数 ---
fn window_conf() -> Conf {
    Conf {
        window_title: "刘子铜飞机大战".to_owned(),
        window_width: 600,
        window_height: 900,
        fullscreen: false,
        ..Default::default()
    }
}

use macroquad::audio::{load_sound, play_sound, PlaySoundParams};

// --- 游戏常数定义 ---
const PLAYER_SPEED: f32 = 400.0;
const BULLET_SPEED: f32 = 700.0;
const ENEMY_SPEED: f32 = 250.0;
const FIRE_RATE: f32 = 0.15; // 射击间隔（秒），支持按住连发
const INVINCIBLE_TIME: f32 = 3.0; // 无敌时间（秒）
const MAX_BULLETS: usize = 100; // 内存预分配：同屏最大子弹数
const MAX_ENEMIES: usize = 50; // 内存预分配：同屏最大敌人数

// --- 暂停菜单相关常量 ---
const PAUSE_MENU_WIDTH: f32 = 300.0;
const PAUSE_MENU_HEIGHT: f32 = 200.0;

// --- 极致内存优化：使用对象池结构体 ---
#[derive(Copy, Clone)]
struct Entity {
    active: bool,
    x: f32,
    y: f32,
}

impl Entity {
    const fn new() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
        }
    }
}

struct Player {
    x: f32,
    y: f32,
    hp: i32,
    invincible_timer: f32,
    fire_cooldown: f32,
}

// 游戏状态枚举
#[derive(PartialEq)]
enum GameState {
    Playing,
    Paused,
}

// 简单的AABB矩形碰撞检测
fn check_collision(x1: f32, y1: f32, w1: f32, h1: f32, x2: f32, y2: f32, w2: f32, h2: f32) -> bool {
    x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
}

// 绘制暂停菜单
fn draw_pause_menu() {
    let menu_x = (screen_width() - PAUSE_MENU_WIDTH) / 2.0;
    let menu_y = (screen_height() - PAUSE_MENU_HEIGHT) / 2.0;

    // 绘制半透明白色背景
    draw_rectangle(menu_x, menu_y, PAUSE_MENU_WIDTH, PAUSE_MENU_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.5));

    // 绘制边框
    draw_rectangle_lines(menu_x, menu_y, PAUSE_MENU_WIDTH, PAUSE_MENU_HEIGHT, 3.0, GRAY);

    // 绘制暂停文本
    let pause_text = "PAUSED";
    let text_size = 40.0;
    let text_width = measure_text(pause_text, None, text_size as u16, 1.0).width;
    let text_x = menu_x + (PAUSE_MENU_WIDTH - text_width) / 2.0;
    let text_y = menu_y + 50.0;
    draw_text(pause_text, text_x, text_y, text_size, WHITE);

    // 绘制提示文本
    let hint_text = "Press ESC to continue";
    let hint_text_size = 20.0;
    let hint_text_width = measure_text(hint_text, None, hint_text_size as u16, 1.0).width;
    let hint_text_x = menu_x + (PAUSE_MENU_WIDTH - hint_text_width) / 2.0;
    let hint_text_y = menu_y + 120.0;
    draw_text(hint_text, hint_text_x, hint_text_y, hint_text_size, LIGHTGRAY);
}

#[macroquad::main(window_conf)]
async fn main() {
    // 1. 加载资源 (只在初始化时加一次内存，永不克隆图片)
    let bg_tex = load_texture("asset/background.png").await.unwrap();
    let player_tex = load_texture("asset/player.png").await.unwrap();
    let enemy_tex = load_texture("asset/enemy_1.png").await.unwrap();
    let bullet_tex = load_texture("asset/player_bullet.png").await.unwrap();
    let bgm = load_sound("asset/bgm.ogg").await.unwrap();

    let bg_w = bg_tex.width();
    let bg_h = bg_tex.height();
    let player_w = player_tex.width();
    let player_h = player_tex.height();
    let enemy_w = enemy_tex.width();
    let enemy_h = enemy_tex.height();
    let bullet_w = bullet_tex.width();
    let bullet_h = bullet_tex.height();

    // 2. 初始化游戏状态 (内存布局扁平化，全部使用固定大小数组)
    let mut player = Player {
        x: screen_width() / 2.0 - player_w / 2.0,
        y: screen_height() - player_h - 20.0,
        hp: 3,
        invincible_timer: 0.0,
        fire_cooldown: 0.0,
    };

    let mut bullets = [Entity::new(); MAX_BULLETS];
    let mut enemies = [Entity::new(); MAX_ENEMIES];

    let mut score = 0;
    let mut bg_scroll_y = 0.0;
    let mut enemy_spawn_timer = 0.0;
    let mut game_state = GameState::Playing;
    
    // 开始播放背景音乐
    play_sound(&bgm, PlaySoundParams {
        looped: true,
        volume: 0.5,
    });

    // 3. 游戏主循环 (坚决不在循环中触发堆内存分配)
    loop {
        let dt = get_frame_time();

        // 游戏是否结束的标记 (用于延迟重置状态)
        let mut is_game_over = false;

        // 处理暂停/继续
        if is_key_pressed(KeyCode::Escape) {
            match game_state {
                GameState::Playing => {
                    game_state = GameState::Paused;
                },
                GameState::Paused => {
                    game_state = GameState::Playing;
                },
            }
        }

        // 如果游戏暂停，则跳过游戏逻辑更新，只绘制暂停菜单
        if game_state == GameState::Paused {
            // ---------------- 【渲染画面】 ----------------
            clear_background(BLACK);

            // 1. 绘制背景 (平铺+无缝垂直滚动)
            let mut y = bg_scroll_y - bg_h;
            while y < screen_height() {
                let mut x = 0.0;
                while x < screen_width() {
                    draw_texture(&bg_tex, x, y, WHITE);
                    x += bg_w;
                }
                y += bg_h;
            }

            // 2. 绘制敌人和子弹
            for enemy in enemies.iter() {
                if enemy.active {
                    draw_texture(&enemy_tex, enemy.x, enemy.y, WHITE);
                }
            }
            for bullet in bullets.iter() {
                if bullet.active {
                    draw_texture(&bullet_tex, bullet.x, bullet.y, WHITE);
                }
            }

            // 3. 绘制玩家
            let mut player_color = WHITE;

            if player.invincible_timer > 0.0 {
                // 利用取模运算实现闪烁 (0.1秒闪一次)
                if (player.invincible_timer * 10.0) as i32 % 2 == 0 {
                    player_color = RED; // 红色闪烁
                }
            }

            draw_texture(&player_tex, player.x, player.y, player_color);

            // 4. 绘制UI
            draw_text(&format!("SCORE: {}", score), 10.0, 30.0, 30.0, YELLOW);
            draw_text(&format!("HP: {}", player.hp), 10.0, 60.0, 30.0, RED);

            // 5. 绘制暂停菜单
            draw_pause_menu();

            next_frame().await;
            continue; // 跳过后续的游戏逻辑更新
        }

        // ---------------- 【状态更新】 ----------------

        // 玩家移动 (WASD)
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

        // 限制玩家在屏幕范围内
        player.x = player.x.clamp(0.0, screen_width() - player_w);
        player.y = player.y.clamp(0.0, screen_height() - player_h);

        // 计时器更新
        if player.fire_cooldown > 0.0 {
            player.fire_cooldown -= dt;
        }
        if player.invincible_timer > 0.0 {
            player.invincible_timer -= dt;
        }

        // 玩家射击 (空格键，支持长按连发)
        if is_key_down(KeyCode::Space) && player.fire_cooldown <= 0.0 {
            // 在对象池中寻找一个非活跃子弹
            for bullet in bullets.iter_mut() {
                if !bullet.active {
                    bullet.active = true;
                    // 从飞机头部正中央射出
                    bullet.x = player.x + player_w / 2.0 - bullet_w / 2.0;
                    bullet.y = player.y;
                    player.fire_cooldown = FIRE_RATE;
                    break; // 找到一个空位即停止
                }
            }
        }

        // 更新子弹
        for bullet in bullets.iter_mut() {
            if bullet.active {
                bullet.y -= BULLET_SPEED * dt;
                // 飞出屏幕则回收内存池
                if bullet.y < -bullet_h {
                    bullet.active = false;
                }
            }
        }

        // 生成敌人
        enemy_spawn_timer -= dt;
        if enemy_spawn_timer <= 0.0 {
            for enemy in enemies.iter_mut() {
                if !enemy.active {
                    enemy.active = true;
                    enemy.x = rand::gen_range(0.0, screen_width() - enemy_w);
                    enemy.y = -enemy_h;
                    enemy_spawn_timer = rand::gen_range(0.5, 1.5); // 随机0.5~1.5秒刷一个
                    break;
                }
            }
        }

        // 更新敌人及碰撞检测
        for enemy in enemies.iter_mut() {
            if enemy.active {
                enemy.y += ENEMY_SPEED * dt;

                // 敌人飞出屏幕底部，回收
                if enemy.y > screen_height() {
                    enemy.active = false;
                    continue;
                }

                // 子弹打中敌人
                for bullet in bullets.iter_mut() {
                    if bullet.active
                        && check_collision(
                            bullet.x, bullet.y, bullet_w, bullet_h, enemy.x, enemy.y, enemy_w,
                            enemy_h,
                        )
                    {
                        bullet.active = false;
                        enemy.active = false;
                        score += 10;
                        break;
                    }
                }

                // 敌人撞击玩家
                if enemy.active
                    && player.invincible_timer <= 0.0
                    && check_collision(
                        player.x, player.y, player_w, player_h, enemy.x, enemy.y, enemy_w, enemy_h,
                    )
                {
                    enemy.active = false;
                    player.hp -= 1;
                    player.invincible_timer = INVINCIBLE_TIME;

                    if player.hp <= 0 {
                        // 标记游戏结束，不在迭代器内做清空操作
                        is_game_over = true;
                    }
                }
            }
        }

        // --- 循环结束后统一处理重置状态 ---
        if is_game_over {
            player.hp = 3;
            score = 0;
            // 将所有实体标记为非活跃状态，由于是在外层处理，所以完美符合 Rust 借用规则
            for e in enemies.iter_mut() {
                e.active = false;
            }
            for b in bullets.iter_mut() {
                b.active = false;
            }

            // 为了防止复活立刻又被出生在玩家位置的敌人碰到，重置一下玩家位置
            player.x = screen_width() / 2.0 - player_w / 2.0;
            player.y = screen_height() - player_h - 20.0;
        }

        // 背景滚动计算
        bg_scroll_y = (bg_scroll_y + 100.0 * dt) % bg_h;

        // ---------------- 【渲染画面】 ----------------
        clear_background(BLACK);

        // 1. 绘制背景 (平铺+无缝垂直滚动)
        let mut y = bg_scroll_y - bg_h;
        while y < screen_height() {
            let mut x = 0.0;
            while x < screen_width() {
                draw_texture(&bg_tex, x, y, WHITE);
                x += bg_w;
            }
            y += bg_h;
        }

        // 2. 绘制敌人和子弹
        for enemy in enemies.iter() {
            if enemy.active {
                draw_texture(&enemy_tex, enemy.x, enemy.y, WHITE);
            }
        }
        for bullet in bullets.iter() {
            if bullet.active {
                draw_texture(&bullet_tex, bullet.x, bullet.y, WHITE);
            }
        }

        // 3. 绘制玩家 (处理无敌状态的闪烁效果 - 使用红色闪烁而不是半透明)
        let mut player_color = WHITE;

        if player.invincible_timer > 0.0 {
            // 利用取模运算实现闪烁 (0.1秒闪一次)
            if (player.invincible_timer * 10.0) as i32 % 2 == 0 {
                player_color = RED; // 红色闪烁
            }
        }

        draw_texture(&player_tex, player.x, player.y, player_color);

        // 4. 绘制UI
        draw_text(&format!("SCORE: {}", score), 10.0, 30.0, 30.0, YELLOW);
        draw_text(&format!("HP: {}", player.hp), 10.0, 60.0, 30.0, RED);

        next_frame().await
    }
}