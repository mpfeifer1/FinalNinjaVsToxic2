use crate::{
    assets::Assets,
    controller::{check_floor, on_ground},
    game::{Entity, Terrain},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    Start,
    Wait,
    Fall,
    Crouch,
    Jump,
    Land,
    Walk,
    MiniCrouch,
    MiniJump,
    MiniFall,
    MiniLand,
    JumpAbout,
    Fire,
    Dead,
}

#[derive(Clone, Debug)]
pub struct FirstBoss {
    pub stage: u8,
    pub state: State,
    pub next_stage: u8,
    pub animation_age: u32,
    pub wait_count: u32,
    pub camera_locked: bool,
    pub player_paused: bool,
    pub removed: bool,
    visual: State,
    visual_direction: i8,
    can_walk: bool,
    step_count: u8,
    end_sequence: bool,
}

#[derive(Default)]
pub struct Events {
    pub close_doors: bool,
    pub open_exit: bool,
    pub release_camera: bool,
    pub stomp: bool,
    pub shots: bool,
}

pub struct Bullet {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub direction: u8,
    pub age: u32,
    pub finished: bool,
}

pub struct Debris {
    pub id: u8,
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    vx: f64,
    vy: f64,
    vr: f64,
}

impl Debris {
    pub fn spawn(x: f64, y: f64) -> Vec<Self> {
        [
            (36, 47.0, -143.0),
            (37, -47.0, -143.0),
            (38, 0.0, -114.0),
            (39, 67.0, -13.0),
            (40, 67.0, -45.0),
            (41, 67.0, -62.0),
            (42, 67.0, -78.0),
            (43, 67.0, -95.0),
            (44, 67.0, -133.0),
            (45, 0.0, -147.0),
            (46, -67.0, -13.0),
            (47, -67.0, -45.0),
            (48, -67.0, -62.0),
            (49, -67.0, -78.0),
            (50, -67.0, -95.0),
            (51, -67.0, -133.0),
        ]
        .into_iter()
        .map(|(id, dx, dy)| Self {
            id,
            x: x + dx,
            y: y + dy,
            rotation: 0.0,
            vx: f64::from(macroquad::rand::gen_range(0, 10) - 5),
            vy: -f64::from(macroquad::rand::gen_range(0, 20)),
            vr: f64::from(macroquad::rand::gen_range(0, 10) - 5),
        })
        .collect()
    }

    pub fn step(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
        self.rotation += self.vr;
        self.vx *= 0.95;
        self.vy += 1.0;
    }
}

impl Bullet {
    pub fn new(x: f64, y: f64, direction: u8) -> Self {
        Self {
            x,
            y,
            vx: (f64::from(direction) - 2.0) * 8.0,
            vy: 5.0,
            direction,
            age: 0,
            finished: false,
        }
    }

    pub fn sprite(&self) -> &'static str {
        if self.finished {
            "boss1_bullet_finished"
        } else {
            "boss1_bullet_fire"
        }
    }

    pub fn step(&mut self, terrain: &Terrain, boundaries: [f64; 3]) {
        self.age += 1;
        if self.finished {
            return;
        }
        self.x += self.vx;
        self.y += self.vy;
        let finish = if self.vy == 0.0 {
            terrain.collision(
                self.x
                    + if self.direction == 1 {
                        boundaries[0]
                    } else {
                        boundaries[1]
                    },
                self.y,
            ) || (self.direction == 1 && self.x < -20.0)
                || (self.direction == 3 && self.x > terrain.width as f64 + 20.0)
        } else if terrain.collision(self.x, self.y + boundaries[2]) {
            if self.direction == 2 {
                self.vx *= 0.96;
                self.vy += 1.0;
                true
            } else {
                self.vy = 0.0;
                self.vx = if self.direction == 1 { -5.0 } else { 5.0 };
                false
            }
        } else {
            self.vx *= 0.96;
            self.vy += 1.0;
            false
        };
        if finish {
            self.finished = true;
            self.age = 0;
        }
    }
}

impl FirstBoss {
    pub fn new(direction: i8) -> Self {
        Self {
            stage: 0,
            state: State::Start,
            next_stage: 0,
            animation_age: 0,
            wait_count: 0,
            camera_locked: false,
            player_paused: false,
            removed: false,
            visual: State::Start,
            visual_direction: direction,
            can_walk: false,
            step_count: 0,
            end_sequence: false,
        }
    }

    pub fn hit(&mut self, health: i32) -> bool {
        match (self.stage, health) {
            (1, 6) => self.next_stage = 2,
            (2, 3) => self.next_stage = 3,
            (3, 0) => {
                self.wait_count = 0;
                self.state = State::Dead;
                self.visual = State::Dead;
                self.animation_age = 0;
                return true;
            }
            _ => {}
        }
        false
    }

    pub fn sprite(&self) -> (&'static str, u32) {
        let name = match (self.stage, self.visual) {
            (_, State::Dead) => "boss1_dead",
            (0, _) if self.visual_direction < 0 => "boss1_start_left",
            (0, _) => "boss1_start_right",
            (1, _) => "boss1_stage1",
            (_, State::Crouch) => "boss1_crouch",
            (_, State::Jump) => "boss1_jump",
            (_, State::Fall) => "boss1_fall",
            (_, State::Land) => "boss1_land",
            (_, State::Walk) if self.visual_direction < 0 => "boss1_walk_left",
            (_, State::Walk) => "boss1_walk_right",
            (_, State::MiniCrouch) => "boss1_minicrouch",
            (_, State::MiniJump) => "boss1_minijump",
            (_, State::MiniFall) => "boss1_minifall",
            (_, State::MiniLand) => "boss1_miniland",
            (_, State::JumpAbout) => "boss1_jumpabout",
            (_, State::Fire) => "boss1_fire",
            _ => unreachable!(),
        };
        (name, self.animation_age)
    }

    pub fn debris_offset(&self) -> f64 {
        if self.state != State::JumpAbout {
            return 0.0;
        }
        match self.animation_age + 1 {
            48..=120 => -224.0,
            121..=193 => 128.0,
            194..=266 => -128.0,
            267..=339 => 224.0,
            _ => 0.0,
        }
    }

    fn next_stage(&mut self) -> bool {
        if self.next_stage == 0 {
            return false;
        }
        self.stage = self.next_stage;
        self.next_stage = 0;
        self.state = if self.stage == 2 {
            State::Crouch
        } else {
            State::Fire
        };
        if self.stage == 2 {
            self.visual = self.state;
            self.animation_age = 0;
        }
        true
    }

    fn visible(&self, entity: &Entity, screen: [f64; 4], assets: &Assets) -> bool {
        let (name, age) = self.sprite();
        let Some(shape) = assets.sprite_geometry(name, "", age, false) else {
            return false;
        };
        let [x, y, w, h] = shape.bounds.map(f64::from);
        entity.x + x + w >= screen[0]
            && entity.x + x <= screen[0] + screen[2]
            && entity.y + y + h >= screen[1]
            && entity.y + y <= screen[1] + screen[3]
    }

    fn walk(&mut self, entity: &mut Entity) {
        if self.can_walk {
            entity.x = (entity.x + f64::from(entity.dir) * 20.0).clamp(641.0, 1119.0);
            self.can_walk = false;
        }
        self.step_count += 1;
        if self.step_count == 8 {
            self.state = State::MiniCrouch;
        }
    }

    pub fn step(
        &mut self,
        entity: &mut Entity,
        player: [f64; 2],
        screen: [f64; 4],
        terrain: &Terrain,
        assets: &Assets,
    ) -> Events {
        let mut events = Events::default();
        if self.removed {
            return events;
        }
        if self.stage == 0 {
            match self.state {
                State::Start => {
                    if player[0] > entity.x - 157.0 && player[0] < entity.x - 43.0 {
                        self.state = State::Wait;
                        self.wait_count = 0;
                        self.player_paused = true;
                    }
                }
                State::Wait => {
                    self.wait_count += 1;
                    events.close_doors = self.wait_count == 50;
                    if self.wait_count >= 100 {
                        self.state = State::Fall;
                    }
                }
                State::Fall => {
                    entity.vy = (entity.vy + 1.0).min(12.0);
                    entity.y += check_floor(terrain, entity.x, entity.y, entity.vy);
                    if on_ground(terrain, entity.x, entity.y) {
                        events.stomp = true;
                        self.stage = 1;
                        self.animation_age = 0;
                        self.player_paused = false;
                    }
                }
                _ => unreachable!(),
            }
            return events;
        }
        if self.stage == 1 {
            if player[0] > entity.x - 105.0 && player[0] < entity.x + 9.0 {
                self.camera_locked = true;
            }
            self.animation_age = (self.animation_age + 1) % 365;
            let frame = self.animation_age + 1;
            events.stomp = matches!(frame, 54 | 127 | 200 | 273 | 346);
            if frame == 356 {
                self.next_stage();
            }
            return events;
        }

        let changed = self.visual != self.state || self.visual_direction != entity.dir;
        if changed {
            self.visual = self.state;
            self.visual_direction = entity.dir;
            self.animation_age = 0;
            if self.visual == State::Walk {
                self.walk(entity);
            }
        }
        match self.state {
            State::Jump => {
                entity.y += entity.vy;
                if !self.visible(entity, screen, assets) {
                    entity.x = player[0].clamp(641.0, 1119.0);
                    entity.vy = 5.0;
                    self.state = State::Fall;
                }
            }
            State::Fall => {
                entity.x = (player[0]
                    + if player[0] < entity.x {
                        5.0
                    } else if player[0] > entity.x {
                        -5.0
                    } else {
                        0.0
                    })
                .clamp(641.0, 1119.0);
                entity.vy = (entity.vy + 1.0).min(12.0);
                entity.y += check_floor(terrain, entity.x, entity.y, entity.vy);
                if on_ground(terrain, entity.x, entity.y) {
                    self.state = State::Land;
                }
            }
            State::MiniJump => {
                entity.y += entity.vy;
                if !self.visible(entity, screen, assets) {
                    entity.x = 880.0;
                    self.state = State::MiniFall;
                }
            }
            State::MiniFall => {
                entity.vy = (entity.vy + 1.0).min(12.0);
                entity.y += check_floor(terrain, entity.x, entity.y, entity.vy);
                if on_ground(terrain, entity.x, entity.y) {
                    self.state = State::MiniLand;
                }
            }
            State::Dead if player[0] > 992.0 => {
                self.wait_count += 1;
                if !self.end_sequence {
                    self.player_paused = true;
                    self.end_sequence = true;
                }
                events.open_exit = self.wait_count == 50;
                if self.wait_count >= 100 {
                    self.player_paused = false;
                    self.removed = true;
                    events.release_camera = true;
                }
            }
            _ => {}
        }
        if !changed {
            self.advance_animation(entity, &mut events);
        }
        events
    }

    fn advance_animation(&mut self, entity: &mut Entity, events: &mut Events) {
        let hold = match self.visual {
            State::Crouch => 22,
            State::Jump => 8,
            State::Land => 16,
            State::MiniCrouch => 8,
            State::MiniJump => 7,
            State::MiniLand => 16,
            State::Dead => 1,
            _ => u32::MAX,
        };
        if self.animation_age + 1 >= hold {
            return;
        }
        self.animation_age += 1;
        let frame = self.animation_age + 1;
        match self.visual {
            State::Crouch if frame == 22 => {
                entity.vy = -12.0;
                self.state = State::Jump;
            }
            State::Land | State::MiniLand if frame == 6 => events.stomp = true,
            State::Land if frame == 16 => {
                self.can_walk = false;
                self.step_count = 0;
                entity.dir = if entity.x <= 880.0 { 1 } else { -1 };
                self.state = State::Walk;
            }
            State::Walk => {
                if frame == 30 {
                    self.can_walk = true;
                } else if frame == 31 {
                    self.animation_age = 0;
                    self.walk(entity);
                }
            }
            State::MiniCrouch if frame == 8 => {
                entity.vy = -12.0;
                self.state = State::MiniJump;
            }
            State::MiniLand if frame == 16 => {
                self.state = State::JumpAbout;
                if self.stage == 3 {
                    self.next_stage();
                }
            }
            State::JumpAbout if matches!(frame, 54 | 127 | 200 | 273 | 346) => {
                events.stomp = true;
            }
            State::JumpAbout if frame == 356 => {
                self.state = if self.stage == 2 {
                    State::Crouch
                } else {
                    State::Fire
                };
                self.next_stage();
            }
            State::Fire if matches!(frame, 9 | 45 | 81) => events.shots = true,
            State::Fire if frame == 101 => self.state = State::Crouch,
            _ => {}
        }
    }
}
