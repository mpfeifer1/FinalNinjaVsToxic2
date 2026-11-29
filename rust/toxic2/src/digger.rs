//! DiggerBomb's stopped direction selector contains a separately playing blink clip.
use crate::bomb::{BasicBomb, CollisionWorld, Direction};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Attachment {
    #[default]
    Normal,
    Left,
    Right,
    Up,
    Down,
}

impl Attachment {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }

    pub fn direction(self) -> (f64, f64) {
        match self {
            Self::Left => (-1.0, 0.0),
            Self::Right => (1.0, 0.0),
            Self::Up => (0.0, -1.0),
            Self::Down => (0.0, 1.0),
            Self::Normal => (0.0, 0.0),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DiggerAnimation {
    pub attachment: Attachment,
    pub age: u32,
}

impl DiggerAnimation {
    pub fn placed() -> Self {
        Self {
            attachment: Attachment::Down,
            age: 0,
        }
    }

    pub fn step<W: CollisionWorld>(&mut self, body: &mut BasicBomb, world: &W) {
        self.age += 1;
        if body.vx != 0.0 || body.vy != 0.0 {
            body.landed = false;
            let mut hit = false;
            let vx = body.vx;
            let vy = body.vy;
            for (horizontal, speed) in [(true, vx), (false, vy)] {
                if speed == 0.0 {
                    continue;
                }
                let sign = speed.signum();
                let boundary = if horizontal {
                    if sign > 0.0 {
                        body.boundaries.right
                    } else {
                        body.boundaries.left
                    }
                } else if sign > 0.0 {
                    body.boundaries.bottom
                } else {
                    body.boundaries.top
                };
                let offsets: &[i32] = if !horizontal && sign > 0.0 {
                    &[-8, -6, -4, -2, 0, 2, 4, 6, 8, 10]
                } else {
                    &[-10, -8, -6, -4, -2, 0, 2, 4, 6, 8]
                };
                let distance = (0..speed.abs().ceil() as u32).find(|d| {
                    offsets.iter().any(|offset| {
                        let along = boundary + sign * f64::from(*d);
                        let offset = f64::from(*offset);
                        if horizontal {
                            world.scenery_collision(body.x + along, body.y + offset)
                        } else {
                            world.scenery_collision(body.x + offset, body.y + along)
                        }
                    })
                });
                let movement = distance.map_or(speed, |d| sign * f64::from(d));
                if horizontal {
                    body.x += movement;
                    if distance.is_some() {
                        body.vx = -speed;
                        body.direction = Some(if speed > 0.0 {
                            Direction::Left
                        } else {
                            Direction::Right
                        });
                    }
                } else {
                    body.y += movement;
                    if distance.is_some() {
                        body.vy = -speed;
                        body.landed = true;
                    }
                }
                hit |= distance.is_some();
            }
            if hit {
                // checkHitWall resolves corners in this order, not movement order.
                for (attachment, x, y) in [
                    (Attachment::Left, body.x + body.boundaries.left, body.y),
                    (Attachment::Right, body.x + body.boundaries.right, body.y),
                    (Attachment::Down, body.x, body.y + body.boundaries.bottom),
                    (Attachment::Up, body.x, body.y + body.boundaries.top),
                    (
                        Attachment::Left,
                        body.x + body.boundaries.left - 2.0,
                        body.y,
                    ),
                    (
                        Attachment::Right,
                        body.x + body.boundaries.right + 2.0,
                        body.y,
                    ),
                    (
                        Attachment::Down,
                        body.x,
                        body.y + body.boundaries.bottom + 2.0,
                    ),
                    (Attachment::Up, body.x, body.y + body.boundaries.top - 2.0),
                ] {
                    if world.scenery_collision(x, y) {
                        if self.attachment != attachment {
                            self.attachment = attachment;
                            self.age = 1;
                        }
                        body.vx = 0.0;
                        body.vy = 0.0;
                        break;
                    }
                }
            } else {
                body.vx *= 0.92;
                body.vy = body.vy * 0.92 + 1.0;
                if body.vx.abs() < 0.01 {
                    body.vx = 0.0;
                }
            }
        }
        let bottom = body.y + body.boundaries.bottom;
        if (world.scenery_collision(body.x, bottom)
            && !world.scenery_collision(body.x, bottom - 1.0))
            || (body.vx == 0.0 && body.vy == 0.0)
        {
            body.previous_conveyor = body.on_conveyor;
            body.on_conveyor = false;
            if let Some(speed) = world.conveyor_speed(body) {
                body.conveyor(speed, world);
            }
            if !body.on_conveyor && body.previous_conveyor {
                body.vx = 0.0;
            }
        }
    }
}
