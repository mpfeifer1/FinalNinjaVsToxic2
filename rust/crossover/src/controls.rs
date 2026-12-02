use crate::{catalog::Character, engine::Fighter, game::Input};
use final_ninja::{game::point, geometry::Point};

#[derive(Default)]
pub struct PointerGesture {
    pressed_at: Option<f64>,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct PointerAction {
    pub fire: bool,
    pub grapple: bool,
}

#[derive(Default)]
pub struct Controls {
    pub horizontal: [i32; 2],
    pub jump: [bool; 2],
    pub down: [bool; 2],
    pub mouse: PointerAction,
    pub aim: Point,
    pub mouse_down: bool,
    pub click: bool,
    pub right_mouse: bool,
    pub star: bool,
    pub hook: bool,
    pub bomb: bool,
    pub space_down: bool,
    pub alternate_bomb: bool,
    pub cycle: bool,
}

impl Controls {
    pub fn inputs(
        &self,
        character: Character,
        fighters: &[Fighter; 2],
        versus: bool,
    ) -> [Input; 2] {
        let mut inputs = [Input::default(); 2];
        for owner in 0..if versus { 2 } else { 1 } {
            let character = if versus {
                if owner == 0 {
                    Character::Ninja
                } else {
                    Character::Toxic
                }
            } else {
                character
            };
            let keyboard =
                !self.mouse_down && (character == Character::Fusion || !self.right_mouse);
            inputs[owner] = Input {
                horizontal: if versus {
                    self.horizontal[owner]
                } else {
                    (self.horizontal[0] + self.horizontal[1]).clamp(-1, 1)
                },
                jump: (if versus {
                    self.jump[owner]
                } else {
                    self.jump.iter().any(|v| *v)
                }) || !versus && character == Character::Ninja && self.space_down,
                down: if versus {
                    self.down[owner]
                } else {
                    self.down.iter().any(|v| *v)
                },
                fire: if character.ninja() {
                    self.mouse.fire || self.star
                } else {
                    !versus && (self.click || self.star)
                },
                bomb: character.bombs()
                    && (self.bomb || character == Character::Toxic && self.alternate_bomb),
                grapple: character.ninja()
                    && (self.mouse.grapple
                        || self.hook
                        || character == Character::Ninja && self.right_mouse),
                cycle: self.cycle,
                aim: if keyboard && (self.hook || self.star) {
                    point(
                        fighters[owner].position.x + f64::from(fighters[owner].facing) * 260.0,
                        fighters[owner].position.y - if self.hook { 420.0 } else { 0.0 },
                    )
                } else {
                    self.aim
                },
            };
        }
        inputs
    }
}

impl PointerGesture {
    pub fn update(
        &mut self,
        now: f64,
        pressed: bool,
        released: bool,
        down: bool,
        inside: bool,
    ) -> PointerAction {
        if pressed && inside {
            self.pressed_at = Some(now);
        }
        let Some(start) = self.pressed_at else {
            return PointerAction::default();
        };
        let held = now - start >= 0.12;
        if released {
            self.pressed_at = None;
            return PointerAction {
                fire: !held,
                grapple: false,
            };
        }
        if !down {
            self.pressed_at = None;
            return PointerAction::default();
        }
        PointerAction {
            fire: false,
            grapple: held,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighters() -> [Fighter; 2] {
        [
            Fighter::new(point(160.0, 619.0), 1),
            Fighter::new(point(1248.0, 619.0), -1),
        ]
    }

    #[test]
    fn versus_always_routes_mouse_to_ninja_and_space_to_toxic() {
        for character in Character::ALL {
            let controls = Controls {
                mouse: PointerAction {
                    fire: true,
                    grapple: false,
                },
                click: true,
                bomb: true,
                space_down: true,
                aim: point(500.0, 300.0),
                ..Default::default()
            };
            let input = controls.inputs(character, &fighters(), true);
            assert!(input[0].fire);
            assert!(!input[0].bomb);
            assert!(
                !input[0].jump,
                "Space belongs to Toxic, not Ninja's alternate jump"
            );
            assert_eq!(input[0].aim, controls.aim);
            assert!(input[1].bomb);
            assert!(
                !input[1].fire,
                "Ninja's mouse must not also throw Toxic's bomb"
            );
        }
    }

    #[test]
    fn versus_mouse_hold_and_reel_preserve_independent_movement() {
        let mut controls = Controls {
            mouse: PointerAction {
                fire: false,
                grapple: true,
            },
            horizontal: [1, -1],
            jump: [true, false],
            down: [false, true],
            aim: point(500.0, 100.0),
            ..Default::default()
        };
        let input = controls.inputs(Character::Ninja, &fighters(), true);
        assert!(input[0].grapple && input[0].jump && !input[0].down);
        assert!(!input[1].grapple && !input[1].jump && input[1].down);
        assert_eq!((input[0].horizontal, input[1].horizontal), (1, -1));
        controls.jump[0] = false;
        controls.down[0] = true;
        let input = controls.inputs(Character::Ninja, &fighters(), true);
        assert!(input[0].grapple && input[0].down && !input[0].jump);
        controls.mouse.grapple = false;
        assert!(!controls.inputs(Character::Ninja, &fighters(), true)[0].grapple);
    }

    #[test]
    fn primary_weapon_controls_are_shared_between_solo_and_versus() {
        for character in [Character::Ninja, Character::Toxic] {
            for grapple in [false, true] {
                let controls = Controls {
                    mouse: PointerAction {
                        fire: !grapple,
                        grapple,
                    },
                    bomb: true,
                    aim: point(700.0, 200.0),
                    ..Default::default()
                };
                let solo = controls.inputs(character, &fighters(), false)[0];
                let versus = controls.inputs(Character::Ninja, &fighters(), true)
                    [usize::from(character == Character::Toxic)];
                assert_eq!(
                    (solo.fire, solo.grapple, solo.bomb, solo.aim),
                    (versus.fire, versus.grapple, versus.bomb, versus.aim)
                );
            }
        }
    }

    #[test]
    fn tap_fires_once_on_release_but_holding_only_grapples() {
        let mut mouse = PointerGesture::default();
        assert_eq!(
            mouse.update(1.0, true, false, true, true),
            PointerAction::default()
        );
        assert_eq!(
            mouse.update(1.05, false, true, false, true),
            PointerAction {
                fire: true,
                grapple: false
            }
        );
        assert_eq!(
            mouse.update(1.07, false, false, false, true),
            PointerAction::default()
        );
        mouse.update(2.0, true, false, true, true);
        assert_eq!(
            mouse.update(2.15, false, false, true, true),
            PointerAction {
                fire: false,
                grapple: true
            }
        );
        assert_eq!(
            mouse.update(2.3, false, true, false, true),
            PointerAction::default()
        );
    }

    #[test]
    fn menu_clicks_cannot_fire_or_attach_a_rope() {
        let mut mouse = PointerGesture::default();
        mouse.update(1.0, true, false, true, false);
        assert_eq!(
            mouse.update(1.2, false, false, true, true),
            PointerAction::default()
        );
        assert_eq!(
            mouse.update(1.3, false, true, false, true),
            PointerAction::default()
        );
    }
}
