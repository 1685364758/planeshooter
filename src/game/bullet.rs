use macroquad::prelude::*;

/// 单颗子弹。敌我子弹共用此类型，由所在的 [`BulletPool`] 区分阵营。
pub struct Bullet {
    pub rect: Rect,
    pub velocity: Vec2,
}

/// 有数量上限的子弹集合，达到上限后新子弹会被丢弃。
/// 玩家与敌人各持有一个，互不抢占名额。
pub struct BulletPool {
    bullets: Vec<Bullet>,
    capacity: usize,
}

impl BulletPool {
    pub fn new(capacity: usize) -> Self {
        Self {
            bullets: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn as_slice(&self) -> &[Bullet] {
        &self.bullets
    }

    pub fn clear(&mut self) {
        self.bullets.clear();
    }

    /// 以 `rect` 为初始位置，朝每个角度各发射一颗子弹。
    pub fn fire(&mut self, rect: Rect, speed: f32, angles: impl Iterator<Item = f32>) {
        let free = self.capacity - self.bullets.len();
        self.bullets.extend(angles.take(free).map(|angle| Bullet {
            rect,
            velocity: Vec2::from_angle(angle) * speed,
        }));
    }

    /// 移动所有子弹，并移除飞出屏幕的。
    pub fn update(&mut self, dt: f32, screen: Rect) {
        for bullet in &mut self.bullets {
            bullet.rect = bullet.rect.offset(bullet.velocity * dt);
        }
        self.bullets.retain(|bullet| bullet.rect.overlaps(&screen));
    }

    /// 移除并报告一颗命中 `target` 的子弹。
    pub fn take_hit(&mut self, target: &Rect) -> bool {
        let hit = self.bullets.iter().position(|b| b.rect.overlaps(target));
        if let Some(index) = hit {
            self.bullets.swap_remove(index);
        }
        hit.is_some()
    }
}

/// 以 `center` 为中心、在总张角 `spread` 内均匀分布的 `count` 个角度（弧度）。
pub fn fan_angles(center: f32, count: usize, spread: f32) -> impl Iterator<Item = f32> {
    let gaps = count.saturating_sub(1) as f32;
    let step = if count > 1 { spread / gaps } else { 0.0 };
    (0..count).map(move |i| center + (i as f32 - gaps / 2.0) * step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_is_symmetric_and_spans_full_spread() {
        let angles: Vec<f32> = fan_angles(1.0, 5, 0.8).collect();
        assert_eq!(angles.len(), 5);
        assert!((angles[0] - 0.6).abs() < 1e-5);
        assert!((angles[2] - 1.0).abs() < 1e-5);
        assert!((angles[4] - 1.4).abs() < 1e-5);
        assert_eq!(fan_angles(1.0, 1, 0.8).collect::<Vec<_>>(), [1.0]);
    }

    #[test]
    fn pool_never_exceeds_capacity() {
        let mut pool = BulletPool::new(3);
        pool.fire(Rect::new(0.0, 0.0, 1.0, 1.0), 1.0, fan_angles(0.0, 5, 1.0));
        assert_eq!(pool.as_slice().len(), 3);
    }
}
