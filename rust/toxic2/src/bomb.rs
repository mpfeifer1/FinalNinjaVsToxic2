//! Launch, movement, collision, and conveyor logic from BasicBomb.as.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerState {
    Start,
    Stand,
    Duck,
    Walk,
    Jump,
    Fall,
    Wall,
    Hit,
    Die,
    End,
}

#[derive(Debug, Clone, Copy)]
pub struct Boundaries {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

pub trait CollisionWorld {
    fn scenery_collision(&self, x: f64, y: f64) -> bool;

    /// Return the first overlapping conveyor's speed after the original pixel mask test.
    fn conveyor_speed(&self, bomb: &BasicBomb) -> Option<f64>;
}

#[derive(Debug, Clone)]
pub struct BasicBomb {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub direction: Option<Direction>,
    pub boundaries: Boundaries,
    pub landed: bool,
    pub on_conveyor: bool,
    pub previous_conveyor: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerLaunch {
    pub x: f64,
    pub y: f64,
    pub direction: Direction,
    pub state: PlayerState,
    pub vx: f64,
    pub vy: f64,
    pub vertical: bool,
}

pub fn player_bomb_offset(platform: bool, state: PlayerState, direction: Direction) -> [f64; 2] {
    let left = direction == Direction::Left;
    if platform {
        match state {
            PlayerState::Duck => [if left { -33.0 } else { 32.0 }, -13.0],
            PlayerState::Jump | PlayerState::Fall => [if left { -3.0 } else { 3.0 }, 10.0],
            _ => [if left { -29.0 } else { 28.0 }, -18.0],
        }
    } else {
        let [x, y] = match state {
            PlayerState::Duck => [0.0, -8.0],
            PlayerState::Walk => [15.0, -18.0],
            PlayerState::Jump | PlayerState::Fall => [20.0, -29.0],
            _ => [18.0, -15.0],
        };
        [if left { -x } else { x }, y]
    }
}

impl BasicBomb {
    pub fn new<W: CollisionWorld>(
        x: f64,
        y: f64,
        vx: f64,
        vy: f64,
        boundaries: Boundaries,
        world: &W,
    ) -> Self {
        let mut bomb = Self {
            x,
            y,
            vx,
            vy,
            boundaries,
            direction: None,
            landed: false,
            on_conveyor: false,
            previous_conveyor: false,
        };
        bomb.update_direction();
        bomb.adjust_to_floor(world);
        bomb
    }

    pub fn launch_from_player<W: CollisionWorld>(&mut self, player: PlayerLaunch, world: &W) {
        self.x = player.x;
        self.y = player.y;
        let direction = match player.direction {
            Direction::Left => -1.0,
            Direction::Right => 1.0,
        };
        match player.state {
            PlayerState::Duck => {
                self.vx = 0.0;
                self.vy = 0.0;
            }
            PlayerState::Stand => {
                self.vx = if player.vertical {
                    0.0
                } else {
                    direction * 3.0
                };
                self.vy = -3.0;
            }
            PlayerState::Walk => {
                self.vx = if player.vertical {
                    0.0
                } else {
                    direction * 3.0 + player.vx
                };
                self.vy = -3.0;
            }
            PlayerState::Jump | PlayerState::Fall => {
                self.vx = if player.vertical {
                    0.0
                } else {
                    direction * 3.0 + player.vx
                };
                self.vy = -3.0 + player.vy;
            }
            _ => {}
        }
        self.update_direction();
        self.adjust_to_floor(world);
    }

    pub fn launch_platform_from_player(&mut self, player: PlayerLaunch) {
        self.x = player.x;
        self.y = player.y;
        let direction = if player.direction == Direction::Left {
            -1.0
        } else {
            1.0
        };
        (self.vx, self.vy) = match player.state {
            PlayerState::Duck => (if player.vertical { 0.0 } else { direction }, -1.0),
            PlayerState::Stand | PlayerState::Walk => (
                if player.vertical {
                    0.0
                } else {
                    direction * 2.0
                },
                -2.0,
            ),
            PlayerState::Jump | PlayerState::Fall => (
                0.0,
                if player.vy > 0.0 {
                    player.vy + 1.0
                } else {
                    1.0
                },
            ),
            _ => (0.0, 0.0),
        };
        self.update_direction();
    }

    pub fn resume_fall<W: CollisionWorld>(&mut self, world: &W) {
        // Unlike the Flash zero-velocity shortcut, recheck destructible support.
        if self.vx == 0.0
            && self.vy == 0.0
            && ![-6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0]
                .iter()
                .any(|dx| {
                    world.scenery_collision(self.x + dx, self.y + self.boundaries.bottom + 1.0)
                })
        {
            self.vy = 1.0;
            self.landed = false;
        }
    }

    pub fn step<W: CollisionWorld>(&mut self, world: &W) {
        self.step_platform(world);
        if self.on_ground(self.x, self.y + self.boundaries.bottom, world)
            || (self.vx == 0.0 && self.vy == 0.0)
        {
            self.previous_conveyor = self.on_conveyor;
            self.on_conveyor = false;
            if let Some(speed) = world.conveyor_speed(self) {
                self.conveyor(speed, world);
            }
            if !self.on_conveyor && self.previous_conveyor {
                self.vx = 0.0;
            }
        }
    }

    pub fn step_platform<W: CollisionWorld>(&mut self, world: &W) {
        if !(self.vx == 0.0 && self.vy == 0.0) {
            self.landed = false;
            self.x += self.check_vertical_walls(self.vx, false, world);
            self.y += self.check_horizontal_walls(self.vy, world);
            self.vx *= 0.92;
            self.vy *= 0.92;
            self.vy += 1.0;
            if self.vy.abs() < 0.5 && self.landed {
                self.vy = 0.0;
                self.adjust_to_floor(world);
            }
            if self.vx.abs() < 0.01 {
                self.vx = 0.0;
            }
        }
    }

    pub fn conveyor<W: CollisionWorld>(&mut self, mut speed: f64, world: &W) {
        self.on_conveyor = true;
        if speed > 0.0 && speed > self.vx {
            speed -= self.vx;
        } else if speed < 0.0 && speed < self.vx {
            speed = -(speed.abs() - self.vx.abs());
        }
        self.x += self.check_vertical_walls(speed, true, world);
    }

    fn update_direction(&mut self) {
        if self.vx > 0.0 {
            self.direction = Some(Direction::Right);
        } else if self.vx < 0.0 {
            self.direction = Some(Direction::Left);
        }
    }

    fn check_vertical_walls<W: CollisionWorld>(
        &mut self,
        speed: f64,
        conveyor: bool,
        world: &W,
    ) -> f64 {
        if speed == 0.0 || speed.is_nan() {
            return 0.0;
        }
        let sign = if speed > 0.0 { 1.0 } else { -1.0 };
        let boundary = self.x
            + if sign > 0.0 {
                self.boundaries.right
            } else {
                self.boundaries.left
            };
        for distance in 0..speed.abs().ceil() as u32 {
            for offset in [-8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0] {
                if world.scenery_collision(boundary + sign * f64::from(distance), self.y + offset) {
                    if conveyor {
                        self.vx = sign * f64::from(distance);
                    } else {
                        self.vx = -speed;
                    }
                    self.direction = Some(if (sign > 0.0) == conveyor {
                        Direction::Right
                    } else {
                        Direction::Left
                    });
                    return sign * f64::from(distance);
                }
            }
        }
        if conveyor {
            self.vx = speed;
            self.update_direction();
        }
        speed
    }

    fn check_horizontal_walls<W: CollisionWorld>(&mut self, speed: f64, world: &W) -> f64 {
        if speed == 0.0 || speed.is_nan() {
            return 0.0;
        }
        let sign = if speed > 0.0 { 1.0 } else { -1.0 };
        let boundary = self.y
            + if sign > 0.0 {
                self.boundaries.bottom
            } else {
                self.boundaries.top
            };
        let offsets = if sign > 0.0 {
            [-6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0]
        } else {
            [-8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0]
        };
        for distance in 0..speed.abs().ceil() as u32 {
            for offset in offsets {
                if world.scenery_collision(self.x + offset, boundary + sign * f64::from(distance)) {
                    self.vy = -speed;
                    self.landed = true;
                    return sign * f64::from(distance);
                }
            }
        }
        speed
    }

    pub fn adjust_to_floor<W: CollisionWorld>(&mut self, world: &W) {
        let bottom = self.y + self.boundaries.bottom;
        if !self.in_ground(self.x, bottom, world) {
            for distance in 1..=8 {
                if self.on_ground(self.x, bottom + f64::from(distance), world) {
                    self.y += f64::from(distance) - 1.0;
                    break;
                }
            }
        }
    }

    fn on_ground<W: CollisionWorld>(&self, x: f64, y: f64, world: &W) -> bool {
        world.scenery_collision(x, y) && !world.scenery_collision(x, y - 1.0)
    }

    fn in_ground<W: CollisionWorld>(&self, x: f64, y: f64, world: &W) -> bool {
        world.scenery_collision(x, y) && world.scenery_collision(x, y - 1.0)
    }
}
