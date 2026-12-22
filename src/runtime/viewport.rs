//! 固定画布与真实窗口之间的映射。
//!
//! 游戏逻辑与界面只使用 [`CANVAS`] 坐标；画布等比缩放后居中放进窗口，
//! 四周留黑。除本模块外，任何代码都不应读取窗口尺寸。

use macroquad::miniquad::window;
use macroquad::prelude::*;

use crate::constants::CANVAS;

/// 画布在窗口中占据的区域（物理像素，左上角为原点）。
pub struct Viewport {
    window_height: f32,
    rect: Rect,
}

impl Viewport {
    /// 当前窗口对应的视口。
    pub fn current() -> Self {
        let (width, height) = window::screen_size();
        Self::fit(width, height)
    }

    /// 在给定尺寸的窗口内取最大的画布区域。
    fn fit(window_width: f32, window_height: f32) -> Self {
        let scale = (window_width / CANVAS.w).min(window_height / CANVAS.h);
        // 对齐到整数像素，避免画面边缘与文字发虚
        let w = (CANVAS.w * scale).round().max(1.0);
        let h = (CANVAS.h * scale).round().max(1.0);
        Self {
            window_height,
            rect: Rect::new(
                ((window_width - w) / 2.0).floor(),
                ((window_height - h) / 2.0).floor(),
                w,
                h,
            ),
        }
    }

    /// 每个画布单位对应的物理像素数。
    pub fn pixels_per_unit(&self) -> f32 {
        self.rect.w / CANVAS.w
    }

    /// 物理像素坐标 → 画布坐标。黑边内的点会落在画布范围之外。
    fn to_canvas(&self, point: Vec2) -> Vec2 {
        (point - self.rect.point()) / self.rect.size() * CANVAS.size()
    }

    /// 之后的绘制都使用画布坐标，超出画布的部分会被裁掉。
    pub fn begin_draw(&self) {
        clear_background(BLACK);
        let r = &self.rect;
        // OpenGL 视口以左下角为原点
        let bottom = self.window_height - r.y - r.h;
        // 高度取负使 y 轴向下，与窗口坐标的习惯一致
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, CANVAS.h, CANVAS.w, -CANVAS.h));
        camera.viewport = Some((r.x as i32, bottom as i32, r.w as i32, r.h as i32));
        set_camera(&camera);
    }
}

/// 鼠标或触摸点的画布坐标。
pub fn canvas_mouse_position() -> (f32, f32) {
    // macroquad 返回的坐标除过 DPI 缩放，这里还原成物理像素
    let position = Vec2::from(mouse_position()) * window::dpi_scale();
    Viewport::current().to_canvas(position).into()
}

/// 窗口与全屏的切换，记住切换前的窗口大小。
#[derive(Default)]
pub struct FullscreenToggle {
    windowed_size: Option<(f32, f32)>,
}

impl FullscreenToggle {
    pub fn toggle(&mut self) {
        match self.windowed_size.take() {
            None => {
                self.windowed_size = Some(window::screen_size());
                window::set_fullscreen(true);
            }
            Some((width, height)) => {
                window::set_fullscreen(false);
                // 引擎退出全屏时不会恢复原来的大小
                window::set_window_size(width as u32, height as u32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 桌面、横屏、各种手机与极小窗口。
    const WINDOWS: [(f32, f32); 7] = [
        (432.0, 960.0),
        (1920.0, 1080.0),
        (2560.0, 1440.0),
        (1080.0, 2400.0),
        (1080.0, 2340.0),
        (1080.0, 2520.0),
        (200.0, 150.0),
    ];

    #[test]
    fn viewport_is_centered_inside_window_and_keeps_aspect() {
        for (w, h) in WINDOWS {
            let r = Viewport::fit(w, h).rect;
            assert!(r.x >= 0.0 && r.y >= 0.0, "{w}x{h}");
            assert!(r.right() <= w && r.bottom() <= h, "{w}x{h}");
            assert!((r.x - (w - r.right())).abs() <= 1.0, "{w}x{h}");
            assert!((r.y - (h - r.bottom())).abs() <= 1.0, "{w}x{h}");
            // 至少有一个方向贴满窗口
            assert!(w - r.w < 1.0 || h - r.h < 1.0, "{w}x{h}");
            // 比例误差不超过取整带来的 1 像素
            assert!((r.h * CANVAS.w / CANVAS.h - r.w).abs() <= 1.0, "{w}x{h}");
        }
    }

    #[test]
    fn canvas_fills_a_9_by_20_phone_exactly() {
        let r = Viewport::fit(1080.0, 2400.0).rect;
        assert_eq!((r.x, r.y, r.w, r.h), (0.0, 0.0, 1080.0, 2400.0));
    }

    #[test]
    fn pointer_maps_to_canvas_corners_and_center() {
        for (w, h) in WINDOWS {
            let viewport = Viewport::fit(w, h);
            let r = viewport.rect;
            for (window_point, canvas_point) in [
                (r.point(), Vec2::ZERO),
                (r.point() + r.size(), CANVAS.size()),
                (r.center(), CANVAS.size() / 2.0),
            ] {
                let mapped = viewport.to_canvas(window_point);
                assert!((mapped - canvas_point).length() < 0.01, "{w}x{h}");
            }
        }
        // 点在左侧黑边上，不会误触画布内的按钮
        let outside = Viewport::fit(1920.0, 1080.0).to_canvas(vec2(100.0, 500.0));
        assert!(outside.x < 0.0);
    }
}
