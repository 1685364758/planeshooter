//! 通用 UI 控件：垂直布局、滚动视图、按钮样式与 UI 动作枚举。
//! 这些类型不依赖 `Ui`，可独立复用。

use macroquad::prelude::*;

use crate::constants::{SCROLLBAR_THUMB_MIN_HEIGHT, SCROLLBAR_WIDTH};
use crate::game::{ConsumableType, WeaponType};
use crate::runtime::{FrameInput, LayoutContext};
use crate::utils::is_point_in_rect;

/// 垂直布局辅助器：按固定间距依次向下排布元素，并在容器宽度内自动居中。
pub struct VBox {
    x: f32,
    width: f32,
    spacing: f32,
    current_y: f32,
}

impl VBox {
    pub fn new(x: f32, y: f32, width: f32, spacing: f32) -> Self {
        Self {
            x,
            width,
            spacing,
            current_y: y,
        }
    }

    /// 计算下一个元素的 x 坐标（在容器宽度内居中）。
    pub fn next_x(&self, element_width: f32) -> f32 {
        self.x + (self.width - element_width) / 2.0
    }

    /// 取出当前 y 坐标并前进到下一行。
    pub fn next_y(&mut self, element_height: f32) -> f32 {
        let y = self.current_y;
        self.current_y += element_height + self.spacing;
        y
    }
}

/// 滚动视图状态：滚动偏移、是否正在拖拽等。
pub struct ScrollViewState {
    pub scroll_offset: f32,
    is_dragging: bool,
    drag_start_y: f32,
    drag_start_offset: f32,
}

impl ScrollViewState {
    pub fn new() -> Self {
        Self {
            scroll_offset: 0.0,
            is_dragging: false,
            drag_start_y: 0.0,
            drag_start_offset: 0.0,
        }
    }
}

/// 滚动视图：无状态控件，只提供输入处理、滚动条绘制与可见性计算。
pub struct ScrollView {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    content_height: f32,
}

impl ScrollView {
    pub fn new(x: f32, y: f32, width: f32, height: f32, content_height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            content_height,
        }
    }

    /// 视图左上角的 x 坐标（供外部绘制内容项使用）。
    pub fn x(&self) -> f32 {
        self.x
    }

    /// 内容可滚动的最大偏移量。
    fn max_offset(&self) -> f32 {
        (self.content_height - self.height).max(0.0)
    }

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

        if input.mouse_pressed
            && is_point_in_rect(
                input.mouse_position.0,
                input.mouse_position.1,
                scrollbar_x,
                scrollbar_y,
                scrollbar_w,
                scrollbar_h,
            )
        {
            state.is_dragging = true;
            state.drag_start_y = my;
            state.drag_start_offset = state.scroll_offset;
        }

        if input.mouse_released {
            state.is_dragging = false;
        }

        if state.is_dragging {
            // 拖拽滚动条：把鼠标位移按“内容/视口”比例映射到滚动量。
            let scroll_ratio = if self.content_height > self.height {
                self.content_height / self.height
            } else {
                1.0
            };
            state.scroll_offset = (state.drag_start_offset + (my - state.drag_start_y) * scroll_ratio)
                .clamp(0.0, self.max_offset());
        }

        // 在视图区域内滚动滚轮也可滚动内容。
        if is_point_in_rect(
            input.mouse_position.0,
            input.mouse_position.1,
            self.x,
            self.y,
            self.width,
            self.height,
        ) {
            state.scroll_offset =
                (state.scroll_offset - input.mouse_wheel_y * 30.0).clamp(0.0, self.max_offset());
        }
    }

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
        let max_offset = self.max_offset();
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

    /// 内容区域某一段当前是否落在可见视口内。
    pub fn is_visible(&self, state: &ScrollViewState, content_y: f32, content_height: f32) -> bool {
        content_y + content_height > state.scroll_offset
            && content_y < state.scroll_offset + self.height
    }

    /// 把内容坐标转换为考虑滚动偏移后的屏幕 y 坐标。
    pub fn visible_y(&self, state: &ScrollViewState, content_y: f32) -> f32 {
        self.y + content_y - state.scroll_offset
    }
}

/// 按钮样式配置。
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

/// UI 动作：把界面上的点击/选择事件回传给主循环。
pub enum UiAction {
    None,
    StartGame,
    StartSpectate,
    CycleSpeed,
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
