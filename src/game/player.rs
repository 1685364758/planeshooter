use macroquad::prelude::*;

use crate::constants::*;
use crate::runtime::{FrameInput, LayoutContext};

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
    pub fn new(layout: &LayoutContext) -> Self {
        let w = layout.world(PLAYER_W);
        let h = layout.world(PLAYER_H);
        let screen = layout.screen();
        Self {
            rect: Rect::new(
                (screen.w - w) / 2.0,
                screen.h - h - layout.world(20.0),
                w,
                h,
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
    pub fn update(&mut self, dt: f32, layout: &LayoutContext, input: &FrameInput) {
        self.update_movement(dt, layout, input);
        self.fire_cooldown = (self.fire_cooldown - dt).max(0.0);
        self.invincible_timer = (self.invincible_timer - dt).max(0.0);
    }

    fn update_movement(&mut self, dt: f32, layout: &LayoutContext, input: &FrameInput) {
        let mouse = Vec2::from(input.mouse_position);
        if !input.mouse_down {
            self.drag_offset = None;
        } else if self.drag_offset.is_none() && self.rect.contains(mouse) {
            self.drag_offset = Some(mouse - self.rect.point());
        }

        let position = match self.drag_offset {
            Some(offset) => mouse - offset,
            None => {
                let step = layout.world(PLAYER_SPEED) * dt;
                self.rect.point() + vec2(input.move_x, input.move_y) * step
            }
        };
        let limit = layout.screen().size() - self.rect.size();
        self.rect.move_to(position.clamp(Vec2::ZERO, limit));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invincibility_blocks_consecutive_damage() {
        let mut player = Player::new(&LayoutContext::for_screen(600.0, 900.0, 1.0));
        assert!(player.take_damage(1));
        assert!(!player.take_damage(1));
        assert_eq!(player.hp, PLAYER_INITIAL_HP - 1);

        player.invincible_timer = 0.0;
        assert!(player.take_damage(1));
        assert_eq!(player.hp, PLAYER_INITIAL_HP - 2);
    }
}
