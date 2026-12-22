pub struct GameSettings {
    pub master_volume: f32,
    pub bgm_volume: f32,
    pub ui_scale: f32,
}

impl GameSettings {
    pub fn new() -> Self {
        Self {
            master_volume: 1.0,
            bgm_volume: 0.5,
            ui_scale: 1.0,
        }
    }

    pub fn actual_bgm_volume(&self) -> f32 {
        self.master_volume * self.bgm_volume
    }
}
