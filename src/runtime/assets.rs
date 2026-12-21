use macroquad::audio::{load_sound, Sound};
use macroquad::prelude::*;
use std::collections::HashMap;

use crate::game::EnemyType;
use crate::runtime::UiFont;

pub struct Assets {
    pub bg_tex: Texture2D,
    pub player_tex: Texture2D,
    pub bullet_tex: Texture2D,
    pub enemy_textures: HashMap<EnemyType, Texture2D>,
    pub bgm: Sound,
    pub font: UiFont,
}

impl Assets {
    pub async fn load_with_progress(
        font: UiFont,
        mut present_progress: impl FnMut() -> (),
    ) -> Self {
        present_progress();
        next_frame().await;
        let bg_tex = load_texture("background_2.webp").await.unwrap();

        present_progress();
        next_frame().await;
        let player_tex = load_texture("player.webp").await.unwrap();

        present_progress();
        next_frame().await;
        let bullet_tex = load_texture("player_bullet.webp").await.unwrap();

        present_progress();
        next_frame().await;
        let minion_tex = load_texture("enemy_1.webp").await.unwrap();

        present_progress();
        next_frame().await;
        let elite_tex = load_texture("enemy_1.webp").await.unwrap();

        present_progress();
        next_frame().await;
        let bgm = load_sound("bgm.ogg").await.unwrap();

        let mut enemy_textures = HashMap::new();
        enemy_textures.insert(EnemyType::Minion, minion_tex);
        enemy_textures.insert(EnemyType::Elite, elite_tex);

        Self {
            bg_tex,
            player_tex,
            bullet_tex,
            enemy_textures,
            bgm,
            font,
        }
    }
}
