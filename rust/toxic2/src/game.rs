//! Fixed 30 Hz native simulation. Coordinates and acceleration use Flash frame units.
use crate::{
    assets::Assets,
    bomb::{BasicBomb, Boundaries, CollisionWorld, Direction, PlayerLaunch, PlayerState},
    controller::{Movement, Phase, adjust_floor, check_floor, on_ground},
    level::Level,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf};

pub const SECRET_LEVELS: [usize; 10] = [2, 6, 7, 9, 12, 13, 16, 17, 18, 20];
pub const LEVEL_NAMES: [&str; 20] = [
    "HACKING THE SYSTEM",
    "AEROSOL",
    "LASER PHASER",
    "DIGG IT",
    "STEADY PLATFORM",
    "ARACHNOPHOBIA",
    "THE HIGHS AND LOWS",
    "TAKE COVER",
    "READY AIM FIRE",
    "BIGFOOT",
    "WHEEL DEAL",
    "ANKLE BITERS",
    "LOOSE GROUND",
    "CLOSE PROXIMITY",
    "REGENERATION",
    "BLAST FROM THE PAST",
    "CHAIN REACTION",
    "VERTIGO",
    "REMOTE CONTROL",
    "MOTHER",
];

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub horizontal: i8,
    pub jump: bool,
    pub duck: bool,
    pub bomb: bool,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub facing: i8,
    pub grounded: bool,
    pub wall: i8,
    pub duck: bool,
    pub health: u8,
    pub invulnerable: u32,
    pub bomb_type: u8,
    pub ammo: u8,
    pub movement: Movement,
    jump_held: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Playing,
    Dead,
    Complete,
    Secret,
}

pub struct Completion {
    pub age: u32,
    pub frames: u32,
    pub pad_cell: usize,
    pub popup_age: u32,
}

#[derive(Clone)]
pub struct Entity {
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub home_x: f64,
    pub home_y: f64,
    pub dir: i8,
    pub vx: f64,
    pub vy: f64,
    pub timer: u32,
    pub health: i32,
    pub hurt: u32,
    pub alive: bool,
    pub path: Vec<(f64, f64)>,
    pub target: usize,
    pub path_dir: i32,
    pub cell: usize,
    pub falling: bool,
    pub animation_started: Option<u32>,
    pub zapper: Option<crate::zapper::Zapper>,
}

#[derive(Clone)]
pub struct Bomb {
    pub body: BasicBomb,
    pub kind: u8,
    pub age: u32,
    pub pulses: u8,
    pub digging: bool,
    pub dig_dir: (f64, f64),
    pub digger_animation: crate::digger::DiggerAnimation,
}

impl Bomb {
    pub fn digger_layers(&self) -> Option<(&'static str, u32, u32)> {
        (self.kind == 3 && !self.digging).then_some((
            self.digger_animation.attachment.label(),
            self.digger_animation.age.saturating_sub(1),
            self.age.saturating_sub(1),
        ))
    }
}

#[derive(Clone)]
pub struct Blast {
    pub x: f64,
    pub y: f64,
    pub kind: u8,
    pub age: u32,
}

pub struct Shot {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub age: u32,
    pub missile: bool,
}

pub struct Terrain {
    pub width: usize,
    pub height: usize,
    pub ground: Vec<u8>,
    pub solid: Vec<u8>,
    pub revision: u32,
    pub conveyors: Vec<(f64, f64, f64)>,
}

impl Terrain {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        Some((y as usize * self.width + x as usize) * 4)
    }

    pub fn collision(&self, x: f64, y: f64) -> bool {
        self.index(x.floor() as i32, y.floor() as i32)
            .is_some_and(|i| self.ground[i + 3] != 0 || self.solid[i + 3] != 0)
    }

    pub fn paint(&mut self, assets: &Assets, name: &str, x: i32, y: i32, solid: bool) {
        if let Some(rect) = assets.sprite(name, "", 0) {
            let width = self.width as i32;
            let height = self.height as i32;
            let target = if solid {
                &mut self.solid
            } else {
                &mut self.ground
            };
            for sy in 0..rect[3] as usize {
                for sx in 0..rect[2] as usize {
                    let dx = x + sx as i32;
                    let dy = y + sy as i32;
                    if dx < 0 || dy < 0 || dx >= width || dy >= height {
                        continue;
                    }
                    let pixel = assets.pixel(rect, sx, sy);
                    if pixel[3] != 0 {
                        let i = (dy as usize * width as usize + dx as usize) * 4;
                        target[i..i + 4].copy_from_slice(&pixel);
                    }
                }
            }
            self.revision += 1;
        }
    }

    pub fn rectangle(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool) {
        for dy in y..y + h {
            for dx in x..x + w {
                if let Some(i) = self.index(dx, dy) {
                    self.solid[i..i + 4].copy_from_slice(if on {
                        &[78, 105, 98, 255]
                    } else {
                        &[0; 4]
                    });
                }
            }
        }
        self.revision += 1;
    }

    fn collapse_mask(&mut self, assets: &Assets, stage: u8, x: i32, y: i32) {
        let Some(mask) = assets.sprite(&format!("coll_{stage}"), "", 0) else {
            self.rectangle(x, y, 32, 32, false);
            if stage < 7 {
                self.rectangle(x, y, 32, 8, true);
            }
            return;
        };
        for dy in 0..32 {
            for dx in 0..32 {
                if let Some(i) = self.index(x + dx, y + dy) {
                    let pixel = assets.pixel(mask, dx as usize, dy as usize);
                    self.solid[i..i + 4].copy_from_slice(if pixel == [0, 255, 0, 255] {
                        &[0; 4]
                    } else {
                        &pixel
                    });
                }
            }
        }
        self.revision += 1;
    }

    pub fn cut(&mut self, x: f64, y: f64, radius: f64) {
        for dy in (y - radius) as i32..=(y + radius) as i32 {
            for dx in (x - radius) as i32..=(x + radius) as i32 {
                if (f64::from(dx) - x).powi(2) + (f64::from(dy) - y).powi(2) <= radius * radius
                    && let Some(i) = self.index(dx, dy)
                {
                    self.ground[i..i + 4].fill(0);
                }
            }
        }
        self.revision += 1;
    }

    pub fn blast(&mut self, assets: &Assets, x: f64, y: f64) {
        let Some(hole) = assets.sprite("bomb_hole", "", 0) else {
            self.cut(x, y, 38.0);
            return;
        };
        let border = assets.sprite("bomb_border", "", 0);
        for sy in 0..80 {
            for sx in 0..80 {
                let Some(i) = self.index(x as i32 - 40 + sx as i32, y as i32 - 40 + sy as i32)
                else {
                    continue;
                };
                if self.ground[i + 3] == 0 {
                    continue;
                }
                let mask = assets.pixel(hole, sx, sy);
                if mask[1] == 255 && mask[0] == 0 && mask[2] == 0 && mask[3] != 0 {
                    self.ground[i..i + 4].fill(0);
                } else if let Some(border) = border {
                    let pixel = assets.pixel(border, sx, sy);
                    if pixel[3] != 0 {
                        self.ground[i..i + 4].copy_from_slice(&pixel);
                    }
                }
            }
        }
        self.revision += 1;
    }

    fn body_free(&self, x: f64, y: f64, half: f64, height: f64) -> bool {
        let mut dy = 1.0;
        while dy < height {
            if self.collision(x - half, y - dy) || self.collision(x + half, y - dy) {
                return false;
            }
            dy += 3.0;
        }
        !self.collision(x, y - height)
    }
}

impl CollisionWorld for Terrain {
    fn scenery_collision(&self, x: f64, y: f64) -> bool {
        self.collision(x, y)
    }
    fn conveyor_speed(&self, bomb: &BasicBomb) -> Option<f64> {
        self.conveyors
            .iter()
            .find(|(x, y, _)| (bomb.x - x).abs() < 23.0 && (bomb.y + 8.0 - y).abs() < 8.0)
            .map(|p| p.2)
    }
}

pub struct Game {
    pub level: Level,
    pub number: usize,
    pub secret: bool,
    pub terrain: Terrain,
    pub player: Player,
    pub entities: Vec<Entity>,
    pub bombs: Vec<Bomb>,
    pub blasts: Vec<Blast>,
    pub shots: Vec<Shot>,
    pub beams: Vec<(f64, f64, f64, f64)>,
    pub frame: u32,
    pub status: Status,
    pub cells: BTreeSet<usize>,
    pub sounds: Vec<&'static str>,
    pub message: String,
    pub message_time: u32,
    pub message_age: u32,
    pub completion: Option<Completion>,
    transport_frames: u32,
    pub arena_active: bool,
    secret_camera_inset: u32,
    secret_camera_revealing: bool,
    first_info_collected: bool,
    first_info_read: bool,
    ground_growth: Vec<(f64, f64, u32)>,
}

fn enemy(id: i32) -> bool {
    matches!(id, 207|208|224..=227|237..=239|241..=243|247..=254|259|260|266|267|900|901)
}

fn centered(id: i32) -> bool {
    enemy(id) || matches!(id, 211..=222 | 228)
}

impl Game {
    pub fn load(assets: &Assets, number: usize, secret: bool) -> Result<Self, String> {
        let filename = format!("{}{number:02}.xml", if secret { "secret" } else { "level" });
        let xml = std::fs::read_to_string(assets.root.join(filename)).map_err(|e| e.to_string())?;
        let level = Level::from_xml(&xml)?;
        Self::from_level(assets, level, number, secret)
    }

    pub fn from_level(
        assets: &Assets,
        level: Level,
        number: usize,
        secret: bool,
    ) -> Result<Self, String> {
        let width = level.cols * 32;
        let height = level.rows * 32;
        let mut terrain = Terrain {
            width,
            height,
            ground: vec![0; width * height * 4],
            solid: vec![0; width * height * 4],
            revision: 0,
            conveyors: vec![],
        };
        let mut start = None;
        let mut entities = vec![];
        for i in 0..level.ground.len() {
            let x = (i % level.cols * 32) as i32;
            let y = (i / level.cols * 32) as i32;
            for (id, solid) in [(level.ground[i], false), (level.solid[i], true)] {
                if id > 0 {
                    terrain.paint(assets, &format!("tile_{id}"), x, y, solid);
                }
            }
            let id = level.objects[i];
            if id <= 0 {
                continue;
            }
            if id == 1 || id == 2 {
                start = Some((
                    f64::from(x) + if id == 1 { 24.0 } else { 8.0 },
                    f64::from(y) + 26.0,
                    if id == 1 { -1 } else { 1 },
                ));
                terrain.paint(assets, "pad_base", x - 15, y + 26, true);
                continue;
            }
            if matches!(id, 223 | 272) {
                terrain.paint(assets, "pad_base", x - 15, y + 26, true);
            }
            if matches!(id, 231..=236) {
                terrain.paint(assets, &format!("tile_{id}"), x, y, true);
                terrain.conveyors.push((
                    f64::from(x) + 16.0,
                    f64::from(y),
                    if id < 234 { -3.0 } else { 3.0 },
                ));
            }
            if matches!(id, 230 | 244..=246 | 273) {
                terrain.rectangle(x, y, 32, 32, true);
            }
            if id == 262 {
                terrain.collapse_mask(assets, 0, x, y);
            }
            if id == 275 {
                terrain.rectangle(x, y, 32, 32, true);
            }
            let center = centered(id);
            let ex = f64::from(x) + if center { 16.0 } else { 0.0 };
            let ey = f64::from(y)
                + if matches!(id, 211..=222 | 238 | 239 | 241 | 243) {
                    16.0
                } else if enemy(id) {
                    32.0
                } else {
                    0.0
                };
            let path = level
                .lasers
                .iter()
                .find(|p| p.points[0].row == y / 32 && p.points[0].col == x / 32)
                .map(|p| {
                    p.points
                        .iter()
                        .map(|p| (f64::from(p.col * 32 + 16), f64::from(p.row * 32 + 16)))
                        .collect()
                })
                .unwrap_or_default();
            entities.push(Entity {
                id,
                x: ex,
                y: ey,
                home_x: ex,
                home_y: ey,
                dir: if matches!(id, 208 | 225 | 227 | 248 | 250 | 252 | 254) {
                    1
                } else {
                    -1
                },
                vx: 0.0,
                vy: 0.0,
                timer: 0,
                health: if id == 261 {
                    3
                } else if id == 260 {
                    9
                } else if id == 267 {
                    5
                } else {
                    1
                },
                hurt: 0,
                alive: true,
                path,
                target: 1,
                path_dir: 1,
                cell: i,
                falling: false,
                animation_started: None,
                zapper: (id == 228).then(crate::zapper::Zapper::default),
            });
        }
        for (i, id) in level.ground.iter().enumerate() {
            if !(263..=265).contains(id) {
                continue;
            }
            let (dx, dy) = match id {
                263 => (8.0, 49.0),
                264 => (16.0, 44.0),
                _ => (21.0, 45.0),
            };
            let x = (i % level.cols * 32) as f64 + dx;
            let y = (i / level.cols * 32) as f64 + dy;
            entities.push(Entity {
                id: 901,
                x,
                y,
                home_x: x,
                home_y: y,
                dir: 1,
                vx: 0.0,
                vy: 0.0,
                timer: 0,
                health: 1,
                hurt: 0,
                alive: true,
                path: vec![],
                target: 0,
                path_dir: 1,
                cell: i,
                falling: false,
                animation_started: None,
                zapper: None,
            });
        }
        for e in entities.iter_mut().filter(|e| matches!(e.id, 207 | 208)) {
            init_basic_robot(e, &terrain);
        }
        let (x, y, facing) = start.ok_or("Map has no player spawn")?;
        Ok(Self {
            level,
            number,
            secret,
            terrain,
            player: Player {
                x,
                y,
                vx: 0.0,
                vy: 0.0,
                facing,
                grounded: true,
                wall: 0,
                duck: false,
                health: 4,
                invulnerable: 0,
                bomb_type: 1,
                ammo: 5,
                jump_held: false,
                movement: Movement::default(),
            },
            entities,
            bombs: vec![],
            blasts: vec![],
            ground_growth: vec![],
            shots: vec![],
            beams: vec![],
            frame: 0,
            status: Status::Playing,
            cells: BTreeSet::new(),
            sounds: vec![],
            message: String::new(),
            message_time: 0,
            message_age: 0,
            completion: None,
            transport_frames: assets
                .metadata
                .presentation
                .as_ref()
                .map_or(35, |p| p.transport_frames),
            arena_active: false,
            secret_camera_inset: if number == 6 && !secret { 192 } else { 0 },
            secret_camera_revealing: false,
            first_info_collected: false,
            first_info_read: false,
        })
    }

    pub fn camera_position(&self, x: f64, y: f64) -> [f64; 2] {
        let mut scroll = scroll_position(self.terrain.width, self.terrain.height, x, y);
        scroll[0] = scroll[0].max(
            (550.0 - self.terrain.width as f64 + f64::from(self.secret_camera_inset)).min(0.0),
        );
        scroll
    }

    pub fn step(&mut self, input: Input, assets: &Assets) {
        self.sounds.clear();
        if matches!(self.status, Status::Complete | Status::Secret) {
            if let Some(completion) = &mut self.completion {
                self.frame += 1;
                if completion.age + 1 < completion.frames {
                    completion.age += 1;
                    if completion.age == 3 {
                        self.sounds.push("warpout");
                    }
                } else {
                    completion.popup_age += 1;
                }
            }
            return;
        }
        if self.status != Status::Playing {
            return;
        }
        self.frame += 1;
        self.message_time = self.message_time.saturating_sub(1);
        if self.message_time > 0 {
            self.message_age += 1;
        }
        self.player.invulnerable = self.player.invulnerable.saturating_sub(1);
        if self.number == 6 && !self.secret && self.player.x > 1860.0 && self.player.y == 1280.0 {
            self.secret_camera_revealing = true;
        }
        self.move_player(input);
        if input.bomb {
            self.throw_bomb(input.duck);
        }
        self.update_bombs(assets, input.jump);
        self.update_entities(assets);
        self.update_zappers(assets);
        self.update_shots();
        self.update_ground_growth(assets);
        self.update_blasts(assets);
        self.resolve_boss_defeat();
        self.pickups(assets);
        self.update_first_doors(assets);
        if self.secret_camera_revealing {
            if self.secret_camera_inset > 0 {
                self.secret_camera_inset = self.secret_camera_inset.saturating_sub(4);
            } else {
                self.secret_camera_revealing = false;
            }
        }
        if self.player.y > self.terrain.height as f64 - 32.0 {
            self.player.health = 0;
        }
        if self.player.health == 0 {
            self.status = Status::Dead;
            self.sounds.push("hit");
        }
    }

    fn move_player(&mut self, input: Input) {
        let p = &mut self.player;
        let jump_pressed = input.jump && !p.jump_held;
        let jump_released = !input.jump && p.jump_held;
        p.jump_held = input.jump;
        if jump_released {
            p.movement.can_jump = true;
        }
        if !p.grounded {
            p.x = p.x.clamp(12.0, self.terrain.width as f64 - 12.0);
            if p.step_airborne(&self.terrain, input) {
                self.sounds.push("jump");
            }
            return;
        }
        p.movement.phase = Phase::Ground;
        if jump_pressed && p.movement.can_jump {
            p.vy = -16.0;
            p.grounded = false;
            p.movement.phase = Phase::Jump;
            p.movement.can_jump = false;
            p.step_airborne(&self.terrain, input);
            self.sounds.push("jump");
            for b in &mut self.bombs {
                if b.kind == 4 {
                    b.body.vy = -12.0;
                }
            }
            return;
        }
        p.duck = input.duck && p.grounded;
        let accel = if p.vx * f64::from(input.horizontal) < 0.0 {
            1.5
        } else {
            1.0
        };
        if input.horizontal != 0 && !p.duck {
            p.vx = (p.vx + f64::from(input.horizontal) * accel).clamp(-12.0, 12.0);
            p.facing = input.horizontal;
        } else {
            let friction = if p.grounded { 2.0 } else { 1.0 };
            p.vx = p.vx.signum() * (p.vx.abs() - friction).max(0.0);
        }
        let height = if p.duck { 22.0 } else { 43.0 };
        p.wall = 0;
        let sx = p.vx.signum();
        let mut remaining = p.vx.abs();
        while remaining > 0.0 {
            let dx = remaining.min(1.0) * sx;
            if self.terrain.body_free(p.x + dx, p.y, 11.0, height) {
                p.x += dx;
            } else {
                let mut slope = false;
                if p.grounded {
                    for step in 1..=20 {
                        if self
                            .terrain
                            .body_free(p.x + dx, p.y - f64::from(step), 11.0, height)
                        {
                            p.x += dx;
                            p.y -= f64::from(step);
                            slope = true;
                            break;
                        }
                    }
                }
                if !slope {
                    p.vx = 0.0;
                    break;
                }
            }
            remaining -= 1.0;
        }
        p.x = p.x.clamp(12.0, self.terrain.width as f64 - 12.0);
        if p.grounded && p.vy >= 0.0 {
            let mut floor = None;
            for down in 0..=20 {
                if [-10.0, 0.0, 10.0]
                    .iter()
                    .any(|dx| self.terrain.collision(p.x + dx, p.y + f64::from(down)))
                {
                    floor = Some(down);
                    break;
                }
            }
            if let Some(down) = floor {
                p.y += f64::from(down);
                p.vy = 0.0;
            } else {
                p.grounded = false;
            }
        }
        if p.grounded {
            for (x, y, speed) in &self.terrain.conveyors {
                if (p.x - x).abs() < 26.0
                    && (p.y - y).abs() < 8.0
                    && self.terrain.body_free(p.x + speed, p.y, 11.0, height)
                {
                    p.x += speed;
                }
            }
        }
    }

    fn throw_bomb(&mut self, duck: bool) {
        if self.bombs.len() > 40 {
            return;
        }
        if duck && self.bombs.iter().any(|b| b.kind == 4) {
            for b in &mut self.bombs {
                if b.kind == 4 {
                    b.age = 10000;
                }
            }
            return;
        }
        let p = &self.player;
        if p.wall != 0 && !p.grounded {
            return;
        }
        let kind = p.bomb_type;
        let state = if p.duck {
            PlayerState::Duck
        } else if !p.grounded {
            if p.vy < 0.0 {
                PlayerState::Jump
            } else {
                PlayerState::Fall
            }
        } else if p.vx != 0.0 {
            PlayerState::Walk
        } else {
            PlayerState::Stand
        };
        let direction = if p.facing < 0 {
            Direction::Left
        } else {
            Direction::Right
        };
        let [dx, dy] = crate::bomb::player_bomb_offset(kind == 2, state, direction);
        let x = p.x + dx;
        let y = p.y + dy;
        let boundaries = match kind {
            2 => Boundaries {
                left: -15.0,
                right: 16.0,
                top: -7.0,
                bottom: 8.0,
            },
            3 => Boundaries {
                left: -8.5,
                right: 8.5,
                top: -8.5,
                bottom: 8.5,
            },
            _ => Boundaries {
                left: -8.0,
                right: 8.0,
                top: -8.0,
                bottom: 8.0,
            },
        };
        let mut body = BasicBomb::new(x, y, 0.0, 0.0, boundaries, &self.terrain);
        let launch = PlayerLaunch {
            x,
            y,
            direction,
            state,
            vx: p.vx,
            vy: p.vy,
            vertical: self.terrain.collision(x, y),
        };
        if kind == 2 {
            body.launch_platform_from_player(launch);
        } else {
            body.launch_from_player(launch, &self.terrain);
        }
        if kind == 4 {
            body.vx = f64::from(p.facing) * 2.0;
        }
        self.bombs.push(Bomb {
            body,
            kind,
            age: 0,
            pulses: 0,
            digging: false,
            dig_dir: (0.0, 1.0),
            digger_animation: if kind == 3 && matches!(state, PlayerState::Duck) {
                crate::digger::DiggerAnimation::placed()
            } else {
                crate::digger::DiggerAnimation::default()
            },
        });
        if kind != 1 {
            self.player.ammo -= 1;
            if self.player.ammo == 0 {
                self.player.bomb_type = 1;
                self.player.ammo = 5;
            }
        }
        self.sounds.push("throw");
    }

    fn update_bombs(&mut self, assets: &Assets, _jump: bool) {
        let mut blasts = vec![];
        for b in &mut self.bombs {
            b.age += 1;
            if b.digging {
                if b.age.is_multiple_of(20) {
                    b.body.x += b.dig_dir.0 * 50.0;
                    b.body.y += b.dig_dir.1 * 50.0;
                    blasts.push(Blast {
                        x: b.body.x,
                        y: b.body.y - 10.0,
                        kind: 3,
                        age: 0,
                    });
                    b.pulses += 1;
                }
                continue;
            }
            if b.kind == 4 {
                let dir = if b.body.direction == Some(Direction::Left) {
                    -1.0
                } else {
                    1.0
                };
                b.body.vx = dir * 2.0;
                let before = b.body.x;
                b.body.step(&self.terrain);
                if (before - b.body.x).abs() < 0.5 {
                    b.body.direction = Some(if dir < 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    });
                }
            } else if b.kind == 3 {
                b.digger_animation.step(&mut b.body, &self.terrain);
                b.dig_dir = b.digger_animation.attachment.direction();
                if b.age >= 102 {
                    b.digging = true;
                    b.age = 0;
                    blasts.push(Blast {
                        x: b.body.x,
                        y: b.body.y - 10.0,
                        kind: 3,
                        age: 0,
                    });
                    b.pulses = 1;
                }
            } else if b.kind == 2 && b.age >= 5 {
                if b.age == 5 {
                    b.body.x = b.body.x.round();
                    b.body.y = b.body.y.round();
                    self.terrain.paint(
                        assets,
                        "platform_bomb_shape",
                        b.body.x as i32 - 16,
                        b.body.y as i32 - 7,
                        false,
                    );
                    b.body.vx = 0.0;
                    b.body.vy = 0.0;
                }
            } else if b.kind == 2 {
                b.body.step_platform(&self.terrain);
            } else {
                b.body.resume_fall(&self.terrain);
                b.body.step(&self.terrain);
            }
            let fuse = if b.kind == 2 { 153 } else { 101 };
            if (!matches!(b.kind, 3 | 4) && !b.digging && b.age >= fuse) || b.age >= 10000 {
                blasts.push(Blast {
                    x: b.body.x,
                    y: b.body.y - 10.0,
                    kind: b.kind,
                    age: 0,
                });
                b.pulses = 5;
            }
        }
        self.bombs
            .retain(|b| b.pulses < 5 && b.body.y < (self.terrain.height + 100) as f64);
        self.blasts.extend(blasts);
    }

    fn update_zappers(&mut self, assets: &Assets) {
        if !self.entities.iter().any(|e| e.zapper.is_some()) {
            return;
        }
        let scroll = self.camera_position(self.player.x, self.player.y);
        let shapes: Vec<_> = self.bombs.iter().map(|b| bomb_shapes(b, assets)).collect();
        for entity in &mut self.entities {
            let Some(zapper) = &mut entity.zapper else {
                continue;
            };
            let mut bounds = [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ];
            for (name, angle) in [
                ("zapper_base", 0.0),
                ("zapper_head", f64::from(zapper.angle).to_radians()),
            ] {
                if let Some(geometry) = assets.sprite_geometry(name, "", 0, false) {
                    let [x, y, w, h] = geometry.bounds.map(f64::from);
                    let (sin, cos) = angle.sin_cos();
                    for (x, y) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] {
                        let point = [entity.x + x * cos - y * sin, entity.y + x * sin + y * cos];
                        bounds[0] = bounds[0].min(point[0]);
                        bounds[1] = bounds[1].min(point[1]);
                        bounds[2] = bounds[2].max(point[0]);
                        bounds[3] = bounds[3].max(point[1]);
                    }
                }
            }
            if let Some(beam) = zapper.beam {
                bounds[0] = bounds[0].min(entity.x.min(entity.x + beam[0]) - 0.5);
                bounds[1] = bounds[1].min(entity.y.min(entity.y + beam[1]) - 0.5);
                bounds[2] = bounds[2].max(entity.x.max(entity.x + beam[0]) + 0.5);
                bounds[3] = bounds[3].max(entity.y.max(entity.y + beam[1]) + 0.5);
            }
            let visible = bounds[2] >= -scroll[0]
                && bounds[0] <= 550.0 - scroll[0]
                && bounds[3] >= -scroll[1]
                && bounds[1] <= 400.0 - scroll[1];
            let hit = zapper.step(
                visible,
                [entity.x, entity.y],
                [self.terrain.width as f64, self.terrain.height as f64],
                |x, y| {
                    self.bombs.iter().enumerate().find_map(|(i, bomb)| {
                        (bomb.pulses < 5
                            && !bomb.digging
                            && shapes[i].iter().any(|shape| {
                                opaque_at(assets, shape, x - bomb.body.x, y - bomb.body.y)
                            }))
                        .then_some(i)
                    })
                },
            );
            if let Some(index) = hit {
                let bomb = &mut self.bombs[index];
                if bomb.kind == 3 {
                    bomb.digging = true;
                    bomb.age = 0;
                    bomb.pulses += 1;
                } else {
                    bomb.pulses = 5;
                }
                self.blasts.push(Blast {
                    x: bomb.body.x,
                    y: bomb.body.y - 10.0,
                    kind: bomb.kind,
                    age: 0,
                });
            }
        }
        self.bombs.retain(|bomb| bomb.pulses < 5);
    }

    fn damage(&mut self) {
        if self.player.invulnerable == 0 {
            self.player.health = self.player.health.saturating_sub(1);
            self.player.invulnerable = 60;
            self.player.vy = -8.0;
            self.player.grounded = false;
            self.player.movement.phase = Phase::Jump;
            self.player.wall = 0;
            self.sounds.push("hit");
        }
    }

    fn stamp_genesis(&mut self, assets: &Assets, name: &str, x: f64, y: f64) {
        let Some(rect) = assets.sprite(name, "", 0) else {
            return;
        };
        let mut changed = false;
        for sy in 0..(rect[3] as usize).min(80) {
            for sx in 0..(rect[2] as usize).min(80) {
                let px = (x - 41.0) as i32 + sx as i32;
                let py = (y - 41.0) as i32 + sy as i32;
                let Some(i) = self.terrain.index(px, py) else {
                    continue;
                };
                let cell = py as usize / 32 * self.level.cols + px as usize / 32;
                if self.level.background[cell] != 240 {
                    continue;
                }
                let source = assets.pixel(rect, sx, sy);
                let sa = u32::from(source[3]);
                if sa == 0 {
                    continue;
                }
                let target = &mut self.terrain.solid[i..i + 4];
                let da = u32::from(target[3]);
                let alpha = sa * 255 + da * (255 - sa);
                for channel in 0..3 {
                    target[channel] = ((u32::from(source[channel]) * sa * 255
                        + u32::from(target[channel]) * da * (255 - sa)
                        + alpha / 2)
                        / alpha) as u8;
                }
                target[3] = ((alpha + 127) / 255) as u8;
                changed = true;
            }
        }
        if changed {
            self.terrain.revision += 1;
        }
    }

    fn update_ground_growth(&mut self, assets: &Assets) {
        let mut growth = std::mem::take(&mut self.ground_growth);
        for (x, y, frame) in &mut growth {
            *frame += 1;
            self.stamp_genesis(assets, &format!("ground_grow_{frame}"), *x, *y);
        }
        growth.retain(|(_, _, frame)| *frame < 14);
        self.ground_growth = growth;
    }

    fn update_blasts(&mut self, assets: &Assets) {
        let mut next = vec![];
        let mut hurt_player = false;
        let genesis = self.level.background.contains(&240);
        let mut genesis_stamps = vec![];
        for blast in &mut self.blasts {
            blast.age += 1;
            if genesis {
                if blast.age == 5 {
                    genesis_stamps.push((blast.x, blast.y));
                }
                if blast.age == if blast.kind == 1 { 13 } else { 15 } {
                    self.ground_growth.push((blast.x, blast.y, 0));
                }
            }
            if blast.age == 5 {
                self.terrain.blast(assets, blast.x, blast.y);
                self.sounds.push("explode");
                for b in &mut self.bombs {
                    if ((b.body.x - blast.x).powi(2) + (b.body.y - blast.y).powi(2)).sqrt() < 48.0
                        && b.kind != 3
                    {
                        b.age = 10000;
                    }
                }
                for e in &mut self.entities {
                    if !e.alive {
                        continue;
                    }
                    let ey = e.y
                        - if matches!(e.id, 260 | 267) {
                            if e.id == 267 { 63.0 } else { 72.0 }
                        } else if enemy(e.id) {
                            18.0
                        } else {
                            0.0
                        };
                    let range = if matches!(e.id, 260 | 267) {
                        85.0
                    } else {
                        57.0
                    };
                    if (e.x - blast.x).hypot(ey - blast.y) < range {
                        if e.id == 230 {
                            e.timer = 200;
                        }
                        if e.id == 274 && e.health == 1 {
                            e.health = 2;
                            e.animation_started = Some(self.frame);
                            if self.first_info_collected {
                                self.first_info_read = true;
                                self.first_info_collected = false;
                            }
                        }
                        if enemy(e.id) && e.hurt == 0 && e.id != 228 {
                            e.health -= 1;
                            e.hurt = if matches!(e.id, 260 | 267) { 120 } else { 1 };
                            if e.health <= 0 {
                                e.alive = false;
                                next.push(Blast {
                                    x: e.x,
                                    y: e.y - 10.0,
                                    kind: 100,
                                    age: 0,
                                });
                            }
                        }
                    }
                }
            }
            if (3..12).contains(&blast.age)
                && (self.player.x - blast.x).hypot(self.player.y - 23.0 - blast.y) < 40.0
            {
                hurt_player = true;
            }
        }
        if hurt_player {
            self.damage();
        }
        for (x, y) in genesis_stamps {
            self.stamp_genesis(assets, "transparent_hole", x, y);
        }
        self.blasts.retain(|b| b.age < 24);
        self.blasts.extend(next);
    }

    fn update_entities(&mut self, assets: &Assets) {
        self.beams.clear();
        let px = self.player.x;
        let py = self.player.y - 22.0;
        if !self.arena_active
            && self.entities.iter().any(|e| {
                e.alive
                    && matches!(e.id, 260 | 267)
                    && px > e.home_x - if e.id == 260 { 157.0 } else { 221.0 }
            })
        {
            self.arena_active = true;
            for door in self.entities.iter_mut().filter(|e| e.id == 261 && e.alive) {
                self.terrain
                    .rectangle(door.x as i32, door.y as i32, 32, 32, true);
                door.health = 4;
                door.animation_started = Some(self.frame);
            }
        }
        let mut hurt = false;
        let mut lethal = false;
        let mut spawns = vec![];
        let robots_alive = self
            .entities
            .iter()
            .filter(|e| enemy(e.id) && e.alive && e.id != 228)
            .count();
        for e in &mut self.entities {
            if !e.alive {
                continue;
            }
            e.hurt = e.hurt.saturating_sub(1);
            if e.id != 230 && (!matches!(e.id, 260 | 267) || self.arena_active) {
                e.timer += 1;
            }
            if matches!(e.id, 211..=222 | 238 | 239) {
                follow_path(e);
            }
            if e.id == 261
                && matches!(e.health, 2 | 4)
                && e.animation_started
                    .is_some_and(|start| self.frame.saturating_sub(start) >= 15)
            {
                e.health = if e.health == 2 { 3 } else { 1 };
            }
            if matches!(e.id, 249 | 250) && e.timer.is_multiple_of(90) {
                self.shots.push(Shot {
                    x: e.x + f64::from(e.dir) * 24.0,
                    y: e.y - 30.0,
                    vx: f64::from(e.dir) * 6.0,
                    vy: 0.0,
                    age: 0,
                    missile: false,
                });
            }
            match e.id {
                207 | 208 => step_basic_robot(e, &self.terrain),
                901 => {
                    if e.timer >= 24 {
                        e.y += 5.0;
                        if self.terrain.collision(e.x, e.y + 3.0)
                            || e.y >= self.terrain.height as f64
                        {
                            e.y = e.home_y;
                            e.timer = 0;
                        }
                    }
                }
                224..=227 | 249 | 250 | 253 | 254 | 900 => {
                    let speed = match e.id {
                        224 | 225 => {
                            if (px - e.x).abs() < 350.0 && (py - e.y).abs() < 60.0 {
                                8.0
                            } else {
                                1.0
                            }
                        }
                        253 | 254 | 900 => 2.0,
                        _ => 1.0,
                    };
                    if matches!(e.id, 226 | 227)
                        && (px - e.x).abs() < 320.0
                        && (py - e.y).abs() < 100.0
                        && e.timer.is_multiple_of(60)
                    {
                        let dx = (px - e.x).clamp(-220.0, 220.0) / 25.0;
                        let body = BasicBomb::new(
                            e.x,
                            e.y - 35.0,
                            dx,
                            -8.0,
                            Boundaries {
                                left: -7.0,
                                right: 7.0,
                                top: -8.0,
                                bottom: 8.0,
                            },
                            &self.terrain,
                        );
                        self.bombs.push(Bomb {
                            body,
                            kind: 1,
                            age: 0,
                            pulses: 0,
                            digging: false,
                            dig_dir: (0.0, 1.0),
                            digger_animation: crate::digger::DiggerAnimation::default(),
                        });
                    }
                    let nx = e.x + f64::from(e.dir) * speed;
                    if !self.terrain.body_free(nx, e.y, 12.0, 30.0)
                        || (!matches!(e.id, 253 | 254 | 900)
                            && !self
                                .terrain
                                .collision(nx + f64::from(e.dir) * 12.0, e.y + 8.0))
                    {
                        e.dir = -e.dir;
                    } else {
                        e.x = nx;
                    }
                    gravity_entity(e, &self.terrain);
                }
                237 => {
                    let phase = e.timer % 160;
                    if phase < 60 {
                        e.x += (px - e.x).clamp(-2.0, 2.0);
                        e.y += (e.home_y - 60.0 - e.y).clamp(-2.0, 2.0);
                    } else if phase < 90 {
                        if !self.terrain.collision(e.x, e.y + 12.0) {
                            e.y += 10.0;
                        }
                    } else {
                        e.y += (e.home_y - e.y).clamp(-2.0, 2.0);
                    }
                }
                238 => {
                    if (px - e.x).hypot(py - e.y) <= 80.0 && e.health == 1 {
                        e.health = 2;
                        e.timer = 0;
                    }
                    if e.health == 2 && e.timer >= 100 {
                        e.alive = false;
                        self.blasts.push(Blast {
                            x: e.x,
                            y: e.y,
                            kind: 100,
                            age: 0,
                        });
                    }
                }
                241 => {
                    let phase = e.timer % 200;
                    let dir = if phase < 100 { 1.0 } else { -1.0 };
                    if !self.terrain.collision(e.x, e.y + dir * 20.0) {
                        e.y += dir * 2.0;
                    }
                }
                242 => {
                    if e.timer.is_multiple_of(100) && robots_alive + spawns.len() < 24 {
                        let mut bot = e.clone();
                        bot.id = 900;
                        bot.y -= 3.0;
                        bot.dir = if (e.timer / 100).is_multiple_of(2) {
                            1
                        } else {
                            -1
                        };
                        bot.x += f64::from(bot.dir) * 30.0;
                        bot.timer = 0;
                        spawns.push(bot);
                    }
                }
                243 => {
                    e.y = e.home_y
                        - (f64::from(e.timer % 120) * std::f64::consts::PI / 120.0).sin() * 95.0;
                }
                247..=252 | 259 => {
                    if e.timer.is_multiple_of(if e.id == 259 { 70 } else { 90 }) {
                        for dir in if e.id == 259 {
                            vec![-1, 1]
                        } else {
                            vec![e.dir]
                        } {
                            self.shots.push(Shot {
                                x: e.x + f64::from(dir) * 24.0,
                                y: e.y
                                    - if e.id >= 251 && e.id <= 252 {
                                        52.0
                                    } else {
                                        30.0
                                    },
                                vx: f64::from(dir) * 6.0,
                                vy: 0.0,
                                age: 0,
                                missile: false,
                            });
                        }
                    }
                }
                266 => {
                    if (px - e.x).abs() < 32.0 && py > e.y {
                        e.vy = 6.0;
                    }
                    if e.vy != 0.0 {
                        self.terrain.cut(e.x, e.y + 16.0, 18.0);
                        e.y += e.vy;
                        if e.y > self.terrain.height as f64 {
                            e.alive = false;
                        }
                    }
                }
                260 => {
                    if !self.arena_active {
                        continue;
                    }
                    let phase = e.timer % 240;
                    e.dir = if px < e.x { -1 } else { 1 };
                    if phase == 100 {
                        e.vy = -20.0;
                        e.vx = f64::from(e.dir) * 5.0;
                    }
                    if phase > 100 {
                        e.x += e.vx;
                        gravity_entity(e, &self.terrain);
                    }
                    if e.x < 600.0 || e.x > 1150.0 {
                        e.vx = -e.vx;
                    }
                    if phase == 40 || phase == 60 || phase == 80 {
                        self.shots.push(Shot {
                            x: e.x,
                            y: e.y - 85.0,
                            vx: f64::from(e.dir) * 6.0,
                            vy: 0.0,
                            age: 0,
                            missile: false,
                        });
                    }
                }
                267 => {
                    if !self.arena_active {
                        continue;
                    }
                    let phase = e.timer % 375;
                    if (150..225).contains(&phase) {
                        let angle = f64::from(phase - 150) / 75.0 * std::f64::consts::PI;
                        self.beams.push((
                            e.x,
                            e.y - 149.0,
                            e.x + angle.cos() * 600.0,
                            e.y - 149.0 + angle.sin() * 600.0,
                        ));
                    }
                    if phase > 225 && e.timer.is_multiple_of(20) {
                        let angle = (py - e.y + 149.0).atan2(px - e.x);
                        self.shots.push(Shot {
                            x: e.x,
                            y: e.y - 149.0,
                            vx: angle.cos() * 4.0,
                            vy: angle.sin() * 4.0,
                            age: 0,
                            missile: true,
                        });
                    }
                }
                230 => {
                    if e.timer > 0 {
                        e.timer -= 1;
                    }
                    if let Some(path) = self.level.holograms.iter().find(|p| {
                        p.points[0].col == e.cell as i32 % self.level.cols as i32
                            && p.points[0].row == e.cell as i32 / self.level.cols as i32
                    }) {
                        for point in path.points.iter().skip(1) {
                            let x = point.col * 32;
                            let y = point.row * 32;
                            let on = e.timer > 0;
                            if e.timer == 199 || e.timer == 0 && self.frame == 1 || e.timer == 1 {
                                self.terrain.rectangle(x, y, 32, 32, on && e.timer != 1);
                            }
                        }
                    }
                }
                262 => {
                    if (px - e.x - 16.0).abs() < 28.0 && self.player.y == e.y && e.health == 1 {
                        e.health = 2;
                        e.animation_started = Some(self.frame);
                    }
                    if let Some(start) = e.animation_started {
                        let stage =
                            crate::environment::collapse_stage(self.frame.saturating_sub(start));
                        if e.health != i32::from(stage) + 2 {
                            self.terrain
                                .collapse_mask(assets, stage, e.x as i32, e.y as i32);
                            e.health = i32::from(stage) + 2;
                        }
                        if stage == 7 {
                            e.alive = false;
                        }
                    }
                }
                _ => {}
            }
            if enemy(e.id) && e.id != 228 && e.alive {
                let radius = if matches!(e.id, 260 | 267) {
                    65.0
                } else {
                    22.0
                };
                if (px - e.x).abs() < radius
                    && (py - e.y
                        + if matches!(e.id, 260 | 267) {
                            80.0
                        } else {
                            15.0
                        })
                    .abs()
                        < if matches!(e.id, 260 | 267) {
                            90.0
                        } else {
                            30.0
                        }
                {
                    hurt = true;
                }
            }
            if matches!(e.id,190..=193|255..=258)
                && (px - e.x - 16.0).abs() < 25.0
                && (py - e.y - 16.0).abs() < 30.0
            {
                hurt = true;
            }
            if matches!(e.id,201..=203|268..=271)
                && (px - e.x - 16.0).abs() < 25.0
                && (py - e.y - 16.0).abs() < 30.0
            {
                lethal = true;
            }
            if e.id == 998 {
                // Hologram art follows its linked switch's solid mask.
                e.health = if self.terrain.collision(e.x + 16.0, e.y + 3.0) {
                    2
                } else {
                    1
                };
            }
        }
        self.entities.extend(spawns);
        self.update_lasers(assets);
        for &(x1, y1, x2, y2) in &self.beams {
            if segment_distance(px, py, x1, y1, x2, y2) < 17.0 {
                hurt = true;
            }
        }
        if hurt {
            self.damage();
        }
        if lethal {
            self.player.health = 0;
        }
    }

    fn update_lasers(&mut self, assets: &Assets) {
        if !self
            .entities
            .iter()
            .any(|e| e.alive && (211..=222).contains(&e.id))
        {
            return;
        }
        let robots: Vec<_> = self
            .entities
            .iter()
            .filter(|e| e.alive && enemy(e.id))
            .map(|e| (e.x, e.y, robot_shapes(e, self.frame, assets)))
            .collect();
        let bombs: Vec<_> = self
            .bombs
            .iter()
            .map(|b| (b.body.x, b.body.y, bomb_shapes(b, assets)))
            .collect();
        for e in self
            .entities
            .iter()
            .filter(|e| e.alive && (211..=222).contains(&e.id))
        {
            let degrees = crate::presentation::laser_rotation(e.id, self.frame) as i32;
            let [x, y] = crate::laser::endpoint(
                [e.x, e.y],
                degrees,
                [self.terrain.width as f64, self.terrain.height as f64],
                |x, y| {
                    self.terrain.collision(x, y)
                        || robots.iter().chain(&bombs).any(|(bx, by, shapes)| {
                            shapes.iter().any(|s| opaque_at(assets, s, x - bx, y - by))
                        })
                },
            );
            self.beams.push((e.x, e.y, x, y));
        }
    }

    fn update_shots(&mut self) {
        let mut hurt = false;
        for s in &mut self.shots {
            s.age += 1;
            if s.missile {
                s.vx += (self.player.x - s.x).signum() * 0.06;
                s.vy += (self.player.y - 20.0 - s.y).signum() * 0.06;
                let length = s.vx.hypot(s.vy);
                if length > 5.0 {
                    s.vx = s.vx / length * 5.0;
                    s.vy = s.vy / length * 5.0;
                }
            }
            s.x += s.vx;
            s.y += s.vy;
            if (s.x - self.player.x).hypot(s.y - self.player.y + 22.0) < 20.0 {
                hurt = true;
                s.age = 1000;
            }
            if self.terrain.collision(s.x, s.y) {
                s.age = 1000;
            }
        }
        self.shots.retain(|s| s.age < 360);
        if hurt {
            self.damage();
        }
    }

    fn pickups(&mut self, assets: &Assets) {
        let boss_alive = self
            .entities
            .iter()
            .any(|e| e.alive && matches!(e.id, 260 | 267));
        for e in &mut self.entities {
            if !e.alive || centered(e.id) {
                continue;
            }
            let y = if matches!(e.id, 244..=246 | 273) {
                e.y - 16.0
            } else {
                e.y + 16.0
            };
            let near = (self.player.x - e.x - 16.0).abs() <= 30.0
                && (self.player.y - 20.0 - y).abs() <= 40.0;
            if e.id == 274 && !near && self.first_info_collected {
                if e.health > 1 {
                    self.first_info_read = true;
                }
                self.first_info_collected = false;
            }
            if !near {
                continue;
            }
            match e.id {
                209 => {
                    self.player.health = (self.player.health + 1).min(4);
                    e.alive = false;
                    self.sounds.push("collect");
                }
                210 => {
                    self.cells.insert(e.cell);
                    e.alive = false;
                    self.sounds.push("collect");
                }
                223 if self.player.grounded && !boss_alive => {
                    self.status = Status::Complete;
                    self.completion = Some(Completion {
                        age: 0,
                        frames: self.transport_frames,
                        pad_cell: e.cell,
                        popup_age: 0,
                    });
                    self.player.vx = 0.0;
                    self.player.vy = 0.0;
                    self.sounds.push("complete");
                }
                272 if self.player.grounded => {
                    self.status = Status::Secret;
                    self.completion = Some(Completion {
                        age: 0,
                        frames: self.transport_frames,
                        pad_cell: e.cell,
                        popup_age: 0,
                    });
                    self.player.vx = 0.0;
                    self.player.vy = 0.0;
                    self.sounds.push("complete");
                }
                244..=246 | 273 => {
                    let name = match e.id {
                        244 => "collect_platform",
                        245 => "collect_digger",
                        246 => "collect_walker",
                        _ => "collect_basic",
                    };
                    if e.animation_started.is_none_or(|start| {
                        self.frame.saturating_sub(start) >= assets.frame_count(name, "collect")
                    }) {
                        self.player.bomb_type = if e.id == 273 { 1 } else { (e.id - 242) as u8 };
                        self.player.ammo = 5;
                        e.timer = 0;
                        e.animation_started = Some(self.frame);
                        self.sounds.push("collect");
                    }
                }
                229 | 274 => {
                    if e.id == 274 {
                        self.first_info_collected = true;
                    }
                    if let Some(text) = self.level.texts.iter().find(|t| {
                        t.row as usize == e.cell / self.level.cols
                            && t.col as usize == e.cell % self.level.cols
                    }) {
                        let message = crate::presentation::decode_info_text(&text.text)
                            .replace("<br>", "\n")
                            .replace("%newline%", "\n")
                            .to_uppercase();
                        if self.message != message || self.message_time == 0 {
                            self.message_age = 0;
                        }

                        self.message = message;
                        self.message_time = 90;
                    }
                }
                _ => {}
            }
        }
    }

    fn update_first_doors(&mut self, assets: &Assets) {
        if !self.first_info_read {
            return;
        }
        let duration = assets.frame_count("first_door", "open");
        for gate in self
            .entities
            .iter_mut()
            .filter(|e| e.id == 275 && e.health == 2)
        {
            if gate
                .animation_started
                .is_some_and(|start| self.frame.saturating_sub(start) >= duration)
            {
                gate.health = 3;
            }
        }
        if self.entities.iter().any(|e| {
            e.id == 275
                && e.health >= 2
                && e.animation_started
                    .is_some_and(|start| self.frame.saturating_sub(start) < 11)
        }) {
            return;
        }
        if let Some(gate) = self
            .entities
            .iter_mut()
            .rev()
            .find(|e| e.alive && e.id == 275 && e.health == 1)
        {
            gate.health = 2;
            gate.animation_started = Some(self.frame);
            self.terrain
                .rectangle(gate.x as i32, gate.y as i32, 32, 32, false);
        }
    }

    fn resolve_boss_defeat(&mut self) {
        if self
            .entities
            .iter()
            .any(|e| matches!(e.id, 260 | 267) && e.alive)
        {
            return;
        }
        for door in self
            .entities
            .iter_mut()
            .filter(|e| e.id == 261 && e.alive && matches!(e.health, 1 | 4))
        {
            self.terrain
                .rectangle(door.x as i32, door.y as i32, 32, 32, false);
            door.health = 2;
            door.animation_started = Some(self.frame);
        }
    }

    pub fn completion_ready(&self) -> bool {
        self.completion
            .as_ref()
            .is_none_or(|c| c.age + 1 >= c.frames)
    }

    pub fn checksum(&self) -> u64 {
        let mut h = 0xcbf29ce484222325_u64;
        for byte in self
            .player
            .x
            .to_bits()
            .to_le_bytes()
            .into_iter()
            .chain(self.player.y.to_bits().to_le_bytes())
            .chain(self.frame.to_le_bytes())
            .chain(self.terrain.ground.iter().step_by(101).copied())
        {
            h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        h
    }

    pub fn next_map(&self) -> Option<(usize, bool)> {
        match self.status {
            Status::Secret if !self.secret && SECRET_LEVELS.contains(&self.number) => {
                Some((self.number, true))
            }
            Status::Complete if self.number < 20 => Some((self.number + 1, false)),
            _ => None,
        }
    }
}

pub fn init_basic_robot(e: &mut Entity, t: &Terrain) {
    e.vx = f64::from(e.dir);
    e.vy = 0.0;
    e.falling = false;
    adjust_floor(t, e.x, &mut e.y, e.vy, 16);
}

pub fn step_basic_robot(e: &mut Entity, t: &Terrain) {
    if e.falling {
        e.vy = (e.vy + 1.0).min(6.0);
        e.y += check_floor(t, e.x, e.y, e.vy);
        if on_ground(t, e.x, e.y) {
            e.falling = false;
        }
        return;
    }
    if !on_ground(t, e.x, e.y) {
        e.vy = 0.0;
        e.falling = true;
        return;
    }
    let v = e.vx;
    let direction = v.signum();
    let boundary = direction * 15.0;
    let blocked = |dx| {
        [-10.0, -15.0]
            .iter()
            .any(|dy| t.collision(e.x + boundary + dx, e.y + dy))
    };
    let edge = |dx| !(1..=32).any(|dy| t.collision(e.x + boundary + dx, e.y + f64::from(dy)));
    let dx = if blocked(v) {
        if !blocked(v - direction) {
            e.dir = -e.dir;
            e.vx = -e.vx;
            v - direction
        } else {
            0.0
        }
    } else if !edge(v) {
        v
    } else if !edge(v - direction) {
        e.dir = -e.dir;
        e.vx = -e.vx;
        v - direction
    } else {
        0.0
    };
    e.x += dx;
    adjust_floor(t, e.x, &mut e.y, e.vy, 16);
}

fn robot_shapes(
    entity: &Entity,
    frame: u32,
    assets: &Assets,
) -> Vec<crate::assets::SpriteGeometry> {
    if entity.id == 241
        && let Some(shape) = assets.sprite_geometry(
            "spider_visual",
            "default",
            crate::presentation::spider_visual_frame(entity.timer),
            false,
        )
    {
        return vec![shape];
    }
    let name = match entity.id {
        207 | 208 => "basic_robot",
        224 | 225 => "wheelie_robot",
        226 | 227 => "bomber_robot",
        237 => "stinger_robot",
        238 => "mine",
        239 => "flyer_robot",
        241 => "spider",
        242 => "hive",
        243 => "fish",
        247 | 248 => "cannon",
        249 | 250 => "moving_cannon",
        251 | 252 => "tall_cannon",
        253 | 254 => "wheel_robot",
        259 => "shooter_robot",
        260 => "boss1",
        266 => "digger_robot",
        267 => "boss2",
        900 => "bot",
        901 => "drip",
        _ => return vec![],
    };
    let state = match entity.id {
        238 if entity.health > 1 => "active",
        247 | 248 | 251 | 252 => "left",
        249 | 250 => "walk_left",
        260 if entity.health > 6 => "stage_1",
        260 if entity.health > 3 => "stage_2",
        260 => "stage_3",
        267 => match entity.timer % 375 {
            150..=224 => "laser",
            225..=374 => "fire",
            75..=149 => "pulse",
            _ => "wait",
        },
        _ => "walk_right",
    };
    assets
        .sprite_geometry(
            name,
            state,
            if entity.id == 266 {
                entity.timer.saturating_sub(1)
            } else {
                frame
            },
            if matches!(entity.id, 247..=252) {
                entity.dir > 0
            } else {
                entity.dir < 0 && matches!(entity.id, 207 | 208 | 224..=227 | 253 | 254 | 900)
            },
        )
        .into_iter()
        .collect()
}

fn bomb_shapes(bomb: &Bomb, assets: &Assets) -> Vec<crate::assets::SpriteGeometry> {
    if bomb.digging {
        return vec![];
    }
    let layers = if let Some((state, blink, fuse)) = bomb.digger_layers() {
        vec![
            ("digger_shell", state, blink, false),
            ("digger_fuse", "", fuse, false),
        ]
    } else {
        vec![(
            match bomb.kind {
                2 => "platform_bomb",
                4 => "walker_bomb",
                _ => "basic_bomb",
            },
            if bomb.kind == 4 { "left" } else { "default" },
            bomb.age,
            bomb.kind == 4 && bomb.body.direction == Some(Direction::Right),
        )]
    };
    layers
        .into_iter()
        .filter_map(|(name, state, frame, flip)| assets.sprite_geometry(name, state, frame, flip))
        .collect()
}

fn opaque_at(assets: &Assets, shape: &crate::assets::SpriteGeometry, x: f64, y: f64) -> bool {
    let [left, top, width, height] = shape.bounds.map(f64::from);
    if x < left || x >= left + width || y < top || y >= top + height {
        return false;
    }
    let mut px = ((x - left) * f64::from(shape.source[2]) / width).floor() as usize;
    let mut py = ((y - top) * f64::from(shape.source[3]) / height).floor() as usize;
    if shape.flip_x {
        px = shape.source[2] as usize - 1 - px;
    }
    if shape.flip_y {
        py = shape.source[3] as usize - 1 - py;
    }
    assets.pixel(shape.source, px, py)[3] != 0
}

pub fn scroll_position(width: usize, height: usize, x: f64, y: f64) -> [f64; 2] {
    [
        (275.0 - x).max(550.0 - width as f64).min(0.0),
        (200.0 - y).max(400.0 - height as f64).min(0.0),
    ]
}

pub fn parallax_position(name: &str, scroll: [f64; 2]) -> [f64; 2] {
    match name {
        "pipes" => [scroll[0] * 0.2, scroll[1] * 0.1],
        "big_pipes" => [scroll[0] * 0.5, scroll[1] * 0.5],
        _ => scroll,
    }
}

pub fn background_tile_position(row: usize, col: usize, id: i32) -> [f32; 2] {
    let (dx, dy) = match id {
        204 => (-9.0, -31.0),
        205 => (0.0, -32.0),
        206 => (0.0, -31.0),
        _ => (0.0, 0.0),
    };
    [col as f32 * 32.0 + dx, row as f32 * 32.0 + dy]
}

pub fn background_tile_size(id: i32, image_size: [f32; 2]) -> [f32; 2] {
    if matches!(id, 204..=206) {
        image_size
    } else {
        [32.0, 32.0]
    }
}

fn gravity_entity(e: &mut Entity, t: &Terrain) {
    if e.vy >= 0.0 && t.collision(e.x, e.y + 1.0) {
        e.vy = 0.0;
        return;
    }
    e.vy = (e.vy + 1.0).min(12.0);
    let sign = e.vy.signum();
    for _ in 0..e.vy.abs().ceil() as i32 {
        if sign > 0.0 && t.collision(e.x, e.y + 1.0) {
            e.vy = 0.0;
            e.vx = 0.0;
            break;
        }
        e.y += sign;
    }
}

fn follow_path(e: &mut Entity) {
    if e.path.len() < 2 {
        return;
    }
    let (x, y) = e.path[e.target];
    e.x += (x - e.x).clamp(-1.0, 1.0);
    e.y += (y - e.y).clamp(-1.0, 1.0);
    if (e.x - x).abs() < 0.1 && (e.y - y).abs() < 0.1 {
        let next = e.target as i32 + e.path_dir;
        if next < 0 || next >= e.path.len() as i32 {
            if e.path.first() == e.path.last() {
                e.target = 1;
            } else {
                e.path_dir = -e.path_dir;
                e.target = (e.target as i32 + e.path_dir) as usize;
            }
        } else {
            e.target = next as usize;
        }
    }
}

pub fn segment_distance(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let ratio = ((px - x1) * dx + (py - y1) * dy) / (dx * dx + dy * dy).max(0.001);
    (px - x1 - dx * ratio.clamp(0.0, 1.0)).hypot(py - y1 - dy * ratio.clamp(0.0, 1.0))
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub unlocked: usize,
    pub completed: BTreeSet<String>,
    pub cells: BTreeSet<String>,
    pub secrets: BTreeSet<usize>,
    pub muted: bool,
}

impl Save {
    pub fn path() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Toxic2Native")
            .join("save.json")
    }
    pub fn load() -> Self {
        std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn write(&self) -> Result<(), String> {
        let path = Self::path();
        std::fs::create_dir_all(path.parent().ok_or("Missing save directory")?)
            .map_err(|e| e.to_string())?;
        let temp = path.with_extension("new");
        std::fs::write(
            &temp,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temp, path).map_err(|e| e.to_string())
    }
    pub fn record(&mut self, g: &Game) {
        let key = format!("{}{}", if g.secret { "secret" } else { "level" }, g.number);
        for cell in &g.cells {
            self.cells.insert(format!("{key}:{cell}"));
        }
        if matches!(g.status, Status::Complete | Status::Secret) {
            self.completed.insert(key);
            if !g.secret || g.status == Status::Complete {
                self.unlocked = self.unlocked.max(g.number.min(19));
            }
            if g.secret || g.status == Status::Secret {
                self.secrets.insert(g.number);
            }
        }
    }
}

pub fn self_test(assets: &Assets) -> Result<(), String> {
    progression_self_test(assets)?;
    let mut checksum = 0_u64;
    for (number, secret) in (1..=20)
        .map(|n| (n, false))
        .chain(SECRET_LEVELS.into_iter().map(|n| (n, true)))
    {
        let mut first = Game::load(assets, number, secret)?;
        let mut second = Game::load(assets, number, secret)?;
        for frame in 0..180 {
            let input = Input {
                horizontal: if frame % 100 < 70 { 1 } else { -1 },
                jump: frame % 45 == 0,
                duck: frame % 101 > 90,
                bomb: frame % 35 == 0,
            };
            first.step(input, assets);
            second.step(input, assets);
            if first.checksum() != second.checksum() {
                return Err(format!(
                    "Nondeterministic map {number} secret={secret}, frame {frame}"
                ));
            }
        }
        if !first.player.x.is_finite() || !first.player.y.is_finite() {
            return Err("Nonfinite player position".into());
        }
        checksum = checksum.rotate_left(3) ^ first.checksum();
    }
    println!(
        "TOXIC2 SELF-TEST PASS: 30 original maps, 10800 deterministic simulation steps, checksum {checksum:016x}"
    );
    Ok(())
}

/// Exercise objective hooks on every original map; this is not a full route solver.
pub fn progression_self_test(assets: &Assets) -> Result<(), String> {
    let mut exits = 0;
    let mut entrances = 0;
    let mut stations = 0;
    for (number, secret) in (1..=20)
        .map(|n| (n, false))
        .chain(SECRET_LEVELS.into_iter().map(|n| (n, true)))
    {
        let label = format!("{} {number}", if secret { "secret" } else { "main" });
        let mut g = Game::load(assets, number, secret)?;
        let exit = g
            .entities
            .iter()
            .find(|e| e.id == 223)
            .cloned()
            .ok_or_else(|| format!("{label}: missing exit"))?;
        for station in g
            .entities
            .iter()
            .filter(|e| matches!(e.id, 244..=246 | 273))
            .cloned()
            .collect::<Vec<_>>()
        {
            let expected = if station.id == 273 {
                1
            } else {
                (station.id - 242) as u8
            };
            g.player.x = station.x + 16.0;
            g.player.y = station.y;
            g.player.vx = 0.0;
            g.player.vy = 0.0;
            g.player.grounded = true;
            g.player.bomb_type = 1;
            g.player.ammo = 1;
            g.entities
                .iter_mut()
                .find(|e| e.cell == station.cell && e.id == station.id)
                .unwrap()
                .timer = 31;
            g.pickups(assets);
            if g.player.bomb_type != expected || g.player.ammo != 5 {
                return Err(format!(
                    "{label}: station {} cannot refill type {expected}",
                    station.cell
                ));
            }
            g.throw_bomb(false);
            if g.bombs.last().map(|b| b.kind) != Some(expected) {
                return Err(format!("{label}: station bomb cannot be deployed"));
            }
            g.bombs.clear();
            stations += 1;
        }
        if !secret {
            for entrance in g
                .entities
                .iter()
                .filter(|e| e.id == 272)
                .cloned()
                .collect::<Vec<_>>()
            {
                if !SECRET_LEVELS.contains(&number) {
                    return Err(format!("{label}: missing secret destination"));
                }
                g.player.x = entrance.x + 16.0;
                g.player.y = entrance.y + 26.0;
                g.player.grounded = true;
                g.pickups(assets);
                if g.status != Status::Secret || g.next_map() != Some((number, true)) {
                    return Err(format!("{label}: secret entrance does not transition"));
                }
                let mut save = Save::default();
                save.record(&g);
                if !save.secrets.contains(&number) {
                    return Err(format!("{label}: secret discovery not retained"));
                }
                entrances += 1;
                g.status = Status::Playing;
            }
        }
        g.player.x = exit.x + 16.0;
        g.player.y = exit.y + 26.0;
        g.player.grounded = true;
        g.pickups(assets);
        if g.entities
            .iter()
            .any(|e| e.alive && matches!(e.id, 260 | 267))
        {
            if g.status != Status::Playing {
                return Err(format!("{label}: exit bypasses live boss"));
            }
        } else {
            if g.status != Status::Complete {
                return Err(format!("{label}: grounded exit cannot complete"));
            }
            let expected = if number < 20 {
                Some((number + 1, false))
            } else {
                None
            };
            if g.next_map() != expected {
                return Err(format!("{label}: incorrect return map"));
            }
            let mut save = Save::default();
            save.record(&g);
            if save.unlocked != number.min(19) || secret && !save.secrets.contains(&number) {
                return Err(format!("{label}: return progression not saved"));
            }
        }
        exits += 1;
    }
    for number in [10, 20] {
        let mut g = Game::load(assets, number, false)?;
        for door in g.entities.iter().filter(|e| e.id == 261) {
            if g.terrain.collision(door.x + 16.0, door.y + 16.0) {
                return Err(format!("main {number}: arena entrance initially sealed"));
            }
        }
        let boss = g
            .entities
            .iter()
            .find(|e| matches!(e.id, 260 | 267))
            .unwrap()
            .clone();
        g.player.x = boss.x - 100.0;
        g.player.y = 640.0;
        g.player.invulnerable = u32::MAX;
        g.step(Input::default(), assets);
        if !g.arena_active {
            return Err(format!("main {number}: boss trigger cannot activate"));
        }
        for door in g.entities.iter().filter(|e| e.id == 261) {
            if !g.terrain.collision(door.x + 16.0, door.y + 16.0) {
                return Err(format!("main {number}: arena does not seal after entry"));
            }
        }
        for hit in 0..boss.health {
            let target = g.entities.iter().find(|e| e.id == boss.id).unwrap();
            g.blasts.push(Blast {
                x: target.x,
                y: target.y - if boss.id == 267 { 63.0 } else { 72.0 },
                kind: 1,
                age: 4,
            });
            g.step(Input::default(), assets);
            let remaining = g.entities.iter().find(|e| e.id == boss.id).unwrap().health;
            if remaining != boss.health - hit - 1 {
                return Err(format!("main {number}: boss cannot take hit {}", hit + 1));
            }
            for _ in 0..121 {
                g.step(Input::default(), assets);
            }
        }
        if g.entities.iter().any(|e| e.id == boss.id && e.alive) {
            return Err(format!("main {number}: boss cannot die"));
        }
        for door in g.entities.iter().filter(|e| e.id == 261) {
            if g.terrain.collision(door.x + 16.0, door.y + 16.0) {
                return Err(format!(
                    "main {number}: exit remains sealed after boss death"
                ));
            }
        }
        let exit = g.entities.iter().find(|e| e.id == 223).unwrap();
        g.player.x = exit.x + 16.0;
        g.player.y = exit.y + 26.0;
        g.player.grounded = true;
        g.pickups(assets);
        if g.status != Status::Complete {
            return Err(format!(
                "main {number}: boss death does not enable completion"
            ));
        }
    }
    if entrances != 10 {
        return Err(format!("Expected 10 secret entrances, found {entrances}"));
    }
    println!(
        "TOXIC2 OBJECTIVE AUDIT PASS: {exits} exits, {entrances} secret entrances/returns, {stations} bomb stations, 2 boss door/death lifecycles"
    );
    Ok(())
}
