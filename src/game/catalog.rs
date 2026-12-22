use crate::constants::*;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ShopItemType {
    Weapon(WeaponType),
    Consumable(ConsumableType),
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ConsumableType {
    RepairKit,
}

impl ConsumableType {
    pub fn name(&self) -> &'static str {
        match self {
            ConsumableType::RepairKit => "战机维修",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            ConsumableType::RepairKit => "恢复1点生命值",
        }
    }

    pub fn price(&self) -> i32 {
        match self {
            ConsumableType::RepairKit => REPAIR_KIT_PRICE,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum WeaponType {
    Basic,
    Rapid,
    Spread,
    RapidSpread,
}

impl WeaponType {
    pub fn name(&self) -> &'static str {
        match self {
            WeaponType::Basic => "基础武器",
            WeaponType::Rapid => "快速武器",
            WeaponType::Spread => "葡萄弹",
            WeaponType::RapidSpread => "快速葡萄弹",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            WeaponType::Basic => "基础射击",
            WeaponType::Rapid => "射速翻倍",
            WeaponType::Spread => "范围打击",
            WeaponType::RapidSpread => "范围打击+射速翻倍",
        }
    }

    /// 每次射击发出的子弹数量。
    pub fn bullet_count(&self) -> usize {
        match self {
            WeaponType::Basic | WeaponType::Rapid => 1,
            WeaponType::Spread | WeaponType::RapidSpread => WEAPON_SPREAD_COUNT,
        }
    }

    pub fn fire_rate(&self) -> f32 {
        match self {
            WeaponType::Basic => WEAPON_BASIC_FIRE_RATE,
            WeaponType::Rapid => WEAPON_RAPID_FIRE_RATE,
            WeaponType::Spread => WEAPON_SPREAD_FIRE_RATE,
            WeaponType::RapidSpread => WEAPON_SPREAD_FIRE_RATE / 2.0,
        }
    }

    pub fn price(&self) -> i32 {
        match self {
            WeaponType::Basic => 0,
            WeaponType::Rapid => WEAPON_RAPID_PRICE,
            WeaponType::Spread => WEAPON_SPREAD_PRICE,
            WeaponType::RapidSpread => WEAPON_RAPID_SPREAD_PRICE,
        }
    }
}

impl ShopItemType {
    pub fn price(&self) -> i32 {
        match self {
            ShopItemType::Weapon(weapon) => weapon.price(),
            ShopItemType::Consumable(consumable) => consumable.price(),
        }
    }
}

pub const SHOP_ITEMS: [ShopItemType; 5] = [
    ShopItemType::Weapon(WeaponType::Basic),
    ShopItemType::Weapon(WeaponType::Rapid),
    ShopItemType::Weapon(WeaponType::Spread),
    ShopItemType::Weapon(WeaponType::RapidSpread),
    ShopItemType::Consumable(ConsumableType::RepairKit),
];
