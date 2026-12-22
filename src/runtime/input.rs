use macroquad::input::{
    is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed,
    is_mouse_button_released, mouse_wheel, KeyCode, MouseButton,
};

use crate::runtime::viewport::canvas_mouse_position;

/// 一帧的输入。鼠标与触摸坐标均为画布坐标。
#[derive(Default)]
pub struct FrameInput {
    pub move_x: f32,
    pub move_y: f32,
    pub mouse_position: (f32, f32),
    pub mouse_down: bool,
    pub mouse_pressed: bool,
    pub mouse_released: bool,
    pub mouse_wheel_y: f32,
    pub escape_pressed: bool,
    pub fullscreen_pressed: bool,
}

pub fn capture_frame_input() -> FrameInput {
    let move_x = if is_key_down(KeyCode::A) {
        -1.0
    } else if is_key_down(KeyCode::D) {
        1.0
    } else {
        0.0
    };

    let move_y = if is_key_down(KeyCode::W) {
        -1.0
    } else if is_key_down(KeyCode::S) {
        1.0
    } else {
        0.0
    };

    FrameInput {
        move_x,
        move_y,
        mouse_position: canvas_mouse_position(),
        mouse_down: is_mouse_button_down(MouseButton::Left),
        mouse_pressed: is_mouse_button_pressed(MouseButton::Left),
        mouse_released: is_mouse_button_released(MouseButton::Left),
        mouse_wheel_y: mouse_wheel().1,
        escape_pressed: is_key_pressed(KeyCode::Escape),
        fullscreen_pressed: is_key_pressed(KeyCode::F11),
    }
}
