//! Original Flash menu timelines, kept separate from gameplay sprite exports.
use crate::{game::Game, presentation::Bonuses};
use macroquad::prelude::*;
use serde::Deserialize;
use std::{
    cell::RefCell,
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

pub const FPS: f64 = 25.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Intro,
    Title,
    Select,
    Credits,
    Help,
    Scores,
    Playing,
    Paused,
    Dead,
    Complete,
    Final,
    GameHelp,
    Ending,
}

impl Screen {
    pub fn from_capture_name(name: &str) -> Option<Self> {
        Some(match name {
            "intro" => Self::Intro,
            "title" => Self::Title,
            "select" => Self::Select,
            "credits" => Self::Credits,
            "help" => Self::Help,
            "scores" => Self::Scores,
            "paused" => Self::Paused,
            "dead" => Self::Dead,
            "complete" => Self::Complete,
            "final" => Self::Final,
            "game-help" => Self::GameHelp,
            "ending" => Self::Ending,
            _ => return None,
        })
    }

    pub fn resource(self) -> Option<&'static str> {
        Some(match self {
            Self::Intro => "intro",
            Self::Title => "title",
            Self::Select => "select",
            Self::Credits => "credits",
            Self::Help => "help",
            Self::Scores => "scores",
            Self::Playing => return None,
            Self::Paused => "paused",
            Self::Dead => "dead",
            Self::Complete => "complete",
            Self::Final => "final",
            Self::GameHelp => "game-help",
            Self::Ending => "ending",
        })
    }

    pub fn over_game(self) -> bool {
        matches!(
            self,
            Self::Playing
                | Self::Paused
                | Self::Dead
                | Self::Complete
                | Self::Final
                | Self::GameHelp
        )
    }

    pub fn popup(self) -> bool {
        self.over_game() && self != Self::Playing
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Select,
    Title,
    Help,
    Credits,
    Scores,
    Play(usize),
    Resume,
    Retry,
    Next,
    Ending,
    Pause,
    GameHelp,
    Music,
    Effects,
    PreviousHelp,
    NextHelp,
    Offline,
}

fn action(name: &str, level: usize) -> Action {
    match name {
        "select" | "quit" => Action::Select,
        "title" => Action::Title,
        "help" => Action::Help,
        "credits" => Action::Credits,
        "scores" => Action::Scores,
        "play" => Action::Play(level),
        "resume" => Action::Resume,
        "retry" => Action::Retry,
        "next" => Action::Next,
        "ending" => Action::Ending,
        "pause" => Action::Pause,
        "game-help" => Action::GameHelp,
        "music" => Action::Music,
        "effects" => Action::Effects,
        "previous-help" => Action::PreviousHelp,
        "next-help" => Action::NextHelp,
        _ => Action::Offline,
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Resource {
    pub source_id: u32,
    pub source_frame: usize,
    pub x: f32,
    pub y: f32,
    pub frames: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Button {
    pub id: u32,
    pub action: String,
    pub x: f32,
    pub y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct PanelPose {
    pub x: f32,
    pub y: f32,
    pub alpha: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Layout {
    pub source_id: u32,
    pub source_frame: usize,
    pub buttons: Vec<Button>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LevelButton {
    pub level: usize,
    pub x: f32,
    pub y: f32,
    pub scale_x: f32,
}

#[derive(Deserialize)]
pub struct Manifest {
    pub fps: f64,
    pub resources: HashMap<String, Resource>,
    pub screens: HashMap<String, Layout>,
    pub levels: Vec<LevelButton>,
    pub popup_in: Vec<f32>,
    pub popup_out: Vec<f32>,
    pub ending_panel: Vec<PanelPose>,
    pub hud_help_in: Vec<f32>,
    pub hud_help_out: Vec<f32>,
}

impl Manifest {
    pub fn load(root: &Path) -> Result<Self, String> {
        let manifest: Self = serde_json::from_slice(
            &fs::read(root.join("ui").join("menus.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        if manifest.fps != FPS || manifest.levels.len() != 20 {
            return Err("Invalid original menu timing or level layout".into());
        }
        for resource in manifest.resources.values() {
            if resource.frames.is_empty() {
                return Err("Empty original menu resource".into());
            }
            for frame in &resource.frames {
                if !root.join(frame).is_file() {
                    return Err(format!("Missing original UI frame: {frame}"));
                }
            }
        }
        Ok(manifest)
    }

    pub fn popup_offset(&self, tick: usize, outgoing: bool) -> f32 {
        let offsets = if outgoing {
            &self.popup_out
        } else {
            &self.popup_in
        };
        offsets[tick.min(offsets.len() - 1)]
    }
}

#[derive(Default)]
pub struct Pointer {
    armed: Option<String>,
}

impl Pointer {
    pub fn update(
        &mut self,
        hovered: Option<&str>,
        pressed: bool,
        released: bool,
    ) -> Option<String> {
        if pressed {
            self.armed = hovered.map(str::to_owned);
        }
        if released {
            let armed = self.armed.take();
            return armed.filter(|key| hovered == Some(key.as_str()));
        }
        None
    }

    pub fn reset(&mut self) {
        self.armed = None;
    }
}

pub fn help_page(page: usize, forward: bool) -> usize {
    if forward {
        page % 6 + 1
    } else {
        (page + 4) % 6 + 1
    }
}

pub fn frame_index(tick: usize, count: usize, looping: bool) -> usize {
    if looping {
        tick % count
    } else {
        tick.min(count - 1)
    }
}

pub fn primary_action(screen: Screen, tick: usize, level: usize) -> Option<Action> {
    Some(match screen {
        Screen::Intro => Action::Title,
        Screen::Title => Action::Select,
        Screen::Select => Action::Play(level),
        Screen::Paused | Screen::GameHelp if tick >= 8 => Action::Resume,
        Screen::Dead if tick >= 8 => Action::Retry,
        Screen::Complete if tick >= 8 => Action::Next,
        Screen::Final if tick >= 8 => Action::Ending,
        Screen::Ending if tick >= 765 => Action::Title,
        _ => return None,
    })
}

pub fn slash_translation(tick: usize, offset: f32) -> Vec2 {
    let count = tick.saturating_sub(1).min(15) as f32;
    let direction = if offset > 0.0 { 1.0 } else { -1.0 };
    vec2(-2.0 * offset, 400.0) * (count / 15.0) * direction
}

pub fn draw_slash(texture: &Texture2D, tick: usize, offset: f32) {
    let a = 275.0 + offset;
    let b = 275.0 - offset;
    let movement = slash_translation(tick, offset);
    for (points, translation) in [
        (
            [vec2(0., 0.), vec2(a, 0.), vec2(b, 400.), vec2(0., 400.)],
            movement,
        ),
        (
            [vec2(a, 0.), vec2(550., 0.), vec2(550., 400.), vec2(b, 400.)],
            -movement,
        ),
    ] {
        draw_mesh(&Mesh {
            vertices: points
                .into_iter()
                .map(|point| {
                    Vertex::new(
                        point.x + translation.x,
                        point.y + translation.y,
                        0.,
                        point.x / 550.,
                        1. - point.y / 400.,
                        WHITE,
                    )
                })
                .collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: Some(texture.clone()),
        });
    }
}

pub struct Menus {
    pub manifest: Manifest,
    root: PathBuf,
    textures: RefCell<HashMap<String, Texture2D>>,
    score_font: Font,
    menu_font: Font,
    hud_font: Font,
    alert_font: Font,
    message_font: Font,
    pointer: Pointer,
}

pub struct View {
    pub screen: Screen,
    pub tick: usize,
    pub page: usize,
    pub page_tick: usize,
    pub level: usize,
    pub unlocked: usize,
    pub score: u32,
    pub total_score: u32,
    pub music_off: bool,
    pub effects_off: bool,
    pub popup_out: Option<usize>,
    pub bonuses: Bonuses,
}

impl Menus {
    pub fn load(root: &Path) -> Result<Self, String> {
        let manifest = Manifest::load(root)?;
        let bytes = fs::read(root.join("ui").join("score.ttf")).map_err(|e| e.to_string())?;
        let mut score_font = load_ttf_font_from_bytes(&bytes).map_err(|e| e.to_string())?;
        score_font.set_filter(FilterMode::Nearest);
        let bytes = fs::read(root.join("ui").join("menu.ttf")).map_err(|e| e.to_string())?;
        let mut menu_font = load_ttf_font_from_bytes(&bytes).map_err(|e| e.to_string())?;
        menu_font.set_filter(FilterMode::Nearest);
        let bytes = fs::read(root.join("ui").join("hud.ttf")).map_err(|e| e.to_string())?;
        let mut hud_font = load_ttf_font_from_bytes(&bytes).map_err(|e| e.to_string())?;
        hud_font.set_filter(FilterMode::Nearest);
        let bytes = fs::read(root.join("ui").join("alert.ttf")).map_err(|e| e.to_string())?;
        let mut alert_font = load_ttf_font_from_bytes(&bytes).map_err(|e| e.to_string())?;
        alert_font.set_filter(FilterMode::Nearest);
        let bytes = fs::read(root.join("ui").join("message.ttf")).map_err(|e| e.to_string())?;
        let mut message_font = load_ttf_font_from_bytes(&bytes).map_err(|e| e.to_string())?;
        message_font.set_filter(FilterMode::Nearest);
        Ok(Self {
            manifest,
            root: root.into(),
            textures: RefCell::new(HashMap::new()),
            score_font,
            menu_font,
            hud_font,
            alert_font,
            message_font,
            pointer: Pointer::default(),
        })
    }

    fn texture(&self, path: &str) -> Texture2D {
        self.textures
            .borrow_mut()
            .entry(path.into())
            .or_insert_with(|| {
                let bytes =
                    fs::read(self.root.join(path)).expect("Validated UI artwork disappeared");
                let texture = Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
                texture.set_filter(FilterMode::Nearest);
                texture
            })
            .clone()
    }

    fn rect(&self, name: &str, origin: Vec2, scale_x: f32) -> Rect {
        let resource = &self.manifest.resources[name];
        let texture = self.texture(&resource.frames[0]);
        Rect::new(
            origin.x + resource.x * scale_x,
            origin.y + resource.y,
            texture.width() * scale_x,
            texture.height(),
        )
    }

    fn draw(&self, name: &str, tick: usize, origin: Vec2, scale_x: f32, looping: bool) {
        self.draw_tinted(name, tick, origin, scale_x, looping, WHITE);
    }

    fn draw_tinted(
        &self,
        name: &str,
        tick: usize,
        origin: Vec2,
        scale_x: f32,
        looping: bool,
        color: Color,
    ) {
        let resource = &self.manifest.resources[name];
        let index = frame_index(tick, resource.frames.len(), looping);
        let texture = self.texture(&resource.frames[index]);
        draw_texture_ex(
            &texture,
            origin.x + resource.x * scale_x,
            origin.y + resource.y,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(texture.width() * scale_x, texture.height())),
                ..Default::default()
            },
        );
    }

    pub fn reset_pointer(&mut self) {
        self.pointer.reset();
    }

    pub fn draw_sky(&self) {
        self.draw("hud-sky", 0, Vec2::ZERO, 1.0, false);
    }

    pub fn draw_buildings(&self, layer: usize, x: f64) {
        self.draw(
            &format!("hud-buildings-{layer}"),
            0,
            vec2(x as f32, 0.0),
            1.0,
            false,
        );
    }

    pub fn draw_hud(&self, game: &Game, level: usize, score: u32) {
        self.draw(
            &format!("hud-health-{}", game.player.health.clamp(0, 3)),
            0,
            vec2(2.0, 376.0),
            1.0,
            false,
        );
        self.draw_hud_score(score, vec2(461.0, 376.0));
        self.draw_alert(game, vec2(207.0, 368.0));
        self.draw_hud_messages(game, level);
    }

    pub fn draw_hud_score(&self, score: u32, origin: Vec2) {
        self.draw("hud-score", 0, origin, 1.0, false);
        let label = format!("{score:07}");
        let width = measure_text(&label, Some(&self.hud_font), 12, 1.0).width;
        draw_text_ex(
            &label,
            origin.x + 85.0 - width,
            origin.y + 18.0,
            TextParams {
                font: Some(&self.hud_font),
                font_size: 12,
                color: Color::from_rgba(68, 113, 255, 255),
                ..Default::default()
            },
        );
    }

    pub fn draw_alert(&self, game: &Game, origin: Vec2) {
        let alpha = game.alert_presentation.alpha as f32;
        if alpha > 0.0 {
            self.draw_tinted(
                "hud-alert",
                0,
                origin,
                1.0,
                false,
                Color::new(1.0, 1.0, 1.0, alpha),
            );
            let label = &game.alert_presentation.text;
            let width = measure_text(label, Some(&self.alert_font), 22, 1.0).width;
            let color = if game.alert_ticks > 0 {
                Color::from_rgba(253, 0, 110, 255)
            } else {
                Color::from_rgba(68, 113, 255, 255)
            };
            draw_text_ex(
                label,
                origin.x + 67.5 - width * 0.5,
                origin.y + 25.0,
                TextParams {
                    font: Some(&self.alert_font),
                    font_size: 22,
                    color: Color { a: alpha, ..color },
                    ..Default::default()
                },
            );
        }
    }

    fn draw_hud_messages(&self, game: &Game, level: usize) {
        if let Some(boss) = game
            .actors
            .iter()
            .find(|actor| matches!(actor.id, 381 | 382))
        {
            self.draw("hud-boss", 0, vec2(7.0, 5.0), 1.0, false);
            self.draw(
                "hud-boss-bar",
                0,
                vec2(18.0, 11.0),
                boss.health.max(0) as f32 / 30.0,
                false,
            );
        }
        if !game.tutorial.text.is_empty() {
            let track = if game.tutorial.visible {
                &self.manifest.hud_help_in
            } else {
                &self.manifest.hud_help_out
            };
            let y = 415.0 + track[game.tutorial.tick.min(track.len() - 1)];
            self.draw("hud-help-panel", 0, vec2(31.0, y), 1.0, false);
            self.centered_lines(&game.tutorial.text, vec2(275.0, y + 21.0), 431.0, 11, 1.0);
        }
        if matches!(level, 10 | 20) {
            self.draw(
                &format!("hud-boss-intro-{}", level / 10),
                game.frame as usize,
                Vec2::ZERO,
                1.0,
                false,
            );
        } else if game.frame < 100 && !game.level.message.is_empty() {
            let alpha = (game.frame as f32 / 25.0)
                .min(1.0)
                .min((100.0 - game.frame as f32) / 25.0);
            self.draw_tinted(
                "offline-message",
                0,
                vec2(275.0, 70.0),
                1.0,
                false,
                Color::new(1.0, 1.0, 1.0, alpha),
            );
            self.centered_lines(
                &format!("{level:02}: {}", game.level.message),
                vec2(275.0, 69.0),
                214.0,
                14,
                alpha,
            );
        }
    }

    fn centered_lines(&self, content: &str, origin: Vec2, width: f32, size: u16, alpha: f32) {
        let font = if size == 14 {
            &self.message_font
        } else {
            &self.score_font
        };
        let content = content
            .replace("<br>", "\n")
            .replace("<br/>", "\n")
            .replace("\\n", "\n");
        let mut y = origin.y;
        for paragraph in content.lines() {
            let mut line = String::new();
            let mut lines = Vec::new();
            for word in paragraph.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && measure_text(&candidate, Some(font), size, 1.0).width > width
                {
                    lines.push(line);
                    line = word.into();
                } else {
                    line = candidate;
                }
            }
            lines.push(line);
            for line in lines {
                let measured = measure_text(&line, Some(font), size, 1.0).width;
                draw_text_ex(
                    &line,
                    origin.x - measured * 0.5,
                    y,
                    TextParams {
                        font: Some(font),
                        font_size: size,
                        color: Color::new(68.0 / 255.0, 113.0 / 255.0, 1.0, alpha),
                        ..Default::default()
                    },
                );
                y += size as f32 + 2.0;
            }
        }
    }

    pub fn hud_contains(&self, mouse: Vec2) -> bool {
        self.manifest.screens["hud"].buttons.iter().any(|button| {
            let state = if matches!(button.id, 1919 | 1927) {
                "_on_up"
            } else {
                "_up"
            };
            self.rect(
                &format!("button-{}{state}", button.id),
                vec2(button.x, button.y),
                button.scale_x,
            )
            .contains(mouse)
        })
    }

    pub fn draw_view(
        &mut self,
        view: &View,
        mouse: Vec2,
        pressed: bool,
        released: bool,
    ) -> Option<Action> {
        if self.textures.borrow().len() > 128 {
            self.textures.borrow_mut().clear();
        }
        let screen = view.screen;
        let offset = if screen.popup() {
            self.manifest.popup_offset(
                view.popup_out.unwrap_or(view.tick),
                view.popup_out.is_some(),
            )
        } else {
            0.0
        };
        let origin = if screen.popup() {
            vec2(275.0 + offset, 200.0)
        } else {
            Vec2::ZERO
        };
        if let Some(name) = screen.resource() {
            self.draw(name, view.tick, origin, 1.0, false);
        }
        if screen == Screen::Scores {
            for (label, y) in [
                ("OFFLINE".to_owned(), 150.0),
                ("YOUR LOCAL TOTAL".to_owned(), 220.0),
                (view.total_score.to_string(), 250.0),
            ] {
                let width = measure_text(&label, Some(&self.menu_font), 21, 1.0).width;
                draw_text_ex(
                    &label,
                    275.0 - width / 2.0,
                    y,
                    TextParams {
                        font: Some(&self.menu_font),
                        font_size: 21,
                        color: Color::from_rgba(68, 113, 255, 255),
                        ..Default::default()
                    },
                );
            }
        }
        if matches!(screen, Screen::Help | Screen::GameHelp) {
            let help_origin = if screen == Screen::Help {
                vec2(275.0, 193.0)
            } else {
                origin + vec2(0.0, -20.0)
            };
            self.draw(
                &format!("help-{}", view.page),
                view.page_tick,
                help_origin,
                1.0,
                true,
            );
        }
        if matches!(screen, Screen::Complete | Screen::Final | Screen::Dead) {
            self.draw_score(view, origin);
        }
        let mut buttons = Vec::new();
        if let Some(resource) = screen.resource() {
            buttons.extend(self.manifest.screens[resource].buttons.clone());
        }
        let ending_pose = if screen == Screen::Ending && view.tick >= 751 {
            let pose = self.manifest.ending_panel[(view.tick - 751).min(14)];
            for mut button in self.manifest.screens["ending-panel"].buttons.clone() {
                button.x += pose.x;
                button.y += pose.y;
                buttons.push(button);
            }
            let label = format!("your score is {}", view.total_score);
            let width = measure_text(&label, Some(&self.menu_font), 21, 1.0).width;
            draw_text_ex(
                &label,
                pose.x + 257.0 - width / 2.0,
                pose.y + 214.0,
                TextParams {
                    font: Some(&self.menu_font),
                    font_size: 21,
                    color: Color::new(68.0 / 255.0, 113.0 / 255.0, 1.0, pose.alpha),
                    ..Default::default()
                },
            );
            Some(pose)
        } else {
            None
        };
        if screen.over_game() {
            buttons.extend(
                self.manifest.screens["hud"]
                    .buttons
                    .iter()
                    .filter(|b| {
                        screen == Screen::Playing
                            || matches!(b.action.as_str(), "music" | "effects")
                    })
                    .cloned()
                    .map(|mut b| {
                        if screen.popup() {
                            b.x -= origin.x;
                            b.y -= origin.y;
                        }
                        b
                    }),
            );
        }
        if matches!(screen, Screen::Help | Screen::GameHelp) {
            for button in &self.manifest.screens[&format!("help-{}", view.page)].buttons {
                let mut button = button.clone();
                if screen == Screen::Help {
                    button.x += 275.0;
                    button.y += 193.0;
                } else {
                    button.y -= 20.0;
                }
                buttons.push(button);
            }
        }
        let interactive = view.popup_out.is_none() && (!screen.popup() || view.tick >= 8);
        let mut hovered = None;
        let mut choices = HashMap::new();
        for (index, button) in buttons.iter().enumerate() {
            if button.action == "submit" && view.total_score == 0 {
                continue;
            }
            let key = format!("button-{index}");
            let position = origin + vec2(button.x, button.y);
            let toggle = match button.action.as_str() {
                "music" => Some(view.music_off),
                "effects" => Some(view.effects_off),
                _ => None,
            };
            let stem = match toggle {
                Some(true) => format!("button-{}_off", button.id),
                Some(false) => format!("button-{}_on", button.id),
                None => format!("button-{}", button.id),
            };
            let mut bounds = self.rect(&format!("{stem}_up"), position, button.scale_x);
            bounds.h *= button.scale_y;
            let over = interactive && bounds.contains(mouse);
            let label = if over { "over" } else { "up" };
            // SimpleButton has only _up/_over, not a distinct pressed frame.
            self.draw_tinted(
                &format!("{stem}_{label}"),
                0,
                position,
                1.0,
                false,
                Color {
                    a: ending_pose
                        .filter(|_| matches!(button.id, 1794 | 1763))
                        .map_or(1.0, |p| p.alpha),
                    ..WHITE
                },
            );
            if over {
                hovered = Some(key.clone());
            }
            choices.insert(key, action(&button.action, view.level));
        }
        if screen == Screen::Select {
            for level in &self.manifest.levels {
                let enabled = level.level <= view.unlocked;
                let number = if enabled { level.level } else { 0 };
                let name = format!("level-{number}-up");
                let position = vec2(level.x, level.y);
                let over = enabled && self.rect(&name, position, level.scale_x).contains(mouse);
                self.draw(
                    &format!("level-{number}-{}", if over { "over" } else { "up" }),
                    0,
                    position,
                    level.scale_x,
                    false,
                );
                let key = format!("level-{}", level.level);
                if over {
                    hovered = Some(key.clone());
                }
                choices.insert(key, Action::Play(level.level));
            }
        }
        self.pointer
            .update(hovered.as_deref(), pressed, released)
            .and_then(|key| choices.remove(&key))
    }

    pub fn draw_offline_notice(&self, font: &Font, elapsed: f64) {
        let alpha = if elapsed < 1.0 {
            elapsed as f32
        } else if elapsed < 3.0 {
            1.0
        } else {
            (4.0 - elapsed).max(0.0) as f32
        };
        let resource = &self.manifest.resources["offline-message"];
        let texture = self.texture(&resource.frames[0]);
        draw_texture(
            &texture,
            275.0 + resource.x,
            70.0 + resource.y,
            Color::new(1.0, 1.0, 1.0, alpha),
        );
        let label = "OFFLINE - NO WEB SERVICES";
        let width = measure_text(label, Some(font), 10, 1.0).width;
        draw_text_ex(
            label,
            275.0 - width / 2.0,
            75.0,
            TextParams {
                font: Some(font),
                font_size: 10,
                color: Color::new(68.0 / 255.0, 113.0 / 255.0, 1.0, alpha),
                ..Default::default()
            },
        );
    }

    fn draw_score(&self, view: &View, origin: Vec2) {
        let blue = Color::from_rgba(68, 113, 255, 255);
        let number = |value: u32, right: f32, top: f32| {
            let value = value.to_string();
            let width = measure_text(&value, Some(&self.score_font), 11, 1.0).width;
            draw_text_ex(
                &value,
                origin.x + right - width,
                origin.y + top + 11.0,
                TextParams {
                    font: Some(&self.score_font),
                    font_size: 11,
                    color: blue,
                    ..Default::default()
                },
            );
        };
        let count = |value: u32, start: usize, increment: u32| {
            value.min((view.tick.saturating_sub(start) as u32).saturating_mul(increment))
        };
        if view.screen == Screen::Dead {
            number(count(view.total_score, 0, 1000), 91.0, -69.0);
        } else {
            let y = if view.screen == Screen::Final {
                0.0
            } else {
                -7.0
            };
            let counters = view
                .bonuses
                .counters(view.tick, view.score, view.total_score);
            for (index, top) in [-85.0, -65.0, -45.0, -25.0].into_iter().enumerate() {
                number(counters[index], 111.0, y + top + 2.0);
            }
            number(counters[4], 111.0, y - 3.0);
            number(counters[5], 111.0, y + 24.0);
        }
    }
}
