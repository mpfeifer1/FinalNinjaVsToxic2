use crate::{
    game::{Game, Input, ShotKind, Sound as Event, Status, distance, point, solid_tile},
    geometry::Point,
    level::Level,
    menus::{self, Action as MenuAction, Menus, Screen, View as MenuView},
    presentation::{Presentation, electric_arcs, mine_layers, player_registration},
    progress::Progress,
};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound},
    prelude::*,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
};

const WIDTH: f32 = 550.0;
const HEIGHT: f32 = 400.0;
const INK: Color = Color::new(0.025, 0.045, 0.09, 1.0);
const CYAN: Color = Color::new(0.3, 0.9, 0.95, 1.0);

fn tile_label(id: i32, alert: bool) -> &'static str {
    if id == 390 {
        "loop"
    } else if matches!(id, 321 | 322 | 361..=364) {
        if alert { "active" } else { "inactive" }
    } else {
        ""
    }
}

fn draw_sensor(a: Point, b: Point, strength: f64, frame: u32, camera: Point) {
    let a = relative(a, camera);
    let b = relative(b, camera);
    let wobble = ((frame as f64 * 6.0).to_radians().sin() * 0.25).abs();
    for (index, (rgb, opacity)) in [(16384146u32, 0.45), (16318714, 0.25), (15532282, 0.15)]
        .into_iter()
        .enumerate()
    {
        let color = Color::new(
            ((rgb >> 16) & 255) as f32 / 255.0,
            ((rgb >> 8) & 255) as f32 / 255.0,
            (rgb & 255) as f32 / 255.0,
            (strength * (opacity + wobble)).clamp(0.0, 1.0) as f32,
        );
        draw_line(
            a.x as f32,
            a.y as f32,
            b.x as f32,
            b.y as f32,
            (index + 1) as f32 * 3.0,
            color,
        );
    }
}
#[derive(Deserialize)]
struct Sprite {
    x: f32,
    y: f32,
    frames: Vec<String>,
    labels: HashMap<String, usize>,
    #[serde(default)]
    animations: HashMap<String, String>,
    #[serde(default)]
    flip_x: bool,
    #[serde(default)]
    flip_y: bool,
    #[serde(default)]
    translate_x: f32,
    #[serde(default)]
    translate_y: f32,
    #[serde(default)]
    rotation: f32,
    #[serde(default)]
    layers: Vec<String>,
}
#[derive(Deserialize)]
struct Manifest {
    sprites: HashMap<String, Sprite>,
    tiles: Vec<String>,
    audio: HashMap<String, String>,
}
struct Art {
    root: PathBuf,
    manifest: Manifest,
    textures: HashMap<String, Texture2D>,
    stealth_overlay: Option<Material>,
}

impl Art {
    fn load(root: PathBuf) -> Result<Self, String> {
        let manifest: Manifest =
            serde_json::from_slice(&fs::read(root.join("art.json")).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        for sprite in manifest.sprites.values() {
            for animation in sprite.animations.values() {
                if !manifest.sprites.contains_key(animation) {
                    return Err(format!("Missing nested animation: {animation}"));
                }
                for layer in &sprite.layers {
                    if !manifest.sprites.contains_key(layer) {
                        return Err(format!("Missing sprite layer: {layer}"));
                    }
                }
            }
            for frame in &sprite.frames {
                if !root.join(frame).is_file() {
                    return Err(format!("Missing original sprite: {frame}"));
                }
            }
        }
        Ok(Self {
            root,
            manifest,
            textures: HashMap::new(),
            stealth_overlay: None,
        })
    }
    fn sprite(
        &mut self,
        name: &str,
        label: &str,
        tick: u32,
        pos: Point,
        rotation: f32,
        tint: Color,
    ) {
        let Some(mut sprite) = self.manifest.sprites.get(name) else {
            return;
        };
        let mut label = label;
        if let Some(animation) = sprite.animations.get(label)
            && let Some(nested) = self.manifest.sprites.get(animation)
        {
            sprite = nested;
            label = "";
        }
        if !sprite.layers.is_empty() {
            let layers = sprite.layers.clone();
            for layer in layers {
                self.sprite(&layer, "", tick, pos, rotation, tint);
            }
            return;
        }
        if sprite.frames.is_empty() {
            return;
        }
        let start = sprite.labels.get(label).copied().unwrap_or(0);
        let end = sprite
            .labels
            .values()
            .copied()
            .filter(|n| *n > start)
            .min()
            .unwrap_or(sprite.frames.len());
        let frame = start + tick as usize % (end - start).max(1);
        let path = &sprite.frames[frame.min(sprite.frames.len() - 1)];
        let texture = self.textures.entry(path.clone()).or_insert_with(|| {
            let bytes =
                fs::read(self.root.join(path)).expect("Previously validated sprite disappeared");
            let texture = Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
            texture.set_filter(FilterMode::Nearest);
            texture
        });
        let pos = point(
            pos.x
                + (sprite.translate_x * rotation.cos() - sprite.translate_y * rotation.sin())
                    as f64,
            pos.y
                + (sprite.translate_x * rotation.sin() + sprite.translate_y * rotation.cos())
                    as f64,
        );
        let rotation = rotation + sprite.rotation.to_radians();
        draw_texture_ex(
            texture,
            pos.x as f32
                + if sprite.flip_x {
                    -sprite.x - texture.width()
                } else {
                    sprite.x
                },
            pos.y as f32
                + if sprite.flip_y {
                    -sprite.y - texture.height()
                } else {
                    sprite.y
                },
            tint,
            DrawTextureParams {
                rotation,
                flip_x: sprite.flip_x,
                flip_y: sprite.flip_y,
                pivot: Some(vec2(pos.x as f32, pos.y as f32)),
                ..Default::default()
            },
        );
    }
    fn tile(&mut self, id: i32, pos: Point, frame: u32, alert: bool) {
        self.tile_tinted(id, pos, frame, alert, WHITE);
    }
    fn tile_tinted(&mut self, id: i32, pos: Point, frame: u32, alert: bool, tint: Color) {
        if id <= 0 {
            return;
        }
        let Some(name) = self.manifest.tiles.get(id as usize).cloned() else {
            return;
        };
        if matches!(id, 354 | 355) && !alert {
            return;
        }
        let label = tile_label(id, alert);
        self.sprite(&name, label, frame, pos, 0.0, tint);
    }
}

fn stealth_overlay_material() -> Result<Material, String> {
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec4 color;
varying mediump vec2 uv;
varying mediump vec2 screen_uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    screen_uv = gl_Position.xy * 0.5 + 0.5;
    uv = texcoord;
    color = color0 / 255.0;
}"#,
            fragment: r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying mediump vec2 uv;
varying mediump vec2 screen_uv;
uniform sampler2D Texture;
uniform sampler2D _ScreenTexture;
uniform float Overlay;
uniform float AlertOffset;
void main() {
    vec4 mark = texture2D(Texture, uv) * color;
    vec3 base = texture2D(_ScreenTexture, screen_uv).rgb;
    vec3 low = 2.0 * base * mark.rgb;
    vec3 high = 1.0 - 2.0 * (1.0 - base) * (1.0 - mark.rgb);
    vec3 overlay = mix(low, high, step(vec3(0.5), base));
    if (Overlay > 1.5) {
        gl_FragColor = vec4(clamp(base + vec3(0.0, AlertOffset, AlertOffset), 0.0, 1.0), 1.0);
    } else {
        gl_FragColor = vec4(mix(max(base, mark.rgb), overlay, Overlay), mark.a);
    }
}"#,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("Overlay", UniformType::Float1),
                UniformDesc::new("AlertOffset", UniformType::Float1),
            ],
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                alpha_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .map_err(|error| error.to_string())
}

struct Audio {
    sounds: HashMap<String, Sound>,
    muted: bool,
    effects_muted: bool,
    music: Option<String>,
}
impl Audio {
    async fn load(art: &Art, muted: bool) -> Self {
        let mut sounds = HashMap::new();
        for (name, path) in &art.manifest.audio {
            if let Ok(bytes) = fs::read(art.root.join(path))
                && let Ok(sound) = load_sound_from_bytes(&bytes).await
            {
                sounds.insert(name.clone(), sound);
            }
        }
        Self {
            sounds,
            muted,
            effects_muted: muted,
            music: None,
        }
    }
    fn find(&self, name: &str) -> Option<&Sound> {
        self.sounds.get(name).or_else(|| {
            let suffix = format!(".{name}_");
            self.sounds
                .iter()
                .find(|(key, _)| key.contains(&suffix))
                .map(|(_, v)| v)
        })
    }
    fn effect(&self, event: Event) {
        if self.effects_muted {
            return;
        }
        let name = match event {
            Event::Star => "wom",
            Event::Shot => "shot",
            Event::Impact => "star_hit",
            Event::Coin => "coins",
            Event::Hurt => "aiiee",
            Event::EnemyDie => "smithdie",
            Event::Alert => "alert",
            Event::Electric => "electric",
            Event::Complete => "yatta",
        };
        if let Some(sound) = self.find(name) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: 0.45,
                },
            );
        }
    }
    fn set_music(&mut self, in_game: bool) {
        let desired = if in_game { "GameMusic" } else { "MenuMusic" };
        if self.music.as_deref() == Some(desired) {
            return;
        }
        if let Some(old) = &self.music
            && let Some(sound) = self.find(old)
        {
            stop_sound(sound);
        }
        self.music = Some(desired.into());
        if !self.muted
            && let Some(sound) = self.find(desired)
        {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: 0.25,
                },
            );
        }
    }
    fn toggle(&mut self) {
        self.muted = !self.muted;
        if let Some(name) = self.music.take() {
            if let Some(sound) = self.find(&name) {
                stop_sound(sound);
            }
            self.set_music(name == "GameMusic");
        }
    }
}

#[derive(Default)]
struct Options {
    level: Option<usize>,
    smoke: Option<u32>,
    screenshot: Option<PathBuf>,
    self_test: bool,
    smoke_stealth: bool,
    smoke_alert: bool,
    menu_screen: Option<Screen>,
    menu_page: usize,
    menu_tick: usize,
    menu_pointer: Option<Vec2>,
    menu_unlocked: Option<usize>,
    menu_score: Option<u32>,
    menu_sound_on: bool,
    menu_notice: bool,
    menu_capture: bool,
}

fn asset_root() -> Result<PathBuf, String> {
    let beside_exe = env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("Executable has no folder")?
        .join("assets")
        .join("finalninja");
    if beside_exe.join("art.json").is_file() {
        return Ok(beside_exe);
    }
    let development = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    if development.join("art.json").is_file() {
        return Ok(development);
    }
    Err("Cannot find assets\\finalninja beside the executable".into())
}
fn load_level(root: &Path, number: usize) -> Result<Level, String> {
    Level::from_xml(
        &fs::read_to_string(root.join(format!("level{number:02}.xml")))
            .map_err(|e| e.to_string())?,
    )
}

pub fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        if arg.starts_with("--menu-") {
            options.menu_capture = true;
        }
        match arg.as_str() {
            "--level" => {
                let level = args
                    .next()
                    .ok_or("--level requires 1..20")?
                    .parse::<usize>()
                    .map_err(|e| e.to_string())?;
                if !(1..=20).contains(&level) {
                    return Err("--level must be 1..20".into());
                }
                options.level = Some(level);
            }
            "--smoke-test" => {
                options.smoke = Some(
                    args.next()
                        .ok_or("--smoke-test requires a frame count")?
                        .parse::<u32>()
                        .map_err(|e| e.to_string())?
                        .max(1),
                );
            }
            "--screenshot" => {
                options.screenshot = Some(
                    args.next()
                        .ok_or("--screenshot requires a PNG path")?
                        .into(),
                )
            }
            "--self-test" => options.self_test = true,
            "--menu-screen" => {
                options.menu_screen = Some(
                    Screen::from_capture_name(&args.next().ok_or("--menu-screen requires a name")?)
                        .ok_or("Unknown menu screen")?,
                );
            }
            "--menu-page" => {
                options.menu_page = args
                    .next()
                    .ok_or("--menu-page requires 1..6")?
                    .parse::<usize>()
                    .map_err(|e| e.to_string())?;
                if !(1..=6).contains(&options.menu_page) {
                    return Err("--menu-page must be 1..6".into());
                }
            }
            "--menu-tick" => {
                options.menu_tick = args
                    .next()
                    .ok_or("--menu-tick requires a frame")?
                    .parse::<usize>()
                    .map_err(|e| e.to_string())?;
            }
            "--menu-pointer" => {
                let position = args.next().ok_or("--menu-pointer requires X,Y")?;
                let (x, y) = position
                    .split_once(',')
                    .ok_or("--menu-pointer requires X,Y")?;
                options.menu_pointer = Some(vec2(
                    x.parse::<f32>().map_err(|e| e.to_string())?,
                    y.parse::<f32>().map_err(|e| e.to_string())?,
                ));
            }
            "--menu-unlocked" => {
                let unlocked = args
                    .next()
                    .ok_or("--menu-unlocked requires 1..20")?
                    .parse::<usize>()
                    .map_err(|e| e.to_string())?;
                if !(1..=20).contains(&unlocked) {
                    return Err("--menu-unlocked must be 1..20".into());
                }
                options.menu_unlocked = Some(unlocked);
            }
            "--menu-score" => {
                options.menu_score = Some(
                    args.next()
                        .ok_or("--menu-score requires a score")?
                        .parse::<u32>()
                        .map_err(|e| e.to_string())?,
                );
            }
            "--menu-sound-on" => options.menu_sound_on = true,
            "--menu-notice" => options.menu_notice = true,
            "--smoke-stealth" => options.smoke_stealth = true,
            "--smoke-alert" => options.smoke_alert = true,
            "--help" => {
                println!(
                    "FinalNinja [--level 1..20] [--self-test] [--smoke-test FRAMES] [--smoke-stealth] [--smoke-alert] [--screenshot PATH] [--menu-screen intro|title|select|credits|help|scores|paused|dead|complete|final|game-help|ending --menu-page 1..6 --menu-tick N --menu-pointer X,Y --menu-unlocked 1..20 --menu-score N --menu-sound-on --menu-notice]"
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown option: {arg}")),
        }
    }
    if options.smoke_stealth && options.smoke.is_none() {
        return Err("--smoke-stealth requires --smoke-test".into());
    }
    if options.smoke_alert && options.smoke.is_none() {
        return Err("--smoke-alert requires --smoke-test".into());
    }
    if options.menu_capture && options.smoke.is_none() {
        return Err(
            "--menu-screen requires --smoke-test (capture never changes saved progress)".into(),
        );
    }
    let root = asset_root()?;
    let art = Art::load(root)?;
    if options.self_test {
        menus::Manifest::load(&art.root)?;
        for number in 1..=20 {
            let level = load_level(&art.root, number)?;
            let mut game = Game::new(level.clone())?;
            for tick in 0..250 {
                if game.status != Status::Playing {
                    game = Game::new(level.clone())?;
                }
                game.step(Input {
                    horizontal: if tick < 40 { 1 } else { 0 },
                    jump: tick % 40 < 10,
                    aim: point(500.0, 0.0),
                    ..Default::default()
                });
                if !game.player.pos.x.is_finite() || !game.player.pos.y.is_finite() {
                    return Err(format!("Non-finite player position in level {number}"));
                }
            }
        }
        println!(
            "Final Ninja: 20 original maps loaded, assets validated, 5,000 simulation ticks completed."
        );
        return Ok(());
    }
    macroquad::Window::from_config(
        Conf {
            window_title: "Final Ninja - native Rust".into(),
            window_width: 1100,
            window_height: 800,
            window_resizable: true,
            sample_count: 1,
            ..Default::default()
        },
        async move {
            if let Err(error) = application(art, options).await {
                eprintln!("Final Ninja: {error}");
                std::process::exit(1);
            }
        },
    );
    Ok(())
}

async fn application(mut art: Art, options: Options) -> Result<(), String> {
    art.stealth_overlay = Some(stealth_overlay_material()?);
    let mut menus = Menus::load(&art.root)?;
    let font_bytes = fs::read(art.root.join("font.ttf")).map_err(|e| e.to_string())?;
    let mut font = load_ttf_font_from_bytes(&font_bytes).map_err(|e| e.to_string())?;
    font.set_filter(FilterMode::Nearest);
    let save_path = env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("FinalNinjaVsToxic2")
        .join("final-ninja.json");
    let mut progress = Progress::load(&save_path);
    let mut audio = Audio::load(&art, progress.muted || options.smoke.is_some()).await;
    audio.effects_muted = progress.effects_muted || options.smoke.is_some();
    let mut number = options.level.unwrap_or(1);
    let mut game = Game::new(load_level(&art.root, number)?)?;
    if options.smoke_alert {
        game.trigger_alert();
    }
    let mut screen = if let Some(screen) = options.menu_screen {
        screen
    } else if options.level.is_some() || options.smoke.is_some() {
        Screen::Playing
    } else {
        Screen::Intro
    };
    let target = render_target(WIDTH as u32, HEIGHT as u32);
    target.texture.set_filter(FilterMode::Nearest);
    let transition_target = render_target(WIDTH as u32, HEIGHT as u32);
    transition_target.texture.set_filter(FilterMode::Nearest);
    let mut transition: Option<(f64, f32)> = None;
    let mut camera = camera_for(&game);
    let mut presentation = Presentation::new(game.player.pos, camera);
    let mut accumulator = 0.0;
    let mut rendered = 0;
    let mut saved = false;
    let mut notice = String::new();
    let mut fullscreen = false;
    let mut mouse_armed = false;
    let mut menu_time = 0.0;
    let mut previous_screen = screen;
    let mut page = options.menu_page.max(1);
    let mut page_time = 0.0;
    let mut popup_exit: Option<(Screen, f64)> = None;
    let mut deferred_restart = false;
    let mut offline_time = 0.0f64;
    loop {
        let delta = if options.smoke.is_some() {
            1.0 / menus::FPS
        } else {
            (get_frame_time() as f64).min(0.2)
        };
        page_time += delta;
        if let Some((time, _)) = transition.as_mut() {
            *time += delta;
            if *time >= 17.0 / menus::FPS {
                transition = None;
            }
        }
        if screen != previous_screen {
            if previous_screen != Screen::Intro && !screen.popup() && !previous_screen.popup() {
                set_camera(&Camera2D {
                    render_target: Some(transition_target.clone()),
                    ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIDTH, HEIGHT))
                });
                clear_background(BLACK);
                draw_texture_ex(
                    &target.texture,
                    0.0,
                    0.0,
                    WHITE,
                    DrawTextureParams {
                        flip_y: true,
                        ..Default::default()
                    },
                );
                set_default_camera();
                transition = Some((0.0, macroquad::rand::gen_range(-250.0, 250.0)));
            }
            menu_time = 0.0;
            menus.reset_pointer();
            previous_screen = screen;
        } else {
            menu_time += delta;
        }
        let mut menu_tick = if options.menu_screen.is_some() {
            options.menu_tick
        } else {
            (menu_time * menus::FPS) as usize
        };
        if screen == Screen::Intro && menu_tick >= 73 && options.menu_screen.is_none() {
            screen = Screen::Title;
        }
        if let Some((destination, time)) = popup_exit.as_mut() {
            *time += delta;
            if *time >= 9.0 / menus::FPS {
                screen = *destination;
                popup_exit = None;
                mouse_armed = false;
            }
        }
        let scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
        let viewport = vec2(
            (screen_width() - WIDTH * scale) * 0.5,
            (screen_height() - HEIGHT * scale) * 0.5,
        );
        let mouse = mouse_position();
        let mouse = vec2(
            (mouse.0 - viewport.x) / scale,
            (mouse.1 - viewport.y) / scale,
        );
        let mouse = options.menu_pointer.unwrap_or(mouse);
        let click = is_mouse_button_pressed(MouseButton::Left);
        let release = is_mouse_button_released(MouseButton::Left);
        if !is_mouse_button_down(MouseButton::Left) {
            mouse_armed = true;
        }
        if click && screen == Screen::Playing && menus.hud_contains(mouse) {
            mouse_armed = false;
        }
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::M) {
            audio.toggle();
            audio.effects_muted = audio.muted;
            progress.muted = audio.muted;
            progress.effects_muted = audio.effects_muted;
            if options.smoke.is_none()
                && let Err(error) = progress.save(&save_path)
            {
                notice = error;
            }
        }
        if (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P)) && popup_exit.is_none() {
            screen = match screen {
                Screen::Playing => Screen::Paused,
                Screen::Paused | Screen::GameHelp => {
                    popup_exit = Some((Screen::Playing, 0.0));
                    screen
                }
                Screen::Help | Screen::Credits | Screen::Scores | Screen::Select => Screen::Title,
                Screen::Intro => Screen::Title,
                Screen::Dead | Screen::Complete | Screen::Final => Screen::Select,
                _ => Screen::Title,
            };
        }
        if is_key_pressed(KeyCode::R) && screen.over_game() && popup_exit.is_none() {
            game = Game::new(load_level(&art.root, number)?)?;
            camera = camera_for(&game);
            presentation = Presentation::new(game.player.pos, camera);
            screen = Screen::Playing;
            accumulator = 0.0;
            saved = false;
        }
        audio.set_music(screen.over_game());
        if screen == Screen::Playing {
            accumulator += (get_frame_time() as f64).min(0.2);
            while accumulator >= crate::game::TICK_SECONDS {
                let input = Input {
                    horizontal: i32::from(is_key_down(KeyCode::D) || is_key_down(KeyCode::Right))
                        - i32::from(is_key_down(KeyCode::A) || is_key_down(KeyCode::Left)),
                    jump: is_key_down(KeyCode::W)
                        || is_key_down(KeyCode::Up)
                        || is_key_down(KeyCode::Space),
                    down: options.smoke_stealth
                        || is_key_down(KeyCode::S)
                        || is_key_down(KeyCode::Down),
                    mouse: mouse_armed && is_mouse_button_down(MouseButton::Left),
                    aim: point(mouse.x as f64 + camera.x, mouse.y as f64 + camera.y),
                };
                game.step(input);
                presentation.advance(game.player.pos, camera_for(&game));
                for event in &game.events {
                    audio.effect(*event);
                }
                accumulator -= crate::game::TICK_SECONDS;
            }
            screen = match game.status {
                Status::Dead => Screen::Dead,
                Status::Complete if number == 20 => Screen::Final,
                Status::Complete => Screen::Complete,
                _ => Screen::Playing,
            };
        } else {
            accumulator = 0.0;
        }
        if screen != Screen::Playing {
            presentation.snap();
        }
        let pose = presentation.sample(accumulator / crate::game::TICK_SECONDS);
        camera = pose.camera;
        if matches!(screen, Screen::Complete | Screen::Final) && !saved {
            if options.smoke.is_none() {
                progress.record(number, game.score, game.coins);
                if let Err(error) = progress.save(&save_path) {
                    notice = error;
                }
            }
            saved = true;
        }
        if screen != previous_screen {
            menu_time = 0.0;
            menu_tick = 0;
            previous_screen = screen;
            menus.reset_pointer();
        }
        set_camera(&Camera2D {
            render_target: Some(target.clone()),
            ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIDTH, HEIGHT))
        });
        clear_background(INK);
        if screen.over_game() {
            draw_game(&mut art, &game, camera, pose.player);
        } else {
            clear_background(Color::from_rgba(51, 51, 51, 255));
        }
        if screen.over_game() && game.alert_presentation.color_offset != 0.0 {
            let material = art.stealth_overlay.as_ref().unwrap();
            material.set_uniform("Overlay", 2.0f32);
            material.set_uniform(
                "AlertOffset",
                (game.alert_presentation.color_offset / 255.0) as f32,
            );
            gl_use_material(material);
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, WHITE);
            gl_use_default_material();
        }
        if screen.over_game() {
            draw_rectangle(0.0, 0.0, WIDTH, 28.0, Color::new(0.0, 0.01, 0.04, 0.9));
            text(
                &font,
                &format!(
                    "LEVEL {number:02}    HEALTH {}    CASH {}/{}    SCORE {}",
                    game.player.health.max(0),
                    game.coins,
                    game.total_coins,
                    game.score
                ),
                9.0,
                19.0,
                11,
                WHITE,
            );
            if game.alert_presentation.alpha > 0.0 {
                let alpha = game.alert_presentation.alpha as f32;
                draw_rectangle(
                    207.0,
                    368.0,
                    135.0,
                    30.0,
                    Color::new(0.0, 0.0, 0.0, alpha * 0.9),
                );
                let label = &game.alert_presentation.text;
                let width = measure_text(label, Some(&font), 22, 1.0).width;
                let rgb = if game.alert_ticks > 0 {
                    16580718u32
                } else {
                    4485631
                };
                let color = Color::from_rgba((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255);
                text(
                    &font,
                    label,
                    274.5 - width * 0.5,
                    393.0,
                    22,
                    Color { a: alpha, ..color },
                );
            } else {
                text(
                    &font,
                    "WASD / ARROWS    CLICK: THROW    HOLD: GRAPPLE    P: PAUSE    R: RETRY",
                    7.0,
                    394.0,
                    9,
                    LIGHTGRAY,
                );
            }
            if game.frame < 200 && !game.level.message.is_empty() {
                panel(20.0, 39.0, 510.0, 52.0);
                wrapped_text(
                    &font,
                    &game.level.message,
                    vec2(30.0, 55.0),
                    490.0,
                    10,
                    CYAN,
                );
            }
            draw_signs(&font, &game);
        }
        let score = options.menu_score.unwrap_or(game.score);
        let total_score = options.menu_score.unwrap_or_else(|| {
            progress
                .results
                .iter()
                .fold(0u32, |sum, result| sum.saturating_add(result.score))
                .saturating_add(if saved || !screen.over_game() {
                    0
                } else {
                    game.score
                })
        });
        let mut action = menus.draw_view(
            &MenuView {
                screen,
                tick: menu_tick,
                page,
                page_tick: if options.menu_screen.is_some() {
                    menu_tick
                } else {
                    (page_time * menus::FPS) as usize
                },
                level: number.min(progress.unlocked),
                unlocked: options.menu_unlocked.unwrap_or(progress.unlocked),
                score,
                total_score,
                music_off: audio.muted && !options.menu_sound_on,
                effects_off: audio.effects_muted && !options.menu_sound_on,
                popup_out: popup_exit.map(|(_, time)| (time * menus::FPS) as usize),
            },
            mouse,
            click,
            release,
        );
        if popup_exit.is_none()
            && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
        {
            action = menus::primary_action(screen, menu_tick, number.min(progress.unlocked));
        }
        if matches!(screen, Screen::Help | Screen::GameHelp) {
            if is_key_pressed(KeyCode::Right) {
                action = Some(MenuAction::NextHelp);
            } else if is_key_pressed(KeyCode::Left) {
                action = Some(MenuAction::PreviousHelp);
            }
        }
        if screen == Screen::Intro && release && action.is_none() {
            action = Some(MenuAction::Title);
        }
        if transition.is_some() {
            action = None;
            menus.reset_pointer();
        }
        let mut restart = deferred_restart && popup_exit.is_none();
        if restart {
            deferred_restart = false;
        }
        if let Some(action) = action {
            match action {
                MenuAction::Select if screen.popup() => popup_exit = Some((Screen::Select, 0.0)),
                MenuAction::Select => screen = Screen::Select,
                MenuAction::Title => screen = Screen::Title,
                MenuAction::Help => {
                    screen = Screen::Help;
                    page = 1;
                    page_time = 0.0;
                }
                MenuAction::GameHelp => {
                    screen = Screen::GameHelp;
                    page = 1;
                    page_time = 0.0;
                }
                MenuAction::Credits => screen = Screen::Credits,
                MenuAction::Scores => screen = Screen::Scores,
                MenuAction::Play(level) if level <= progress.unlocked => {
                    number = level;
                    restart = true;
                }
                MenuAction::Play(_) => {}
                MenuAction::Resume => popup_exit = Some((Screen::Playing, 0.0)),
                MenuAction::Pause => screen = Screen::Paused,
                MenuAction::Next | MenuAction::Retry => {
                    if action == MenuAction::Next {
                        number = (number + 1).min(20);
                    }
                    deferred_restart = true;
                    popup_exit = Some((Screen::Playing, 0.0));
                }
                MenuAction::Ending => screen = Screen::Ending,
                MenuAction::PreviousHelp | MenuAction::NextHelp => {
                    page = menus::help_page(page, action == MenuAction::NextHelp);
                    page_time = 0.0;
                    menus.reset_pointer();
                }
                MenuAction::Music | MenuAction::Effects => {
                    if action == MenuAction::Music {
                        audio.toggle();
                    } else {
                        audio.effects_muted = !audio.effects_muted;
                    }
                    progress.muted = audio.muted;
                    progress.effects_muted = audio.effects_muted;
                    if options.smoke.is_none()
                        && let Err(error) = progress.save(&save_path)
                    {
                        notice = error;
                    }
                }
                MenuAction::Offline => offline_time = 4.0,
            }
            mouse_armed = false;
        }
        if offline_time > 0.0 {
            offline_time -= delta;
            menus.draw_offline_notice(&font, 4.0 - offline_time);
        }
        if options.menu_notice {
            menus.draw_offline_notice(&font, 2.0);
        }
        if !notice.is_empty() {
            text(&font, &notice, 5.0, 382.0, 9, RED);
        }
        if let Some((time, offset)) = transition {
            menus::draw_slash(
                &transition_target.texture,
                (time * menus::FPS) as usize,
                offset,
            );
        }
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &target.texture,
            viewport.x,
            viewport.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WIDTH * scale, HEIGHT * scale)),
                flip_y: true,
                ..Default::default()
            },
        );
        if restart {
            game = Game::new(load_level(&art.root, number)?)?;
            camera = camera_for(&game);
            presentation = Presentation::new(game.player.pos, camera);
            screen = Screen::Playing;
            saved = false;
            accumulator = 0.0;
            mouse_armed = false;
        }
        rendered += 1;
        if options.smoke.is_some_and(|frames| rendered >= frames) {
            if let Some(path) = &options.screenshot {
                get_screen_data().export_png(&path.to_string_lossy());
            }
            println!(
                "Final Ninja: rendered {rendered} frames; level {number}; {} cached original sprites; player=({:.1},{:.1}); health={}.",
                art.textures.len(),
                game.player.pos.x,
                game.player.pos.y,
                game.player.health
            );
            break;
        }
        next_frame().await;
    }
    Ok(())
}

fn camera_for(game: &Game) -> Point {
    point(
        (game.player.pos.x - 275.0).clamp(0.0, (game.map.width as f64 * 64.0 - 550.0).max(0.0)),
        (game.player.pos.y - 210.0).clamp(0.0, (game.map.height as f64 * 64.0 - 400.0).max(0.0)),
    )
}
fn relative(p: Point, camera: Point) -> Point {
    point(p.x - camera.x, p.y - camera.y)
}
fn draw_game(art: &mut Art, game: &Game, camera: Point, visual_player: Point) {
    let registration = player_registration(point(
        visual_player.x - camera.x,
        visual_player.y - camera.y,
    ));
    let camera = point((camera.x + 0.5).floor(), (camera.y + 0.5).floor());
    let registration = point(registration.x + camera.x, registration.y + camera.y);
    let visual_player = point(registration.x, registration.y - 21.0);
    art.sprite(
        "com.nitrome.engine_specific.Back",
        "",
        game.frame,
        point(0.0, 0.0),
        0.0,
        WHITE,
    );
    for i in 0..8 {
        let x = ((i * 83) as f64 - game.frame as f64 * (2 + i % 3) as f64).rem_euclid(580.0) - 15.0;
        art.sprite(
            if i % 2 == 0 { "CarMC1" } else { "CarMC2" },
            "",
            0,
            point(x, 150.0 + (i * 29 % 200) as f64),
            0.0,
            WHITE,
        );
    }
    for layer in 0..=4 {
        if layer < game.level.layers.len() {
            let min_x = (camera.x / 64.0).floor().max(0.0) as usize;
            let min_y = (camera.y / 64.0).floor().max(0.0) as usize;
            for row in min_y..(min_y + 8).min(game.level.height) {
                for col in min_x..(min_x + 11).min(game.level.width) {
                    let id = game.level.layers[layer][row * game.level.width + col].unwrap_or(0);
                    if matches!(id, 320 | 331..=335 | 346..=353 | 356..=360 | 365..=382 | 390..=400)
                    {
                        continue;
                    }
                    art.tile(
                        id,
                        point(col as f64 * 64.0 - camera.x, row as f64 * 64.0 - camera.y),
                        game.frame,
                        game.map.alert,
                    );
                    if (336..=345).contains(&id) {
                        let blocked = [
                            game.map.tile(col as i32, row as i32 - 1),
                            game.map.tile(col as i32 + 1, row as i32),
                            game.map.tile(col as i32, row as i32 + 1),
                            game.map.tile(col as i32 - 1, row as i32),
                        ]
                        .map(|tile| solid_tile(tile, false));
                        for (index, (sprite, offset, rotation)) in
                            electric_arcs(blocked).into_iter().enumerate()
                        {
                            let phase =
                                (row * game.level.width + col) as u32 * 17 + index as u32 * 7;
                            art.sprite(
                                sprite,
                                "",
                                game.frame.wrapping_add(phase),
                                point(
                                    col as f64 * 64.0 - camera.x + offset.x,
                                    row as f64 * 64.0 - camera.y + offset.y,
                                ),
                                rotation.to_radians() as f32,
                                WHITE,
                            );
                        }
                    }
                }
            }
        }
        if layer != 2 {
            continue;
        }
        for device in &game.devices {
            let laser = matches!(device.id, 331..=334 | 356..=359);
            if laser {
                art.tile_tinted(
                    device.id,
                    relative(device.pos, camera),
                    game.frame,
                    game.map.alert,
                    Color::new(1.0, 1.0, 1.0, device.laser.alpha as f32),
                );
            }
            if let Some((a, b)) = device.beam {
                if laser {
                    continue;
                }
                draw_sensor(
                    a,
                    b,
                    device
                        .scanner
                        .as_ref()
                        .map_or(1.0, |scanner| scanner.strength),
                    game.frame,
                    camera,
                );
            }
            if matches!(device.id, 320 | 346..=353 | 391..=394) {
                if let Some(scanner) = &device.scanner
                    && scanner.turning
                {
                    art.sprite(
                        "Native.ScannerMC.rotor",
                        "",
                        0,
                        relative(scanner.mount(device.pos), camera),
                        (scanner.angle as f32 + 180.0).to_radians(),
                        WHITE,
                    );
                } else {
                    art.tile(
                        device.id,
                        relative(device.pos, camera),
                        game.frame,
                        game.map.alert,
                    );
                }
            }
        }
        for pickup in &game.pickups {
            if pickup.active && (pickup.id != 398 || game.target_challenge) {
                art.tile(
                    pickup.id,
                    relative(pickup.pos, camera),
                    game.frame,
                    game.map.alert,
                );
            }
        }
        for actor in &game.actors {
            if !actor.alive() {
                if matches!(actor.id, 381 | 382) && game.frame - actor.death_frame < 75 {
                    art.sprite(
                        "BossMC",
                        "dead",
                        game.frame - actor.death_frame,
                        relative(actor.pos, camera),
                        0.0,
                        WHITE,
                    );
                }
                continue;
            }
            if distance(actor.pos, game.player.pos) > 1600.0 {
                continue;
            }
            let p = relative(actor.pos, camera);
            let side = if actor.facing < 0 { "left" } else { "right" };
            match actor.id {
                377..=380 => {
                    let blade = actor.id >= 379;
                    let action = if blade {
                        match actor.mode {
                            0 | 4 => "wait",
                            1 => "run",
                            2 => "attack",
                            3 => "jump_attack",
                            5 => "into_defend",
                            6 => "defend",
                            _ => "deflect",
                        }
                    } else if actor.mode == 1 {
                        "fire"
                    } else {
                        "run"
                    };
                    let label = format!("{}_{}", action, side);
                    art.sprite(
                        if actor.id < 379 {
                            "GunManMC"
                        } else {
                            "BladeManMC"
                        },
                        &label,
                        if blade {
                            actor.state_ticks
                        } else {
                            actor.timer
                        },
                        p,
                        0.0,
                        WHITE,
                    );
                }
                381 | 382 => {
                    let label = if actor.mode == 0 { "stopped" } else { side };
                    art.sprite("BossBackMC", "", actor.timer, p, 0.0, WHITE);
                    art.sprite(
                        "GunMC",
                        "fire",
                        actor.timer,
                        p,
                        actor.aim.y.atan2(actor.aim.x) as f32,
                        WHITE,
                    );
                    if actor.id == 382 {
                        art.sprite(
                            "ChainsawMC",
                            "",
                            actor.timer,
                            p,
                            actor.sword_angle.to_radians() as f32,
                            WHITE,
                        );
                    }
                    art.sprite("BossMC", label, actor.timer, p, 0.0, WHITE);
                    draw_rectangle(120.0, 33.0, 310.0, 9.0, BLACK);
                    draw_rectangle(122.0, 35.0, 306.0 * actor.health as f32 / 30.0, 5.0, RED);
                }
                371 => {
                    art.sprite(
                        "SniperMC",
                        "",
                        actor.timer,
                        point(p.x - 32.0, p.y - 32.0),
                        0.0,
                        WHITE,
                    );
                    let target = relative(actor.sight, camera);
                    art.sprite("SightMC", "", actor.mode / 5, target, 0.0, WHITE);
                }
                365..=368 => {
                    if let Some((a, b)) = actor.sensor {
                        draw_sensor(a, b, actor.sensor_strength, game.frame, camera);
                    }
                    art.sprite(
                        "GunMC",
                        if actor.gun_frame.is_some() {
                            "fire"
                        } else {
                            "wait"
                        },
                        actor.gun_frame.unwrap_or(0),
                        p,
                        actor.aim.y.atan2(actor.aim.x) as f32,
                        WHITE,
                    );
                    art.sprite("FlyingGunMC", "", actor.timer, p, 0.0, WHITE);
                    if actor.shield_alpha > 0.0 {
                        let material = art.stealth_overlay.as_ref().unwrap().clone();
                        material.set_uniform("Overlay", 0.0f32);
                        gl_use_material(&material);
                        art.sprite(
                            "SmallShieldMC",
                            "",
                            0,
                            p,
                            0.0,
                            Color::new(1.0, 1.0, 1.0, actor.shield_alpha as f32),
                        );
                        gl_use_default_material();
                    }
                }
                _ => {
                    for (sprite, degrees) in mine_layers(actor.direction) {
                        art.sprite(
                            sprite,
                            "",
                            actor.timer,
                            p,
                            degrees.to_radians() as f32,
                            WHITE,
                        );
                    }
                }
            }
        }
        if let Some(rope) = &game.player.rope {
            if let Some(hook) = rope.nodes.first() {
                art.sprite(
                    "com.nitrome.engine_specific.LiveStar",
                    "",
                    0,
                    relative(*hook, camera),
                    0.0,
                    WHITE,
                );
            }
            let mut nodes = rope.nodes.clone();
            nodes.push(visual_player);
            for pair in nodes.windows(2) {
                let a = relative(pair[0], camera);
                let b = relative(pair[1], camera);
                draw_line(
                    a.x as f32, a.y as f32, b.x as f32, b.y as f32, 1.4, LIGHTGRAY,
                );
            }
        }
        let p = &game.player;
        let side = if p.facing < 0 { "left" } else { "right" };
        let state = if p.cloaked {
            "stealth".into()
        } else {
            format!(
                "{}_{}",
                if p.immunity > 50 {
                    "ouch"
                } else if p.rope.is_some() {
                    "swing"
                } else if p.grounded {
                    if p.running { "run" } else { "wait" }
                } else if p.wall != 0 {
                    "wall"
                } else if p.pos.y < p.previous.y {
                    "jump"
                } else {
                    "fall"
                },
                side
            )
        };
        let mut tint = if p.immunity > 0 && game.frame % 4 < 2 {
            Color::new(1.0, 1.0, 1.0, 0.35)
        } else {
            WHITE
        };
        tint.a *= p.stealth.body_alpha(p.cloaked) as f32;
        art.sprite(
            "PlayerMC",
            &state,
            game.frame,
            relative(registration, camera),
            0.0,
            tint,
        );
        if !p.cloaked && p.immunity <= 50 {
            let running = p.grounded && p.running;
            let (offset_x, offset_y, rest) = if running {
                let bob = [-23.0, -21.0, -22.0, -22.0, -23.0, -24.0];
                (6.0, 21.0 + bob[game.frame as usize % 6], "run_rest")
            } else if p.grounded {
                (10.0, 6.0, "wait_rest")
            } else if p.wall != 0 {
                (9.0, 4.0, "wall_rest")
            } else if p.pos.y < p.previous.y {
                (13.0, -6.0, "jump_rest")
            } else {
                (11.0, 0.0, "fall_rest")
            };
            let shoulder = point(
                visual_player.x - offset_x * p.facing as f64,
                visual_player.y + offset_y,
            );
            let aim = p
                .rope
                .as_ref()
                .and_then(|rope| rope.nodes.last().copied())
                .or_else(|| {
                    game.shots
                        .iter()
                        .find(|shot| shot.kind == ShotKind::Hook)
                        .map(|shot| shot.pos)
                });
            let rotation = aim.map_or(0.0, |target| {
                (target.y - shoulder.y).atan2(target.x - shoulder.x) as f32
                    - if p.facing < 0 {
                        std::f32::consts::PI
                    } else {
                        0.0
                    }
            });
            art.sprite(
                if p.facing < 0 {
                    "LeftArmMC"
                } else {
                    "RightArmMC"
                },
                if aim.is_some() {
                    if p.facing < 0 { "left" } else { "right" }
                } else {
                    rest
                },
                0,
                relative(shoulder, camera),
                rotation,
                tint,
            );
        }
        if p.stealth.outline > 0.0 {
            let overlay = art.stealth_overlay.as_ref().unwrap().clone();
            overlay.set_uniform("Overlay", 1.0f32);
            gl_use_material(&overlay);
            art.sprite(
                "StealthOutlineMC",
                "",
                0,
                relative(registration, camera),
                0.0,
                Color::new(1.0, 1.0, 1.0, p.stealth.outline as f32),
            );
            gl_use_default_material();
        }
        if p.stealth.eyes > 0.0 {
            art.sprite(
                "EyeGlowMC",
                "",
                0,
                relative(registration, camera),
                0.0,
                Color::new(1.0, 1.0, 1.0, p.stealth.eyes as f32),
            );
        }
        for shot in &game.shots {
            let name = if shot.kind == ShotKind::Bullet {
                "BulletMC"
            } else {
                "com.nitrome.engine_specific.LiveStar"
            };
            art.sprite(
                name,
                "",
                game.frame,
                relative(shot.pos, camera),
                shot.velocity.y.atan2(shot.velocity.x) as f32,
                WHITE,
            );
        }
        for effect in &game.effects {
            art.sprite(
                effect.sprite,
                "",
                effect.tick,
                relative(effect.pos, camera),
                0.0,
                WHITE,
            );
        }
    }
    let material = art.stealth_overlay.as_ref().unwrap().clone();
    material.set_uniform("Overlay", 0.0f32);
    gl_use_material(&material);
    for device in &game.devices {
        if let Some(spotlight) = &device.spotlight {
            let center = relative(spotlight.center(device.pos, game.frame), camera);
            if center.x < -45.0
                || center.x > f64::from(WIDTH) + 45.0
                || center.y < -45.0
                || center.y > f64::from(HEIGHT) + 240.0
                || (spotlight.alpha <= 0.0 && spotlight.beam_alpha <= 0.0)
            {
                continue;
            }
            art.tile_tinted(
                device.id,
                relative(point(device.pos.x + 32.0, device.pos.y + 32.0), camera),
                game.frame,
                game.map.alert,
                Color::new(1.0, 1.0, 1.0, spotlight.alpha as f32),
            );
            art.sprite(
                "SpotBeamMC",
                "",
                game.frame,
                center,
                0.0,
                Color::new(1.0, 1.0, 1.0, spotlight.beam_alpha as f32),
            );
        }
    }
    gl_use_default_material();
}

fn text(font: &Font, message: &str, x: f32, y: f32, size: u16, color: Color) {
    draw_text_ex(
        message,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}
fn panel(x: f32, y: f32, width: f32, height: f32) {
    draw_rectangle(x, y, width, height, Color::new(0.015, 0.035, 0.07, 0.96));
    draw_rectangle_lines(x, y, width, height, 1.0, CYAN);
}
fn wrapped_text(font: &Font, content: &str, origin: Vec2, width: f32, size: u16, color: Color) {
    let cleaned = content
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("\\n", "\n");
    let mut y = origin.y;
    for paragraph in cleaned.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.into()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && measure_text(&candidate, Some(font), size, 1.0).width > width {
                text(font, &line, origin.x, y, size, color);
                y += size as f32 + 4.0;
                line = word.into();
            } else {
                line = candidate;
            }
        }
        text(font, &line, origin.x, y, size, color);
        y += size as f32 + 4.0;
    }
}
fn draw_signs(font: &Font, game: &Game) {
    for sign in &game.level.signs {
        let layer = sign.layer.max(0) as usize;
        if layer >= game.level.layers.len() {
            continue;
        }
        if let Ok(index) = usize::try_from(sign.number)
            && game.level.layers[layer].get(index) == Some(&Some(1))
        {
            let origin = point(
                (index % game.level.width) as f64 * 64.0,
                (index / game.level.width) as f64 * 64.0,
            );
            if distance(origin, game.player.pos) < 160.0 {
                panel(20.0, 302.0, 510.0, 76.0);
                wrapped_text(font, &sign.text, vec2(30.0, 318.0), 490.0, 10, WHITE);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_exit_and_laser_layers_preserve_original_swf_timelines() {
        let art = Art::load(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("assets")
                .join("finalninja"),
        )
        .unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(art.root.join("art.json")).unwrap()).unwrap();
        let reference: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/motion.json")).unwrap();
        for timeline in reference["timelines"].as_array().unwrap() {
            let name = timeline["name"].as_str().unwrap();
            let parent = &art.manifest.sprites[name];
            let children = if name == "FinishMC" {
                vec![parent.animations[tile_label(390, false)].clone()]
            } else {
                parent.layers.clone()
            };
            assert_eq!(
                children.len(),
                timeline["children"].as_array().unwrap().len(),
                "{name}"
            );
            for (child, source) in children
                .iter()
                .zip(timeline["children"].as_array().unwrap())
            {
                assert_eq!(json["sprites"][child]["id"], source["id"]);
                let frames = &art.manifest.sprites[child].frames;
                assert_eq!(frames.len(), source["frames"].as_u64().unwrap() as usize);
                let distinct: std::collections::HashSet<_> = frames
                    .iter()
                    .map(|path| fs::read(art.root.join(path)).unwrap())
                    .collect();
                assert!(distinct.len() > 1, "{child} must visibly animate");
            }
        }
        assert_eq!(art.manifest.sprites["PlayerMC"].animations.len(), 17);
    }
}
