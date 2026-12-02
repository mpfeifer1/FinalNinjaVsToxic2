use crate::game::Input;
use final_ninja::{
    game::{Rope, Shot, ShotKind, distance, point},
    geometry::Point,
};

pub const TICK_RATE: u32 = 30;

pub trait Terrain {
    fn solid(&self, position: Point) -> bool;

    fn surface_velocity(&self, _position: Point) -> Point {
        point(0.0, 0.0)
    }
}

pub struct Fighter {
    pub position: Point,
    pub velocity: Point,
    pub facing: i32,
    pub grounded: bool,
    pub wall: i32,
    pub moving: bool,
    pub cloaked: bool,
    pub duck: bool,
    pub ground_jump: bool,
    pub rope: Option<Rope>,
    pub hook: Option<Shot>,
    jump_strength: f64,
    forced_jump: u32,
    was_jump: bool,
    was_grapple: bool,
}

impl Fighter {
    pub fn new(position: Point, facing: i32) -> Self {
        Self {
            position,
            velocity: point(0.0, 0.0),
            facing,
            grounded: false,
            wall: 0,
            moving: false,
            cloaked: false,
            duck: false,
            ground_jump: false,
            rope: None,
            hook: None,
            jump_strength: 0.0,
            forced_jump: 0,
            was_jump: false,
            was_grapple: false,
        }
    }

    pub fn relocate(&mut self, position: Point, velocity: Point) {
        self.position = position;
        self.velocity = velocity;
        self.rope = None;
        self.hook = None;
        self.jump_strength = 0.0;
        self.forced_jump = 0;
        self.grounded = false;
        self.wall = 0;
        self.cloaked = false;
        self.duck = false;
        self.was_jump = false;
        self.was_grapple = false;
    }

    pub fn synchronize(&mut self, position: Point, velocity: Point, grounded: bool) {
        if distance(self.position, position) > 64.0 {
            self.relocate(position, velocity);
        } else {
            self.position = position;
            self.velocity = velocity;
        }
        self.grounded = grounded;
        if grounded {
            self.jump_strength = 0.0;
            self.forced_jump = 0;
        }
    }

    fn separate_from_new_terrain(&mut self, terrain: &impl Terrain) {
        if body_free_pose(terrain, self.position, self.duck) {
            return;
        }
        // A platform bomb can become solid around the player between ticks.
        let top = if self.duck { -0.99 } else { -20.99 };
        let offsets = (1..=42)
            .map(|d| point(0.0, -f64::from(d)))
            .chain((1..=32).flat_map(|d| [point(-f64::from(d), 0.0), point(f64::from(d), 0.0)]));
        for offset in offsets {
            let next = point(self.position.x + offset.x, self.position.y + offset.y);
            if !body_free_pose(terrain, next, self.duck) {
                continue;
            }
            let edge = if offset.y < 0.0 {
                [point(-10.99, top), point(0.0, top), point(10.99, top)]
            } else {
                let x = offset.x.signum() * 10.99;
                [
                    point(x, top),
                    point(x, (top + 20.99) * 0.5),
                    point(x, 20.99),
                ]
            };
            let clear_path = edge.into_iter().all(|p| {
                let start = point(self.position.x + p.x, self.position.y + p.y);
                let mut escaping = terrain.solid(start);
                let steps = offset.x.abs().max(offset.y.abs()) as u32;
                (1..=steps).all(|step| {
                    let t = f64::from(step) / f64::from(steps);
                    let solid =
                        terrain.solid(point(start.x + offset.x * t, start.y + offset.y * t));
                    let clear = !solid || escaping;
                    escaping &= solid;
                    clear
                })
            });
            if clear_path {
                self.position = next;
                self.grounded = false;
                return;
            }
        }
    }

    pub fn step(&mut self, terrain: &impl Terrain, mut input: Input, ninja: bool) {
        self.ground_jump = false;
        self.separate_from_new_terrain(terrain);
        input.grapple &= ninja;
        self.duck = input.down && self.grounded && self.rope.is_none() && !input.jump
            || self.duck && !body_free(terrain, self.position);
        self.cloaked = ninja
            && self.duck
            && input.down
            && input.horizontal == 0
            && !input.jump
            && !input.grapple
            && !input.fire
            && !input.bomb;
        if self.cloaked {
            input.horizontal = 0;
            input.jump = false;
        }
        if self.duck {
            input.jump = false;
        }
        self.moving = input.horizontal != 0 && !self.cloaked;
        if input.horizontal != 0 {
            self.facing = input.horizontal.signum();
        }
        if !input.grapple {
            self.rope = None;
            self.hook = None;
        } else if !self.was_grapple {
            let dx = input.aim.x - self.position.x;
            let dy = input.aim.y - self.position.y;
            let d = dx.hypot(dy);
            self.hook = Some(Shot {
                pos: self.position,
                velocity: if d > 0.01 {
                    point(dx / d * 32.0, dy / d * 32.0)
                } else {
                    point(f64::from(self.facing) * 32.0, 0.0)
                },
                kind: ShotKind::Hook,
                life: 75,
            });
        }
        self.was_grapple = input.grapple;
        if let Some(mut hook) = self.hook.take() {
            hook.life = hook.life.saturating_sub(1);
            let steps = hook.velocity.x.hypot(hook.velocity.y).ceil().max(1.0) as u32;
            let mut attached = false;
            for _ in 0..steps {
                let next = point(
                    hook.pos.x + hook.velocity.x / f64::from(steps),
                    hook.pos.y + hook.velocity.y / f64::from(steps),
                );
                if terrain.solid(next) {
                    self.rope = Some(Rope {
                        nodes: vec![hook.pos],
                        length: distance(hook.pos, self.position).clamp(35.0, 800.0),
                        speed: 3.0,
                    });
                    attached = true;
                    break;
                }
                hook.pos = next;
            }
            if !attached && hook.life > 0 && distance(hook.pos, self.position) < 800.0 {
                self.hook = Some(hook);
            }
        }
        let ceiling = !body_free_pose(
            terrain,
            point(self.position.x, self.position.y - 0.5),
            self.duck,
        );
        let wall = if !body_free_pose(
            terrain,
            point(self.position.x - 0.5, self.position.y),
            self.duck,
        ) {
            -1
        } else if !body_free_pose(
            terrain,
            point(self.position.x + 0.5, self.position.y),
            self.duck,
        ) {
            1
        } else {
            0
        };
        let rope_jump = self.rope.as_mut().is_some_and(|rope| {
            rope.control(
                self.position,
                final_ninja::game::Input {
                    horizontal: input.horizontal,
                    jump: input.jump,
                    down: input.down,
                    ..Default::default()
                },
                ceiling,
                self.grounded,
                wall,
            )
        });
        if rope_jump {
            self.rope = None;
        }
        if let Some(rope) = &self.rope {
            let mut previous = point(
                self.position.x - self.velocity.x,
                self.position.y - self.velocity.y,
            );
            rope.swing_input(
                self.position,
                &mut previous,
                input.horizontal,
                ceiling || wall != 0 || self.grounded,
            );
            self.velocity = point(self.position.x - previous.x, self.position.y - previous.y);
        } else if !self.cloaked && !rope_jump {
            self.velocity.x +=
                f64::from(input.horizontal.clamp(-1, 1)) * if self.duck { 2.0 } else { 7.5 };
        }
        let new_jump = input.jump && !self.was_jump;
        let wall_jump = !rope_jump
            && !self.grounded
            && self.wall != 0
            && (new_jump || input.horizontal == -self.wall);
        let starting_jump = !self.cloaked
            && self.rope.is_none()
            && (rope_jump || new_jump && self.grounded || wall_jump);
        if starting_jump {
            self.ground_jump = self.grounded;
            self.jump_strength = 5.8;
            self.forced_jump = 3;
            self.velocity.y = -self.jump_strength;
            self.jump_strength -= 0.7;
            if wall_jump {
                self.velocity.x = -f64::from(self.wall) * 12.0;
            }
            self.grounded = false;
        } else if !self.grounded
            && (self.forced_jump > 0 || input.jump)
            && self.jump_strength > 0.0
            && self.velocity.y <= 0.0
        {
            self.velocity.y -= self.jump_strength;
            self.jump_strength -= 0.7;
            self.forced_jump = self.forced_jump.saturating_sub(1);
        }
        self.was_jump = input.jump;
        self.velocity.x *= if self.rope.is_some() { 0.99 } else { 0.55 };
        if self.duck {
            self.velocity.x = self.velocity.x.clamp(-2.5, 2.5);
        }
        self.velocity.y = self.velocity.y
            * if self.wall != 0 && self.velocity.y > 0.0 {
                0.85
            } else {
                0.99
            }
            + 1.3;
        let mut position = self.position;
        let was_grounded = self.grounded;
        let surface = if was_grounded {
            terrain.surface_velocity(self.position)
        } else {
            point(0.0, 0.0)
        };
        let (mut grounded, wall, ceiling) = move_body(
            terrain,
            &mut position,
            point(self.velocity.x + surface.x, self.velocity.y + surface.y),
            was_grounded && self.velocity.y >= 0.0,
            self.duck,
        );
        if was_grounded && !grounded && self.velocity.y >= 0.0 {
            for drop in 1..=20 {
                let target = point(position.x, position.y + f64::from(drop));
                if !body_free_pose(terrain, target, self.duck) {
                    break;
                }
                if !body_free_pose(terrain, point(target.x, target.y + 0.5), self.duck) {
                    position = target;
                    grounded = true;
                    break;
                }
            }
        }
        self.grounded = grounded;
        self.wall = wall;
        if wall != 0 {
            self.velocity.x = 0.0;
        }
        if grounded || ceiling {
            self.velocity.y = 0.0;
            self.jump_strength = 0.0;
        }
        self.position = position;
        if let Some(mut rope) = self.rope.take() {
            constrain_rope(terrain, &mut rope, &mut self.position, &mut self.velocity);
            self.rope = Some(rope);
        }
    }
}

pub fn body_free(terrain: &impl Terrain, p: Point) -> bool {
    body_free_pose(terrain, p, false)
}

fn body_free_pose(terrain: &impl Terrain, p: Point, duck: bool) -> bool {
    let top = if duck { -0.99 } else { -20.99 };
    [-10.99, 0.0, 10.99].into_iter().all(|x| {
        [top, (top + 20.99) * 0.5, 20.99]
            .into_iter()
            .all(|y| !terrain.solid(point(p.x + x, p.y + y)))
    })
}

fn move_body(
    terrain: &impl Terrain,
    position: &mut Point,
    delta: Point,
    step_up: bool,
    duck: bool,
) -> (bool, i32, bool) {
    let steps = delta.x.abs().max(delta.y.abs()).ceil().max(1.0) as u32;
    let mut ground = false;
    let mut wall = 0;
    let mut ceiling = false;
    for _ in 0..steps {
        let next = point(position.x + delta.x / f64::from(steps), position.y);
        if body_free_pose(terrain, next, duck) {
            position.x = next.x;
        } else if delta.x != 0.0 {
            let rise = step_up
                .then(|| {
                    (1..=20).find(|rise| {
                        body_free_pose(terrain, point(next.x, next.y - f64::from(*rise)), duck)
                            && (1..=*rise).all(|y| {
                                body_free_pose(
                                    terrain,
                                    point(position.x, position.y - f64::from(y)),
                                    duck,
                                )
                            })
                    })
                })
                .flatten();
            if let Some(rise) = rise {
                position.x = next.x;
                position.y -= f64::from(rise);
            } else {
                wall = if delta.x < 0.0 { -1 } else { 1 };
            }
        }
        let next = point(position.x, position.y + delta.y / f64::from(steps));
        if body_free_pose(terrain, next, duck) {
            position.y = next.y;
        } else if delta.y >= 0.0 {
            ground = true;
        } else {
            ceiling = true;
        }
    }
    (ground, wall, ceiling)
}

fn ray(terrain: &impl Terrain, from: Point, to: Point) -> Option<Point> {
    let steps = distance(from, to).ceil().max(1.0) as u32;
    (1..=steps)
        .map(|i| {
            let t = f64::from(i) / f64::from(steps);
            point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t)
        })
        .find(|p| terrain.solid(*p))
}

fn constrain_rope(
    terrain: &impl Terrain,
    rope: &mut Rope,
    position: &mut Point,
    velocity: &mut Point,
) {
    while rope.nodes.len() > 1 {
        if ray(terrain, rope.nodes[rope.nodes.len() - 2], *position).is_none() {
            rope.nodes.pop();
        } else {
            break;
        }
    }
    let pivot = *rope.nodes.last().unwrap();
    if let Some(hit) = ray(terrain, pivot, *position)
        && rope.nodes.len() < 24
    {
        let x = hit.x.floor();
        let y = hit.y.floor();
        let mut left = x;
        let mut right = x;
        let mut top = y;
        let mut bottom = y;
        for _ in 0..800 {
            if !terrain.solid(point(left - 1.0, y)) {
                break;
            }
            left -= 1.0;
        }
        for _ in 0..800 {
            if !terrain.solid(point(right + 1.0, y)) {
                break;
            }
            right += 1.0;
        }
        for _ in 0..800 {
            if !terrain.solid(point(x, top - 1.0)) {
                break;
            }
            top -= 1.0;
        }
        for _ in 0..800 {
            if !terrain.solid(point(x, bottom + 1.0)) {
                break;
            }
            bottom += 1.0;
        }
        let mut corners = [
            point(left - 1.1, top - 1.1),
            point(right + 2.1, top - 1.1),
            point(right + 2.1, bottom + 2.1),
            point(left - 1.1, bottom + 2.1),
        ];
        corners.sort_by(|a, b| {
            (distance(pivot, *a) + distance(*a, *position))
                .total_cmp(&(distance(pivot, *b) + distance(*b, *position)))
        });
        if let Some(corner) = corners.into_iter().find(|p| {
            !terrain.solid(*p) && distance(pivot, *p) > 2.0 && ray(terrain, pivot, *p).is_none()
        }) {
            rope.nodes.push(corner);
        }
    }
    let used: f64 = rope.nodes.windows(2).map(|p| distance(p[0], p[1])).sum();
    let available = (rope.length - used).max(10.0);
    let pivot = *rope.nodes.last().unwrap();
    let d = distance(pivot, *position);
    if d > available {
        let nx = (position.x - pivot.x) / d;
        let ny = (position.y - pivot.y) / d;
        move_body(
            terrain,
            position,
            point(
                pivot.x + nx * available - position.x,
                pivot.y + ny * available - position.y,
            ),
            false,
            false,
        );
        let radial = (velocity.x * nx + velocity.y * ny).max(0.0);
        velocity.x -= radial * nx;
        velocity.y -= radial * ny;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ramp;
    impl Terrain for Ramp {
        fn solid(&self, p: Point) -> bool {
            p.y >= 640.0 - (p.x - 200.0).clamp(0.0, 200.0) * 0.5
        }
    }

    #[test]
    fn shared_controller_walks_up_pixel_slopes_without_tunneling_or_sticking() {
        let mut player = Fighter::new(point(160.0, 619.0), 1);
        player.grounded = true;
        for _ in 0..65 {
            player.step(
                &Ramp,
                Input {
                    horizontal: 1,
                    ..Default::default()
                },
                false,
            );
            assert!(body_free(&Ramp, player.position));
        }
        assert!(player.position.x > 450.0, "{:?}", player.position);
        assert!(player.position.y < 540.0, "{:?}", player.position);
        assert!(player.grounded);
    }

    struct Tunnel;
    impl Terrain for Tunnel {
        fn solid(&self, p: Point) -> bool {
            p.y >= 400.0 || (200.0..400.0).contains(&p.x) && p.y < 372.0
        }
    }

    #[test]
    fn newly_solid_platforms_cannot_push_the_player_through_a_low_ceiling() {
        struct Pinch;
        impl Terrain for Pinch {
            fn solid(&self, p: Point) -> bool {
                p.y >= 640.0
                    || (304.0..336.0).contains(&p.x) && p.y >= 626.0
                    || (240.0..400.0).contains(&p.x) && (596.0..598.0).contains(&p.y)
            }
        }
        let mut player = Fighter::new(point(320.0, 619.0), 1);
        player.grounded = true;
        assert!(!body_free(&Pinch, player.position));
        player.step(&Pinch, Input::default(), true);
        assert!(body_free(&Pinch, player.position));
        assert!(player.position.y >= 619.0);
        assert!((player.position.x - 320.0).abs() >= 26.0);
    }

    #[test]
    fn crouching_fits_low_passages_and_cannot_stand_inside_the_ceiling() {
        let mut player = Fighter::new(point(160.0, 379.0), 1);
        player.grounded = true;
        for _ in 0..15 {
            player.step(
                &Tunnel,
                Input {
                    horizontal: 1,
                    ..Default::default()
                },
                true,
            );
        }
        assert!(player.position.x < 190.0);
        let mut held_under_ceiling = false;
        for tick in 0..150 {
            player.step(
                &Tunnel,
                Input {
                    horizontal: 1,
                    down: tick < 60,
                    ..Default::default()
                },
                true,
            );
            assert!(body_free_pose(&Tunnel, player.position, player.duck));
            held_under_ceiling |= tick >= 60 && player.duck;
        }
        assert!(held_under_ceiling);
        assert!(player.position.x > 420.0);
        assert!(!player.duck);
    }

    struct Belt;
    impl Terrain for Belt {
        fn solid(&self, p: Point) -> bool {
            p.y >= 640.0
        }
        fn surface_velocity(&self, _p: Point) -> Point {
            point(3.0, 0.0)
        }
    }

    #[test]
    fn conveyor_motion_is_swept_by_the_shared_collider() {
        let mut player = Fighter::new(point(320.0, 619.0), 1);
        player.grounded = true;
        for _ in 0..30 {
            player.step(&Belt, Input::default(), false);
        }
        assert!((player.position.x - 410.0).abs() < 1e-8);
        assert!(player.grounded);
    }

    #[test]
    fn moving_platform_corrections_keep_jump_support_and_attached_ropes() {
        let mut player = Fighter::new(point(320.0, 618.0), 1);
        player.synchronize(point(323.0, 619.0), point(0.0, 0.0), true);
        player.step(
            &Belt,
            Input {
                jump: true,
                ..Default::default()
            },
            true,
        );
        assert!(player.ground_jump && player.velocity.y < 0.0);
        player.rope = Some(Rope {
            nodes: vec![point(400.0, 95.0)],
            length: 600.0,
            speed: 3.0,
        });
        player.synchronize(
            point(player.position.x + 3.0, player.position.y),
            player.velocity,
            false,
        );
        assert!(player.rope.is_some());
        assert!(player.velocity.y < 0.0);
    }

    struct Corner;
    impl Terrain for Corner {
        fn solid(&self, p: Point) -> bool {
            (128.0..192.0).contains(&p.x) && (128.0..256.0).contains(&p.y)
        }
    }

    #[test]
    fn rope_wraps_solid_corners_and_unwraps_when_the_path_is_clear() {
        let mut rope = Rope {
            nodes: vec![point(127.0, 128.0)],
            length: 400.0,
            speed: 3.0,
        };
        let mut position = point(240.0, 300.0);
        let mut velocity = point(0.0, 0.0);
        for _ in 0..4 {
            constrain_rope(&Corner, &mut rope, &mut position, &mut velocity);
        }
        assert!(rope.nodes.len() > 1);
        let mut path = rope.nodes.clone();
        path.push(position);
        assert!(
            path.windows(2).all(|p| ray(&Corner, p[0], p[1]).is_none()),
            "{path:?}"
        );
        position = point(90.0, 100.0);
        constrain_rope(&Corner, &mut rope, &mut position, &mut velocity);
        assert_eq!(rope.nodes.len(), 1);
    }
}
