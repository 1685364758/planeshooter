//! 自动玩游戏的机器人。
//!
//! 机器人只读取 [`GameWorld`] 的公开状态，输出与真人相同的 [`FrameInput`]，
//! 并用自己赚到的勋章购物，因此遵守与玩家完全一致的规则。
//! 观战与自动化平衡测试共用同一套逻辑。

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::catalog::{ConsumableType, ShopItemType, SHOP_ITEMS};
use crate::game::world::GameWorld;
use crate::runtime::{FrameInput, LayoutContext};

/// 预演未来时的采样步数。
const LOOKAHEAD_STEPS: usize = 12;
/// 预演中每次被打中的代价，远大于走位代价，保证保命优先。
const HIT_COST: f32 = 1000.0;
/// 比较走位优劣时假设沿该方向移动的时间（秒）。
const POSITION_LOOKAHEAD: f32 = 0.15;

/// 机器人性格，决定躲避与追敌的取舍。
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BotPersonality {
    /// 攻守均衡。
    Veteran,
    /// 靠前追杀，预判短，从不维修。
    Reckless,
    /// 与危险保持更远距离，不急着追敌，活得最久。
    Timid,
}

/// 性格对应的参数（距离为设计像素）。
struct BotTraits {
    /// 预判多久之后的危险（秒）。
    lookahead: f32,
    /// 与危险物保持的额外距离。
    safety_margin: f32,
    /// 对准敌人的意愿。
    aim_weight: f32,
    /// 常驻位置离屏幕底部的距离。
    home_height: f32,
    /// 生命值不高于该值时优先维修，0 表示从不维修。
    repair_hp: i32,
}

impl BotPersonality {
    pub const ALL: [BotPersonality; 3] = [
        BotPersonality::Veteran,
        BotPersonality::Reckless,
        BotPersonality::Timid,
    ];

    pub fn random() -> Self {
        Self::ALL[rand::gen_range(0, Self::ALL.len() as i32) as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            BotPersonality::Veteran => "老油条",
            BotPersonality::Reckless => "莽夫",
            BotPersonality::Timid => "怂包",
        }
    }

    #[rustfmt::skip]
    fn traits(self) -> BotTraits {
        match self {
            BotPersonality::Veteran  => BotTraits { lookahead: 0.5,  safety_margin: 6.0,  aim_weight: 10.0, home_height: 20.0,  repair_hp: 1 },
            BotPersonality::Reckless => BotTraits { lookahead: 0.35, safety_margin: 2.0,  aim_weight: 30.0, home_height: 200.0, repair_hp: 0 },
            BotPersonality::Timid    => BotTraits { lookahead: 0.5,  safety_margin: 10.0, aim_weight: 5.0,  home_height: 20.0,  repair_hp: 1 },
        }
    }

    /// 根据当前局势决定这一帧的移动方向。
    pub fn decide(self, world: &GameWorld, layout: &LayoutContext) -> FrameInput {
        let traits = self.traits();
        let mut best = Vec2::ZERO;
        let mut best_cost = f32::MAX;
        // 原地不动排在最前，代价相同时优先不动，避免无意义的抖动。
        for x in [0.0, -1.0, 1.0] {
            for y in [0.0, -1.0, 1.0] {
                let direction = vec2(x, y);
                let cost = danger_cost(world, layout, &traits, direction)
                    + position_cost(world, layout, &traits, direction);
                if cost < best_cost {
                    best_cost = cost;
                    best = direction;
                }
            }
        }
        FrameInput {
            move_x: best.x,
            move_y: best.y,
            ..FrameInput::default()
        }
    }

    /// 用机器人自己的勋章购物：按性格维修，其余攒着升级武器。
    pub fn shop(self, world: &mut GameWorld) {
        let current_price = world.weapon().current.price();
        let upgrade = SHOP_ITEMS
            .iter()
            .filter_map(|item| match item {
                ShopItemType::Weapon(weapon) if weapon.price() > current_price => Some(*weapon),
                _ => None,
            })
            .filter(|weapon| weapon.price() <= world.medals())
            .max_by_key(|weapon| weapon.price());

        if world.player().hp <= self.traits().repair_hp {
            world.try_buy_consumable(ConsumableType::RepairKit);
        } else if let Some(weapon) = upgrade {
            world.try_buy_weapon(weapon);
        }
    }
}

/// 沿 `direction` 移动 `time` 秒后玩家的位置。
fn player_rect_after(
    world: &GameWorld,
    layout: &LayoutContext,
    direction: Vec2,
    time: f32,
) -> Rect {
    let rect = world.player().rect;
    let limit = layout.screen().size() - rect.size();
    let moved = rect.point() + direction * layout.world(PLAYER_SPEED) * time;
    let position = moved.clamp(Vec2::ZERO, limit);
    Rect::new(position.x, position.y, rect.w, rect.h)
}

fn expand(rect: Rect, margin: f32) -> Rect {
    Rect::new(
        rect.x - margin,
        rect.y - margin,
        rect.w + margin * 2.0,
        rect.h + margin * 2.0,
    )
}

/// 预演一小段未来，累计被子弹或敌机碰到的代价，越早发生代价越高。
fn danger_cost(
    world: &GameWorld,
    layout: &LayoutContext,
    traits: &BotTraits,
    direction: Vec2,
) -> f32 {
    let margin = layout.world(traits.safety_margin);
    let hitbox = world.player().hitbox();
    let hitbox_offset = hitbox.point() - world.player().rect.point();

    let mut cost = 0.0;
    for step in 1..=LOOKAHEAD_STEPS {
        let progress = step as f32 / LOOKAHEAD_STEPS as f32;
        let time = traits.lookahead * progress;
        let body = player_rect_after(world, layout, direction, time);
        let hit_zone = expand(
            Rect::new(
                body.x + hitbox_offset.x,
                body.y + hitbox_offset.y,
                hitbox.w,
                hitbox.h,
            ),
            margin,
        );
        let ram_zone = expand(body, margin);

        let bullets = world
            .enemy_bullets()
            .iter()
            .filter(|b| b.rect.offset(b.velocity * time).overlaps(&hit_zone))
            .count();
        let enemies = world
            .enemies()
            .iter()
            .filter(|e| e.rect.offset(e.velocity() * time).overlaps(&ram_zone))
            .count();
        cost += (bullets + enemies) as f32 * HIT_COST * (1.0 - 0.8 * progress);
    }
    cost
}

/// 走位代价：偏离最靠前的敌人、偏离常驻高度都会增加代价。
fn position_cost(
    world: &GameWorld,
    layout: &LayoutContext,
    traits: &BotTraits,
    direction: Vec2,
) -> f32 {
    let screen = layout.screen();
    let rect = player_rect_after(world, layout, direction, POSITION_LOOKAHEAD);
    let target_x = world
        .enemies()
        .iter()
        .filter(|enemy| enemy.rect.bottom() < world.player().rect.top())
        .max_by(|a, b| a.rect.y.total_cmp(&b.rect.y))
        .map_or(screen.center().x, |enemy| enemy.rect.center().x);
    let home_y = screen.h - rect.h - layout.world(traits.home_height);

    (rect.center().x - target_x).abs() / screen.w * traits.aim_weight
        + (rect.y - home_y).abs() / screen.h * 20.0
}
