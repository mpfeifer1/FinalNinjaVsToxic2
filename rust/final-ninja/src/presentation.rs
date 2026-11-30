use crate::geometry::Point;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bonuses {
    pub stealth: u32,
    pub dodger: u32,
    pub buddha: u32,
    pub cream: u32,
}

impl Bonuses {
    pub fn total(self) -> u32 {
        self.stealth + self.dodger + self.buddha + self.cream
    }

    /// score_counter_clip_479.frame20 chains six ScoreTicker instances.
    pub fn counters(self, tick: usize, level: u32, total: u32) -> [u32; 6] {
        let mut remaining = tick.saturating_sub(19) as u32;
        let mut values = [0; 6];
        for (index, (value, increment)) in [
            (self.stealth, 200),
            (self.dodger, 200),
            (self.buddha, 2000),
            (self.cream, 200),
            (level, 500),
            (total, 1000),
        ]
        .into_iter()
        .enumerate()
        {
            values[index] = value.min(remaining.saturating_mul(increment));
            remaining = remaining.saturating_sub(value.div_ceil(increment).max(1));
        }
        values
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WallSlide {
    pub alpha: [f64; 2],
    pub position: Point,
}

#[derive(Clone, Debug, Default)]
pub struct Tutorial {
    pub text: String,
    pub visible: bool,
    pub tick: usize,
}

impl Tutorial {
    pub fn step(&mut self, text: Option<&str>) {
        let visible = text.is_some();
        if visible != self.visible || text.is_some_and(|text| text != self.text) {
            self.tick = 0;
            self.visible = visible;
            if let Some(text) = text {
                self.text = text.into();
            }
        } else {
            self.tick += 1;
        }
    }
}

impl WallSlide {
    pub fn step(&mut self, side: i32, registration: Point) {
        if side != 0 {
            let index = usize::from(side > 0);
            // updateAnimState runs for both the body and its stealth mask.
            self.alpha[index] = (self.alpha[index] + 0.2).min(1.0);
            self.alpha[1 - index] = 0.0;
            self.position = registration;
        } else {
            self.alpha = self.alpha.map(|alpha| (alpha - 0.1).max(0.0));
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Car {
    pub position: Point,
    pub speed: f64,
    pub alternate: bool,
}

pub struct Traffic {
    pub cars: [Car; 8],
    random: u64,
}

impl Traffic {
    pub fn new(seed: u64) -> Self {
        let mut traffic = Self {
            cars: [Car::default(); 8],
            random: seed.max(1),
        };
        for index in 0..8 {
            traffic.cars[index] = Car {
                position: Point {
                    x: traffic.random() * 550.0,
                    y: 150.0 + traffic.random() * 200.0,
                },
                speed: (2.0 + (traffic.random() * 2.0).floor())
                    * if traffic.random() >= 0.5 { 1.0 } else { -1.0 },
                alternate: traffic.random() >= 0.5,
            };
        }
        traffic
    }

    fn random(&mut self) -> f64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn step(&mut self) {
        for index in 0..8 {
            let car = &mut self.cars[index];
            car.position.x -= car.speed;
            if car.position.x < -10.0 || car.position.x > 560.0 {
                car.position.x = if car.position.x < -10.0 { 555.0 } else { -5.0 };
                let y = 150.0 + self.random() * 200.0;
                self.cars[index].position.y = y;
            }
        }
    }
}

/// Player.scrolling updates virtual_canvas_x only while a horizontal key is held.
#[derive(Clone, Copy, Debug)]
pub struct Parallax {
    pub virtual_x: f64,
    camera_x: f64,
}

impl Parallax {
    pub fn new(camera_x: f64) -> Self {
        Self {
            virtual_x: -camera_x,
            camera_x,
        }
    }

    pub fn step(&mut self, camera_x: f64, horizontal: bool) {
        if horizontal {
            self.virtual_x -= camera_x - self.camera_x;
        }
        self.camera_x = camera_x;
    }

    pub fn offsets(self) -> [f64; 2] {
        [0.05, 0.1].map(|speed| {
            let x = (self.virtual_x * speed).trunc();
            if x > 0.0 {
                x - 550.0
            } else if x < -550.0 {
                x + 550.0
            } else {
                x
            }
        })
    }
}

/// Every original decorative sprite fits within a two-cell overhang.
pub fn visible_cells(
    camera: Point,
    width: usize,
    height: usize,
) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
    let x = (camera.x / 64.0).floor().max(0.0) as usize;
    let y = (camera.y / 64.0).floor().max(0.0) as usize;
    (
        x.saturating_sub(2)..(x + 11).min(width),
        y.saturating_sub(2)..(y + 9).min(height),
    )
}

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
    pub parallax: Parallax,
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
            parallax: Parallax::new(camera.x),
        }
    }
    pub fn advance(&mut self, player: Point, camera_target: Point) {
        self.advance_with_input(player, camera_target, false);
    }
    pub fn advance_with_input(&mut self, player: Point, camera_target: Point, horizontal: bool) {
        self.previous = self.current;
        self.current = Pose {
            player,
            camera: scroll_step(self.current.camera, camera_target),
        };
        self.parallax.step(self.current.camera.x, horizontal);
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
