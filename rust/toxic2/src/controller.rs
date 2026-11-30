//! Airborne controller translated from Player.as: doJump, doFall and doWall.
use crate::game::{Input, Player, Terrain};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Ground,
    Jump,
    Fall,
    Wall,
}

#[derive(Clone, Debug)]
pub struct Movement {
    pub phase: Phase,
    pub wall_count: u32,
    pub fall_count: u32,
    pub can_jump: bool,
    lx: f64,
    rx: f64,
    left_edge: bool,
    right_edge: bool,
}

impl Default for Movement {
    fn default() -> Self {
        Self {
            phase: Phase::Ground,
            wall_count: 0,
            fall_count: 0,
            can_jump: true,
            lx: 0.0,
            rx: 0.0,
            left_edge: false,
            right_edge: false,
        }
    }
}

pub fn on_ground(t: &Terrain, x: f64, y: f64) -> bool {
    t.collision(x, y) && !t.collision(x, y - 1.0)
}

pub fn horizontal_input(left: bool, right: bool, last_pressed: i8) -> i8 {
    match (left, right) {
        (true, true) => last_pressed,
        (true, false) => -1,
        (false, true) => 1,
        (false, false) => 0,
    }
}

pub fn adjust_floor(t: &Terrain, x: f64, y: &mut f64, vy: f64, limit: u32) {
    if vy >= 0.0 && t.collision(x, *y) && t.collision(x, *y - 1.0) {
        for distance in 1..=limit {
            if on_ground(t, x, *y - f64::from(distance)) {
                *y -= f64::from(distance);
                break;
            }
        }
    }
}

pub fn check_floor(t: &Terrain, x: f64, y: f64, v: f64) -> f64 {
    let v = (v + 0.5).floor();
    for d in 1..=v.max(0.0) as u32 {
        if t.collision(x, y + f64::from(d)) {
            return f64::from(d);
        }
    }
    v
}

impl Player {
    pub(crate) fn calculate_distance(&mut self, t: &Terrain, jumping: bool) {
        self.movement.lx = self.x - 12.0;
        self.movement.rx = self.x + 12.0;
        let distance = |x| {
            let mut d = if t.collision(x, self.y) && t.collision(x, self.y - 1.0) {
                0
            } else {
                35
            };
            for n in 0..=34 {
                if on_ground(t, x, self.y + f64::from(n)) {
                    d = n;
                    break;
                }
            }
            d
        };
        let left = distance(self.movement.lx);
        let right = distance(self.movement.rx);
        self.movement.left_edge = left >= 32 && (right == 0 || (jumping && right < left));
        self.movement.right_edge = right >= 32 && (left == 0 || (jumping && left < right));
    }

    pub(crate) fn support_x(&self) -> f64 {
        if self.movement.left_edge {
            self.movement.rx
        } else if self.movement.right_edge {
            self.movement.lx
        } else {
            self.x
        }
    }

    fn air_horizontal(&mut self, horizontal: i8) {
        if horizontal != 0 {
            let direction = f64::from(horizontal);
            if self.vx.abs() < 12.0 {
                self.vx += direction * if self.vx * direction < 0.0 { 1.5 } else { 1.0 };
            } else {
                if self.vx * direction < 0.0 {
                    self.vx += direction * 1.5;
                }
                if self.vx.abs() > 12.0 {
                    self.vx = direction * 12.0;
                }
            }
            self.facing = horizontal;
        } else if self.vx > 0.0 {
            self.vx -= 1.0;
        } else if self.vx < 0.0 {
            self.vx += 1.0;
        }
    }

    fn air_walls(&mut self, t: &Terrain) -> bool {
        let v = self.vx;
        if v == 0.0 {
            return false;
        }
        let direction = v.signum();
        let boundary = 12.0 * direction;
        let blocked = |dx| {
            [-16.0, -20.0, -25.0, -30.0, -35.0]
                .iter()
                .any(|dy| t.collision(self.x + boundary + dx, self.y + dy))
        };
        if !blocked(v) {
            for distance in 1..=12 {
                let d = f64::from(distance);
                if blocked(direction * d) {
                    if v.abs() >= d {
                        self.vx = 0.0;
                        self.x += direction * (d - 1.0);
                    } else {
                        self.x += v;
                    }
                    return true;
                }
            }
            self.x += v;
        } else {
            for correction in 1..=12 {
                let dx = v - direction * f64::from(correction);
                if !blocked(dx) {
                    self.vx = dx;
                    self.x += dx;
                    return true;
                }
            }
        }
        false
    }

    fn air_ceiling(&mut self, t: &Terrain) -> (f64, bool) {
        let v = self.vy;
        let xs = [6.0, 1.0, 12.0].map(|n| self.x + n * f64::from(self.facing));
        let y = self.y - 46.0;
        for x in xs {
            if t.collision(x, y) {
                for d in 1..16 {
                    if !t.collision(x, y + f64::from(d)) {
                        self.vy = 0.0;
                        return (v + f64::from(d), false);
                    }
                }
                return (v, false);
            }
        }
        for d in 1..v.abs() as u32 {
            if xs.iter().any(|x| t.collision(*x, y - f64::from(d))) {
                self.vy = 0.0;
                return (-f64::from(d) - 2.0, true);
            }
        }
        (v, false)
    }

    /// Returns true only for the source's automatic press-away wall jump.
    pub fn step_airborne(&mut self, t: &Terrain, input: Input) -> bool {
        if self.movement.phase == Phase::Ground {
            self.movement.phase = if self.vy < 0.0 {
                Phase::Jump
            } else {
                Phase::Fall
            };
        }
        self.grounded = false;
        self.duck = false;
        if self.movement.phase == Phase::Wall {
            self.y += 1.0;
            let mut jumped = false;
            if input.horizontal == self.facing {
                self.movement.fall_count = 0;
                if t.collision(self.x, self.y) {
                    self.movement.phase = Phase::Ground;
                    adjust_floor(t, self.x, &mut self.y, self.vy, 100);
                } else {
                    let x = self.x + f64::from(self.facing) * 13.0;
                    let y = self.y - 30.0;
                    if !t.collision(x, y) || t.collision(x - f64::from(self.facing), y) {
                        self.movement.phase = Phase::Fall;
                    }
                }
            } else if input.horizontal == -self.facing {
                self.vx = f64::from(input.horizontal) * 6.0;
                if self.movement.can_jump {
                    self.vy = -12.0;
                    self.movement.phase = Phase::Jump;
                    self.movement.can_jump = false;
                    jumped = true;
                }
            } else {
                self.movement.fall_count += 1;
                if self.movement.fall_count >= 5 {
                    self.movement.phase = Phase::Fall;
                    self.facing = -self.facing;
                }
            }
            self.grounded = self.movement.phase == Phase::Ground;
            self.wall = if self.movement.phase == Phase::Wall {
                self.facing
            } else {
                0
            };
            return jumped;
        }
        let jumping = self.movement.phase == Phase::Jump;
        self.calculate_distance(t, jumping);
        self.vy = (self.vy + 1.0).min(12.0);
        let (dy, hit_ceiling) = if jumping && self.vy < 0.0 {
            self.air_ceiling(t)
        } else {
            (check_floor(t, self.x, self.y, self.vy), false)
        };
        self.y += dy;
        self.air_horizontal(input.horizontal);
        let wall_jump = self.air_walls(t);
        if wall_jump && input.horizontal == self.facing {
            self.movement.wall_count += 1;
            if self.movement.wall_count >= 3 {
                self.movement.phase = Phase::Wall;
                self.movement.wall_count = 0;
                self.movement.fall_count = 0;
                self.vx = 0.0;
                self.vy = 0.0;
                self.movement.can_jump = true;
                self.wall = self.facing;
                return false;
            }
        }
        if self.vy > 0.0 && !hit_ceiling {
            adjust_floor(t, self.support_x(), &mut self.y, self.vy, 100);
        }
        if on_ground(t, self.support_x(), self.y) {
            if !input.jump {
                self.movement.can_jump = true;
            }
            self.movement.phase = Phase::Ground;
            self.grounded = true;
        }
        self.wall = 0;
        false
    }
}
