use crate::animation::{Animator, Clip, Motion};
use crate::catalog::{self, ARENAS, CAMPAIGN, Character, Layout, Selection};
use crate::engine::{Fighter, TICK_RATE, Terrain};
use final_ninja::{
    game::{self as ninja, Game as Ninja, ShotKind, distance, point},
    geometry::Point,
    level::Level,
};
use std::{fs, path::Path};
use toxic2::{assets::Assets, game as toxic};

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub horizontal: i32,
    pub jump: bool,
    pub down: bool,
    pub fire: bool,
    pub bomb: bool,
    pub grapple: bool,
    pub cycle: bool,
    pub aim: Point,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Dead,
    Complete,
    Secret,
    Winner(usize),
    Draw,
}

pub enum World {
    Ninja(Box<Ninja>),
    Toxic(Box<toxic::Game>),
}

impl World {
    pub fn position(&self) -> Point {
        match self {
            Self::Ninja(g) => g.player.pos,
            Self::Toxic(g) => point(g.player.x, g.player.y - 21.0),
        }
    }

    pub fn health(&self) -> i32 {
        match self {
            Self::Ninja(g) => g.player.health,
            Self::Toxic(g) => i32::from(g.player.health),
        }
    }

    pub fn facing(&self) -> i32 {
        match self {
            Self::Ninja(g) => g.player.facing,
            Self::Toxic(g) => i32::from(g.player.facing),
        }
    }

    pub fn grounded(&self) -> bool {
        match self {
            Self::Ninja(g) => g.player.grounded,
            Self::Toxic(g) => g.player.grounded,
        }
    }

    pub fn moving(&self) -> bool {
        match self {
            Self::Ninja(g) => g.player.running,
            Self::Toxic(g) => g.player.vx.abs() > 0.5,
        }
    }

    pub fn immune(&self) -> bool {
        self.immunity() > 0
    }

    fn immunity(&self) -> u32 {
        match self {
            Self::Ninja(g) => g.player.immunity,
            Self::Toxic(g) => g.player.invulnerable,
        }
    }

    fn controls_locked(&self) -> bool {
        match self {
            Self::Ninja(g) => g.status != ninja::Status::Playing,
            Self::Toxic(g) => g.crossover_controls_locked(),
        }
    }

    pub fn size(&self) -> Point {
        match self {
            Self::Ninja(g) => point(g.map.width as f64 * 64.0, g.map.height as f64 * 64.0),
            Self::Toxic(g) => point(g.terrain.width as f64, g.terrain.height as f64),
        }
    }

    pub fn solid(&self, p: Point) -> bool {
        let size = self.size();
        if p.x < 0.0 || p.y < 0.0 || p.x >= size.x {
            return true;
        }
        match self {
            Self::Ninja(g) => g.map.solid(p.x, p.y),
            Self::Toxic(g) => {
                p.x < 0.0
                    || p.y < 0.0
                    || p.x >= g.terrain.width as f64
                    || g.terrain.collision(p.x, p.y)
            }
        }
    }

    pub fn hurt(&mut self) {
        match self {
            Self::Ninja(g) => g.hurt(),
            Self::Toxic(g) => {
                if g.player.invulnerable == 0 && g.player.health > 0 {
                    g.player.health -= 1;
                    g.player.invulnerable = 60;
                    g.sounds.push("hit");
                }
            }
        }
    }

    #[cfg(test)]
    fn body_free(&self, p: Point) -> bool {
        crate::engine::body_free(self, p)
    }

    fn velocity(&self) -> Point {
        match self {
            Self::Ninja(g) => point(
                g.player.pos.x - g.player.previous.x,
                g.player.pos.y - g.player.previous.y,
            ),
            Self::Toxic(g) => point(g.player.vx, g.player.vy),
        }
    }

    fn write_player(&mut self, player: &Fighter) {
        match self {
            Self::Ninja(g) => write_ninja_player(g, player),
            Self::Toxic(g) => {
                g.player.x = player.position.x;
                g.player.y = player.position.y + 21.0;
                g.player.vx = player.velocity.x;
                g.player.vy = player.velocity.y;
                g.player.facing = player.facing as i8;
                g.player.grounded = player.grounded;
                g.player.wall = player.wall as i8;
                g.player.duck = player.duck;
                g.crossover_cloaked = player.cloaked;
                g.player.movement.phase = if player.grounded {
                    toxic2::controller::Phase::Ground
                } else if player.velocity.y < 0.0 {
                    toxic2::controller::Phase::Jump
                } else {
                    toxic2::controller::Phase::Fall
                };
            }
        }
    }
}

impl Terrain for World {
    fn solid(&self, position: Point) -> bool {
        self.solid(position)
    }

    fn surface_velocity(&self, p: Point) -> Point {
        if let Self::Toxic(g) = self
            && let Some((_, _, velocity)) = g
                .terrain
                .conveyors
                .iter()
                .find(|(x, y, _)| (p.x - x).abs() < 26.0 && (p.y + 21.0 - y).abs() < 8.0)
        {
            return point(*velocity, 0.0);
        }
        point(0.0, 0.0)
    }
}

fn write_ninja_player(g: &mut Ninja, player: &Fighter) {
    g.player.pos = player.position;
    g.player.previous = point(
        player.position.x - player.velocity.x,
        player.position.y - player.velocity.y,
    );
    g.player.facing = player.facing;
    g.player.grounded = player.grounded;
    g.player.wall = player.wall;
    g.player.wall_sliding = player.wall != 0 && !player.grounded && player.velocity.y > 0.0;
    g.player.running = player.moving;
    g.player.cloaked = player.cloaked;
}

pub struct Supply {
    pub position: Point,
    pub kind: u8,
    pub ready_at: u32,
}

pub struct Flash {
    pub position: Point,
    pub age: u32,
}

pub struct Projectile {
    pub position: Point,
    pub velocity: Point,
    pub age: u32,
    pub hostile: bool,
    pub owner: usize,
}

pub struct Drone {
    pub position: Point,
    pub origin: Point,
    pub health: i32,
    pub facing: i32,
    pub age: u32,
}

pub struct Boss {
    pub origin: Point,
    pub position: Point,
    pub health: i32,
    pub age: u32,
    pub immunity: u32,
}

impl Boss {
    pub fn vulnerable(&self) -> bool {
        self.age % 180 >= 55 && self.age % 180 < 155
    }

    pub fn hit(&mut self, damage: i32) {
        if self.vulnerable() && self.immunity == 0 && self.health > 0 {
            self.health = (self.health - damage).max(0);
            self.immunity = 8;
        }
    }
}

struct SceneTerrain<'a> {
    world: &'a World,
    weapons: Option<&'a toxic::Game>,
    emitters: &'a [toxic::Entity],
}

impl Terrain for SceneTerrain<'_> {
    fn solid(&self, p: Point) -> bool {
        self.world.solid(p)
            || self
                .emitters
                .iter()
                .any(|e| p.x >= e.x && p.x < e.x + 32.0 && p.y >= e.y && p.y < e.y + 32.0)
            || self.weapons.is_some_and(|g| {
                p.x >= 0.0
                    && p.y >= 0.0
                    && p.x < g.terrain.width as f64
                    && p.y < g.terrain.height as f64
                    && g.terrain.ground
                        [(p.y.floor() as usize * g.terrain.width + p.x.floor() as usize) * 4 + 3]
                        != 0
            })
    }

    fn surface_velocity(&self, p: Point) -> Point {
        self.world.surface_velocity(p)
    }
}

pub struct Session {
    pub animation: Animator,
    pub selection: Selection,
    pub character: Character,
    pub world: World,
    pub rival: Option<Box<Ninja>>,
    pub layout: Option<Layout>,
    pub emitters: Vec<toxic::Entity>,
    pub cells: Vec<Point>,
    pub collected: usize,
    pub boss: Option<Boss>,
    pub drones: Vec<Drone>,
    pub projectiles: Vec<Projectile>,
    pub flashes: Vec<Flash>,
    pub fighters: [Fighter; 2],
    pub supplies: Vec<Supply>,
    pub bomb_kind: [u8; 2],
    pub ammo: [u8; 2],
    pub cooldown: [u32; 2],
    pub native_bombs: Option<Box<toxic::Game>>,
    native_tiles: Vec<bool>,
    pub ticks: u32,
    pub outcome: Outcome,
    pub sounds: Vec<&'static str>,
}

pub fn ninja_level(root: &Path, number: usize) -> Result<Level, String> {
    Level::from_xml(
        &fs::read_to_string(root.join(format!("level{number:02}.xml")))
            .map_err(|e| e.to_string())?,
    )
}

impl Session {
    pub fn new(
        selection: Selection,
        character: Character,
        ninja_root: &Path,
        assets: &Assets,
    ) -> Result<Self, String> {
        let valid = match selection {
            Selection::Ninja(n) => (1..=20).contains(&n),
            Selection::Toxic(n, false) => (1..=20).contains(&n),
            Selection::Toxic(n, true) => toxic::SECRET_LEVELS.contains(&n),
            Selection::Crossover(n) => (1..=10).contains(&n),
            Selection::Arena(n) => (1..=5).contains(&n) && character == Character::Ninja,
        };
        if !valid {
            return Err("Invalid level or versus character".into());
        }
        let layout = match selection {
            Selection::Crossover(n) => Some(catalog::layout(&CAMPAIGN[n - 1])),
            Selection::Arena(n) => Some(catalog::layout(&ARENAS[n - 1])),
            _ => None,
        };
        let mut world = match selection {
            Selection::Ninja(n) => World::Ninja(Box::new(Ninja::new(ninja_level(ninja_root, n)?)?)),
            Selection::Toxic(n, secret) => {
                World::Toxic(Box::new(toxic::Game::load(assets, n, secret)?))
            }
            _ => World::Ninja(Box::new(Ninja::new(
                layout.as_ref().ok_or("Missing map")?.level.clone(),
            )?)),
        };
        let emitters = match &world {
            World::Ninja(g) if matches!(selection, Selection::Ninja(_)) => {
                catalog::ninja_platform_emitters(g)
            }
            _ => layout
                .as_ref()
                .map_or_else(Vec::new, |l| l.emitters.clone()),
        };
        let rival = if let Some(position) = layout.as_ref().and_then(|l| l.rival) {
            let mut other = Ninja::new(layout.as_ref().ok_or("Missing arena")?.level.clone())?;
            other.player.pos = position;
            other.player.previous = position;
            other.player.facing = -1;
            other.player.health = 6;
            other.player.max_health = 6;
            if let World::Ninja(g) = &mut world {
                g.player.health = 6;
                g.player.max_health = 6;
            }
            Some(Box::new(other))
        } else {
            match &mut world {
                World::Ninja(g) => {
                    g.player.health = 4;
                    g.player.max_health = 4;
                }
                World::Toxic(g) => g.player.health = 4,
            }
            None
        };
        let cells = layout.as_ref().map_or_else(Vec::new, |l| l.cells.clone());
        let boss = layout.as_ref().and_then(|l| l.boss).map(|p| Boss {
            position: p,
            origin: p,
            health: 24,
            age: 0,
            immunity: 0,
        });
        let drones = layout.as_ref().map_or_else(Vec::new, |l| {
            l.drones
                .iter()
                .copied()
                .map(|p| Drone {
                    position: point(p.x, p.y - 20.0),
                    origin: point(p.x, p.y - 20.0),
                    health: 2,
                    facing: 1,
                    age: 0,
                })
                .collect()
        });
        let (kind, ammo) = if let World::Toxic(g) = &world {
            (g.player.bomb_type, g.player.ammo)
        } else {
            (1, 5)
        };
        let supplies = if rival.is_none()
            && character.bombs()
            && !matches!(selection, Selection::Ninja(_))
        {
            if let World::Ninja(g) = &world {
                let mut surfaces = vec![];
                for row in 1..g.map.height {
                    for col in 1..g.map.width - 1 {
                        if g.map.solid(col as f64 * 64.0 + 32.0, row as f64 * 64.0)
                            && !g
                                .map
                                .solid(col as f64 * 64.0 + 32.0, row as f64 * 64.0 - 42.0)
                        {
                            surfaces
                                .push(point(col as f64 * 64.0 + 32.0, row as f64 * 64.0 - 21.0));
                        }
                    }
                }
                surfaces.sort_by(|a, b| {
                    distance(*a, g.player.pos).total_cmp(&distance(*b, g.player.pos))
                });
                (0..4)
                    .filter_map(|i| {
                        surfaces
                            .get(i * surfaces.len().saturating_sub(1) / 4)
                            .map(|p| Supply {
                                position: *p,
                                kind: i as u8 + 1,
                                ready_at: 0,
                            })
                    })
                    .collect()
            } else {
                vec![]
            }
        } else {
            vec![]
        };
        Ok(Self {
            fighters: [
                Fighter::new(world.position(), world.facing()),
                Fighter::new(
                    rival.as_ref().map_or(world.position(), |g| g.player.pos),
                    -1,
                ),
            ],
            native_bombs: if matches!(world, World::Ninja(_)) {
                Some(Box::new(toxic::Game::load(assets, 1, false)?))
            } else {
                None
            },
            native_tiles: vec![],
            animation: Animator::default(),
            selection,
            character,
            world,
            rival,
            layout,
            emitters,
            cells,
            collected: 0,
            boss,
            drones,
            projectiles: vec![],
            flashes: vec![],
            supplies,
            bomb_kind: [kind, 1],
            ammo: [ammo, 5],
            cooldown: [0; 2],
            ticks: 0,
            outcome: Outcome::Playing,
            sounds: vec![],
        })
    }

    pub fn tick_rate(&self) -> f64 {
        f64::from(TICK_RATE)
    }

    fn terrain(&self) -> SceneTerrain<'_> {
        SceneTerrain {
            world: &self.world,
            emitters: &self.emitters,
            weapons: if self.native_tiles.is_empty() {
                None
            } else {
                self.native_bombs.as_deref()
            },
        }
    }

    pub fn cloaked(&self) -> bool {
        match &self.world {
            World::Ninja(g) => g.player.cloaked,
            World::Toxic(g) => g.crossover_cloaked,
        }
    }

    pub fn exit_ready(&self) -> bool {
        self.cells.is_empty() && self.boss.as_ref().is_none_or(|b| b.health == 0)
    }

    pub fn next_selection(&self) -> Option<Selection> {
        if let World::Toxic(g) = &self.world {
            g.next_map().map(|(n, secret)| Selection::Toxic(n, secret))
        } else {
            self.selection.next()
        }
    }

    pub fn step(&mut self, mut input: [Input; 2], assets: &Assets) {
        self.sounds.clear();
        if self.outcome != Outcome::Playing {
            return;
        }
        self.ticks += 1;
        let locked = self.world.controls_locked();
        if locked {
            input[0] = Input::default();
        }
        let health = [
            self.world.health(),
            self.rival.as_ref().map_or(0, |g| g.player.health),
        ];
        for i in 0..2 {
            self.cooldown[i] = self.cooldown[i].saturating_sub(1);
            let character = if i == 0 {
                self.character
            } else {
                Character::Toxic
            };
            if health[i] <= 0 {
                input[i] = Input::default();
            }
            if input[i].cycle && character == Character::Toxic {
                self.bomb_kind[i] = self.bomb_kind[i] % 4 + 1;
            }
        }
        match &mut self.world {
            World::Ninja(g) => g.player.immunity = g.player.immunity.saturating_sub(1),
            World::Toxic(g) => g.player.invulnerable = g.player.invulnerable.saturating_sub(1),
        }
        if distance(self.fighters[0].position, self.world.position()) > 0.001
            || distance(self.fighters[0].velocity, self.world.velocity()) > 0.001
        {
            self.fighters[0].synchronize(
                self.world.position(),
                self.world.velocity(),
                self.world.grounded(),
            );
        }
        let terrain = SceneTerrain {
            world: &self.world,
            emitters: &self.emitters,
            weapons: if self.native_tiles.is_empty() {
                None
            } else {
                self.native_bombs.as_deref()
            },
        };
        if locked {
            let player = &mut self.fighters[0];
            player.velocity = point(0.0, 0.0);
            player.moving = false;
            player.cloaked = false;
            player.rope = None;
            player.hook = None;
            player.ground_jump = false;
        } else {
            self.fighters[0].step(&terrain, input[0], self.character.ninja());
        }
        self.world.write_player(&self.fighters[0]);
        if let Some(rival) = &mut self.rival {
            rival.player.immunity = rival.player.immunity.saturating_sub(1);
            let velocity = point(
                rival.player.pos.x - rival.player.previous.x,
                rival.player.pos.y - rival.player.previous.y,
            );
            if distance(self.fighters[1].position, rival.player.pos) > 0.001
                || distance(self.fighters[1].velocity, velocity) > 0.001
            {
                self.fighters[1].synchronize(rival.player.pos, velocity, rival.player.grounded);
            }
            let terrain = SceneTerrain {
                world: &self.world,
                emitters: &self.emitters,
                weapons: if self.native_tiles.is_empty() {
                    None
                } else {
                    self.native_bombs.as_deref()
                },
            };
            self.fighters[1].step(&terrain, input[1], false);
            write_ninja_player(rival, &self.fighters[1]);
        }
        let immunity = [
            self.world.immunity(),
            self.rival.as_ref().map_or(0, |g| g.player.immunity),
        ];
        self.attack(0, input[0]);
        if self.rival.is_some() {
            self.attack(1, input[1]);
        }
        self.update_native_bombs(input, assets);
        self.update_projectiles(assets);
        match &mut self.world {
            World::Ninja(g) => g.step_crossover_world(),
            World::Toxic(g) => {
                g.step_crossover_world(assets);
                if self.character.bombs() {
                    self.bomb_kind[0] = g.player.bomb_type;
                    self.ammo[0] = g.player.ammo;
                }
            }
        }
        if let Some(rival) = &mut self.rival {
            if let World::Ninja(g) = &self.world {
                rival.map.tiles.clone_from(&g.map.tiles);
                rival.level.layers[2].clone_from(&g.level.layers[2]);
            }
            rival.step_crossover_world();
        }
        self.resolve_blasts(assets);
        self.update_encounters();
        self.update_objectives();
        if let Some(native) = &mut self.native_bombs {
            for owner in 0..=usize::from(self.rival.is_some()) {
                let character = if owner == 0 {
                    self.character
                } else {
                    Character::Toxic
                };
                let alive = if owner == 0 {
                    self.world.health() > 0
                } else {
                    self.rival.as_ref().is_some_and(|g| g.player.health > 0)
                };
                if !character.bombs() || !alive {
                    continue;
                }
                native.player.x = self.fighters[owner].position.x;
                native.player.y = self.fighters[owner].position.y + 21.0;
                native.player.bomb_type = self.bomb_kind[owner];
                native.player.ammo = self.ammo[owner];
                for emitter in &mut self.emitters {
                    if emitter.collect_bomb(&mut native.player, self.ticks, assets) {
                        self.sounds.push("collect");
                    }
                }
                self.bomb_kind[owner] = native.player.bomb_type;
                self.ammo[owner] = native.player.ammo;
            }
        }
        if self.character.bombs() {
            for supply in &mut self.supplies {
                if self.ticks >= supply.ready_at
                    && distance(supply.position, self.world.position()) < 36.0
                {
                    self.bomb_kind[0] = supply.kind;
                    self.ammo[0] = 5;
                    supply.ready_at = self.ticks + 35;
                    self.sounds.push("collect");
                }
            }
        }
        for flash in &mut self.flashes {
            flash.age += 1;
        }
        self.flashes.retain(|f| f.age < 18);
        if self.world.position().y > self.world.size().y + 21.0 {
            match &mut self.world {
                World::Ninja(g) => g.player.health = 0,
                World::Toxic(g) => g.player.health = 0,
            }
        }
        if let Some(rival) = &mut self.rival
            && rival.player.pos.y > self.world.size().y + 21.0
        {
            rival.player.health = 0;
        }
        let mut hurt = false;
        for (i, before) in health.into_iter().enumerate() {
            let after = if i == 0 {
                self.world.health()
            } else {
                self.rival.as_ref().map_or(0, |g| g.player.health)
            };
            let current_immunity = if i == 0 {
                self.world.immunity()
            } else {
                self.rival.as_ref().map_or(0, |g| g.player.immunity)
            };
            if after < before || current_immunity > immunity[i] {
                hurt = true;
                self.fighters[i].rope = None;
                self.fighters[i].hook = None;
                self.fighters[i].cloaked = false;
                self.fighters[i].velocity.y = -6.0;
                self.fighters[i].grounded = false;
                if i == 0 {
                    match &mut self.world {
                        World::Ninja(g) => g.player.immunity = 60,
                        World::Toxic(g) => g.player.invulnerable = 60,
                    }
                    self.world.write_player(&self.fighters[i]);
                } else if let Some(rival) = &mut self.rival {
                    rival.player.immunity = 60;
                    write_ninja_player(rival, &self.fighters[i]);
                }
            }
        }
        self.check_outcome();
        let player = &self.fighters[0];
        let rope = player.rope.is_some();
        let motion = Motion {
            grounded: self.world.grounded(),
            moving: player.moving,
            vertical: player.velocity.y,
            wall: player.wall,
            rope,
            reeling: rope && (input[0].jump || input[0].down),
            cloaked: self.cloaked(),
            duck: player.duck,
            health: self.world.health(),
            complete: matches!(self.outcome, Outcome::Complete | Outcome::Secret),
        };
        self.animation.update(motion, 1.0 / self.tick_rate());
        match &self.world {
            World::Ninja(g) => {
                for event in &g.events {
                    self.sounds.push(match event {
                        ninja::Sound::Coin => "collect",
                        ninja::Sound::Hurt | ninja::Sound::Die | ninja::Sound::Electric => "hit",
                        ninja::Sound::EnemyDie => "explode",
                        ninja::Sound::Complete => "complete",
                        ninja::Sound::Star => "star",
                        ninja::Sound::Shot | ninja::Sound::Alert => "shot",
                        ninja::Sound::Impact => continue,
                    });
                }
            }
            World::Toxic(g) => self.sounds.extend(g.sounds.iter().copied()),
        }
        if hurt && !self.sounds.contains(&"hit") {
            self.sounds.push("hit");
        }
    }

    fn attack(&mut self, owner: usize, input: Input) {
        let character = if owner == 0 {
            self.character
        } else {
            Character::Toxic
        };
        let (position, facing) = (self.fighters[owner].position, self.fighters[owner].facing);
        if character.ninja() && input.fire && self.cooldown[owner] == 0 {
            let velocity = aimed(position, input.aim, 28.0, facing);
            self.projectiles.push(Projectile {
                position,
                velocity,
                age: 0,
                hostile: false,
                owner,
            });
            self.cooldown[owner] = 7;
            if owner == 0 {
                self.animation.trigger(Clip::Shuriken);
            }
            self.sounds.push("star");
        }
    }

    fn update_native_bombs(&mut self, input: [Input; 2], assets: &Assets) {
        let fire = [
            self.character.bombs()
                && (input[0].bomb
                    || self.character == Character::Toxic
                        && input[0].fire
                        && self.cooldown[0] == 0),
            self.rival.is_some() && (input[1].bomb || input[1].fire && self.cooldown[1] == 0),
        ];
        if let World::Ninja(world) = &self.world {
            let Some(native) = &mut self.native_bombs else {
                return;
            };
            if !fire.into_iter().any(|f| f) && native.bombs.is_empty() && native.blasts.is_empty() {
                return;
            }
            let width = world.map.width * 64;
            let height = world.map.height * 64;
            if self.native_tiles.is_empty() {
                native.entities.clear();
                native.level.background.fill(0);
                native.terrain = toxic::Terrain {
                    width,
                    height,
                    ground: vec![0; width * height * 4],
                    solid: vec![0; width * height * 4],
                    revision: 0,
                    conveyors: vec![],
                };
                self.native_tiles = vec![false; world.map.tiles.len()];
                for emitter in &self.emitters {
                    native
                        .terrain
                        .rectangle(emitter.x as i32, emitter.y as i32, 32, 32, true);
                }
            }
            for (i, previous) in self.native_tiles.iter_mut().enumerate() {
                let solid = ninja::solid_tile(world.map.tiles[i], world.map.alert);
                if solid != *previous {
                    native.terrain.rectangle(
                        (i % world.map.width * 64) as i32,
                        (i / world.map.width * 64) as i32,
                        64,
                        64,
                        solid,
                    );
                    *previous = solid;
                }
            }
        }
        let rasterized = matches!(self.world, World::Ninja(_));
        let native = match &mut self.world {
            World::Toxic(g) => g,
            World::Ninja(_) => self.native_bombs.as_mut().unwrap(),
        };
        native.sounds.clear();
        for owner in 0..2 {
            if !fire[owner] {
                continue;
            }
            let fighter = &self.fighters[owner];
            let player = &mut native.player;
            player.x = fighter.position.x;
            player.y = fighter.position.y + 21.0;
            player.vx = fighter.velocity.x;
            player.vy = fighter.velocity.y;
            player.facing = fighter.facing as i8;
            player.grounded = fighter.grounded;
            player.wall = fighter.wall as i8;
            player.duck = fighter.duck;
            player.bomb_type = self.bomb_kind[owner];
            player.ammo = self.ammo[owner];
            if native.place_crossover_bomb(input[owner].down) {
                if owner == 0 {
                    self.animation.trigger(Clip::Bomb);
                }
                if input[owner].fire {
                    self.cooldown[owner] = 15;
                }
            }
            self.bomb_kind[owner] = native.player.bomb_type;
            self.ammo[owner] = native.player.ammo;
        }
        native.step_crossover_weapons(
            assets,
            self.fighters.iter().enumerate().any(|(i, p)| {
                p.ground_jump
                    && if i == 0 {
                        self.character.bombs()
                    } else {
                        self.rival.is_some()
                    }
            }),
        );
        self.sounds.extend(std::mem::take(&mut native.sounds));
        if !rasterized {
            native.player.bomb_type = self.bomb_kind[0];
            native.player.ammo = self.ammo[0];
        }
    }

    fn resolve_blasts(&mut self, assets: &Assets) {
        let blasts = match &self.world {
            World::Toxic(g) => g.blasts.clone(),
            World::Ninja(_) => {
                let native = self.native_bombs.as_mut().unwrap();
                native.resolve_crossover_blasts(assets);
                self.sounds.extend(std::mem::take(&mut native.sounds));
                native.blasts.clone()
            }
        };
        for blast in blasts {
            let p = point(blast.x, blast.y);
            if blast.age == 5 && blast.kind != 100 {
                self.explode(p, 0);
            }
            if (3..12).contains(&blast.age) && blast.kind != 100 {
                for owner in 0..=usize::from(self.rival.is_some()) {
                    if distance(
                        point(
                            self.fighters[owner].position.x,
                            self.fighters[owner].position.y - 2.0,
                        ),
                        p,
                    ) < 40.0
                    {
                        self.hurt_fighter(owner);
                    }
                }
            }
        }
    }

    fn hurt_fighter(&mut self, owner: usize) {
        if owner == 0 {
            let health = self.world.health();
            self.world.hurt();
            if self.world.health() < health {
                self.fighters[0].rope = None;
                self.fighters[0].hook = None;
            }
        } else if let Some(g) = &mut self.rival {
            g.hurt();
        }
    }

    fn hit_encounter(&mut self, p: Point, damage: i32, radius: f64) -> bool {
        let mut hit = false;
        if let Some(boss) = &mut self.boss
            && boss.health > 0
            && distance(p, boss.position) < radius + 55.0
        {
            boss.hit(damage);
            hit = true;
        }
        for drone in &mut self.drones {
            if drone.health > 0 && distance(p, drone.position) < radius {
                drone.health -= damage;
                hit = true;
                if drone.health <= 0 {
                    self.flashes.push(Flash {
                        position: drone.position,
                        age: 0,
                    });
                    self.sounds.push("explode");
                }
            }
        }
        hit
    }

    fn explode(&mut self, position: Point, _owner: usize) {
        self.sounds.push("explode");
        self.flashes.push(Flash { position, age: 0 });
        self.break_crates(position, 115.0);
        self.hit_encounter(position, 1, 57.0);
        let targets = match &self.world {
            World::Ninja(g) => g
                .actors
                .iter()
                .filter(|a| a.alive() && distance(a.center(), position) < 120.0)
                .map(|a| a.center())
                .collect::<Vec<_>>(),
            World::Toxic(_) => vec![],
        };
        if let World::Ninja(g) = &mut self.world {
            for pos in targets {
                // Native hits retain guard shields, boss deaths, score and exit logic.
                g.shots.push(ninja::Shot {
                    pos,
                    velocity: point(0.0, 0.1),
                    life: 2,
                    kind: ShotKind::Star,
                });
            }
        }
    }

    fn break_crates(&mut self, position: Point, radius: f64) {
        let Some(layout) = &mut self.layout else {
            return;
        };
        let World::Ninja(g) = &mut self.world else {
            return;
        };
        layout.crates.retain(|i| {
            let p = point(
                (*i % g.map.width) as f64 * 64.0 + 32.0,
                (*i / g.map.width) as f64 * 64.0 + 32.0,
            );
            if distance(p, position) < radius {
                g.map.tiles[*i] = 0;
                g.level.layers[2][*i] = None;
                false
            } else {
                true
            }
        });
    }

    fn star_impact(&mut self, position: Point, target: Option<usize>) {
        if self.character != Character::Fusion {
            if target.is_none() {
                if let Some(boss) = &mut self.boss
                    && boss.health > 0
                    && distance(position, boss.position) < 85.0
                {
                    boss.hit(1);
                } else if let Some(drone) = self
                    .drones
                    .iter_mut()
                    .find(|d| d.health > 0 && distance(position, d.position) < 30.0)
                {
                    drone.health -= 1;
                    if drone.health == 0 {
                        self.flashes.push(Flash {
                            position: drone.position,
                            age: 0,
                        });
                        self.sounds.push("explode");
                    }
                }
            }
            match &mut self.world {
                World::Ninja(g) => {
                    let position = target.map_or(position, |i| g.actors[i].center());
                    g.shots.push(ninja::Shot {
                        pos: position,
                        velocity: point(0.0, 0.1),
                        life: 2,
                        kind: ShotKind::Star,
                    });
                }
                World::Toxic(g) => {
                    if let Some(index) = target {
                        g.hit_crossover_star(index, position.x, position.y);
                    }
                }
            }
            return;
        }
        let native = match &mut self.world {
            World::Toxic(g) => g,
            World::Ninja(_) => self.native_bombs.as_mut().unwrap(),
        };
        native.blasts.push(toxic::Blast {
            x: position.x,
            y: position.y,
            kind: 1,
            age: 0,
        });
    }

    fn collect_with_star(&mut self, position: Point, assets: &Assets) {
        let mut collected = match &mut self.world {
            World::Ninja(g) => g.collect_crossover_star(position),
            World::Toxic(g) => {
                let collected = g.collect_crossover_star(
                    position.x,
                    position.y,
                    self.character == Character::Fusion,
                    assets,
                );
                if self.character.bombs() {
                    self.bomb_kind[0] = g.player.bomb_type;
                    self.ammo[0] = g.player.ammo;
                }
                collected
            }
        };
        let before = self.cells.len();
        self.cells.retain(|p| distance(*p, position) >= 18.0);
        self.collected += before - self.cells.len();
        collected |= before != self.cells.len();
        if self.character == Character::Fusion {
            for supply in &mut self.supplies {
                if self.ticks >= supply.ready_at && distance(supply.position, position) < 18.0 {
                    self.bomb_kind[0] = supply.kind;
                    self.ammo[0] = 5;
                    supply.ready_at = self.ticks + 35;
                    collected = true;
                }
            }
            if let Some(native) = &mut self.native_bombs {
                native.player.bomb_type = self.bomb_kind[0];
                native.player.ammo = self.ammo[0];
                for emitter in &mut self.emitters {
                    if (position.x - emitter.x - 16.0).abs() <= 16.0
                        && (position.y - emitter.y + 16.0).abs() <= 16.0
                        && emitter.collect_bomb_at(
                            &mut native.player,
                            self.ticks,
                            assets,
                            position.x,
                            position.y,
                        )
                    {
                        collected = true;
                    }
                }
                self.bomb_kind[0] = native.player.bomb_type;
                self.ammo[0] = native.player.ammo;
            }
        }
        if collected {
            self.sounds.push("collect");
        }
    }

    fn update_projectiles(&mut self, assets: &Assets) {
        let mut shots = std::mem::take(&mut self.projectiles);
        for shot in &mut shots {
            shot.age += 1;
            let steps = shot.velocity.x.hypot(shot.velocity.y).ceil().max(1.0) as u32;
            for _ in 0..steps {
                shot.position.x += shot.velocity.x / f64::from(steps);
                shot.position.y += shot.velocity.y / f64::from(steps);
                if shot.hostile {
                    if distance(shot.position, self.world.position()) < 20.0 {
                        self.world.hurt();
                        shot.age = 1000;
                        break;
                    }
                } else {
                    self.collect_with_star(shot.position, assets);
                    if let Some(rival) = &self.rival {
                        let target = if shot.owner == 0 {
                            rival.player.pos
                        } else {
                            self.world.position()
                        };
                        if (shot.position.x - target.x).abs() < 15.0
                            && (shot.position.y - target.y).abs() < 23.0
                        {
                            self.hurt_fighter(1 - shot.owner);
                            self.star_impact(shot.position, None);
                            shot.age = 1000;
                            break;
                        }
                    }
                    let target = match &self.world {
                    World::Toxic(g) => {
                        g.entities.iter().position(|e| {
                            if let Some(mother) = &e.mother {
                                return e.alive
                                    && (mother.cover_collision(shot.position.x, shot.position.y)
                                        || self.character == Character::Fusion
                                            && distance(shot.position, point(mother.x, mother.y - 63.0)) < 15.0
                                        || g.mother_assets.as_ref().is_some_and(|art| {
                                            mother.heart_overlap(art, |x, y|
                                                (x - shot.position.x).abs() <= 2.0
                                                    && (y - shot.position.y).abs() <= 2.0)
                                        }));
                            }
                            e.alive
                                && matches!(e.id, 207 | 208 | 224..=227 | 230 | 237..=243 | 247..=254 | 259 | 260 | 266 | 267 | 274 | 900 | 901)
                                && (shot.position.x - e.x).abs() < if matches!(e.id, 260 | 267) { 80.0 } else { 22.0 }
                                && (shot.position.y - (e.y - 22.0)).abs() < if matches!(e.id, 260 | 267) { 150.0 } else { 32.0 }
                        })
                    },
                    World::Ninja(g) => g.actors.iter().position(|a| {
                        let p = a.center();
                        let (w, h) = a.size();
                        a.alive() && (shot.position.x - p.x).abs() <= w * 0.5 + 1.0
                            && (shot.position.y - p.y).abs() <= h * 0.5 + 1.0
                    }),
                    };
                    let encounter = self.boss.as_ref().is_some_and(|b| {
                        b.health > 0 && distance(b.position, shot.position) < 85.0
                    }) || self
                        .drones
                        .iter()
                        .any(|d| d.health > 0 && distance(d.position, shot.position) < 30.0);
                    if target.is_some() || encounter {
                        self.star_impact(shot.position, target);
                        shot.age = 1000;
                        break;
                    }
                }
                if self.terrain().solid(shot.position) {
                    if !shot.hostile {
                        self.star_impact(shot.position, None);
                    }
                    shot.age = 1000;
                    break;
                }
            }
        }
        shots.retain(|s| s.age < 100);
        self.projectiles = shots;
    }

    fn update_encounters(&mut self) {
        let player = self.world.position();
        let cloaked = self.cloaked();
        for drone in &mut self.drones {
            if drone.health <= 0 {
                continue;
            }
            drone.age += 1;
            drone.position.x = drone.origin.x + (f64::from(drone.age) * 0.025).sin() * 85.0;
            drone.position.y = drone.origin.y + (f64::from(drone.age) * 0.08).sin() * 9.0;
            drone.facing = if player.x < drone.position.x { -1 } else { 1 };
            if !cloaked && drone.age % 80 == 50 && distance(drone.position, player) < 650.0 {
                self.projectiles.push(Projectile {
                    position: drone.position,
                    velocity: aimed(drone.position, player, 7.0, drone.facing),
                    hostile: true,
                    owner: 0,
                    age: 0,
                });
            }
            if distance(drone.position, player) < 30.0 {
                self.world.hurt();
            }
        }
        if let Some(boss) = &mut self.boss {
            if boss.health <= 0 {
                return;
            }
            boss.age += 1;
            boss.immunity = boss.immunity.saturating_sub(1);
            boss.position.x = boss.origin.x + (f64::from(boss.age) * 0.018).sin() * 175.0;
            boss.position.y = boss.origin.y + (f64::from(boss.age) * 0.035).sin() * 38.0;
            let interval = if boss.health <= 12 { 16 } else { 26 };
            if boss.age % 180 >= 35 && boss.age % 180 < 150 && boss.age % interval == 0 {
                let velocity = aimed(boss.position, player, 8.0, -1);
                for angle in if boss.health <= 12 {
                    &[-0.24_f64, 0.0, 0.24][..]
                } else {
                    &[0.0][..]
                } {
                    self.projectiles.push(Projectile {
                        position: boss.position,
                        velocity: point(
                            velocity.x * angle.cos() - velocity.y * angle.sin(),
                            velocity.x * angle.sin() + velocity.y * angle.cos(),
                        ),
                        hostile: true,
                        owner: 0,
                        age: 0,
                    });
                }
                self.sounds.push("shot");
            }
            if distance(boss.position, player) < 65.0 {
                self.world.hurt();
            }
        }
    }

    fn update_objectives(&mut self) {
        let p = self.world.position();
        let before = self.cells.len();
        self.cells.retain(|c| distance(*c, p) > 40.0);
        self.collected += before - self.cells.len();
        if before != self.cells.len() {
            self.sounds.push("collect");
        }
        if let Some(layout) = &self.layout {
            for acid in &layout.acid {
                if (p.x - acid.x).abs() < 43.0 && p.y + 20.0 > acid.y - 8.0 {
                    self.world.hurt();
                }
                if let Some(rival) = &mut self.rival
                    && (rival.player.pos.x - acid.x).abs() < 43.0
                    && rival.player.pos.y + 20.0 > acid.y - 8.0
                {
                    rival.hurt();
                }
            }
            if let Some(exit) = layout.exit
                && self.exit_ready()
                && distance(exit, p) < 45.0
                && self.world.health() > 0
            {
                self.outcome = Outcome::Complete;
                self.sounds.push("complete");
            }
        }
    }

    fn check_outcome(&mut self) {
        if let Some(rival) = &self.rival {
            let a = self.world.health() <= 0;
            let b = rival.player.health <= 0;
            self.outcome = match (a, b) {
                (true, true) => Outcome::Draw,
                (true, false) => Outcome::Winner(1),
                (false, true) => Outcome::Winner(0),
                _ if self.ticks >= TICK_RATE * 180 => {
                    match self.world.health().cmp(&rival.player.health) {
                        std::cmp::Ordering::Greater => Outcome::Winner(0),
                        std::cmp::Ordering::Less => Outcome::Winner(1),
                        std::cmp::Ordering::Equal => Outcome::Draw,
                    }
                }
                _ => Outcome::Playing,
            };
        } else {
            if self.world.health() <= 0 {
                self.outcome = Outcome::Dead;
                return;
            }
            match &self.world {
                World::Ninja(g) => match g.status {
                    ninja::Status::Dead => self.outcome = Outcome::Dead,
                    ninja::Status::Complete => self.outcome = Outcome::Complete,
                    _ => {}
                },
                World::Toxic(g) => match g.status {
                    toxic::Status::Dead => self.outcome = Outcome::Dead,
                    toxic::Status::Complete if g.completion_ready() => {
                        self.outcome = Outcome::Complete
                    }
                    toxic::Status::Secret if g.completion_ready() => self.outcome = Outcome::Secret,
                    _ => {}
                },
            }
        }
    }
}

fn aimed(from: Point, to: Point, speed: f64, facing: i32) -> Point {
    let d = distance(from, to);
    if d < 0.01 {
        point(f64::from(facing) * speed, 0.0)
    } else {
        point((to.x - from.x) / d * speed, (to.y - from.y) / d * speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::{BTreeSet, VecDeque},
        sync::OnceLock,
    };

    fn assets() -> &'static Assets {
        static ASSETS: OnceLock<Assets> = OnceLock::new();
        ASSETS.get_or_init(|| Assets::load().unwrap())
    }

    fn session(selection: Selection, character: Character) -> Session {
        Session::new(
            selection,
            character,
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("..\\assets\\finalninja"),
            assets(),
        )
        .unwrap()
    }

    fn teleport(s: &mut Session, position: Point) {
        s.fighters[0].relocate(position, point(0.0, 0.0));
        s.world.write_player(&s.fighters[0]);
    }

    fn fixture(selection: Selection, character: Character) -> Session {
        let mut s = session(selection, character);
        s.layout = None;
        s.emitters.clear();
        s.cells.clear();
        s.supplies.clear();
        s.drones.clear();
        s.boss = None;
        let width = 1024;
        let height = 768;
        let rectangles = [
            (0, 64, width, 64),
            (0, 640, width, 64),
            (576, 256, 64, 384),
            (192, 384, 128, 64),
        ];
        match &mut s.world {
            World::Ninja(g) => {
                g.map.width = width / 64;
                g.map.height = height / 64;
                g.map.tiles = vec![0; g.map.width * g.map.height];
                g.level.width = g.map.width;
                g.level.height = g.map.height;
                for layer in &mut g.level.layers {
                    *layer = vec![None; g.map.tiles.len()];
                }
                g.actors.clear();
                g.devices.clear();
                g.pickups.clear();
                for (x, y, w, h) in rectangles {
                    for row in y / 64..(y + h) / 64 {
                        for col in x / 64..(x + w) / 64 {
                            g.map.tiles[row * g.map.width + col] = 2;
                        }
                    }
                }
            }
            World::Toxic(g) => {
                g.terrain = toxic::Terrain {
                    width,
                    height,
                    ground: vec![0; width * height * 4],
                    solid: vec![0; width * height * 4],
                    revision: 0,
                    conveyors: vec![],
                };
                g.entities.clear();
                for (x, y, w, h) in rectangles {
                    g.terrain
                        .rectangle(x as i32, y as i32, w as i32, h as i32, true);
                }
            }
        }
        teleport(&mut s, point(320.0, 619.0));
        s.fighters[0].grounded = true;
        s.world.write_player(&s.fighters[0]);
        s
    }

    fn weapons(s: &Session) -> &toxic::Game {
        match &s.world {
            World::Toxic(g) => g,
            World::Ninja(_) => s.native_bombs.as_ref().unwrap(),
        }
    }

    fn equivalent_worlds(character: Character) -> [Session; 3] {
        [
            Selection::Ninja(1),
            Selection::Toxic(1, false),
            Selection::Crossover(1),
        ]
        .map(|selection| fixture(selection, character))
    }

    fn trace_test_star(s: &mut Session, position: Point, hostile: bool) {
        s.projectiles.push(Projectile {
            position,
            velocity: point(28.0, 0.0),
            age: 0,
            hostile,
            owner: 0,
        });
        for _ in 0..6 {
            s.update_projectiles(assets());
        }
    }

    #[test]
    fn both_ninjas_collect_toxic_powerups_but_only_the_hybrid_collects_bombs() {
        for character in [Character::Ninja, Character::Fusion] {
            for id in [209, 210, 244, 245, 246, 273] {
                let mut s = fixture(Selection::Toxic(1, false), character);
                let bomb = matches!(id, 244..=246 | 273);
                if let World::Toxic(g) = &mut s.world {
                    let mut e =
                        toxic::Entity::bomb_station(1, 384.0, if bomb { 316.0 } else { 284.0 });
                    e.id = id;
                    e.cell = 123;
                    g.entities.push(e);
                    g.player.health = 2;
                    g.player.ammo = 1;
                }
                s.ammo[0] = 1;
                let position = s.world.position();
                trace_test_star(&mut s, point(320.0, 300.0), false);
                let expected = !bomb || character == Character::Fusion;
                if let World::Toxic(g) = &s.world {
                    let e = &g.entities[0];
                    if bomb {
                        assert_eq!(
                            e.animation_started.is_some(),
                            expected,
                            "{character:?}, {id}"
                        );
                        assert_eq!(s.ammo[0], if expected { 5 } else { 1 });
                        if expected {
                            assert_eq!(
                                s.bomb_kind[0],
                                if id == 273 { 1 } else { (id - 242) as u8 }
                            );
                        }
                    } else {
                        assert!(!e.alive);
                        assert_eq!(g.player.health, if id == 209 { 3 } else { 2 });
                        assert_eq!(g.cells.contains(&123), id == 210);
                    }
                }
                assert_eq!(s.sounds.contains(&"collect"), expected);
                assert_eq!(s.world.position(), position);
                assert_eq!(s.projectiles.len(), 1, "pickups must not consume the star");
                assert!(weapons(&s).blasts.is_empty());
            }
        }
    }

    #[test]
    fn stars_collect_ninja_and_combined_pickups_without_remotely_using_exits() {
        for character in [Character::Ninja, Character::Fusion] {
            for selection in [Selection::Ninja(1), Selection::Crossover(1)] {
                let mut s = fixture(selection, character);
                s.cells = vec![point(400.0, 300.0)];
                if let World::Ninja(g) = &mut s.world {
                    g.player.health = 2;
                    g.pickups = [376, 375, 390]
                        .into_iter()
                        .map(|id| ninja::Pickup {
                            id,
                            pos: point(368.0, 251.0),
                            active: true,
                        })
                        .collect();
                }
                trace_test_star(&mut s, point(320.0, 300.0), false);
                assert_eq!(s.world.health(), 3);
                assert_eq!(s.collected, 1);
                assert!(s.cells.is_empty());
                if let World::Ninja(g) = &s.world {
                    assert!(!g.pickups[0].active && !g.pickups[1].active);
                    assert!(g.pickups[2].active);
                    assert_eq!(g.status, ninja::Status::Playing);
                }
            }
        }
    }

    #[test]
    fn powerup_collection_does_not_pass_through_walls_or_use_hostile_shots() {
        for character in [Character::Ninja, Character::Fusion] {
            for hostile in [false, true] {
                let mut s = fixture(Selection::Toxic(1, false), character);
                if let World::Toxic(g) = &mut s.world {
                    let mut e =
                        toxic::Entity::bomb_station(1, if hostile { 384.0 } else { 584.0 }, 284.0);
                    e.id = 210;
                    g.entities.push(e);
                }
                trace_test_star(
                    &mut s,
                    point(if hostile { 320.0 } else { 540.0 }, 300.0),
                    hostile,
                );
                if let World::Toxic(g) = &s.world {
                    assert!(g.entities[0].alive);
                    assert!(g.cells.is_empty());
                }
            }
        }
    }

    #[test]
    fn only_hybrid_stars_collect_animated_emitters_and_respect_their_refill_time() {
        for character in [Character::Ninja, Character::Fusion] {
            let mut s = fixture(Selection::Crossover(1), character);
            s.emitters = vec![toxic::Entity::bomb_station(2, 384.0, 316.0)];
            s.ammo[0] = 1;
            trace_test_star(&mut s, point(320.0, 300.0), false);
            if character == Character::Ninja {
                assert_eq!(s.ammo[0], 1);
                assert!(s.emitters[0].animation_started.is_none());
            } else {
                assert_eq!((s.bomb_kind[0], s.ammo[0]), (2, 5));
                assert_eq!(s.emitters[0].animation_started, Some(s.ticks));
                s.ammo[0] = 1;
                trace_test_star(&mut s, point(320.0, 300.0), false);
                assert_eq!(s.ammo[0], 1);
                s.ticks += assets().frame_count("collect_platform", "collect");
                trace_test_star(&mut s, point(320.0, 300.0), false);
                assert_eq!(s.ammo[0], 5);
            }
        }
    }

    #[test]
    fn ninja_stars_damage_one_native_target_without_explosions_or_splash_damage() {
        for (selection, robot) in [
            (Selection::Ninja(1), 207),
            (Selection::Toxic(1, false), 207),
            (Selection::Toxic(1, false), 900),
            (Selection::Toxic(1, false), 901),
        ] {
            let mut s = fixture(selection, Character::Ninja);
            let origin = match &mut s.world {
                World::Ninja(g) => {
                    let mut level = g.level.clone();
                    level.layers[3][9 * level.width + 6] = Some(378);
                    level.layers[3][9 * level.width + 7] = Some(378);
                    g.actors = Ninja::new(level).unwrap().actors;
                    for actor in &mut g.actors {
                        actor.health = 3;
                    }
                    let p = g.actors[0].center();
                    point(p.x - 60.0, p.y)
                }
                World::Toxic(g) => {
                    for x in [400.0, 450.0] {
                        let mut e = toxic::Entity::bomb_station(1, x, 640.0);
                        e.id = robot;
                        e.health = 3;
                        g.entities.push(e);
                    }
                    point(340.0, 618.0)
                }
            };
            trace_test_star(&mut s, origin, false);
            match &mut s.world {
                World::Ninja(g) => {
                    g.step_crossover_world();
                    assert_eq!((g.actors[0].health, g.actors[1].health), (2, 3));
                }
                World::Toxic(g) => assert_eq!((g.entities[0].health, g.entities[1].health), (2, 3)),
            }
            assert!(weapons(&s).blasts.is_empty());
            assert!(s.flashes.is_empty());
            assert!(!s.sounds.contains(&"explode"));
        }
    }

    #[test]
    fn wall_stuck_shuriken_keeps_its_live_artwork() {
        let mut s = fixture(Selection::Ninja(1), Character::Ninja);
        trace_test_star(&mut s, point(520.0, 300.0), false);
        let World::Ninja(g) = &mut s.world else {
            unreachable!()
        };
        g.step_crossover_world();
        let effect = g
            .effects
            .iter()
            .find(|e| e.sprite.ends_with("LiveStar"))
            .expect("wall impact must keep the original shuriken");
        let position = effect.pos;
        for _ in 0..15 {
            g.step_crossover_world();
        }
        assert!(
            g.effects
                .iter()
                .any(|e| e.sprite.ends_with("LiveStar") && e.pos == position)
        );
        assert!(!g.effects.iter().any(|e| e.sprite.ends_with("DeadStar")));
    }

    #[test]
    fn plain_stars_do_not_splash_damage_overlapping_fusion_enemies() {
        let mut s = fixture(Selection::Crossover(1), Character::Ninja);
        s.drones = (0..2)
            .map(|_| Drone {
                position: point(400.0, 300.0),
                origin: point(400.0, 300.0),
                health: 3,
                facing: 1,
                age: 0,
            })
            .collect();
        trace_test_star(&mut s, point(320.0, 300.0), false);
        assert_eq!((s.drones[0].health, s.drones[1].health), (2, 3));
        assert!(weapons(&s).blasts.is_empty());
        assert!(s.flashes.is_empty());
    }

    #[test]
    fn every_final_ninja_level_has_only_platform_emitters_spread_across_safe_surfaces() {
        for level in 1..=20 {
            let s = session(Selection::Ninja(level), Character::Fusion);
            assert!(
                s.supplies.is_empty(),
                "level {level}: no other bomb pickups"
            );
            assert!(
                s.emitters.len() >= 4,
                "level {level}: only {} emitters",
                s.emitters.len()
            );
            for (i, e) in s.emitters.iter().enumerate() {
                assert_eq!(e.id, 244);
                assert!(s.world.solid(point(e.x + 1.0, e.y + 32.0)));
                assert!(s.world.solid(point(e.x + 31.0, e.y + 32.0)));
                assert!(!s.world.solid(point(e.x + 16.0, e.y - 32.0)));
                assert!(s.world.solid(point(e.x + 16.0, e.y + 16.0)));
                assert!(s.terrain().solid(point(e.x + 16.0, e.y + 16.0)));
                let mut player = Fighter::new(point(e.x - 20.0, e.y - 21.0), 1);
                player.grounded = true;
                for _ in 0..10 {
                    player.step(
                        &s.terrain(),
                        Input {
                            horizontal: 1,
                            ..Default::default()
                        },
                        true,
                    );
                }
                assert!(
                    player.position.x > e.x + 44.0,
                    "level {level}: emitter blocks the original path"
                );
                for other in &s.emitters[..i] {
                    assert!(distance(point(e.x, e.y), point(other.x, other.y)) >= 224.0);
                }
            }
            let size = s.world.size();
            let horizontal = size.x >= size.y;
            let coordinate = |e: &toxic::Entity| if horizontal { e.x } else { e.y };
            let min = s
                .emitters
                .iter()
                .map(coordinate)
                .fold(f64::INFINITY, f64::min);
            let max = s
                .emitters
                .iter()
                .map(coordinate)
                .fold(f64::NEG_INFINITY, f64::max);
            let World::Ninja(g) = &s.world else {
                unreachable!()
            };
            let surfaces: Vec<_> = (2..g.map.height)
                .flat_map(|row| (1..g.map.width - 1).map(move |col| (col, row)))
                .filter(|(col, row)| {
                    matches!(g.map.tile(*col as i32, *row as i32), 2..=117 | 387..=389)
                        && !g
                            .map
                            .solid(*col as f64 * 64.0 + 32.0, *row as f64 * 64.0 - 1.0)
                        && !g
                            .map
                            .solid(*col as f64 * 64.0 + 32.0, *row as f64 * 64.0 - 88.0)
                })
                .map(|(col, row)| {
                    if horizontal {
                        col as f64 * 64.0
                    } else {
                        row as f64 * 64.0
                    }
                })
                .collect();
            let floor_span = surfaces.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - surfaces.iter().copied().fold(f64::INFINITY, f64::min);
            assert!(
                max - min >= floor_span * 0.65,
                "level {level}: {min}..{max}, floor span {floor_span}"
            );
        }
    }

    #[test]
    fn shared_collider_fits_all_original_and_combined_spawns() {
        let mut blocked = vec![];
        for selection in Selection::all_solo() {
            let game = session(selection, Character::Fusion);
            if !crate::engine::body_free(&game.world, game.world.position()) {
                blocked.push(format!("{selection:?}: {:?}", game.world.position()));
            }
        }
        assert!(
            blocked.is_empty(),
            "Blocked shared-player spawns: {}",
            blocked.join(", ")
        );
    }

    #[test]
    fn completion_scripts_do_not_allow_the_shared_player_to_walk_or_attack() {
        for mut game in equivalent_worlds(Character::Fusion) {
            match &mut game.world {
                World::Ninja(g) => g.status = ninja::Status::Complete,
                World::Toxic(g) => g.status = toxic::Status::Complete,
            }
            let position = game.fighters[0].position;
            game.step(
                [
                    Input {
                        horizontal: 1,
                        jump: true,
                        fire: true,
                        bomb: true,
                        ..Default::default()
                    },
                    Input::default(),
                ],
                assets(),
            );
            assert_eq!(game.fighters[0].position, position);
            assert!(game.projectiles.is_empty());
            assert!(weapons(&game).bombs.is_empty());
        }
    }

    #[test]
    fn identical_inputs_produce_identical_movement_rope_and_stealth_in_all_campaigns() {
        for character in Character::ALL {
            let mut games = equivalent_worlds(character);
            let mut wall_jump = false;
            let mut attached = false;
            let mut cloaked = false;
            let mut initial_rope = 0.0;
            for tick in 0..180 {
                if tick == 111 {
                    for game in &mut games {
                        teleport(game, point(400.0, 400.0));
                    }
                }
                let input = Input {
                    horizontal: if tick <= 40 {
                        1
                    } else if (41..56).contains(&tick) {
                        -1
                    } else {
                        0
                    },
                    jump: (40..56).contains(&tick) || (141..156).contains(&tick),
                    down: (90..110).contains(&tick),
                    grapple: (111..176).contains(&tick),
                    aim: point(400.0, 64.0),
                    ..Default::default()
                };
                for game in &mut games {
                    game.step([input, Input::default()], assets());
                }
                let reference = &games[0].fighters[0];
                for game in &games[1..] {
                    let actual = &game.fighters[0];
                    assert!(
                        distance(actual.position, reference.position) < 1e-8,
                        "{character:?}, {:?}, tick {tick}: {:?} != {:?}",
                        game.selection,
                        actual.position,
                        reference.position
                    );
                    assert!(distance(actual.velocity, reference.velocity) < 1e-8);
                    assert_eq!(
                        (actual.grounded, actual.wall, actual.cloaked),
                        (reference.grounded, reference.wall, reference.cloaked)
                    );
                    assert_eq!(
                        actual.rope.as_ref().map(|r| r.length),
                        reference.rope.as_ref().map(|r| r.length)
                    );
                    assert_eq!(
                        (game.world.health(), game.outcome),
                        (games[0].world.health(), games[0].outcome)
                    );
                }
                wall_jump |= tick == 41 && reference.velocity.x < 0.0 && reference.velocity.y < 0.0;
                attached |= reference.rope.is_some();
                cloaked |= reference.cloaked;
                if tick == 140 {
                    initial_rope = reference.rope.as_ref().map_or(0.0, |r| r.length);
                }
                if tick == 155 && character.ninja() {
                    assert!(reference.rope.as_ref().unwrap().length < initial_rope - 20.0);
                }
            }
            assert!(wall_jump, "the trace must exercise a real wall jump");
            assert_eq!(attached, character.ninja());
            assert_eq!(cloaked, character.ninja());
            assert!(games.iter().all(|s| s.fighters[0].rope.is_none()));
        }
    }

    #[test]
    fn bomb_physics_fuses_platforms_and_remote_detonation_match_in_every_campaign() {
        for character in [Character::Toxic, Character::Fusion] {
            for kind in 1..=4 {
                let mut games = equivalent_worlds(character);
                for game in &mut games {
                    game.bomb_kind[0] = kind;
                }
                for tick in 0..180 {
                    let input = Input {
                        bomb: matches!(tick, 0 | 20 | 40) || kind == 4 && tick == 60,
                        down: kind == 4 && tick == 60,
                        jump: kind == 4 && (45..58).contains(&tick),
                        ..Default::default()
                    };
                    for game in &mut games {
                        game.step([input, Input::default()], assets());
                    }
                    let reference = weapons(&games[0]);
                    for game in &games[1..] {
                        let actual = weapons(game);
                        assert_eq!(
                            actual.bombs.len(),
                            reference.bombs.len(),
                            "{character:?}, kind {kind}, tick {tick}"
                        );
                        for (a, b) in actual.bombs.iter().zip(&reference.bombs) {
                            assert_eq!(
                                (a.kind, a.age, a.digging, a.pulses),
                                (b.kind, b.age, b.digging, b.pulses)
                            );
                            for (a, b) in [
                                (a.body.x, b.body.x),
                                (a.body.y, b.body.y),
                                (a.body.vx, b.body.vx),
                                (a.body.vy, b.body.vy),
                            ] {
                                assert!(
                                    (a - b).abs() < 1e-8,
                                    "{character:?}, kind {kind}, tick {tick}: {a} != {b}"
                                );
                            }
                        }
                        assert_eq!(
                            (game.bomb_kind[0], game.ammo[0], game.world.health()),
                            (
                                games[0].bomb_kind[0],
                                games[0].ammo[0],
                                games[0].world.health()
                            )
                        );
                        assert!(
                            distance(game.fighters[0].position, games[0].fighters[0].position)
                                < 1e-8
                        );
                    }
                    if kind == 4 && tick == 60 {
                        assert!(reference.bombs.is_empty());
                        assert!(
                            !games[0].fighters[0].grounded,
                            "runner remotes must also work in midair"
                        );
                    }
                    if kind == 1 && tick == 0 {
                        assert_eq!(reference.bombs[0].age, 1);
                    }
                }
                if kind == 2 {
                    assert!(weapons(&games[0]).bombs.is_empty());
                }
            }
        }
    }

    #[test]
    fn stars_have_the_same_trajectory_and_impact_pipeline_in_every_campaign() {
        for character in [Character::Ninja, Character::Fusion] {
            let mut games = equivalent_worlds(character);
            for tick in 0..25 {
                for game in &mut games {
                    game.step(
                        [
                            Input {
                                fire: tick == 0,
                                aim: point(700.0, 619.0),
                                ..Default::default()
                            },
                            Input::default(),
                        ],
                        assets(),
                    );
                }
                for game in &games[1..] {
                    assert_eq!(game.projectiles.len(), games[0].projectiles.len());
                    for (a, b) in game.projectiles.iter().zip(&games[0].projectiles) {
                        assert!(distance(a.position, b.position) < 1e-8);
                        assert_eq!(a.age, b.age);
                    }
                    let actual = weapons(game);
                    let expected = weapons(&games[0]);
                    assert_eq!(actual.blasts.len(), expected.blasts.len());
                    for (a, b) in actual.blasts.iter().zip(&expected.blasts) {
                        assert_eq!((a.x, a.y, a.kind, a.age), (b.x, b.y, b.kind, b.age));
                    }
                }
            }
            assert!(games[0].projectiles.is_empty());
            assert_eq!(
                weapons(&games[0]).blasts.is_empty(),
                character == Character::Ninja
            );
            if character == Character::Ninja {
                assert!(
                    games
                        .iter()
                        .all(|g| g.flashes.is_empty() && !g.sounds.contains(&"explode"))
                );
            }
        }
    }

    #[test]
    fn blast_damage_knockback_and_immunity_use_one_clock_in_every_campaign() {
        let mut games = equivalent_worlds(Character::Fusion);
        for game in &mut games {
            let native = match &mut game.world {
                World::Toxic(g) => g,
                World::Ninja(_) => game.native_bombs.as_mut().unwrap(),
            };
            native.blasts.push(toxic::Blast {
                x: 320.0,
                y: 619.0,
                kind: 1,
                age: 0,
            });
        }
        for tick in 1..=62 {
            for game in &mut games {
                game.step([Input::default(); 2], assets());
            }
            let expected = if tick < 3 { 4 } else { 3 };
            for game in &games {
                assert_eq!(
                    game.world.health(),
                    expected,
                    "{:?}, tick {tick}",
                    game.selection
                );
                assert_eq!(game.world.immune(), tick >= 3);
                assert!(distance(game.fighters[0].position, games[0].fighters[0].position) < 1e-8);
            }
        }
        for game in &mut games {
            game.step([Input::default(); 2], assets());
        }
        assert!(games.iter().all(|g| !g.world.immune()));
    }

    #[test]
    fn portal_requires_cells_and_final_boss_defeat() {
        for n in [1, 10] {
            let mut s = session(Selection::Crossover(n), Character::Fusion);
            let exit = s.layout.as_ref().unwrap().exit.unwrap();
            teleport(&mut s, exit);
            s.update_objectives();
            assert_eq!(s.outcome, Outcome::Playing);
            for cell in s.cells.clone() {
                teleport(&mut s, cell);
                s.update_objectives();
            }
            assert_eq!(s.collected, 3);
            teleport(&mut s, exit);
            s.update_objectives();
            if n == 10 {
                assert_eq!(s.outcome, Outcome::Playing);
                let boss = s.boss.as_mut().unwrap();
                boss.hit(100);
                assert_eq!(boss.health, 24, "shield must block attacks");
                boss.age = 60;
                boss.hit(24);
                s.update_objectives();
            }
            assert_eq!(s.outcome, Outcome::Complete);
        }
    }

    #[test]
    fn every_operative_can_defeat_chimera_with_their_actual_weapons() {
        for character in Character::ALL {
            let mut s = session(Selection::Crossover(10), character);
            teleport(&mut s, point(1504.0, 427.0));
            if let World::Ninja(g) = &mut s.world {
                g.player.health = 100;
            }
            if character == Character::Toxic {
                s.bomb_kind[0] = 4;
            }
            for tick in 0..3600 {
                let target = s.boss.as_ref().unwrap().position;
                let player = s.world.position();
                let runner = weapons(&s).bombs.iter().find(|b| b.kind == 4);
                let remote = runner
                    .is_some_and(|b| distance(point(b.body.x, b.body.y - 10.0), target) < 105.0)
                    && s.boss.as_ref().unwrap().vulnerable();
                let place = runner.is_none()
                    && player.y < target.y + 55.0
                    && (player.x - target.x).abs() < 95.0
                    && s.boss.as_ref().unwrap().vulnerable();
                let dx = target.x.clamp(1380.0, 1630.0) - player.x;
                s.step(
                    [
                        Input {
                            fire: character != Character::Toxic,
                            bomb: character == Character::Toxic && (place || remote),
                            down: character == Character::Toxic && remote,
                            cycle: character == Character::Toxic && s.bomb_kind[0] != 4,
                            aim: target,
                            horizontal: if character == Character::Toxic && dx.abs() > 8.0 {
                                dx.signum() as i32
                            } else {
                                0
                            },
                            jump: character == Character::Toxic
                                && player.y > target.y + 55.0
                                && tick % 45 < 20,
                            ..Input::default()
                        },
                        Input::default(),
                    ],
                    assets(),
                );
                if s.boss.as_ref().unwrap().health == 0 {
                    break;
                }
            }
            assert_eq!(
                s.boss.as_ref().unwrap().health,
                0,
                "{} cannot defeat CHIMERA: player={:?}, health={}, outcome={:?}, ticks={}, bombs={}",
                character.name(),
                s.world.position(),
                s.world.health(),
                s.outcome,
                s.ticks,
                weapons(&s).bombs.len()
            );
            for cell in s.cells.clone() {
                teleport(&mut s, cell);
                s.update_objectives();
            }
            let exit = s.layout.as_ref().unwrap().exit.unwrap();
            teleport(&mut s, exit);
            s.update_objectives();
            assert_eq!(s.outcome, Outcome::Complete);
        }
    }

    #[test]
    fn plain_stars_chip_mother_armor_and_damage_her_heart_without_explosions() {
        let mut s = session(Selection::Toxic(20, false), Character::Ninja);
        let (heart, hits) = if let World::Toxic(g) = &mut s.world {
            g.entities.retain(|e| e.mother.is_some());
            let boss = g.entities[0].mother.as_mut().unwrap();
            boss.cover
                .clone_from(g.mother_assets.as_ref().unwrap().cover.as_raw());
            let before = boss.cover.clone();
            let pixel = before
                .as_chunks::<4>()
                .0
                .iter()
                .position(|rgba| rgba[3] != 0)
                .unwrap();
            let [ox, oy] = boss.cover_origin();
            let (x, y) = (
                f64::from(ox) + (pixel % 182) as f64,
                f64::from(oy) + (pixel / 182) as f64,
            );
            g.hit_crossover_star(0, x, y);
            let boss = g.entities[0].mother.as_mut().unwrap();
            assert!(!boss.cover_collision(x, y));
            for (i, (a, b)) in before
                .as_chunks::<4>()
                .0
                .iter()
                .zip(boss.cover.as_chunks::<4>().0)
                .enumerate()
            {
                if ((i % 182) as f64 + f64::from(ox) - x)
                    .hypot((i / 182) as f64 + f64::from(oy) - y)
                    > 4.0
                {
                    assert_eq!(a, b, "a plain star must not blast surrounding armor");
                }
            }
            boss.cover.fill(0);
            g.terrain.ground.fill(0);
            g.terrain.solid.fill(0);
            let art = g.mother_assets.as_ref().unwrap();
            let frame = art.frame("heart", 0).unwrap();
            let [hx, hy] = boss.heart_origin();
            let heart = (0..frame[3] as u32)
                .flat_map(|y| (0..frame[2] as u32).map(move |x| (x, y)))
                .filter(|(x, y)| {
                    art.atlas
                        .get_pixel(frame[0] as u32 + x, frame[1] as u32 + y)[3]
                        != 0
                })
                .map(|(x, y)| {
                    point(
                        hx + f64::from(frame[4]) + f64::from(x),
                        hy + f64::from(frame[5]) + f64::from(y),
                    )
                })
                .min_by(|a, b| {
                    distance(*a, point(boss.x, boss.y - 63.0))
                        .total_cmp(&distance(*b, point(boss.x, boss.y - 63.0)))
                })
                .unwrap();
            (heart, boss.hits)
        } else {
            unreachable!()
        };
        for _ in 0..3 {
            trace_test_star(&mut s, point(heart.x - 60.0, heart.y), false);
        }
        if let World::Toxic(g) = &s.world {
            assert_eq!(g.entities[0].mother.as_ref().unwrap().hits, hits - 1);
            assert!(g.blasts.is_empty());
        }
    }

    #[test]
    fn fusion_tipped_stars_can_reach_mothers_uncovered_heart() {
        let mut s = session(Selection::Toxic(20, false), Character::Fusion);
        let heart = if let World::Toxic(g) = &mut s.world {
            g.terrain.ground.fill(0);
            g.terrain.solid.fill(0);
            let mother = g
                .entities
                .iter_mut()
                .find_map(|e| e.mother.as_mut())
                .unwrap();
            mother.cover.fill(0);
            point(mother.x, mother.y - 63.0)
        } else {
            unreachable!()
        };
        s.projectiles.push(Projectile {
            position: point(heart.x - 120.0, heart.y),
            velocity: point(28.0, 0.0),
            age: 0,
            hostile: false,
            owner: 0,
        });
        for _ in 0..8 {
            s.update_projectiles(assets());
        }
        if let World::Toxic(g) = &s.world {
            assert!(g.blasts.iter().any(|b| (b.x - heart.x).abs() < 25.0));
        }
    }

    #[test]
    fn versus_stars_hit_opponent_without_shared_movement_controls() {
        let mut s = session(Selection::Arena(1), Character::Ninja);
        s.emitters.clear();
        teleport(&mut s, point(320.0, 619.0));
        let rival = s.rival.as_mut().unwrap();
        rival.player.pos = point(520.0, 619.0);
        rival.player.previous = rival.player.pos;
        let mut input = [Input::default(); 2];
        input[0].fire = true;
        input[0].aim = point(520.0, 619.0);
        for tick in 0..15 {
            s.step(input, assets());
            input[0].fire = false;
            assert_eq!(s.outcome, Outcome::Playing, "tick {tick}");
        }
        assert_eq!(s.world.health(), 6);
        assert_eq!(s.rival.as_ref().unwrap().player.health, 5);
        assert!(
            weapons(&s).blasts.is_empty(),
            "Final Ninja's versus stars must not explode"
        );
    }

    fn place_versus_player(s: &mut Session, owner: usize, position: Point) {
        s.fighters[owner].relocate(position, point(0.0, 0.0));
        if owner == 0 {
            s.world.write_player(&s.fighters[0]);
        } else {
            write_ninja_player(s.rival.as_mut().unwrap(), &s.fighters[1]);
        }
    }

    #[test]
    fn every_arena_has_fixed_characters_with_stars_rope_swing_and_bombs() {
        for arena in 1..=5 {
            let mut s = session(Selection::Arena(arena), Character::Ninja);
            let mut input = [Input::default(); 2];
            input[0].fire = true;
            input[0].aim = s.fighters[1].position;
            s.step(input, assets());
            assert!(s.projectiles.iter().any(|p| p.owner == 0 && !p.hostile));
            input[0].fire = false;
            input[0].grapple = true;
            input[0].jump = true;
            input[0].aim = point(s.fighters[0].position.x, 0.0);
            for _ in 0..22 {
                s.step(input, assets());
            }
            assert!(s.fighters[0].rope.is_some(), "arena {arena}");
            let before = s.fighters[0].position;
            input[0].jump = false;
            input[0].horizontal = 1;
            for _ in 0..10 {
                s.step(input, assets());
            }
            assert!(s.fighters[0].rope.is_some());
            assert!(
                distance(before, s.fighters[0].position) > 5.0,
                "arena {arena}: the airborne rope must allow swinging"
            );
            input[1].bomb = true;
            s.step(input, assets());
            assert!(weapons(&s).bombs.iter().any(|b| b.kind == 1));
            assert!(s.fighters[1].rope.is_none());
            assert_eq!(s.outcome, Outcome::Playing);
            for character in [Character::Toxic, Character::Fusion] {
                assert!(
                    Session::new(
                        Selection::Arena(arena),
                        character,
                        &Path::new(env!("CARGO_MANIFEST_DIR")).join("..\\assets\\finalninja"),
                        assets()
                    )
                    .is_err(),
                    "versus characters cannot be changed"
                );
            }
        }
    }

    #[test]
    fn every_arena_has_native_emitters_that_only_toxic_collects_and_can_reuse() {
        for arena in 1..=5 {
            let mut s = session(Selection::Arena(arena), Character::Ninja);
            let emitters = s.emitters.clone();
            let mut ids: Vec<_> = emitters.iter().map(|e| e.id).collect();
            ids.sort();
            assert_eq!(ids, [244, 245, 246, 273]);
            for (i, emitter) in emitters.iter().enumerate() {
                let position = point(emitter.x - 14.0, emitter.y + 11.0);
                assert!(crate::engine::body_free(&s.terrain(), position));
                assert!(s.terrain().solid(point(emitter.x + 16.0, emitter.y + 16.0)));
                assert!(s.world.solid(point(position.x, emitter.y + 32.0)));
                place_versus_player(&mut s, 0, position);
                s.step([Input::default(); 2], assets());
                assert!(s.emitters[i].animation_started.is_none());
                place_versus_player(&mut s, 0, point(160.0, 619.0));
                place_versus_player(&mut s, 1, position);
                s.step([Input::default(); 2], assets());
                let kind = if emitter.id == 273 {
                    1
                } else {
                    (emitter.id - 242) as u8
                };
                assert_eq!((s.bomb_kind[1], s.ammo[1]), (kind, 5));
                assert_eq!(s.emitters[i].animation_started, Some(s.ticks));
                assert!(s.sounds.contains(&"collect"));
                s.ammo[1] = 1;
                s.step([Input::default(); 2], assets());
                assert_eq!(s.ammo[1], 1, "emitter must finish its native animation");
                for _ in 0..35 {
                    s.step([Input::default(); 2], assets());
                }
                assert_eq!((s.bomb_kind[1], s.ammo[1]), (kind, 5));
                let mut input = [Input::default(); 2];
                input[1].bomb = true;
                s.step(input, assets());
                assert!(weapons(&s).bombs.iter().any(|b| b.kind == kind));
                assert_eq!(s.ammo[1], if kind == 1 { 5 } else { 4 });
                weapons_mut_clear(&mut s);
                place_versus_player(&mut s, 1, point(1248.0, 619.0));
                s.cooldown[1] = 0;
            }
        }
    }

    fn weapons_mut_clear(s: &mut Session) {
        let native = s.native_bombs.as_mut().unwrap();
        native.bombs.clear();
        native.blasts.clear();
    }

    #[test]
    fn explosions_update_both_players_collision_and_damage_both_sides() {
        let mut s = session(Selection::Arena(2), Character::Ninja);
        let i = s.layout.as_ref().unwrap().crates[0];
        let width = s.layout.as_ref().unwrap().level.width;
        let p = point(
            (i % width) as f64 * 64.0 + 32.0,
            (i / width) as f64 * 64.0 + 32.0,
        );
        assert!(s.world.solid(p));
        teleport(&mut s, point(p.x - 25.0, p.y));
        let rival = s.rival.as_mut().unwrap();
        rival.player.pos = point(p.x + 25.0, p.y);
        rival.player.previous = rival.player.pos;
        s.fighters[1].relocate(rival.player.pos, point(0.0, 0.0));
        s.native_bombs.as_mut().unwrap().blasts.push(toxic::Blast {
            x: p.x,
            y: p.y,
            kind: 1,
            age: 4,
        });
        s.resolve_blasts(assets());
        assert!(!s.world.solid(p));
        assert_eq!(s.world.health(), 5);
        assert_eq!(s.rival.as_ref().unwrap().player.health, 5);
        s.step([Input::default(); 2], assets());
        assert_eq!(s.rival.as_ref().unwrap().map.tiles[i], 0);
    }

    #[test]
    fn forming_platform_bombs_cannot_trap_a_walking_hybrid() {
        for selection in [
            Selection::Ninja(1),
            Selection::Toxic(1, false),
            Selection::Crossover(1),
        ] {
            for direction in [-1, 1] {
                for phase in [0.0, 0.25, 0.5, 0.75] {
                    let mut s = fixture(selection, Character::Fusion);
                    teleport(&mut s, point(320.0 + phase, 619.0));
                    s.fighters[0].grounded = true;
                    s.fighters[0].facing = direction;
                    s.world.write_player(&s.fighters[0]);
                    s.bomb_kind[0] = 2;
                    s.ammo[0] = 5;
                    let start = s.fighters[0].position.x;
                    for tick in 0..20 {
                        s.step(
                            [
                                Input {
                                    horizontal: direction,
                                    bomb: tick == 0,
                                    ..Default::default()
                                },
                                Input::default(),
                            ],
                            assets(),
                        );
                        if tick >= 5 {
                            assert!(
                                crate::engine::body_free(&s.terrain(), s.fighters[0].position),
                                "{:?}, direction {direction}, phase {phase}, tick {tick}: {:?}",
                                s.selection,
                                s.fighters[0].position
                            );
                        }
                    }
                    assert!(
                        (s.fighters[0].position.x - start) * f64::from(direction) > 90.0,
                        "{:?}, direction {direction}, phase {phase}, final {:?}, bomb {:?}",
                        s.selection,
                        s.fighters[0].position,
                        weapons(&s)
                            .bombs
                            .first()
                            .map(|b| (b.body.x, b.body.y, b.age))
                    );
                }
            }
        }
    }

    #[test]
    fn collapsing_platforms_trigger_from_fractional_landings_even_while_cloaked() {
        for character in Character::ALL {
            for down in [false, true] {
                let mut s = session(Selection::Toxic(2, true), character);
                let platform = if let World::Toxic(g) = &mut s.world {
                    g.entities.retain(|e| e.id == 262);
                    g.player.invulnerable = 1000;
                    g.entities[0].clone()
                } else {
                    unreachable!()
                };
                teleport(&mut s, point(platform.x + 16.0, platform.y - 23.37));
                for _ in 0..50 {
                    s.step(
                        [
                            Input {
                                down,
                                ..Default::default()
                            },
                            Input::default(),
                        ],
                        assets(),
                    );
                }
                if let World::Toxic(g) = &s.world {
                    let current = g.entities.iter().find(|e| e.cell == platform.cell).unwrap();
                    assert!(
                        current.animation_started.is_some(),
                        "{character:?}, down={down}"
                    );
                    assert!(!current.alive, "{character:?}, down={down}");
                }
                assert!(s.fighters[0].position.y + 21.0 > platform.y + 32.0);
            }
        }
    }

    #[test]
    fn platform_bombs_create_safe_temporary_footholds() {
        let mut s = fixture(Selection::Crossover(8), Character::Toxic);
        teleport(&mut s, point(360.0, 250.0));
        s.bomb_kind[0] = 2;
        s.step(
            [
                Input {
                    bomb: true,
                    ..Default::default()
                },
                Input::default(),
            ],
            assets(),
        );
        for _ in 0..4 {
            s.step([Input::default(); 2], assets());
        }
        let native = weapons(&s);
        let pixels: Vec<_> = native
            .terrain
            .ground
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, rgba)| rgba[3] != 0)
            .map(|(pixel, _)| {
                point(
                    (pixel % native.terrain.width) as f64,
                    (pixel / native.terrain.width) as f64,
                )
            })
            .collect();
        let p = pixels[0];
        assert!(
            s.terrain().solid(p),
            "the shared collider must see the exact pixel footprint"
        );
        assert!(
            !s.world.solid(p),
            "platforms must not be inflated into grid tiles"
        );
        teleport(&mut s, point(p.x, p.y - 21.0));
        for _ in 0..10 {
            s.step([Input::default(); 2], assets());
        }
        assert!(
            s.fighters[0].grounded,
            "the common player must stand on pixel platforms"
        );
        for _ in 0..165 {
            s.step([Input::default(); 2], assets());
        }
        assert!(
            pixels.iter().all(|p| !s.terrain().solid(*p)),
            "the native expiry blast must remove the entire platform"
        );
    }

    #[test]
    fn native_diggers_open_combined_cover_after_arming() {
        let mut s = session(Selection::Crossover(4), Character::Toxic);
        let i = s.layout.as_ref().unwrap().crates[0];
        let w = s.layout.as_ref().unwrap().level.width;
        let p = point((i % w) as f64 * 64.0 + 32.0, (i / w) as f64 * 64.0 + 32.0);
        s.drones.clear();
        s.supplies.clear();
        teleport(&mut s, point(p.x - 64.0, p.y - 100.0));
        s.bomb_kind[0] = 3;
        s.step(
            [
                Input {
                    bomb: true,
                    ..Default::default()
                },
                Input::default(),
            ],
            assets(),
        );
        assert!(
            s.world.solid(p),
            "diggers must not bypass the native arming fuse"
        );
        for _ in 0..120 {
            s.step([Input::default(); 2], assets());
        }
        assert!(!s.world.solid(p));
    }

    #[test]
    fn simultaneous_knockout_draws_and_timeout_uses_health() {
        let mut s = session(Selection::Arena(1), Character::Ninja);
        s.ticks = TICK_RATE * 180;
        s.rival.as_mut().unwrap().player.health = 4;
        s.check_outcome();
        assert_eq!(s.outcome, Outcome::Winner(0));
        if let World::Ninja(g) = &mut s.world {
            g.player.health = 0;
        }

        s.rival.as_mut().unwrap().player.health = 0;
        s.check_outcome();
        assert_eq!(s.outcome, Outcome::Draw);
    }

    #[test]
    fn toxic_secret_portals_keep_the_native_destination() {
        let mut s = session(Selection::Toxic(2, false), Character::Fusion);
        if let World::Toxic(g) = &mut s.world {
            g.status = toxic::Status::Secret;
        }
        s.check_outcome();
        assert_eq!(s.outcome, Outcome::Secret);
        assert_eq!(s.next_selection(), Some(Selection::Toxic(2, true)));
    }

    #[test]
    fn ninja_can_grapple_in_toxic_terrain_without_crossing_solids() {
        let mut s = session(Selection::Toxic(1, false), Character::Ninja);
        if let World::Toxic(g) = &mut s.world {
            g.terrain.ground.fill(0);
            g.terrain.solid.fill(0);
            g.terrain.rectangle(0, 64, 800, 32, true);
            g.entities.clear();
            g.player.x = 200.0;
            g.player.y = 400.0;
        }
        let start = s.world.position();
        let input = Input {
            grapple: true,
            jump: true,
            aim: point(start.x, 0.0),
            ..Input::default()
        };
        for _ in 0..70 {
            s.step([input, Input::default()], assets());
        }
        assert!(s.fighters[0].rope.is_some());
        assert!(s.world.position().y < start.y - 100.0);
        assert!(s.world.body_free(s.world.position()));
        s.step([Input::default(); 2], assets());
        assert!(s.fighters[0].rope.is_none());
    }

    #[test]
    fn hybrid_can_attach_reel_and_release_in_every_world_engine() {
        for selection in [
            Selection::Ninja(1),
            Selection::Toxic(1, false),
            Selection::Crossover(1),
        ] {
            let mut s = session(selection, Character::Fusion);
            match &mut s.world {
                World::Ninja(g) => {
                    g.map.tiles.fill(0);
                    for col in 0..g.map.width {
                        g.map.tiles[g.map.width + col] = 2;
                        g.map.tiles[10 * g.map.width + col] = 2;
                    }
                    g.actors.clear();
                    g.devices.clear();
                    g.player.pos = point(320.0, 300.0);
                    g.player.previous = g.player.pos;
                }
                World::Toxic(g) => {
                    g.terrain.ground.fill(0);
                    g.terrain.solid.fill(0);
                    g.terrain.rectangle(0, 64, 800, 64, true);
                    g.entities.clear();
                    g.player.x = 320.0;
                    g.player.y = 321.0;
                }
            }
            let input = Input {
                grapple: true,
                aim: point(320.0, 0.0),
                ..Input::default()
            };
            for _ in 0..20 {
                s.step([input, Input::default()], assets());
            }
            let length = s.fighters[0].rope.as_ref().unwrap().length;
            for _ in 0..10 {
                s.step(
                    [
                        Input {
                            jump: true,
                            ..input
                        },
                        Input::default(),
                    ],
                    assets(),
                );
            }
            let reeled = s.fighters[0].rope.as_ref().unwrap().length;
            assert!(reeled < length - 10.0, "{selection:?}: did not reel");
            s.step([Input::default(); 2], assets());
            assert!(s.fighters[0].rope.is_none());
            if let World::Ninja(g) = &s.world {
                assert!(g.player.rope.is_none());
            }
        }
    }

    #[test]
    fn timed_explosions_chain_nearby_bombs() {
        let mut s = fixture(Selection::Crossover(1), Character::Fusion);
        let native = s.native_bombs.as_mut().unwrap();
        for x in [300.0, 330.0, 365.0] {
            native.player.x = x;
            native.player.y = 640.0;
            native.player.bomb_type = 1;
            native.place_crossover_bomb(false);
            let bomb = native.bombs.last_mut().unwrap();
            bomb.body.x = x;
            bomb.body.y = 635.0;
            bomb.body.vx = 0.0;
            bomb.body.vy = 0.0;
            bomb.age = if x == 300.0 { 100 } else { 0 };
        }
        for _ in 0..20 {
            s.step([Input::default(); 2], assets());
        }
        assert!(weapons(&s).bombs.is_empty());
        assert_eq!(s.flashes.len(), 3);
    }

    #[test]
    fn hybrid_uses_original_basic_supply_and_special_ammo_fallback_in_every_world() {
        for selection in [
            Selection::Ninja(1),
            Selection::Toxic(1, false),
            Selection::Crossover(1),
        ] {
            let mut s = session(selection, Character::Fusion);
            s.supplies.clear();
            if let World::Toxic(g) = &mut s.world {
                g.entities.clear();
            }
            s.ammo[0] = 5;
            s.bomb_kind[0] = 1;
            for _ in 0..5 {
                s.step(
                    [
                        Input {
                            bomb: true,
                            ..Input::default()
                        },
                        Input::default(),
                    ],
                    assets(),
                );
            }
            assert_eq!(s.ammo[0], 5);
            let count = if let World::Toxic(g) = &s.world {
                g.bombs.len()
            } else {
                s.native_bombs.as_ref().unwrap().bombs.len()
            };
            assert_eq!(count, 5, "{selection:?}");
            s.bomb_kind[0] = 3;
            s.ammo[0] = 2;
            if let World::Toxic(g) = &mut s.world {
                g.player.bomb_type = 3;
                g.player.ammo = 2;
            }
            let input = [
                Input {
                    bomb: true,
                    ..Input::default()
                },
                Input::default(),
            ];
            s.step(input, assets());
            assert_eq!((s.bomb_kind[0], s.ammo[0]), (3, 1), "{selection:?}");
            s.step(input, assets());
            assert_eq!((s.bomb_kind[0], s.ammo[0]), (1, 5), "{selection:?}");
        }
    }

    #[test]
    fn hybrid_death_animation_survives_the_transition_to_results() {
        for selection in [
            Selection::Ninja(1),
            Selection::Toxic(1, false),
            Selection::Crossover(1),
        ] {
            let mut s = session(selection, Character::Fusion);
            match &mut s.world {
                World::Ninja(g) => g.player.health = 0,
                World::Toxic(g) => g.player.health = 0,
            }
            s.step([Input::default(); 2], assets());
            assert_eq!(s.animation.clip, Clip::Death);
            s.animation.advance(1.0);
            assert_eq!(s.animation.frame(), [7, Clip::Death.row()]);
        }
    }

    #[test]
    fn native_runner_remote_and_platforms_work_in_ninja_worlds() {
        for kind in [2, 4] {
            let mut s = session(Selection::Crossover(1), Character::Fusion);
            s.supplies.clear();
            teleport(&mut s, point(320.0, 250.0));
            s.bomb_kind[0] = kind;
            s.step(
                [
                    Input {
                        bomb: true,
                        ..Input::default()
                    },
                    Input::default(),
                ],
                assets(),
            );
            assert_eq!(s.native_bombs.as_ref().unwrap().bombs.len(), 1);
            if kind == 2 {
                for _ in 0..5 {
                    s.step([Input::default(); 2], assets());
                }
                assert!(
                    weapons(&s)
                        .terrain
                        .ground
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|p| p[3] != 0)
                );
            } else {
                s.step(
                    [
                        Input {
                            bomb: true,
                            down: true,
                            ..Input::default()
                        },
                        Input::default(),
                    ],
                    assets(),
                );
                assert!(s.native_bombs.as_ref().unwrap().bombs.is_empty());
                assert!(!weapons(&s).blasts.is_empty());
            }
        }
    }

    #[test]
    fn hybrid_keeps_the_type_and_ammo_collected_from_each_world() {
        for selection in [
            Selection::Ninja(1),
            Selection::Toxic(5, false),
            Selection::Crossover(1),
        ] {
            let mut s = session(selection, Character::Fusion);
            s.ammo[0] = 0;
            let expected = if let World::Toxic(g) = &mut s.world {
                let station = g.entities.iter().find(|e| e.id == 244).unwrap();
                g.player.x = station.x + 16.0;
                g.player.y = station.y + 4.0;
                g.player.ammo = 0;
                2
            } else if matches!(selection, Selection::Ninja(_)) {
                let e = &s.emitters[0];
                let position = point(e.x - 14.0, e.y - 21.0);
                teleport(&mut s, position);
                2
            } else {
                let position = s.supplies[2].position;
                let kind = s.supplies[2].kind;
                teleport(&mut s, position);
                kind
            };
            s.step([Input::default(); 2], assets());
            assert_eq!(s.bomb_kind[0], expected, "{selection:?}");
            assert_eq!(s.ammo[0], 5, "{selection:?}");
            s.step(
                [
                    Input {
                        cycle: true,
                        ..Input::default()
                    },
                    Input::default(),
                ],
                assets(),
            );
            assert_eq!(
                s.bomb_kind[0], expected,
                "cycling must not invent uncollected bomb types"
            );
        }
    }

    #[test]
    fn hybrid_space_matches_original_toxic_bomb_placement_and_remote_detonation() {
        for kind in 1..=4 {
            for duck in [false, true] {
                let mut s = session(Selection::Toxic(1, false), Character::Fusion);
                s.bomb_kind[0] = kind;
                let World::Toxic(world) = &mut s.world else {
                    unreachable!()
                };
                world.entities.clear();
                world.player.bomb_type = kind;
                world.player.ammo = 5;
                world.player.grounded = true;
                s.step(
                    [
                        Input {
                            down: duck,
                            bomb: true,
                            ..Input::default()
                        },
                        Input::default(),
                    ],
                    assets(),
                );
                let World::Toxic(world) = &s.world else {
                    unreachable!()
                };
                let mut original = toxic::Game::load(assets(), 1, false).unwrap();
                original.entities.clear();
                original.player = world.player.clone();
                original.player.bomb_type = kind;
                original.player.ammo = 5;
                assert!(original.place_crossover_bomb(duck));
                original.step_crossover_bombs(assets());
                let actual = &world.bombs[0];
                let expected = &original.bombs[0];
                assert_eq!(
                    (actual.body.x, actual.body.y, actual.body.vx, actual.body.vy),
                    (
                        expected.body.x,
                        expected.body.y,
                        expected.body.vx,
                        expected.body.vy
                    )
                );
                assert_eq!(
                    (s.bomb_kind[0], s.ammo[0]),
                    (original.player.bomb_type, original.player.ammo)
                );
                if kind == 4 {
                    s.step(
                        [
                            Input {
                                down: true,
                                bomb: true,
                                ..Input::default()
                            },
                            Input::default(),
                        ],
                        assets(),
                    );
                    let World::Toxic(world) = &s.world else {
                        unreachable!()
                    };
                    assert!(world.bombs.is_empty());
                    assert!(!world.blasts.is_empty());
                }
            }
        }
    }

    #[test]
    fn toxic_world_swing_preserves_tangential_momentum_and_releases() {
        let mut s = session(Selection::Toxic(1, false), Character::Fusion);
        let anchor = point(400.0, 95.0);
        if let World::Toxic(g) = &mut s.world {
            g.terrain.ground.fill(0);
            g.terrain.solid.fill(0);
            g.terrain.rectangle(0, 64, 1000, 32, true);
            g.entities.clear();
            g.player.x = 400.0;
            g.player.y = 421.0;
            g.player.vx = 9.0;
            g.player.vy = 0.0;
            g.player.grounded = false;
        }
        teleport(&mut s, point(400.0, 400.0));
        s.fighters[0].velocity.x = 9.0;
        s.fighters[0].step(
            &s.world,
            Input {
                grapple: true,
                ..Default::default()
            },
            true,
        );
        s.fighters[0].hook = None;
        s.fighters[0].rope = Some(ninja::Rope {
            nodes: vec![anchor],
            length: 305.0,
            speed: 3.0,
        });
        s.world.write_player(&s.fighters[0]);
        let mut min_x = 400.0_f64;
        let mut max_x = min_x;
        for _ in 0..80 {
            s.step(
                [
                    Input {
                        grapple: true,
                        ..Input::default()
                    },
                    Input::default(),
                ],
                assets(),
            );
            let p = s.world.position();
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            assert!(distance(p, anchor) <= 305.01);
        }
        assert!(
            max_x - min_x > 100.0,
            "rope did not swing: {min_x}..{max_x}"
        );
        let before = if let World::Toxic(g) = &s.world {
            g.player.vx
        } else {
            unreachable!()
        };
        assert!(before.abs() > 1.0, "swing lost its momentum");
        s.step([Input::default(); 2], assets());
        assert!(s.fighters[0].rope.is_none());
        if let World::Toxic(g) = &s.world {
            assert_eq!(g.player.vx.signum(), before.signum());
        }
    }

    #[test]
    fn new_missions_have_reachable_cells_and_exits_without_a_grapple() {
        let mut failures = vec![];
        for (index, stage) in CAMPAIGN.iter().enumerate() {
            let layout = catalog::layout(stage);
            let world = World::Ninja(Box::new(Ninja::new(layout.level.clone()).unwrap()));
            let start = layout.level.player_start();
            let start_cell =
                (start.y / 64.0) as usize * layout.level.width + (start.x / 64.0) as usize;
            let mut visited = BTreeSet::from([start_cell]);
            let mut queue = VecDeque::from([start]);
            let mut targets = layout.cells.clone();
            targets.push(layout.exit.unwrap());
            while let Some(from) = queue.pop_front() {
                for horizontal in [-1, 0, 1] {
                    for jumping in [false, true] {
                        let mut player = Fighter::new(from, 1);
                        player.grounded = true;
                        for tick in 0..64 {
                            player.step(
                                &world,
                                Input {
                                    horizontal,
                                    jump: jumping && tick < 30,
                                    ..Default::default()
                                },
                                false,
                            );
                            let p = player.position;
                            targets.retain(|target| distance(*target, p) > 40.0);
                            if player.grounded && p.x >= 64.0 && p.y >= 0.0 {
                                let row = ((p.y + 22.0) / 64.0).floor() as usize;
                                let col = (p.x / 64.0).floor() as usize;
                                let key = row * layout.level.width + col;
                                if row < layout.level.height && visited.insert(key) {
                                    queue.push_back(point(
                                        col as f64 * 64.0 + 32.0,
                                        row as f64 * 64.0 - 21.0,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            if !targets.is_empty() {
                failures.push(format!("mission {} {}: {targets:?}", index + 1, stage.name));
            }
        }
        assert!(
            failures.is_empty(),
            "Unreachable objectives:\n{}",
            failures.join("\n")
        );
    }
}
