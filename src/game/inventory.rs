use crate::game::WeaponType;

/// 武器库存：当前装备的武器 + 已拥有的武器列表。
pub struct WeaponInventory {
    pub current: WeaponType,
    pub owned: Vec<WeaponType>,
}

impl WeaponInventory {
    pub fn new() -> Self {
        Self {
            current: WeaponType::Basic,
            owned: vec![WeaponType::Basic],
        }
    }

    pub fn owns(&self, weapon_type: WeaponType) -> bool {
        self.owned.contains(&weapon_type)
    }

    pub fn buy(&mut self, weapon_type: WeaponType) {
        if !self.owns(weapon_type) {
            self.owned.push(weapon_type);
        }
    }

    pub fn switch_to(&mut self, weapon_type: WeaponType) {
        if self.owns(weapon_type) {
            self.current = weapon_type;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_inventory_owns_and_equips_basic_weapon() {
        let inventory = WeaponInventory::new();

        assert_eq!(inventory.current, WeaponType::Basic);
        assert!(inventory.owns(WeaponType::Basic));
        assert!(!inventory.owns(WeaponType::Rapid));
    }

    #[test]
    fn buy_adds_weapon_once() {
        let mut inventory = WeaponInventory::new();

        inventory.buy(WeaponType::Rapid);
        inventory.buy(WeaponType::Rapid);

        assert_eq!(
            inventory
                .owned
                .iter()
                .filter(|weapon| **weapon == WeaponType::Rapid)
                .count(),
            1
        );
    }

    #[test]
    fn switch_only_changes_to_owned_weapon() {
        let mut inventory = WeaponInventory::new();

        inventory.switch_to(WeaponType::Rapid);
        assert_eq!(inventory.current, WeaponType::Basic);

        inventory.buy(WeaponType::Rapid);
        inventory.switch_to(WeaponType::Rapid);
        assert_eq!(inventory.current, WeaponType::Rapid);
    }
}
