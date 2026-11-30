use crate::{
    bomb::{BasicBomb, Boundaries, CollisionWorld, Direction},
    controller::{adjust_floor, check_floor, on_ground},
    game::Terrain,
};

pub const BOUNDARIES: Boundaries = Boundaries {
    left: -9.0,
    right: 9.0,
    top: -18.0,
    bottom: 0.0,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    #[default]
    Start = 0,
    Walk = 3,
    Jump = 4,
    Fall = 5,
}

#[derive(Clone, Debug)]
pub struct Walker {
    pub state: State,
    pub start_direction: Direction,
}

impl Default for Walker {
    fn default() -> Self {
        Self {
            state: State::Start,
            start_direction: Direction::Right,
        }
    }
}

impl Walker {
    pub fn launch(body: &mut BasicBomb, direction: Direction) -> Self {
        let direction = body.direction.unwrap_or(direction);
        body.direction = Some(direction);
        let mut walker = Self {
            state: State::Start,
            start_direction: direction,
        };
        if body.vx == 0.0 && body.vy == 0.0 {
            body.vx = if direction == Direction::Left {
                -2.0
            } else {
                2.0
            };
            walker.state = State::Walk;
        }
        walker
    }

    pub fn jump(&mut self, body: &mut BasicBomb, terrain: &Terrain) {
        if on_ground(terrain, body.x, body.y) {
            body.vy = -12.0;
            self.state = State::Jump;
        }
    }

    pub fn step(&mut self, body: &mut BasicBomb, terrain: &Terrain) {
        match self.state {
            State::Start => {
                body.step_platform(terrain);
                if on_ground(terrain, body.x, body.y) {
                    body.direction = Some(self.start_direction);
                    body.vx = if self.start_direction == Direction::Left {
                        -2.0
                    } else {
                        2.0
                    };
                    self.state = State::Walk;
                }
            }
            State::Walk => {
                let trailing = if body.direction == Some(Direction::Left) {
                    BOUNDARIES.right
                } else {
                    BOUNDARIES.left
                };
                body.x += check_walls(body, terrain);
                adjust_floor(terrain, body.x, &mut body.y, body.vy, 16);
                if let Some(mut speed) = terrain.conveyor_speed(body) {
                    if speed > 0.0 && speed > body.vx {
                        speed -= body.vx;
                    } else if speed < 0.0 && speed < body.vx {
                        speed = -(speed.abs() - body.vx.abs());
                    }
                    let direction = speed.signum();
                    let boundary = if speed > 0.0 { 9.0 } else { -9.0 };
                    let distance = (0..speed.abs().ceil() as u32)
                        .find(|distance| {
                            [-6.0, -12.0, -18.0].iter().any(|dy| {
                                terrain.collision(
                                    body.x + boundary + direction * f64::from(*distance),
                                    body.y + dy,
                                )
                            })
                        })
                        .map_or(speed, |distance| direction * f64::from(distance));
                    body.x += distance;
                }
                if !on_ground(terrain, body.x + trailing, body.y) {
                    body.vy = 0.0;
                    self.state = State::Fall;
                }
            }
            State::Fall => {
                body.vy = (body.vy + 1.0).min(6.0);
                body.y += check_floor(terrain, body.x, body.y, body.vy);
                adjust_floor(terrain, body.x, &mut body.y, body.vy, 16);
                if on_ground(terrain, body.x, body.y) {
                    self.state = State::Walk;
                }
            }
            State::Jump => {
                body.vy = (body.vy + 1.0).min(6.0);
                body.y += if body.vy < 0.0 {
                    let speed = (body.vy + 0.5).floor().abs();
                    -(1..=speed as u32)
                        .find(|distance| {
                            terrain.collision(body.x, body.y - 18.0 - f64::from(*distance))
                        })
                        .map_or(speed, f64::from)
                } else {
                    check_floor(terrain, body.x, body.y, body.vy)
                };
                body.x += check_walls(body, terrain);
                if on_ground(terrain, body.x, body.y) {
                    self.state = State::Walk;
                }
            }
        }
    }
}

fn check_walls(body: &mut BasicBomb, terrain: &Terrain) -> f64 {
    let velocity = body.vx;
    if velocity == 0.0 {
        return 0.0;
    }
    let direction = velocity.signum();
    let blocked = |dx| {
        [-6.0, -12.0, -18.0]
            .iter()
            .any(|dy| terrain.collision(body.x + direction * 9.0 + dx, body.y + dy))
    };
    if !blocked(velocity) {
        return velocity;
    }
    for correction in 1..=2 {
        let distance = velocity - direction * f64::from(correction);
        if !blocked(distance) {
            body.direction = Some(if direction < 0.0 {
                Direction::Right
            } else {
                Direction::Left
            });
            body.vx = -body.vx;
            return distance;
        }
    }
    0.0
}
