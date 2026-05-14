//! UI 渲染模块
//! 存放所有与界面显示相关的绘制函数

use macroquad::prelude::*;

use crate::constants::*;
use crate::models::{Assets, Game, GameSettings};
use crate::utils::{is_mouse_in_rect, Scale};

/// 布局对齐方式
enum Alignment {
    Start,
    Center,
    End,
}

/// 垂直布局辅助器
struct VBox {
    x: f32,
    y: f32,
    width: f32,
    spacing: f32,
    current_y: f32,
    alignment: Alignment,
}

impl VBox {
    fn new(x: f32, y: f32, width: f32, spacing: f32) -> Self {
        Self {
            x,
            y,
            width,
            spacing,
            current_y: y,
            alignment: Alignment::Center,
        }
    }

    fn with_alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// 计算下一个元素的 x 坐标
    fn next_x(&self, element_width: f32) -> f32 {
        match self.alignment {
            Alignment::Start => self.x,
            Alignment::Center => self.x + (self.width - element_width) / 2.0,
            Alignment::End => self.x + self.width - element_width,
        }
    }

    /// 获取当前 y 坐标并前进
    fn next_y(&mut self, element_height: f32) -> f32 {
        let y = self.current_y;
        self.current_y += element_height + self.spacing;
        y
    }
}

use crate::models::WeaponType;

/// UI 操作枚举，用于将点击事件传回主循环
pub enum UiAction {
    None,
    StartGame,
    OpenSettings,
    OpenShop,
    Quit,
    Back,
    Continue,
    ToMainMenu,
    BuyWeapon(WeaponType),
    SwitchWeapon(WeaponType),
}

/// 按钮样式配置
pub struct ButtonStyle {
    pub bg_color: Color,
    pub bg_color_hover: Option<Color>,
    pub border_color: Option<Color>,
    pub text_color: Color,
    pub text_size: f32,
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            bg_color: Color::new(0.2, 0.2, 0.2, 1.0),
            bg_color_hover: Some(Color::new(0.3, 0.3, 0.3, 1.0)),
            border_color: Some(WHITE),
            text_color: WHITE,
            text_size: 30.0,
        }
    }
}

pub struct Ui<'a> {
    sc: &'a Scale,
    assets: &'a Assets,
}

impl<'a> Ui<'a> {
    pub fn new(sc: &'a Scale, assets: &'a Assets) -> Self {
        Self { sc, assets }
    }

    /// 绘制居中标题文本
    pub fn title(&self, text: &str, y: f32, design_size: f32, color: Color) {
        let font_size = self.sc.font_size(design_size);
        let text_dim = measure_text(text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            text,
            (screen_width() - text_dim.width) / 2.0,
            y,
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color,
                ..Default::default()
            },
        );
    }

    /// 绘制面板背景
    pub fn panel(&self, x: f32, y: f32, design_w: f32, design_h: f32, alpha: f32) {
        draw_rectangle(
            x,
            y,
            self.sc.us(design_w),
            self.sc.us(design_h),
            Color::new(0.0, 0.0, 0.0, alpha),
        );
    }

    /// 绘制全屏遮罩
    pub fn overlay(&self, alpha: f32) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, alpha));
    }

    /// 基础按钮：处理绘制并返回是否被点击
    pub fn button(&self, x: f32, y: f32, design_w: f32, design_h: f32, text: &str) -> bool {
        self.button_with_style(x, y, design_w, design_h, text, ButtonStyle::default())
    }

    /// 带自定义样式的按钮
    pub fn button_with_style(
        &self,
        x: f32,
        y: f32,
        design_w: f32,
        design_h: f32,
        text: &str,
        style: ButtonStyle,
    ) -> bool {
        let w = self.sc.us(design_w);
        let h = self.sc.us(design_h);
        let hovered = is_mouse_in_rect(x, y, w, h);

        let bg_color = style
            .bg_color_hover
            .filter(|_| hovered)
            .unwrap_or(style.bg_color);

        draw_rectangle(x, y, w, h, bg_color);
        if let Some(border_color) = style.border_color {
            draw_rectangle_lines(x, y, w, h, self.sc.us(2.0), border_color);
        }

        let font_size = self.sc.font_size(style.text_size);
        let text_dim = measure_text(text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            text,
            x + (w - text_dim.width) / 2.0,
            y + (h - font_size as f32) / 2.0 + font_size as f32 * 0.7,
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: style.text_color,
                ..Default::default()
            },
        );

        hovered && is_mouse_button_released(MouseButton::Left)
    }

    /// 绘制进度条绘制滑动条并处理逻辑
    pub fn slider(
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
        let w = self.sc.us(design_w);
        let h = self.sc.us(design_h);

        let label_size = self.sc.font_size(24.0);
        draw_text_ex(
            label,
            x,
            y - self.sc.us(10.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size: label_size,
                color: WHITE,
                ..Default::default()
            },
        );

        draw_rectangle(x, y, w, h, GRAY);
        let fill_ratio = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        draw_rectangle(x, y, w * fill_ratio, h, SKYBLUE);
        draw_rectangle_lines(x, y, w, h, self.sc.us(2.0), WHITE);

        let val_text = format!("{:.0}%", *value * 100.0);
        draw_text_ex(
            &val_text,
            x + w + self.sc.us(10.0),
            y + h * 0.8,
            TextParams {
                font: Some(&self.assets.font),
                font_size: self.sc.font_size(20.0),
                color: WHITE,
                ..Default::default()
            },
        );

        if is_mouse_button_down(MouseButton::Left) && is_mouse_in_rect(x, y, w, h) {
            let (mx, _) = mouse_position();
            let new_val = min + ((mx - x) / w).clamp(0.0, 1.0) * (max - min);
            if (new_val - *value).abs() > 0.001 {
                *value = new_val;
                return true;
            }
        }
        false
    }

    /// 绘制滚动背景
    pub fn draw_background(&self, bg_scroll_y: f32, mode: BackgroundMode) {
        let bg_w = self.assets.bg_tex.width();
        let bg_h = self.assets.bg_tex.height();
        let sw = screen_width();
        let sh = screen_height();

        match mode {
            BackgroundMode::Fill => {
                // 填充模式：保持比例居中，从上往下滚动
                let scale = (sw / bg_w).min(sh / bg_h);
                let draw_w = bg_w * scale;
                let draw_h = bg_h * scale;
                let draw_x = (sw - draw_w) / 2.0;
                let scroll_offset = bg_scroll_y % draw_h;
                
                // 绘制足够多的副本确保完全覆盖屏幕（从上往下）
                let mut y = -draw_h + scroll_offset;
                while y < sh + draw_h {
                    draw_texture_ex(
                        &self.assets.bg_tex,
                        draw_x,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(draw_w, draw_h)),
                            ..Default::default()
                        },
                    );
                    y += draw_h;
                }
            }
            BackgroundMode::Stretch => {
                // 拉伸模式：拉伸填满，从上往下滚动
                let scroll_offset = bg_scroll_y % sh;
                
                // 绘制足够多的副本确保完全覆盖屏幕（从上往下）
                let mut y = -sh + scroll_offset;
                while y < sh + sh {
                    draw_texture_ex(
                        &self.assets.bg_tex,
                        0.0,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(sw, sh)),
                            ..Default::default()
                        },
                    );
                    y += sh;
                }
            }
            BackgroundMode::Tile => {
                // 平铺模式：重复平铺（从上往下滚动）
                let mut y = -(bg_scroll_y % bg_h) - bg_h;
                while y < sh + bg_h {
                    let mut x = 0.0;
                    while x < sw + bg_w {
                        draw_texture(&self.assets.bg_tex, x, y, WHITE);
                        x += bg_w;
                    }
                    y += bg_h;
                }
            }
        }
    }

    /// 绘制游戏运行中的实体
    pub fn draw_game_scene(&self, game: &Game) {
        self.draw_background(game.bg_scroll_y, DEFAULT_BACKGROUND_MODE);

        // 绘制敌人
        for enemy in game.enemies.iter().filter(|e| e.active) {
            if let Some(tex) = self.assets.enemy_textures.get(&enemy.enemy_type) {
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
            // 血条
            if enemy.hp < enemy.max_hp {
                let bar_y = enemy.y - self.sc.gs(8.0);
                draw_rectangle(enemy.x, bar_y, enemy.w, self.sc.gs(5.0), RED);
                draw_rectangle(
                    enemy.x,
                    bar_y,
                    enemy.w * (enemy.hp as f32 / enemy.max_hp as f32),
                    self.sc.gs(5.0),
                    GREEN,
                );
            }
        }

        // 绘制子弹
        for bullet in game.bullets.iter().filter(|b| b.active) {
            draw_texture_ex(
                &self.assets.bullet_tex,
                bullet.x,
                bullet.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(bullet.w, bullet.h)),
                    ..Default::default()
                },
            );
        }

        // 绘制玩家
        let player_color = if game.player.invincible_timer > 0.0
            && (game.player.invincible_timer * 10.0) as i32 % 2 == 0
        {
            RED
        } else {
            WHITE
        };
        draw_texture_ex(
            &self.assets.player_tex,
            game.player.x,
            game.player.y,
            player_color,
            DrawTextureParams {
                dest_size: Some(vec2(game.player.w, game.player.h)),
                ..Default::default()
            },
        );

        // HUD
        let font_size = self.sc.font_size(30.0);
        draw_text_ex(
            &format!("分数: {}", game.score),
            self.sc.us(10.0),
            self.sc.us(30.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: YELLOW,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("生命: {}", game.player.hp),
            self.sc.us(10.0),
            self.sc.us(65.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: RED,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("勋章: {}", game.medals),
            self.sc.us(10.0),
            self.sc.us(100.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: GOLD,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("武器: {}", game.weapon.weapon_type.name()),
            self.sc.us(10.0),
            self.sc.us(135.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: SKYBLUE,
                ..Default::default()
            },
        );
    }

    pub fn draw_main_menu(&self, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        
        // 标题（使用新的 title 辅助函数）
        self.title("刘子铜飞机大战", screen_height() * 0.25, 60.0, YELLOW);

        // 使用 VBox 布局按钮
        let btn_w = MENU_BUTTON_WIDTH;
        let btn_h = MENU_BUTTON_HEIGHT;
        let menu_width = self.sc.us(btn_w);
        let menu_x = (screen_width() - menu_width) / 2.0;
        
        let mut vbox = VBox::new(menu_x, screen_height() * 0.45, menu_width, self.sc.us(MENU_BUTTON_SPACING));
        
        if self.button(vbox.next_x(menu_width), vbox.next_y(self.sc.us(btn_h)), btn_w, btn_h, "开始游戏") {
            return UiAction::StartGame;
        }
        if self.button(vbox.next_x(menu_width), vbox.next_y(self.sc.us(btn_h)), btn_w, btn_h, "游戏设置") {
            return UiAction::OpenSettings;
        }
        if self.button(vbox.next_x(menu_width), vbox.next_y(self.sc.us(btn_h)), btn_w, btn_h, "退出游戏") {
            return UiAction::Quit;
        }

        UiAction::None
    }

    pub fn draw_settings(&self, settings: &mut GameSettings, bg_scroll_y: f32) -> (UiAction, bool) {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let menu_w = SETTINGS_MENU_WIDTH;
        let menu_h = SETTINGS_MENU_HEIGHT;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.9),
        );

        let mut changed = false;
        let slider_x = x + self.sc.us(20.0);
        changed |= self.slider(
            slider_x,
            y + self.sc.us(100.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.master_volume,
            0.0,
            1.0,
            "主音量",
        );
        changed |= self.slider(
            slider_x,
            y + self.sc.us(170.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.bgm_volume,
            0.0,
            1.0,
            "BGM音量",
        );
        changed |= self.slider(
            slider_x,
            y + self.sc.us(240.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.ui_scale,
            UI_SCALE_MIN,
            UI_SCALE_MAX,
            "界面缩放",
        );

        let mut action = UiAction::None;
        if self.button(
            x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0,
            y + self.sc.us(310.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        (action, changed)
    }

    pub fn draw_pause_menu(&self) -> UiAction {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        let menu_w = PAUSE_MENU_WIDTH;
        let menu_h = PAUSE_MENU_HEIGHT + 70.0;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );

        let btn_x = x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0;
        if self.button(
            btn_x,
            y + self.sc.us(60.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "继续游戏",
        ) {
            return UiAction::Continue;
        }
        if self.button(
            btn_x,
            y + self.sc.us(120.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "商店",
        ) {
            return UiAction::OpenShop;
        }
        if self.button(
            btn_x,
            y + self.sc.us(180.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "游戏设置",
        ) {
            return UiAction::OpenSettings;
        }
        if self.button(
            btn_x,
            y + self.sc.us(240.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
        ) {
            return UiAction::ToMainMenu;
        }

        UiAction::None
    }

    pub fn draw_shop(&self, medals: i32, owned_weapons: &[WeaponType], current_weapon: WeaponType, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let menu_w = SHOP_MENU_WIDTH;
        let menu_h = SHOP_MENU_HEIGHT + 50.0;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.9),
        );

        self.title("商店", y + self.sc.us(30.0), 45.0, GOLD);

        let font_size = self.sc.font_size(30.0);
        draw_text_ex(
            &format!("当前勋章: {}", medals),
            x + self.sc.us(20.0),
            y + self.sc.us(80.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: WHITE,
                ..Default::default()
            },
        );

        let weapons = [WeaponType::Basic, WeaponType::Rapid, WeaponType::Spread];
        let descriptions = ["基础射击", "射速翻倍", "范围打击"];
        let btn_w = self.sc.us(380.0);
        let btn_h = self.sc.us(60.0);
        let start_y = y + self.sc.us(100.0);

        let mut action = UiAction::None;

        for (i, (weapon, desc)) in weapons.iter().zip(descriptions.iter()).enumerate() {
            let weapon_y = start_y + i as f32 * (btn_h + self.sc.us(10.0));
            let owned = owned_weapons.contains(weapon);
            let equipped = current_weapon == *weapon;
            let price = weapon.price();

            let bg_color = if equipped {
                Color::new(0.0, 0.6, 0.0, 1.0)
            } else if owned {
                Color::new(0.2, 0.2, 0.4, 1.0)
            } else if medals >= price {
                Color::new(0.2, 0.2, 0.2, 1.0)
            } else {
                Color::new(0.2, 0.1, 0.1, 1.0)
            };

            draw_rectangle(x + self.sc.us(20.0), weapon_y, btn_w, btn_h, bg_color);
            draw_rectangle_lines(x + self.sc.us(20.0), weapon_y, btn_w, btn_h, self.sc.us(2.0), WHITE);

            let btn_text = if equipped {
                format!("{} ✓ ({})", weapon.name(), desc)
            } else if owned {
                format!("{} [装备] ({})", weapon.name(), desc)
            } else {
                format!("{} [{} 勋章] ({})", weapon.name(), price, desc)
            };

            let text_color = if owned { WHITE } else if medals >= price { YELLOW } else { GRAY };
            draw_text_ex(
                &btn_text,
                x + self.sc.us(30.0),
                weapon_y + btn_h * 0.7,
                TextParams {
                    font: Some(&self.assets.font),
                    font_size: self.sc.font_size(24.0),
                    color: text_color,
                    ..Default::default()
                },
            );

            if is_mouse_button_released(MouseButton::Left) 
                && is_mouse_in_rect(x + self.sc.us(20.0), weapon_y, btn_w, btn_h) {
                if owned {
                    action = UiAction::SwitchWeapon(*weapon);
                } else if medals >= price {
                    action = UiAction::BuyWeapon(*weapon);
                }
            }
        }

        if self.button(
            x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0,
            y + self.sc.us(350.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        action
    }

    pub fn draw_game_over(&self, score: i32, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let menu_w = PAUSE_MENU_WIDTH;
        let menu_h = PAUSE_MENU_HEIGHT;
        let x = (screen_width() - self.sc.us(menu_w)) / 2.0;
        let y = (screen_height() - self.sc.us(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.sc.us(menu_w),
            self.sc.us(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );

        let over_text = "游戏结束";
        let font_size = self.sc.font_size(40.0);
        let dim = measure_text(over_text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            over_text,
            x + (self.sc.us(menu_w) - dim.width) / 2.0,
            y + self.sc.us(40.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: RED,
                ..Default::default()
            },
        );

        let score_text = format!("最终分数: {}", score);
        let s_dim = measure_text(
            &score_text,
            Some(&self.assets.font),
            self.sc.font_size(24.0),
            1.0,
        );
        draw_text_ex(
            &score_text,
            x + (self.sc.us(menu_w) - s_dim.width) / 2.0,
            y + self.sc.us(80.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size: self.sc.font_size(24.0),
                color: YELLOW,
                ..Default::default()
            },
        );

        let btn_x = x + (self.sc.us(menu_w - MENU_BUTTON_WIDTH)) / 2.0;
        if self.button(
            btn_x,
            y + self.sc.us(120.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "再来一场",
        ) {
            return UiAction::StartGame;
        }
        if self.button(
            btn_x,
            y + self.sc.us(180.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
        ) {
            return UiAction::ToMainMenu;
        }

        UiAction::None
    }

    pub fn draw_pause_button(&self) -> bool {
        let btn_size = PAUSE_BTN_SIZE;
        let x = screen_width() - self.sc.us(btn_size + PAUSE_BTN_MARGIN);
        let y = self.sc.us(PAUSE_BTN_MARGIN);

        // 使用自定义样式的按钮
        self.button_with_style(
            x,
            y,
            btn_size,
            btn_size,
            "⏸",
            ButtonStyle {
                bg_color: Color::new(0.0, 0.0, 0.0, 0.5),
                bg_color_hover: Some(Color::new(0.0, 0.0, 0.0, 0.7)),
                border_color: None,
                text_color: WHITE,
                text_size: 30.0,
            },
        )
    }
}