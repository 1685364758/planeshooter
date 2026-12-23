//! UI 渲染模块：组合控件（`widgets`）绘制各个菜单（`menus`）、商店（`shop`）、游戏画面（`scene`）与机器人观战（`spectate`）。

mod menus;
mod scene;
mod shop;
mod spectate;
mod widgets;

pub use widgets::{ButtonStyle, UiAction};

use std::ops::RangeInclusive;

use macroquad::prelude::*;

use crate::constants::*;
use crate::runtime::{draw_text_ex, measure_text, Assets, FrameInput, LayoutContext, TextParams};

/// `count` 个菜单按钮竖排的总高度（设计尺寸），用于计算面板高度。
fn menu_buttons_height(count: usize) -> f32 {
    let count = count as f32;
    count * MENU_BUTTON_HEIGHT + (count - 1.0) * MENU_BUTTON_SPACING
}

/// UI 渲染器：持有布局、资源与当前帧输入的不可变引用。
pub struct Ui<'a> {
    pub(crate) layout: &'a LayoutContext,
    pub(crate) assets: &'a Assets,
    pub(crate) input: &'a FrameInput,
}

impl<'a> Ui<'a> {
    pub fn new(layout: &'a LayoutContext, assets: &'a Assets, input: &'a FrameInput) -> Self {
        Self {
            layout,
            assets,
            input,
        }
    }

    /// 鼠标或手指是否位于 `rect` 内。
    fn is_hovered(&self, rect: Rect) -> bool {
        rect.contains(self.input.mouse_position.into())
    }

    /// 在屏幕中心绘制一个半透明底框，返回其范围。
    pub fn draw_centered_panel(&self, design_w: f32, design_h: f32, bg_alpha: f32) -> Rect {
        let w = self.layout.ui(design_w);
        let h = self.layout.ui(design_h);
        let x = (CANVAS.w - w) / 2.0;
        let y = (CANVAS.h - h) / 2.0;
        draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, bg_alpha));
        Rect::new(x, y, w, h)
    }

    /// 绘制一行文字，`y` 为文字底部。
    pub fn text(&self, text: &str, x: f32, y: f32, design_size: f32, color: Color) {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: &self.assets.font,
                font_size: self.layout.ui(design_size),
                color,
            },
        );
    }

    /// 文字绘制后的宽度。
    pub fn text_width(&self, text: &str, design_size: f32) -> f32 {
        measure_text(text, &self.assets.font, self.layout.ui(design_size))
    }

    /// 绘制水平居中于屏幕的一行文字。
    pub fn centered_text(&self, text: &str, y: f32, design_size: f32, color: Color) {
        let x = (CANVAS.w - self.text_width(text, design_size)) / 2.0;
        self.text(text, x, y, design_size, color);
    }

    /// 从 `y` 开始竖排一列居中的菜单按钮，返回被点击的那个对应的操作。
    pub fn menu_buttons(&self, y: f32, entries: &[(&str, UiAction)]) -> UiAction {
        let x = (CANVAS.w - self.layout.ui(MENU_BUTTON_WIDTH)) / 2.0;
        let mut action = UiAction::None;
        for (i, (text, entry_action)) in entries.iter().enumerate() {
            let offset = (MENU_BUTTON_HEIGHT + MENU_BUTTON_SPACING) * i as f32;
            if self.button(
                x,
                y + self.layout.ui(offset),
                MENU_BUTTON_WIDTH,
                MENU_BUTTON_HEIGHT,
                text,
                ButtonStyle::default(),
            ) {
                action = *entry_action;
            }
        }
        action
    }

    /// 绘制按钮并返回是否被点击。文字过长时自动缩小字号。
    pub fn button(
        &self,
        x: f32,
        y: f32,
        design_w: f32,
        design_h: f32,
        text: &str,
        style: ButtonStyle,
    ) -> bool {
        let rect = Rect::new(x, y, self.layout.ui(design_w), self.layout.ui(design_h));
        let hovered = self.is_hovered(rect);

        let bg_color = style
            .bg_color_hover
            .filter(|_| hovered)
            .unwrap_or(style.bg_color);
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg_color);
        if let Some(border_color) = style.border_color {
            let border = self.layout.ui(2.0);
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, border, border_color);
        }

        let max_text_w = rect.w - self.layout.ui(16.0);
        let shrink = (max_text_w / self.text_width(text, style.text_size)).min(1.0);
        let text_size = style.text_size * shrink;
        self.text(
            text,
            rect.x + (rect.w - self.text_width(text, text_size)) / 2.0,
            rect.y + (rect.h + self.layout.ui(text_size)) / 2.0,
            text_size,
            style.text_color,
        );

        hovered && self.input.mouse_released
    }

    /// 带标签的滑动条：标签在上方，百分比在右侧，拖动时直接修改 `value`。
    pub fn slider(
        &self,
        x: f32,
        y: f32,
        label: &str,
        value: &mut f32,
        range: RangeInclusive<f32>,
    ) {
        let (min, max) = range.into_inner();
        let rect = Rect::new(
            x,
            y,
            self.layout.ui(SLIDER_WIDTH),
            self.layout.ui(SLIDER_HEIGHT),
        );

        self.text(label, x, y - self.layout.ui(10.0), 24.0, WHITE);
        draw_rectangle(x, y, rect.w, rect.h, GRAY);
        let fill_ratio = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        draw_rectangle(x, y, rect.w * fill_ratio, rect.h, SKYBLUE);
        draw_rectangle_lines(x, y, rect.w, rect.h, self.layout.ui(2.0), WHITE);
        self.text(
            &format!("{:.0}%", *value * 100.0),
            rect.right() + self.layout.ui(10.0),
            y + rect.h * 0.8,
            20.0,
            WHITE,
        );

        if self.input.mouse_down && self.is_hovered(rect) {
            let ratio = (self.input.mouse_position.0 - x) / rect.w;
            *value = min + ratio.clamp(0.0, 1.0) * (max - min);
        }
    }

    /// 绘制滚动背景。
    pub fn draw_background(&self, bg_scroll_y: f32, mode: BackgroundMode) {
        let bg_w = self.assets.bg_tex.width();
        let bg_h = self.assets.bg_tex.height();
        let sw = CANVAS.w;
        let sh = CANVAS.h;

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

    /// 绘制右上角的暂停按钮。
    pub fn draw_pause_button(&self) -> bool {
        let btn_size = PAUSE_BTN_SIZE;
        let x = CANVAS.w - self.layout.ui(btn_size + PAUSE_BTN_MARGIN);
        let y = self.layout.ui(PAUSE_BTN_MARGIN);

        self.button(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_column_height_excludes_trailing_spacing() {
        assert_eq!(menu_buttons_height(1), MENU_BUTTON_HEIGHT);
        assert_eq!(
            menu_buttons_height(3),
            MENU_BUTTON_HEIGHT * 3.0 + MENU_BUTTON_SPACING * 2.0
        );
    }
}
