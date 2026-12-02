use crate as toxic2;
use crate::{
    assets::Assets,
    game::{self, Game, Input, LEVEL_NAMES, Save, Status},
    menus::{AudioSettings, Menus},
};
use macroquad::{
    audio::{self, Sound},
    prelude::*,
};
use std::{cell::RefCell, collections::BTreeMap};

pub fn launch() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        let result = Assets::load().and_then(|a| game::self_test(&a));
        if let Err(e) = result {
            eprintln!("TOXIC2 SELF-TEST FAILED: {e}");
            std::process::exit(1);
        }
        return;
    }
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse::<usize>().ok())
    };
    let smoke = value("--smoke-test");
    let level = value("--level");
    let secret = args.iter().any(|a| a == "--secret");
    let focus_enemy = smoke.is_some() && args.iter().any(|a| a == "--smoke-focus-first-enemy");
    let smoke_wall_jump = smoke.is_some() && args.iter().any(|a| a == "--smoke-wall-jump");
    let smoke_scene = args
        .iter()
        .position(|a| a == "--smoke-scene")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .cloned();
    macroquad::Window::from_config(
        Conf {
            window_title: "Toxic 2 — native Rust".into(),
            window_width: 1100,
            window_height: 800,
            high_dpi: true,
            sample_count: 1,
            ..Default::default()
        },
        run(
            smoke,
            level,
            secret,
            screenshot,
            focus_enemy,
            smoke_wall_jump,
            smoke_scene,
        ),
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Select,
    Playing,
    Pause,
    Dead,
    Complete,
    Help,
    Options,
    Credits,
    Scores,
    ConfirmGame,
    ConfirmCells,
}

pub struct Renderer {
    atlas: Texture2D,
    boss_hit: Material,
    mother_atlas: Option<Texture2D>,
    environment: toxic2::environment::Environment,
    environment_atlas: Texture2D,
    backgrounds: BTreeMap<String, Texture2D>,
    ui: BTreeMap<String, Texture2D>,
    focus_enemy: bool,
    focus_spider: bool,
    focus_sludge: bool,
    ground: Texture2D,
    solid: Texture2D,
    revision: u32,
    digit_advances: BTreeMap<char, f32>,
    show_player: bool,
    crossover_camera: Option<[f64; 2]>,
}

impl Renderer {
    pub fn new(a: &Assets, g: &Game) -> Self {
        let atlas = Texture2D::from_rgba8(
            a.atlas.width() as u16,
            a.atlas.height() as u16,
            a.atlas.as_raw(),
        );
        atlas.set_filter(FilterMode::Nearest);
        let ground = Texture2D::from_rgba8(
            g.terrain.width as u16,
            g.terrain.height as u16,
            &g.terrain.ground,
        );
        let solid = Texture2D::from_rgba8(
            g.terrain.width as u16,
            g.terrain.height as u16,
            &toxic2::presentation::solid_pixels(g),
        );
        ground.set_filter(FilterMode::Nearest);
        solid.set_filter(FilterMode::Nearest);
        let environment: toxic2::environment::Environment = serde_json::from_slice(
            &std::fs::read(a.root.join("environment.json")).expect("Original environment metadata"),
        )
        .expect("Original environment metadata");
        let environment_atlas = Texture2D::from_file_with_format(
            &std::fs::read(a.root.join(&environment.file)).expect("Original environment artwork"),
            Some(ImageFormat::Png),
        );
        environment_atlas.set_filter(FilterMode::Nearest);
        Self {
            show_player: true,
            crossover_camera: None,
            atlas,
            mother_atlas: Self::mother_texture(g),
            boss_hit: load_material(
                ShaderSource::Glsl {
                    vertex: r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
varying lowp vec2 uv;
varying lowp vec4 color;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    color = color0 / 255.0;
}"#,
                    fragment: r#"#version 100
precision lowp float;
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
void main() {
    vec4 pixel = texture2D(Texture, uv);
    pixel.r = 150.0 / 255.0;
    gl_FragColor = pixel * color;
}"#,
                },
                MaterialParams {
                    pipeline_params: miniquad::PipelineParams {
                        color_blend: Some(miniquad::BlendState::new(
                            miniquad::Equation::Add,
                            miniquad::BlendFactor::Value(miniquad::BlendValue::SourceAlpha),
                            miniquad::BlendFactor::OneMinusValue(miniquad::BlendValue::SourceAlpha),
                        )),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
            .expect("Boss hit color transform"),
            environment,
            environment_atlas,
            ui: a
                .metadata
                .presentation
                .as_ref()
                .map(|p| {
                    p.images
                        .iter()
                        .map(|(name, image)| {
                            let bytes = std::fs::read(a.root.join(&image.file))
                                .expect("Original presentation artwork");
                            let texture =
                                Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
                            texture.set_filter(FilterMode::Nearest);
                            (name.clone(), texture)
                        })
                        .collect()
                })
                .unwrap_or_default(),
            focus_enemy: false,
            focus_spider: false,
            focus_sludge: false,
            backgrounds: a
                .metadata
                .backgrounds
                .iter()
                .map(|(name, layer)| {
                    let bytes = std::fs::read(a.root.join(&layer.file))
                        .expect("Original gameplay background");
                    let texture = Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
                    texture.set_filter(FilterMode::Nearest);
                    (name.clone(), texture)
                })
                .collect(),
            ground,
            solid,
            revision: g.terrain.revision,
            digit_advances: serde_json::from_slice::<serde_json::Value>(
                &std::fs::read(a.root.join("visuals.json")).expect("Original visual metadata"),
            )
            .expect("Original visual metadata")["numeric_advances"]
                .as_object()
                .expect("Original font numeric advances")
                .iter()
                .map(|(key, value)| (key.chars().next().unwrap(), value.as_f64().unwrap() as f32))
                .collect(),
        }
    }
    pub fn reset(&mut self, g: &Game) {
        self.mother_atlas = Self::mother_texture(g);
        self.ground = Texture2D::from_rgba8(
            g.terrain.width as u16,
            g.terrain.height as u16,
            &g.terrain.ground,
        );
        self.solid = Texture2D::from_rgba8(
            g.terrain.width as u16,
            g.terrain.height as u16,
            &toxic2::presentation::solid_pixels(g),
        );
        self.ground.set_filter(FilterMode::Nearest);
        self.solid.set_filter(FilterMode::Nearest);
        self.revision = g.terrain.revision;
    }
    fn mother_texture(g: &Game) -> Option<Texture2D> {
        g.mother_assets.as_ref().map(|art| {
            let texture = Texture2D::from_rgba8(
                art.atlas.width() as u16,
                art.atlas.height() as u16,
                art.atlas.as_raw(),
            );
            texture.set_filter(FilterMode::Nearest);
            texture
        })
    }
    fn mother_sprite(
        &self,
        art: &toxic2::mother::MotherAssets,
        sprite: toxic2::mother::Sprite,
        camera: Vec2,
    ) {
        if let Some(texture) = &self.mother_atlas
            && let Some(r) = art.frame(sprite.name, sprite.age)
        {
            let origin = vec2(sprite.x as f32, sprite.y as f32) - camera;
            draw_texture_ex(
                texture,
                origin.x + r[4],
                origin.y + r[5],
                WHITE,
                DrawTextureParams {
                    rotation: sprite.rotation.to_radians() as f32,
                    pivot: Some(origin),
                    source: Some(Rect::new(r[0], r[1], r[2], r[3])),
                    ..Default::default()
                },
            );
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn sprite(
        &self,
        a: &Assets,
        name: &str,
        state: &str,
        frame: u32,
        x: f32,
        y: f32,
        flip: bool,
        tint: Color,
    ) {
        self.sprite_rotated(a, name, state, frame, x, y, flip, tint, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn sprite_rotated(
        &self,
        a: &Assets,
        name: &str,
        state: &str,
        frame: u32,
        x: f32,
        y: f32,
        flip: bool,
        tint: Color,
        degrees: f32,
    ) {
        if let Some(geometry) = a.sprite_geometry(name, state, frame, flip) {
            let r = geometry.source;
            let [ox, oy, width, height] = geometry.bounds;
            draw_texture_ex(
                &self.atlas,
                x + ox,
                y + oy,
                tint,
                DrawTextureParams {
                    rotation: degrees.to_radians(),
                    pivot: Some(vec2(x, y)),
                    source: Some(Rect::new(r[0], r[1], r[2], r[3])),
                    dest_size: Some(vec2(width, height)),
                    flip_x: geometry.flip_x,
                    flip_y: geometry.flip_y,
                },
            );
        }
    }
    fn environment_layer(&self, layer: &toxic2::environment::Layer, origin: Vec2) {
        if let Some(r) = self.environment.frame(layer.name, layer.age) {
            let x = origin.x + layer.x + r[4] * layer.sx;
            let y = origin.y + layer.y + r[5] * layer.sy;
            let width = r[2] * layer.sx;
            let height = r[3] * layer.sy;
            if x + width <= 0.0 || x >= 550.0 || y + height <= 0.0 || y >= 400.0 {
                return;
            }
            draw_texture_ex(
                &self.environment_atlas,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(r[0], r[1], r[2], r[3])),
                    dest_size: Some(vec2(width, height)),
                    ..Default::default()
                },
            );
        }
    }

    pub fn crossover_world(&mut self, a: &Assets, g: &Game, camera: [f64; 2]) {
        self.show_player = false;
        self.crossover_camera = Some([-camera[0], -camera[1]]);
        self.world(a, g, &Save::default());
        self.show_player = true;
        self.crossover_camera = None;
    }

    fn world(&mut self, a: &Assets, g: &Game, save: &Save) {
        if self.revision != g.terrain.revision {
            self.ground.update(&Image {
                bytes: g.terrain.ground.clone(),
                width: g.terrain.width as u16,
                height: g.terrain.height as u16,
            });
            self.solid.update(&Image {
                bytes: toxic2::presentation::solid_pixels(g),
                width: g.terrain.width as u16,
                height: g.terrain.height as u16,
            });
            self.revision = g.terrain.revision;
        }
        let focus = g.entities.iter().find(|e| {
            e.alive
                && ((self.focus_enemy && matches!(e.id, 207 | 208))
                    || (self.focus_spider && e.id == 241)
                    || (self.focus_sludge && matches!(e.id, 257 | 258 | 268..=271)))
        });
        let scroll = self.crossover_camera.unwrap_or_else(|| {
            g.camera_position(
                focus.map_or(g.player.x, |e| e.x),
                focus.map_or(g.player.y, |e| e.y),
            )
        });
        let [cx, cy] = scroll.map(|v| -v as f32);
        for name in ["pipes", "big_pipes"] {
            if let (Some(texture), Some(layer)) =
                (self.backgrounds.get(name), a.metadata.backgrounds.get(name))
            {
                let position = game::parallax_position(name, scroll);
                draw_texture(
                    texture,
                    position[0] as f32 + layer.origin[0],
                    position[1] as f32 + layer.origin[1],
                    WHITE,
                );
            }
        }
        for i in 0..g.level.background.len() {
            let id = g.level.background[i];
            if id <= 0 {
                continue;
            }
            let x = (i % g.level.cols * 32) as f32 - cx;
            let y = (i / g.level.cols * 32) as f32 - cy;
            if !(-160.0..600.0).contains(&x) || !(-100.0..450.0).contains(&y) {
                continue;
            }
            if let Some(r) = a.sprite(&format!("tile_{id}"), "", 0) {
                let [x, y] = game::background_tile_position(i / g.level.cols, i % g.level.cols, id);
                let [w, h] = game::background_tile_size(id, [r[2], r[3]]);
                draw_texture_ex(
                    &self.atlas,
                    x - cx,
                    y - cy,
                    WHITE,
                    DrawTextureParams {
                        source: Some(Rect::new(r[0], r[1], w.min(r[2]), h.min(r[3]))),
                        ..Default::default()
                    },
                );
            }
        }
        for (i, id) in g.level.objects.iter().enumerate() {
            let glow = match id {
                1 | 2 => "start_pad_glow",
                223 => "end_pad_glow",
                272 => "bonus_pad_glow",
                _ => continue,
            };
            self.sprite(
                a,
                glow,
                "",
                0,
                (i % g.level.cols * 32) as f32 - 10.0 - cx,
                (i / g.level.cols * 32) as f32 - 48.0 - cy,
                false,
                WHITE,
            );
        }
        if let Some(art) = &g.mother_assets {
            for boss in g.entities.iter().filter_map(|e| e.mother.as_ref()) {
                let (name, age) = boss.sprite();
                if boss.flashing_red() {
                    gl_use_material(&self.boss_hit);
                }
                self.mother_sprite(
                    art,
                    toxic2::mother::Sprite {
                        name,
                        age,
                        x: boss.x,
                        y: boss.y,
                        rotation: 0.0,
                    },
                    vec2(cx, cy),
                );
                gl_use_default_material();
            }
        }
        draw_texture(&self.ground, -cx, -cy, WHITE);
        draw_texture(&self.solid, -cx, -cy, WHITE);
        for e in &g.entities {
            if matches!(e.id, 261 | 275) {
                if let Some(visual) = toxic2::presentation::gate_visual(
                    e.health,
                    e.animation_started
                        .map(|start| g.frame.saturating_sub(start)),
                ) {
                    self.sprite(
                        a,
                        visual.name,
                        "default",
                        visual.frame,
                        e.x as f32 - cx,
                        e.y as f32 - cy,
                        false,
                        WHITE,
                    );
                }
                continue;
            }
            if let Some(boss) = &e.first_boss {
                if !boss.removed {
                    let (name, age) = boss.sprite();
                    let elapsed = 120 - e.hurt.min(120);
                    let red = e.hurt > 0 && elapsed >= 10 && elapsed % 10 < 5;
                    if red {
                        gl_use_material(&self.boss_hit);
                    }
                    self.sprite(
                        a,
                        name,
                        "",
                        age,
                        e.x as f32 - cx,
                        e.y as f32 - cy,
                        false,
                        WHITE,
                    );
                    if red {
                        gl_use_default_material();
                    }
                }
                continue;
            }
            if let Some(boss) = &e.mother {
                let art = g.mother_assets.as_ref().unwrap();
                for sprite in boss.sprites().into_iter().skip(1) {
                    self.mother_sprite(art, sprite, vec2(cx, cy));
                }
                continue;
            }
            if !e.alive {
                continue;
            }
            if let Some(drip) = &e.drip {
                let (name, age) = drip.sprite();
                self.sprite(
                    a,
                    name,
                    "",
                    age,
                    e.x as f32 - cx,
                    e.y as f32 - cy,
                    false,
                    WHITE,
                );
                continue;
            }
            let (mut x, y) = (e.x as f32 - cx, e.y as f32 - cy);
            if let Some(zapper) = &e.zapper {
                if zapper.visible {
                    if let Some([dx, dy]) = zapper.beam {
                        draw_line(
                            x,
                            y,
                            x + dx as f32,
                            y + dy as f32,
                            1.0,
                            Color::from_rgba(255, 48, 135, 255),
                        );
                    }
                    self.sprite(a, "zapper_base", "", 0, x, y, false, WHITE);
                    self.sprite_rotated(
                        a,
                        "zapper_head",
                        "",
                        0,
                        x,
                        y,
                        false,
                        WHITE,
                        f32::from(zapper.angle),
                    );
                }
                continue;
            }
            if !(-200.0..750.0).contains(&x) || !(-350.0..650.0).contains(&y) {
                continue;
            }
            if matches!(e.id, 201..=203 | 255..=258 | 268..=271) {
                for layer in toxic2::environment::acid_tile(e.id, g.frame.saturating_sub(1)) {
                    self.environment_layer(&layer, vec2(x, y));
                }
                continue;
            }
            let name = match e.id {
                207 | 208 => "basic_robot",
                209 => "medipak",
                210 => "powercell",
                223 => "levelend",
                224 | 225 => "wheelie_robot",
                226 | 227 => "bomber_robot",
                228 => "zapper_robot",
                229 => "info_point",
                230 => "holo_button",
                231..=236 => "",
                237 => "stinger_robot",
                238 => "mine",
                239 => "flyer_robot",
                241 => "spider",
                242 => "hive",
                243 => "fish",
                244 => "collect_platform",
                245 => "collect_digger",
                246 => "collect_walker",
                247 | 248 => "cannon",
                249 | 250 => "moving_cannon",
                251 | 252 => "tall_cannon",
                253 | 254 => "wheel_robot",
                259 => "shooter_robot",
                260 => "boss1",
                261 => "door",
                262 => "collapsing_platform",
                266 => "digger_robot",
                267 => "boss2",
                272 => "levelbonus",
                273 => "collect_basic",
                274 => "first_info_point",
                275 => "first_door",
                998 => "holo_tile",
                900 => "bot",
                901 => "drip",
                _ => "",
            };
            if (211..=222).contains(&e.id) {
                continue;
            }
            if matches!(e.id, 231..=236) {
                self.sprite(
                    a,
                    &format!("conveyor_{}", e.id),
                    "",
                    e.timer.saturating_sub(1),
                    x,
                    y,
                    false,
                    WHITE,
                );
                continue;
            }
            if matches!(e.id, 244..=246 | 273) {
                let age = toxic2::presentation::pickup_age(g.frame, e.animation_started);
                let spawner = toxic2::presentation::spawner_visual(age);
                self.sprite(
                    a,
                    spawner.name,
                    "default",
                    spawner.frame,
                    x,
                    y,
                    false,
                    WHITE,
                );
                let pickup = toxic2::presentation::pickup_visual(e.id, g.frame, age);
                self.sprite(
                    a,
                    pickup.name,
                    "default",
                    pickup.frame,
                    x,
                    y - 32.0,
                    false,
                    WHITE,
                );
                continue;
            }
            if e.id == 241 {
                self.sprite(
                    a,
                    "spider_visual",
                    "default",
                    toxic2::presentation::spider_visual_frame(e.timer),
                    x,
                    y,
                    false,
                    WHITE,
                );
                continue;
            }
            let fallback = format!("tile_{}", e.id);
            let sprite = if name.is_empty() { &fallback } else { name };
            let collecting = g.completion.as_ref().is_some_and(|c| c.pad_cell == e.cell);
            if collecting && g.completion.as_ref().unwrap().age >= a.frame_count(sprite, "collect")
            {
                continue;
            }
            let state = if collecting {
                "collect"
            } else if e.id == 262 {
                if e.animation_started.is_some() {
                    "collapse"
                } else {
                    "normal"
                }
            } else if e.id == 274 {
                if e.health == 1 {
                    "not_hacked"
                } else {
                    "hacked"
                }
            } else if e.id == 261 {
                if e.health == 2 { "close" } else { "open" }
            } else if e.id == 230 && e.timer > 0 {
                "on"
            } else if e.id == 238 && e.health > 1 {
                "active"
            } else if e.id == 260 {
                if e.health > 6 {
                    "stage_1"
                } else if e.health > 3 {
                    "stage_2"
                } else {
                    "stage_3"
                }
            } else if e.id == 267 {
                match e.timer % 375 {
                    150..=224 => "laser",
                    225..=374 => "fire",
                    75..=149 => "pulse",
                    _ => "wait",
                }
            } else if matches!(e.id, 247 | 248 | 251 | 252) {
                "left"
            } else if matches!(e.id, 249 | 250) {
                "walk_left"
            } else {
                "walk_right"
            };
            let tint = if e.hurt > 0 && (e.hurt / 5) % 2 == 0 {
                PINK
            } else if e.id == 998 && e.health == 1 {
                Color::new(0.6, 1.0, 0.8, 0.25)
            } else {
                WHITE
            };
            if matches!(e.id, 231..=236) {
                x = e.x as f32 - cx;
            }
            self.sprite(
                a,
                sprite,
                state,
                if collecting {
                    g.completion.as_ref().unwrap().age
                } else {
                    if e.id == 274 {
                        e.animation_started
                            .map_or(e.timer.saturating_sub(1), |start| {
                                g.frame.saturating_sub(start)
                            })
                    } else if e.id == 262 {
                        e.animation_started
                            .map_or(0, |start| g.frame.saturating_sub(start).min(28))
                    } else if e.id == 266 {
                        e.timer.saturating_sub(1)
                    } else {
                        g.frame
                    }
                },
                x,
                y,
                if matches!(e.id, 247..=252) {
                    e.dir > 0
                } else {
                    e.dir < 0 && matches!(e.id, 207 | 208 | 224..=227 | 253 | 254 | 900)
                },
                tint,
            );
        }
        for &(x, y, ex, ey) in &g.beams {
            if let Some(emitter) = g
                .entities
                .iter()
                .find(|e| (211..=222).contains(&e.id) && e.alive && e.x == x && e.y == y)
            {
                for (width, color) in toxic2::presentation::LASER_STROKES {
                    draw_line(
                        x as f32 - cx,
                        y as f32 - cy,
                        ex as f32 - cx,
                        ey as f32 - cy,
                        width,
                        Color::from_rgba(color[0], color[1], color[2], 255),
                    );
                }
                self.sprite_rotated(
                    a,
                    "laser_head",
                    "",
                    0,
                    x as f32 - cx,
                    y as f32 - cy,
                    false,
                    WHITE,
                    toxic2::presentation::laser_rotation(emitter.id, g.frame),
                );
                self.sprite(
                    a,
                    "laser_spark",
                    "",
                    emitter.timer.saturating_sub(1),
                    ex as f32 - cx,
                    ey as f32 - cy,
                    false,
                    WHITE,
                );
                continue;
            }
            if let Some(boss) = g
                .entities
                .iter()
                .filter_map(|e| e.mother.as_ref())
                .find(|b| b.laser.active && b.x == x && b.y - 149.0 == y)
            {
                for (width, color) in [(5.0, 3_955_744u32), (3.0, 6_595_873), (1.0, 8_641_826)] {
                    draw_line(
                        x as f32 - cx,
                        y as f32 - cy,
                        ex as f32 - cx,
                        ey as f32 - cy,
                        width,
                        Color::from_rgba((color >> 16) as u8, (color >> 8) as u8, color as u8, 255),
                    );
                }
                self.sprite(
                    a,
                    "laser_spark",
                    "",
                    boss.laser.age,
                    ex as f32 - cx,
                    ey as f32 - cy,
                    false,
                    WHITE,
                );
                continue;
            }
            draw_line(
                x as f32 - cx,
                y as f32 - cy,
                ex as f32 - cx,
                ey as f32 - cy,
                5.0,
                Color::from_rgba(60, 91, 32, 255),
            );
            draw_line(
                x as f32 - cx,
                y as f32 - cy,
                ex as f32 - cx,
                ey as f32 - cy,
                2.0,
                LIME,
            );
        }
        for b in &g.bombs {
            if b.kind == 3 {
                if let Some((state, blink, fuse)) = b.digger_layers() {
                    self.sprite(
                        a,
                        "digger_shell",
                        state,
                        blink,
                        b.body.x as f32 - cx,
                        b.body.y as f32 - cy,
                        false,
                        WHITE,
                    );
                    self.sprite(
                        a,
                        "digger_fuse",
                        "",
                        fuse,
                        b.body.x as f32 - cx,
                        b.body.y as f32 - cy,
                        false,
                        WHITE,
                    );
                }
                continue;
            }
            let name = match b.kind {
                2 => "platform_bomb",
                3 => "digger_bomb",
                4 => "walker_bomb",
                _ => "basic_bomb",
            };
            self.sprite(
                a,
                name,
                if b.kind == 4 { "left" } else { "default" },
                b.age,
                b.body.x as f32 - cx,
                b.body.y as f32 - cy,
                b.kind == 4 && b.body.direction == Some(toxic2::bomb::Direction::Right),
                WHITE,
            );
        }
        for s in &g.shots {
            self.sprite(
                a,
                if s.missile { "boss_missile" } else { "bullet" },
                "",
                s.age,
                s.x as f32 - cx,
                s.y as f32 - cy,
                s.vx < 0.0,
                WHITE,
            );
        }
        for bullet in &g.boss_bullets {
            self.sprite(
                a,
                bullet.sprite(),
                "",
                bullet.age,
                bullet.x as f32 - cx,
                bullet.y as f32 - cy,
                false,
                WHITE,
            );
        }
        let p = &g.player;
        if self.show_player
            && (g.completion.is_some() || p.invulnerable == 0 || !p.invulnerable.is_multiple_of(3))
        {
            let state = if g.status == Status::Dead {
                "die_right"
            } else if g.status != Status::Playing {
                "end_right"
            } else if p.duck {
                "duck_right"
            } else if !p.grounded && p.wall != 0 {
                "wall_right"
            } else if !p.grounded {
                "jump_right"
            } else if p.vx.abs() > 0.5 {
                "walk_right"
            } else {
                "stand_right"
            };
            self.sprite(
                a,
                "player",
                state,
                g.completion
                    .as_ref()
                    .map_or(g.frame, |c| c.age.min(c.frames.saturating_sub(1))),
                p.x as f32 - cx,
                p.y as f32 - cy,
                p.facing < 0,
                WHITE,
            );
        }
        for debris in &g.boss_debris {
            self.sprite_rotated(
                a,
                &format!("debris_{}", debris.id),
                "",
                0,
                debris.x as f32 - cx,
                debris.y as f32 - cy,
                false,
                WHITE,
                debris.rotation as f32,
            );
        }
        for blast in &g.blasts {
            let name = format!("explosion{}", blast.kind);
            self.sprite(
                a,
                &name,
                "",
                blast.age.saturating_sub(1),
                blast.x as f32 - cx,
                blast.y as f32 - cy,
                false,
                WHITE,
            );
        }
        for layer in toxic2::environment::acid_pool(
            scroll,
            g.terrain.width,
            g.terrain.height,
            g.frame.saturating_sub(1),
        ) {
            self.environment_layer(&layer, Vec2::ZERO);
        }
        if !self.show_player {
            return;
        }
        self.sprite(
            a,
            &format!("hud_health_{}", p.health.clamp(0, 4)),
            "default",
            0,
            365.5,
            379.0,
            false,
            WHITE,
        );
        self.sprite(
            a,
            &format!(
                "hud_bomb_{}_{}",
                p.bomb_type,
                if p.bomb_type == 1 {
                    5
                } else {
                    p.ammo.clamp(1, 5)
                }
            ),
            "default",
            0,
            12.0,
            382.0,
            false,
            WHITE,
        );
        self.sprite(
            a,
            "hud_cell_panel",
            "default",
            0,
            479.0,
            382.0,
            false,
            WHITE,
        );
        for (digit, offset) in toxic2::presentation::hud_digits(
            toxic2::presentation::hud_cell_count(save, g),
            &self.digit_advances,
        ) {
            self.sprite(
                a,
                &format!("hud_digit_{digit}"),
                "default",
                0,
                479.0 + offset,
                382.0,
                false,
                WHITE,
            );
        }
        if g.arena_active
            && let Some(boss) = g.entities.iter().find(|e| {
                matches!(e.id, 260 | 267)
                    && e.alive
                    && e.first_boss.as_ref().is_none_or(|boss| boss.stage > 0)
                    && e.mother.as_ref().is_none_or(|boss| {
                        !matches!(
                            boss.state,
                            toxic2::mother::State::Pre
                                | toxic2::mother::State::DoorWait
                                | toxic2::mother::State::Start
                                | toxic2::mother::State::Grow
                        )
                    })
            })
        {
            self.sprite(
                a,
                &format!(
                    "hud_boss{}_{}",
                    if boss.id == 260 { 1 } else { 2 },
                    boss.health.clamp(0, if boss.id == 260 { 9 } else { 5 })
                ),
                "default",
                0,
                178.0,
                12.0,
                false,
                WHITE,
            );
        }
        let pause = if pause_hover(a) {
            "hud_pause_over"
        } else {
            "hud_pause_up"
        };
        self.sprite(a, pause, "default", 0, 451.9, 16.85, false, WHITE);
        if g.message_time > 0
            && let Some(presentation) = &a.metadata.presentation
        {
            let offset = presentation.info_motion[(g.message_age as usize + 1).min(15)];
            self.ui_image(a, "info_green", 274.5 + offset[0], 440.0 + offset[1]);
            let color = presentation.info_color;
            let revealed = toxic2::presentation::revealed_text(&g.message, g.message_age);
            wrap(
                &revealed,
                166.0 + offset[0],
                432.0 + offset[1],
                presentation.info_width,
                presentation.body_line_height,
                Color::from_rgba(color[0], color[1], color[2], color[3]),
            );
        }
    }

    fn ui_image(&self, a: &Assets, name: &str, x: f32, y: f32) {
        if let Some(p) = &a.metadata.presentation
            && let (Some(texture), Some(image)) = (self.ui.get(name), p.images.get(name))
        {
            draw_texture(texture, x + image.origin[0], y + image.origin[1], WHITE);
        }
    }
}

struct OriginalFonts {
    body: Font,
    size: u16,
    glyph_atlas: Texture2D,
    glyphs: BTreeMap<String, toxic2::assets::Glyph>,
}

thread_local! {
    static FONTS: RefCell<Option<OriginalFonts>> = const { RefCell::new(None) };
}

pub fn init_fonts(a: &Assets) {
    let p = a
        .metadata
        .presentation
        .as_ref()
        .expect("Recovered original font metadata");
    let mut body = load_ttf_font_from_bytes(
        &std::fs::read(a.root.join(&p.body_font)).expect("Original FFF font"),
    )
    .expect("Original FFF font");
    body.set_filter(FilterMode::Nearest);
    let texture = Texture2D::from_file_with_format(
        &std::fs::read(a.root.join(&p.glyph_atlas)).expect("Original Toxic glyph atlas"),
        Some(ImageFormat::Png),
    );
    texture.set_filter(FilterMode::Nearest);
    FONTS.with(|fonts| {
        *fonts.borrow_mut() = Some(OriginalFonts {
            body,
            size: p.body_size as u16,
            glyph_atlas: texture,
            glyphs: p.glyphs.clone(),
        })
    });
}

fn toxic_text_scaled(s: &str, x: f32, y: f32, sx: f32, sy: f32, centered: bool) {
    FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        let f = fonts.as_ref().expect("Original fonts initialized");
        for letter in toxic2::presentation::toxic_layout(s, &f.glyphs, -3.0, centered, 9.0) {
            let r = letter.glyph.rect;
            draw_texture_ex(
                &f.glyph_atlas,
                (x + (letter.x + r[4]) * sx).round(),
                (y + (letter.y + r[5]) * sy).round(),
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(r[0], r[1], r[2], r[3])),
                    dest_size: Some(vec2(r[2] * sx, r[3] * sy)),
                    ..Default::default()
                },
            );
        }
    });
}

fn measured(s: &str) -> TextDimensions {
    FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        let f = fonts.as_ref().expect("Original fonts initialized");
        measure_text(s, Some(&f.body), f.size, 1.0)
    })
}

fn text(s: &str, x: f32, y: f32, _size: f32, color: Color) {
    FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        let f = fonts.as_ref().expect("Original fonts initialized");
        draw_text_ex(
            s,
            x.round(),
            y.round(),
            TextParams {
                font: Some(&f.body),
                font_size: f.size,
                color,
                ..Default::default()
            },
        );
    });
}
fn wrap(s: &str, x: f32, mut y: f32, width: f32, line_height: f32, color: Color) {
    let plain = s
        .replace("<BR>", "\n")
        .replace("<br />", "\n")
        .replace('\r', "\n");
    let mut lines = vec![];
    for paragraph in plain.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && measured(&format!("{line} {word}")).width > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    for line in lines.into_iter().take(3) {
        text(&line, x, y, 8.0, color);
        y += line_height;
    }
}
fn mouse_ui() -> Vec2 {
    let (x, y) = mouse_position();
    let scale = (screen_width() / 550.0).min(screen_height() / 400.0);
    vec2(
        (x - (screen_width() - 550.0 * scale) / 2.0) / scale,
        (y - (screen_height() - 400.0 * scale) / 2.0) / scale,
    )
}

fn pause_hover(a: &Assets) -> bool {
    a.sprite_geometry("hud_pause_up", "default", 0, false)
        .is_some_and(|geometry| {
            let [x, y, w, h] = geometry.bounds;
            Rect::new(451.9 + x, 16.85 + y, w, h).contains(mouse_ui())
        })
}

async fn run(
    smoke: Option<usize>,
    initial: Option<usize>,
    secret: bool,
    screenshot: Option<String>,
    focus_enemy: bool,
    smoke_wall_jump: bool,
    smoke_scene: Option<String>,
) {
    let assets = match Assets::load() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Toxic2 assets: {e}");
            std::process::exit(1);
        }
    };
    init_fonts(&assets);
    let mut game =
        Game::load(&assets, initial.unwrap_or(1).clamp(1, 20), secret).expect("Original map");
    if smoke.is_some() && smoke_scene.as_deref() == Some("diggers") {
        game = digger_smoke_game(&assets);
    }
    if smoke.is_some() && smoke_scene.as_deref() == Some("genesis") {
        let cols = game.level.cols;
        if let Some(cell) = (cols + 1..game.level.background.len() - cols - 1).find(|&cell| {
            [-1, 0, 1].iter().all(|dy| {
                [-1, 0, 1].iter().all(|dx| {
                    game.level.background[(cell as isize + dy * cols as isize + dx) as usize] == 240
                })
            })
        }) {
            let x = (cell % cols * 32 + 16) as f64;
            let y = (cell / cols * 32 + 16) as f64;
            game.player.x = x;
            game.player.y = y - 80.0;
            game.player.invulnerable = u32::MAX;
            game.blasts.push(toxic2::game::Blast {
                x,
                y,
                kind: 3,
                age: 0,
            });
        }
    }
    if smoke.is_some() {
        if matches!(
            smoke_scene.as_deref(),
            Some("conveyors" | "moving-laser" | "zapper" | "spider" | "boss-hud" | "goo")
        ) {
            let target = game
                .entities
                .iter()
                .find(|e| {
                    if smoke_scene.as_deref() == Some("conveyors") {
                        e.id == 232
                    } else if smoke_scene.as_deref() == Some("zapper") {
                        e.id == 228
                    } else if smoke_scene.as_deref() == Some("spider") {
                        e.id == 241
                    } else if smoke_scene.as_deref() == Some("boss-hud") {
                        matches!(e.id, 260 | 267)
                    } else if smoke_scene.as_deref() == Some("goo") {
                        e.id == 901
                    } else {
                        (211..=222).contains(&e.id) && e.path.len() > 1
                    }
                })
                .expect("Environment smoke target");
            game.player.x = target.x + 120.0;
            game.player.y = target.y
                + if matches!(target.id, 232 | 260 | 267) {
                    0.0
                } else {
                    100.0
                };
            game.player.vx = 0.0;
            game.player.vy = 0.0;
            game.player.invulnerable = u32::MAX;
            if matches!(target.id, 260 | 267) {
                game.player.x = target.x - 100.0;
                game.player.y = (0..game.terrain.height)
                    .skip((target.y - 64.0).max(0.0) as usize)
                    .map(|y| y as f64)
                    .find(|&y| toxic2::controller::on_ground(&game.terrain, game.player.x, y))
                    .expect("Boss arena floor");
                game.player.grounded = true;
            }
            if target.id == 228 {
                game.bombs.push(game::Bomb {
                    body: toxic2::bomb::BasicBomb::new(
                        target.x - 3.0,
                        target.y + 100.0,
                        0.0,
                        0.0,
                        toxic2::bomb::Boundaries {
                            left: -7.0,
                            right: 7.0,
                            top: -8.0,
                            bottom: 8.0,
                        },
                        &game.terrain,
                    ),
                    kind: 1,
                    age: 0,
                    pulses: 0,
                    digging: false,
                    dig_dir: (0.0, 1.0),
                    digger_animation: toxic2::digger::DiggerAnimation::default(),
                    walker: toxic2::walker::Walker::default(),
                });
            }
        }
        let id = match smoke_scene.as_deref() {
            Some("completion") => Some(223),
            Some("info" | "gates") => Some(274),
            Some("station") => Some(273),
            Some("collapse") => Some(262),
            _ => None,
        };
        if let Some(id) = id
            && let Some(target) = game
                .entities
                .iter()
                .find(|e| {
                    e.id == id || id == 274 && e.id == 229 || id == 273 && matches!(e.id, 244..=246)
                })
                .cloned()
        {
            game.player.x = target.x + 16.0;
            game.player.y = target.y
                + if id == 273 {
                    -2.0
                } else if id == 262 {
                    0.0
                } else {
                    26.0
                };
            game.player.vx = 0.0;
            game.player.vy = 0.0;
            game.player.grounded = true;
            game.player.invulnerable = u32::MAX;
            if smoke_scene.as_deref() == Some("gates") {
                game.blasts.push(game::Blast {
                    x: target.x,
                    y: target.y,
                    kind: 1,
                    age: 0,
                });
            }
        }
    }
    fn digger_smoke_game(assets: &Assets) -> Game {
        use toxic2::bomb::{BasicBomb, Boundaries};
        use toxic2::digger::DiggerAnimation;
        use toxic2::game::Bomb;
        use toxic2::level::Level;
        let mut level = Level {
            cols: 20,
            rows: 15,
            ground: vec![0; 300],
            solid: vec![0; 300],
            objects: vec![0; 300],
            background: vec![0; 300],
            lasers: vec![],
            holograms: vec![],
            texts: vec![],
        };
        level.objects[12 * 20 + 10] = 2;
        level.objects[8 * 20 + 15] = 266;
        for col in 0..20 {
            level.solid[13 * 20 + col] = 3;
        }
        let mut game = Game::from_level(assets, level, 1, false).expect("Digger diagnostic arena");
        for (x, y, w, h) in [
            (115, 190, 8, 60),
            (240, 190, 8, 60),
            (280, 198, 40, 12),
            (360, 240, 40, 8),
        ] {
            game.terrain.rectangle(x, y, w, h, true);
        }
        for (x, vx, vy) in [
            (60.0, 0.0, 0.0),
            (140.0, -4.0, 0.0),
            (220.0, 4.0, 0.0),
            (300.0, 0.0, -5.0),
            (380.0, 0.0, 4.0),
        ] {
            game.bombs.push(Bomb {
                body: BasicBomb::new(
                    x,
                    220.0,
                    vx,
                    vy,
                    Boundaries {
                        left: -8.5,
                        right: 8.5,
                        top: -8.5,
                        bottom: 8.5,
                    },
                    &game.terrain,
                ),
                kind: 3,
                age: 0,
                pulses: 0,
                digging: false,
                dig_dir: (0.0, 1.0),
                digger_animation: DiggerAnimation::default(),
                walker: toxic2::walker::Walker::default(),
            });
        }
        game.player.invulnerable = u32::MAX;
        game
    }
    let mut renderer = Renderer::new(&assets, &game);
    let mut menus = Menus::new(&assets).expect("Recovered original menus");
    renderer.focus_enemy = focus_enemy;
    renderer.focus_spider = smoke.is_some() && smoke_scene.as_deref() == Some("spider");
    renderer.focus_sludge = smoke.is_some() && smoke_scene.as_deref() == Some("sludge");
    let mut save = Save::load();
    let mut menu_audio = AudioSettings::load(save.muted);
    save.muted = menu_audio.music_muted && menu_audio.effects_muted;
    let mut screen = if smoke.is_some() || initial.is_some() {
        Screen::Playing
    } else {
        Screen::Title
    };
    let menu_smoke = smoke.is_some()
        && smoke_scene
            .as_deref()
            .is_some_and(|s| s.starts_with("menu-"));
    if menu_smoke {
        screen = match smoke_scene.as_deref() {
            Some("menu-map" | "menu-secrets") => Screen::Select,
            Some("menu-help") => Screen::Help,
            Some("menu-options") => Screen::Options,
            Some("menu-credits") => Screen::Credits,
            Some("menu-scores") => Screen::Scores,
            Some("menu-pause") => Screen::Pause,
            Some("menu-dead") => Screen::Dead,
            Some("menu-confirm-game") => Screen::ConfirmGame,
            Some("menu-confirm-cells") => Screen::ConfirmCells,
            Some(
                "menu-complete"
                | "menu-complete-hover-map"
                | "menu-complete-hover-next"
                | "menu-complete-pressed"
                | "menu-secret-complete"
                | "menu-found-secret"
                | "menu-final",
            ) => {
                if smoke_scene.as_deref() == Some("menu-found-secret") {
                    game.status = Status::Secret;
                }
                Screen::Complete
            }
            _ => Screen::Title,
        };
        if smoke_scene.as_deref() == Some("menu-secrets") {
            save.unlocked = 20;
            save.secrets.extend(game::SECRET_LEVELS);
        }
    }
    let mut help_return = Screen::Title;
    let mut options_message = String::new();
    let mut sounds: BTreeMap<&str, Sound> = BTreeMap::new();
    for (name, file) in [
        ("jump", "50.wav"),
        ("throw", "52.wav"),
        ("hit", "46.wav"),
        ("collect", "44.wav"),
        ("explode", "40.wav"),
        ("complete", "36.wav"),
        ("warpout", "32.wav"),
        ("music", "2665_game_music.wav"),
        ("menu", "2664_menu_music.wav"),
    ] {
        let path = assets.root.join("original").join("sounds").join(file);
        match audio::load_sound(path.to_string_lossy().as_ref()).await {
            Ok(sound) => {
                sounds.insert(name, sound);
            }
            Err(error) => eprintln!("Audio {file}: {error}"),
        }
    }
    let mut music_game = false;
    let mut music_started = false;
    let target = render_target(550, 400);
    target.texture.set_filter(FilterMode::Nearest);
    let mut accumulator = 0.0_f64;
    let mut frames = 0;
    let mut pending_bomb = false;
    let mut pending_jump = false;
    let mut last_horizontal = -1;
    let mut wall_jump_direction = None;
    let mut wall_jump_frame = None;
    let mut save_error = String::new();
    let mut recorded = false;
    let mut fullscreen = false;
    loop {
        frames += 1;
        let mut reload = None;
        let playing = screen == Screen::Playing;
        if (!music_started || music_game != playing) && !menu_audio.music_muted {
            for name in ["music", "menu"] {
                if let Some(s) = sounds.get(name) {
                    audio::stop_sound(s);
                }
            }
            if let Some(sound) = sounds.get(if playing { "music" } else { "menu" }) {
                audio::play_sound(
                    sound,
                    audio::PlaySoundParams {
                        looped: true,
                        volume: 0.3,
                    },
                );
            }
            music_game = playing;
            music_started = true;
        }
        if !menu_smoke && is_key_pressed(KeyCode::M) {
            save.muted = !save.muted;
            menu_audio.music_muted = save.muted;
            menu_audio.effects_muted = save.muted;
            if save.muted {
                for s in sounds.values() {
                    audio::stop_sound(s);
                }
            } else {
                music_started = false;
            }
            if smoke.is_none()
                && let Err(e) = save.write().and_then(|()| menu_audio.write())
            {
                save_error = e;
            }
        }
        if !menu_smoke
            && (is_key_pressed(KeyCode::P)
                || is_key_pressed(KeyCode::Escape)
                || (screen == Screen::Playing
                    && is_mouse_button_pressed(MouseButton::Left)
                    && pause_hover(&assets)))
        {
            screen = match screen {
                Screen::Playing => Screen::Pause,
                Screen::Pause => Screen::Playing,
                Screen::Title => Screen::Title,
                _ => Screen::Title,
            };
        }
        if !menu_smoke
            && is_key_pressed(KeyCode::R)
            && matches!(screen, Screen::Playing | Screen::Pause | Screen::Dead)
        {
            reload = Some((game.number, game.secret));
        }
        if matches!(screen, Screen::Playing | Screen::Complete) && !menu_smoke {
            if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                last_horizontal = -1;
            }
            if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                last_horizontal = 1;
            }
            pending_bomb |= is_key_pressed(KeyCode::Space);
            pending_jump |= is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W);
            accumulator += (get_frame_time() as f64).min(0.15);
            if smoke.is_some() {
                accumulator = 1.0 / 30.0;
            }
            while accumulator >= 1.0 / 30.0 {
                if matches!(smoke_scene.as_deref(), Some("gates" | "station")) && frames == 3 {
                    game.player.x += 120.0;
                }
                let input = if smoke.is_some() {
                    if smoke_wall_jump && game.player.wall != 0 && wall_jump_direction.is_none() {
                        wall_jump_direction = Some(-game.player.facing);
                    }
                    Input {
                        horizontal: if smoke_scene.is_some() {
                            0
                        } else {
                            wall_jump_direction.unwrap_or(1)
                        },
                        jump: smoke_scene.is_none()
                            && wall_jump_direction.is_none()
                            && frames % 45 == 1,
                        bomb: smoke_scene.is_none() && !smoke_wall_jump && frames % 35 == 1,
                        duck: false,
                    }
                } else {
                    Input {
                        horizontal: toxic2::controller::horizontal_input(
                            is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
                            is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
                            last_horizontal,
                        ),
                        jump: pending_jump || is_key_down(KeyCode::Up) || is_key_down(KeyCode::W),
                        duck: is_key_down(KeyCode::Down) || is_key_down(KeyCode::S),
                        bomb: pending_bomb,
                    }
                };
                pending_bomb = false;
                pending_jump = false;
                let was_on_wall = game.player.wall != 0;
                game.step(input, &assets);
                if smoke_wall_jump
                    && was_on_wall
                    && game.player.movement.phase == toxic2::controller::Phase::Jump
                {
                    wall_jump_frame = Some(frames);
                }
                if !menu_audio.effects_muted {
                    for name in &game.sounds {
                        if let Some(sound) = sounds.get(name) {
                            audio::play_sound_once(sound);
                        }
                    }
                }
                accumulator -= 1.0 / 30.0;
            }
            screen = match game.status {
                Status::Dead => Screen::Dead,
                Status::Complete | Status::Secret if game.completion_ready() => Screen::Complete,
                _ => Screen::Playing,
            };
        } else {
            accumulator = 0.0;
        }
        if !recorded && matches!(screen, Screen::Complete | Screen::Dead) {
            save.record(&game);
            if smoke.is_none()
                && let Err(e) = save.write()
            {
                save_error = e;
            }
            recorded = true;
        }
        set_camera(&Camera2D {
            render_target: Some(target.clone()),
            ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, 550.0, 400.0))
        });
        clear_background(Color::from_rgba(42, 49, 43, 255));
        if matches!(
            screen,
            Screen::Playing
                | Screen::Pause
                | Screen::Dead
                | Screen::Complete
                | Screen::ConfirmGame
                | Screen::ConfirmCells
        ) {
            renderer.world(&assets, &game, &save);
        }
        let name = match screen {
            Screen::Title => "title",
            Screen::Select => "map",
            Screen::Help => "help",
            Screen::Options => "options",
            Screen::Credits => "credits",
            Screen::Scores => "scores",
            Screen::Pause => "game_paused",
            Screen::ConfirmGame => "confirm_game",
            Screen::ConfirmCells => "confirm_cells",
            Screen::Dead => "game_over",
            Screen::Complete => toxic2::presentation::popup_variant(
                game.secret || smoke_scene.as_deref() == Some("menu-secret-complete"),
                game.status == Status::Secret,
                if smoke_scene.as_deref() == Some("menu-final") {
                    20
                } else {
                    game.number
                },
            ),
            Screen::Playing => "",
        };
        if !name.is_empty() {
            let age = menus.enter(
                name,
                if smoke.is_some() {
                    1.0 / 30.0
                } else {
                    get_frame_time() as f64
                },
            );
            let popup = matches!(
                screen,
                Screen::Pause
                    | Screen::Dead
                    | Screen::Complete
                    | Screen::ConfirmGame
                    | Screen::ConfirmCells
            );
            let popup_age = if screen == Screen::Complete {
                game.completion.as_ref().map_or(age, |c| c.popup_age)
            } else {
                age
            };
            let ready = !popup || popup_age >= 22;
            let origin = if popup {
                let p = assets.metadata.presentation.as_ref().unwrap();
                let offset = p.popup_motion[(popup_age as usize + 1).min(22)];
                draw_rectangle(
                    0.0,
                    0.0,
                    550.0,
                    400.0,
                    Color::new(0.0, 0.0, 0.0, (popup_age as f32 / 22.0).min(1.0) * 0.6),
                );
                vec2(275.0 + offset[0], 200.0 + offset[1])
            } else {
                Vec2::ZERO
            };
            let action = menus.draw(
                name,
                age,
                origin,
                if menu_smoke {
                    match smoke_scene.as_deref() {
                        Some("menu-complete-hover-map") => vec2(143.0, 345.0),
                        Some("menu-complete-hover-next" | "menu-complete-pressed") => {
                            vec2(406.0, 345.0)
                        }
                        _ => vec2(-100.0, -100.0),
                    }
                } else {
                    mouse_ui()
                },
                if menu_smoke {
                    smoke_scene.as_deref() == Some("menu-complete-pressed")
                } else {
                    is_mouse_button_down(MouseButton::Left)
                },
                !menu_smoke && ready && is_mouse_button_pressed(MouseButton::Left),
                menu_audio,
                &|button| {
                    button.level().is_none_or(|(number, secret)| {
                        if secret {
                            save.secrets.contains(&number)
                        } else {
                            number <= save.unlocked + 1
                        }
                    })
                },
                &toxic_text_scaled,
            );
            if screen == Screen::Select {
                let hovered = menus.hovered.as_deref().and_then(|action| {
                    let parts: Vec<_> = action.split(':').collect();
                    (parts.len() == 3 && parts[0] == "level")
                        .then(|| parts[1].parse::<usize>().ok().map(|n| (n, parts[2] == "1")))
                        .flatten()
                });
                let (description, cells) = if let Some((number, secret)) = hovered {
                    let names = if secret {
                        &menus.manifest.secret_names
                    } else {
                        &menus.manifest.level_names
                    };
                    let counts = if secret {
                        &menus.manifest.secret_powercell_count
                    } else {
                        &menus.manifest.powercell_count
                    };
                    let title = names
                        .get(number)
                        .map(String::as_str)
                        .unwrap_or(LEVEL_NAMES[number - 1]);
                    let prefix = format!("{}{}:", if secret { "secret" } else { "level" }, number);
                    let count = save
                        .cells
                        .iter()
                        .filter(|cell| cell.starts_with(&prefix))
                        .count();
                    (
                        format!("{number}.{} - {title}", usize::from(secret)),
                        format!("{count}/{}", counts.get(number).unwrap_or(&0)),
                    )
                } else {
                    (
                        "CLICK A ZONE TO PLAY".to_owned(),
                        format!("{}/500", save.cells.len()),
                    )
                };
                let green = Color::from_rgba(131, 221, 34, 255);
                text(&description, 63.0, 311.0, 8.0, green);
                text(&cells, 484.0 - measured(&cells).width, 311.0, 8.0, green);
            }
            if screen == Screen::Help {
                text(
                    "WASD / ARROWS: MOVE    SPACE: BOMB    P / ESC: PAUSE",
                    60.0,
                    379.0,
                    8.0,
                    WHITE,
                );
                text(
                    "R: RETRY    M: AUDIO    F11: FULLSCREEN",
                    60.0,
                    391.0,
                    8.0,
                    WHITE,
                );
            }
            if screen == Screen::Scores {
                text(
                    "OFFLINE - LOCAL PROGRESS IS SAVED ON THIS COMPUTER",
                    60.0,
                    320.0,
                    8.0,
                    WHITE,
                );
            }
            if screen == Screen::Options && !options_message.is_empty() {
                let y = if options_message.starts_with("SAVED") {
                    156.0
                } else {
                    266.0
                };
                draw_rectangle(134.0, y - 11.0, 283.0, 31.0, BLACK);
                text(
                    &options_message,
                    275.0 - measured(&options_message).width / 2.0,
                    y,
                    8.0,
                    WHITE,
                );
            }
            let confirmation = matches!(screen, Screen::ConfirmGame | Screen::ConfirmCells);
            let mut action = action;
            if !menu_smoke
                && ready
                && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
            {
                action = Some(
                    match screen {
                        Screen::Title => "continue-native",
                        Screen::Dead => "retry",
                        Screen::Pause | Screen::ConfirmGame | Screen::ConfirmCells => "resume",
                        Screen::Complete => "next",
                        _ => "",
                    }
                    .to_owned(),
                );
            }
            if let Some(action) = action {
                if action.starts_with("level:") {
                    let parts: Vec<_> = action.split(':').collect();
                    reload = Some((parts[1].parse().unwrap(), parts[2] == "1"));
                } else {
                    match action.as_str() {
                        "play" => screen = Screen::Select,
                        "map" if !confirmation => {
                            save.record(&game);
                            if smoke.is_none()
                                && let Err(e) = save.write()
                            {
                                save_error = e;
                            }
                            screen = Screen::Select;
                        }
                        "continue-native" => reload = Some((save.unlocked.min(19) + 1, false)),
                        "help" => {
                            help_return = screen;
                            screen = Screen::Help;
                        }
                        "options" => {
                            options_message.clear();
                            screen = Screen::Options;
                        }
                        "credits" => screen = Screen::Credits,
                        "scores" | "submit" => screen = Screen::Scores,
                        "back" => {
                            screen = if screen == Screen::Help {
                                help_return
                            } else {
                                Screen::Title
                            }
                        }
                        "retry" => reload = Some((game.number, game.secret)),
                        "next" | "secret" | "ending" => {
                            if !game.secret
                                && let Some(next) = game.next_map()
                            {
                                reload = Some(next);
                            } else {
                                screen = Screen::Select;
                            }
                        }
                        "map" if confirmation => screen = Screen::Options,
                        "resume" if confirmation => {
                            if screen == Screen::ConfirmGame {
                                save.unlocked = 0;
                                save.completed.clear();
                                save.secrets.clear();
                                options_message = "SAVED GAME CLEARED!".to_owned();
                            } else {
                                save.cells.clear();
                                options_message = "POWER CELLS CLEARED!".to_owned();
                            }
                            if smoke.is_none()
                                && let Err(e) = save.write()
                            {
                                save_error = e;
                            }
                            screen = Screen::Options;
                        }
                        "resume" => screen = Screen::Playing,
                        "clear-game" => screen = Screen::ConfirmGame,
                        "clear-cells" => screen = Screen::ConfirmCells,
                        "music" | "effects" => {
                            if action == "music" {
                                menu_audio.music_muted = !menu_audio.music_muted;
                            } else {
                                menu_audio.effects_muted = !menu_audio.effects_muted;
                            }
                            for (name, sound) in &sounds {
                                let music = matches!(*name, "music" | "menu");
                                if (music && menu_audio.music_muted)
                                    || (!music && menu_audio.effects_muted)
                                {
                                    audio::stop_sound(sound);
                                }
                            }
                            save.muted = menu_audio.music_muted && menu_audio.effects_muted;
                            if action == "music" {
                                music_started = false;
                            }
                            if smoke.is_none()
                                && let Err(e) = save.write().and_then(|()| menu_audio.write())
                            {
                                save_error = e;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        if !save_error.is_empty() {
            text(&format!("Save error: {save_error}"), 8.0, 395.0, 12.0, RED);
        }
        if !menu_smoke && is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        set_default_camera();
        clear_background(BLACK);
        let scale = (screen_width() / 550.0).min(screen_height() / 400.0);
        draw_texture_ex(
            &target.texture,
            (screen_width() - 550.0 * scale) / 2.0,
            (screen_height() - 400.0 * scale) / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(550.0 * scale, 400.0 * scale)),
                flip_y: true,
                ..Default::default()
            },
        );
        if let Some((number, secret)) = reload {
            match Game::load(&assets, number, secret) {
                Ok(mut new_game) => {
                    let prefix = format!("{}{}:", if secret { "secret" } else { "level" }, number);
                    for e in &mut new_game.entities {
                        if e.id == 210 && save.cells.contains(&format!("{prefix}{}", e.cell)) {
                            e.alive = false;
                            new_game.cells.insert(e.cell);
                        }
                    }
                    game = new_game;
                    renderer.reset(&game);
                    screen = Screen::Playing;
                    recorded = false;
                    accumulator = 0.0;
                }
                Err(e) => {
                    save_error = e;
                    screen = Screen::Select;
                }
            }
        }
        let smoke_finished = smoke.is_some_and(|count| frames >= count.max(1))
            || wall_jump_frame.is_some_and(|frame| frames >= frame + 3);
        if smoke_finished && let Some(path) = &screenshot {
            target.texture.get_texture_data().export_png(path);
        }
        next_frame().await;
        if smoke_finished {
            if smoke_wall_jump && wall_jump_frame.is_none() {
                eprintln!("TOXIC2 WALL-JUMP SMOKE FAILED: no wall jump within bounded frames");
                std::process::exit(1);
            }
            if smoke_scene.as_deref() == Some("diggers") {
                let states: Vec<_> = game
                    .bombs
                    .iter()
                    .map(|b| b.digger_animation.attachment.label())
                    .collect();
                if frames >= 8 && states != ["normal", "left", "right", "up", "down"] {
                    eprintln!("TOXIC2 DIGGER SMOKE FAILED: {states:?}");
                    std::process::exit(1);
                }
                println!(
                    "Digger states {states:?}, visible layers {}",
                    game.bombs
                        .iter()
                        .filter(|b| b.digger_layers().is_some())
                        .count()
                );
            }
            println!(
                "TOXIC2 WINDOW SMOKE PASS: {frames} frames, map {}, checksum {:016x}, phase {:?}, wall-jump frame {:?}",
                game.number,
                game.checksum(),
                game.player.movement.phase,
                wall_jump_frame,
            );
            break;
        }
    }
}
