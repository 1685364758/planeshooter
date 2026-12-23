//! 商店界面：完整列出全部商品，点击购买或装备。

use macroquad::prelude::*;

use super::{menu_buttons_height, Ui};
use crate::constants::*;
use crate::game::{GameWorld, ShopItemType, SHOP_ITEMS};
use crate::ui::UiAction;

const PANEL_WIDTH: f32 = 450.0;
/// 商品列表上方（标题与勋章）的高度。
const HEADER_HEIGHT: f32 = 100.0;
const ROW_HEIGHT: f32 = 70.0;
const ROW_SPACING: f32 = 10.0;

/// 一行商品的显示内容，以及点击后的操作（买不起或已装备时为 `None`）。
struct ShopRow {
    name: &'static str,
    description: &'static str,
    status: String,
    bg_color: Color,
    text_color: Color,
    action: UiAction,
}

impl ShopRow {
    fn new(item: ShopItemType, game: &GameWorld) -> Self {
        match item {
            ShopItemType::Weapon(weapon) => {
                let (name, description) = (weapon.name(), weapon.description());
                if game.weapon().current == weapon {
                    Self {
                        name,
                        description,
                        status: "✓ 已装备".to_owned(),
                        bg_color: Color::new(0.0, 0.6, 0.0, 1.0),
                        text_color: WHITE,
                        action: UiAction::None,
                    }
                } else if game.weapon().owns(weapon) {
                    Self {
                        name,
                        description,
                        status: "装备".to_owned(),
                        bg_color: Color::new(0.2, 0.2, 0.4, 1.0),
                        text_color: WHITE,
                        action: UiAction::SwitchWeapon(weapon),
                    }
                } else {
                    let buy = UiAction::BuyWeapon(weapon);
                    Self::for_sale(name, description, weapon.price(), game.medals(), buy)
                }
            }
            ShopItemType::Consumable(consumable) => {
                let row = Self::for_sale(
                    consumable.name(),
                    consumable.description(),
                    consumable.price(),
                    game.medals(),
                    UiAction::BuyConsumable(consumable),
                );
                // 消耗品可反复购买，用青色和“/次”与一次性买断的武器区分。
                Self {
                    status: format!("{}/次", row.status),
                    bg_color: if row.action == UiAction::None {
                        Color::new(0.04, 0.17, 0.19, 1.0)
                    } else {
                        Color::new(0.0, 0.4, 0.45, 1.0)
                    },
                    ..row
                }
            }
        }
    }

    /// 需要花勋章购买的商品，买不起时变灰且不可点击。
    fn for_sale(
        name: &'static str,
        description: &'static str,
        price: i32,
        medals: i32,
        buy: UiAction,
    ) -> Self {
        let (bg_color, text_color, action) = if medals >= price {
            (Color::new(0.2, 0.2, 0.2, 1.0), YELLOW, buy)
        } else {
            (Color::new(0.2, 0.1, 0.1, 1.0), GRAY, UiAction::None)
        };
        Self {
            name,
            description,
            status: format!("{price} 勋章"),
            bg_color,
            text_color,
            action,
        }
    }
}

impl Ui<'_> {
    /// 绘制商店界面。面板高度由商品数量决定，所有商品始终可见。
    pub fn draw_shop(&self, game: &GameWorld) -> UiAction {
        self.draw_background(game.bg_scroll_y(), DEFAULT_BACKGROUND_MODE);

        let buttons_y = HEADER_HEIGHT + SHOP_ITEMS.len() as f32 * (ROW_HEIGHT + ROW_SPACING);
        let panel = self.draw_centered_panel(
            PANEL_WIDTH,
            buttons_y + menu_buttons_height(1) + PANEL_PADDING,
            0.9,
        );
        let left = panel.x + self.layout.ui(PANEL_PADDING);

        self.centered_text("商店", panel.y + self.layout.ui(50.0), 45.0, GOLD);
        self.text(
            &format!("当前勋章: {}", game.medals()),
            left,
            panel.y + self.layout.ui(85.0),
            26.0,
            WHITE,
        );

        let mut action = UiAction::None;
        for (i, item) in SHOP_ITEMS.into_iter().enumerate() {
            let row = ShopRow::new(item, game);
            let row_y = HEADER_HEIGHT + i as f32 * (ROW_HEIGHT + ROW_SPACING);
            let rect = Rect::new(
                left,
                panel.y + self.layout.ui(row_y),
                self.layout.ui(PANEL_WIDTH - PANEL_PADDING * 2.0),
                self.layout.ui(ROW_HEIGHT),
            );
            if self.draw_shop_row(&row, rect) {
                action = row.action;
            }
        }

        let back = [("返回", UiAction::Back)];
        match self.menu_buttons(panel.y + self.layout.ui(buttons_y), &back) {
            UiAction::None => action,
            back => back,
        }
    }

    /// 绘制一行商品：左侧名称与说明，右侧价格或装备状态。返回是否被点击。
    fn draw_shop_row(&self, row: &ShopRow, rect: Rect) -> bool {
        let border = self.layout.ui(2.0);
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, row.bg_color);
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, border, WHITE);

        let left = rect.x + self.layout.ui(12.0);
        let name_y = rect.y + self.layout.ui(32.0);
        let description_y = rect.y + self.layout.ui(58.0);
        self.text(row.name, left, name_y, 26.0, row.text_color);
        self.text(row.description, left, description_y, 20.0, LIGHTGRAY);

        let status_size = 24.0;
        let status_w = self.text_width(&row.status, status_size);
        let status_x = rect.right() - self.layout.ui(12.0) - status_w;
        self.text(&row.status, status_x, name_y, status_size, row.text_color);

        self.input.mouse_released && self.is_hovered(rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::WeaponType;

    #[test]
    fn row_actions_follow_ownership_and_medals() {
        let game = GameWorld::new(); // 0 勋章，只有基础武器
        for item in SHOP_ITEMS {
            assert_eq!(ShopRow::new(item, &game).action, UiAction::None);
        }

        let sale = |medals| {
            let buy = UiAction::BuyWeapon(WeaponType::Rapid);
            ShopRow::for_sale("", "", 10, medals, buy).action
        };
        assert_eq!(sale(9), UiAction::None);
        assert_eq!(sale(10), UiAction::BuyWeapon(WeaponType::Rapid));
    }

    #[test]
    fn panel_fits_canvas_at_maximum_ui_scale() {
        let rows = SHOP_ITEMS.len() as f32 * (ROW_HEIGHT + ROW_SPACING);
        let height = HEADER_HEIGHT + rows + menu_buttons_height(1) + PANEL_PADDING;
        assert!(PANEL_WIDTH * UI_SCALE_MAX <= CANVAS.w);
        assert!(height * UI_SCALE_MAX <= CANVAS.h);
    }

    #[test]
    fn owned_weapon_can_be_equipped() {
        let mut game = GameWorld::new();
        game.grant_medals(WeaponType::Rapid.price());
        assert!(game.try_buy_weapon(WeaponType::Rapid));

        let row = |weapon| ShopRow::new(ShopItemType::Weapon(weapon), &game).action;
        assert_eq!(row(WeaponType::Rapid), UiAction::None);
        assert_eq!(
            row(WeaponType::Basic),
            UiAction::SwitchWeapon(WeaponType::Basic)
        );
    }
}
