use serde_json::Value;
use std::{fs, path::PathBuf};
use toxic2::{
    bomb::{BasicBomb, Boundaries, CollisionWorld, Direction, PlayerLaunch, PlayerState},
    level::Level,
    path::{Path, TilePoint},
};

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn close(actual: f64, expected: f64, context: &str) {
    assert!(
        (actual - expected).abs() <= 1e-11 * expected.abs().max(1.0),
        "{context}: {actual} != {expected}"
    );
}

struct World<'a>(&'a str);

impl CollisionWorld for World<'_> {
    fn scenery_collision(&self, x: f64, y: f64) -> bool {
        match self.0 {
            "floor" | "conveyor" => y >= 64.0,
            "ceiling" => y <= -32.0,
            "right" => x >= 64.0,
            "left" => x <= -32.0,
            "ledge" => y >= 64.0 && x < 40.0,
            "empty" => false,
            _ => panic!("Unknown test world"),
        }
    }

    fn conveyor_speed(&self, bomb: &BasicBomb) -> Option<f64> {
        if self.0 == "conveyor" || (self.0 == "ledge" && bomb.x < 40.0) {
            Some(3.0)
        } else {
            None
        }
    }
}

#[test]
fn bombs_match_original_actionscript_across_launches_bounces_and_conveyors() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/actionscript.json")).unwrap();
    let bounds = &reference["boundaries"];
    let bounds = Boundaries {
        left: number(bounds, "left"),
        right: number(bounds, "right"),
        top: number(bounds, "top"),
        bottom: number(bounds, "bottom"),
    };
    for (case_number, case) in reference["bombs"].as_array().unwrap().iter().enumerate() {
        let world = World(case["world"].as_str().unwrap());
        let input = &case["input"];
        let mut bomb = BasicBomb::new(
            number(input, "x"),
            number(input, "y"),
            number(input, "vx"),
            number(input, "vy"),
            bounds,
            &world,
        );
        if let Some(launch) = case["launch"].as_object() {
            let launch = Value::Object(launch.clone());
            bomb.launch_from_player(
                PlayerLaunch {
                    x: number(&launch, "x"),
                    y: number(&launch, "y"),
                    vx: number(&launch, "vx"),
                    vy: number(&launch, "vy"),
                    direction: if launch["direction"] == 0 {
                        Direction::Left
                    } else {
                        Direction::Right
                    },
                    state: match launch["state"].as_u64().unwrap() {
                        1 => PlayerState::Stand,
                        2 => PlayerState::Duck,
                        3 => PlayerState::Walk,
                        4 => PlayerState::Jump,
                        5 => PlayerState::Fall,
                        _ => panic!("Unexpected launch state"),
                    },
                    vertical: launch["vertical"].as_bool().unwrap(),
                },
                &world,
            );
        }
        for (frame_number, frame) in case["frames"].as_array().unwrap().iter().enumerate() {
            bomb.step(&world);
            let context = format!("case {case_number}, frame {frame_number}");
            close(bomb.x, number(frame, "x"), &context);
            close(bomb.y, number(frame, "y"), &context);
            close(bomb.vx, number(frame, "vx"), &context);
            close(bomb.vy, number(frame, "vy"), &context);
            let direction = frame["direction"].as_u64().map(|value| {
                if value == 0 {
                    Direction::Left
                } else {
                    Direction::Right
                }
            });
            assert_eq!(bomb.direction, direction, "{context}");
            assert_eq!(bomb.landed, frame["landed"].as_bool().unwrap(), "{context}");
            assert_eq!(
                bomb.on_conveyor,
                frame["on_conveyor"].as_bool().unwrap(),
                "{context}"
            );
            assert_eq!(
                bomb.previous_conveyor,
                frame["previous_conveyor"].as_bool().unwrap(),
                "{context}"
            );
        }
    }
}

#[test]
fn platform_bomb_launches_match_original_markers_velocities_and_five_tick_freeze() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/bomb-laser-actionscript.json")).unwrap();
    struct PlatformWorld<'a>(&'a str);
    impl CollisionWorld for PlatformWorld<'_> {
        fn scenery_collision(&self, x: f64, y: f64) -> bool {
            match self.0 {
                "floor" => y >= 240.0,
                "right" => x >= 350.0,
                _ => false,
            }
        }
        fn conveyor_speed(&self, _: &BasicBomb) -> Option<f64> {
            panic!("Platform bombs do not follow conveyors");
        }
    }
    for case in reference["platform"].as_array().unwrap() {
        let state = match case["state"].as_str().unwrap() {
            "STAND" => PlayerState::Stand,
            "DUCK" => PlayerState::Duck,
            "WALK" => PlayerState::Walk,
            "JUMP" => PlayerState::Jump,
            "FALL" => PlayerState::Fall,
            _ => unreachable!(),
        };
        let direction = if case["dir"] == "LEFT" {
            Direction::Left
        } else {
            Direction::Right
        };
        let offset = toxic2::bomb::player_bomb_offset(true, state, direction);
        assert_eq!(
            offset,
            [
                case["offset"][0].as_f64().unwrap(),
                case["offset"][1].as_f64().unwrap()
            ]
        );
        let bounds = &reference["boundaries"];
        let world = PlatformWorld(case["world"].as_str().unwrap());
        let mut b = BasicBomb::new(
            0.0,
            0.0,
            0.0,
            0.0,
            Boundaries {
                left: number(bounds, "left"),
                right: number(bounds, "right"),
                top: number(bounds, "top"),
                bottom: number(bounds, "bottom"),
            },
            &world,
        );
        b.launch_platform_from_player(PlayerLaunch {
            x: 320.0 + offset[0],
            y: 208.0 + offset[1],
            direction,
            state,
            vx: if direction == Direction::Left {
                -8.0
            } else {
                8.0
            },
            vy: if state == PlayerState::Jump {
                -8.0
            } else {
                8.0
            },
            vertical: case["vertical"].as_bool().unwrap(),
        });
        for (tick, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            if tick < 4 {
                b.step_platform(&world);
            } else if tick == 4 {
                b.x = b.x.round();
                b.y = b.y.round();
            }
            close(b.x, number(expected, "x"), "platform x");
            close(b.y, number(expected, "y"), "platform y");
            close(b.vx, number(expected, "vx"), "platform vx");
            close(b.vy, number(expected, "vy"), "platform vy");
        }
    }
    for state in [
        PlayerState::Stand,
        PlayerState::Duck,
        PlayerState::Walk,
        PlayerState::Jump,
        PlayerState::Fall,
    ] {
        for direction in [Direction::Left, Direction::Right] {
            let name = format!("{state:?}_{direction:?}").to_lowercase();
            let expected = &reference["markers"][name]["bomb_start_pos"];
            let offset = toxic2::bomb::player_bomb_offset(false, state, direction);
            assert_eq!(
                offset,
                [expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap()]
            );
        }
    }
}

#[test]
fn laser_endpoints_match_original_scenery_enemy_and_bomb_obstructions() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/bomb-laser-actionscript.json")).unwrap();
    for case in reference["laser"].as_array().unwrap() {
        let endpoint = toxic2::laser::endpoint(
            [320.0, 160.0],
            case["degrees"].as_i64().unwrap() as i32,
            [1200.0, 900.0],
            |x, y| {
                case["blocker"] != "none" && (x >= 500.0 || y >= 330.0 || x <= 100.0 || y <= 50.0)
            },
        );
        for (axis, actual) in endpoint.into_iter().enumerate() {
            close(
                actual,
                case["endpoint"][axis].as_f64().unwrap(),
                &case.to_string(),
            );
        }
    }
}

#[test]
fn bomb_and_laser_source_reference_is_current() {
    let output = std::process::Command::new("node")
        .args(["reference-bomb-laser.mjs", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Node is required for recovered ActionScript comparisons");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn loads_all_main_and_secret_maps_with_paths_and_information_text() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("toxic2");
    let mut main = 0;
    let mut secret = 0;
    for file in fs::read_dir(&assets).unwrap() {
        let file = file.unwrap().path();
        if file.extension().is_none_or(|value| value != "xml") {
            continue;
        }
        let xml = fs::read_to_string(&file).unwrap();
        let level = Level::from_xml(&xml).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        for grid in [
            &level.ground,
            &level.solid,
            &level.objects,
            &level.background,
        ] {
            assert_eq!(grid.len(), level.cols * level.rows);
        }
        for path in level.lasers.iter().chain(&level.holograms) {
            assert!(!path.points.is_empty());
        }
        if file
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("secret")
        {
            secret += 1;
        } else {
            main += 1;
        }
    }
    assert_eq!((main, secret), (20, 10));
    let first = Level::from_xml(&fs::read_to_string(assets.join("level01.xml")).unwrap()).unwrap();
    assert!(
        first
            .texts
            .iter()
            .any(|text| text.text.contains("you hacked me"))
    );
}

#[test]
fn hologram_names_skip_the_start_and_preserve_unmatched_slots() {
    let mut path = Path::new(1, 2);
    path.add_point(3, 4);
    path.add_point(5, 6);
    path.add_holo_tile("far".into(), 5, 6);
    assert_eq!(
        path.names,
        vec![Some(String::new()), None, Some("far".into())]
    );
    path.add_holo_tile("start-is-not-matched".into(), 1, 2);
    assert_eq!(path.names[3].as_deref(), Some("start-is-not-matched"));
    assert_eq!(path.points[0], TilePoint { row: 1, col: 2 });
}

#[test]
fn level_parser_retains_path_order_and_decodes_text_entities() {
    let xml = "<toxic cols='1' rows='1'><ground>1</ground><solid>2</solid>\
        <object>3</object><bg>4</bg><lasers><path>2,3:5,7:2,3</path></lasers>\
        <texts><text row='4' col='5' str='A &amp; B|next'/></texts>\
        <holograms><holo>1,2:3,4</holo></holograms></toxic>";
    let level = Level::from_xml(xml).unwrap();
    assert_eq!(level.lasers[0].points[1], TilePoint { row: 5, col: 7 });
    assert_eq!(level.lasers[0].points[2], TilePoint { row: 2, col: 3 });
    assert_eq!(level.texts[0].text, "A & B|next");
    assert_eq!(level.holograms[0].points[1], TilePoint { row: 3, col: 4 });
    assert!(Level::from_xml(&xml.replace("<ground>1</ground>", "<ground>1,2</ground>")).is_err());
}
