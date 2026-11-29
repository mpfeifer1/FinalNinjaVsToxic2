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
