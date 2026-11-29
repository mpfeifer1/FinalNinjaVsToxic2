//! Collision geometry translated from engine/Rect.as.

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Up,
    Right,
    Down,
    Left,
}

impl Side {
    pub fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn bounding_box(a: Point, b: Point) -> Self {
        Self::new(
            a.x.min(b.x),
            a.y.min(b.y),
            (a.x - b.x).abs(),
            (a.y - b.y).abs(),
        )
    }

    pub fn intersects_circle(&self, center: Point, radius: f64) -> bool {
        let mut x = center.x;
        let mut y = center.y;
        if x < self.x {
            x = self.x;
        }
        if x > self.x + self.width - 1.0 {
            x = self.x + self.width - 1.0;
        }
        if y < self.y {
            y = self.y;
        }
        if y > self.y + self.height - 1.0 {
            y = self.y + self.height - 1.0;
        }
        (center.x - x) * (center.x - x) + (center.y - y) * (center.y - y) < radius * radius
    }

    pub fn corners(&self) -> [Point; 4] {
        [
            Point {
                x: self.x,
                y: self.y,
            },
            Point {
                x: self.x + self.width - 1.0,
                y: self.y,
            },
            Point {
                x: self.x + self.width - 1.0,
                y: self.y + self.height - 1.0,
            },
            Point {
                x: self.x,
                y: self.y + self.height - 1.0,
            },
        ]
    }

    pub fn intersection(&self, other: &Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        // The original returns absolute dimensions even for disjoint rectangles.
        Self::new(
            x,
            y,
            (x - (self.x + self.width).min(other.x + other.width)).abs(),
            (y - (self.y + self.height).min(other.y + other.height)).abs(),
        )
    }

    pub fn intersects(&self, other: &Self) -> bool {
        !(self.x > other.x + (other.width - 1.0)
            || self.x + (self.width - 1.0) < other.x
            || self.y > other.y + (other.height - 1.0)
            || self.y + (self.height - 1.0) < other.y)
    }

    pub fn inside(&self, other: &Self) -> bool {
        self.x + (self.width - 1.0) < other.x + other.width
            && self.y + (self.height - 1.0) < other.y + other.height
            && self.x >= other.x
            && self.y >= other.y
    }

    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.x
            && point.y >= self.y
            && point.x < self.x + self.width
            && point.y < self.y + self.height
    }

    pub fn side_of(&self, point: Point) -> Side {
        let dx = point.x - (self.x + self.width * 0.5);
        let dy = point.y - (self.y + self.height * 0.5);
        if dx == 0.0 && dy == 0.0 {
            return Side::Right;
        }
        if dy.abs() < dx.abs() {
            return if dx > 0.0 { Side::Right } else { Side::Left };
        }
        if dy.abs() > dx.abs() {
            return if dy > 0.0 { Side::Down } else { Side::Up };
        }
        // Rect.sideOf assigns diagonal ties clockwise.
        match (dx >= 0.0, dy >= 0.0) {
            (true, false) => Side::Right,
            (true, true) => Side::Down,
            (false, true) => Side::Left,
            (false, false) => Side::Up,
        }
    }
}
