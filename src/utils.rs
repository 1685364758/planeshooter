//! 工具函数模块
//! 存放仍然跨模块复用的小型纯函数。

/// 检测任意点是否在矩形区域内
pub fn is_point_in_rect(px: f32, py: f32, x: f32, y: f32, width: f32, height: f32) -> bool {
    px >= x && px <= x + width && py >= y && py <= y + height
}
