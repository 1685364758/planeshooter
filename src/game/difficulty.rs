//! 难度曲线：完全由本局击杀数决定，随击杀数平滑上升。

use macroquad::prelude::*;

use crate::game::EnemyType;

/// 难度走到一半所需的击杀数。越大，难度爬升越慢。
const HALFWAY_KILLS: f32 = 80.0;
/// 新敌人解锁后，经过多少击杀达到完整出现权重。
const RAMP_KILLS: f32 = 30.0;
/// 新敌人刚解锁时的权重比例。
const INITIAL_WEIGHT_RATIO: f32 = 0.25;
/// 从该击杀数起敌人血量开始成长。此前靠新敌人与射速提升难度，不为难基础武器。
const HP_GROWTH_START: u32 = 60;
/// 每多击杀这么多敌人，敌人血量增加一倍基础值。
const HP_GROWTH_KILLS: f32 = 100.0;
/// 开局的刷怪间隔范围（秒）。
const SPAWN_INTERVAL: (f32, f32) = (0.5, 1.5);

/// 敌人的出现规则。
pub struct SpawnRule {
    /// 击杀数达到该值后才会出现。
    pub unlock_kills: u32,
    /// 完整出现权重（相对于其他敌人）。
    pub weight: f32,
}

pub struct Difficulty {
    kills: u32,
}

impl Difficulty {
    pub fn new(kills: u32) -> Self {
        Self { kills }
    }

    /// 难度进度：开局为 0，一直上升、逐渐逼近但不会达到 1，
    /// 因此游戏总在变难，而各项倍率不会失控。
    fn progress(&self) -> f32 {
        let kills = self.kills as f32;
        kills / (kills + HALFWAY_KILLS)
    }

    /// 刷怪间隔倍率：1.0 → 0.45。
    fn spawn_interval_factor(&self) -> f32 {
        1.0 - 0.55 * self.progress()
    }

    /// 敌人移动速度倍率：1.0 → 1.4。
    pub fn enemy_speed_factor(&self) -> f32 {
        1.0 + 0.4 * self.progress()
    }

    /// 按难度放大敌人的基础血量。唯一没有上限的一项：
    /// 玩家火力可以靠商店大幅提升，血量不跟着涨后期就没有压力。
    pub fn scale_hp(&self, base: i32) -> i32 {
        let growth = self.kills.saturating_sub(HP_GROWTH_START) as f32 / HP_GROWTH_KILLS;
        (base as f32 * (1.0 + growth)).round() as i32
    }

    /// 敌人射击间隔倍率：1.2 → 0.6。
    pub fn fire_interval_factor(&self) -> f32 {
        1.2 - 0.6 * self.progress()
    }

    /// 敌弹速度倍率：1.0 → 1.35。
    pub fn bullet_speed_factor(&self) -> f32 {
        1.0 + 0.35 * self.progress()
    }

    /// 随机决定距离下一次刷怪的时间（秒）。
    pub fn next_spawn_delay(&self) -> f32 {
        rand::gen_range(SPAWN_INTERVAL.0, SPAWN_INTERVAL.1) * self.spawn_interval_factor()
    }

    /// 当前难度下某种敌人的出现权重，未解锁时为 0。
    fn spawn_weight(&self, enemy_type: EnemyType) -> f32 {
        let rule = enemy_type.spawn_rule();
        if self.kills < rule.unlock_kills {
            return 0.0;
        }
        if rule.unlock_kills == 0 {
            return rule.weight;
        }
        let ramp = ((self.kills - rule.unlock_kills) as f32 / RAMP_KILLS).min(1.0);
        rule.weight * (INITIAL_WEIGHT_RATIO + (1.0 - INITIAL_WEIGHT_RATIO) * ramp)
    }

    /// 按权重随机挑选下一个敌人。
    pub fn pick_enemy(&self) -> EnemyType {
        let total: f32 = EnemyType::ALL.iter().map(|t| self.spawn_weight(*t)).sum();
        let mut roll = rand::gen_range(0.0, total);
        for enemy_type in EnemyType::ALL {
            let weight = self.spawn_weight(enemy_type);
            if roll < weight {
                return enemy_type;
            }
            roll -= weight;
        }
        EnemyType::Raider
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_only_spawns_enemies_that_never_shoot() {
        for kills in 0..15 {
            let difficulty = Difficulty::new(kills);
            for _ in 0..500 {
                let enemy_type = difficulty.pick_enemy();
                assert!(matches!(enemy_type, EnemyType::Raider | EnemyType::Bruiser));
                assert!(enemy_type.attack().is_none());
            }
        }
    }

    #[test]
    fn every_enemy_appears_once_unlocked() {
        for enemy_type in EnemyType::ALL {
            let difficulty = Difficulty::new(enemy_type.spawn_rule().unlock_kills);
            assert!((0..5000).any(|_| difficulty.pick_enemy() == enemy_type));
        }
    }

    #[test]
    fn difficulty_strictly_increases_with_kills() {
        for kills in 0..1000 {
            let (now, next) = (Difficulty::new(kills), Difficulty::new(kills + 1));
            assert!(next.spawn_interval_factor() < now.spawn_interval_factor());
            assert!(next.fire_interval_factor() < now.fire_interval_factor());
            assert!(next.enemy_speed_factor() > now.enemy_speed_factor());
            assert!(next.bullet_speed_factor() > now.bullet_speed_factor());
            assert!(next.scale_hp(5) >= now.scale_hp(5));
        }
        assert_eq!(Difficulty::new(0).scale_hp(5), 5);
        assert_eq!(Difficulty::new(160).scale_hp(5), 10);
    }
}
