//! 基于 GNU Unifont hex 位图的 UI 字体实现。
//!
//! 字形数据由 `build.rs` 根据源码中使用的字符串从 `unifont.hex` 中提取，
//! 生成为 `$OUT_DIR/unifont_ui.bin` 并直接编入程序。

use std::collections::HashMap;
use std::sync::Arc;

use macroquad::prelude::*;

const FONT_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/unifont_ui.bin"));

const BASE_HEIGHT: f32 = 16.0;
const GLYPH_HEIGHT: u16 = 16;
const ATLAS_WIDTH: u16 = 256;
const ATLAS_PADDING: u16 = 1;

#[derive(Clone, Copy)]
struct GlyphInfo {
    uv: Rect,
    advance: f32,
    has_pixels: bool,
}

#[derive(Clone)]
pub struct UiFont {
    atlas: Texture2D,
    glyphs: Arc<HashMap<char, GlyphInfo>>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TextDimensions {
    pub width: f32,
    pub height: f32,
    pub offset_y: f32,
}

pub struct TextParams<'a> {
    pub font: &'a UiFont,
    pub font_size: u16,
    pub color: Color,
}

impl UiFont {
    pub fn new() -> Self {
        let glyph_list =
            decode_glyph_table(FONT_DATA).expect("内置 Unifont 数据损坏，请重新构建项目");

        // 先计算每个字形在文本图集中的位置。
        let mut placements: Vec<(u16, u16)> = Vec::with_capacity(glyph_list.len());
        let mut cursor_x = 0u16;
        let mut cursor_y = 0u16;
        for (_, width, _) in &glyph_list {
            let w = *width as u16;
            if cursor_x + w > ATLAS_WIDTH {
                cursor_x = 0;
                cursor_y += GLYPH_HEIGHT + ATLAS_PADDING;
            }
            placements.push((cursor_x, cursor_y));
            cursor_x += w + ATLAS_PADDING;
        }
        let used_height = cursor_y + GLYPH_HEIGHT;
        let atlas_height = used_height.max(1).next_power_of_two();

        // 白色字形 + 位图作为 alpha 通道。
        let mut image =
            Image::gen_image_color(ATLAS_WIDTH, atlas_height, Color::new(1.0, 1.0, 1.0, 0.0));
        let mut has_pixels = vec![false; glyph_list.len()];
        {
            let pixels = image.get_image_data_mut();
            let atlas_w = ATLAS_WIDTH as usize;
            for (idx, ((_, width, bitmap), &(gx, gy))) in
                glyph_list.iter().zip(placements.iter()).enumerate()
            {
                let w = *width as usize;
                let bytes_per_row = w / 8;
                for row in 0..GLYPH_HEIGHT as usize {
                    for col in 0..w {
                        let byte = bitmap[row * bytes_per_row + col / 8];
                        if (byte >> (7 - (col % 8))) & 1 != 0 {
                            has_pixels[idx] = true;
                            let px = gx as usize + col;
                            let py = gy as usize + row;
                            pixels[py * atlas_w + px] = [255, 255, 255, 255];
                        }
                    }
                }
            }
        }

        let atlas = Texture2D::from_image(&image);
        atlas.set_filter(FilterMode::Nearest);

        let mut glyphs = HashMap::with_capacity(glyph_list.len());
        for (idx, (ch, width, _)) in glyph_list.into_iter().enumerate() {
            let (gx, gy) = placements[idx];
            glyphs.insert(
                ch,
                GlyphInfo {
                    uv: Rect::new(gx as f32, gy as f32, width as f32, GLYPH_HEIGHT as f32),
                    advance: width as f32,
                    has_pixels: has_pixels[idx],
                },
            );
        }

        Self {
            atlas,
            glyphs: Arc::new(glyphs),
        }
    }

    pub fn measure_text(&self, text: &str, font_size: u16) -> TextDimensions {
        let scale = font_size as f32 / BASE_HEIGHT;
        let width: f32 = text.chars().map(|ch| self.glyph_advance(ch) * scale).sum();
        let height = font_size as f32;
        TextDimensions {
            width,
            height,
            offset_y: height,
        }
    }

    fn glyph_advance(&self, ch: char) -> f32 {
        self.glyphs
            .get(&ch)
            .map(|glyph| glyph.advance)
            .unwrap_or(if ch.is_ascii() { 8.0 } else { 16.0 })
    }

    fn draw_text_ex(&self, text: &str, x: f32, y: f32, params: &TextParams) -> TextDimensions {
        let font_size = params.font_size;
        let scale = font_size as f32 / BASE_HEIGHT;
        let mut cursor_x = x;
        let top_y = y - font_size as f32;

        if scale > 0.0 {
            for ch in text.chars() {
                let Some(glyph) = self.glyphs.get(&ch) else {
                    cursor_x += self.glyph_advance(ch) * scale;
                    continue;
                };
                if glyph.has_pixels {
                    draw_texture_ex(
                        &self.atlas,
                        cursor_x,
                        top_y,
                        params.color,
                        DrawTextureParams {
                            dest_size: Some(vec2(glyph.uv.w * scale, glyph.uv.h * scale)),
                            source: Some(glyph.uv),
                            ..Default::default()
                        },
                    );
                }
                cursor_x += glyph.advance * scale;
            }
        }

        self.measure_text(text, font_size)
    }
}

pub fn measure_text(text: &str, font: &UiFont, font_size: u16, font_scale: f32) -> TextDimensions {
    let dims = font.measure_text(text, font_size);
    TextDimensions {
        width: dims.width * font_scale,
        height: dims.height * font_scale,
        offset_y: dims.offset_y * font_scale,
    }
}

pub fn draw_text_ex(text: &str, x: f32, y: f32, params: TextParams) -> TextDimensions {
    let font = params.font;
    font.draw_text_ex(text, x, y, &params)
}

/// 解码 build.rs 生成的精简字形表，返回 `(字符, 宽度, 位图字节)`。
fn decode_glyph_table(data: &[u8]) -> Result<Vec<(char, u8, Vec<u8>)>, String> {
    if data.len() < 8 || &data[0..4] != b"UF16" {
        return Err("missing UF16 header".to_string());
    }
    let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    let mut pos = 8usize;
    let mut glyphs = Vec::with_capacity(count);

    for _ in 0..count {
        if pos + 5 > data.len() {
            return Err("truncated glyph entry".to_string());
        }
        let codepoint = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
        let width = data[pos + 4];
        pos += 5;
        if width != 8 && width != 16 {
            return Err(format!("invalid glyph width {}", width));
        }
        let byte_len = (width as usize / 8) * GLYPH_HEIGHT as usize;
        if pos + byte_len > data.len() {
            return Err("truncated glyph bitmap".to_string());
        }
        let bitmap = data[pos..pos + byte_len].to_vec();
        pos += byte_len;
        let ch = char::from_u32(codepoint)
            .ok_or_else(|| format!("invalid codepoint U+{:04X}", codepoint))?;
        glyphs.push((ch, width, bitmap));
    }

    Ok(glyphs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_font_contains_required_glyphs() {
        let glyphs = decode_glyph_table(FONT_DATA).expect("generated font data should be valid");
        let map: HashMap<char, (u8, Vec<u8>)> =
            glyphs.into_iter().map(|(c, w, b)| (c, (w, b))).collect();

        for ch in [
            'A', '0', '%', ':', '游', '戏', '结', '束', '勋', '章', '✓', '⏸',
        ] {
            assert!(map.contains_key(&ch), "missing glyph for {:?}", ch);
        }
        assert_eq!(map[&'A'].0, 8);
        assert_eq!(map[&'A'].1.len(), 16);
        assert_eq!(map[&'游'].0, 16);
        assert_eq!(map[&'游'].1.len(), 32);
        assert!(map[&' '].1.iter().all(|b| *b == 0));
    }
}
