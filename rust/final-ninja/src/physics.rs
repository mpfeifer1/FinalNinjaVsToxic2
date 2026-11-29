//! Native translation of engine/Dot.as, Particle.as, and Spring.as.

use crate::geometry::Point;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dot {
    pub position: Point,
    pub initial: Point,
}

impl Dot {
    pub fn new(x: f64, y: f64) -> Self {
        let position = Point { x, y };
        Self {
            position,
            initial: position,
        }
    }

    pub fn mul(&mut self, scale: f64) {
        self.position.x *= scale;
        self.position.y *= scale;
    }

    pub fn pin(&mut self) {
        self.position = self.initial;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Particle {
    pub dot: Dot,
    pub previous: Point,
    pub temporary: Point,
}

impl Particle {
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            dot: Dot::new(x, y),
            previous: Point { x, y },
            temporary: Point { x, y },
        }
    }

    pub fn reverse(&mut self, factor: f64) {
        self.add_velocity(
            (self.previous.x - self.dot.position.x) * factor,
            (self.previous.y - self.dot.position.y) * factor,
        );
    }

    pub fn copy(&self) -> Self {
        let mut copy = Self::new(self.dot.position.x, self.dot.position.y);
        copy.previous = self.previous;
        copy
    }

    pub fn x_speed(&self) -> f64 {
        self.dot.position.x - self.previous.x
    }

    pub fn y_speed(&self) -> f64 {
        self.dot.position.y - self.previous.y
    }

    pub fn speed(&self) -> f64 {
        (self.x_speed() * self.x_speed() + self.y_speed() * self.y_speed()).sqrt()
    }

    pub fn set_position(&mut self, x: f64, y: f64) {
        *self = Self::new(x, y);
    }

    pub fn pin_to(&mut self, x: f64, y: f64) {
        self.set_position(x, y);
    }

    pub fn pin(&mut self) {
        self.dot.position = self.dot.initial;
        self.previous = self.dot.initial;
        self.temporary = self.dot.initial;
    }

    pub fn verlet(&mut self, acceleration_x: f64, acceleration_y: f64, damping: f64) {
        self.temporary = self.dot.position;
        self.dot.position.x += damping * self.x_speed() + acceleration_x;
        self.dot.position.y += damping * self.y_speed() + acceleration_y;
        self.previous = self.temporary;
    }

    pub fn add_velocity(&mut self, x: f64, y: f64) {
        self.previous.x -= x;
        self.previous.y -= y;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub rest_length: f64,
    pub stiffness: f64,
}

impl Spring {
    pub fn new(a: &Point, b: &Point) -> Self {
        Self {
            rest_length: distance(a, b),
            stiffness: 0.5,
        }
    }

    pub fn update(&self, a: &mut Point, b: &mut Point) {
        let vx = b.x - a.x;
        let vy = b.y - a.y;
        let length = (vx * vx + vy * vy).sqrt();
        let difference = if length > 0.0 {
            (length - self.rest_length) / length
        } else {
            0.0
        };
        let scale = difference * self.stiffness;
        let change_x = -vx * scale;
        let change_y = -vy * scale;
        a.x -= change_x;
        a.y -= change_y;
        b.x += change_x;
        b.y += change_y;
    }

    pub fn constrain_from_a(a: &Point, b: &mut Point, minimum: f64, maximum: f64) {
        constrain(a, b, minimum, maximum);
    }

    pub fn constrain_from_b(a: &mut Point, b: &Point, minimum: f64, maximum: f64) {
        constrain(b, a, minimum, maximum);
    }
}

fn distance(a: &Point, b: &Point) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    (dx * dx + dy * dy).sqrt()
}

fn constrain(anchor: &Point, moving: &mut Point, minimum: f64, maximum: f64) {
    let length = distance(anchor, moving);
    let target = if length < minimum {
        minimum
    } else if length > maximum {
        maximum
    } else {
        return;
    };
    let (dx, dy) = if length > 0.0 {
        (
            (moving.x - anchor.x) / length,
            (moving.y - anchor.y) / length,
        )
    } else {
        (0.0, 0.0)
    };
    moving.x = anchor.x + target * dx;
    moving.y = anchor.y + target * dy;
}
