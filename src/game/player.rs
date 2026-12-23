use macroquad::prelude::*;

use crate::constants::*;
use crate::runtime::FrameInput;

/// 玩家飞机。
pub struct Player {
    pub rect: Rect,
    pub hp: i32,
    pub invincible_timer: f32,
    pub fire_cooldown: f32,
    /// 拖动中时为按下点相对飞机左上角的偏移。
    drag_offset: Option<Vec2>,
}

impl Player {
    /// 创建一名处于初始状态的玩家，位于屏幕底部中央。
    pub fn new() -> Self {
        Self {
            rect: Rect::new(
                (CANVAS.w - PLAYER_W) / 2.0,
                CANVAS.h - PLAYER_H - 20.0,
                PLAYER_W,
                PLAYER_H,
            ),
            hp: PLAYER_INITIAL_HP,
            invincible_timer: 0.0,
            fire_cooldown: 0.0,
            drag_offset: None,
        }
    }

    /// 中弹判定区：只取机身。贴图上方与机翼两侧下方是透明的，
    /// 用整个外框判定会出现“没碰到也扣血”。
    pub fn hitbox(&self) -> Rect {
        let r = &self.rect;
        Rect::new(r.x + r.w * 0.3, r.y + r.h * 0.3, r.w * 0.4, r.h * 0.65)
    }

    pub fn is_dead(&self) -> bool {
        self.hp <= 0
    }

    /// 所有伤害的唯一入口。无敌期间不受伤，返回是否真正受到伤害。
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if self.invincible_timer > 0.0 || self.is_dead() {
            return false;
        }
        self.hp -= amount;
        self.invincible_timer = INVINCIBLE_TIME;
        true
    }

    /// 处理移动（键盘或拖动）并推进计时器。
    pub fn update(&mut self, dt: f32, input: &FrameInput) {
        self.update_movement(dt, input);
        self.fire_cooldown = (self.fire_cooldown - dt).max(0.0);
        self.invincible_timer = (self.invincible_timer - dt).max(0.0);
    }

    fn update_movement(&mut self, dt: f32, input: &FrameInput) {
        let mouse = Vec2::from(input.mouse_position);
        if !input.mouse_down {
            self.drag_offset = None;
        } else if self.drag_offset.is_none() && self.rect.contains(mouse) {
            self.drag_offset = Some(mouse - self.rect.point());
        }

        let position = match self.drag_offset {
            Some(offset) => mouse - offset,
            None => self.position_after(vec2(input.move_x, input.move_y), dt),
        };
        self.rect.move_to(self.clamp_to_canvas(position));
    }

    /// 用键盘沿 `direction` 移动 `time` 秒后的左上角位置。
    /// 斜向与直向速度相同；机器人也用它预判走位。
    pub fn position_after(&self, direction: Vec2, time: f32) -> Vec2 {
        let step = direction.clamp_length_max(1.0) * PLAYER_SPEED * time;
        self.clamp_to_canvas(self.rect.point() + step)
    }

    fn clamp_to_canvas(&self, position: Vec2) -> Vec2 {
        position.clamp(Vec2::ZERO, CANVAS.size() - self.rect.size())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invincibility_blocks_consecutive_damage() {
        let mut player = Player::new();
        assert!(player.take_damage(1));
        assert!(!player.take_damage(1));
        assert_eq!(player.hp, PLAYER_INITIAL_HP - 1);

        player.invincible_timer = 0.0;
        assert!(player.take_damage(1));
        assert_eq!(player.hp, PLAYER_INITIAL_HP - 2);
    }

    #[test]
    fn keyboard_moves_at_same_speed_in_every_direction() {
        for (move_x, move_y) in [(1.0, 0.0), (0.0, -1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let mut player = Player::new();
            let start = player.rect.point();
            let input = FrameInput {
                move_x,
                move_y,
                ..FrameInput::default()
            };
            player.update(0.1, &input);
            let distance = player.rect.point().distance(start);
            assert!((distance - PLAYER_SPEED * 0.1).abs() < 0.01);
        }
    }

    #[test]
    fn dragging_follows_pointer_exactly() {
        let mut player = Player::new();
        let start = player.rect.point();
        let grab = player.rect.center();
        for offset in [Vec2::ZERO, vec2(-150.0, -700.0)] {
            let input = FrameInput {
                mouse_down: true,
                mouse_position: (grab + offset).into(),
                ..FrameInput::default()
            };
            player.update(1.0 / 60.0, &input);
            assert!((player.rect.point() - start - offset).length() < 0.01);
        }
    }
}
