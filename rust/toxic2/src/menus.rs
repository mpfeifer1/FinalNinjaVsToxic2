//! Original SWF display-list snapshots. Interactive clips have their own stopped
//! state; advancing a screen's animation must never advance a button timeline.
use crate::assets::Assets;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct AudioSettings {
    pub music_muted: bool,
    pub effects_muted: bool,
}

impl AudioSettings {
    pub fn load(master_muted: bool) -> Self {
        std::fs::read(crate::game::Save::path().with_file_name("menu-audio.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Self {
                music_muted: master_muted,
                effects_muted: master_muted,
            })
    }

    pub fn write(self) -> Result<(), String> {
        let path = crate::game::Save::path().with_file_name("menu-audio.json");
        std::fs::create_dir_all(path.parent().ok_or("Missing save directory")?)
            .map_err(|e| e.to_string())?;
        let temporary = path.with_extension("new");
        std::fs::write(
            &temporary,
            serde_json::to_vec(&self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temporary, path).map_err(|e| e.to_string())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Label {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub centered: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Resource {
    pub source_id: u32,
    pub source_frame: u32,
    pub x: f32,
    pub y: f32,
    pub frames: Vec<String>,
    pub texts: Vec<Label>,
    #[serde(default)]
    pub text_frames: Vec<Vec<Label>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Button {
    pub id: u32,
    pub action: String,
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
}

impl Button {
    pub fn level(&self) -> Option<(usize, bool)> {
        let parts: Vec<_> = self.action.split(':').collect();
        (parts.len() == 3 && parts[0] == "level")
            .then(|| Some((parts[1].parse().ok()?, parts[2] == "1")))?
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Screen {
    pub resource: String,
    pub buttons: Vec<Button>,
    pub source_frame: u32,
}

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub fps: u32,
    pub source: String,
    pub resources: BTreeMap<String, Resource>,
    pub screens: BTreeMap<String, Screen>,
    #[serde(default)]
    pub level_names: Vec<String>,
    #[serde(default)]
    pub secret_names: Vec<String>,
    #[serde(default)]
    pub powercell_count: Vec<usize>,
    #[serde(default)]
    pub secret_powercell_count: Vec<usize>,
}

impl Manifest {
    pub fn load(root: &std::path::Path) -> Result<Self, String> {
        let bytes = std::fs::read(root.join("menus").join("menus.json"))
            .map_err(|e| format!("Original menu manifest: {e}"))?;
        serde_json::from_slice(&bytes).map_err(|e| format!("Original menu manifest: {e}"))
    }

    /// Keep interim builds playable while the optional SWF export is prepared.
    pub fn native_fallback() -> Self {
        let mut screens = BTreeMap::new();
        let mut add = |name: &str, entries: Vec<(&str, f32, f32)>| {
            screens.insert(
                name.to_owned(),
                Screen {
                    resource: name.to_owned(),
                    source_frame: 0,
                    buttons: entries
                        .into_iter()
                        .enumerate()
                        .map(|(i, (action, x, y))| Button {
                            id: i as u32,
                            action: action.to_owned(),
                            x,
                            y,
                            sx: 220.0,
                            sy: 32.0,
                        })
                        .collect(),
                },
            );
        };
        add(
            "title",
            vec![
                ("continue-native", 275.0, 160.0),
                ("play", 275.0, 205.0),
                ("help", 275.0, 250.0),
                ("options", 275.0, 295.0),
            ],
        );
        for name in ["help", "options", "credits", "scores"] {
            add(
                name,
                if name == "options" {
                    vec![
                        ("clear-game", 275.0, 145.0),
                        ("clear-cells", 275.0, 220.0),
                        ("back", 275.0, 345.0),
                    ]
                } else {
                    vec![("back", 275.0, 345.0)]
                },
            );
        }
        add(
            "game_paused",
            vec![
                ("resume", 132.0, 145.0),
                ("map", -132.0, 145.0),
                ("retry", 0.0, 70.0),
            ],
        );
        for name in ["confirm_game", "confirm_cells"] {
            add(name, vec![("map", -132.0, 145.0), ("resume", 132.0, 145.0)]);
        }
        add(
            "game_over",
            vec![("retry", 132.0, 145.0), ("map", -132.0, 145.0)],
        );
        for name in ["level_complete", "level_complete_found_secret"] {
            add(name, vec![("next", 132.0, 145.0), ("map", -132.0, 145.0)]);
        }
        for name in [
            "secret_level_complete",
            "game_complete",
            "all_secret_complete",
        ] {
            add(name, vec![("map", 0.0, 145.0)]);
        }
        let mut levels = Vec::new();
        for (index, (number, secret)) in (1..=20)
            .map(|n| (n, false))
            .chain(crate::game::SECRET_LEVELS.into_iter().map(|n| (n, true)))
            .enumerate()
        {
            levels.push(Button {
                id: index as u32,
                action: format!("level:{number}:{}", usize::from(secret)),
                x: 60.0 + (index % 5) as f32 * 107.0,
                y: 105.0 + (index / 5) as f32 * 35.0,
                sx: 90.0,
                sy: 28.0,
            });
        }
        levels.push(Button {
            id: 31,
            action: "back".into(),
            x: 275.0,
            y: 350.0,
            sx: 220.0,
            sy: 32.0,
        });
        screens.insert(
            "map".into(),
            Screen {
                resource: "map".into(),
                buttons: levels,
                source_frame: 0,
            },
        );
        Self {
            fps: 30,
            source: "native-fallback".into(),
            resources: BTreeMap::new(),
            screens,
            level_names: Vec::new(),
            secret_names: Vec::new(),
            powercell_count: Vec::new(),
            secret_powercell_count: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonState {
    #[default]
    Up,
    Over,
    Pressed,
    Off,
}

impl ButtonState {
    pub fn source_label(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Over | Self::Pressed => "over",
            Self::Off => "off",
        }
    }
}

/// SimpleButton.as uses gotoAndStop on rollover/out, and doPress on mouse down.
pub fn button_state(enabled: bool, hover: bool, down: bool) -> ButtonState {
    match (enabled, hover, down) {
        (false, _, _) => ButtonState::Off,
        (true, false, _) => ButtonState::Up,
        (true, true, true) => ButtonState::Pressed,
        (true, true, false) => ButtonState::Over,
    }
}

pub fn frame_at(age: u32, length: usize, stopped: bool) -> usize {
    if stopped || length == 0 {
        0
    } else {
        age as usize % length
    }
}

/// TitleScreenAnim.as: pipes move at 1 and 2 px, with independent 550/1100 wraps.
pub fn title_motion(age: u32) -> [f32; 4] {
    let wrap = |value: f64, span: f64| {
        if value < -span {
            value + ((-span - value) / span).ceil() * span
        } else {
            value
        }
    };
    let age = age as f64;
    let scroll = wrap(-age, 1100.0);
    let smoke = if scroll > -550.0 {
        scroll - 550.0
    } else {
        scroll
    };
    [
        (wrap(1.0 - age, 550.0) - 1.0) as f32,
        wrap(-2.0 * age, 1100.0) as f32,
        -(scroll % 32.0).abs() as f32,
        (smoke + 550.0) as f32,
    ]
}

// Covers the map's button states plus all looping background frames, while
// bounding GPU residency when long animations (such as help) stream new PNGs.
const TEXTURE_CACHE_CAPACITY: usize = 256;

struct TextureCache<T> {
    entries: VecDeque<(String, T)>,
}

impl<T> TextureCache<T> {
    fn new() -> Self {
        Self {
            entries: VecDeque::new(),
        }
    }

    fn get_or_insert_with(&mut self, path: &str, load: impl FnOnce() -> T) -> &T {
        if let Some(index) = self.entries.iter().position(|(key, _)| key == path) {
            let entry = self.entries.remove(index).unwrap();
            self.entries.push_back(entry);
        } else {
            if self.entries.len() == TEXTURE_CACHE_CAPACITY {
                self.entries.pop_front();
            }
            self.entries.push_back((path.to_owned(), load()));
        }
        &self.entries.back().unwrap().1
    }
}

pub struct Menus {
    pub manifest: Manifest,
    root: PathBuf,
    textures: TextureCache<Texture2D>,
    pub hovered: Option<String>,
    current: String,
    elapsed: f64,
    background_elapsed: f64,
}

impl Menus {
    pub fn new(assets: &Assets) -> Result<Self, String> {
        Ok(Self {
            manifest: match Manifest::load(&assets.root) {
                Ok(manifest) => manifest,
                Err(error) => {
                    eprintln!(
                        "{error}; using playable native menus until the optional original-menu export is installed."
                    );
                    Manifest::native_fallback()
                }
            },
            root: assets.root.clone(),
            textures: TextureCache::new(),
            hovered: None,
            current: String::new(),
            elapsed: 0.0,
            background_elapsed: 0.0,
        })
    }

    fn texture(&mut self, path: &str) -> Texture2D {
        self.textures
            .get_or_insert_with(path, || {
                let bytes = std::fs::read(self.root.join(path)).expect("Original menu texture");
                let texture = Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
                texture.set_filter(FilterMode::Nearest);
                texture
            })
            .clone()
    }

    pub fn enter(&mut self, name: &str, dt: f64) -> u32 {
        self.background_elapsed += dt;
        if self.current != name {
            self.current = name.to_owned();
            self.elapsed = 0.0;
        } else {
            self.elapsed += dt;
        }
        self.hovered = None;
        (self.elapsed * self.manifest.fps as f64) as u32
    }

    pub fn image(
        &mut self,
        name: &str,
        age: u32,
        origin: Vec2,
        scale: Vec2,
        label: &impl Fn(&str, f32, f32, f32, f32, bool),
    ) {
        let Some(resource) = self.manifest.resources.get(name).cloned() else {
            return;
        };
        let index = frame_at(age, resource.frames.len(), name.starts_with("button-"));
        let texture = self.texture(&resource.frames[index]);
        draw_texture_ex(
            &texture,
            origin.x + resource.x * scale.x,
            origin.y + resource.y * scale.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(texture.width() * scale.x, texture.height() * scale.y)),
                ..Default::default()
            },
        );
        let texts = resource.text_frames.get(index).unwrap_or(&resource.texts);
        for text in texts {
            label(
                &text.text,
                origin.x + text.x * scale.x,
                origin.y + text.y * scale.y,
                text.sx * scale.x,
                text.sy * scale.y,
                text.centered,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        name: &str,
        age: u32,
        origin: Vec2,
        pointer: Vec2,
        down: bool,
        pressed: bool,
        audio: AudioSettings,
        enabled: &impl Fn(&Button) -> bool,
        label: &impl Fn(&str, f32, f32, f32, f32, bool),
    ) -> Option<String> {
        let screen = self.manifest.screens[name].clone();
        if self.manifest.source == "native-fallback" {
            draw_rectangle(0.0, 0.0, 550.0, 400.0, Color::new(0.015, 0.03, 0.025, 0.92));
            let popup = origin != Vec2::ZERO;
            label(
                &name.replace('_', " "),
                if popup { origin.x } else { 275.0 },
                if popup { origin.y - 156.0 } else { 43.0 },
                1.0,
                1.0,
                true,
            );
            let mut action = None;
            for button in &screen.buttons {
                let center = origin + vec2(button.x, button.y);
                let rect = Rect::new(
                    center.x - button.sx / 2.0,
                    center.y - button.sy / 2.0,
                    button.sx,
                    button.sy,
                );
                let active = enabled(button);
                let hover = active && rect.contains(pointer);
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hover {
                        Color::from_rgba(70, 98, 63, 255)
                    } else {
                        Color::from_rgba(33, 52, 43, 255)
                    },
                );
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    1.0,
                    Color::from_rgba(105, 144, 99, 255),
                );
                let caption = if let Some((number, secret)) = button.level() {
                    format!(
                        "{}{}{}",
                        if secret { "S" } else { "" },
                        number,
                        if active { "" } else { " *" }
                    )
                } else {
                    match button.action.as_str() {
                        "continue-native" => "play / continue",
                        "play" => "map select",
                        "resume" => "resume",
                        "map" => "back to map",
                        "retry" => "try again",
                        "next" => "next zone",
                        action => action,
                    }
                    .replace('-', " ")
                };
                label(&caption, center.x, center.y - 9.0, 1.0, 1.0, true);
                if hover {
                    self.hovered = Some(button.action.clone());
                    if pressed {
                        action = Some(button.action.clone());
                    }
                }
            }
            return action;
        }
        let layered = self.manifest.resources.contains_key("title-base")
            && matches!(
                name,
                "title" | "map" | "help" | "options" | "credits" | "scores"
            );
        if layered {
            let age = (self.background_elapsed * self.manifest.fps as f64) as u32;
            let [pipes, big_pipes, acid, smoke] = title_motion(age);
            for (resource, shift) in [
                ("title-base", 0.0),
                ("title-pipes", pipes),
                ("title-big-pipes", big_pipes),
                ("title-wall", 0.0),
                ("title-acid", acid),
                ("title-smoke", smoke),
            ] {
                self.image(resource, age, vec2(shift, 0.0), Vec2::ONE, label);
            }
        }
        if layered && name == "help" {
            let resource = self.manifest.resources[&screen.resource].clone();
            let index = frame_at(age, resource.frames.len(), false);
            let texture = self.texture(&resource.frames[index]);
            draw_texture_ex(
                &texture,
                31.0,
                31.0,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(31.0, 31.0, 489.0, 340.0)),
                    ..Default::default()
                },
            );
            for text in resource.text_frames.get(index).unwrap_or(&resource.texts) {
                label(&text.text, text.x, text.y, text.sx, text.sy, text.centered);
            }
        } else {
            self.image(&screen.resource, age, origin, Vec2::ONE, label);
        }
        let mut action = None;
        for button in &screen.buttons {
            let up_key = format!("button-{}-up", button.id);
            let off_key = format!("button-{}-off", button.id);
            let Some(resource) = self.manifest.resources.get(&up_key).cloned() else {
                continue;
            };
            let texture = self.texture(&resource.frames[0]);
            let rect = Rect::new(
                origin.x + button.x + resource.x * button.sx,
                origin.y + button.y + resource.y * button.sy,
                texture.width() * button.sx,
                texture.height() * button.sy,
            );
            let hover = rect.contains(pointer);
            let enabled = enabled(button);
            let state = button_state(enabled, hover, down);
            let muted = match button.id {
                1920 => audio.music_muted,
                1517 => audio.effects_muted,
                _ => false,
            };
            let source_label = if muted {
                if hover { "off-over" } else { "off" }
            } else {
                state.source_label()
            };
            let key = format!("button-{}-{source_label}", button.id);
            let key = if self.manifest.resources.contains_key(&key) {
                key
            } else if !enabled && self.manifest.resources.contains_key(&off_key) {
                off_key
            } else {
                up_key
            };
            self.image(
                &key,
                0,
                origin + vec2(button.x, button.y),
                vec2(button.sx, button.sy),
                label,
            );
            if hover && enabled {
                self.hovered = Some(button.action.clone());
                if pressed {
                    action = Some(button.action.clone());
                }
            }
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, collections::BTreeSet, rc::Rc};

    #[test]
    fn map_textures_remain_resident_through_background_loops_and_button_states() {
        let assets = Assets::load().unwrap();
        let manifest = Manifest::load(&assets.root).unwrap();
        let mut paths = Vec::new();
        for name in [
            "map",
            "title-base",
            "title-pipes",
            "title-big-pipes",
            "title-wall",
            "title-acid",
            "title-smoke",
        ] {
            paths.extend(manifest.resources[name].frames.iter().map(String::as_str));
        }
        for button in &manifest.screens["map"].buttons {
            for state in ["up", "over", "off"] {
                if let Some(resource) = manifest
                    .resources
                    .get(&format!("button-{}-{state}", button.id))
                {
                    paths.extend(resource.frames.iter().map(String::as_str));
                }
            }
        }
        let distinct = paths.iter().copied().collect::<BTreeSet<_>>().len();
        assert!(distinct > 32);
        let mut cache = TextureCache::new();
        let mut loads = 0;
        for _ in 0..10 {
            for path in &paths {
                cache.get_or_insert_with(path, || loads += 1);
            }
        }
        assert_eq!(loads, distinct, "warm map must not decode/upload again");
    }

    #[test]
    fn streamed_animation_evicts_only_lru_entries_and_drops_their_values() {
        struct Resident(Rc<Cell<usize>>);
        impl Drop for Resident {
            fn drop(&mut self) {
                self.0.set(self.0.get() - 1);
            }
        }
        let resident = Rc::new(Cell::new(0));
        let load = || {
            resident.set(resident.get() + 1);
            Resident(Rc::clone(&resident))
        };
        let mut cache = TextureCache::new();
        for frame in 0..TEXTURE_CACHE_CAPACITY {
            cache.get_or_insert_with(&frame.to_string(), load);
        }
        cache.get_or_insert_with("0", || panic!("cache hit must not load"));
        for frame in TEXTURE_CACHE_CAPACITY..TEXTURE_CACHE_CAPACITY * 3 {
            cache.get_or_insert_with(&frame.to_string(), load);
            assert_eq!(resident.get(), TEXTURE_CACHE_CAPACITY);
            assert_eq!(cache.entries.len(), TEXTURE_CACHE_CAPACITY);
            cache.get_or_insert_with("0", || panic!("recent texture was evicted"));
        }
        assert!(!cache.entries.iter().any(|(key, _)| key == "1"));
        let mut reloaded = false;
        cache.get_or_insert_with("1", || {
            reloaded = true;
            load()
        });
        assert!(reloaded, "evicted textures must load on their next use");
        assert_eq!(resident.get(), TEXTURE_CACHE_CAPACITY);
        drop(cache);
        assert_eq!(resident.get(), 0);
    }
}
