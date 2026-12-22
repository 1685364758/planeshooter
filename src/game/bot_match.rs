use crate::constants::BOT_MATCH_RESTART_DELAY;
use crate::game::bot::BotPersonality;
use crate::game::world::GameWorld;
use crate::runtime::LayoutContext;

/// 观战可选的倍速。
const SPEEDS: [u32; 3] = [1, 2, 4];

/// 一场机器人对局。持有独立的 [`GameWorld`]，
/// 分数、勋章与武器都只存在于这里，与玩家的数据没有任何联系。
pub struct BotMatch {
    world: GameWorld,
    personality: BotPersonality,
    speed_index: usize,
    /// 对局结束后距离下一局的时间，对局进行中为 `None`。
    restart_timer: Option<f32>,
}

impl BotMatch {
    pub fn new(layout: &LayoutContext, personality: BotPersonality) -> Self {
        Self {
            world: GameWorld::new(layout),
            personality,
            speed_index: 0,
            restart_timer: None,
        }
    }

    pub fn world(&self) -> &GameWorld {
        &self.world
    }

    pub fn personality(&self) -> BotPersonality {
        self.personality
    }

    pub fn speed(&self) -> u32 {
        SPEEDS[self.speed_index]
    }

    /// 切换到下一档倍速。
    pub fn cycle_speed(&mut self) {
        self.speed_index = (self.speed_index + 1) % SPEEDS.len();
    }

    /// 对局结束时返回距离下一局的秒数，进行中返回 `None`。
    pub fn restart_countdown(&self) -> Option<f32> {
        self.restart_timer
    }

    /// 观战用：按倍速推进一帧，结束后倒计时并自动换一个机器人重新开局。
    pub fn update(&mut self, dt: f32, layout: &LayoutContext) {
        if let Some(timer) = &mut self.restart_timer {
            *timer -= dt;
            if *timer <= 0.0 {
                *self = Self {
                    speed_index: self.speed_index,
                    ..Self::new(layout, BotPersonality::random())
                };
            }
            return;
        }
        // 倍速靠多次推进实现，而不是放大 dt，避免子弹一步跨过目标。
        for _ in 0..self.speed() {
            if self.step(dt, layout) {
                self.restart_timer = Some(BOT_MATCH_RESTART_DELAY);
                break;
            }
        }
    }

    /// 推进一步游戏逻辑，返回 `true` 表示机器人阵亡。不依赖窗口，可用于自动化模拟。
    pub fn step(&mut self, dt: f32, layout: &LayoutContext) -> bool {
        self.personality.shop(&mut self.world);
        let input = self.personality.decide(&self.world, layout);
        self.world.update_background(dt, layout);
        self.world.update_playing(dt, layout, &input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::PLAYER_INITIAL_HP;
    use crate::game::WeaponType;
    use crate::runtime::FrameInput;

    const DT: f32 = 1.0 / 60.0;
    const TIME_LIMIT: f32 = 1200.0;

    fn layout() -> LayoutContext {
        LayoutContext::for_screen(600.0, 900.0, 1.0)
    }

    /// 无界面跑完一局，返回存活秒数与结束时的对局。
    fn run(personality: BotPersonality) -> (f32, BotMatch) {
        let layout = layout();
        let mut game = BotMatch::new(&layout, personality);
        let mut time = 0.0;
        while time < TIME_LIMIT {
            time += DT;
            if game.step(DT, &layout) {
                break;
            }
        }
        (time, game)
    }

    fn median<T: PartialOrd + Copy>(values: &mut [T]) -> T {
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        values[values.len() / 2]
    }

    #[test]
    fn every_personality_clearly_outlives_an_idle_player() {
        const RUNS: usize = 7;
        let layout = layout();
        let mut idle: Vec<f32> = (0..RUNS)
            .map(|_| {
                let mut world = GameWorld::new(&layout);
                let mut time = 0.0;
                while !world.update_playing(DT, &layout, &FrameInput::default()) {
                    time += DT;
                }
                time
            })
            .collect();
        let idle = median(&mut idle);
        for personality in BotPersonality::ALL {
            let mut times: Vec<f32> = (0..RUNS).map(|_| run(personality).0).collect();
            assert!(median(&mut times) > idle * 1.5, "{personality:?}");
        }
    }

    #[test]
    fn bot_stays_on_screen_and_never_overspends() {
        let layout = layout();
        for personality in BotPersonality::ALL {
            let mut game = BotMatch::new(&layout, personality);
            for _ in 0..60 * 120 {
                let finished = game.step(DT, &layout);
                let rect = game.world().player().rect;
                assert!(rect.x >= 0.0 && rect.right() <= 600.0);
                assert!(rect.y >= 0.0 && rect.bottom() <= 900.0);
                assert!(game.world().medals() >= 0);
                if finished {
                    break;
                }
            }
        }
    }

    #[test]
    fn next_match_starts_from_scratch_but_keeps_speed() {
        let layout = layout();
        let (_, mut game) = run(BotPersonality::Veteran);
        game.cycle_speed();
        game.restart_timer = Some(BOT_MATCH_RESTART_DELAY);
        game.update(BOT_MATCH_RESTART_DELAY / 2.0, &layout);
        assert!(game.restart_countdown().is_some());
        game.update(BOT_MATCH_RESTART_DELAY, &layout);

        assert!(game.restart_countdown().is_none());
        assert_eq!(game.speed(), 2);
        let world = game.world();
        assert_eq!((world.score(), world.kills(), world.medals()), (0, 0, 0));
        assert_eq!(world.player().hp, PLAYER_INITIAL_HP);
        assert_eq!(world.weapon().owned, [WeaponType::Basic]);
    }

    /// 平衡性基准：调整数值后运行，查看各性格的中位数表现。
    /// `cargo test bot_benchmark -- --ignored --nocapture`
    #[test]
    #[ignore = "耗时较长，仅在调整平衡时手动运行"]
    fn bot_benchmark() {
        const RUNS: usize = 60;
        println!("性格\t存活秒(10%/50%/90%)\t击杀\t分数\t最高连杀\t拥有武器数(平均)");
        for personality in BotPersonality::ALL {
            let (mut times, mut kills, mut scores, mut combos) = (vec![], vec![], vec![], vec![]);
            let mut weapons = 0;
            for _ in 0..RUNS {
                let (time, game) = run(personality);
                let world = game.world();
                times.push(time);
                kills.push(world.kills());
                scores.push(world.score());
                combos.push(world.max_combo());
                weapons += world.weapon().owned.len();
            }
            let mid = median(&mut times);
            println!(
                "{}\t{:.0}/{:.0}/{:.0}\t{}\t{}\t{}\t{:.1}",
                personality.name(),
                times[RUNS / 10],
                mid,
                times[RUNS * 9 / 10],
                median(&mut kills),
                median(&mut scores),
                median(&mut combos),
                weapons as f32 / RUNS as f32,
            );
        }
    }
}
