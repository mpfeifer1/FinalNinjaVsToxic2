use crate::geometry::Point;

pub fn electric_arcs(blocked: [bool; 4]) -> Vec<(&'static str, Point, f64)> {
    let mut arcs = Vec::new();
    let positions = [
        Point { x: 0.0, y: 0.0 },
        Point { x: 63.0, y: 0.0 },
        Point { x: 63.0, y: 63.0 },
        Point { x: 0.0, y: 63.0 },
    ];
    for side in 0..4 {
        let rotation = [0.0, 90.0, 180.0, -90.0][side];
        if !blocked[side] {
            arcs.push(("ElectricStraightMC", positions[side], rotation));
        }
    }
    for side in 0..4 {
        let rotation = [0.0, 90.0, 180.0, -90.0][side];
        if !blocked[side] && !blocked[(side + 3) % 4] {
            arcs.push(("ElectricCornerMC", positions[side], rotation));
        }
    }
    arcs
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub player: Point,
    pub camera: Point,
}

pub struct Presentation {
    previous: Pose,
    current: Pose,
}

#[derive(Clone, Copy, Debug)]
pub struct StealthAppearance {
    pub camouflage: f64,
    pub outline: f64,
    pub eyes: f64,
}

impl Default for StealthAppearance {
    fn default() -> Self {
        Self {
            camouflage: 1.0,
            outline: 0.0,
            eyes: 0.0,
        }
    }
}

impl StealthAppearance {
    pub fn body_alpha(&self, cloaked: bool) -> f64 {
        if cloaked { 1.0 - self.camouflage } else { 1.0 }
    }
    pub fn step(&mut self, cloaked: bool) {
        self.camouflage = (self.camouflage + if cloaked { 0.1 } else { -0.02 }).clamp(0.0, 1.0);
        self.outline = (self.outline + if cloaked { 0.2 } else { -0.2 }).clamp(0.0, 1.0);
        self.eyes = if cloaked {
            (self.eyes + 0.2).min(1.0)
        } else {
            0.0
        };
    }
}

/// Positive camera coordinates are the negation of Flash's canvas translation.
pub fn scroll_step(current: Point, target: Point) -> Point {
    let axis = |current: f64, target: f64| current - ((current - target) * 0.2 + 0.5).floor();
    Point {
        x: axis(current.x, target.x),
        y: axis(current.y, target.y),
    }
}

pub fn player_registration(pos: Point) -> Point {
    Point {
        x: (pos.x + 0.1).trunc(),
        y: (pos.y + 0.1).trunc() + 21.0,
    }
}

pub fn mine_layers(direction: i32) -> [(&'static str, f64); 2] {
    [
        ("SpiderBallMC", 0.0),
        (
            "SpiderMC",
            [0.0, 90.0, 180.0, -90.0][direction.rem_euclid(4) as usize],
        ),
    ]
}

impl Presentation {
    pub fn new(player: Point, camera: Point) -> Self {
        let pose = Pose { player, camera };
        Self {
            previous: pose,
            current: pose,
        }
    }
    pub fn advance(&mut self, player: Point, camera_target: Point) {
        self.previous = self.current;
        self.current = Pose {
            player,
            camera: scroll_step(self.current.camera, camera_target),
        };
    }
    pub fn snap(&mut self) {
        self.previous = self.current;
    }
    pub fn sample(&self, fraction: f64) -> Pose {
        let fraction = fraction.clamp(0.0, 1.0);
        let lerp = |a: Point, b: Point| Point {
            x: a.x + (b.x - a.x) * fraction,
            y: a.y + (b.y - a.y) * fraction,
        };
        Pose {
            player: lerp(self.previous.player, self.current.player),
            camera: lerp(self.previous.camera, self.current.camera),
        }
    }
}
