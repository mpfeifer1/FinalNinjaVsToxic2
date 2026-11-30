use crate::{
    controller::{check_floor, on_ground},
    game::Terrain,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Drip,
    Fall,
    Splash,
}

#[derive(Clone, Debug, Default)]
pub struct Drip {
    pub state: State,
    pub age: u32,
    pub finish_after_splash: bool,
    pub removed: bool,
}

impl Drip {
    pub fn sprite(&self) -> (&'static str, u32) {
        (
            match self.state {
                State::Drip => "drip_drip",
                State::Fall => "drip_fall",
                State::Splash => "drip_splash",
            },
            self.age,
        )
    }

    pub fn step(&mut self, x: f64, y: &mut f64, start_y: f64, terrain: &Terrain) {
        if self.removed {
            return;
        }
        if self.state == State::Fall {
            *y += check_floor(terrain, x, *y + 33.0, 5.0);
            if on_ground(terrain, x, *y + 33.0) {
                self.state = State::Splash;
                self.age = 0;
            }
            return;
        }
        self.age += 1;
        if self.state == State::Drip && self.age == 23 {
            self.state = State::Fall;
            self.age = 0;
        } else if self.state == State::Splash && self.age == 19 {
            self.removed = self.finish_after_splash;
            if !self.removed {
                *y = start_y;
                self.state = State::Drip;
                self.age = 0;
            }
        }
    }
}
