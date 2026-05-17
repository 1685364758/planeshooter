use macroquad::audio::{play_sound, set_sound_volume, PlaySoundParams};
use macroquad::prelude::*;

use crate::game::{ConsumableType, GameSettings, GameWorld, WeaponType};
use crate::runtime::{Assets, FrameInput, LayoutContext};
use crate::ui::{ScrollViewState, Ui, UiAction};

#[derive(PartialEq, Copy, Clone, Debug)]
pub enum GameState {
    MainMenu,
    Playing,
    Paused,
    GameOver,
    Settings,
    Shop,
}

pub struct App {
    pub world: GameWorld,
    pub settings: GameSettings,
    state: GameState,
    previous_state: GameState,
    shop_scroll_state: ScrollViewState,
}

impl App {
    pub fn new(layout: &LayoutContext, initial_ui_scale: f32) -> Self {
        Self {
            world: GameWorld::new(layout),
            settings: GameSettings::new(initial_ui_scale),
            state: GameState::MainMenu,
            previous_state: GameState::MainMenu,
            shop_scroll_state: ScrollViewState::new(),
        }
    }

    pub fn start_audio(&self, assets: &Assets) {
        play_sound(
            &assets.bgm,
            PlaySoundParams {
                looped: true,
                volume: self.settings.actual_bgm_volume(),
            },
        );
    }

    pub fn update(&mut self, dt: f32, layout: &LayoutContext, input: &FrameInput) {
        self.handle_global_input(input);
        self.world.update_background(dt, layout);

        if self.state == GameState::Playing && self.world.update_playing(dt, layout, input) {
            self.state = GameState::GameOver;
        }
    }

    pub fn draw(&mut self, layout: &LayoutContext, assets: &Assets, input: &FrameInput) {
        let ui = Ui::new(layout, assets, input);

        match self.state {
            GameState::MainMenu => self.handle_main_menu(ui, layout),
            GameState::Playing => self.draw_playing(ui),
            GameState::Paused => self.handle_pause_menu(ui),
            GameState::Shop => self.handle_shop(ui),
            GameState::Settings => self.handle_settings(ui, assets),
            GameState::GameOver => self.handle_game_over(ui, layout),
        }
    }

    fn handle_global_input(&mut self, input: &FrameInput) {
        if !input.escape_pressed {
            return;
        }

        match self.state {
            GameState::Playing => self.state = GameState::Paused,
            GameState::Paused => self.state = GameState::Playing,
            GameState::Settings | GameState::Shop => self.state = self.previous_state,
            _ => {}
        }
    }

    fn handle_main_menu(&mut self, ui: Ui<'_>, layout: &LayoutContext) {
        match ui.draw_main_menu(self.world.bg_scroll_y) {
            UiAction::StartGame => {
                self.world.reset(layout);
                self.state = GameState::Playing;
            }
            UiAction::OpenSettings => {
                self.previous_state = GameState::MainMenu;
                self.state = GameState::Settings;
            }
            UiAction::Quit => std::process::exit(0),
            _ => {}
        }
    }

    fn draw_playing(&mut self, ui: Ui<'_>) {
        ui.draw_game_scene(&self.world);
        if ui.draw_pause_button() {
            self.state = GameState::Paused;
        }
    }

    fn handle_pause_menu(&mut self, ui: Ui<'_>) {
        ui.draw_game_scene(&self.world);
        match ui.draw_pause_menu() {
            UiAction::Continue => self.state = GameState::Playing,
            UiAction::OpenSettings => {
                self.previous_state = GameState::Paused;
                self.state = GameState::Settings;
            }
            UiAction::OpenShop => {
                self.previous_state = GameState::Paused;
                self.state = GameState::Shop;
            }
            UiAction::ToMainMenu => self.state = GameState::MainMenu,
            _ => {}
        }
    }

    fn handle_shop(&mut self, ui: Ui<'_>) {
        match ui.draw_shop(
            self.world.medals,
            &self.world.weapon.owned,
            self.world.weapon.current,
            self.world.bg_scroll_y,
            &mut self.shop_scroll_state,
        ) {
            UiAction::Back => self.state = self.previous_state,
            UiAction::BuyWeapon(weapon_type) => self.buy_weapon(weapon_type),
            UiAction::SwitchWeapon(weapon_type) => self.world.weapon.switch_to(weapon_type),
            UiAction::BuyConsumable(consumable_type) => self.buy_consumable(consumable_type),
            _ => {}
        }
    }

    fn handle_settings(&mut self, ui: Ui<'_>, assets: &Assets) {
        let (action, changed) = ui.draw_settings(&mut self.settings, self.world.bg_scroll_y);
        if changed {
            set_sound_volume(&assets.bgm, self.settings.actual_bgm_volume());
        }
        if let UiAction::Back = action {
            self.state = self.previous_state;
        }
    }

    fn handle_game_over(&mut self, ui: Ui<'_>, layout: &LayoutContext) {
        match ui.draw_game_over(self.world.score, self.world.bg_scroll_y) {
            UiAction::StartGame => {
                self.world.reset(layout);
                self.state = GameState::Playing;
            }
            UiAction::ToMainMenu => self.state = GameState::MainMenu,
            _ => {}
        }
    }

    fn buy_weapon(&mut self, weapon_type: WeaponType) {
        let price = weapon_type.price();
        if self.world.medals >= price && !self.world.weapon.owns(weapon_type) {
            self.world.medals -= price;
            self.world.weapon.buy(weapon_type);
            self.world.weapon.switch_to(weapon_type);
        }
    }

    fn buy_consumable(&mut self, consumable_type: ConsumableType) {
        let price = consumable_type.price();
        if self.world.medals < price {
            return;
        }

        self.world.medals -= price;
        match consumable_type {
            ConsumableType::RepairKit => self.world.player.hp += 1,
        }
    }
}
