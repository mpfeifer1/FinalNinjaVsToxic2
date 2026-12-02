use final_ninja::{
    game::{Game, distance, point},
    geometry::Point,
    level::Level,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub fn ninja_platform_emitters(game: &Game) -> Vec<toxic2::game::Entity> {
    let map = &game.map;
    let mut reachable = vec![false; map.tiles.len()];
    let start = (game.player.pos.y as usize / 64) * map.width + game.player.pos.x as usize / 64;
    let mut queue = VecDeque::from([start]);
    reachable[start] = true;
    while let Some(cell) = queue.pop_front() {
        let (x, y) = ((cell % map.width) as i32, (cell / map.width) as i32);
        for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if x < 0 || y < 0 || x >= map.width as i32 || y >= map.height as i32 {
                continue;
            }
            let next = y as usize * map.width + x as usize;
            if !reachable[next] && !final_ninja::game::solid_tile(map.tiles[next], map.alert) {
                reachable[next] = true;
                queue.push_back(next);
            }
        }
    }
    let mut candidates = vec![];
    for row in 2..map.height {
        for col in 1..map.width - 1 {
            let floor = row * map.width + col;
            if !matches!(map.tiles[floor], 2..=117 | 387..=389) || !reachable[floor - map.width] {
                continue;
            }
            let p = point(col as f64 * 64.0 + 32.0, row as f64 * 64.0 - 48.0);
            if [-48.0, 0.0, 48.0].into_iter().any(|x| {
                [24.0, -40.0].into_iter().any(|y| {
                    final_ninja::game::solid_tile(
                        map.tile(
                            ((p.x + x) / 64.0).floor() as i32,
                            ((p.y + y) / 64.0).floor() as i32,
                        ),
                        true,
                    )
                })
            }) || distance(p, game.player.pos) < 96.0
                || game
                    .pickups
                    .iter()
                    .any(|item| distance(p, point(item.pos.x + 32.0, item.pos.y + 32.0)) < 80.0)
                || game.actors.iter().any(|a| distance(p, a.center()) < 112.0)
                || game
                    .devices
                    .iter()
                    .any(|d| distance(p, point(d.pos.x + 32.0, d.pos.y + 32.0)) < 112.0)
            {
                continue;
            }
            candidates.push(p);
        }
    }
    let mut chosen: Vec<Point> = vec![];
    for _ in 0..(map.width.max(map.height) / 8).clamp(5, 14) {
        let next = if chosen.is_empty() {
            candidates.iter().min_by(|a, b| {
                distance(**a, game.player.pos).total_cmp(&distance(**b, game.player.pos))
            })
        } else {
            let spacing = |p: &Point| {
                chosen
                    .iter()
                    .map(|other| distance(*p, *other))
                    .fold(f64::INFINITY, f64::min)
            };
            candidates
                .iter()
                .filter(|p| spacing(p) >= 224.0)
                .max_by(|a, b| spacing(a).total_cmp(&spacing(b)))
        };
        let Some(p) = next.copied() else { break };
        chosen.push(p);
    }
    chosen
        .into_iter()
        .map(|p| toxic2::game::Entity::bomb_station(2, p.x - 16.0, p.y + 48.0))
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Character {
    #[default]
    Ninja,
    Toxic,
    Fusion,
}

impl Character {
    pub const ALL: [Self; 3] = [Self::Ninja, Self::Toxic, Self::Fusion];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ninja => "FINAL NINJA",
            Self::Toxic => "TOXIC",
            Self::Fusion => "REACTOR SHADOW",
        }
    }

    pub fn ninja(self) -> bool {
        self != Self::Toxic
    }

    pub fn bombs(self) -> bool {
        self != Self::Ninja
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Ninja(usize),
    Toxic(usize, bool),
    Crossover(usize),
    Arena(usize),
}

impl Selection {
    pub fn key(self) -> String {
        match self {
            Self::Ninja(n) => format!("ninja-{n}"),
            Self::Toxic(n, secret) => format!("toxic-{n}-{secret}"),
            Self::Crossover(n) => format!("fusion-{n}"),
            Self::Arena(n) => format!("arena-{n}"),
        }
    }

    pub fn title(self) -> String {
        match self {
            Self::Ninja(n) => format!("FINAL NINJA / {n:02}"),
            Self::Toxic(n, secret) => format!(
                "TOXIC 2 / {}{n:02} / {}",
                if secret { "SECRET " } else { "" },
                toxic2::game::LEVEL_NAMES[n - 1]
            ),
            Self::Crossover(n) => format!("FUSION / {n:02} / {}", CAMPAIGN[n - 1].name),
            Self::Arena(n) => format!("VERSUS / {}", ARENAS[n - 1].name),
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Ninja(n) if n < 20 => Some(Self::Ninja(n + 1)),
            Self::Toxic(n, false) if n < 20 => Some(Self::Toxic(n + 1, false)),
            Self::Toxic(n, true) => toxic2::game::SECRET_LEVELS
                .iter()
                .copied()
                .find(|candidate| *candidate > n)
                .map(|n| Self::Toxic(n, true)),
            Self::Crossover(n) if n < 10 => Some(Self::Crossover(n + 1)),
            _ => None,
        }
    }

    pub fn all_solo() -> Vec<Self> {
        (1..=20)
            .map(Self::Ninja)
            .chain((1..=20).map(|n| Self::Toxic(n, false)))
            .chain(
                toxic2::game::SECRET_LEVELS
                    .into_iter()
                    .map(|n| Self::Toxic(n, true)),
            )
            .chain((1..=10).map(Self::Crossover))
            .collect()
    }
}

pub struct Stage {
    pub name: &'static str,
    pub briefing: &'static str,
    pub rows: &'static [&'static str],
    pub ledges: &'static [(usize, usize, usize)],
}

pub const CAMPAIGN: [Stage; 10] = [
    Stage {
        name: "BREACH THE BORDER",
        ledges: &[(7, 4, 3), (8, 2, 2), (7, 19, 3), (8, 17, 2)],
        briefing: "The city drains into a robot factory. Collect three fusion cells, then reach the portal.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#........?..............?......#",
            "#......#####..........#####....#",
            "#..............................#",
            "#..............?...............#",
            "#............#####.............#",
            "#.S.....g..........d.........E.#",
            "##########tttttttt##############",
            "################################",
        ],
    },
    Stage {
        name: "ACID SKYLINE",
        ledges: &[
            (5, 18, 3),
            (7, 15, 3),
            (8, 13, 2),
            (7, 9, 3),
            (8, 7, 2),
            (8, 1, 2),
        ],
        briefing: "Wall-jump or grapple over the acid. The lower route has cover for bombs.",
        rows: &[
            "################################",
            "#..............................#",
            "#......................?.......#",
            "#....................#####.....#",
            "#.............?................#",
            "#...........#####..............#",
            "#....?.........................#",
            "#..#####..........tttt.........#",
            "#..............................#",
            "#.S.......d.............g....E.#",
            "####ttt####aaaa####tttt#########",
            "################################",
        ],
    },
    Stage {
        name: "SILENT REACTOR",
        ledges: &[(7, 10, 3), (8, 13, 2), (7, 25, 3), (8, 28, 2)],
        briefing: "City scanners guard the reactor. Cloak to avoid them, or fight through.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#......?..............?........#",
            "#....ttttt..........#####......#",
            "#..............d...............#",
            "#............#####.............#",
            "#..............?...............#",
            "#.S....s..........s..........E.#",
            "#########tttttttttttt###########",
            "################################",
        ],
    },
    Stage {
        name: "DEMOLITION DOJO",
        ledges: &[(7, 8, 3), (8, 6, 2), (8, 2, 2), (8, 16, 2)],
        briefing: "Cracked green blocks break under bombs or shuriken. Find the cells inside.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#............?.................#",
            "#..........bbbbb...............#",
            "#.....?....b...b....?..........#",
            "#...bbbbb..b...b..bbbbb........#",
            "#..............................#",
            "#.S.....d.......g............E.#",
            "########tttttttttttt############",
            "################################",
        ],
    },
    Stage {
        name: "LIVE WIRE",
        ledges: &[(7, 11, 2), (8, 8, 2), (7, 17, 3), (8, 15, 2)],
        briefing: "Watch the laser rhythm. Upper platforms let you bypass the firing lanes.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#.......?.............?........#",
            "#.....#####.........ttttt......#",
            "#..............................#",
            "#.............?................#",
            "#...........#####..............#",
            "#.S.....l..........l.........E.#",
            "########tttttttttttt############",
            "################################",
        ],
    },
    Stage {
        name: "RUNNER'S EDGE",
        ledges: &[(6, 18, 3), (8, 15, 3), (8, 8, 3)],
        briefing: "Runner bombs patrol the ground; use Down + fire to detonate. Keep above the acid.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#......................?.......#",
            "#....................#####.....#",
            "#............?.................#",
            "#..........ttttt...............#",
            "#....?.........................#",
            "#..#####..........#####........#",
            "#.S......d..............d....E.#",
            "######aaaa####tttt####aaaa######",
            "################################",
        ],
    },
    Stage {
        name: "SHADOW ASSEMBLY",
        ledges: &[
            (7, 1, 3),
            (8, 1, 1),
            (7, 10, 3),
            (8, 8, 2),
            (7, 20, 3),
            (8, 18, 2),
        ],
        briefing: "Guards and factory drones share the assembly line. Use its raised cover.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#.....?........?.........?.....#",
            "#...ttttt....#####.....ttttt....#",
            "#..............................#",
            "#.........bbb.......bbb........#",
            "#..............................#",
            "#.S...g......d....g.....d.....E.#",
            "############tttttttt############",
            "################################",
        ],
    },
    Stage {
        name: "COOLANT CLIMB",
        ledges: &[
            (5, 19, 3),
            (7, 16, 3),
            (8, 14, 2),
            (7, 11, 3),
            (8, 9, 2),
            (8, 4, 2),
        ],
        briefing: "Scale the cooling towers using wall jumps, hooks or platform bombs.",
        rows: &[
            "################################",
            "#..............................#",
            "#.......................?......#",
            "#.....................ttttt....#",
            "#...............?..............#",
            "#.............#####............#",
            "#.......?......................#",
            "#.....ttttt....................#",
            "#..............................#",
            "#.S........d........g........E.#",
            "########tttt####aaaa############",
            "################################",
        ],
    },
    Stage {
        name: "FUSION LOCK",
        ledges: &[(7, 2, 3), (8, 1, 1), (7, 17, 3), (8, 15, 2), (8, 10, 2)],
        briefing: "The last security line mixes scanners, lasers, guards and breakable cover.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#......?..............?........#",
            "#....bbbbb..........ttttt......#",
            "#.............?................#",
            "#...........#####..............#",
            "#..............................#",
            "#.S...s....g.....l....d......E.#",
            "#########tttttttttttt###########",
            "################################",
        ],
    },
    Stage {
        name: "THE CHIMERA ENGINE",
        ledges: &[(8, 2, 2), (8, 11, 2), (8, 20, 2)],
        briefing: "Destroy CHIMERA: dodge its telegraphed volleys and strike when the core turns green.",
        rows: &[
            "################################",
            "#..............................#",
            "#..............................#",
            "#..............................#",
            "#.......................B......#",
            "#..............................#",
            "#.....?........?........?......#",
            "#...#####....ttttt....#####.....#",
            "#..............................#",
            "#.S..........................E.#",
            "############tttttttt############",
            "################################",
        ],
    },
];

pub const ARENAS: [Stage; 5] = [
    Stage {
        name: "ROOFTOP RIFT",
        ledges: &[],
        briefing: "High hook points and a sheltered street: height versus explosive cover.",
        rows: &[
            "######################",
            "#....................#",
            "#....................#",
            "#.....####..####.....#",
            "#....................#",
            "#..tttt........tttt..#",
            "#....................#",
            "#........bbbb........#",
            "#....................#",
            "#.S.2..3......4..1.R.#",
            "########tttttt########",
            "######################",
        ],
    },
    Stage {
        name: "REACTOR RING",
        ledges: &[],
        briefing: "Central cover breaks apart. Side walls and ceiling keep the ninja mobile.",
        rows: &[
            "######################",
            "#....................#",
            "#....................#",
            "#.......######.......#",
            "#....................#",
            "#..tttt........tttt..#",
            "#........bbbb........#",
            "#........b..b........#",
            "#........b..b........#",
            "#.S.2..3......4..1.R.#",
            "######tttttttttt######",
            "######################",
        ],
    },
    Stage {
        name: "ACID VIADUCT",
        ledges: &[],
        briefing: "Stay on the bridges. Bomb arcs can reach across the middle gap.",
        rows: &[
            "######################",
            "#....................#",
            "#....................#",
            "#........####........#",
            "#....................#",
            "#...####......####...#",
            "#....................#",
            "#......tttttttt......#",
            "#....................#",
            "#.S.2.....34.....1.R.#",
            "######aaaa##aaaa######",
            "######################",
        ],
    },
    Stage {
        name: "SHATTERWORKS",
        ledges: &[],
        briefing: "A breakable maze opens into long sightlines as bombs reshape the fight.",
        rows: &[
            "######################",
            "#....................#",
            "#....................#",
            "#....####....####....#",
            "#....................#",
            "#..bbb...bbbb...bbb..#",
            "#..b..............b..#",
            "#..b...bb....bb...b..#",
            "#....................#",
            "#.S.2..3......4..1.R.#",
            "########tttttt########",
            "######################",
        ],
    },
    Stage {
        name: "VERTICAL LIMIT",
        ledges: &[],
        briefing: "Three tiers reward grapples; platform and runner bombs control the landings.",
        rows: &[
            "######################",
            "#....................#",
            "#....................#",
            "#.......######.......#",
            "#....................#",
            "#..####........####..#",
            "#....................#",
            "#......tttttttt......#",
            "#....................#",
            "#.S.2..3......4..1.R.#",
            "########tttttt########",
            "######################",
        ],
    },
];

pub struct Layout {
    pub level: Level,
    pub emitters: Vec<toxic2::game::Entity>,
    pub cells: Vec<Point>,
    pub crates: Vec<usize>,
    pub toxic_tiles: Vec<usize>,
    pub acid: Vec<Point>,
    pub drones: Vec<Point>,
    pub exit: Option<Point>,
    pub boss: Option<Point>,
    pub rival: Option<Point>,
}

pub fn layout(stage: &Stage) -> Layout {
    let width = stage.rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let height = stage.rows.len();
    let mut result = Layout {
        level: Level {
            width,
            height,
            start_x: 2,
            start_y: height as i32 - 3,
            layers: vec![vec![None; width * height]; 5],
            signs: vec![],
            message: stage.briefing.into(),
        },
        cells: vec![],
        emitters: vec![],
        crates: vec![],
        toxic_tiles: vec![],
        acid: vec![],
        drones: vec![],
        exit: None,
        boss: None,
        rival: None,
    };
    for (row, line) in stage.rows.iter().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let i = row * width + col;
            let position = point(col as f64 * 64.0 + 32.0, row as f64 * 64.0 + 43.0);
            match tile {
                b'#' | b't' | b'b' => {
                    result.level.layers[2][i] = Some(2);
                    if tile == b'b' {
                        result.crates.push(i);
                    }
                    if tile == b't' {
                        result.toxic_tiles.push(i);
                    }
                }
                b'S' => {
                    result.level.start_x = col as i32;
                    result.level.start_y = row as i32;
                }
                b'R' => result.rival = Some(position),
                b'1'..=b'4' => result.emitters.push(toxic2::game::Entity::bomb_station(
                    tile - b'0',
                    position.x - 16.0,
                    position.y - 11.0,
                )),
                b'?' => result.cells.push(point(position.x, position.y - 12.0)),
                b'E' => result.exit = Some(position),
                b'B' => result.boss = Some(position),
                b'a' => result.acid.push(position),
                b'd' => result.drones.push(position),
                b'g' => result.level.layers[3][i] = Some(378),
                b's' => result.level.layers[3][i] = Some(346),
                b'l' => result.level.layers[3][i] = Some(356),
                _ => {}
            }
        }
    }
    for &(row, col, count) in stage.ledges {
        for column in col..(col + count).min(width - 1) {
            let i = row * width + column;
            result.level.layers[2][i] = Some(2);
            result.toxic_tiles.push(i);
        }
    }
    result
}
