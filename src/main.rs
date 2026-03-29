//! --- 隐藏控制台窗口 ---
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::audio::{PlaySoundParams, load_sound, play_sound};
use macroquad::prelude::*;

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

/// 游戏常数定义
/// 定义游戏中使用的各种常量值
const PLAYER_SPEED: f32 = 400.0; // 玩家移动速度（像素/秒）
const BULLET_SPEED: f32 = 700.0; // 子弹移动速度（像素/秒）
const FIRE_RATE: f32 = 0.25; // 射击频率（秒/次）
const INVINCIBLE_TIME: f32 = 3.0; // 被击中后无敌时间（秒）
const MAX_BULLETS: usize = 100; // 子弹最大数量（对象池大小）
const MAX_ENEMIES: usize = 50; // 敌人最大数量（对象池大小）
const BULLET_DAMAGE: i32 = 1; // 子弹伤害值

const PLAYER_W: f32 = 100.0; // 玩家宽度
const PLAYER_H: f32 = 100.0; // 玩家高度
const BULLET_W: f32 = 12.0; // 子弹宽度
const BULLET_H: f32 = 24.0; // 子弹高度

const PAUSE_MENU_WIDTH: f32 = 300.0; // 暂停菜单宽度
const PAUSE_MENU_HEIGHT: f32 = 200.0; // 暂停菜单高度

/// 基础实体结构，用于表示游戏中的基本对象（如子弹）
#[derive(Copy, Clone)]
struct Entity {
    active: bool, // 实体是否活跃
    x: f32,       // X坐标
    y: f32,       // Y坐标
    w: f32,       // 宽度
    h: f32,       // 高度
}

/// 敌人类，继承自基础实体，包含额外的属性
/// 【修复1】：去掉 Copy，保留 Clone。因为 Texture2D 不能 Copy
#[derive(Clone)]
struct Enemy {
    active: bool,               // 敌人是否活跃
    x: f32,                     // X坐标
    y: f32,                     // Y坐标
    w: f32,                     // 宽度
    h: f32,                     // 高度
    hp: i32,                    // 当前生命值
    max_hp: i32,                // 最大生命值
    speed: f32,                 // 移动速度
    score_value: i32,           // 击败此敌人获得的分数
    texture: Option<Texture2D>, // 贴图句柄
}

impl Enemy {
    /// 初始化敌人对象，设置默认值
    const fn new() -> Self {
        Self {
            active: false,  // 初始为非活跃状态
            x: 0.0,         // X坐标
            y: 0.0,         // Y坐标
            w: 0.0,         // 宽度
            h: 0.0,         // 高度
            hp: 0,          // 生命值
            max_hp: 0,      // 最大生命值
            speed: 0.0,     // 移动速度
            score_value: 0, // 分数值
            texture: None,  // 纹理引用
        }
    }
}

impl Entity {
    /// 初始化基础实体对象
    const fn new() -> Self {
        Self {
            active: false, // 初始为非活跃状态
            x: 0.0,        // X坐标
            y: 0.0,        // Y坐标
            w: BULLET_W,   // 使用预定义的子弹宽度
            h: BULLET_H,   // 使用预定义的子弹高度
        }
    }
}

/// 玩家结构体，存储玩家相关数据
struct Player {
    /// 玩家X坐标
    x: f32,
    /// 玩家Y坐标
    y: f32,
    /// 玩家宽度
    w: f32,
    /// 玩家高度
    h: f32,
    /// 玩家生命值
    hp: i32,
    /// 无敌计时器（被击中后的无敌时间）
    invincible_timer: f32,
    /// 射击冷却时间
    fire_cooldown: f32,
}

/// 游戏状态枚举，用于控制游戏流程
#[derive(PartialEq)]
enum GameState {
    /// 游戏进行中
    Playing,
    /// 游戏已暂停
    Paused,
}

/// 矩形碰撞检测函数
/// 检查两个矩形区域是否重叠
fn check_collision(x1: f32, y1: f32, w1: f32, h1: f32, x2: f32, y2: f32, w2: f32, h2: f32) -> bool {
    x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
}

/// 绘制暂停菜单界面
fn draw_pause_menu() {
    // 计算居中位置
    let menu_x = (screen_width() - PAUSE_MENU_WIDTH) / 2.0;
    let menu_y = (screen_height() - PAUSE_MENU_HEIGHT) / 2.0;

    // 绘制半透明背景
    draw_rectangle(
        menu_x,
        menu_y,
        PAUSE_MENU_WIDTH,
        PAUSE_MENU_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.5),
    );
    // 绘制边框
    draw_rectangle_lines(
        menu_x,
        menu_y,
        PAUSE_MENU_WIDTH,
        PAUSE_MENU_HEIGHT,
        3.0,
        GRAY,
    );

    // 绘制暂停文本
    let pause_text = "PAUSED";
    let text_size = 40.0;
    let text_width = measure_text(pause_text, None, text_size as u16, 1.0).width;
    draw_text(
        pause_text,
        menu_x + (PAUSE_MENU_WIDTH - text_width) / 2.0,
        menu_y + 50.0,
        text_size,
        WHITE,
    );

    // 绘制提示文本
    let hint_text = "Press ESC to continue";
    let hint_text_size = 20.0;
    let hint_text_width = measure_text(hint_text, None, hint_text_size as u16, 1.0).width;
    draw_text(
        hint_text,
        menu_x + (PAUSE_MENU_WIDTH - hint_text_width) / 2.0,
        menu_y + 120.0,
        hint_text_size,
        LIGHTGRAY,
    );
}

/// 绘制敌人血条
/// 只在敌人生命值低于最大值时显示
fn draw_enemy_health_bar(enemy_x: f32, enemy_y: f32, enemy_w: f32, current_hp: i32, max_hp: i32) {
    if current_hp < max_hp {
        // 血条尺寸和位置
        let bar_width = enemy_w;
        let bar_height = 5.0;
        let bar_x = enemy_x;
        let bar_y = enemy_y - 8.0;

        // 绘制红色背景（损失的生命值）
        draw_rectangle(bar_x, bar_y, bar_width, bar_height, RED);
        // 根据当前生命值计算血条宽度并绘制绿色部分
        let health_width = bar_width * (current_hp as f32 / max_hp as f32);
        draw_rectangle(bar_x, bar_y, health_width, bar_height, GREEN);
        // 绘制白色边框
        draw_rectangle_lines(bar_x, bar_y, bar_width, bar_height, 1.0, WHITE);
    }
}

/// 游戏主函数 - 实现完整的游戏循环
#[macroquad::main(window_conf)]
async fn main() {
    // 加载游戏资源
    let bg_tex = load_texture("asset/background.png").await.unwrap(); // 背景纹理
    let player_tex = load_texture("asset/player.png").await.unwrap(); // 玩家飞机纹理
    let minion_tex = load_texture("asset/enemy_1.png").await.unwrap(); // 小型敌人纹理
    let elite_tex = load_texture("asset/enemy_1.png").await.unwrap(); // 精英敌人纹理
    let bullet_tex = load_texture("asset/player_bullet.png").await.unwrap(); // 子弹纹理
    let bgm = load_sound("asset/bgm.ogg").await.unwrap(); // 背景音乐

    // 获取背景纹理尺寸
    let bg_w = bg_tex.width();
    let bg_h = bg_tex.height();

    // 初始化玩家对象
    let mut player = Player {
        x: screen_width() / 2.0 - PLAYER_W / 2.0, // 居中放置玩家
        y: screen_height() - PLAYER_H - 20.0,     // 底部附近放置玩家
        w: PLAYER_W,
        h: PLAYER_H,
        hp: 3,                 // 玩家初始生命值
        invincible_timer: 0.0, // 无敌时间计时器
        fire_cooldown: 0.0,    // 射击冷却时间
    };

    // 创建子弹对象池
    let mut bullets = [Entity::new(); MAX_BULLETS];

    // 创建敌人对象池
    // 【修复2】：因为 Enemy 不是 Copy 了，不能用 [Enemy::new(); N] 的语法
    // 用 core::array::from_fn 完美初始化对象池
    let mut enemies: [Enemy; MAX_ENEMIES] = core::array::from_fn(|_| Enemy::new());

    // 游戏状态变量
    let mut score = 0; // 玩家得分
    let mut bg_scroll_y = 0.0; // 背景滚动位置
    let mut enemy_spawn_timer = 0.0; // 敌人生成计时器
    let mut game_state = GameState::Playing; // 当前游戏状态

    // 播放背景音乐（循环播放）
    play_sound(
        &bgm,
        PlaySoundParams {
            looped: true,
            volume: 0.5,
        },
    );

    // 主游戏循环
    loop {
        let dt = get_frame_time(); // 获取帧时间（秒）
        let mut is_game_over = false; // 游戏结束标志

        // 处理暂停/恢复游戏输入
        if is_key_pressed(KeyCode::Escape) {
            match game_state {
                GameState::Playing => game_state = GameState::Paused, // 暂停游戏
                GameState::Paused => game_state = GameState::Playing, // 恢复游戏
            }
        }

        // --- 暂停渲染 ---
        if game_state == GameState::Paused {
            clear_background(BLACK);
            let mut y = bg_scroll_y - bg_h;
            while y < screen_height() {
                let mut x = 0.0;
                while x < screen_width() {
                    draw_texture(&bg_tex, x, y, WHITE);
                    x += bg_w;
                }
                y += bg_h;
            }

            for enemy in enemies.iter() {
                if enemy.active {
                    // 【修复3】：使用 &enemy.texture 获取贴图的“引用（借用）”
                    if let Some(tex) = &enemy.texture {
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
            if player.invincible_timer > 0.0 && (player.invincible_timer * 10.0) as i32 % 2 == 0 {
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

            draw_text(&format!("SCORE: {}", score), 10.0, 30.0, 30.0, YELLOW);
            draw_text(&format!("HP: {}", player.hp), 10.0, 60.0, 30.0, RED);
            draw_pause_menu();

            next_frame().await;
            continue;
        }

        // ---------------- 【状态更新】 ----------------
        // 处理玩家移动输入 (WASD 控制)
        if is_key_down(KeyCode::W) {
            player.y -= PLAYER_SPEED * dt;
        } // 上
        if is_key_down(KeyCode::S) {
            player.y += PLAYER_SPEED * dt;
        } // 下
        if is_key_down(KeyCode::A) {
            player.x -= PLAYER_SPEED * dt;
        } // 左
        if is_key_down(KeyCode::D) {
            player.x += PLAYER_SPEED * dt;
        } // 右

        // 限制玩家在屏幕范围内
        player.x = player.x.clamp(0.0, screen_width() - player.w);
        player.y = player.y.clamp(0.0, screen_height() - player.h);

        // 更新计时器
        if player.fire_cooldown > 0.0 {
            player.fire_cooldown -= dt;
        } // 射击冷却
        if player.invincible_timer > 0.0 {
            player.invincible_timer -= dt;
        } // 无敌时间

        // 处理玩家射击
        if player.fire_cooldown <= 0.0 {
            for bullet in bullets.iter_mut() {
                if !bullet.active {
                    // 激活一颗新子弹
                    bullet.active = true;
                    bullet.x = player.x + player.w / 2.0 - bullet.w / 2.0; // 在玩家中心发射
                    bullet.y = player.y;
                    player.fire_cooldown = FIRE_RATE; // 重置射击冷却
                    break;
                }
            }
        }

        // 更新所有子弹位置
        for bullet in bullets.iter_mut() {
            if bullet.active {
                bullet.y -= BULLET_SPEED * dt; // 向上移动子弹
                if bullet.y < -bullet.h {
                    // 如果子弹移出屏幕顶部
                    bullet.active = false; // 标记为非活跃
                }
            }
        }

        // --- 生成敌人 ---
        // 敌人生成计时器更新
        enemy_spawn_timer -= dt;
        if enemy_spawn_timer <= 0.0 {
            for enemy in enemies.iter_mut() {
                if !enemy.active {
                    // 激活一个新敌人
                    enemy.active = true;

                    // 随机决定是否生成精英敌人 (20% 概率)
                    let is_elite = rand::gen_range(0, 100) < 20;

                    if is_elite {
                        // 精英敌人属性
                        enemy.w = 150.0;
                        enemy.h = 150.0;
                        enemy.hp = 5; // 更多生命值
                        enemy.max_hp = 5;
                        enemy.speed = 150.0; // 较慢的速度
                        enemy.score_value = 50; // 更高分数
                        // 【修复4】：克隆贴图句柄。这不会克隆显存数据，只克隆指针，非常快
                        enemy.texture = Some(elite_tex.clone());
                    } else {
                        // 普通敌人属性
                        enemy.w = 100.0;
                        enemy.h = 100.0;
                        enemy.hp = 2; // 较少生命值
                        enemy.max_hp = 2;
                        enemy.speed = 250.0; // 较快的速度
                        enemy.score_value = 10; // 较低分数
                        // 【修复4】
                        enemy.texture = Some(minion_tex.clone());
                    }

                    // 随机水平位置生成敌人，从屏幕顶部上方开始
                    enemy.x = rand::gen_range(0.0, screen_width() - enemy.w);
                    enemy.y = -enemy.h;
                    // 重置生成计时器到随机间隔
                    enemy_spawn_timer = rand::gen_range(0.5, 1.5);
                    break;
                }
            }
        }

        // 更新所有敌人并处理碰撞
        for enemy in enemies.iter_mut() {
            if enemy.active {
                enemy.y += enemy.speed * dt; // 向下移动敌人

                // 如果敌人移出屏幕底部，标记为非活跃
                if enemy.y > screen_height() {
                    enemy.active = false;
                    continue;
                }

                // 检查与子弹的碰撞
                for bullet in bullets.iter_mut() {
                    if bullet.active
                        && check_collision(
                            bullet.x, bullet.y, bullet.w, bullet.h, enemy.x, enemy.y, enemy.w,
                            enemy.h,
                        )
                    {
                        bullet.active = false; // 销毁子弹
                        enemy.hp -= BULLET_DAMAGE; // 减少敌人生命值
                        if enemy.hp <= 0 {
                            enemy.active = false; // 敌人死亡
                            score += enemy.score_value; // 增加分数
                        }
                        break;
                    }
                }

                // 检查与玩家的碰撞（如果不在无敌时间内）
                if enemy.active
                    && player.invincible_timer <= 0.0
                    && check_collision(
                        player.x, player.y, player.w, player.h, enemy.x, enemy.y, enemy.w, enemy.h,
                    )
                {
                    enemy.active = false; // 敌人死亡
                    player.hp -= 1; // 玩家失去生命值
                    player.invincible_timer = INVINCIBLE_TIME; // 启动无敌时间
                    if player.hp <= 0 {
                        is_game_over = true;
                    } // 检查游戏是否结束
                }
            }
        }

        // 处理游戏结束情况
        if is_game_over {
            // 重置游戏状态
            player.hp = 3; // 重置玩家生命值
            score = 0; // 重置分数
            for e in enemies.iter_mut() {
                e.active = false;
            } // 停用所有敌人
            for b in bullets.iter_mut() {
                b.active = false;
            } // 停用所有子弹
            player.x = screen_width() / 2.0 - player.w / 2.0; // 将玩家放回中心
            player.y = screen_height() - player.h - 20.0; // 将玩家放回底部
        }

        // 更新背景滚动位置（创建滚动效果）
        bg_scroll_y = (bg_scroll_y + 100.0 * dt) % bg_h;

        // ---------------- 【渲染画面】 ----------------
        clear_background(BLACK); // 清空屏幕

        // 绘制滚动背景
        let mut y = bg_scroll_y - bg_h;
        while y < screen_height() {
            let mut x = 0.0;
            while x < screen_width() {
                draw_texture(&bg_tex, x, y, WHITE);
                x += bg_w;
            }
            y += bg_h;
        }

        // 绘制所有活跃的敌人
        for enemy in enemies.iter() {
            if enemy.active {
                // 【修复3】：同样，使用 &enemy.texture 借用
                if let Some(tex) = &enemy.texture {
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
                // 绘制敌人血条
                draw_enemy_health_bar(enemy.x, enemy.y, enemy.w, enemy.hp, enemy.max_hp);
            }
        }

        // 绘制所有活跃的子弹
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

        // 绘制玩家（在无敌期间闪烁效果）
        let mut player_color = WHITE;
        if player.invincible_timer > 0.0 && (player.invincible_timer * 10.0) as i32 % 2 == 0 {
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

        // 绘制UI信息
        draw_text(&format!("SCORE: {}", score), 10.0, 30.0, 30.0, YELLOW); // 分数
        draw_text(&format!("HP: {}", player.hp), 10.0, 60.0, 30.0, RED); // 生命值

        next_frame().await // 等待下一帧
    }
}
