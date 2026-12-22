use macroquad::audio::{play_sound, set_sound_volume, PlaySoundParams};
use macroquad::prelude::*;

use crate::game::{BotMatch, BotPersonality, GameSettings, GameWorld};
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
    Spectating,
}

pub struct App {
    pub world: GameWorld,
    pub settings: GameSettings,
    state: GameState,
    previous_state: GameState,
    shop_scroll_state: ScrollViewState,
    /// 正在观看的机器人对局，仅在 `Spectating` 状态下存在。
    bot_match: Option<BotMatch>,
}

impl App {
    pub fn new(layout: &LayoutContext, initial_ui_scale: f32) -> Self {
        Self {
            world: GameWorld::new(layout),
            settings: GameSettings::new(initial_ui_scale),
            state: GameState::MainMenu,
            previous_state: GameState::MainMenu,
            shop_scroll_state: ScrollViewState::new(),
            bot_match: None,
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
        if let Some(bot_match) = &mut self.bot_match {
            bot_match.update(dt, layout);
            return;
        }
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
            GameState::Spectating => self.handle_spectate(ui),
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
            GameState::Spectating => self.stop_spectate(),
            _ => {}
        }
    }

    fn handle_main_menu(&mut self, ui: Ui<'_>, layout: &LayoutContext) {
        match ui.draw_main_menu(self.world.bg_scroll_y()) {
            UiAction::StartGame => {
                self.world.reset(layout);
                self.state = GameState::Playing;
            }
            UiAction::StartSpectate => self.start_spectate(layout),
            UiAction::OpenSettings => {
                self.previous_state = GameState::MainMenu;
                self.state = GameState::Settings;
            }
            UiAction::Quit => std::process::exit(0),
            _ => {}
        }
    }

    fn start_spectate(&mut self, layout: &LayoutContext) {
        self.bot_match = Some(BotMatch::new(layout, BotPersonality::random()));
        self.state = GameState::Spectating;
    }

    /// 退出观战并丢弃机器人对局的全部数据。
    fn stop_spectate(&mut self) {
        self.bot_match = None;
        self.state = GameState::MainMenu;
    }

    fn handle_spectate(&mut self, ui: Ui<'_>) {
        let Some(bot_match) = &mut self.bot_match else {
            return;
        };
        match ui.draw_spectate(bot_match) {
            UiAction::CycleSpeed => bot_match.cycle_speed(),
            UiAction::ToMainMenu => self.stop_spectate(),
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
            self.world.medals(),
            &self.world.weapon().owned,
            self.world.weapon().current,
            self.world.bg_scroll_y(),
            &mut self.shop_scroll_state,
        ) {
            UiAction::Back => self.state = self.previous_state,
            UiAction::BuyWeapon(weapon_type) => {
                self.world.try_buy_weapon(weapon_type);
            }
            UiAction::SwitchWeapon(weapon_type) => self.world.switch_weapon(weapon_type),
            UiAction::BuyConsumable(consumable_type) => {
                self.world.try_buy_consumable(consumable_type);
            }
            _ => {}
        }
    }

    fn handle_settings(&mut self, ui: Ui<'_>, assets: &Assets) {
        let action = ui.draw_settings(&mut self.settings, self.world.bg_scroll_y());
        // 设置面板每次绘制后都把最新音量同步给 BGM，这样拖动滑块时即时生效，
        // 无需再让 draw_settings 额外返回“是否变化”。
        set_sound_volume(&assets.bgm, self.settings.actual_bgm_volume());
        if let UiAction::Back = action {
            self.state = self.previous_state;
        }
    }

    fn handle_game_over(&mut self, ui: Ui<'_>, layout: &LayoutContext) {
        match ui.draw_game_over(self.world.score(), self.world.bg_scroll_y()) {
            UiAction::StartGame => {
                self.world.reset(layout);
                self.state = GameState::Playing;
            }
            UiAction::ToMainMenu => self.state = GameState::MainMenu,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spectating_never_touches_player_data() {
        let layout = LayoutContext::for_screen(600.0, 900.0, 1.0);
        let mut app = App::new(&layout, 1.0);
        app.start_spectate(&layout);

        let input = FrameInput::default();
        while app.bot_match.as_ref().unwrap().world().kills() < 5 {
            app.update(1.0 / 60.0, &layout, &input);
        }
        let escape = FrameInput {
            escape_pressed: true,
            ..FrameInput::default()
        };
        app.update(1.0 / 60.0, &layout, &escape);

        assert!(app.state == GameState::MainMenu);
        assert!(app.bot_match.is_none());
        let world = &app.world;
        assert_eq!((world.score(), world.kills(), world.medals()), (0, 0, 0));
        assert_eq!(world.weapon().owned.len(), 1);
    }
}
