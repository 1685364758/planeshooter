use macroquad::audio::{load_sound, Sound};
use macroquad::prelude::*;

use crate::game::EnemySprite;
use crate::runtime::UiFont;

pub struct Assets {
    pub bg_tex: Texture2D,
    pub player_tex: Texture2D,
    pub bullet_tex: Texture2D,
    enemy_face_tex: Texture2D,
    pub bgm: Sound,
    pub font: UiFont,
}

impl Assets {
    /// 加载全部资源，每加载一项前调用 `present_progress` 刷新一帧启动画面。
    pub async fn load_with_progress(font: UiFont, mut present_progress: impl FnMut()) -> Self {
        let bg_tex = load_tex("background_2.webp", &mut present_progress).await;
        let player_tex = load_tex("player.webp", &mut present_progress).await;
        let bullet_tex = load_tex("player_bullet.webp", &mut present_progress).await;
        let enemy_face_tex = load_tex("enemy_1.webp", &mut present_progress).await;

        present_progress();
        next_frame().await;
        let bgm = load_sound("bgm.ogg").await.expect("failed to load bgm.ogg");

        Self {
            bg_tex,
            player_tex,
            bullet_tex,
            enemy_face_tex,
            bgm,
            font,
        }
    }

    /// 敌人贴图。新增 `EnemySprite` 变体时，漏配贴图会直接编译失败。
    pub fn enemy_texture(&self, sprite: EnemySprite) -> &Texture2D {
        match sprite {
            EnemySprite::Face => &self.enemy_face_tex,
        }
    }
}

async fn load_tex(path: &str, present_progress: &mut impl FnMut()) -> Texture2D {
    present_progress();
    next_frame().await;
    load_texture(path)
        .await
        .unwrap_or_else(|e| panic!("failed to load {path}: {e}"))
}
