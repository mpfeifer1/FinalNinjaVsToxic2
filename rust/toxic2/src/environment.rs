use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Animation {
    pub frames: Vec<[f32; 6]>,
}

#[derive(Deserialize)]
pub struct Environment {
    pub file: String,
    pub animations: BTreeMap<String, Animation>,
}

impl Environment {
    pub fn frame(&self, name: &str, age: u32) -> Option<[f32; 6]> {
        let frames = &self.animations.get(name)?.frames;
        frames.get(age as usize % frames.len()).copied()
    }
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub age: u32,
}

fn layer(name: &'static str, x: f32, y: f32, age: u32) -> Layer {
    Layer {
        name,
        x,
        y,
        sx: 1.0,
        sy: 1.0,
        age,
    }
}

pub fn acid_tile(id: i32, age: u32) -> Vec<Layer> {
    let mut layers = vec![];
    if matches!(id, 255..=258 | 268..=271) {
        let right = matches!(id, 256 | 258 | 270 | 271);
        layers.push(layer(
            if right {
                "acid_flow_right"
            } else {
                "acid_flow_left"
            },
            if right { -0.05 } else { 0.0 },
            0.0,
            age,
        ));
        if matches!(id, 257 | 258) {
            layers.push(layer("acid_splash", 19.0, 24.25, age));
        } else if (268..=271).contains(&id) {
            let mut splash = layer("acid_splash", 21.85, 7.1, age);
            splash.sx = 0.699_996_95;
            splash.sy = 0.699_996_95;
            layers.push(splash);
        }
    }
    if matches!(id, 201 | 202 | 268..=271) {
        layers.push(layer(
            if matches!(id, 201 | 268 | 270) {
                "acid_surface_left"
            } else {
                "acid_surface_right"
            },
            0.0,
            0.0,
            age,
        ));
        layers.push(layer("acid_bubbles", 0.0, 0.0, age));
    } else if id == 203 {
        layers.push(layer("acid_fill", 0.0, 0.0, age));
    }
    layers
}

pub fn acid_pool(scroll: [f64; 2], width: usize, height: usize, age: u32) -> Vec<Layer> {
    let surface = height as f32 - 60.0 + scroll[1] as f32;
    let mut wall = layer(
        "acid_wall",
        0.0,
        height as f32 - 191.0 + scroll[1] as f32,
        age,
    );
    wall.sx = width as f32 / 550.0;
    let mut fill = layer(
        "acid_fill",
        -(scroll[0] % 32.0).abs() as f32,
        surface + 32.0,
        age,
    );
    fill.sx = 21.15625;
    fill.sy = 2.0;
    let mut layers = vec![wall, fill];
    let shift = -(scroll[0] % 32.0).abs() as f32;
    for column in 0..21 {
        layers.push(layer(
            if column % 2 == 0 {
                "acid_surface_left"
            } else {
                "acid_surface_right"
            },
            shift + column as f32 * 32.0,
            surface,
            age,
        ));
    }
    let mut smoke_x = scroll[0];
    if smoke_x < -1100.0 {
        smoke_x += 550.0;
    }
    if smoke_x > -550.0 {
        smoke_x -= 550.0;
    }
    for column in 0..33 {
        let x = smoke_x as f32 + column as f32 * 50.0;
        let phase = (column % 11) as u32;
        layers.push(layer("acid_bubbles", x, surface, age + phase * 23));
        layers.push(layer(
            "acid_smoke",
            x + 14.5,
            surface + 10.0,
            age + phase * 61,
        ));
    }
    layers
}

pub fn collapse_stage(age: u32) -> u8 {
    match age {
        0..=11 => 0,
        12..=17 => 1,
        18..=19 => 2,
        20..=21 => 3,
        22..=23 => 4,
        24..=25 => 5,
        26..=27 => 6,
        _ => 7,
    }
}
