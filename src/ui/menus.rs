//! 各个游戏界面的绘制：主菜单、暂停、设置、商店、游戏结束。

use super::Ui;
use macroquad::prelude::*;

use crate::constants::*;
use crate::game::{GameSettings, ShopItemType, WeaponType, SHOP_ITEMS};
use crate::runtime::{draw_text_ex, measure_text, TextParams};
use crate::ui::{ButtonStyle, ScrollView, ScrollViewState, UiAction, VBox};

impl<'a> Ui<'a> {
    /// 绘制主菜单界面并返回用户的操作结果。
    pub fn draw_main_menu(&self, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);

        self.title("刘子铜飞机大战", screen_height() * 0.25, 60.0, YELLOW);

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
        // 文字较长，缩小字号以免超出按钮
        if self.button_with_style(
            vbox.next_x(menu_width),
            vbox.next_y(self.layout.ui(btn_h)),
            btn_w,
            btn_h,
            "Bot vs. 刘子铜",
            ButtonStyle {
                text_size: 26.0,
                ..ButtonStyle::default()
            },
        ) {
            return UiAction::StartSpectate;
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

    /// 绘制设置界面并处理参数修改。返回用户的操作结果，音量由上层统一同步。
    pub fn draw_settings(&self, settings: &mut GameSettings, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);

        let (x, y, w, _h) = self.draw_centered_panel(SETTINGS_MENU_WIDTH, SETTINGS_MENU_HEIGHT, 0.9);

        let slider_x = x + self.layout.ui(20.0);
        self.slider(
            slider_x,
            y + self.layout.ui(50.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.master_volume,
            0.0,
            1.0,
            "主音量",
        );
        self.slider(
            slider_x,
            y + self.layout.ui(110.0),
            SLIDER_WIDTH,
            SLIDER_HEIGHT,
            &mut settings.bgm_volume,
            0.0,
            1.0,
            "BGM音量",
        );
        self.slider(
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
            x + (w - self.layout.ui(MENU_BUTTON_WIDTH)) / 2.0,
            y + self.layout.ui(310.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        action
    }

    /// 绘制暂停菜单。
    pub fn draw_pause_menu(&self) -> UiAction {
        // 整屏变暗
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        let (x, y, w, _h) = self.draw_centered_panel(PAUSE_MENU_WIDTH, PAUSE_MENU_HEIGHT + 70.0, 0.8);

        let btn_x = x + (w - self.layout.ui(MENU_BUTTON_WIDTH)) / 2.0;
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

    /// 绘制商店界面，支持商品列表滚动、购买和装备切换。
    pub fn draw_shop(
        &self,
        medals: i32,
        owned_weapons: &[WeaponType],
        current_weapon: WeaponType,
        bg_scroll_y: f32,
        scroll_state: &mut ScrollViewState,
    ) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let (x, y, w, h) = self.draw_centered_panel(SHOP_MENU_WIDTH, SHOP_MENU_HEIGHT + 50.0, 0.9);

        self.title("商店", y + self.layout.ui(30.0), 45.0, GOLD);

        let font_size = self.layout.font_size(30.0);
        draw_text_ex(
            &format!("当前勋章: {}", medals),
            x + self.layout.ui(20.0),
            y + self.layout.ui(80.0),
            TextParams {
                font: &self.assets.font,
                font_size,
                color: WHITE,
            },
        );

        let scroll_view_x = x + self.layout.ui(20.0);
        let scroll_view_y = y + self.layout.ui(100.0);
        let scroll_view_w = w - self.layout.ui(40.0);
        let scroll_view_h = h - self.layout.ui(180.0);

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

                        let text_color = if owned { WHITE } else if medals >= price { YELLOW } else { GRAY };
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

                draw_rectangle(scroll_view.x(), item_y_visible, btn_w, item_h, bg_color);
                draw_rectangle_lines(
                    scroll_view.x(),
                    item_y_visible,
                    btn_w,
                    item_h,
                    self.layout.ui(2.0),
                    WHITE,
                );

                draw_text_ex(
                    &btn_text,
                    scroll_view.x() + self.layout.ui(10.0),
                    item_y_visible + item_h * 0.7,
                    TextParams {
                        font: &self.assets.font,
                        font_size: self.layout.font_size(24.0),
                        color: text_color,
                    },
                );

                if self.input.mouse_released
                    && self.is_mouse_in_rect(scroll_view.x(), item_y_visible, btn_w, item_h)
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
            x + (w - self.layout.ui(MENU_BUTTON_WIDTH)) / 2.0,
            y + h - self.layout.ui(MENU_BUTTON_HEIGHT + 20.0),
            MENU_BUTTON_WIDTH,
            MENU_BUTTON_HEIGHT,
            "返回",
        ) {
            action = UiAction::Back;
        }

        action
    }

    /// 绘制游戏结束界面。
    pub fn draw_game_over(&self, score: i32, bg_scroll_y: f32) -> UiAction {
        self.draw_background(bg_scroll_y, DEFAULT_BACKGROUND_MODE);
        let (x, y, w, _h) = self.draw_centered_panel(PAUSE_MENU_WIDTH, PAUSE_MENU_HEIGHT, 0.8);

        let over_text = "游戏结束";
        let font_size = self.layout.font_size(40.0);
        let over_w = measure_text(over_text, &self.assets.font, font_size);
        draw_text_ex(
            over_text,
            x + (w - over_w) / 2.0,
            y + self.layout.ui(40.0),
            TextParams {
                font: &self.assets.font,
                font_size,
                color: RED,
            },
        );

        let score_text = format!("最终分数: {}", score);
        let score_w = measure_text(&score_text, &self.assets.font, self.layout.font_size(24.0));
        draw_text_ex(
            &score_text,
            x + (w - score_w) / 2.0,
            y + self.layout.ui(80.0),
            TextParams {
                font: &self.assets.font,
                font_size: self.layout.font_size(24.0),
                color: YELLOW,
            },
        );

        let btn_x = x + (w - self.layout.ui(MENU_BUTTON_WIDTH)) / 2.0;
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
}
