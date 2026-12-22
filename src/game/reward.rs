//! 击杀奖励：分数、勋章、连杀加成，以及敌人位置上的奖励飘字。

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::enemy::EnemyType;

/// 一次击杀获得的奖励。
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Reward {
    pub score: i32,
    pub medals: i32,
}

impl Reward {
    /// 计算第 `combo` 连杀的奖励。连杀没有上限：
    /// 每多一连杀，分数加成 +10%；每满 `COMBO_MEDAL_STEP` 连杀额外给 1 枚勋章。
    fn roll(enemy_type: EnemyType, combo: u32) -> Self {
        let stats = enemy_type.stats();
        let dropped = rand::gen_range(0.0, 1.0) < stats.drop_chance;
        let milestone = combo % COMBO_MEDAL_STEP == 0;
        Self {
            score: stats.score + stats.score * combo_bonus_percent(combo) / 100,
            medals: i32::from(dropped) + i32::from(milestone),
        }
    }
}

/// 第 `combo` 连杀的分数加成百分比，首杀为 0。
fn combo_bonus_percent(combo: u32) -> i32 {
    combo.saturating_sub(1) as i32 * COMBO_BONUS_PERCENT
}

/// 第 `combo` 连杀后的时限（秒）：连杀越高越短，逐渐逼近但不会低于下限。
fn combo_window(combo: u32) -> f32 {
    let extra = combo.saturating_sub(1) as f32;
    let ratio = COMBO_WINDOW_HALFWAY / (COMBO_WINDOW_HALFWAY + extra);
    COMBO_WINDOW_MIN + (COMBO_WINDOW_START - COMBO_WINDOW_MIN) * ratio
}

/// 连杀计数：在时限内继续击杀则累加，超时或受伤则中断。
#[derive(Default)]
pub struct Combo {
    count: u32,
    timer: f32,
}

impl Combo {
    pub fn count(&self) -> u32 {
        self.count
    }

    /// 当前连杀的分数加成百分比。
    pub fn bonus_percent(&self) -> i32 {
        combo_bonus_percent(self.count)
    }

    /// 剩余时间占当前时限的比例，0.0 ~ 1.0。
    pub fn time_ratio(&self) -> f32 {
        self.timer / combo_window(self.count)
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn update(&mut self, dt: f32) {
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.reset();
        }
    }

    fn hit(&mut self) -> u32 {
        self.count += 1;
        self.timer = combo_window(self.count);
        self.count
    }
}

/// 在敌人被击杀处上浮并淡出的奖励飘字。
pub struct RewardPopup {
    pub position: Vec2,
    pub reward: Reward,
    age: f32,
}

impl RewardPopup {
    /// 动画进度，0.0（刚出现）~ 1.0（消失）。
    pub fn progress(&self) -> f32 {
        (self.age / REWARD_POPUP_TIME).min(1.0)
    }
}

/// 分数、击杀数、勋章与连杀，击杀结算的唯一入口。
#[derive(Default)]
pub struct Tally {
    pub score: i32,
    pub kills: u32,
    pub medals: i32,
    pub combo: Combo,
    /// 本局达到过的最高连杀。
    pub max_combo: u32,
    popups: Vec<RewardPopup>,
}

impl Tally {
    /// 开始新一局时的状态，只保留勋章。
    pub fn next_run(&self) -> Self {
        Self {
            medals: self.medals,
            ..Self::default()
        }
    }

    pub fn popups(&self) -> &[RewardPopup] {
        &self.popups
    }

    /// 结算一次击杀（子弹击杀与撞死敌人共用），并在 `position` 显示奖励。
    pub fn record_kill(&mut self, enemy_type: EnemyType, position: Vec2) {
        let combo = self.combo.hit();
        let reward = Reward::roll(enemy_type, combo);
        self.max_combo = self.max_combo.max(combo);
        self.kills += 1;
        self.score += reward.score;
        self.medals += reward.medals;
        self.popups.push(RewardPopup {
            position,
            reward,
            age: 0.0,
        });
    }

    /// 推进连杀时限与飘字动画。
    pub fn update(&mut self, dt: f32) {
        self.combo.update(dt);
        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|popup| popup.age < REWARD_POPUP_TIME);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_bonus_grows_without_limit() {
        let score = |combo| Reward::roll(EnemyType::Raider, combo).score;
        assert_eq!(score(1), 10);
        assert_eq!(score(2), 11);
        assert_eq!(score(11), 20);
        assert_eq!(score(1001), 1010);
    }

    #[test]
    fn combo_milestone_always_grants_extra_medal() {
        for _ in 0..200 {
            let medals = |combo| Reward::roll(EnemyType::Raider, combo).medals;
            assert!(medals(COMBO_MEDAL_STEP) >= 1);
            assert!(medals(COMBO_MEDAL_STEP * 50) >= 1);
            assert!(medals(COMBO_MEDAL_STEP + 1) <= 1);
        }
    }

    #[test]
    fn combo_expires_after_window_and_each_kill_refreshes_it() {
        let mut tally = Tally::default();
        for expected in 1..=3 {
            tally.record_kill(EnemyType::Raider, Vec2::ZERO);
            assert_eq!(tally.combo.count(), expected);
            assert_eq!(tally.combo.time_ratio(), 1.0);
            tally.update(combo_window(expected) * 0.9);
        }
        tally.update(combo_window(3) * 0.2);
        assert_eq!(tally.combo.count(), 0);
        assert_eq!(tally.max_combo, 3);
    }

    #[test]
    fn combo_window_shrinks_but_never_below_minimum() {
        assert_eq!(combo_window(1), COMBO_WINDOW_START);
        for combo in 1..1000 {
            assert!(combo_window(combo + 1) < combo_window(combo));
            assert!(combo_window(combo) > COMBO_WINDOW_MIN);
        }
        assert!(combo_window(u32::MAX) >= COMBO_WINDOW_MIN);
    }

    #[test]
    fn popup_matches_reward_and_disappears() {
        let mut tally = Tally::default();
        tally.record_kill(EnemyType::Bruiser, vec2(30.0, 40.0));
        let popup = &tally.popups()[0];
        assert_eq!(popup.position, vec2(30.0, 40.0));
        assert_eq!(popup.reward.score, tally.score);
        assert_eq!(popup.reward.medals, tally.medals);
        tally.update(REWARD_POPUP_TIME);
        assert!(tally.popups().is_empty());
    }
}
