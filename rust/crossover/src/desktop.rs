use crate::{
    catalog::{ARENAS, CAMPAIGN, Character, Selection},
    controls::{Controls, PointerGesture},
    game::{Input, Outcome, Session, World},
    progress::Progress,
};
use final_ninja::{desktop::CrossoverRenderer, game::point, geometry::Point};
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound},
    prelude::*,
};
use std::{collections::HashMap, fs, path::PathBuf};
use toxic2::{assets::Assets, desktop::Renderer as ToxicRenderer};

const W: f32 = 1100.0;
const H: f32 = 800.0;
const CYAN: Color = Color::new(0.22, 0.87, 0.94, 1.0);
const LIME: Color = Color::new(0.61, 0.93, 0.28, 1.0);
const GOLD: Color = Color::new(1.0, 0.75, 0.25, 1.0);
const INK: Color = Color::new(0.025, 0.045, 0.08, 1.0);
const DIM: Color = Color::new(0.55, 0.66, 0.73, 1.0);
const GAME_RECT: Rect = Rect::new(110.0, 80.0, 880.0, 640.0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Splash,
    Home,
    Characters,
    Levels,
    Versus,
    Help,
    Credits,
    Playing,
    Paused,
    Results,
}

#[derive(Default)]
struct Options {
    smoke: Option<u32>,
    screenshot: Option<PathBuf>,
    scene: Option<String>,
    selection: Option<Selection>,
    character: Character,
    muted: bool,
}

fn assets_root() -> Result<PathBuf, String> {
    let mut candidates = vec![];
    if let Some(root) = std::env::var_os("CROSSOVER_ASSETS") {
        candidates.push(PathBuf::from(root));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        candidates.push(parent.join("assets"));
    }
    candidates.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("assets"),
    );
    candidates
        .into_iter()
        .find(|root| root.join("crossover").join("fusion.wav").is_file())
        .ok_or("Missing crossover assets. Run node tools\\prepare-crossover-assets.mjs, then rebuild the package.".into())
}

pub fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let root = assets_root()?;
    if args.iter().any(|a| a == "--self-test") {
        return self_test(&root);
    }
    if args.iter().any(|a| a == "--help") {
        println!(
            "Final Ninja vs Toxic 2\n--campaign ninja|toxic|secret|fusion|arena --level N\n--character ninja|toxic|fusion (singleplayer only)\n--scene splash|home|characters|levels|versus|help|credits\n--smoke-test FRAMES --screenshot PATH --mute --self-test"
        );
        return Ok(());
    }
    let mut options = Options::default();
    let mut campaign = "fusion".to_owned();
    let mut level = None;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "--mute" {
            options.muted = true;
            i += 1;
            continue;
        }
        let value = args
            .get(i + 1)
            .ok_or_else(|| format!("{flag} needs a value"))?;
        match flag {
            "--campaign" => campaign = value.clone(),
            "--level" => level = Some(value.parse::<usize>().map_err(|e| e.to_string())?),
            "--character" => {
                options.character = match value.as_str() {
                    "ninja" => Character::Ninja,
                    "toxic" => Character::Toxic,
                    "fusion" => Character::Fusion,
                    _ => return Err("Character must be ninja, toxic or fusion".into()),
                }
            }
            "--scene" => options.scene = Some(value.clone()),
            "--smoke-test" => {
                options.smoke = Some(value.parse::<u32>().map_err(|e| e.to_string())?.max(1))
            }
            "--screenshot" => options.screenshot = Some(value.into()),
            _ => return Err(format!("Unknown option: {flag}")),
        }
        i += 2;
    }
    if let Some(n) = level {
        options.selection = Some(match campaign.as_str() {
            "ninja" if (1..=20).contains(&n) => Selection::Ninja(n),
            "toxic" if (1..=20).contains(&n) => Selection::Toxic(n, false),
            "secret" if toxic2::game::SECRET_LEVELS.contains(&n) => Selection::Toxic(n, true),
            "fusion" if (1..=10).contains(&n) => Selection::Crossover(n),
            "arena" if (1..=5).contains(&n) => Selection::Arena(n),
            _ => return Err("Invalid campaign or level".into()),
        });
    }
    macroquad::Window::from_config(
        Conf {
            window_title: "Final Ninja vs Toxic 2".into(),
            window_width: 1100,
            window_height: 800,
            high_dpi: true,
            sample_count: 1,
            ..Default::default()
        },
        async move {
            if let Err(error) = application(root, options).await {
                eprintln!("Final Ninja vs Toxic 2: {error}");
                std::process::exit(1);
            }
        },
    );
    Ok(())
}

struct Audio {
    tracks: HashMap<&'static str, Sound>,
    effects: HashMap<&'static str, Sound>,
    current: &'static str,
    muted: bool,
}

impl Audio {
    async fn load(root: &std::path::Path, muted: bool) -> Result<Self, String> {
        let mut tracks = HashMap::new();
        for (name, file) in [
            ("title", "title.wav"),
            ("play", "fusion.wav"),
            ("boss", "chimera.wav"),
        ] {
            let bytes = fs::read(root.join("crossover").join(file)).map_err(|e| e.to_string())?;
            let sound = load_sound_from_bytes(&bytes)
                .await
                .map_err(|e| e.to_string())?;
            tracks.insert(name, sound);
        }
        let mut effects = HashMap::new();
        for (name, file) in [
            ("star", "finalninja\\sounds\\1941.wav"),
            ("shot", "finalninja\\sounds\\1941.wav"),
            ("throw", "toxic2\\original\\sounds\\52.wav"),
            ("collect", "toxic2\\original\\sounds\\44.wav"),
            ("explode", "toxic2\\original\\sounds\\40.wav"),
            ("hit", "toxic2\\original\\sounds\\46.wav"),
            ("jump", "toxic2\\original\\sounds\\50.wav"),
            ("complete", "toxic2\\original\\sounds\\36.wav"),
        ] {
            let bytes = fs::read(root.join(file)).map_err(|e| e.to_string())?;
            effects.insert(
                name,
                load_sound_from_bytes(&bytes)
                    .await
                    .map_err(|e| e.to_string())?,
            );
        }
        Ok(Self {
            tracks,
            effects,
            current: "",
            muted,
        })
    }

    fn music(&mut self, name: &'static str) {
        if self.current == name {
            return;
        }
        for sound in self.tracks.values() {
            stop_sound(sound);
        }
        self.current = name;
        if !self.muted
            && let Some(sound) = self.tracks.get(name)
        {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: 0.55,
                },
            );
        }
    }

    fn toggle(&mut self) {
        self.muted = !self.muted;
        let current = self.current;
        self.current = "";
        self.music(current);
    }

    fn effects(&self, names: &[&str]) {
        if self.muted {
            return;
        }
        for name in names.iter().take(6) {
            if let Some(sound) = self.effects.get(name) {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: false,
                        volume: 0.3,
                    },
                );
            }
        }
    }
}

fn health_frame(health: i32, maximum: i32, last_frame: usize) -> (usize, f32) {
    let value = health.clamp(0, maximum.max(1)) as f32 / maximum.max(1) as f32 * last_frame as f32;
    (value.floor() as usize, value.fract())
}

struct NativeGauge {
    frames: Vec<Texture2D>,
    fills: Vec<Rect>,
}

impl NativeGauge {
    fn load(images: Vec<Image>) -> Result<Self, String> {
        let mut fills = Vec::new();
        for pair in images.windows(2) {
            if pair[0].width != pair[1].width || pair[0].height != pair[1].height {
                return Err("Native health frames have different dimensions".into());
            }
            let width = usize::from(pair[0].width);
            let (mut left, mut top, mut right, mut bottom) =
                (width, usize::from(pair[0].height), 0, 0);
            for (i, (a, b)) in pair[0]
                .bytes
                .as_chunks::<4>()
                .0
                .iter()
                .zip(pair[1].bytes.as_chunks::<4>().0)
                .enumerate()
            {
                if a != b {
                    left = left.min(i % width);
                    top = top.min(i / width);
                    right = right.max(i % width + 1);
                    bottom = bottom.max(i / width + 1);
                }
            }
            if right == 0 {
                return Err("Native health frames have no changing gauge".into());
            }
            fills.push(Rect::new(
                left as f32,
                top as f32,
                (right - left) as f32,
                (bottom - top) as f32,
            ));
        }
        let frames = images
            .iter()
            .map(|image| {
                let texture = Texture2D::from_image(image);
                texture.set_filter(FilterMode::Nearest);
                texture
            })
            .collect();
        Ok(Self { frames, fills })
    }

    fn draw(&self, health: i32, maximum: i32, origin: Vec2) {
        let (frame, fraction) = health_frame(health, maximum, self.frames.len() - 1);
        draw_texture(&self.frames[frame], origin.x, origin.y, WHITE);
        if fraction > 0.0
            && let Some(fill) = self.fills.get(frame)
        {
            let mut source = *fill;
            source.w *= fraction;
            draw_texture_ex(
                &self.frames[frame + 1],
                origin.x + source.x,
                origin.y + source.y,
                WHITE,
                DrawTextureParams {
                    source: Some(source),
                    dest_size: Some(vec2(source.w, source.h)),
                    ..Default::default()
                },
            );
        }
    }
}

struct Art {
    splash: Texture2D,
    fusion: Texture2D,
    boss: Texture2D,
    toxic: Texture2D,
    ninja: CrossoverRenderer,
    toxic_world: Option<ToxicRenderer>,
    ninja_health: NativeGauge,
    toxic_health: NativeGauge,
    toxic_health_offset: Vec2,
    digit_advances: std::collections::BTreeMap<char, f32>,
}

impl Art {
    fn load(root: &std::path::Path, assets: &Assets) -> Result<Self, String> {
        let texture = |file| -> Result<Texture2D, String> {
            let bytes = fs::read(root.join("crossover").join(file)).map_err(|e| e.to_string())?;
            let t = Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
            t.set_filter(FilterMode::Nearest);
            Ok(t)
        };
        let toxic = Texture2D::from_rgba8(
            assets.atlas.width() as u16,
            assets.atlas.height() as u16,
            assets.atlas.as_raw(),
        );
        toxic.set_filter(FilterMode::Nearest);
        let ninja_health = NativeGauge::load(
            (0..=3)
                .map(|health| {
                    let bytes = fs::read(
                        root.join("finalninja")
                            .join("ui")
                            .join(format!("hud-health-{health}"))
                            .join("1.png"),
                    )
                    .map_err(|e| e.to_string())?;
                    Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, String>>()?,
        )?;
        let mut toxic_images = Vec::new();
        let mut toxic_health_offset = Vec2::ZERO;
        for health in 0..=4 {
            let geometry = assets
                .sprite_geometry(&format!("hud_health_{health}"), "default", 0, false)
                .ok_or("Missing original Toxic health artwork")?;
            let [x, y, w, h, ..] = geometry.source.map(|v| v as u32);
            let mut bytes = Vec::with_capacity((w * h * 4) as usize);
            for row in y..y + h {
                let start = ((row * assets.atlas.width() + x) * 4) as usize;
                bytes.extend_from_slice(&assets.atlas.as_raw()[start..start + w as usize * 4]);
            }
            toxic_images.push(Image {
                bytes,
                width: w as u16,
                height: h as u16,
            });
            toxic_health_offset = vec2(geometry.bounds[0], geometry.bounds[1]);
        }
        #[derive(serde::Deserialize)]
        struct Digits {
            numeric_advances: std::collections::BTreeMap<char, f32>,
        }
        let digits: Digits = serde_json::from_slice(
            &fs::read(root.join("toxic2").join("visuals.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(Self {
            splash: texture("splash.png")?,
            fusion: texture("fusion.png")?,
            boss: texture("chimera.png")?,
            toxic,
            ninja: CrossoverRenderer::load(root.join("finalninja"))?,
            toxic_world: None,
            ninja_health,
            toxic_health: NativeGauge::load(toxic_images)?,
            toxic_health_offset,
            digit_advances: digits.numeric_advances,
        })
    }

    fn toxic_sprite(
        &self,
        assets: &Assets,
        name: &str,
        state: &str,
        frame: u32,
        p: Vec2,
        flip: bool,
    ) {
        if let Some(geometry) = assets.sprite_geometry(name, state, frame, flip) {
            let r = geometry.source;
            let [x, y, w, h] = geometry.bounds;
            draw_texture_ex(
                &self.toxic,
                p.x + x,
                p.y + y,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(r[0], r[1], r[2], r[3])),
                    dest_size: Some(vec2(w, h)),
                    flip_x: geometry.flip_x,
                    flip_y: geometry.flip_y,
                    ..Default::default()
                },
            );
        }
    }

    fn character(&mut self, assets: &Assets, pose: CharacterPose) {
        let CharacterPose {
            character,
            position,
            frame,
            facing,
            moving,
            grounded,
            cloaked,
            duck,
            immune,
            sprite,
        } = pose;
        let tint = if cloaked {
            Color::new(0.5, 1.0, 0.9, 0.3)
        } else if immune && frame % 4 < 2 {
            Color::new(1.0, 1.0, 1.0, 0.4)
        } else {
            WHITE
        };
        match character {
            Character::Ninja => {
                let state = if duck {
                    "stealth".into()
                } else {
                    format!(
                        "{}_{}",
                        if !grounded {
                            "jump"
                        } else if moving {
                            "run"
                        } else {
                            "wait"
                        },
                        if facing < 0 { "left" } else { "right" }
                    )
                };
                self.ninja.player(
                    point(position.x as f64, position.y as f64 + 21.0),
                    &state,
                    frame,
                    tint,
                );
            }
            Character::Toxic => self.toxic_sprite(
                assets,
                "player",
                if !grounded {
                    "jump_right"
                } else if duck {
                    "duck_right"
                } else if moving {
                    "walk_right"
                } else {
                    "stand_right"
                },
                frame,
                position + vec2(0.0, 21.0),
                facing < 0,
            ),
            Character::Fusion => draw_texture_ex(
                &self.fusion,
                position.x - 28.0,
                position.y + 21.0 - 52.5,
                tint,
                DrawTextureParams {
                    source: Some(Rect::new(
                        sprite[0] as f32 * 64.0,
                        sprite[1] as f32 * 64.0,
                        64.0,
                        64.0,
                    )),
                    dest_size: Some(vec2(56.0, 56.0)),
                    flip_x: facing < 0,
                    ..Default::default()
                },
            ),
        }
        if cloaked && character != Character::Fusion {
            draw_circle(
                position.x + facing as f32 * 5.0,
                position.y - 12.0,
                2.0,
                CYAN,
            );
        }
    }
}

struct CharacterPose {
    character: Character,
    position: Vec2,
    frame: u32,
    facing: i32,
    moving: bool,
    grounded: bool,
    cloaked: bool,
    duck: bool,
    immune: bool,
    sprite: [u32; 2],
}

struct Ui {
    pointer: Vec2,
    click: bool,
    activate: bool,
    focus: usize,
    count: usize,
}

impl Ui {
    fn button(&mut self, label: &str, rect: Rect, accent: Color) -> bool {
        let selected = rect.contains(self.pointer) || self.count == self.focus;
        let pressed = (rect.contains(self.pointer) && self.click)
            || (self.count == self.focus && self.activate);
        self.count += 1;
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected {
                Color::new(accent.r * 0.16, accent.g * 0.16, accent.b * 0.16, 0.96)
            } else {
                Color::new(0.035, 0.065, 0.10, 0.95)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 2.0 } else { 1.0 },
            if selected {
                accent
            } else {
                Color::new(0.15, 0.24, 0.3, 1.0)
            },
        );
        draw_rectangle(rect.x, rect.y, 3.0, rect.h, accent);
        text(
            label,
            rect.x + 17.0,
            rect.y + rect.h * 0.5 + 7.0,
            23.0,
            if selected { WHITE } else { DIM },
        );
        pressed
    }
}

struct App {
    screen: Screen,
    character: Character,
    category: usize,
    session: Option<Session>,
    progress: Progress,
    focus: usize,
    buttons: usize,
    accumulator: f64,
    error: String,
    saved_result: bool,
    fullscreen: bool,
    pending: [Input; 2],
    pointer_gesture: PointerGesture,
}

impl App {
    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.focus = 0;
        self.accumulator = 0.0;
        self.pending = [Input::default(); 2];
        self.pointer_gesture = PointerGesture::default();
    }

    fn start(
        &mut self,
        selection: Selection,
        root: &std::path::Path,
        assets: &Assets,
        art: &mut Art,
    ) {
        let character = if matches!(selection, Selection::Arena(_)) {
            Character::Ninja
        } else {
            self.character
        };
        match Session::new(selection, character, &root.join("finalninja"), assets) {
            Ok(session) => {
                art.toxic_world = if let World::Toxic(g) = &session.world {
                    Some(ToxicRenderer::new(assets, g))
                } else {
                    None
                };
                self.session = Some(session);
                self.saved_result = false;
                self.error.clear();
                self.go(Screen::Playing);
            }
            Err(error) => self.error = error,
        }
    }
}

async fn application(root: PathBuf, options: Options) -> Result<(), String> {
    let assets = Assets::load_from(root.join("toxic2"))?;
    toxic2::desktop::init_fonts(&assets);
    let mut art = Art::load(&root, &assets)?;
    let mut progress = Progress::load();
    if options.smoke.is_some() || options.muted {
        progress.muted = true;
    }
    let mut audio = Audio::load(&root, progress.muted).await?;
    let mut app = App {
        screen: Screen::Splash,
        character: options.character,
        category: 3,
        session: None,
        progress,
        focus: 0,
        buttons: 0,
        accumulator: 0.0,
        error: String::new(),
        saved_result: false,
        fullscreen: false,
        pending: [Input::default(); 2],
        pointer_gesture: PointerGesture::default(),
    };
    if let Some(scene) = options.scene.as_deref() {
        app.screen = match scene {
            "splash" => Screen::Splash,
            "home" => Screen::Home,
            "characters" => Screen::Characters,
            "levels" => Screen::Levels,
            "versus" => Screen::Versus,
            "help" => Screen::Help,
            "credits" => Screen::Credits,
            _ => return Err("Unknown scene".into()),
        };
    }
    if let Some(selection) = options.selection {
        app.start(selection, &root, &assets, &mut art);
        if !app.error.is_empty() {
            return Err(app.error);
        }
    }
    let canvas = render_target(W as u32, H as u32);
    canvas.texture.set_filter(FilterMode::Nearest);
    let game_canvas = render_target(550, 400);
    game_canvas.texture.set_filter(FilterMode::Nearest);
    let mut frames = 0;
    loop {
        let scale = (screen_width() / W).min(screen_height() / H);
        let offset = vec2(
            (screen_width() - W * scale) * 0.5,
            (screen_height() - H * scale) * 0.5,
        );
        let (mx, my) = mouse_position();
        let pointer = (vec2(mx, my) - offset) / scale;
        if is_key_pressed(KeyCode::F11) {
            app.fullscreen = !app.fullscreen;
            set_fullscreen(app.fullscreen);
        }
        if is_key_pressed(KeyCode::M) {
            audio.toggle();
            app.progress.muted = audio.muted;
            if options.smoke.is_none()
                && let Err(error) = app.progress.save()
            {
                app.error = error;
            }
        }
        if is_key_pressed(KeyCode::F3) {
            app.progress.show_fps = !app.progress.show_fps;
            if options.smoke.is_none()
                && let Err(error) = app.progress.save()
            {
                app.error = error;
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            match app.screen {
                Screen::Playing => app.go(Screen::Paused),
                Screen::Paused => app.go(Screen::Playing),
                Screen::Home => app.go(Screen::Splash),
                Screen::Levels => app.go(Screen::Characters),
                _ => app.go(Screen::Home),
            }
        }
        if is_key_pressed(KeyCode::P) {
            if app.screen == Screen::Playing {
                app.go(Screen::Paused);
            } else if app.screen == Screen::Paused {
                app.go(Screen::Playing);
            }
        }
        if app.screen == Screen::Playing {
            if is_key_pressed(KeyCode::R) {
                let selection = app.session.as_ref().unwrap().selection;
                app.start(selection, &root, &assets, &mut art);
            }
            let session = app.session.as_mut().unwrap();
            let inputs = controls(session, pointer, &mut app.pointer_gesture);
            for (pending, current) in app.pending.iter_mut().zip(inputs) {
                let fire = pending.fire || current.fire;
                let bomb = pending.bomb || current.bomb;
                let cycle = pending.cycle || current.cycle;
                *pending = Input {
                    fire,
                    bomb,
                    cycle,
                    ..current
                };
            }
            let dt = 1.0 / session.tick_rate();
            app.accumulator += if options.smoke.is_some() {
                dt
            } else {
                f64::from(get_frame_time().min(0.1))
            };
            while app.accumulator >= dt {
                session.step(app.pending, &assets);
                for input in &mut app.pending {
                    input.fire = false;
                    input.bomb = false;
                    input.cycle = false;
                }
                audio.effects(&session.sounds);
                app.accumulator -= dt;
            }
            if session.outcome != Outcome::Playing {
                if !app.saved_result {
                    match session.outcome {
                        Outcome::Complete => {
                            app.progress.record(session.selection.key(), session.ticks)
                        }
                        Outcome::Winner(n) => app.progress.wins[n] += 1,
                        _ => {}
                    }
                    if options.smoke.is_none()
                        && let Err(error) = app.progress.save()
                    {
                        app.error = error;
                    }
                    app.saved_result = true;
                }
                app.go(Screen::Results);
            }
        }
        if app.screen == Screen::Results {
            app.session
                .as_mut()
                .unwrap()
                .animation
                .advance(f64::from(get_frame_time().min(0.1)));
        }
        audio.music(if matches!(app.screen, Screen::Playing | Screen::Paused) {
            if app
                .session
                .as_ref()
                .is_some_and(|s| s.boss.as_ref().is_some_and(|b| b.health > 0))
            {
                "boss"
            } else {
                "play"
            }
        } else {
            "title"
        });
        if matches!(
            app.screen,
            Screen::Playing | Screen::Paused | Screen::Results
        ) {
            render_game(
                &mut art,
                &assets,
                app.session.as_ref().unwrap(),
                &game_canvas,
            );
        }
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, W, H));
        camera.render_target = Some(canvas.clone());
        set_camera(&camera);
        clear_background(INK);
        let mut ui = Ui {
            pointer,
            click: is_mouse_button_pressed(MouseButton::Left),
            activate: app.screen != Screen::Playing
                && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)),
            focus: app.focus,
            count: 0,
        };
        if !matches!(
            app.screen,
            Screen::Playing | Screen::Paused | Screen::Results
        ) {
            background(&art, frames);
        }
        draw_screen(
            &mut app,
            &mut art,
            &assets,
            &root,
            &mut ui,
            &game_canvas,
            frames,
        );
        if !app.error.is_empty() {
            draw_rectangle(30.0, 733.0, W - 60.0, 32.0, MAROON);
            text(&app.error, 40.0, 755.0, 18.0, WHITE);
        }
        text(
            if audio.muted {
                "M  SOUND OFF"
            } else {
                "M  SOUND ON"
            },
            35.0,
            785.0,
            16.0,
            DIM,
        );
        text("F11  FULLSCREEN", 900.0, 785.0, 16.0, DIM);
        if app.progress.show_fps {
            text(
                &format!("{} FPS   F3: HIDE", get_fps()),
                663.0,
                785.0,
                17.0,
                LIME,
            );
        }
        app.buttons = ui.count;
        if app.buttons > 0 {
            if is_key_pressed(KeyCode::Tab)
                || is_key_pressed(KeyCode::Down) && app.screen != Screen::Playing
            {
                app.focus = (app.focus + 1) % app.buttons;
            } else if is_key_pressed(KeyCode::Up) && app.screen != Screen::Playing {
                app.focus = (app.focus + app.buttons - 1) % app.buttons;
            }
            app.focus %= app.buttons;
        }
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &canvas.texture,
            offset.x,
            offset.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(W * scale, H * scale)),
                flip_y: true,
                ..Default::default()
            },
        );
        frames += 1;
        if frames == 1 && options.smoke.is_some() {
            println!("Crossover ready");
        }
        if options.smoke.is_some_and(|limit| frames >= limit) {
            if let Some(file) = &options.screenshot {
                get_screen_data().export_png(&file.to_string_lossy());
            }
            println!(
                "Crossover rendered {frames} frames; {}.",
                app.session.as_ref().map_or_else(
                    || "menu".into(),
                    |s| format!(
                        "{}; ticks={}; health={}; outcome={:?}; animation={:?}; bombs={}",
                        s.selection.title(),
                        s.ticks,
                        s.world.health(),
                        s.outcome,
                        s.animation.clip,
                        s.native_bombs.as_ref().map_or_else(
                            || if let World::Toxic(g) = &s.world {
                                g.bombs.len()
                            } else {
                                0
                            },
                            |g| g.bombs.len()
                        )
                    )
                )
            );
            break;
        }
        next_frame().await;
    }
    Ok(())
}

fn controls(session: &Session, pointer: Vec2, gesture: &mut PointerGesture) -> [Input; 2] {
    let arena = session.rival.is_some();
    let camera = game_camera(session);
    let world_scale = if arena {
        550.0 / session.world.size().x as f32
    } else {
        1.0
    };
    let aim = point(
        f64::from((pointer.x - GAME_RECT.x) / GAME_RECT.w * 550.0 / world_scale) + camera.x,
        f64::from((pointer.y - GAME_RECT.y) / GAME_RECT.h * 400.0 / world_scale) + camera.y,
    );
    let axis = |left, right| i32::from(is_key_down(right)) - i32::from(is_key_down(left));
    let mouse = gesture.update(
        get_time(),
        is_mouse_button_pressed(MouseButton::Left),
        is_mouse_button_released(MouseButton::Left),
        is_mouse_button_down(MouseButton::Left),
        GAME_RECT.contains(pointer),
    );
    Controls {
        horizontal: [
            axis(KeyCode::A, KeyCode::D),
            axis(KeyCode::Left, KeyCode::Right),
        ],
        jump: [is_key_down(KeyCode::W), is_key_down(KeyCode::Up)],
        down: [is_key_down(KeyCode::S), is_key_down(KeyCode::Down)],
        mouse,
        aim,
        mouse_down: is_mouse_button_down(MouseButton::Left),
        click: GAME_RECT.contains(pointer) && is_mouse_button_pressed(MouseButton::Left),
        right_mouse: is_mouse_button_down(MouseButton::Right),
        star: is_key_pressed(KeyCode::J),
        hook: is_key_down(KeyCode::K),
        bomb: is_key_pressed(KeyCode::Space),
        space_down: is_key_down(KeyCode::Space),
        alternate_bomb: is_key_pressed(KeyCode::E),
        cycle: is_key_pressed(KeyCode::Q),
    }
    .inputs(session.character, &session.fighters, arena)
}

fn game_camera(session: &Session) -> Point {
    if session.rival.is_some() {
        let size = session.world.size();
        return point(0.0, (size.y - size.x * 400.0 / 550.0) * 0.5);
    }
    let size = session.world.size();
    let player = session.world.position();
    point(
        (player.x - 275.0).clamp(0.0, (size.x - 550.0).max(0.0)),
        (player.y - 210.0).clamp(0.0, (size.y - 400.0).max(0.0)),
    )
}

fn render_game(art: &mut Art, assets: &Assets, s: &Session, target: &RenderTarget) {
    let position = game_camera(s);
    let view_width = if s.rival.is_some() {
        s.world.size().x as f32
    } else {
        550.0
    };
    let mut camera =
        Camera2D::from_display_rect(Rect::new(0.0, 0.0, view_width, view_width * 400.0 / 550.0));
    camera.render_target = Some(target.clone());
    set_camera(&camera);
    clear_background(Color::new(0.035, 0.07, 0.11, 1.0));
    if s.layout.is_some() {
        draw_texture_ex(
            &art.splash,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(view_width, view_width * 400.0 / 550.0)),
                ..Default::default()
            },
        );
        draw_rectangle(
            0.0,
            0.0,
            view_width,
            view_width * 400.0 / 550.0,
            Color::new(0.0, 0.025, 0.025, 0.24),
        );
    }
    let relative = |p: Point| vec2((p.x - position.x) as f32, (p.y - position.y) as f32);
    match &s.world {
        World::Ninja(g) if s.rival.is_none() => art.ninja.draw(g, position, s.layout.is_none()),
        World::Ninja(g) => {
            for i in 0..g.map.tiles.len() {
                let id = g.map.tiles[i];
                if id > 0 {
                    art.ninja.tile(
                        id,
                        point(
                            (i % g.map.width) as f64 * 64.0 - position.x,
                            (i / g.map.width) as f64 * 64.0 - position.y,
                        ),
                        s.ticks,
                    );
                }
            }
        }
        World::Toxic(g) => {
            if let Some(renderer) = &mut art.toxic_world {
                renderer.crossover_world(assets, g, [position.x, position.y]);
            }
        }
    }
    if let Some(layout) = &s.layout {
        let width = layout.level.width;
        for (cells, crack) in [(&layout.toxic_tiles, false), (&layout.crates, true)] {
            for i in cells {
                let p = relative(point((i % width) as f64 * 64.0, (i / width) as f64 * 64.0));
                draw_rectangle(p.x, p.y, 64.0, 64.0, Color::from_rgba(27, 55, 44, 255));
                for y in 0..2 {
                    for x in 0..2 {
                        art.toxic_sprite(
                            assets,
                            "tile_12",
                            "",
                            0,
                            p + vec2(x as f32 * 32.0, y as f32 * 32.0),
                            false,
                        );
                    }
                }
                draw_rectangle_lines(p.x, p.y, 64.0, 64.0, 1.0, LIME);
                if crack {
                    for offset in [0.0, 24.0] {
                        draw_line(
                            p.x + 20.0 + offset,
                            p.y + 4.0,
                            p.x + 11.0 + offset,
                            p.y + 32.0,
                            2.5,
                            INK,
                        );
                        draw_line(
                            p.x + 11.0 + offset,
                            p.y + 32.0,
                            p.x + 26.0 + offset,
                            p.y + 57.0,
                            2.5,
                            INK,
                        );
                    }
                }
            }
        }
        for acid in &layout.acid {
            let p = relative(*acid);
            let y = p.y - 10.0 + (s.ticks as f32 * 0.2 + p.x).sin() * 2.0;
            draw_rectangle(p.x - 32.0, y, 64.0, 36.0, Color::new(0.2, 0.48, 0.1, 0.9));
            draw_line(p.x - 32.0, y, p.x + 32.0, y, 3.0, LIME);
        }
        if let Some(exit) = layout.exit {
            let p = relative(exit);
            let color = if s.exit_ready() { LIME } else { DIM };
            for n in 0..3 {
                draw_ellipse_lines(
                    p.x,
                    p.y - 5.0,
                    20.0 + n as f32 * 4.0,
                    31.0 + n as f32 * 3.0,
                    0.0,
                    1.5,
                    color,
                );
            }
        }
    }
    for cell in &s.cells {
        let p = relative(*cell);
        draw_poly(
            p.x,
            p.y + (s.ticks as f32 * 0.1).sin() * 4.0,
            6,
            12.0,
            s.ticks as f32 * 2.0,
            CYAN,
        );
        draw_circle(p.x, p.y, 5.0, LIME);
    }
    for drone in &s.drones {
        if drone.health > 0 {
            art.toxic_sprite(
                assets,
                "flyer_robot",
                "default",
                drone.age,
                relative(drone.position),
                drone.facing < 0,
            );
        }
    }
    if let Some(native) = &s.native_bombs {
        for blast in &native.blasts {
            art.toxic_sprite(
                assets,
                &format!("explosion{}", blast.kind),
                "",
                blast.age.saturating_sub(1),
                relative(point(blast.x, blast.y)),
                false,
            );
        }
        for bomb in &native.bombs {
            let p = relative(point(bomb.body.x, bomb.body.y));
            if bomb.kind == 3 {
                if let Some((state, blink, fuse)) = bomb.digger_layers() {
                    art.toxic_sprite(assets, "digger_shell", state, blink, p, false);
                    art.toxic_sprite(assets, "digger_fuse", "", fuse, p, false);
                }
            } else {
                art.toxic_sprite(
                    assets,
                    match bomb.kind {
                        2 => "platform_bomb",
                        4 => "walker_bomb",
                        _ => "basic_bomb",
                    },
                    if bomb.kind == 4 { "left" } else { "default" },
                    bomb.age,
                    p,
                    bomb.kind == 4 && bomb.body.direction == Some(toxic2::bomb::Direction::Right),
                );
            }
        }
    }
    if let Some(boss) = &s.boss
        && boss.health > 0
    {
        let p = relative(boss.position);
        let color = if boss.vulnerable() { LIME } else { CYAN };
        draw_circle_lines(p.x, p.y, 63.0, 3.0, color);
        draw_texture_ex(
            &art.boss,
            p.x - 56.0,
            p.y - 56.0,
            if boss.immunity > 0 { RED } else { WHITE },
            DrawTextureParams {
                rotation: boss.age as f32 * 0.015,
                pivot: Some(p),
                ..Default::default()
            },
        );
        if boss.age % 180 < 35 {
            let target = relative(s.world.position());
            draw_line(
                p.x,
                p.y,
                target.x,
                target.y,
                1.0,
                Color::new(1.0, 0.3, 0.15, 0.5),
            );
        }
    }
    for shot in &s.projectiles {
        let p = relative(shot.position);
        if shot.hostile {
            draw_poly(p.x, p.y, 8, 4.0, s.ticks as f32 * 25.0, GOLD);
        } else {
            art.ninja.shuriken(
                point(f64::from(p.x), f64::from(p.y)),
                shot.age,
                (shot.age as f32 * 25.0).to_radians(),
            );
        }
    }
    for fighter in s
        .fighters
        .iter()
        .take(if s.rival.is_some() { 2 } else { 1 })
    {
        if let Some(hook) = &fighter.hook {
            let p = relative(hook.pos);
            art.ninja.shuriken(
                point(f64::from(p.x), f64::from(p.y)),
                s.ticks,
                (s.ticks as f32 * 25.0).to_radians(),
            );
        }
        if let Some(rope) = &fighter.rope {
            let mut nodes = rope.nodes.clone();
            nodes.push(fighter.position);
            for pair in nodes.windows(2) {
                let a = relative(pair[0]);
                let b = relative(pair[1]);
                draw_line(a.x, a.y, b.x, b.y, 1.6, CYAN);
            }
            let anchor = relative(rope.nodes[0]);
            draw_circle(anchor.x, anchor.y, 3.0, GOLD);
        }
    }
    for emitter in &s.emitters {
        let p = relative(point(emitter.x, emitter.y));
        let age = toxic2::presentation::pickup_age(s.ticks, emitter.animation_started);
        let spawner = toxic2::presentation::spawner_visual(age);
        let pickup = toxic2::presentation::pickup_visual(emitter.id, s.ticks, age);
        art.toxic_sprite(assets, spawner.name, "default", spawner.frame, p, false);
        art.toxic_sprite(
            assets,
            pickup.name,
            "default",
            pickup.frame,
            p - vec2(0.0, 32.0),
            false,
        );
    }
    for supply in &s.supplies {
        let p = relative(supply.position);
        art.toxic_sprite(
            assets,
            match supply.kind {
                2 => "collect_platform",
                3 => "collect_digger",
                4 => "collect_walker",
                _ => "collect_basic",
            },
            "default",
            s.ticks,
            p + vec2(-16.0, 5.0),
            false,
        );
        text(
            &format!("B{}", supply.kind),
            p.x - 10.0,
            p.y - 29.0,
            13.0,
            if s.ticks >= supply.ready_at {
                LIME
            } else {
                DIM
            },
        );
    }
    art.character(
        assets,
        CharacterPose {
            character: s.character,
            position: relative(s.world.position()),
            frame: s.ticks,
            facing: s.world.facing(),
            moving: s.fighters[0].moving,
            grounded: s.world.grounded(),
            cloaked: s.cloaked(),
            duck: s.fighters[0].duck,
            immune: s.world.immune(),
            sprite: s.animation.frame(),
        },
    );
    if let Some(rival) = &s.rival {
        let p = relative(rival.player.pos);
        art.character(
            assets,
            CharacterPose {
                character: Character::Toxic,
                position: p,
                frame: s.ticks,
                facing: rival.player.facing,
                moving: rival.player.running,
                grounded: rival.player.grounded,
                cloaked: rival.player.cloaked,
                duck: s.fighters[1].duck,
                immune: rival.player.immunity > 0,
                sprite: [0, 0],
            },
        );
        text("P2", p.x - 12.0, p.y - 35.0, 18.0, LIME);
        let p = relative(s.world.position());
        text("P1", p.x - 12.0, p.y - 35.0, 18.0, CYAN);
        for shot in &rival.shots {
            let p = relative(shot.pos);
            draw_poly(p.x, p.y, 4, 6.0, s.ticks as f32 * 25.0, CYAN);
        }
        if let Some(rope) = &rival.player.rope {
            let mut nodes = rope.nodes.clone();
            nodes.push(rival.player.pos);
            for pair in nodes.windows(2) {
                let a = relative(pair[0]);
                let b = relative(pair[1]);
                draw_line(a.x, a.y, b.x, b.y, 2.0, CYAN);
            }
        }
        if let World::Ninja(g) = &s.world {
            for shot in &g.shots {
                let p = relative(shot.pos);
                draw_poly(p.x, p.y, 4, 6.0, s.ticks as f32 * 25.0, CYAN);
            }
            if let Some(rope) = &g.player.rope {
                let mut nodes = rope.nodes.clone();
                nodes.push(g.player.pos);
                for pair in nodes.windows(2) {
                    let a = relative(pair[0]);
                    let b = relative(pair[1]);
                    draw_line(a.x, a.y, b.x, b.y, 2.0, CYAN);
                }
            }
        }
    }
    for flash in &s.flashes {
        let p = relative(flash.position);
        let radius = flash.age as f32 * 6.0 + 8.0;
        draw_circle_lines(
            p.x,
            p.y,
            radius,
            4.0,
            Color::new(0.7, 1.0, 0.3, 1.0 - flash.age as f32 / 18.0),
        );
    }
    let mut hud_camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, 550.0, 400.0));
    hud_camera.render_target = Some(target.clone());
    set_camera(&hud_camera);
    draw_native_hud(art, assets, s);
}

fn draw_native_hud(art: &Art, assets: &Assets, s: &Session) {
    let (maximum, score, cells) = match &s.world {
        World::Ninja(g) => (
            g.player.max_health,
            g.score,
            s.collected
                + g.pickups
                    .iter()
                    .filter(|p| p.id == 375 && !p.active)
                    .count(),
        ),
        World::Toxic(g) => (4, g.cells.len() as u32 * 100, g.cells.len()),
    };
    let versus = s.rival.is_some();
    let row = if versus { -36.0 } else { 0.0 };
    if s.character.ninja() {
        art.ninja_health
            .draw(s.world.health(), maximum, vec2(2.0, 376.0 + row));
        art.ninja.hud_score(score, vec2(461.0, 376.0 + row));
        if let World::Ninja(g) = &s.world {
            art.ninja.hud_alert(
                g,
                vec2(
                    if s.character == Character::Fusion {
                        242.0
                    } else {
                        207.0
                    },
                    368.0 + row,
                ),
            );
        }
    } else {
        art.toxic_health.draw(
            s.world.health(),
            maximum,
            vec2(365.5, 379.0) + art.toxic_health_offset,
        );
    }
    if s.character.bombs() {
        draw_bomb_hud(
            art,
            assets,
            s,
            0,
            if s.character == Character::Fusion {
                108.0
            } else {
                12.0
            },
        );
    }
    if s.character != Character::Ninja {
        let origin = vec2(
            if s.character == Character::Fusion {
                382.0
            } else {
                479.0
            },
            382.0,
        );
        art.toxic_sprite(assets, "hud_cell_panel", "default", 0, origin, false);
        for (digit, offset) in toxic2::presentation::hud_digits(cells, &art.digit_advances) {
            art.toxic_sprite(
                assets,
                &format!("hud_digit_{digit}"),
                "default",
                0,
                origin + vec2(offset, 0.0),
                false,
            );
        }
    }
    if let Some(rival) = &s.rival {
        art.toxic_health.draw(
            rival.player.health,
            rival.player.max_health,
            vec2(365.5, 379.0) + art.toxic_health_offset,
        );
        draw_bomb_hud(art, assets, s, 1, 12.0);
        for sprite in ["hud_cell_panel", "hud_digit_0"] {
            art.toxic_sprite(assets, sprite, "default", 0, vec2(479.0, 382.0), false);
        }
    }
}

fn draw_bomb_hud(art: &Art, assets: &Assets, s: &Session, owner: usize, x: f32) {
    let kind = s.bomb_kind[owner];
    let ammo = if kind == 1 {
        5
    } else {
        s.ammo[owner].clamp(1, 5)
    };
    art.toxic_sprite(
        assets,
        &format!("hud_bomb_{kind}_{ammo}"),
        "default",
        0,
        vec2(x, 382.0),
        false,
    );
}

fn text(message: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(message, x, y, size, color);
}

fn center(message: &str, y: f32, size: f32, color: Color) {
    let width = measure_text(message, None, size as u16, 1.0).width;
    text(message, (W - width) * 0.5, y, size, color);
}

fn paragraph(message: &str, x: f32, mut y: f32, width: f32, size: f32, color: Color) {
    let mut line = String::new();
    for word in message.split_whitespace() {
        let trial = if line.is_empty() {
            word.into()
        } else {
            format!("{line} {word}")
        };
        if measure_text(&trial, None, size as u16, 1.0).width > width && !line.is_empty() {
            text(&line, x, y, size, color);
            y += size * 1.4;
            line = word.into();
        } else {
            line = trial;
        }
    }
    text(&line, x, y, size, color);
}

fn background(art: &Art, frames: u32) {
    draw_texture_ex(
        &art.splash,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(W, H)),
            ..Default::default()
        },
    );
    draw_rectangle(0.0, 0.0, W, H, Color::new(0.01, 0.025, 0.025, 0.25));
    for i in 0..35 {
        let x = (i as f32 * 73.0 + frames as f32 * 0.17) % W;
        let y = (i as f32 * 117.0 - frames as f32 * 0.3).rem_euclid(H);
        draw_rectangle(x, y, 2.0, 2.0, if x < W * 0.5 { GOLD } else { LIME });
    }
}

fn heading(title: &str, subtitle: &str) {
    text(title, 55.0, 70.0, 40.0, WHITE);
    text(subtitle, 57.0, 105.0, 20.0, DIM);
    draw_line(
        55.0,
        125.0,
        1045.0,
        125.0,
        1.0,
        Color::new(0.2, 0.35, 0.4, 1.0),
    );
}

fn draw_screen(
    app: &mut App,
    art: &mut Art,
    assets: &Assets,
    root: &std::path::Path,
    ui: &mut Ui,
    game_canvas: &RenderTarget,
    frames: u32,
) {
    match app.screen {
        Screen::Splash => {
            center("TWO WORLDS. ONE SHADOW.", 183.0, 25.0, DIM);
            center("FINAL NINJA", 290.0, 90.0, CYAN);
            center("VS", 351.0, 46.0, GOLD);
            center("TOXIC 2", 438.0, 99.0, LIME);
            center("A NATIVE RUST CROSSOVER", 496.0, 23.0, WHITE);
            if ui.button(
                "ENTER THE FUSION",
                Rect::new(355.0, 575.0, 390.0, 65.0),
                GOLD,
            ) {
                app.go(Screen::Home);
            }
            center(
                "Custom campaign  /  All original levels  /  Local versus",
                699.0,
                22.0,
                DIM,
            );
        }
        Screen::Home => {
            heading("FINAL NINJA vs TOXIC 2", "SHADOW / ISOTOPE");
            paragraph(
                "A stolen reactor has fused the city with a toxic robot foundry. Choose a side. Or become the experiment.",
                590.0,
                232.0,
                420.0,
                28.0,
                WHITE,
            );
            art.character(
                assets,
                CharacterPose {
                    character: Character::Fusion,
                    position: vec2(796.0, 468.0),
                    frame: frames / 4,
                    facing: 1,
                    moving: true,
                    grounded: true,
                    cloaked: false,
                    duck: false,
                    immune: false,
                    sprite: [(frames / 7) % 8, 0],
                },
            );
            for (i, (label, screen)) in [
                ("SINGLEPLAYER", Screen::Characters),
                ("LOCAL VERSUS", Screen::Versus),
                ("CONTROLS / FIELD GUIDE", Screen::Help),
                ("CREDITS / SOUNDTRACK", Screen::Credits),
            ]
            .into_iter()
            .enumerate()
            {
                if ui.button(
                    label,
                    Rect::new(75.0, 205.0 + i as f32 * 104.0, 440.0, 76.0),
                    if i % 2 == 0 { CYAN } else { LIME },
                ) {
                    app.go(screen);
                }
            }
            text(
                &format!("{} / 60 solo stages cleared", app.progress.clears.len()),
                590.0,
                582.0,
                25.0,
                GOLD,
            );
            text(
                "All characters and levels are available immediately.",
                590.0,
                622.0,
                19.0,
                DIM,
            );
            if ui.button(
                if app.progress.show_fps {
                    "FPS COUNTER: ON"
                } else {
                    "FPS COUNTER: OFF"
                },
                Rect::new(590.0, 660.0, 380.0, 48.0),
                GOLD,
            ) {
                app.progress.show_fps = !app.progress.show_fps;
                if let Err(error) = app.progress.save() {
                    app.error = error;
                }
            }
            text(
                "TAB / arrows to focus   ENTER to select",
                75.0,
                710.0,
                19.0,
                DIM,
            );
        }
        Screen::Characters => {
            heading(
                "CHOOSE YOUR OPERATIVE",
                "Every operative can enter every original and crossover stage.",
            );
            for (i, character) in Character::ALL.into_iter().enumerate() {
                let x = 55.0 + i as f32 * 335.0;
                let color = [CYAN, LIME, GOLD][i];
                draw_rectangle(x, 165.0, 315.0, 430.0, Color::new(0.02, 0.04, 0.07, 0.95));
                draw_rectangle(x, 165.0, 315.0, 3.0, color);
                let target = render_target(100, 100);
                target.texture.set_filter(FilterMode::Nearest);
                // Portraits use the same animated sprites as gameplay.
                let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, 100.0, 100.0));
                camera.render_target = Some(target.clone());
                push_camera_state();
                set_camera(&camera);
                clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
                art.character(
                    assets,
                    CharacterPose {
                        character,
                        position: vec2(50.0, 50.0),
                        frame: frames / 5,
                        facing: 1,
                        moving: true,
                        grounded: true,
                        cloaked: false,
                        duck: false,
                        immune: false,
                        sprite: [(frames / 7) % 8, 0],
                    },
                );
                pop_camera_state();
                draw_texture_ex(
                    &target.texture,
                    x + 57.0,
                    183.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(200.0, 200.0)),
                        flip_y: true,
                        ..Default::default()
                    },
                );
                text(character.name(), x + 18.0, 407.0, 26.0, color);
                paragraph(
                    [
                        "Non-explosive shuriken, grappling rope, wall jumps and shadow cloak. Stars collect ordinary powerups.",
                        "Four bomb types, wall jumps and demolition. Platform bombs build temporary routes in ninja stages.",
                        "Reactor Shadow: tap left for shuriken, hold left to grapple. Space uses Toxic's original bombs; Down + Space detonates runners. Right mouse is unused.",
                    ][i],
                    x + 18.0,
                    446.0,
                    278.0,
                    21.0,
                    DIM,
                );
                if ui.button("SELECT OPERATIVE", Rect::new(x, 613.0, 315.0, 62.0), color) {
                    app.character = character;
                    app.go(Screen::Levels);
                }
            }
            if ui.button("BACK", Rect::new(55.0, 700.0, 150.0, 44.0), DIM) {
                app.go(Screen::Home);
            }
        }
        Screen::Levels => {
            heading("SELECT A MISSION", app.character.name());
            for (i, label) in [
                "FINAL NINJA / 20",
                "TOXIC 2 / 20",
                "SECRET / 10",
                "FUSION / 10",
            ]
            .into_iter()
            .enumerate()
            {
                if ui.button(
                    label,
                    Rect::new(55.0 + i as f32 * 251.0, 151.0, 239.0, 51.0),
                    if i == app.category { GOLD } else { CYAN },
                ) {
                    app.category = i;
                }
            }
            let selections: Vec<_> = match app.category {
                0 => (1..=20).map(Selection::Ninja).collect(),
                1 => (1..=20).map(|n| Selection::Toxic(n, false)).collect(),
                2 => toxic2::game::SECRET_LEVELS
                    .into_iter()
                    .map(|n| Selection::Toxic(n, true))
                    .collect(),
                _ => (1..=10).map(Selection::Crossover).collect(),
            };
            let mut launch = None;
            let mut hovered = None;
            for (i, selection) in selections.into_iter().enumerate() {
                let rect = Rect::new(
                    55.0 + (i % 5) as f32 * 201.0,
                    233.0 + (i / 5) as f32 * 98.0,
                    188.0,
                    78.0,
                );
                let n = match selection {
                    Selection::Ninja(n)
                    | Selection::Toxic(n, _)
                    | Selection::Crossover(n)
                    | Selection::Arena(n) => n,
                };
                let done = app.progress.clears.contains_key(&selection.key());
                if rect.contains(ui.pointer) || ui.count == ui.focus {
                    hovered = Some(selection);
                }
                if ui.button(
                    &format!("{n:02}  {}", if done { "CLEAR" } else { "PLAY" }),
                    rect,
                    if done { LIME } else { CYAN },
                ) {
                    launch = Some(selection);
                }
            }
            if let Some(selection) = hovered {
                match selection {
                    Selection::Crossover(n) => {
                        text(CAMPAIGN[n - 1].name, 55.0, 664.0, 25.0, GOLD);
                        paragraph(CAMPAIGN[n - 1].briefing, 55.0, 694.0, 960.0, 19.0, DIM);
                    }
                    _ => text(&selection.title(), 55.0, 670.0, 22.0, WHITE),
                }
            }
            if ui.button("BACK", Rect::new(55.0, 718.0, 150.0, 37.0), DIM) {
                app.go(Screen::Characters);
            }
            if let Some(selection) = launch {
                app.start(selection, root, assets, art);
            }
        }
        Screen::Versus => {
            heading(
                "LOCAL VERSUS",
                "Two players. Shared keyboard and mouse. Same weapons as singleplayer.",
            );
            text("P1  FINAL NINJA", 65.0, 177.0, 26.0, CYAN);
            text(
                "WASD / tap LMB: star / hold LMB: rope",
                65.0,
                210.0,
                20.0,
                DIM,
            );
            text("P2  TOXIC", 580.0, 177.0, 26.0, LIME);
            text(
                "Arrows / Space: bomb / Q: bomb type",
                580.0,
                210.0,
                20.0,
                DIM,
            );
            for (i, arena) in ARENAS.iter().enumerate() {
                let y = 247.0 + i as f32 * 80.0;
                if ui.button(
                    &format!("{:02}  {}", i + 1, arena.name),
                    Rect::new(55.0, y, 410.0, 62.0),
                    if i % 2 == 0 { CYAN } else { LIME },
                ) {
                    app.start(Selection::Arena(i + 1), root, assets, art);
                }
                paragraph(arena.briefing, 490.0, y + 23.0, 545.0, 20.0, DIM);
            }
            if ui.button("BACK", Rect::new(55.0, 680.0, 150.0, 52.0), DIM) {
                app.go(Screen::Home);
            }
            text(
                &format!(
                    "P1 {}  :  {} P2",
                    app.progress.wins[0], app.progress.wins[1]
                ),
                800.0,
                712.0,
                28.0,
                WHITE,
            );
        }
        Screen::Help => {
            draw_rectangle(
                40.0,
                140.0,
                1020.0,
                545.0,
                Color::new(0.02, 0.04, 0.07, 0.92),
            );
            heading(
                "FIELD GUIDE",
                "Every level is selectable. Your crossover save does not alter either original game's progress.",
            );
            for (i, (title, body)) in [
                ("SINGLEPLAYER", "One shared 30 Hz controller in every campaign. WASD/arrows move; W/Up jumps; Down crouches. Ninja/Reactor Shadow: tap left mouse throws shuriken; hold left mouse or K grapples. Up/down reels; release detaches. Down cloaks while still. Toxic/Reactor Shadow: Space places bombs. Reactor Shadow's right mouse is unused."),
                ("BOMB TOOLKIT", "Bomb stations equip Basic, Platform, Digger or Runner bombs. Basic bombs are unlimited; special bombs use ammo, then revert to Basic, like original Toxic 2. Down + Space remotely detonates runners. Ninja maps have recessed Platform emitters; Fusion maps have B1-B4 supplies. No random impact bombs."),
                ("VERSUS", "Ninja: WASD; tap left mouse for stars, hold to grapple; mouse aims, W/S reels. Toxic: arrows; Space places bombs, Down + Space detonates runners. Toxic 2 emitters supply Basic, Platform, Digger or Runner bombs. Characters are fixed: P1 Ninja, P2 Toxic."),
                ("FUSION CAMPAIGN", "Collect all three cyan fusion cells, then enter the green portal. Stage 10 adds CHIMERA: its cyan shield blocks attacks, its green core is vulnerable. At half health it fires spread volleys. All three operatives can clear the campaign."),
            ].into_iter().enumerate() {
                let y = 168.0 + i as f32 * 133.0;
                text(title, 60.0, y, 25.0, if i % 2 == 0 { CYAN } else { LIME });
                paragraph(body, 60.0, y + 32.0, 970.0, 21.0, DIM);
            }
            text(
                "P / Escape: pause   R: restart   M: sound   F3: FPS counter   F11: fullscreen",
                60.0,
                704.0,
                21.0,
                GOLD,
            );
            if ui.button("BACK", Rect::new(55.0, 722.0, 150.0, 35.0), DIM) {
                app.go(Screen::Home);
            }
        }
        Screen::Credits => {
            draw_rectangle(
                40.0,
                160.0,
                1020.0,
                525.0,
                Color::new(0.02, 0.04, 0.07, 0.92),
            );
            heading(
                "SHADOW / ISOTOPE",
                "An original crossover arrangement and native Rust game.",
            );
            text(
                "ORIGINAL GAMES / ART / MUSICAL SOURCE MATERIAL",
                65.0,
                205.0,
                27.0,
                CYAN,
            );
            paragraph(
                "Final Ninja and Toxic 2 belong to Nitrome and their original creators. This fan crossover reuses the locally supplied native ports and recovered assets; it is not an official Nitrome release.",
                65.0,
                252.0,
                940.0,
                25.0,
                DIM,
            );
            text("CUSTOM SOUNDTRACK", 65.0, 375.0, 27.0, LIME);
            paragraph(
                "Shadow / Isotope rearranges melodic phrases from both game scores. Alternating lead quotations play over filtered instrumentation from the other game, with new synthesized drums and sub-bass. Title: 100 BPM. Missions: 112 BPM. CHIMERA: 136 BPM.",
                65.0,
                421.0,
                940.0,
                25.0,
                DIM,
            );
            text("CROSSOVER CONTENT", 65.0, 555.0, 27.0, GOLD);
            paragraph(
                "Reactor Sanctum pixel-art menus and backgrounds; Reactor Shadow with 128 animation frames; ten fusion missions, five arenas, and CHIMERA. Every campaign shares one 30 Hz engine. Approved artwork and sources are preserved.",
                65.0,
                601.0,
                940.0,
                24.0,
                DIM,
            );
            if ui.button("BACK", Rect::new(55.0, 700.0, 170.0, 50.0), DIM) {
                app.go(Screen::Home);
            }
        }
        Screen::Playing | Screen::Paused | Screen::Results => {
            let session = app.session.as_ref().unwrap();
            text(&session.selection.title(), 35.0, 36.0, 24.0, CYAN);
            let arena = session.rival.is_some();
            let status = if arena {
                format!(
                    "P1 {}   /   P2 {}   /   {:03}s",
                    session.character.name(),
                    Character::Toxic.name(),
                    180_u32.saturating_sub(session.ticks / crate::engine::TICK_RATE),
                )
            } else {
                format!(
                    "{}   /   {:.1}s{}",
                    session.character.name(),
                    f64::from(session.ticks) / session.tick_rate(),
                    if session.layout.is_some() {
                        format!("   /   FUSION CELLS {}/3", session.collected)
                    } else {
                        String::new()
                    }
                )
            };
            text(&status, 35.0, 64.0, 20.0, WHITE);
            draw_texture_ex(
                &game_canvas.texture,
                GAME_RECT.x,
                GAME_RECT.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(GAME_RECT.w, GAME_RECT.h)),
                    flip_y: true,
                    ..Default::default()
                },
            );
            draw_rectangle_lines(
                GAME_RECT.x,
                GAME_RECT.y,
                GAME_RECT.w,
                GAME_RECT.h,
                1.0,
                CYAN,
            );
            text(
                if arena {
                    "P1: WASD   P2: ARROWS   NINJA: TAP/HOLD LMB   TOXIC: SPACE   P: PAUSE"
                } else if session.character == Character::Fusion {
                    "TAP LMB: STAR  HOLD LMB: ROPE  SPACE: BOMB  DOWN+SPACE: REMOTE  W/UP: JUMP"
                } else {
                    "MOVE WASD / ARROWS   TAP LMB: FIRE   HOLD LMB / K: ROPE   Q: BOMB TYPE   P: PAUSE"
                },
                110.0,
                746.0,
                18.0,
                DIM,
            );
            if let Some(boss) = &session.boss {
                draw_rectangle(280.0, 88.0, 540.0, 22.0, INK);
                draw_rectangle(
                    283.0,
                    91.0,
                    534.0 * boss.health as f32 / 24.0,
                    16.0,
                    if boss.vulnerable() { LIME } else { CYAN },
                );
                text(
                    if boss.health == 0 {
                        "CHIMERA DOWN / COLLECT CELLS AND EXIT"
                    } else if boss.vulnerable() {
                        "CHIMERA / CORE EXPOSED"
                    } else {
                        "CHIMERA / SHIELDED"
                    },
                    390.0,
                    133.0,
                    18.0,
                    WHITE,
                );
            }
            if app.screen == Screen::Playing {
                if ui.button("II", Rect::new(1015.0, 85.0, 55.0, 45.0), DIM) {
                    app.go(Screen::Paused);
                }
            } else {
                draw_rectangle(0.0, 0.0, W, H, Color::new(0.01, 0.02, 0.04, 0.85));
                let selection = session.selection;
                let outcome = session.outcome;
                let next = session.next_selection();
                center(
                    if app.screen == Screen::Paused {
                        "SYSTEM PAUSED"
                    } else {
                        match outcome {
                            Outcome::Dead => "OPERATIVE DOWN",
                            Outcome::Complete => "MISSION COMPLETE",
                            Outcome::Secret => "SECRET PORTAL FOUND",
                            Outcome::Winner(0) => "PLAYER ONE WINS",
                            Outcome::Winner(_) => "PLAYER TWO WINS",
                            Outcome::Draw => "DRAW",
                            _ => "ROUND COMPLETE",
                        }
                    },
                    270.0,
                    52.0,
                    GOLD,
                );
                if app.screen == Screen::Paused {
                    if ui.button("RESUME", Rect::new(350.0, 320.0, 400.0, 60.0), CYAN) {
                        app.go(Screen::Playing);
                    }
                } else if matches!(outcome, Outcome::Complete | Outcome::Secret) {
                    if let Some(next) = next {
                        if ui.button("NEXT MISSION", Rect::new(350.0, 320.0, 400.0, 60.0), LIME) {
                            app.start(next, root, assets, art);
                        }
                    } else {
                        center("CAMPAIGN COMPLETE", 344.0, 26.0, LIME);
                    }
                }
                if ui.button(
                    if arena { "REMATCH" } else { "RESTART MISSION" },
                    Rect::new(350.0, 402.0, 400.0, 60.0),
                    CYAN,
                ) {
                    app.start(selection, root, assets, art);
                }
                if ui.button(
                    if arena {
                        "CHOOSE ARENA"
                    } else {
                        "CHOOSE MISSION"
                    },
                    Rect::new(350.0, 484.0, 400.0, 60.0),
                    LIME,
                ) {
                    app.go(if arena {
                        Screen::Versus
                    } else {
                        Screen::Levels
                    });
                }
                if ui.button("MAIN MENU", Rect::new(350.0, 566.0, 400.0, 60.0), DIM) {
                    app.go(Screen::Home);
                }
            }
        }
    }
}

fn self_test(root: &std::path::Path) -> Result<(), String> {
    let assets = Assets::load_from(root.join("toxic2"))?;
    let mut count = 0;
    for selection in Selection::all_solo() {
        for character in Character::ALL {
            let mut session =
                Session::new(selection, character, &root.join("finalninja"), &assets)?;
            for _ in 0..3 {
                session.step([Input::default(); 2], &assets);
            }
            let p = session.world.position();
            if !p.x.is_finite() || !p.y.is_finite() || !crate::engine::body_free(&session.world, p)
            {
                return Err(format!(
                    "Invalid spawn in {} / {}",
                    selection.title(),
                    character.name()
                ));
            }
            count += 1;
        }
    }
    for n in 1..=5 {
        let mut session = Session::new(
            Selection::Arena(n),
            Character::Ninja,
            &root.join("finalninja"),
            &assets,
        )?;
        for _ in 0..20 {
            session.step([Input::default(); 2], &assets);
        }
        if session.rival.is_none() || session.outcome != Outcome::Playing {
            return Err(format!("Invalid arena {n}"));
        }
    }
    for file in [
        "splash.png",
        "fusion.png",
        "chimera.png",
        "title.wav",
        "fusion.wav",
        "chimera.wav",
        "arrangement.json",
    ] {
        if !root.join("crossover").join(file).is_file() {
            return Err(format!("Missing {file}"));
        }
    }
    let atlas = Image::from_file_with_format(
        &fs::read(root.join("crossover").join("fusion.png")).map_err(|e| e.to_string())?,
        Some(ImageFormat::Png),
    )
    .map_err(|e| e.to_string())?;
    if atlas.width != 512 || atlas.height != 1024 {
        return Err("Invalid Reactor Shadow animation atlas dimensions".into());
    }
    let backdrop = Image::from_file_with_format(
        &fs::read(root.join("crossover").join("splash.png")).map_err(|e| e.to_string())?,
        Some(ImageFormat::Png),
    )
    .map_err(|e| e.to_string())?;
    if backdrop.width != 550 || backdrop.height != 400 {
        return Err("Invalid Reactor Sanctum pixel-art background dimensions".into());
    }
    for row in 0..16_usize {
        for col in 0..8_usize {
            let opaque = (0..64)
                .flat_map(|y| (0..64).map(move |x| (col * 64 + x, row * 64 + y)))
                .filter(|(x, y)| atlas.bytes[(y * 512 + x) * 4 + 3] != 0)
                .count();
            if !(100..2500).contains(&opaque) {
                return Err(format!(
                    "Empty or unmasked Reactor Shadow frame {row}/{col}: {opaque} pixels"
                ));
            }
        }
    }
    println!(
        "Crossover self-test passed: {count} shared-engine character/map combinations, five arenas, Reactor Sanctum pixel art, 128 Reactor Shadow frames and three soundtrack arrangements."
    );
    Ok(())
}

#[cfg(test)]
mod hud_tests {
    use super::*;

    #[test]
    fn original_health_states_use_the_exact_original_frames() {
        for maximum in [3, 4] {
            for health in 0..=maximum {
                assert_eq!(
                    health_frame(health, maximum, maximum as usize),
                    (health as usize, 0.0)
                );
            }
        }
    }

    #[test]
    fn shared_health_does_not_clamp_to_the_original_games_segment_counts() {
        for maximum in [4, 6] {
            for segments in [3, 4] {
                let values: Vec<_> = (0..=maximum)
                    .map(|health| {
                        let (frame, partial) = health_frame(health, maximum, segments);
                        frame as f32 + partial
                    })
                    .collect();
                assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
                assert_eq!(values[maximum as usize], segments as f32);
            }
        }
    }
}
