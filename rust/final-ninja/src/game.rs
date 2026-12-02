//! Deterministic native gameplay. Positions and velocities use the original 25 Hz clock.
use crate::{
    geometry::{Point, Rect},
    level::Level,
    presentation::{Bonuses, StealthAppearance, Tutorial, WallSlide, player_registration},
};
use std::sync::OnceLock;

pub const TICK_SECONDS: f64 = 1.0 / 25.0;
const EPS: f64 = 0.02;
const BLADE_JUMP: [f64; 31] = [
    -21.0, -21.0, -21.0, -21.0, -21.0, -21.0, -21.0, -21.0, -21.0, -51.0, -81.0, -121.0, -154.0,
    -169.0, -170.0, -170.0, -170.0, -170.0, -170.0, -170.0, -118.0, -58.0, -21.0, -21.0, -21.0,
    -21.0, -21.0, -21.0, -21.0, -21.0, -21.0,
];

pub fn point(x: f64, y: f64) -> Point {
    Point { x, y }
}
fn add(a: Point, b: Point) -> Point {
    point(a.x + b.x, a.y + b.y)
}
fn sub(a: Point, b: Point) -> Point {
    point(a.x - b.x, a.y - b.y)
}
fn scale(a: Point, s: f64) -> Point {
    point(a.x * s, a.y * s)
}
pub fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}
pub fn flying_shield_step(alpha: f64, firing: bool) -> f64 {
    let change = if firing {
        if alpha > 0.0 { -0.16 } else { 0.0 }
    } else if alpha < 0.6 {
        0.08
    } else if alpha > 0.6 {
        -0.08
    } else {
        0.0
    };
    (alpha + change).clamp(0.0, 1.0)
}
fn unit(a: Point) -> Point {
    scale(a, 1.0 / a.x.hypot(a.y).max(0.001))
}
fn overlaps(a: Point, aw: f64, ah: f64, b: Point, bw: f64, bh: f64) -> bool {
    (a.x - b.x).abs() < (aw + bw) * 0.5 && (a.y - b.y).abs() < (ah + bh) * 0.5
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub horizontal: i32,
    pub jump: bool,
    pub down: bool,
    pub mouse: bool,
    pub aim: Point,
}

#[derive(Clone, Debug)]
pub struct CollisionMap {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<i32>,
    pub alert: bool,
}

pub fn solid_tile(id: i32, alert: bool) -> bool {
    matches!(id, 2..=117 | 321..=330 | 336..=345 | 361..=364 | 387..=389)
        || (alert && matches!(id, 354 | 355))
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub point: Point,
    pub column: i32,
    pub row: i32,
    pub tile: i32,
}

impl CollisionMap {
    pub fn tile(&self, x: i32, y: i32) -> i32 {
        if x < 0 || x >= self.width as i32 || y < 0 {
            return 2;
        }
        if y >= self.height as i32 {
            return 0;
        }
        self.tiles[y as usize * self.width + x as usize]
    }
    pub fn solid(&self, x: f64, y: f64) -> bool {
        solid_tile(
            self.tile((x / 64.0).floor() as i32, (y / 64.0).floor() as i32),
            self.alert,
        )
    }
    pub fn ray(&self, from: Point, to: Point) -> Option<Hit> {
        let delta = sub(to, from);
        let steps = distance(from, to).ceil().max(1.0) as usize;
        let mut last = from;
        for i in 1..=steps {
            let p = add(from, scale(delta, i as f64 / steps as f64));
            if self.solid(p.x, p.y) {
                let column = (p.x / 64.0).floor() as i32;
                let row = (p.y / 64.0).floor() as i32;
                return Some(Hit {
                    point: last,
                    column,
                    row,
                    tile: self.tile(column, row),
                });
            }
            last = p;
        }
        None
    }
    pub fn clear(&self, a: Point, b: Point) -> bool {
        self.ray(a, b).is_none()
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Contacts {
    ground: bool,
    wall: i32,
}

fn move_body(map: &CollisionMap, pos: &mut Point, delta: Point, w: f64, h: f64) -> Contacts {
    let mut contact = Contacts::default();
    let steps = (delta.x.abs().max(delta.y.abs()) / 8.0).ceil().max(1.0) as usize;
    for _ in 0..steps {
        let dx = delta.x / steps as f64;
        let dy = delta.y / steps as f64;
        let nx = pos.x + dx;
        let edge = nx + dx.signum() * (w * 0.5 - EPS);
        let top = ((pos.y - h * 0.5 + EPS) / 64.0).floor() as i32;
        let bottom = ((pos.y + h * 0.5 - EPS) / 64.0).floor() as i32;
        let column = (edge / 64.0).floor() as i32;
        if dx != 0.0 && (top..=bottom).any(|row| solid_tile(map.tile(column, row), map.alert)) {
            pos.x = if dx > 0.0 {
                column as f64 * 64.0 - w * 0.5
            } else {
                (column + 1) as f64 * 64.0 + w * 0.5
            };
            contact.wall = dx.signum() as i32;
        } else {
            pos.x = nx;
        }
        let ny = pos.y + dy;
        let edge = ny + dy.signum() * (h * 0.5 - EPS);
        let left = ((pos.x - w * 0.5 + EPS) / 64.0).floor() as i32;
        let right = ((pos.x + w * 0.5 - EPS) / 64.0).floor() as i32;
        let row = (edge / 64.0).floor() as i32;
        if dy != 0.0 && (left..=right).any(|col| solid_tile(map.tile(col, row), map.alert)) {
            pos.y = if dy > 0.0 {
                row as f64 * 64.0 - h * 0.5
            } else {
                (row + 1) as f64 * 64.0 + h * 0.5
            };
            contact.ground |= dy > 0.0;
        } else {
            pos.y = ny;
        }
    }
    contact.ground |= map.solid(pos.x - w * 0.5 + 2.0, pos.y + h * 0.5 + 0.5)
        || map.solid(pos.x + w * 0.5 - 2.0, pos.y + h * 0.5 + 0.5);
    contact
}

#[derive(Debug)]
pub struct Player {
    pub pos: Point,
    pub previous: Point,
    pub health: i32,
    pub max_health: i32,
    pub grounded: bool,
    pub facing: i32,
    pub running: bool,
    pub cloaked: bool,
    pub stealth: StealthAppearance,
    pub immunity: u32,
    pub wall: i32,
    pub wall_slide: WallSlide,
    pub wall_sliding: bool,
    wall_slide_ticks: u32,
    pub rope: Option<Rope>,
    jump_strength: f64,
    forced_jump: u32,
    was_jump: bool,
    was_mouse: bool,
    charge: Option<(u32, Point)>,
}

#[derive(Debug)]
pub struct Rope {
    /// First node is the fixed hook, subsequent nodes wrap solid tile corners.
    pub nodes: Vec<Point>,
    pub length: f64,
    pub speed: f64,
}

impl Rope {
    pub fn swing_input(&self, pos: Point, previous: &mut Point, horizontal: i32, obstructed: bool) {
        let Some(&pivot) = self.nodes.last() else {
            return;
        };
        if obstructed
            || pos.y <= pivot.y
            || (horizontal > 0 && pos.x > pivot.x)
            || (horizontal < 0 && pos.x < pivot.x)
            || horizontal == 0
        {
            return;
        }
        let delta = sub(pos, pivot);
        let length = distance(pos, pivot);
        if length == 0.0 {
            return;
        }
        let kick = horizontal.signum() as f64 * 1.5;
        previous.x -= delta.y / length * kick;
        previous.y += delta.x / length * kick;
    }

    /// Player.as::checkKeys, SWINGING controls. Returns the wall-top jump transition.
    pub fn control(
        &mut self,
        pos: Point,
        input: Input,
        ceiling: bool,
        grounded: bool,
        wall: i32,
    ) -> bool {
        let Some(&pivot) = self.nodes.last() else {
            return false;
        };
        let end_length = distance(pivot, pos);
        if input.jump && !ceiling && end_length > 42.0 {
            self.length -= self.speed;
            if self.speed < 10.0 && self.length > 100.0 {
                self.speed += (10.0 - self.speed) * 0.1;
            } else if self.speed > 3.0 {
                self.speed += (3.0 - self.speed) * 0.1;
            }
        } else if input.down
            && pos.y > pivot.y
            && self.length < 800.0
            && !grounded
            && !((pos.x > pivot.x && wall == 1) || (pos.x < pivot.x && wall == -1))
        {
            self.length += self.speed;
            if self.speed < 10.0 && self.length < 700.0 {
                self.speed += (10.0 - self.speed) * 0.1;
            } else if self.speed > 3.0 {
                self.speed += (3.0 - self.speed) * 0.1;
            }
        } else if input.jump && !ceiling && wall != 0 && end_length <= 42.0 {
            return true;
        } else {
            self.speed = 3.0;
        }
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    Star,
    Hook,
    Bullet,
}
#[derive(Clone, Debug)]
pub struct Shot {
    pub pos: Point,
    pub velocity: Point,
    pub kind: ShotKind,
    pub life: u32,
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub sprite: &'static str,
    pub pos: Point,
    pub tick: u32,
    pub duration: u32,
}

#[derive(Clone, Debug)]
pub struct Actor {
    pub id: i32,
    pub pos: Point,
    pub origin: Point,
    pub health: i32,
    pub facing: i32,
    pub direction: i32,
    pub timer: u32,
    pub mode: u32,
    pub velocity_y: f64,
    pub aim: Point,
    pub sight: Point,
    pub spawned: bool,
    pub death_frame: u32,
    pub state_ticks: u32,
    pub sword_angle: f64,
    pub firing: bool,
    pub firing_count: u32,
    pub gun_frame: Option<u32>,
    pub shield_alpha: f64,
    pub sensor_strength: f64,
    pub sensor: Option<(Point, Point)>,
    resume_mode: u32,
}

impl Actor {
    fn new(id: i32, tile: Point) -> Self {
        let ground = matches!(id, 377..=380);
        let boss = matches!(id, 381 | 382);
        let pos = add(
            tile,
            if boss {
                point(33.0, 20.0)
            } else if ground {
                point(32.0, 43.0)
            } else {
                point(32.0, 32.0)
            },
        );
        Self {
            id,
            pos,
            origin: pos,
            health: match id {
                377 | 378 => 2,
                379 | 380 | 365..=368 => 3,
                381 | 382 => 30,
                _ => 1,
            },
            facing: if matches!(id, 377 | 379) { -1 } else { 1 },
            direction: match id {
                335 | 365 => 1,
                360 | 366 => 0,
                369 | 367 => 3,
                370 | 368 => 2,
                _ => 0,
            },
            timer: 0,
            mode: 0,
            velocity_y: 0.0,
            aim: if boss {
                point(0.0, -1.0)
            } else if matches!(id, 365..=368) {
                cardinal(match id {
                    365 => 1,
                    366 => 0,
                    367 => 3,
                    _ => 2,
                })
            } else {
                point(1.0, 0.0)
            },
            sight: pos,
            spawned: false,
            death_frame: 0,
            state_ticks: 0,
            sword_angle: 0.0,
            firing: false,
            firing_count: 0,
            gun_frame: None,
            shield_alpha: 1.0,
            sensor_strength: 0.0,
            sensor: None,
            resume_mode: 0,
        }
    }
    pub fn size(&self) -> (f64, f64) {
        match self.id {
            381 | 382 => (75.0, 98.0),
            377..=380 => (26.0, 42.0),
            371 => (46.0, 46.0),
            365..=368 => (32.0, 50.0),
            _ => (40.0, 40.0),
        }
    }
    pub fn center(&self) -> Point {
        if matches!(self.id, 381 | 382) {
            add(self.pos, point(0.0, -32.0))
        } else if matches!(self.id, 365..=368) {
            add(self.pos, point(0.0, 9.0))
        } else if matches!(self.id, 379 | 380) && self.mode == 3 {
            add(
                self.pos,
                point(0.0, BLADE_JUMP[(self.state_ticks as usize).min(30)] + 21.0),
            )
        } else {
            self.pos
        }
    }
    pub fn alive(&self) -> bool {
        self.health > 0
    }
    fn change_mode(&mut self, mode: u32) {
        self.mode = mode;
        self.state_ticks = 0;
    }
}

#[derive(Clone, Debug)]
pub struct Pickup {
    pub id: i32,
    pub pos: Point,
    pub active: bool,
}
#[derive(Clone, Debug)]
pub struct Device {
    pub id: i32,
    pub pos: Point,
    pub beam: Option<(Point, Point)>,
    pub laser: LaserCycle,
    pub scanner: Option<ScannerCycle>,
    pub spotlight: Option<SpotlightCycle>,
}

#[derive(Clone, Debug)]
pub struct SpotlightCycle {
    pub alpha: f64,
    pub beam_alpha: f64,
    track: usize,
}

impl SpotlightCycle {
    pub fn new(id: i32) -> Option<Self> {
        (372..=374).contains(&id).then(|| Self {
            alpha: 1.0,
            beam_alpha: 0.0,
            track: (id - 372) as usize,
        })
    }

    pub fn center(&self, origin: Point, frame: u32) -> Point {
        static TRACKS: OnceLock<[Vec<[f64; 2]>; 3]> = OnceLock::new();
        let tracks = TRACKS.get_or_init(|| {
            serde_json::from_str(include_str!("../../assets/finalninja/spotlights.json"))
                .expect("Original exported spotlight timelines must be valid")
        });
        let track = &tracks[self.track];
        let [x, y] = track[frame as usize % track.len()];
        add(origin, point(32.0 + x, 32.0 + y))
    }

    pub fn detects(&self, origin: Point, frame: u32, player: Point, cloaked: bool) -> bool {
        !cloaked
            && self.alpha >= 1.0
            && Rect {
                x: player.x - 12.0,
                y: player.y - 21.0,
                width: 24.0,
                height: 42.0,
            }
            .intersects_circle(self.center(origin, frame), 30.0)
    }

    pub fn step(&mut self, alert: bool) {
        let amount = if alert { -0.2 } else { 0.2 };
        self.alpha = (self.alpha + amount).clamp(0.0, 1.0);
        self.beam_alpha = (self.beam_alpha + amount).clamp(0.0, 1.0);
    }
}

#[derive(Clone, Debug)]
pub struct ScannerCycle {
    pub angle: i32,
    pub strength: f64,
    pub turning: bool,
    base: i32,
    min_angle: i32,
    max_angle: i32,
    turn_step: i32,
}

impl ScannerCycle {
    pub fn new(id: i32, frame: u32) -> Option<Self> {
        let (base, turning, reverse) = match id {
            346..=349 => (id - 346, false, false),
            350..=353 => (id - 350, true, false),
            391..=394 => (id - 391, true, true),
            _ => return None,
        };
        let min_angle = [180, 270, 0, 90][base as usize];
        let phase = (frame + if reverse { 180 } else { 0 }) % 360;
        Some(Self {
            angle: if turning {
                if phase > 180 {
                    min_angle + 180 - (phase % 180) as i32
                } else {
                    min_angle + phase as i32
                }
            } else {
                base * 90 - 90
            },
            strength: 0.0,
            turning,
            base,
            min_angle,
            max_angle: min_angle + 180,
            turn_step: if phase > 180 { -1 } else { 1 },
        })
    }

    pub fn step(&mut self, alert: bool) {
        if self.turning {
            if self.turn_step > 0 && self.angle >= self.max_angle {
                self.angle = self.max_angle;
                self.turn_step = -1;
            } else if self.turn_step < 0 && self.angle <= self.min_angle {
                self.angle = self.min_angle;
                self.turn_step = 1;
            }
            self.angle += self.turn_step;
        }
        if self.strength < 1.0 && !alert {
            self.strength += 0.02;
        } else if self.strength > 0.0 && alert {
            self.strength -= 0.02;
        }
    }

    pub fn mount(&self, origin: Point) -> Point {
        add(
            origin,
            match self.base {
                0 => point(32.0, -1.0),
                1 => point(65.0, 32.0),
                2 => point(32.0, 65.0),
                _ => point(-1.0, 32.0),
            },
        )
    }

    pub fn beam(&self, map: &CollisionMap, origin: Point) -> (Point, Point) {
        let start = add(
            origin,
            match self.base {
                0 => point(32.0, if self.turning { -1.0 } else { 0.0 }),
                1 => point(64.0, 32.0),
                2 => point(32.0, 64.0),
                _ => point(if self.turning { -1.0 } else { 0.0 }, 32.0),
            },
        );
        let angle = f64::from(self.angle).to_radians();
        let range = (map.width as f64).hypot(map.height as f64) * 64.0;
        let end = add(start, point(angle.cos() * range, angle.sin() * range));
        (start, map.ray(start, end).map_or(end, |hit| hit.point))
    }
}

#[derive(Clone, Debug)]
pub struct AlertPresentation {
    pub alpha: f64,
    pub color_offset: f64,
    pub text: String,
    color_step: f64,
}

impl Default for AlertPresentation {
    fn default() -> Self {
        Self {
            alpha: 0.0,
            color_offset: 0.0,
            text: "SAFE".into(),
            color_step: 3.0,
        }
    }
}

impl AlertPresentation {
    pub fn trigger(&mut self) {
        self.color_offset = 0.0;
        self.text = "DANGER".into();
    }

    pub fn step(&mut self, ticks: &mut u32) {
        if *ticks > 0 {
            self.color_offset -= self.color_step;
            if self.color_step > 0.0 && self.color_offset <= -100.0 {
                self.color_step = -3.0;
            } else if self.color_step < 0.0 && self.color_offset >= 0.0 {
                self.color_step = 3.0;
            }
            if self.alpha < 1.0 {
                self.alpha = (self.alpha + 0.04).min(1.0);
            } else {
                *ticks -= 1;
                self.text = if *ticks == 0 {
                    "SAFE".into()
                } else {
                    format!("{:02}", (f64::from(*ticks) * 0.04) as u32)
                };
            }
        } else {
            if self.color_offset < 0.0 {
                self.color_offset += 3.0;
            }
            if self.alpha > 0.0 {
                self.alpha = (self.alpha - 0.04).max(0.0);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct LaserCycle {
    pub active: bool,
    pub alpha: f64,
    count: u32,
    timed: bool,
}

impl LaserCycle {
    pub fn new(timed: bool, frame: u32) -> Self {
        let phase = frame % 100;
        Self {
            active: !timed || phase < 50,
            alpha: if timed && phase >= 50 { 0.0 } else { 1.0 },
            count: phase % 50,
            timed,
        }
    }
    pub fn step(&mut self) {
        if !self.timed {
            return;
        }
        self.count += 1;
        let was_active = self.active;
        if self.count >= 50 {
            self.active = !self.active;
            self.count = 0;
        }
        self.alpha = (self.alpha + if was_active { 0.2 } else { -0.2 }).clamp(0.0, 1.0);
    }
}
#[derive(Debug)]
struct Spawner {
    pos: Point,
    id: i32,
    child: Option<usize>,
    remaining: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Dead,
    Complete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Star,
    Shot,
    Impact,
    Coin,
    Hurt,
    Die,
    EnemyDie,
    Alert,
    Electric,
    Complete,
}

pub struct Game {
    pub level: Level,
    pub map: CollisionMap,
    pub player: Player,
    pub actors: Vec<Actor>,
    pub shots: Vec<Shot>,
    pub pickups: Vec<Pickup>,
    pub devices: Vec<Device>,
    pub frame: u32,
    pub score: u32,
    pub coins: u32,
    pub total_coins: u32,
    pub alert_ticks: u32,
    pub alert_presentation: AlertPresentation,
    pub status: Status,
    pub events: Vec<Sound>,
    pub effects: Vec<Effect>,
    pub target_challenge: bool,
    pub ever_alerted: bool,
    pub pacifist: bool,
    pub unhurt: bool,
    pub bonuses: Bonuses,
    pub tutorial: Tutorial,
    spawners: Vec<Spawner>,
    finish_delay: u32,
    lethal_ticks: u32,
}

impl Game {
    pub fn new(level: Level) -> Result<Self, String> {
        if level.layers.len() < 4 {
            return Err("The level needs its original collision and encounter layers".into());
        }
        let start = level.player_start();
        let map = CollisionMap {
            width: level.width,
            height: level.height,
            tiles: level.layers[2].iter().map(|id| id.unwrap_or(0)).collect(),
            alert: false,
        };
        let mut actors = Vec::new();
        let mut pickups = Vec::new();
        let mut devices = Vec::new();
        let mut spawners = Vec::new();
        let mut total_coins = 0;
        for index in 0..level.width * level.height {
            let pos = point(
                (index % level.width) as f64 * 64.0,
                (index / level.width) as f64 * 64.0,
            );
            let encounter = level.layers[3][index].unwrap_or(0);
            let spawn_cell = matches!(map.tiles[index], 363 | 364);
            if spawn_cell {
                spawners.push(Spawner {
                    pos,
                    id: encounter,
                    child: None,
                    remaining: 6,
                });
            }
            for (layer, tiles) in level.layers.iter().enumerate() {
                if spawn_cell && layer == 3 {
                    continue;
                }
                let id = tiles[index].unwrap_or(0);
                match id {
                    335 | 360 | 365..=371 | 377..=382 => actors.push(Actor::new(id, pos)),
                    375 | 376 | 390 | 395..=398 => {
                        total_coins += u32::from(id == 375);
                        pickups.push(Pickup {
                            id,
                            pos,
                            active: true,
                        });
                    }
                    320 | 323..=334 | 336..=359 | 372..=374 | 391..=394 => {
                        devices.push(Device {
                            id,
                            pos,
                            beam: None,
                            laser: LaserCycle::new(matches!(id, 356..=359), 0),
                            scanner: ScannerCycle::new(id, 0),
                            spotlight: SpotlightCycle::new(id),
                        });
                    }
                    _ => {}
                }
            }
        }
        Ok(Self {
            level,
            map,
            player: Player {
                pos: start,
                previous: start,
                health: 3,
                max_health: 3,
                grounded: false,
                facing: 1,
                running: false,
                cloaked: false,
                stealth: StealthAppearance::default(),
                immunity: 0,
                wall: 0,
                wall_slide: WallSlide::default(),
                wall_sliding: false,
                wall_slide_ticks: 0,
                rope: None,
                jump_strength: 0.0,
                forced_jump: 0,
                was_jump: false,
                was_mouse: false,
                charge: None,
            },
            actors,
            shots: Vec::new(),
            pickups,
            devices,
            frame: 0,
            score: 0,
            coins: 0,
            total_coins,
            alert_ticks: 0,
            alert_presentation: AlertPresentation::default(),
            status: Status::Playing,
            events: Vec::new(),
            effects: Vec::new(),
            target_challenge: false,
            ever_alerted: false,
            pacifist: true,
            unhurt: true,
            bonuses: Bonuses::default(),
            tutorial: Tutorial::default(),
            spawners,
            finish_delay: 0,
            lethal_ticks: 0,
        })
    }

    pub fn step(&mut self, input: Input) {
        self.step_content(input, false);
    }

    pub fn step_crossover_world(&mut self) {
        self.step_content(Input::default(), true);
    }

    fn step_content(&mut self, input: Input, external_player: bool) {
        self.events.clear();
        for effect in &mut self.effects {
            effect.tick += 1;
        }
        self.effects.retain(|effect| effect.tick < effect.duration);
        if self.status != Status::Playing {
            return;
        }
        self.frame += 1;
        self.map.alert = self.alert_ticks > 0;
        if !external_player {
            self.update_player(input);
        }
        self.update_devices();
        self.update_actors();
        self.update_shots(input.mouse, external_player);
        self.collect_body();
        let hint = self.level.signs.iter().find(|sign| {
            let Ok(index) = usize::try_from(sign.number) else {
                return false;
            };
            let Ok(layer) = usize::try_from(sign.layer) else {
                return false;
            };
            self.level
                .layers
                .get(layer)
                .and_then(|tiles| tiles.get(index))
                == Some(&Some(1))
                && overlaps(
                    self.player.pos,
                    24.0,
                    42.0,
                    point(
                        (index % self.level.width) as f64 * 64.0 + 31.5,
                        (index / self.level.width) as f64 * 64.0 + 33.0,
                    ),
                    39.0,
                    44.0,
                )
        });
        self.tutorial.step(hint.map(|sign| sign.text.as_str()));
        self.update_spawners();
        self.alert_presentation.step(&mut self.alert_ticks);
        self.map.alert = self.alert_ticks > 0;
        if !external_player && self.player.pos.y > self.map.height as f64 * 64.0 - 1.0 {
            self.player.health = 0;
            self.lethal_ticks = 0;
        }
        if self.player.health <= 0 {
            self.lethal_ticks = self.lethal_ticks.saturating_sub(1);
            if self.lethal_ticks == 0 {
                self.status = Status::Dead;
                self.player.rope = None;
                self.player.wall_slide = WallSlide::default();
                self.effects.push(Effect {
                    sprite: "BangBigMC",
                    pos: point(
                        player_registration(self.player.pos).x,
                        player_registration(self.player.pos).y - 21.0,
                    ),
                    tick: 0,
                    duration: 24,
                });
                self.events.push(Sound::Die);
            }
        } else if self.finish_delay > 0 {
            self.finish_delay -= 1;
            if self.finish_delay == 0 {
                self.complete_level();
            }
        }
    }

    fn update_player(&mut self, mut input: Input) {
        let p = &mut self.player;
        p.immunity = p.immunity.saturating_sub(1);
        if p.immunity > 50 || p.health <= 0 {
            input.horizontal = 0;
            input.jump = false;
            input.mouse = false;
            input.down = false;
        }
        if !input.mouse {
            p.rope = None;
            for shot in &mut self.shots {
                if shot.kind == ShotKind::Hook {
                    shot.kind = ShotKind::Star;
                }
            }
        }
        p.cloaked = input.down
            && (p.cloaked
                || (p.grounded
                    && p.rope.is_none()
                    && input.horizontal == 0
                    && !input.jump
                    && !input.mouse
                    && self.alert_ticks == 0
                    && p.immunity == 0));
        if p.cloaked {
            input.horizontal = 0;
            input.jump = false;
            input.mouse = false;
        }
        p.stealth.step(p.cloaked);
        p.running = input.horizontal != 0 && !p.cloaked;
        let (ceiling, wall) = rope_contacts(&self.map, p.pos);
        let rope_jump = p
            .rope
            .as_mut()
            .is_some_and(|rope| rope.control(p.pos, input, ceiling, p.grounded, wall));
        if rope_jump {
            p.rope = None;
        }
        if input.horizontal != 0 {
            p.facing = input.horizontal.signum();
        }
        if let Some(rope) = &p.rope {
            rope.swing_input(
                p.pos,
                &mut p.previous,
                input.horizontal,
                ceiling || wall != 0 || p.grounded,
            );
        } else if !p.cloaked && !rope_jump {
            p.previous.x -= input.horizontal.clamp(-1, 1) as f64 * 7.5;
        }
        let new_jump = input.jump && !p.was_jump;
        let wall_jump =
            !rope_jump && !p.grounded && p.wall != 0 && (new_jump || input.horizontal == -p.wall);
        let starting_jump =
            !p.cloaked && p.rope.is_none() && (rope_jump || (new_jump && p.grounded) || wall_jump);
        if starting_jump {
            p.jump_strength = 5.8;
            p.forced_jump = 3;
            p.previous.y = p.pos.y + p.jump_strength;
            p.jump_strength -= 0.7;
            if wall_jump {
                p.previous.x = p.pos.x + p.wall as f64 * 12.0;
                p.wall = 0;
            }
            p.grounded = false;
        } else if !p.grounded
            && (p.forced_jump > 0 || input.jump)
            && p.jump_strength > 0.0
            && p.pos.y <= p.previous.y
        {
            p.previous.y += p.jump_strength;
            p.jump_strength -= 0.7;
            p.forced_jump = p.forced_jump.saturating_sub(1);
        }
        let damping_x = if p.rope.is_some() { 0.99 } else { 0.55 };
        let damping_y = if p.wall != 0 && p.pos.y > p.previous.y {
            0.85
        } else {
            0.99
        };
        let velocity = point(
            (p.pos.x - p.previous.x) * damping_x,
            (p.pos.y - p.previous.y) * damping_y + 1.3,
        );
        p.previous = p.pos;
        let contact = move_body(&self.map, &mut p.pos, velocity, 24.0, 42.0);
        p.grounded = contact.ground;
        p.wall = contact.wall;
        if contact.wall != 0 && !wall_jump {
            p.wall_slide_ticks = 25;
        } else {
            p.wall_slide_ticks = p.wall_slide_ticks.saturating_sub(1);
        }
        let (_, adjacent_wall) = rope_contacts(&self.map, p.pos);
        if p.grounded || wall_jump || adjacent_wall == 0 || p.pos.y <= p.previous.y {
            p.wall_slide_ticks = 0;
        }
        if contact.wall != 0 {
            p.previous.x = p.pos.x;
        }
        if contact.ground
            || (velocity.y < 0.0 && (p.pos.y - p.previous.y - velocity.y).abs() > 0.01)
        {
            p.previous.y = p.pos.y;
            p.jump_strength = 0.0;
        }
        if let Some(rope) = &mut p.rope {
            update_rope(&self.map, rope, &mut p.pos);
        }
        if input.mouse && !p.was_mouse && !p.cloaked {
            p.charge = Some((2, input.aim));
        }
        if let Some((ticks, aim)) = p.charge {
            if ticks == 0 {
                let velocity = scale(unit(sub(aim, p.pos)), 32.0);
                self.shots.push(Shot {
                    pos: p.pos,
                    velocity,
                    kind: if input.mouse {
                        ShotKind::Hook
                    } else {
                        ShotKind::Star
                    },
                    life: 75,
                });
                self.events.push(Sound::Star);
                p.charge = None;
            } else {
                p.charge = Some((ticks - 1, aim));
            }
        }
        p.was_jump = input.jump;
        p.was_mouse = input.mouse;
        let sliding = !p.grounded
            && p.pos.y > p.previous.y
            && p.rope.is_none()
            && p.immunity <= 50
            && p.health > 0
            && p.wall_slide_ticks > 0;
        p.wall_sliding = sliding;
        p.wall_slide.step(
            if sliding { p.facing } else { 0 },
            player_registration(p.pos),
        );
    }

    pub fn hurt(&mut self) {
        if self.player.immunity > 0 || self.player.health <= 0 {
            return;
        }
        self.player.health -= 1;
        self.unhurt = false;
        if self.player.health == 0 {
            self.lethal_ticks = 20;
        }
        self.player.immunity = 60;
        self.player.cloaked = false;
        self.player.rope = None;
        self.events.push(Sound::Hurt);
    }

    fn complete_level(&mut self) {
        if self.status != Status::Playing {
            return;
        }
        self.bonuses = Bonuses {
            stealth: if self.ever_alerted { 0 } else { 1000 },
            dodger: if self.unhurt { 1000 } else { 0 },
            buddha: if self.pacifist { 10000 } else { 0 },
            cream: if self.coins == self.total_coins {
                1000
            } else {
                0
            },
        };
        self.score += self.bonuses.total();
        self.status = Status::Complete;
        self.player.running = false;
        self.events.push(Sound::Complete);
    }

    pub fn trigger_alert(&mut self) {
        if self.alert_ticks > 0 {
            return;
        }
        self.events.push(Sound::Alert);
        for spawner in &mut self.spawners {
            spawner.remaining = 6;
        }
        self.alert_ticks = 250;
        self.alert_presentation.trigger();
        self.map.alert = true;
        self.ever_alerted = true;
    }

    fn update_devices(&mut self) {
        let mut hurt = false;
        let mut alert = false;
        let p = self.player.pos;
        for device in &mut self.devices {
            device.beam = None;
            let id = device.id;
            let origin = device.pos;
            if (323..=326).contains(&id) && self.frame.is_multiple_of(50) {
                let dir = cardinal((id - 323 + 3) % 4);
                self.shots.push(Shot {
                    pos: add(add(origin, point(32.0, 32.0)), scale(dir, 47.0)),
                    velocity: scale(dir, 8.0),
                    kind: ShotKind::Bullet,
                    life: 180,
                });
            } else if (331..=334).contains(&id) || (356..=359).contains(&id) {
                device.laser.step();
                let active = device.laser.active;
                let horizontal = matches!(id, 331 | 332 | 356 | 357);
                let center = add(origin, point(32.0, 32.0));
                if active {
                    let delta = if horizontal {
                        point(32.0, 0.0)
                    } else {
                        point(0.0, 32.0)
                    };
                    device.beam = Some((sub(center, delta), add(center, delta)));
                    hurt |= overlaps(
                        p,
                        24.0,
                        42.0,
                        center,
                        if horizontal { 64.0 } else { 34.0 },
                        if horizontal { 34.0 } else { 64.0 },
                    );
                }
            } else if (336..=345).contains(&id) {
                hurt |= overlaps(p, 24.0, 42.0, add(origin, point(32.0, 32.0)), 74.0, 74.0);
            } else if let Some(scanner) = &mut device.scanner {
                let (start, end) = scanner.beam(&self.map, origin);
                alert |= !self.player.cloaked
                    && scanner.strength >= 1.0
                    && segment_body(start, end, p, 24.0, 42.0);
                scanner.step(self.alert_ticks > 0 || alert);
                device.beam = Some(scanner.beam(&self.map, origin));
            } else if let Some(spotlight) = &mut device.spotlight {
                alert |= spotlight.detects(origin, self.frame, p, self.player.cloaked);
                spotlight.step(self.alert_ticks > 0 || alert);
            }
        }
        if hurt {
            self.hurt();
        }
        if alert {
            self.trigger_alert();
        }
    }

    fn update_actors(&mut self) {
        let player = self.player.pos;
        let visible = !self.player.cloaked;
        let mut hurt = false;
        let mut alert = false;
        for actor in &mut self.actors {
            if !actor.alive() || distance(actor.pos, player) > 1400.0 {
                continue;
            }
            actor.timer += 1;
            actor.state_ticks += 1;
            let difference = sub(player, actor.center());
            let line_of_sight = visible && self.map.clear(actor.center(), player);
            match actor.id {
                377..=378 => {
                    let sees = line_of_sight
                        && difference.y.abs() < 34.0
                        && difference.x * actor.facing as f64 > 0.0
                        && difference.x.abs() < 950.0;
                    if sees && distance(actor.pos, player) > 60.0 {
                        actor.mode = 1;
                        if actor.timer % 11 == 8 {
                            let muzzle = add(actor.pos, point(actor.facing as f64 * 41.0, 9.0));
                            self.shots.push(Shot {
                                pos: muzzle,
                                velocity: point(actor.facing as f64 * 8.0, 0.0),
                                kind: ShotKind::Bullet,
                                life: 150,
                            });
                        }
                    } else {
                        actor.mode = 0;
                        let speed = 4.0;
                        let ahead = actor.pos.x + actor.facing as f64 * 22.0;
                        if self.map.solid(ahead, actor.pos.y)
                            || !self.map.solid(ahead, actor.pos.y + 27.0)
                        {
                            actor.facing = -actor.facing;
                        }
                        move_body(
                            &self.map,
                            &mut actor.pos,
                            point(actor.facing as f64 * speed, 0.0),
                            26.0,
                            42.0,
                        );
                    }
                    actor.velocity_y = actor.velocity_y * 0.99 + 1.3;
                    let contact = move_body(
                        &self.map,
                        &mut actor.pos,
                        point(0.0, actor.velocity_y),
                        26.0,
                        42.0,
                    );
                    if contact.ground {
                        actor.velocity_y = 0.0;
                    }
                }
                379 | 380 => {
                    hurt |= blade_step(&self.map, actor, player, visible);
                }
                335 | 360 | 369 | 370 => {
                    patrol(&self.map, actor, player, 8.0, 30);
                }
                365..=368 => {
                    if let Some(frame) = &mut actor.gun_frame {
                        *frame += 1;
                        if *frame >= 12 {
                            actor.gun_frame = None;
                        }
                    }
                    if !actor.firing {
                        let turning = actor.mode > 0;
                        patrol(&self.map, actor, player, 4.0, 60);
                        if turning {
                            let target = cardinal(actor.direction);
                            let angle = actor.aim.y.atan2(actor.aim.x);
                            let delta = (target.y.atan2(target.x) - angle + std::f64::consts::PI)
                                .rem_euclid(std::f64::consts::TAU)
                                - std::f64::consts::PI;
                            let angle =
                                angle + delta.clamp(-3.0_f64.to_radians(), 3.0_f64.to_radians());
                            actor.aim = point(angle.cos(), angle.sin());
                            if delta.abs() <= 3.0_f64.to_radians() + EPS {
                                actor.aim = target;
                                actor.mode = 0;
                            }
                        }
                    }
                    let start = add(actor.pos, point(0.5, 0.5));
                    let end = add(start, scale(actor.aim, 950.0));
                    let mut end = self.map.ray(start, end).map_or(end, |hit| hit.point);
                    let on_screen = (player.x - actor.pos.x).abs() < 375.0
                        && (player.y - actor.pos.y).abs() < 300.0;
                    let found =
                        on_screen && visible && segment_body(start, end, player, 24.0, 42.0);
                    if found {
                        let entry = [
                            (start.x - player.x, actor.aim.x, 12.0),
                            (start.y - player.y, actor.aim.y, 21.0),
                        ]
                        .into_iter()
                        .filter(|(_, dir, _)| dir.abs() > EPS)
                        .map(|(origin, dir, half)| {
                            ((-half - origin) / dir).min((half - origin) / dir)
                        })
                        .fold(0.0_f64, f64::max);
                        end = add(start, scale(actor.aim, entry));
                    }
                    actor.sensor = on_screen.then_some((start, end));
                    if actor.sensor_strength < 1.0 && on_screen {
                        actor.sensor_strength += 0.08;
                    } else if actor.sensor_strength > 0.0 {
                        actor.sensor_strength -= 0.08;
                    }
                    if actor.firing {
                        actor.firing_count += 1;
                        if actor.firing_count == 5 {
                            actor.gun_frame = Some(0);
                        }
                        if actor.firing_count >= 11 {
                            self.shots.push(Shot {
                                pos: add(actor.pos, scale(actor.aim, 55.0)),
                                velocity: scale(actor.aim, 8.0),
                                kind: ShotKind::Bullet,
                                life: 130,
                            });
                            self.events.push(Sound::Shot);
                            actor.firing_count = 0;
                            if !found {
                                actor.firing = false;
                            }
                        }
                    }
                    actor.shield_alpha = flying_shield_step(actor.shield_alpha, actor.firing);
                    if !actor.firing
                        && found
                        && actor.sensor_strength >= 1.0
                        && distance(actor.pos, player) > 60.0
                    {
                        actor.firing = true;
                        actor.firing_count = 0;
                    }
                }
                371 => {
                    if visible {
                        let delta = sub(player, actor.sight);
                        actor.sight = add(
                            actor.sight,
                            scale(unit(delta), distance(player, actor.sight).min(7.0)),
                        );
                    }
                    if visible && overlaps(player, 24.0, 42.0, actor.sight, 40.0, 40.0) {
                        actor.mode += 1;
                        if actor.mode >= 20 {
                            actor.mode = 0;
                            hurt = true;
                        }
                    } else {
                        actor.mode = 0;
                    }
                }
                381 | 382 => {
                    actor.facing = if difference.x < 0.0 { -1 } else { 1 };
                    if visible {
                        let desired = sub(player, actor.pos);
                        let target = desired.y.atan2(desired.x);
                        let angle = actor.aim.y.atan2(actor.aim.x);
                        let delta = (target - angle + std::f64::consts::PI)
                            .rem_euclid(std::f64::consts::TAU)
                            - std::f64::consts::PI;
                        let next = angle + delta.clamp(-5.0_f64.to_radians(), 5.0_f64.to_radians());
                        actor.aim = point(next.cos(), next.sin());
                    }
                    let movement = if !visible {
                        0
                    } else if difference.x.abs() > 172.0 {
                        actor.facing
                    } else if difference.x.abs() < 100.0 {
                        -actor.facing
                    } else {
                        0
                    };
                    actor.mode = u32::from(movement != 0);
                    let edge = actor.pos.x + movement as f64 * 44.0;
                    if movement != 0
                        && !self.map.solid(edge, actor.pos.y)
                        && self.map.solid(edge, actor.pos.y + 24.0)
                    {
                        let mut center = actor.center();
                        move_body(
                            &self.map,
                            &mut center,
                            point(movement as f64 * 4.0, 0.0),
                            75.0,
                            98.0,
                        );
                        actor.pos = add(center, point(0.0, 32.0));
                    }
                    let target = unit(sub(player, actor.pos));
                    if line_of_sight
                        && actor.timer % 11 == 6
                        && target.x * actor.aim.x + target.y * actor.aim.y > 0.98
                    {
                        self.shots.push(Shot {
                            pos: add(actor.pos, scale(actor.aim, 55.0)),
                            velocity: scale(actor.aim, 8.0),
                            kind: ShotKind::Bullet,
                            life: 150,
                        });
                    }
                    if actor.id == 382 {
                        let desired = if player.y < actor.pos.y {
                            0.0
                        } else if player.x < actor.pos.x {
                            -99.0
                        } else {
                            99.0
                        };
                        let delta = desired - actor.sword_angle;
                        actor.sword_angle += delta.clamp(-5.0, 5.0);
                        if delta.abs() <= 5.0 {
                            let (offset, width, height) = if desired == 0.0 {
                                (point(1.0, -110.5), 48.0, 123.0)
                            } else {
                                (point(desired.signum() * 110.5, 14.0), 123.0, 48.0)
                            };
                            hurt |=
                                overlaps(player, 24.0, 42.0, add(actor.pos, offset), width, height);
                        }
                    }
                }
                _ => {}
            }
            let (w, h) = actor.size();
            let contact = matches!(actor.id, 335 | 360 | 369 | 370)
                && overlaps(player, 24.0, 42.0, actor.center(), w, h);
            hurt |= contact;
            if contact && matches!(actor.id, 335 | 360 | 369 | 370) {
                self.pacifist = false;
                actor.health = 0;
                actor.death_frame = self.frame;
                self.effects.push(Effect {
                    sprite: "BangSmallMC",
                    pos: actor.pos,
                    tick: 0,
                    duration: 20,
                });
            }
            alert |= actor.id == 371 && actor.mode > 0;
            if actor.pos.y > self.map.height as f64 * 64.0 + 80.0 {
                actor.health = 0;
            }
        }
        if hurt {
            self.hurt();
        }
        if alert {
            self.trigger_alert();
        }
    }

    fn update_shots(&mut self, mouse_down: bool, external_player: bool) {
        let mut shots = std::mem::take(&mut self.shots);
        for shot in &mut shots {
            shot.life = shot.life.saturating_sub(1);
            if shot.life == 0 {
                continue;
            }
            let start = shot.pos;
            let end = add(start, shot.velocity);
            let steps = distance(start, end).ceil().max(1.0) as usize;
            for step in 1..=steps {
                shot.pos = add(start, scale(shot.velocity, step as f64 / steps as f64));
                let p = shot.pos;
                if shot.kind == ShotKind::Bullet {
                    if overlaps(p, 4.0, 4.0, self.player.pos, 24.0, 42.0) {
                        self.hurt();
                        shot.life = 0;
                        break;
                    }
                } else {
                    for index in 0..self.pickups.len() {
                        if self.pickup_contains(index, p) {
                            self.collect(index);
                        }
                    }
                    let mut struck = false;
                    for actor in &mut self.actors {
                        let (w, h) = actor.size();
                        if actor.alive() && overlaps(p, 2.0, 2.0, actor.center(), w, h) {
                            // Guards expose their weak point while waiting or recovering.
                            let deflected =
                                matches!(actor.id, 379 | 380) && !matches!(actor.mode, 0 | 4);
                            if deflected && !matches!(actor.mode, 2 | 3 | 7) {
                                actor.resume_mode = actor.mode;
                                actor.change_mode(7);
                            }
                            let shielded = matches!(actor.id, 365..=368) && !actor.firing;
                            if shielded {
                                actor.shield_alpha = 1.0;
                            }
                            if !deflected && !shielded {
                                actor.health -= 1;
                            }
                            self.events.push(Sound::Impact);
                            if !actor.alive() {
                                if !matches!(actor.id, 381 | 382) {
                                    self.pacifist = false;
                                }
                                actor.death_frame = self.frame;
                                self.effects.push(Effect {
                                    sprite: if matches!(actor.id, 381 | 382) {
                                        "BangMegaMC"
                                    } else {
                                        "BangSmallMC"
                                    },
                                    pos: actor.center(),
                                    tick: 0,
                                    duration: 25,
                                });
                                self.score += if actor.spawned {
                                    4
                                } else {
                                    match actor.id {
                                        335 | 360 | 369 | 370 => 10,
                                        377 | 378 => 40,
                                        381 | 382 => 1000,
                                        _ => 70,
                                    }
                                };
                                self.events.push(Sound::EnemyDie);
                                if matches!(actor.id, 381 | 382) {
                                    self.finish_delay = 75;
                                }
                            }
                            struck = true;
                            break;
                        }
                    }
                    if struck {
                        shot.life = 0;
                        break;
                    }
                    if self.devices.iter().any(|d| {
                        matches!(d.id, 331..=334 | 356..=359)
                            && d.beam.is_some_and(|(a, b)| segment_body(a, b, p, 8.0, 8.0))
                    }) {
                        shot.life = 0;
                        break;
                    }
                }
                if self.map.solid(p.x, p.y) {
                    let tile = self
                        .map
                        .tile((p.x / 64.0).floor() as i32, (p.y / 64.0).floor() as i32);
                    if shot.kind == ShotKind::Hook
                        && mouse_down
                        && !matches!(tile, 336..=345 | 354 | 355)
                    {
                        let hook = sub(p, scale(unit(shot.velocity), 1.2));
                        let length = distance(hook, self.player.pos).clamp(35.0, 800.0);
                        self.player.rope = Some(Rope {
                            nodes: vec![hook],
                            length,
                            speed: 3.0,
                        });
                    } else if shot.kind == ShotKind::Hook && matches!(tile, 336..=345) {
                        self.hurt();
                    }
                    self.events.push(Sound::Impact);
                    if shot.kind != ShotKind::Hook {
                        self.effects.push(Effect {
                            sprite: if shot.kind == ShotKind::Bullet {
                                "BulletHitMC"
                            } else if external_player {
                                "com.nitrome.engine_specific.LiveStar"
                            } else {
                                "com.nitrome.engine_specific.DeadStar"
                            },
                            pos: sub(p, scale(unit(shot.velocity), 1.2)),
                            tick: 0,
                            duration: if shot.kind == ShotKind::Bullet {
                                8
                            } else {
                                100
                            },
                        });
                    }
                    shot.life = 0;
                    break;
                }
            }
            if shot.kind == ShotKind::Hook && distance(shot.pos, self.player.pos) > 800.0 {
                shot.kind = ShotKind::Star;
            }
        }
        shots.retain(|shot| shot.life > 0);
        self.shots = shots;
    }

    fn pickup_contains(&self, index: usize, p: Point) -> bool {
        let pickup = &self.pickups[index];
        if !pickup.active || pickup.id == 390 || (pickup.id == 398 && !self.target_challenge) {
            return false;
        }
        let (offset, w, h) = if pickup.id == 390 {
            (point(31.0, 32.0), 24.0, 32.0)
        } else {
            (point(32.0, 49.0), 36.0, 28.0)
        };
        overlaps(p, 1.0, 1.0, add(pickup.pos, offset), w, h)
    }

    pub fn collect_crossover_star(&mut self, position: Point) -> bool {
        let mut collected = false;
        for index in 0..self.pickups.len() {
            if self.pickup_contains(index, position) {
                self.collect(index);
                collected = true;
            }
        }
        collected
    }
    fn collect_body(&mut self) {
        for index in 0..self.pickups.len() {
            let pickup = &self.pickups[index];
            if !pickup.active || (pickup.id == 398 && !self.target_challenge) {
                continue;
            }
            let center = add(
                pickup.pos,
                if pickup.id == 390 {
                    point(31.0, 32.0)
                } else {
                    point(32.0, 49.0)
                },
            );
            if overlaps(self.player.pos, 24.0, 42.0, center, 32.0, 28.0) {
                self.collect(index);
            }
        }
    }
    fn collect(&mut self, index: usize) {
        let pickup = &mut self.pickups[index];
        if !pickup.active {
            return;
        }
        match pickup.id {
            390 => {
                let pos = pickup.pos;
                pickup.active = false;
                self.effects.push(Effect {
                    sprite: "FinishFadeMC",
                    pos,
                    tick: 0,
                    duration: 21,
                });
                self.complete_level();
                return;
            }
            376 => {
                self.player.health = (self.player.health + 1).min(self.player.max_health);
            }
            397 => {
                self.target_challenge = true;
            }
            375 => {
                self.coins += 1;
                self.score += 50;
            }
            _ => {
                self.score += 50;
            }
        }
        pickup.active = false;
        self.effects.push(Effect {
            sprite: "CoinFadeMC",
            pos: pickup.pos,
            tick: 0,
            duration: 15,
        });
        self.events.push(Sound::Coin);
    }

    fn update_spawners(&mut self) {
        if self.alert_ticks == 0 {
            return;
        }
        for spawner in &mut self.spawners {
            if spawner.remaining > 0
                && spawner.id > 0
                && spawner
                    .child
                    .is_none_or(|index| !self.actors[index].alive())
            {
                let mut actor = Actor::new(spawner.id, spawner.pos);
                actor.spawned = true;
                let preferred = if matches!(actor.id, 377..=380) {
                    if actor.facing < 0 { 2 } else { 0 }
                } else {
                    actor.direction
                };
                let mut exits = [0, 1, 2, 3];
                exits.sort_by_key(|direction| i32::from(*direction != preferred));
                let Some(direction) = exits.into_iter().find(|direction| {
                    let p = add(actor.pos, scale(cardinal(*direction), 64.0));
                    !self.map.solid(p.x, p.y)
                }) else {
                    continue;
                };
                // The spawn door is solid to the ninja; its child emerges into an open cell.
                actor.pos = add(actor.pos, scale(cardinal(direction), 64.0));
                actor.direction = direction;
                actor.origin = actor.pos;
                spawner.child = Some(self.actors.len());
                spawner.remaining -= 1;
                self.actors.push(actor);
            }
        }
    }
}

fn blade_step(map: &CollisionMap, actor: &mut Actor, player: Point, visible: bool) -> bool {
    let delta = sub(player, actor.pos);
    let sees = visible && map.clear(actor.center(), player);
    match actor.mode {
        0 => {
            if sees && delta.x * actor.facing as f64 > 0.0 {
                actor.change_mode(1);
            }
        }
        1 => {
            if visible && delta.x.abs() > 13.0 {
                actor.facing = delta.x.signum() as i32;
            }
            if visible && delta.y.abs() < 35.0 && distance(player, actor.pos) < 50.0 {
                actor.change_mode(2);
            } else if sees && delta.y < -35.0 && distance(player, actor.pos) < 150.0 {
                actor.change_mode(3);
            } else {
                let edge = actor.pos.x + actor.facing as f64 * 20.0;
                if map.solid(edge, actor.pos.y) || !map.solid(edge, actor.pos.y + 27.0) {
                    actor.change_mode(5);
                } else {
                    move_body(
                        map,
                        &mut actor.pos,
                        point(actor.facing as f64 * 6.0, 0.0),
                        26.0,
                        42.0,
                    );
                }
            }
        }
        2 if actor.state_ticks >= 13 => actor.change_mode(4),
        3 if actor.state_ticks >= 30 => actor.change_mode(4),
        4 if actor.state_ticks >= 10 => actor.change_mode(1),
        5 if actor.state_ticks >= 8 => actor.change_mode(6),
        6 if visible && delta.x * (actor.facing as f64) < 0.0 => actor.change_mode(1),
        7 if actor.state_ticks >= 3 => actor.change_mode(actor.resume_mode),
        _ => {}
    }
    actor.velocity_y = actor.velocity_y * 0.99 + 1.3;
    let contact = move_body(
        map,
        &mut actor.pos,
        point(0.0, actor.velocity_y),
        26.0,
        42.0,
    );
    if contact.ground {
        actor.velocity_y = 0.0;
    }
    let tick = actor.state_ticks;
    let attack = match (actor.mode, tick) {
        (2, 3 | 4) => Some((point(actor.pos.x, actor.pos.y - 5.0), 80.0, 80.0)),
        (2, 5..=7) | (3, 22..=24) => Some((
            point(actor.pos.x + actor.facing as f64 * 24.0, actor.pos.y + 13.5),
            30.0,
            5.0,
        )),
        (3, 9) => Some((point(actor.pos.x, actor.pos.y - 34.0), 72.0, 30.0)),
        (3, 11) => Some((point(actor.pos.x, actor.pos.y - 96.0), 72.0, 30.0)),
        (3, 18 | 19) => Some((point(actor.pos.x, actor.pos.y - 157.0), 80.0, 80.0)),
        (3, 20) => Some((
            point(actor.pos.x + actor.facing as f64 * 24.0, actor.pos.y - 85.5),
            30.0,
            5.0,
        )),
        _ => None,
    };
    attack.is_some_and(|(center, w, h)| overlaps(player, 24.0, 42.0, center, w, h))
}

fn cardinal(direction: i32) -> Point {
    match direction.rem_euclid(4) {
        0 => point(1.0, 0.0),
        1 => point(0.0, 1.0),
        2 => point(-1.0, 0.0),
        _ => point(0.0, -1.0),
    }
}

fn patrol(map: &CollisionMap, actor: &mut Actor, player: Point, speed: f64, turn_delay: u32) {
    if actor.mode > 0 {
        actor.mode -= 1;
        return;
    }
    let centered =
        (actor.pos.x - 32.0).rem_euclid(64.0) < EPS && (actor.pos.y - 32.0).rem_euclid(64.0) < EPS;
    if centered {
        let previous = actor.direction;
        if map.alert {
            if let Some(best) = (0..4)
                .filter(|dir| {
                    let next = add(actor.pos, scale(cardinal(*dir), 64.0));
                    !map.solid(next.x, next.y)
                })
                .min_by(|a, b| {
                    distance(add(actor.pos, scale(cardinal(*a), 64.0)), player)
                        .total_cmp(&distance(add(actor.pos, scale(cardinal(*b), 64.0)), player))
                })
            {
                actor.direction = best;
            }
        } else {
            let next = add(actor.pos, scale(cardinal(actor.direction), 64.0));
            if map.solid(next.x, next.y) {
                actor.direction = (actor.direction + 2) % 4;
            }
        }
        if previous != actor.direction {
            actor.mode = turn_delay;
            return;
        }
    }
    if centered {
        let next_cell = add(actor.pos, scale(cardinal(actor.direction), 64.0));
        if map.solid(next_cell.x, next_cell.y) {
            return;
        }
    }
    // Original mines move between cell centers even when authored inside a solid tile.
    actor.pos = add(actor.pos, scale(cardinal(actor.direction), speed));
}

fn segment_body(a: Point, b: Point, center: Point, w: f64, h: f64) -> bool {
    let d = sub(b, a);
    let mut low: f64 = 0.0;
    let mut high: f64 = 1.0;
    for (origin, delta, min, max) in [
        (a.x, d.x, center.x - w * 0.5, center.x + w * 0.5),
        (a.y, d.y, center.y - h * 0.5, center.y + h * 0.5),
    ] {
        if delta.abs() < 0.00001 {
            if origin < min || origin > max {
                return false;
            }
        } else {
            let first = (min - origin) / delta;
            let second = (max - origin) / delta;
            low = low.max(first.min(second));
            high = high.min(first.max(second));
            if low > high {
                return false;
            }
        }
    }
    true
}

fn rope_contacts(map: &CollisionMap, pos: Point) -> (bool, i32) {
    let ceiling = [pos.x - 12.0 + EPS, pos.x + 12.0 - EPS]
        .into_iter()
        .any(|x| map.solid(x, pos.y - 21.0 - 0.5));
    let side = |x| {
        [pos.y - 21.0 + EPS, pos.y + 21.0 - EPS]
            .into_iter()
            .any(|y| map.solid(x, y))
    };
    let wall = if side(pos.x + 12.0 + 0.5) {
        1
    } else if side(pos.x - 12.0 - 0.5) {
        -1
    } else {
        0
    };
    (ceiling, wall)
}

fn update_rope(map: &CollisionMap, rope: &mut Rope, pos: &mut Point) {
    while rope.nodes.len() > 1 {
        let preceding = rope.nodes[rope.nodes.len() - 2];
        if map.clear(preceding, *pos) {
            rope.nodes.pop();
        } else {
            break;
        }
    }
    if let Some(&pivot) = rope.nodes.last()
        && let Some(hit) = map.ray(pivot, *pos)
        && rope.nodes.len() < 24
    {
        let x = hit.column as f64 * 64.0;
        let y = hit.row as f64 * 64.0;
        let mut corners = [
            point(x - 1.1, y - 1.1),
            point(x + 65.1, y - 1.1),
            point(x + 65.1, y + 65.1),
            point(x - 1.1, y + 65.1),
        ];
        corners.sort_by(|a, b| {
            (distance(pivot, *a) + distance(*a, *pos))
                .total_cmp(&(distance(pivot, *b) + distance(*b, *pos)))
        });
        if let Some(corner) = corners
            .into_iter()
            .find(|c| distance(*c, pivot) > 2.0 && !map.solid(c.x, c.y) && map.clear(pivot, *c))
        {
            rope.nodes.push(corner);
        }
    }
    let used: f64 = rope.nodes.windows(2).map(|p| distance(p[0], p[1])).sum();
    let available = (rope.length - used).max(10.0);
    if let Some(&pivot) = rope.nodes.last() {
        let delta = sub(*pos, pivot);
        let length = distance(*pos, pivot);
        if length > available {
            let target = add(pivot, scale(delta, available / length));
            move_body(map, pos, sub(target, *pos), 24.0, 42.0);
        }
    }
}
