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

/// Flattened SWF sprite 2205, including the four independently animated legs.
pub fn spider_visual_frame(timer: u32) -> u32 {
    timer.saturating_sub(1) % 31
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisualSprite {
    pub name: &'static str,
    pub frame: u32,
}

pub fn pickup_age(frame: u32, started: Option<u32>) -> Option<u32> {
    started
        .map(|start| frame.saturating_sub(start))
        .filter(|age| *age < 35)
}

pub fn gate_visual(health: i32, age: Option<u32>) -> Option<VisualSprite> {
    match health {
        1 => Some(VisualSprite {
            name: "gate_closed",
            frame: 0,
        }),
        2 | 3 => age.filter(|age| *age < 15).map(|age| VisualSprite {
            name: "gate_open",
            frame: age,
        }),
        4 => Some(VisualSprite {
            name: "gate_close",
            frame: age.unwrap_or(0).min(14),
        }),
        _ => None,
    }
}

pub fn pickup_visual(id: i32, frame: u32, collect_age: Option<u32>) -> VisualSprite {
    let names = match id {
        244 => ["pickup_platform_normal", "pickup_platform_collect"],
        245 => ["pickup_digger_normal", "pickup_digger_collect"],
        246 => ["pickup_walker_normal", "pickup_walker_collect"],
        _ => ["pickup_basic_normal", "pickup_basic_collect"],
    };
    VisualSprite {
        name: names[usize::from(collect_age.is_some())],
        frame: collect_age.unwrap_or(frame),
    }
}

pub fn spawner_visual(collect_age: Option<u32>) -> VisualSprite {
    VisualSprite {
        name: if collect_age.is_some_and(|age| age < 34) {
            "spawner_collect"
        } else {
            "spawner_normal"
        },
        frame: collect_age.unwrap_or(0).min(33),
    }
}

pub fn hud_cell_count(save: &crate::game::Save, game: &crate::game::Game) -> usize {
    let prefix = format!(
        "{}{}:",
        if game.secret { "secret" } else { "level" },
        game.number
    );
    save.cells.len()
        + game
            .cells
            .iter()
            .filter(|cell| !save.cells.contains(&format!("{prefix}{cell}")))
            .count()
}

pub fn hud_digits(count: usize, advances: &BTreeMap<char, f32>) -> Vec<(char, f32)> {
    let mut offset = 0.0;
    count
        .to_string()
        .chars()
        .rev()
        .map(|digit| {
            let position = (digit, -offset);
            offset += advances[&digit];
            position
        })
        .collect()
}

/// Collision-only rectangle fills are nearly transparent white in Game.as.
pub fn solid_pixels(game: &crate::game::Game) -> Vec<u8> {
    let mut pixels = game.terrain.solid.clone();
    for entity in &game.entities {
        let alpha = match entity.id {
            261 | 275 => 17,
            244..=246 | 273 => 1,
            _ => continue,
        };
        let x = entity.x as i32;
        let y = entity.y as i32;
        for row in y.max(0)..(y + 32).min(game.terrain.height as i32) {
            for col in x.max(0)..(x + 32).min(game.terrain.width as i32) {
                let index = (row as usize * game.terrain.width + col as usize) * 4;
                if pixels[index..index + 4] == [78, 105, 98, 255] {
                    pixels[index..index + 4].copy_from_slice(&[255, 255, 255, alpha]);
                }
            }
        }
    }
    pixels
}
