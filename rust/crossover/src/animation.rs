#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Clip {
    #[default]
    Idle,
    Run,
    Jump,
    Fall,
    WallSlide,
    WallJump,
    Swing,
    Climb,
    Shuriken,
    Bomb,
    StealthEnter,
    Stealth,
    StealthExit,
    Hurt,
    Death,
    Land,
    Victory,
}

impl Clip {
    pub fn row(self) -> u32 {
        match self {
            Self::Idle => 0,
            Self::Run => 1,
            Self::Jump => 2,
            Self::Fall => 3,
            Self::WallSlide => 4,
            Self::WallJump => 5,
            Self::Swing => 6,
            Self::Climb => 7,
            Self::Shuriken => 8,
            Self::Bomb => 9,
            Self::StealthEnter | Self::StealthExit => 10,
            Self::Stealth => 11,
            Self::Hurt => 12,
            Self::Death => 13,
            Self::Land => 14,
            Self::Victory => 15,
        }
    }

    fn fps(self) -> f64 {
        match self {
            Self::Idle | Self::WallSlide | Self::Stealth => 8.0,
            Self::Death => 10.0,
            _ => 16.0,
        }
    }

    fn looping(self) -> bool {
        matches!(
            self,
            Self::Idle
                | Self::Run
                | Self::Fall
                | Self::WallSlide
                | Self::Swing
                | Self::Climb
                | Self::Stealth
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub grounded: bool,
    pub moving: bool,
    pub vertical: f64,
    pub wall: i32,
    pub rope: bool,
    pub reeling: bool,
    pub cloaked: bool,
    pub duck: bool,
    pub health: i32,
    pub complete: bool,
}

#[derive(Default)]
pub struct Animator {
    pub clip: Clip,
    elapsed: f64,
    previous: Option<Motion>,
    action: Option<Clip>,
}

impl Animator {
    pub fn trigger(&mut self, action: Clip) {
        self.action = Some(action);
    }

    pub fn advance(&mut self, seconds: f64) {
        self.elapsed += seconds;
    }

    pub fn frame(&self) -> [u32; 2] {
        let count = if self.clip == Clip::Fall { 4 } else { 8 };
        let n = (self.elapsed * self.clip.fps()) as u32;
        let col = if self.clip.looping() {
            n % count
        } else {
            n.min(count - 1)
        };
        [
            if self.clip == Clip::StealthExit {
                7 - col
            } else {
                col
            },
            self.clip.row(),
        ]
    }

    pub fn update(&mut self, motion: Motion, seconds: f64) {
        let previous = self.previous.unwrap_or(motion);
        let action = self.action.take();
        let locked = matches!(
            self.clip,
            Clip::Hurt
                | Clip::WallJump
                | Clip::Land
                | Clip::Shuriken
                | Clip::Bomb
                | Clip::StealthEnter
                | Clip::StealthExit
        ) && self.elapsed < 8.0 / self.clip.fps()
            && (self.clip != Clip::Land || motion.grounded);
        let next = if motion.health <= 0 {
            Clip::Death
        } else if motion.complete {
            Clip::Victory
        } else if motion.health < previous.health {
            Clip::Hurt
        } else if !motion.grounded
            && previous.wall != 0
            && motion.wall == 0
            && motion.vertical < -2.0
        {
            Clip::WallJump
        } else if motion.cloaked && !previous.cloaked {
            Clip::StealthEnter
        } else if !motion.cloaked && previous.cloaked {
            Clip::StealthExit
        } else if let Some(action) = action {
            action
        } else if locked {
            self.clip
        } else if motion.rope {
            if motion.reeling {
                Clip::Climb
            } else {
                Clip::Swing
            }
        } else if !motion.grounded && motion.wall != 0 {
            Clip::WallSlide
        } else if motion.cloaked || motion.duck {
            Clip::Stealth
        } else if !motion.grounded {
            if motion.vertical < -0.5 {
                Clip::Jump
            } else {
                Clip::Fall
            }
        } else if !previous.grounded {
            Clip::Land
        } else if motion.moving {
            Clip::Run
        } else {
            Clip::Idle
        };
        if next != self.clip || action.is_some_and(|a| a == next) {
            self.clip = next;
            self.elapsed = 0.0;
        }
        self.previous = Some(motion);
        self.advance(seconds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alive() -> Motion {
        Motion {
            health: 3,
            grounded: true,
            ..Motion::default()
        }
    }

    #[test]
    fn movement_uses_distinct_air_wall_and_rope_animations() {
        let mut a = Animator::default();
        for (motion, clip) in [
            (
                Motion {
                    moving: true,
                    ..alive()
                },
                Clip::Run,
            ),
            (
                Motion {
                    grounded: false,
                    vertical: -8.0,
                    ..alive()
                },
                Clip::Jump,
            ),
            (
                Motion {
                    grounded: false,
                    vertical: 3.0,
                    ..alive()
                },
                Clip::Fall,
            ),
            (
                Motion {
                    grounded: false,
                    wall: 1,
                    ..alive()
                },
                Clip::WallSlide,
            ),
            (
                Motion {
                    grounded: false,
                    vertical: -10.0,
                    ..alive()
                },
                Clip::WallJump,
            ),
        ] {
            a.update(motion, 0.04);
            assert_eq!(a.clip, clip);
        }
        a.advance(1.0);
        a.update(
            Motion {
                grounded: false,
                rope: true,
                ..alive()
            },
            0.04,
        );
        assert_eq!(a.clip, Clip::Swing);
        a.update(
            Motion {
                grounded: false,
                rope: true,
                reeling: true,
                ..alive()
            },
            0.04,
        );
        assert_eq!(a.clip, Clip::Climb);
    }

    #[test]
    fn death_plays_once_and_holds_the_collapsed_frame() {
        let mut a = Animator::default();
        a.update(alive(), 0.04);
        a.update(
            Motion {
                health: 0,
                ..alive()
            },
            0.04,
        );
        assert_eq!(a.frame(), [0, Clip::Death.row()]);
        a.advance(0.35);
        assert!((3..=4).contains(&a.frame()[0]));
        a.advance(10.0);
        assert_eq!(a.frame(), [7, Clip::Death.row()]);
    }

    #[test]
    fn stealth_transitions_actions_and_damage_are_not_idle_reskins() {
        let mut a = Animator::default();
        a.update(alive(), 0.04);
        let hidden = Motion {
            cloaked: true,
            ..alive()
        };
        a.update(hidden, 0.04);
        assert_eq!(a.clip, Clip::StealthEnter);
        a.advance(1.0);
        a.update(hidden, 0.04);
        assert_eq!(a.clip, Clip::Stealth);
        a.update(alive(), 0.04);
        assert_eq!(a.clip, Clip::StealthExit);
        assert_eq!(a.frame()[0], 7);
        a.trigger(Clip::Bomb);
        a.update(alive(), 0.04);
        assert_eq!(a.clip, Clip::Bomb);
        a.update(
            Motion {
                health: 2,
                ..alive()
            },
            0.04,
        );
        assert_eq!(a.clip, Clip::Hurt);
        a.advance(1.0);
        a.update(
            Motion {
                health: 2,
                complete: true,
                ..alive()
            },
            0.04,
        );
        assert_eq!(a.clip, Clip::Victory);
    }
}
