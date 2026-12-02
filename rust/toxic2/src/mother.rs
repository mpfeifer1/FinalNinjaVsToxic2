//! Mother: recovered FinalBoss/BossLaser/BossDebris/BossMissile timelines.
use crate::game::Terrain;
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path, sync::OnceLock};

fn original_trig(degrees: i32) -> [f64; 2] {
    static TRIG: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
    TRIG.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/toxic2/laser-trig.json"))
            .expect("Original Mother trigonometry")
    })[degrees.rem_euclid(360) as usize]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    Pre,
    DoorWait,
    Start,
    Grow,
    Wait,
    Pulse,
    Laser,
    Fire,
    Growback,
    Die,
}

impl State {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pre => "pre",
            Self::DoorWait => "doorwait",
            Self::Start => "start",
            Self::Grow => "grow",
            Self::Wait => "wait",
            Self::Pulse => "pulse",
            Self::Laser => "laser",
            Self::Fire => "fire",
            Self::Growback => "growback",
            Self::Die => "die",
        }
    }
}

#[derive(Deserialize)]
pub struct Animation {
    pub frames: Vec<[f32; 6]>,
}
#[derive(Deserialize)]
pub struct Art {
    pub file: String,
    pub animations: BTreeMap<String, Animation>,
}

pub struct MotherAssets {
    pub art: Art,
    pub atlas: image::RgbaImage,
    pub cover: image::RgbaImage,
    pub solid: image::RgbaImage,
    pub hole: image::RgbaImage,
    pub border: image::RgbaImage,
}

impl MotherAssets {
    pub fn load(root: &Path) -> Result<Self, String> {
        let art = serde_json::from_slice(
            &std::fs::read(root.join("mother.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let read = |name| {
            image::open(root.join(name))
                .map(|i| i.into_rgba8())
                .map_err(|e| e.to_string())
        };
        Ok(Self {
            art,
            atlas: read("mother.png")?,
            cover: read("mother-cover.png")?,
            solid: read("mother-solid.png")?,
            hole: read("mother-hole.png")?,
            border: read("mother-border.png")?,
        })
    }
    pub fn frame(&self, name: &str, age: u32) -> Option<[f32; 6]> {
        let frames = &self.art.animations.get(name)?.frames;
        frames.get(age as usize % frames.len()).copied()
    }
    pub fn pixel(&self, name: &str, age: u32, x: f64, y: f64) -> bool {
        let Some(f) = self.frame(name, age) else {
            return false;
        };
        let sx = (x - f64::from(f[4])).floor() as i32;
        let sy = (y - f64::from(f[5])).floor() as i32;
        sx >= 0
            && sy >= 0
            && sx < f[2] as i32
            && sy < f[3] as i32
            && self
                .atlas
                .get_pixel(f[0] as u32 + sx as u32, f[1] as u32 + sy as u32)[3]
                != 0
    }
}

#[derive(Default, Debug)]
pub struct Events {
    pub pause_player: bool,
    pub release_player: bool,
    pub close_doors: bool,
    pub lock_camera: bool,
    pub release_camera: bool,
    pub open_exit: bool,
    pub screen_shake: bool,
    pub crushed: bool,
    pub cover_changed: bool,
    pub explosions: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Laser {
    pub active: bool,
    pub degrees: i32,
    pub direction: i32,
    pub age: u32,
    pub end: [f64; 2],
}
#[derive(Clone, Debug)]
pub struct Missile {
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    pub age: u32,
    pub active: bool,
    start: [f64; 2],
    direction: [f64; 2],
}
#[derive(Clone, Debug)]
pub struct Debris {
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    pub variant: u8,
    pub active: bool,
    speed: f64,
    spin: f64,
}
impl Missile {
    pub fn new(x: f64, y: f64, rotation: f64) -> Self {
        Self {
            x,
            y,
            rotation,
            age: 0,
            active: true,
            start: [x, y],
            direction: original_trig(rotation as i32 - 90),
        }
    }
    pub fn step(&mut self, width: f64, height: f64) {
        self.age += 1;
        self.x = self.start[0] + f64::from(self.age) * 8.0 * self.direction[0];
        self.y = self.start[1] + f64::from(self.age) * 8.0 * self.direction[1];
        self.active = self.x >= 0.0 && self.y >= 0.0 && self.x <= width && self.y <= height;
    }
}
impl Debris {
    pub fn step(&mut self, height: f64) {
        if !self.active {
            return;
        }
        self.y += self.speed;
        self.speed = (self.speed + 1.0).min(20.0);
        self.rotation = (self.rotation + self.spin).rem_euclid(360.0);
        if self.y > height {
            self.active = false;
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub name: &'static str,
    pub age: u32,
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
}

#[derive(Clone, Debug)]
pub struct Mother {
    pub x: f64,
    pub y: f64,
    pub state: State,
    pub hits: u8,
    pub stage: u8,
    pub animation_age: u32,
    pub wait_count: u32,
    pub hit: bool,
    pub hit_count: u32,
    pub hit_record: u32,
    pub cover: Vec<u8>,
    pub cover_revision: u32,
    pub laser: Laser,
    pub missiles: Vec<Missile>,
    pub debris: Vec<Debris>,
    pub player_paused: bool,
    pub camera_locked: bool,
    pub finished: bool,
    visual: State,
    prev_weapon: Option<State>,
    laser_out: bool,
    regrowth_age: Option<u32>,
    die_count: u32,
    underlying: Option<Vec<u8>>,
    solid_mask: Vec<u8>,
}

impl Mother {
    pub fn new(x: f64, y: f64, assets: &MotherAssets) -> Self {
        Self {
            x,
            y,
            state: State::Pre,
            hits: 5,
            stage: 1,
            animation_age: 0,
            wait_count: 0,
            hit: false,
            hit_count: 0,
            hit_record: 0,
            cover: vec![0; assets.cover.as_raw().len()],
            cover_revision: 0,
            laser: Laser {
                active: false,
                degrees: 180,
                direction: 1,
                age: 0,
                end: [x, y - 149.0],
            },
            missiles: vec![],
            debris: [-288.0, -160.0, 160.0, 288.0]
                .into_iter()
                .map(|dx| Debris {
                    x: x + dx,
                    y: 0.0,
                    rotation: 0.0,
                    variant: 1,
                    active: false,
                    speed: 1.0,
                    spin: 1.0,
                })
                .collect(),
            player_paused: false,
            camera_locked: false,
            finished: false,
            visual: State::Pre,
            prev_weapon: None,
            laser_out: false,
            regrowth_age: None,
            die_count: 0,
            underlying: None,
            solid_mask: assets.solid.as_raw().clone(),
        }
    }

    pub fn cover_origin(&self) -> [i32; 2] {
        [self.x as i32 - 91, self.y as i32 - 148]
    }
    pub fn underlying_ground(&self) -> Option<&[u8]> {
        self.underlying.as_deref()
    }
    pub fn heart_origin(&self) -> [f64; 2] {
        [self.x - 19.0, self.y - 63.0]
    }
    pub fn cover_collision(&self, x: f64, y: f64) -> bool {
        let [ox, oy] = self.cover_origin();
        let (x, y) = (x.floor() as i32 - ox, y.floor() as i32 - oy);
        (0..182).contains(&x)
            && (0..162).contains(&y)
            && self.cover[(y as usize * 182 + x as usize) * 4 + 3] != 0
    }

    pub fn cut_with_star(&mut self, x: f64, y: f64) {
        let [ox, oy] = self.cover_origin();
        let (cx, cy) = (x.floor() as i32 - ox, y.floor() as i32 - oy);
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                let (px, py) = (cx + dx, cy + dy);
                if dx * dx + dy * dy <= 16 && (0..182).contains(&px) && (0..162).contains(&py) {
                    let i = (py as usize * 182 + px as usize) * 4;
                    self.cover[i..i + 4].fill(0);
                }
            }
        }
        self.cover_revision += 1;
    }

    /// The original explosion checks its pixel mask against the separate heart
    /// holder, not the cover. The cover prevents the bomb from reaching it.
    pub fn heart_overlap(
        &self,
        assets: &MotherAssets,
        mut blast: impl FnMut(f64, f64) -> bool,
    ) -> bool {
        let Some(f) = assets.frame("heart", 0) else {
            return false;
        };
        let [ox, oy] = self.heart_origin();
        for y in 0..f[3] as u32 {
            for x in 0..f[2] as u32 {
                if assets.atlas.get_pixel(f[0] as u32 + x, f[1] as u32 + y)[3] != 0
                    && blast(
                        ox + f64::from(f[4]) + f64::from(x),
                        oy + f64::from(f[5]) + f64::from(y),
                    )
                {
                    return true;
                }
            }
        }
        false
    }

    /// Call once per overlapping explosion's checkRobots callback (frame six).
    pub fn heart_contact(&mut self) -> bool {
        self.hit_record += 1;
        if self.hit_record != 3 || self.state == State::Grow || self.hit || self.hits == 0 {
            return false;
        }
        self.hits -= 1;
        self.hit_count = 0;
        self.laser.active = false;
        if self.hits == 0 {
            self.state = State::Die
        } else {
            if self.state == State::Laser {
                self.finish_laser_start();
            }
            self.hit = true;
        }
        true
    }

    pub fn cut_cover(&mut self, x: f64, y: f64, assets: &MotherAssets) {
        let [ox, oy] = self.cover_origin();
        let (left, top) = (x as i32 - 40 - ox, y as i32 - 40 - oy);
        for sy in 0..80 {
            for sx in 0..80 {
                let (dx, dy) = (left + sx, top + sy);
                if !(0..182).contains(&dx) || !(0..162).contains(&dy) {
                    continue;
                }
                let i = (dy as usize * 182 + dx as usize) * 4;
                let alpha = self.cover[i + 3];
                if alpha == 0 {
                    continue;
                }
                for image in [&assets.border, &assets.hole] {
                    let p = image.get_pixel(sx as u32, sy as u32).0;
                    let a = (u32::from(p[3]) * u32::from(alpha) + 127) / 255;
                    if a > 0 {
                        let old_a = u32::from(self.cover[i + 3]);
                        let out = a + (old_a * (255 - a) + 127) / 255;
                        for (c, &v) in p.iter().enumerate().take(3) {
                            self.cover[i + c] = ((u32::from(v) * a
                                + u32::from(self.cover[i + c]) * old_a * (255 - a) / 255)
                                / out) as u8;
                        }
                        self.cover[i + 3] = out as u8;
                    }
                }
                if self.cover[i..i + 3] == [0, 255, 0] {
                    self.cover[i..i + 4].fill(0);
                }
            }
        }
        // cutBossHole adds a black leading edge in each scan direction.
        for horizontal in [false, true] {
            for a in 0..=80 {
                for b in 0..=80 {
                    let (dx, dy) = if horizontal {
                        (left + b, top + a)
                    } else {
                        (left + a, top + b)
                    };
                    if !(0..182).contains(&dx) || !(0..162).contains(&dy) {
                        continue;
                    }
                    let i = (dy as usize * 182 + dx as usize) * 4;
                    let (nx, ny) = if horizontal {
                        (dx - 1, dy)
                    } else {
                        (dx, dy - 1)
                    };
                    let clear = nx < 0
                        || ny < 0
                        || self.cover[(ny as usize * 182 + nx as usize) * 4 + 3] == 0;
                    if clear && self.cover[i..i + 4] == [68, 82, 76, 255] {
                        self.cover[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
                        break;
                    }
                }
            }
        }
        self.cover_revision += 1;
    }

    /// Installs the immutable body mask once; cover writes always start from
    /// the saved underlying terrain so both holes and regrowth are persistent.
    pub fn sync_terrain(&mut self, terrain: &mut Terrain) {
        let [ox, oy] = self.cover_origin();
        let first = self.underlying.is_none();
        let mut baseline = self
            .underlying
            .take()
            .unwrap_or_else(|| vec![0; 182 * 162 * 4]);
        for y in 0..162i32 {
            for x in 0..182i32 {
                let (dx, dy) = (ox + x, oy + y);
                if dx < 0 || dy < 0 || dx >= terrain.width as i32 || dy >= terrain.height as i32 {
                    continue;
                }
                let src = (y as usize * 182 + x as usize) * 4;
                let dst = (dy as usize * terrain.width + dx as usize) * 4;
                if first {
                    baseline[src..src + 4].copy_from_slice(&terrain.ground[dst..dst + 4]);
                }
                terrain.ground[dst..dst + 4].copy_from_slice(&baseline[src..src + 4]);
                if self.cover[src + 3] != 0 {
                    terrain.ground[dst..dst + 4].copy_from_slice(&self.cover[src..src + 4]);
                }
            }
        }
        if first {
            for y in 0..239 {
                for x in 0..174 {
                    let (dx, dy) = (
                        self.x as i32 - 87 + x as i32,
                        self.y as i32 - 239 + y as i32,
                    );
                    if dx < 0 || dy < 0 || dx >= terrain.width as i32 || dy >= terrain.height as i32
                    {
                        continue;
                    }
                    let i = (y * 174 + x) * 4;
                    let dst = (dy as usize * terrain.width + dx as usize) * 4;
                    terrain.solid[dst..dst + 4].copy_from_slice(&self.solid_mask[i..i + 4]);
                }
            }
        }
        self.underlying = Some(baseline);
        terrain.revision += 1;
    }

    pub fn sprite(&self) -> (&'static str, u32) {
        if self.visual == State::Laser && !self.laser_out && self.laser.active {
            return ("laser_hold", self.laser.age % 135);
        }
        let age = match self.visual {
            State::Laser if self.laser_out => self.animation_age.min(39),
            State::Laser => self.animation_age.min(29),
            State::Start => self.animation_age.min(59),
            State::Grow => self.animation_age.min(44),
            State::Pulse => self.animation_age.min(148),
            State::Fire => self.animation_age.min(185),
            State::Die => self.animation_age.min(47),
            _ => self.animation_age % 135,
        };
        (self.visual.name(), age)
    }
    pub fn sprites(&self) -> Vec<Sprite> {
        let (name, age) = self.sprite();
        let mut result = vec![Sprite {
            name,
            age,
            x: self.x,
            y: self.y,
            rotation: 0.0,
        }];
        if let Some(age) = self.regrowth_age {
            result.push(Sprite {
                name: "regrowth",
                age: age.min(44),
                x: self.x,
                y: self.y,
                rotation: 0.0,
            });
        }
        for m in &self.missiles {
            if m.active {
                result.push(Sprite {
                    name: "missile",
                    age: m.age,
                    x: m.x,
                    y: m.y,
                    rotation: m.rotation,
                });
            }
        }
        for d in &self.debris {
            if d.active {
                result.push(Sprite {
                    name: match d.variant {
                        1 => "debris1",
                        2 => "debris2",
                        3 => "debris3",
                        4 => "debris4",
                        _ => "debris5",
                    },
                    age: 0,
                    x: d.x,
                    y: d.y,
                    rotation: d.rotation,
                });
            }
        }
        result
    }
    pub fn flashing_red(&self) -> bool {
        self.hit && self.hit_count % 10 < 5 && self.hit_count >= 10
    }

    pub fn danger_pixel(&self, assets: &MotherAssets, x: f64, y: f64) -> bool {
        if assets.pixel("head_mask", 0, x - self.x, y - (self.y - 149.0)) {
            return true;
        }
        self.sprites()
            .iter()
            .skip(1)
            .filter(|s| s.name != "regrowth")
            .any(|s| {
                let r = (-s.rotation).to_radians();
                let (sin, cos) = r.sin_cos();
                let (dx, dy) = (x - s.x, y - s.y);
                assets.pixel(s.name, s.age, dx * cos - dy * sin, dx * sin + dy * cos)
            })
    }

    fn finish_laser_start(&mut self) {
        self.prev_weapon = Some(State::Laser);
        self.laser_out = true;
        self.animation_age = 30;
    }
    fn wait(&mut self, weapon: State) {
        self.prev_weapon = Some(weapon);
        self.wait_count = 0;
        self.state = State::Wait;
    }
    fn draw_body(&mut self, assets: &MotherAssets, events: &mut Events) {
        self.cover.clone_from(assets.cover.as_raw());
        self.cover_revision += 1;
        events.cover_changed = true;
        self.regrowth_age = None;
        if self.hits == 5 {
            self.player_paused = false;
            events.release_player = true;
        }
        self.wait_count = 0;
        self.state = State::Wait;
    }
    pub fn step(
        &mut self,
        px: f64,
        py: f64,
        width: f64,
        height: f64,
        mut collision: impl FnMut(f64, f64) -> bool,
        assets: &MotherAssets,
    ) -> Events {
        let mut e = Events::default();
        // Game.updateRobots precedes updateSafeRobots.
        for d in &mut self.debris {
            d.step(height);
        }
        let changed = self.state != self.visual;
        if changed {
            self.visual = self.state;
            self.animation_age = 0;
            self.laser_out = false;
        }
        let mut new_growth = false;
        if self.hit {
            self.hit_count += 1;
            if self.hit_count >= 120 {
                self.hit_record = 0;
                self.hit = false;
                self.stage += 1;
                self.state = State::Growback;
                self.regrowth_age = Some(0);
                new_growth = true;
            }
        }
        match self.state {
            State::Pre if px > self.x - 221.0 => {
                self.player_paused = true;
                e.pause_player = true;
                self.wait_count = 0;
                self.state = State::DoorWait;
            }
            State::DoorWait => {
                self.wait_count += 1;
                e.close_doors = self.wait_count == 50;
                if self.wait_count >= 100 {
                    self.state = State::Start;
                }
            }
            State::Wait => {
                if !self.camera_locked && px > self.x - 105.0 && px < self.x + 9.0 {
                    self.camera_locked = true;
                    e.lock_camera = true;
                }
                self.wait_count += 1;
                if self.wait_count >= 75 && self.camera_locked && !self.hit {
                    self.state = if self.stage >= 2 && self.prev_weapon == Some(State::Laser) {
                        State::Pulse
                    } else if self.stage >= 4 && self.prev_weapon == Some(State::Pulse) {
                        State::Fire
                    } else {
                        if px < self.x {
                            self.laser.direction = 1;
                        } else if px > self.x {
                            self.laser.direction = -1;
                        }
                        State::Laser
                    };
                }
            }
            State::Growback => {
                if let Some(age) = self.regrowth_age {
                    // The grow holder is a separate lethal sprite, not terrain.
                    e.crushed = assets.pixel("regrowth", age, px - self.x, py - self.y);
                }
            }
            State::Die => {
                self.die_count += 1;
                if self.die_count == 5 {
                    self.die_count = 0;
                    e.explosions.push((
                        self.x - 50.0 + f64::from(macroquad::rand::gen_range(0, 100)),
                        self.y - f64::from(macroquad::rand::gen_range(0, 125)),
                    ));
                }
            }
            _ => {}
        }
        // updateLasers runs after the boss; its beam ignores the destructible cover.
        if self.laser.active {
            self.laser.degrees += self.laser.direction;
            let [cos, sin] = original_trig(self.laser.degrees - 90);
            let blocked = |distance: f64, collision: &mut dyn FnMut(f64, f64) -> bool| {
                let x = (self.x + distance * cos + 0.5).floor();
                let y = (self.y - 149.0 + distance * sin + 0.5).floor();
                x < 0.0 || y < 0.0 || x > width || y > height || collision(x, y)
            };
            let mut distance = 140.0;
            while distance <= 600.0 && !blocked(distance, &mut collision) {
                distance += 20.0;
            }
            let mut fine = distance - 10.0;
            while fine <= distance + 10.0 && !blocked(fine, &mut collision) {
                fine += 1.0;
            }
            // AS leaves the last tested position (not the loop's +1 exit value).
            let end = if fine > distance + 10.0 {
                fine - 1.0
            } else {
                fine
            };
            self.laser.end = [self.x + end * cos, self.y - 149.0 + end * sin];
            self.laser.age += 1;
            if self.laser.age >= 270 {
                self.laser.active = false;
                self.finish_laser_start();
            }
        }
        for m in &mut self.missiles {
            m.step(width, height);
        }
        self.missiles.retain(|m| m.active);
        if !changed {
            let previous = self.animation_age;
            let hold = match self.visual {
                State::Start => 59,
                State::Grow => 44,
                State::Pulse => 148,
                State::Laser if !self.laser_out => 29,
                State::Laser => 39,
                State::Fire => 185,
                State::Die => 47,
                _ => u32::MAX,
            };
            self.animation_age = self.animation_age.saturating_add(1).min(hold);
            if previous != self.animation_age {
                let frame = self.animation_age + 1;
                match self.visual {
                    State::Start if frame == 60 => self.state = State::Grow,
                    State::Grow if frame == 44 => self.draw_body(assets, &mut e),
                    State::Pulse => {
                        if [11, 60, 110].contains(&frame) {
                            e.screen_shake = true;
                            for d in &mut self.debris {
                                d.y = 0.0;
                                d.speed = 1.0;
                                d.rotation = f64::from(macroquad::rand::gen_range(0, 360));
                                d.spin = if macroquad::rand::gen_range(0, 2) == 0 {
                                    -1.0
                                } else {
                                    1.0
                                };
                                d.variant = macroquad::rand::gen_range(1, 6);
                                d.active = true;
                            }
                        }
                        if frame == 149 {
                            self.wait(State::Pulse);
                        }
                    }
                    State::Laser if frame == 30 && !self.laser_out => {
                        self.laser.active = true;
                        self.laser.degrees = 180;
                        self.laser.age = 0;
                    }
                    State::Laser if frame == 40 && self.laser_out => self.wait(State::Laser),
                    State::Fire => {
                        if [25, 65, 105, 145, 185].contains(&frame) {
                            e.screen_shake = true;
                            let angle = ((self.y - 141.0 - (py - 20.0))
                                .atan2(self.x - px)
                                .to_degrees()
                                + 360.0)
                                .round()
                                .rem_euclid(360.0);
                            let rotation = (angle - 90.0).rem_euclid(360.0);
                            self.missiles
                                .push(Missile::new(self.x, self.y - 141.0, rotation));
                        }
                        if frame == 186 {
                            self.wait(State::Fire);
                        }
                    }
                    State::Die if frame == 48 && !self.finished => {
                        self.finished = true;
                        e.open_exit = true;
                        e.release_camera = true;
                    }
                    _ => {}
                }
            }
        }
        if let (false, Some(age)) = (new_growth, self.regrowth_age.as_mut()) {
            *age += 1;
            if *age == 43 {
                self.draw_body(assets, &mut e);
            }
        }
        e
    }
}
