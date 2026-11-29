use crate::assets::Glyph;
use std::collections::BTreeMap;

pub struct Letter<'a> {
    pub glyph: &'a Glyph,
    pub x: f32,
    pub y: f32,
}

pub fn toxic_layout<'a>(
    text: &str,
    glyphs: &'a BTreeMap<String, Glyph>,
    tracking: f32,
    centered: bool,
    line_spacing: f32,
) -> Vec<Letter<'a>> {
    let mut lines: Vec<Vec<Letter<'a>>> = vec![vec![]];
    for ch in text.to_lowercase().chars() {
        if matches!(ch, '\n' | '\r' | '|') {
            lines.push(vec![]);
            continue;
        }
        let key = match ch {
            ' ' => "char_space".to_owned(),
            '?' => "char_question".to_owned(),
            '!' => "char_exclamation".to_owned(),
            _ => format!("char_{ch}"),
        };
        if let Some(glyph) = glyphs.get(&key) {
            let line = lines.last_mut().unwrap();
            let x = line.last().map_or(0.0, |previous| {
                previous.x + previous.glyph.advance + tracking
            });
            line.push(Letter { glyph, x, y: 0.0 });
        }
    }
    let mut letters = vec![];
    for (row, mut line) in lines.into_iter().enumerate() {
        let left = line
            .iter()
            .map(|l| l.x + l.glyph.rect[4])
            .fold(f32::INFINITY, f32::min);
        let right = line
            .iter()
            .map(|l| l.x + l.glyph.rect[4] + l.glyph.width)
            .fold(f32::NEG_INFINITY, f32::max);
        let offset = if centered && !line.is_empty() {
            ((right - left) * 0.5 + 0.5).floor()
        } else {
            0.0
        };
        for letter in &mut line {
            letter.x -= offset;
            letter.y = row as f32 * line_spacing;
        }
        letters.extend(line);
    }
    letters
}

pub fn popup_variant(secret: bool, found_secret: bool, level: usize) -> &'static str {
    if found_secret {
        "level_complete_found_secret"
    } else if secret {
        "secret_level_complete"
    } else if level == 20 {
        "game_complete"
    } else {
        "level_complete"
    }
}

pub fn revealed_text(text: &str, age: u32) -> String {
    text.to_uppercase()
        .chars()
        .take(age.saturating_sub(14) as usize)
        .collect()
}

pub fn decode_info_text(text: &str) -> String {
    text.replace("&apos;", "'").replace('|', "\r")
}
pub const LASER_STROKES: [(f32, [u8; 3]); 3] = [
    (5.0, [60, 92, 32]),
    (3.0, [100, 165, 33]),
    (1.0, [131, 221, 34]),
];

pub fn laser_rotation(id: i32, frame: u32) -> f32 {
    let start = [180.0, 270.0, 0.0, 90.0][((id - 211) % 4) as usize];
    let phase = (frame % 360) as f32;
    if id <= 214 {
        start + phase
    } else if id <= 218 {
        360.0 - (start + phase)
    } else {
        start
    }
}
