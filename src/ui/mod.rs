//! UI 渲染模块
//! 存放所有与界面显示相关的绘制函数

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::{ConsumableType, GameSettings, GameWorld, ShopItemType, WeaponType, SHOP_ITEMS};
use crate::runtime::{Assets, FrameInput, LayoutContext};
use crate::utils::is_point_in_rect;

/// 垂直布局辅助器
struct VBox {
    x: f32,
    width: f32,
    spacing: f32,
    current_y: f32,
}

impl VBox {
    /// 创建一个新的垂直布局容器
    fn new(x: f32, y: f32, width: f32, spacing: f32) -> Self {
        Self {
            x,
            width,
            spacing,
            current_y: y,
        }
    }

    /// 计算下一个元素的 x 坐标
    fn next_x(&self, element_width: f32) -> f32 {
        self.x + (self.width - element_width) / 2.0
    }

    /// 获取当前 y 坐标并前进
    fn next_y(&mut self, element_height: f32) -> f32 {
        let y = self.current_y;
        self.current_y += element_height + self.spacing;
        y
    }
}

/// 滚动视图状态
pub struct ScrollViewState {
    pub scroll_offset: f32,
    is_dragging: bool,
    drag_start_y: f32,
    drag_start_offset: f32,
}

impl ScrollViewState {
    /// 创建默认的滚动状态
    pub fn new() -> Self {
        Self {
            scroll_offset: 0.0,
            is_dragging: false,
            drag_start_y: 0.0,
            drag_start_offset: 0.0,
        }
    }
}

/// 滚动视图控件（无状态，只提供计算和渲染函数）
pub struct ScrollView {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    content_height: f32,
}

impl ScrollView {
    /// 创建滚动视图配置
    pub fn new(x: f32, y: f32, width: f32, height: f32, content_height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            content_height,
        }
    }

    /// 处理输入并更新滚动状态
    pub fn handle_input(
        &self,
        state: &mut ScrollViewState,
        layout: &LayoutContext,
        input: &FrameInput,
    ) {
        let (_mx, my) = input.mouse_position;

        let scrollbar_x = self.x + self.width - layout.ui(SCROLLBAR_WIDTH);
        let scrollbar_y = self.y;
        let scrollbar_w = layout.ui(SCROLLBAR_WIDTH);
        let scrollbar_h = self.height;

        if input.mouse_pressed {
            if is_point_in_rect(
                input.mouse_position.0,
                input.mouse_position.1,
                scrollbar_x,
                scrollbar_y,
                scrollbar_w,
                scrollbar_h,
            ) {
                state.is_dragging = true;
                state.drag_start_y = my;
                state.drag_start_offset = state.scroll_offset;
            }
        }

        if input.mouse_released {
            state.is_dragging = false;
        }

        if state.is_dragging {
            let delta_y = my - state.drag_start_y;
            let scroll_ratio = if self.content_height > self.height {
                self.content_height / self.height
            } else {
                1.0
            };
            state.scroll_offset = (state.drag_start_offset + delta_y * scroll_ratio)
                .clamp(0.0, (self.content_height - self.height).max(0.0));
        }

        if is_point_in_rect(
            input.mouse_position.0,
            input.mouse_position.1,
            self.x,
            self.y,
            self.width,
            self.height,
        ) {
            state.scroll_offset = (state.scroll_offset - input.mouse_wheel_y * 30.0)
                .clamp(0.0, (self.content_height - self.height).max(0.0));
        }
    }

    /// 绘制滚动条
    pub fn draw_scrollbar(&self, state: &ScrollViewState, layout: &LayoutContext) {
        if self.content_height <= self.height {
            return;
        }

        let scrollbar_x = self.x + self.width - layout.ui(SCROLLBAR_WIDTH);
        let scrollbar_y = self.y;
        let scrollbar_w = layout.ui(SCROLLBAR_WIDTH);
        let scrollbar_h = self.height;

        draw_rectangle(
            scrollbar_x,
            scrollbar_y,
            scrollbar_w,
            scrollbar_h,
            Color::new(0.1, 0.1, 0.1, 0.8),
        );

        let thumb_height = (self.height / self.content_height * self.height)
            .max(layout.ui(SCROLLBAR_THUMB_MIN_HEIGHT));
        let max_offset = (self.content_height - self.height).max(0.0);
        let thumb_travel = (self.height - thumb_height).max(0.0);
        let thumb_y = scrollbar_y
            + if max_offset > 0.0 {
                state.scroll_offset / max_offset * thumb_travel
            } else {
                0.0
            };

        draw_rectangle(
            scrollbar_x,
            thumb_y,
            scrollbar_w,
            thumb_height,
            Color::new(0.5, 0.5, 0.5, 1.0),
        );
    }

    /// 检查内容是否在可见区域内
    pub fn is_visible(&self, state: &ScrollViewState, content_y: f32, content_height: f32) -> bool {
        content_y + content_height > state.scroll_offset
            && content_y < state.scroll_offset + self.height
    }

    /// 获取可见区域的y坐标（考虑滚动偏移）
    pub fn visible_y(&self, state: &ScrollViewState, content_y: f32) -> f32 {
        self.y + content_y - state.scroll_offset
    }
}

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
    BuyConsumable(ConsumableType),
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
    layout: &'a LayoutContext,
    assets: &'a Assets,
    input: &'a FrameInput,
}

impl<'a> Ui<'a> {
    /// 创建 UI 渲染器实例
    pub fn new(layout: &'a LayoutContext, assets: &'a Assets, input: &'a FrameInput) -> Self {
        Self {
            layout,
            assets,
            input,
        }
    }

    fn is_mouse_in_rect(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        is_point_in_rect(
            self.input.mouse_position.0,
            self.input.mouse_position.1,
            x,
            y,
            width,
            height,
        )
    }

    /// 绘制居中标题文本
    pub fn title(&self, text: &str, y: f32, design_size: f32, color: Color) {
        let font_size = self.layout.font_size(design_size);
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
        let w = self.layout.ui(design_w);
        let h = self.layout.ui(design_h);
        let hovered = self.is_mouse_in_rect(x, y, w, h);

        let bg_color = style
            .bg_color_hover
            .filter(|_| hovered)
            .unwrap_or(style.bg_color);

        draw_rectangle(x, y, w, h, bg_color);
        if let Some(border_color) = style.border_color {
            draw_rectangle_lines(x, y, w, h, self.layout.ui(2.0), border_color);
        }

        let font_size = self.layout.font_size(style.text_size);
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

        hovered && self.input.mouse_released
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
        let w = self.layout.ui(design_w);
        let h = self.layout.ui(design_h);

        let label_size = self.layout.font_size(24.0);
        draw_text_ex(
            label,
            x,
            y - self.layout.ui(10.0),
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
        draw_rectangle_lines(x, y, w, h, self.layout.ui(2.0), WHITE);

        let val_text = format!("{:.0}%", *value * 100.0);
        draw_text_ex(
            &val_text,
            x + w + self.layout.ui(10.0),
            y + h * 0.8,
            TextParams {
                font: Some(&self.assets.font),
                font_size: self.layout.font_size(20.0),
                color: WHITE,
                ..Default::default()
            },
        );

        if self.input.mouse_down && self.is_mouse_in_rect(x, y, w, h) {
            let (mx, _) = self.input.mouse_position;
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
    /// 绘制游戏运行时的实际场景（背景、敌人、玩家、HUD）
    pub fn draw_game_scene(&self, game: &GameWorld) {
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
                let bar_y = enemy.y - self.layout.world(8.0);
                draw_rectangle(enemy.x, bar_y, enemy.w, self.layout.world(5.0), RED);
                draw_rectangle(
                    enemy.x,
                    bar_y,
                    enemy.w * (enemy.hp as f32 / enemy.max_hp as f32),
                    self.layout.world(5.0),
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
        let font_size = self.layout.font_size(30.0);
        draw_text_ex(
            &format!("分数: {}", game.score),
            self.layout.ui(10.0),
            self.layout.ui(30.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: YELLOW,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("生命: {}", game.player.hp),
            self.layout.ui(10.0),
            self.layout.ui(65.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: RED,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("勋章: {}", game.medals),
            self.layout.ui(10.0),
            self.layout.ui(100.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: GOLD,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("武器: {}", game.weapon.current.name()),
            self.layout.ui(10.0),
            self.layout.ui(135.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: SKYBLUE,
                ..Default::default()
            },
        );
    }

    /// 绘制主菜单界面并返回用户的操作结果
    pub fn draw_main_menu(&self, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);

        // 标题（使用新的 title 辅助函数）
        self.title("刘子铜飞机大战", screen_height() * 0.25, 60.0, YELLOW);

        // 使用 VBox 布局按钮
        let btn_w = MENU_BUTTON_WIDTH;
        let btn_h = MENU_BUTTON_HEIGHT;
        let menu_width = self.layout.ui(btn_w);
        let menu_x = (screen_width() - menu_width) / 2.0;

        let mut vbox = VBox::new(
            menu_x,
            screen_height() * 0.45,
            menu_width,
            self.layout.ui(MENU_BUTTON_SPACING),
        );

        if self.button(
            vbox.next_x(menu_width),
            vbox.next_y(self.layout.ui(btn_h)),
            btn_w,
            btn_h,
            "开始游戏",
        ) {
            return UiAction::StartGame;
        }
        if self.button(
            vbox.next_x(menu_width),
            vbox.next_y(self.layout.ui(btn_h)),
            btn_w,
            btn_h,
            "游戏设置",
        ) {
            return UiAction::OpenSettings;
        }
        if self.button(
            vbox.next_x(menu_width),
            vbox.next_y(self.layout.ui(btn_h)),
            btn_w,
            btn_h,
            "退出游戏",
        ) {
            return UiAction::Quit;
        }

        UiAction::None
    }

    /// 绘制设置界面并处理参数修改
    pub fn draw_settings(&self, settings: &mut GameSettings, bg_scroll_y: f32) -> (UiAction, bool) {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let menu_w = SETTINGS_MENU_WIDTH;
        let menu_h = SETTINGS_MENU_HEIGHT;
        let x = (screen_width() - self.layout.ui(menu_w)) / 2.0;
        let y = (screen_height() - self.layout.ui(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.layout.ui(menu_w),
            self.layout.ui(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.9),
        );

        let mut changed = false;
        let slider_x = x + self.layout.ui(20.0);
        changed |= self.slider(
            slider_x,
            y + self.layout.ui(50.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.master_volume,
            0.0,
            1.0,
            "主音量",
        );
        changed |= self.slider(
            slider_x,
            y + self.layout.ui(110.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.bgm_volume,
            0.0,
            1.0,
            "BGM音量",
        );
        changed |= self.slider(
            slider_x,
            y + self.layout.ui(170.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.ui_scale,
            UI_SCALE_MIN,
            UI_SCALE_MAX,
            "界面缩放",
        );

        let mut action = UiAction::None;
        if self.button(
            x + (self.layout.ui(menu_w - MENU_BUTTON_WIDTH)) / 2.0,
            y + self.layout.ui(310.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        (action, changed)
    }

    /// 绘制暂停菜单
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
        let x = (screen_width() - self.layout.ui(menu_w)) / 2.0;
        let y = (screen_height() - self.layout.ui(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.layout.ui(menu_w),
            self.layout.ui(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );

        let btn_x = x + (self.layout.ui(menu_w - MENU_BUTTON_WIDTH)) / 2.0;
        if self.button(
            btn_x,
            y + self.layout.ui(60.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "继续游戏",
        ) {
            return UiAction::Continue;
        }
        if self.button(
            btn_x,
            y + self.layout.ui(120.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "商店",
        ) {
            return UiAction::OpenShop;
        }
        if self.button(
            btn_x,
            y + self.layout.ui(180.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "游戏设置",
        ) {
            return UiAction::OpenSettings;
        }
        if self.button(
            btn_x,
            y + self.layout.ui(240.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
        ) {
            return UiAction::ToMainMenu;
        }

        UiAction::None
    }

    /// 绘制商店界面，支持商品列表滚动、购买和装备切换
    pub fn draw_shop(
        &self,
        medals: i32,
        owned_weapons: &[WeaponType],
        current_weapon: WeaponType,
        bg_scroll_y: f32,
        scroll_state: &mut ScrollViewState,
    ) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let menu_w = SHOP_MENU_WIDTH;
        let menu_h = SHOP_MENU_HEIGHT + 50.0;
        let x = (screen_width() - self.layout.ui(menu_w)) / 2.0;
        let y = (screen_height() - self.layout.ui(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.layout.ui(menu_w),
            self.layout.ui(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.9),
        );

        self.title("商店", y + self.layout.ui(30.0), 45.0, GOLD);

        let font_size = self.layout.font_size(30.0);
        draw_text_ex(
            &format!("当前勋章: {}", medals),
            x + self.layout.ui(20.0),
            y + self.layout.ui(80.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size,
                color: WHITE,
                ..Default::default()
            },
        );

        let scroll_view_x = x + self.layout.ui(20.0);
        let scroll_view_y = y + self.layout.ui(100.0);
        let scroll_view_w = self.layout.ui(menu_w) - self.layout.ui(40.0);
        let scroll_view_h = self.layout.ui(menu_h) - self.layout.ui(180.0);

        let items = SHOP_ITEMS;
        let item_h = self.layout.ui(SHOP_ITEM_HEIGHT);
        let item_spacing = self.layout.ui(SHOP_ITEM_SPACING);
        let content_height = items.len() as f32 * (item_h + item_spacing) - item_spacing;

        let scroll_view = ScrollView::new(
            scroll_view_x,
            scroll_view_y,
            scroll_view_w,
            scroll_view_h,
            content_height,
        );
        scroll_view.handle_input(scroll_state, self.layout, self.input);

        let mut action = UiAction::None;
        let btn_w = scroll_view_w - self.layout.ui(SCROLLBAR_WIDTH + SCROLLBAR_PADDING);

        for (i, item) in items.iter().enumerate() {
            let item_y_content = i as f32 * (item_h + item_spacing);

            if scroll_view.is_visible(scroll_state, item_y_content, item_h) {
                let item_y_visible = scroll_view.visible_y(scroll_state, item_y_content);
                let price = item.price();

                let (bg_color, btn_text, text_color) = match item {
                    ShopItemType::Weapon(weapon) => {
                        let owned = owned_weapons.contains(weapon);
                        let equipped = current_weapon == *weapon;

                        let bg_color = if equipped {
                            Color::new(0.0, 0.6, 0.0, 1.0)
                        } else if owned {
                            Color::new(0.2, 0.2, 0.4, 1.0)
                        } else if medals >= price {
                            Color::new(0.2, 0.2, 0.2, 1.0)
                        } else {
                            Color::new(0.2, 0.1, 0.1, 1.0)
                        };

                        let btn_text = if equipped {
                            format!("{} ✓ ({})", weapon.name(), weapon.description())
                        } else if owned {
                            format!("{} [装备] ({})", weapon.name(), weapon.description())
                        } else {
                            format!(
                                "{} [{} 勋章] ({})",
                                weapon.name(),
                                price,
                                weapon.description()
                            )
                        };

                        let text_color = if owned {
                            WHITE
                        } else if medals >= price {
                            YELLOW
                        } else {
                            GRAY
                        };
                        (bg_color, btn_text, text_color)
                    }
                    ShopItemType::Consumable(consumable) => {
                        let bg_color = if medals >= price {
                            Color::new(0.3, 0.2, 0.1, 1.0)
                        } else {
                            Color::new(0.2, 0.1, 0.1, 1.0)
                        };

                        let btn_text = format!(
                            "{} [{} 勋章] ({})",
                            consumable.name(),
                            price,
                            consumable.description()
                        );
                        let text_color = if medals >= price { GOLD } else { GRAY };
                        (bg_color, btn_text, text_color)
                    }
                };

                draw_rectangle(scroll_view.x, item_y_visible, btn_w, item_h, bg_color);
                draw_rectangle_lines(
                    scroll_view.x,
                    item_y_visible,
                    btn_w,
                    item_h,
                    self.layout.ui(2.0),
                    WHITE,
                );

                draw_text_ex(
                    &btn_text,
                    scroll_view.x + self.layout.ui(10.0),
                    item_y_visible + item_h * 0.7,
                    TextParams {
                        font: Some(&self.assets.font),
                        font_size: self.layout.font_size(24.0),
                        color: text_color,
                        ..Default::default()
                    },
                );

                if self.input.mouse_released
                    && self.is_mouse_in_rect(scroll_view.x, item_y_visible, btn_w, item_h)
                {
                    match item {
                        ShopItemType::Weapon(weapon) => {
                            let owned = owned_weapons.contains(weapon);
                            if owned {
                                action = UiAction::SwitchWeapon(*weapon);
                            } else if medals >= price {
                                action = UiAction::BuyWeapon(*weapon);
                            }
                        }
                        ShopItemType::Consumable(consumable) => {
                            if medals >= price {
                                action = UiAction::BuyConsumable(*consumable);
                            }
                        }
                    }
                }
            }
        }

        scroll_view.draw_scrollbar(scroll_state, self.layout);

        if self.button(
            x + (self.layout.ui(menu_w - MENU_BUTTON_WIDTH)) / 2.0,
            y + self.layout.ui(menu_h) - self.layout.ui(MENU_BUTTON_HEIGHT + 20.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        action
    }

    /// 绘制游戏结束界面
    pub fn draw_game_over(&self, score: i32, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let menu_w = PAUSE_MENU_WIDTH;
        let menu_h = PAUSE_MENU_HEIGHT;
        let x = (screen_width() - self.layout.ui(menu_w)) / 2.0;
        let y = (screen_height() - self.layout.ui(menu_h)) / 2.0;

        draw_rectangle(
            x,
            y,
            self.layout.ui(menu_w),
            self.layout.ui(menu_h),
            Color::new(0.0, 0.0, 0.0, 0.8),
        );

        let over_text = "游戏结束";
        let font_size = self.layout.font_size(40.0);
        let dim = measure_text(over_text, Some(&self.assets.font), font_size, 1.0);
        draw_text_ex(
            over_text,
            x + (self.layout.ui(menu_w) - dim.width) / 2.0,
            y + self.layout.ui(40.0),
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
            self.layout.font_size(24.0),
            1.0,
        );
        draw_text_ex(
            &score_text,
            x + (self.layout.ui(menu_w) - s_dim.width) / 2.0,
            y + self.layout.ui(80.0),
            TextParams {
                font: Some(&self.assets.font),
                font_size: self.layout.font_size(24.0),
                color: YELLOW,
                ..Default::default()
            },
        );

        let btn_x = x + (self.layout.ui(menu_w - MENU_BUTTON_WIDTH)) / 2.0;
        if self.button(
            btn_x,
            y + self.layout.ui(120.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "再来一场",
        ) {
            return UiAction::StartGame;
        }
        if self.button(
            btn_x,
            y + self.layout.ui(180.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回主菜单",
        ) {
            return UiAction::ToMainMenu;
        }

        UiAction::None
    }

    /// 绘制右上角的暂停按钮
    pub fn draw_pause_button(&self) -> bool {
        let btn_size = PAUSE_BTN_SIZE;
        let x = screen_width() - self.layout.ui(btn_size + PAUSE_BTN_MARGIN);
        let y = self.layout.ui(PAUSE_BTN_MARGIN);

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
