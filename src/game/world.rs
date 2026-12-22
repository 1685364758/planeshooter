use std::f32::consts::FRAC_PI_2;

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::bullet::{fan_angles, Bullet, BulletPool};
use crate::game::difficulty::Difficulty;
use crate::game::enemy::Enemy;
use crate::game::inventory::WeaponInventory;
use crate::game::player::Player;
use crate::game::reward::{Combo, RewardPopup, Tally};
use crate::game::{ConsumableType, WeaponType};
use crate::runtime::{FrameInput, LayoutContext};

/// 游戏世界：持有所有实体与本局数据，负责推进规则。
/// 字段对外私有，UI 通过只读访问器读取，购买逻辑通过 `try_*` 方法修改。
pub struct GameWorld {
    player: Player,
    player_bullets: BulletPool,
    enemies: Vec<Enemy>,
    enemy_bullets: BulletPool,
    tally: Tally,
    bg_scroll_y: f32,
    enemy_spawn_timer: f32,
    weapon: WeaponInventory,
}

impl GameWorld {
    pub fn new(layout: &LayoutContext) -> Self {
        Self {
            player: Player::new(layout),
            player_bullets: BulletPool::new(MAX_PLAYER_BULLETS),
            enemies: Vec::with_capacity(MAX_ENEMIES),
            enemy_bullets: BulletPool::new(MAX_ENEMY_BULLETS),
            tally: Tally::default(),
            bg_scroll_y: 0.0,
            enemy_spawn_timer: 0.0,
            weapon: WeaponInventory::new(),
        }
    }

    /// 开始新一局：难度随击杀数一起归零。
    /// 勋章与已购武器跨局保留（商店购买长期生效）。
    pub fn reset(&mut self, layout: &LayoutContext) {
        self.player = Player::new(layout);
        self.player_bullets.clear();
        self.enemies.clear();
        self.enemy_bullets.clear();
        self.enemy_spawn_timer = 0.0;
        self.tally = self.tally.next_run();
    }

    // ---- 只读访问器（供 UI 与状态机读取，不直接暴露内部可变状态）----
    pub fn player(&self) -> &Player {
        &self.player
    }
    pub fn player_bullets(&self) -> &[Bullet] {
        self.player_bullets.as_slice()
    }
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }
    pub fn enemy_bullets(&self) -> &[Bullet] {
        self.enemy_bullets.as_slice()
    }
    pub fn score(&self) -> i32 {
        self.tally.score
    }
    pub fn kills(&self) -> u32 {
        self.tally.kills
    }
    pub fn medals(&self) -> i32 {
        self.tally.medals
    }
    pub fn combo(&self) -> &Combo {
        &self.tally.combo
    }
    pub fn max_combo(&self) -> u32 {
        self.tally.max_combo
    }
    pub fn reward_popups(&self) -> &[RewardPopup] {
        self.tally.popups()
    }
    pub fn bg_scroll_y(&self) -> f32 {
        self.bg_scroll_y
    }
    pub fn weapon(&self) -> &WeaponInventory {
        &self.weapon
    }

    // ---- 购买 / 装备（集中校验，避免散落在状态机各处）----
    pub fn try_buy_weapon(&mut self, weapon_type: WeaponType) -> bool {
        let price = weapon_type.price();
        if self.tally.medals < price || self.weapon.owns(weapon_type) {
            return false;
        }
        self.tally.medals -= price;
        self.weapon.buy(weapon_type);
        self.weapon.switch_to(weapon_type);
        true
    }

    pub fn try_buy_consumable(&mut self, consumable_type: ConsumableType) -> bool {
        let price = consumable_type.price();
        if self.tally.medals < price {
            return false;
        }
        self.tally.medals -= price;
        match consumable_type {
            ConsumableType::RepairKit => self.player.hp += 1,
        }
        true
    }

    pub fn switch_weapon(&mut self, weapon_type: WeaponType) {
        self.weapon.switch_to(weapon_type);
    }

    pub fn update_background(&mut self, dt: f32, layout: &LayoutContext) {
        self.bg_scroll_y += layout.world(BG_SCROLL_SPEED) * dt;
    }

    /// 推进一帧游戏逻辑。返回 `true` 表示玩家阵亡、游戏结束。
    pub fn update_playing(&mut self, dt: f32, layout: &LayoutContext, input: &FrameInput) -> bool {
        let difficulty = Difficulty::new(self.tally.kills);

        self.tally.update(dt);

        // 移动与生成
        self.player.update(dt, layout, input);
        self.fire_player_weapon(layout);
        self.player_bullets.update(dt, layout.screen());
        self.enemy_bullets.update(dt, layout.screen());
        self.spawn_enemies(dt, layout, &difficulty);
        self.move_enemies(dt, layout);

        // 先结算击杀，保证被打死的敌人不会再开火或撞机
        self.resolve_player_bullet_hits();
        self.fire_enemy_weapons(dt, layout, &difficulty);
        self.resolve_ramming();
        self.resolve_enemy_bullet_hits();

        self.player.is_dead()
    }

    fn fire_player_weapon(&mut self, layout: &LayoutContext) {
        if self.player.fire_cooldown > 0.0 {
            return;
        }
        let weapon = self.weapon.current;
        self.player.fire_cooldown = weapon.fire_rate();

        let w = layout.world(BULLET_W);
        let h = layout.world(BULLET_H);
        let x = self.player.rect.center().x - w / 2.0;
        self.player_bullets.fire(
            Rect::new(x, self.player.rect.y, w, h),
            layout.world(BULLET_SPEED),
            fan_angles(-FRAC_PI_2, weapon.bullet_count(), WEAPON_SPREAD_ANGLE),
        );
    }

    fn spawn_enemies(&mut self, dt: f32, layout: &LayoutContext, difficulty: &Difficulty) {
        self.enemy_spawn_timer -= dt;
        if self.enemy_spawn_timer > 0.0 {
            return;
        }
        self.enemy_spawn_timer = difficulty.next_spawn_delay();
        if self.enemies.len() < MAX_ENEMIES {
            let enemy_type = difficulty.pick_enemy();
            self.enemies.push(Enemy::spawn(enemy_type, layout, difficulty));
        }
    }

    fn move_enemies(&mut self, dt: f32, layout: &LayoutContext) {
        for enemy in &mut self.enemies {
            enemy.update_position(dt);
        }
        let bottom = layout.screen().bottom();
        self.enemies.retain(|enemy| enemy.rect.top() <= bottom);
    }

    fn fire_enemy_weapons(&mut self, dt: f32, layout: &LayoutContext, difficulty: &Difficulty) {
        let target = self.player.hitbox().center();
        for enemy in &mut self.enemies {
            enemy.update_fire(dt, layout, difficulty, target, &mut self.enemy_bullets);
        }
    }

    fn resolve_player_bullet_hits(&mut self) {
        self.enemies.retain_mut(|enemy| {
            if self.player_bullets.take_hit(&enemy.rect) {
                enemy.hp -= BULLET_DAMAGE;
            }
            let alive = enemy.hp > 0;
            if !alive {
                self.tally
                    .record_kill(enemy.enemy_type, enemy.rect.center());
            }
            alive
        });
    }

    /// 撞机：玩家扣血并中断连杀，敌人直接被撞死并计入击杀。无敌期间互相穿过。
    fn resolve_ramming(&mut self) {
        self.enemies.retain(|enemy| {
            let rammed =
                enemy.rect.overlaps(&self.player.rect) && self.player.take_damage(RAM_DAMAGE);
            if rammed {
                self.tally.combo.reset();
                self.tally
                    .record_kill(enemy.enemy_type, enemy.rect.center());
            }
            !rammed
        });
    }

    /// 敌弹命中后消失，玩家扣血并中断连杀；无敌期间子弹同样会被挡掉，但没有影响。
    fn resolve_enemy_bullet_hits(&mut self) {
        let hitbox = self.player.hitbox();
        while self.enemy_bullets.take_hit(&hitbox) {
            if self.player.take_damage(ENEMY_BULLET_DAMAGE) {
                self.tally.combo.reset();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::EnemyType;

    const DT: f32 = 1.0 / 60.0;

    fn layout() -> LayoutContext {
        LayoutContext::for_screen(600.0, 900.0, 1.0)
    }

    /// 不会刷怪、玩家也不会开火的世界，便于单独验证某条规则。
    fn quiet_world() -> GameWorld {
        let mut world = GameWorld::new(&layout());
        world.enemy_spawn_timer = f32::MAX;
        world.player.fire_cooldown = f32::MAX;
        world
    }

    fn step(world: &mut GameWorld) -> bool {
        world.update_playing(DT, &layout(), &FrameInput::default())
    }

    fn enemy_at(enemy_type: EnemyType, x: f32, y: f32) -> Enemy {
        let mut enemy = Enemy::spawn(enemy_type, &layout(), &Difficulty::new(0));
        enemy.rect.x = x;
        enemy.rect.y = y;
        enemy
    }

    #[test]
    fn shooting_enemies_damage_player_with_bullets_alone() {
        for (enemy_type, x) in [
            (EnemyType::Gunner, 250.0),
            (EnemyType::Sniper, 20.0), // 不在正上方，必须靠瞄准命中
            (EnemyType::Spreader, 235.0),
        ] {
            let mut world = quiet_world();
            world.enemies.push(enemy_at(enemy_type, x, 0.0));
            while world.enemy_bullets().is_empty() {
                step(&mut world);
            }
            world.enemies.clear(); // 排除撞机
            for _ in 0..240 {
                step(&mut world);
            }
            assert_eq!(world.player.hp, PLAYER_INITIAL_HP - 1, "{enemy_type:?}");
            assert_eq!(world.kills(), 0);
        }
    }

    #[test]
    fn lethal_enemy_bullet_ends_game() {
        let mut world = quiet_world();
        world.player.hp = 1;
        let at = world.player.hitbox();
        world.enemy_bullets.fire(at, 0.0, fan_angles(0.0, 1, 0.0));
        assert!(step(&mut world));
    }

    #[test]
    fn initial_enemies_never_fire() {
        let mut world = quiet_world();
        world.enemies.push(enemy_at(EnemyType::Raider, 0.0, 0.0));
        world.enemies.push(enemy_at(EnemyType::Bruiser, 400.0, 0.0));
        for _ in 0..600 {
            step(&mut world);
            assert!(world.enemy_bullets().is_empty());
        }
        assert!(world.enemies().is_empty());
        assert_eq!(world.kills(), 0, "飞出屏幕不算击杀");
    }

    #[test]
    fn bullet_and_ram_kills_are_counted() {
        let mut world = quiet_world();
        world.enemies.push(enemy_at(EnemyType::Raider, 0.0, 100.0));
        for _ in 0..EnemyType::Raider.stats().hp {
            let at = world.enemies[0].rect;
            world.player_bullets.fire(at, 0.0, fan_angles(0.0, 1, 0.0));
            step(&mut world);
        }
        assert_eq!((world.kills(), world.score()), (1, 10));

        let at = world.player.rect;
        world.enemies.push(enemy_at(EnemyType::Bruiser, at.x, at.y));
        step(&mut world);
        assert_eq!((world.kills(), world.score()), (2, 60));
        assert_eq!(world.player.hp, PLAYER_INITIAL_HP - 1);
    }

    #[test]
    fn taking_damage_breaks_combo() {
        // 中弹
        let mut world = quiet_world();
        for _ in 0..5 {
            world.tally.record_kill(EnemyType::Raider, Vec2::ZERO);
        }
        let at = world.player.hitbox();
        world.enemy_bullets.fire(at, 0.0, fan_angles(0.0, 1, 0.0));
        step(&mut world);
        assert_eq!(world.combo().count(), 0);

        // 无敌期间挡下子弹不影响连杀
        world.tally.record_kill(EnemyType::Raider, Vec2::ZERO);
        world.enemy_bullets.fire(at, 0.0, fan_angles(0.0, 1, 0.0));
        step(&mut world);
        assert_eq!(world.combo().count(), 1);

        // 撞机：连杀中断后，被撞死的敌人从 1 重新计数
        for _ in 0..5 {
            world.tally.record_kill(EnemyType::Raider, Vec2::ZERO);
        }
        world.player.invincible_timer = 0.0;
        let at = world.player.rect;
        world.enemies.push(enemy_at(EnemyType::Raider, at.x, at.y));
        step(&mut world);
        assert_eq!(world.combo().count(), 1);
    }

    #[test]
    fn reset_restarts_difficulty_but_keeps_medals() {
        let mut world = quiet_world();
        for _ in 0..200 {
            world.tally.record_kill(EnemyType::Raider, Vec2::ZERO);
        }
        world.tally.medals = 7;
        world.enemies.push(enemy_at(EnemyType::Gunner, 0.0, 0.0));
        world.reset(&layout());
        assert_eq!((world.score(), world.kills(), world.medals()), (0, 0, 7));
        assert!(world.enemies().is_empty());
        assert_eq!(world.combo().count(), 0);
        assert!(world.reward_popups().is_empty());
    }
}
