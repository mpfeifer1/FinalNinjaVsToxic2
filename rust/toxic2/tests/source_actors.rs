use serde_json::Value;
use std::sync::OnceLock;
use toxic2::{
    assets::Assets,
    controller::{Movement, Phase},
    game::{Game, Input, Terrain, step_bot},
};

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load().unwrap())
}

fn world(rectangles: &Value) -> Terrain {
    let mut terrain = Terrain {
        width: 768,
        height: 640,
        ground: vec![0; 768 * 640 * 4],
        solid: vec![0; 768 * 640 * 4],
        revision: 0,
        conveyors: vec![],
    };
    for r in rectangles.as_array().unwrap() {
        terrain.rectangle(
            r[0].as_i64().unwrap() as i32,
            r[1].as_i64().unwrap() as i32,
            r[2].as_i64().unwrap() as i32,
            r[3].as_i64().unwrap() as i32,
            true,
        );
    }
    terrain
}

#[test]
fn goo_growth_fall_splash_reset_and_emitter_destruction_match_original_callbacks() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/actors-actionscript.json")).unwrap();
    for case in source["drips"].as_array().unwrap() {
        let terrain = world(&case["rectangles"]);
        let (dx, dy) = match case["type"].as_u64().unwrap() {
            1 => (8.0, 49.0),
            2 => (16.0, 44.0),
            _ => (21.0, 45.0),
        };
        let x = 32.0 + dx;
        let start_y = 64.0 + dy;
        let mut y = start_y;
        let mut drip = toxic2::drip::Drip::default();
        for (frame, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            if case["explode"].as_u64() == Some(frame as u64) && case["hit"] == true {
                drip.finish_after_splash = true;
            }
            drip.step(x, &mut y, start_y, &terrain);
            assert_eq!(
                y,
                expected["y"].as_f64().unwrap(),
                "{} frame {frame}",
                case["name"]
            );
            assert_eq!(drip.age, expected["age"].as_u64().unwrap() as u32);
            assert_eq!(
                drip.sprite().0.strip_prefix("drip_").unwrap(),
                expected["state"].as_str().unwrap()
            );
            assert_eq!(drip.removed, expected["removed"].as_bool().unwrap());
            assert_eq!(
                drip.finish_after_splash,
                expected["finish"].as_bool().unwrap()
            );
            assert!(assets().sprite(drip.sprite().0, "", drip.age).is_some());
        }
    }
}

#[test]
fn live_goo_cycles_through_its_source_animation_without_teleporting_on_impact() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/actors-actionscript.json")).unwrap();
    let case = &source["drips"][0];
    let mut game = Game::load(assets(), 6, false).unwrap();
    let mut entity = game
        .entities
        .iter()
        .find(|e| e.drip.is_some())
        .unwrap()
        .clone();
    entity.x = 40.0;
    entity.y = 113.0;
    entity.home_x = entity.x;
    entity.home_y = entity.y;
    game.entities = vec![entity];
    game.terrain = world(&case["rectangles"]);
    game.player.x = 300.0;
    game.player.y = 224.0;
    game.player.invulnerable = u32::MAX;
    for expected in case["frames"].as_array().unwrap() {
        game.step(Input::default(), assets());
        let entity = &game.entities[0];
        assert_eq!(entity.y, expected["y"].as_f64().unwrap());
        assert_eq!(
            entity
                .drip
                .as_ref()
                .unwrap()
                .sprite()
                .0
                .strip_prefix("drip_")
                .unwrap(),
            expected["state"].as_str().unwrap()
        );
    }
    game.entities[0].y = 191.0;
    game.entities[0].drip = Some(toxic2::drip::Drip {
        state: toxic2::drip::State::Splash,
        ..Default::default()
    });
    game.blasts.push(toxic2::game::Blast {
        x: 40.0,
        y: 224.0,
        kind: 1,
        age: 5,
    });
    game.step(Input::default(), assets());
    assert!(!game.entities[0].drip.as_ref().unwrap().finish_after_splash);
    assert!(game.entities[0].alive);

    game.blasts.clear();
    game.entities[0].y = 113.0;
    game.entities[0].drip = Some(Default::default());
    game.blasts.push(toxic2::game::Blast {
        x: 40.0,
        y: 113.0,
        kind: 1,
        age: 5,
    });
    game.step(Input::default(), assets());
    assert!(game.entities[0].drip.as_ref().unwrap().finish_after_splash);
    assert!(
        game.entities[0].alive,
        "Destroying the emitter must not erase the current drop"
    );
    for _ in 0..60 {
        game.step(Input::default(), assets());
    }
    assert!(!game.entities[0].alive);
}

#[test]
fn crawler_launch_floor_contact_turns_falls_and_jumps_match_original_actionscript() {
    use toxic2::bomb::{BasicBomb, Direction, PlayerLaunch, PlayerState};
    use toxic2::walker::Walker;
    let source: Value =
        serde_json::from_str(include_str!("fixtures/actors-actionscript.json")).unwrap();
    for case in source["walkers"].as_array().unwrap() {
        let terrain = world(&case["rectangles"]);
        let x = case["start"][0].as_f64().unwrap();
        let y = case["start"][1].as_f64().unwrap();
        let direction = if case["launch"][0] == 0 {
            Direction::Left
        } else {
            Direction::Right
        };
        let state = match case["launch"][1].as_u64().unwrap() {
            1 => PlayerState::Stand,
            2 => PlayerState::Duck,
            3 => PlayerState::Walk,
            _ => unreachable!(),
        };
        let mut body = BasicBomb::new(x, y, 0.0, 0.0, toxic2::walker::BOUNDARIES, &terrain);
        body.launch_from_player(
            PlayerLaunch {
                x,
                y,
                direction,
                state,
                vx: case["launch"][2].as_f64().unwrap(),
                vy: case["launch"][3].as_f64().unwrap(),
                vertical: false,
            },
            &terrain,
        );
        let mut walker = Walker::launch(&mut body, direction);
        for (frame, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            if case["jump"].as_u64() == Some(frame as u64) {
                walker.jump(&mut body, &terrain);
            }
            walker.step(&mut body, &terrain);
            for (key, actual) in [
                ("x", body.x),
                ("y", body.y),
                ("vx", body.vx),
                ("vy", body.vy),
            ] {
                assert!(
                    (actual - expected[key].as_f64().unwrap()).abs() < 0.00001,
                    "{} frame {frame} {key}: {actual} != {}",
                    case["name"],
                    expected[key]
                );
            }
            assert_eq!(
                walker.state as u64,
                expected["state"].as_u64().unwrap(),
                "{} frame {frame}",
                case["name"]
            );
            assert_eq!(
                body.direction,
                Some(if expected["direction"] == 0 {
                    Direction::Left
                } else {
                    Direction::Right
                })
            );
        }
    }
}

#[test]
fn three_way_boss_bullets_match_original_gravity_inertia_and_ground_sliding() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/actors-actionscript.json")).unwrap();
    for case in source["bullets"].as_array().unwrap() {
        let terrain = world(&case["rectangles"]);
        let mut bullet =
            toxic2::first_boss::Bullet::new(140.0, 64.0, case["direction"].as_u64().unwrap() as u8);
        for (frame, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            bullet.step(&terrain, [-7.0, 7.0, 7.0]);
            for (key, actual) in [
                ("x", bullet.x),
                ("y", bullet.y),
                ("vx", bullet.vx),
                ("vy", bullet.vy),
            ] {
                assert!(
                    (actual - expected[key].as_f64().unwrap()).abs() < 0.00001,
                    "direction {} frame {frame} {key}",
                    case["direction"]
                );
            }
            assert_eq!(bullet.finished, expected["finished"].as_bool().unwrap());
        }
    }
}

#[test]
fn launched_crawlers_settle_at_their_feet_instead_of_floating_eight_pixels_above_ground() {
    let mut game = Game::load(assets(), 17, false).unwrap();
    game.entities.clear();
    game.terrain = world(&serde_json::json!([[0, 128, 768, 32]]));
    game.player.x = 80.0;
    game.player.y = 128.0;
    game.player.vx = 0.0;
    game.player.vy = 0.0;
    game.player.grounded = true;
    game.player.bomb_type = 4;
    game.player.ammo = 5;
    game.player.invulnerable = u32::MAX;
    game.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        assets(),
    );
    for _ in 0..80 {
        game.step(Input::default(), assets());
    }
    let crawler = &game.bombs[0];
    assert_eq!(crawler.kind, 4);
    assert_eq!(crawler.body.boundaries.bottom, 0.0);
    assert_eq!(crawler.body.y, 128.0);
    assert_eq!(crawler.walker.state, toxic2::walker::State::Walk);
    assert_eq!(crawler.body.vx.abs(), 2.0);
}

#[test]
fn small_bots_match_executable_actionscript_fall_walk_wall_and_ledge_traces() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/actors-actionscript.json")).unwrap();
    let game = Game::load(assets(), 17, false).unwrap();
    let template = game.entities.iter().find(|e| e.id == 242).unwrap();
    for case in source["bots"].as_array().unwrap() {
        let mut bot = template.clone();
        bot.id = 900;
        bot.x = case["start"][0].as_f64().unwrap();
        bot.y = case["start"][1].as_f64().unwrap();
        bot.dir = if case["start"][2] == 0 { -1 } else { 1 };
        bot.vx = f64::from(bot.dir);
        bot.vy = 0.0;
        bot.falling = true;
        let terrain = world(&case["rectangles"]);
        for (frame, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            step_bot(&mut bot, &terrain);
            for (key, actual) in [("x", bot.x), ("y", bot.y), ("vx", bot.vx), ("vy", bot.vy)] {
                assert_eq!(
                    actual,
                    expected[key].as_f64().unwrap(),
                    "{} frame {frame} {key}",
                    case["name"]
                );
            }
            assert_eq!(bot.falling, expected["falling"].as_bool().unwrap());
            assert_eq!(bot.dir, if expected["direction"] == 0 { -1 } else { 1 });
        }
    }
}

#[test]
fn ground_support_matches_original_shallow_gaps_and_deep_ledge_balance() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/actors-actionscript.json")).unwrap();
    for case in source["support"].as_array().unwrap() {
        let mut game = Game::load(assets(), 17, false).unwrap();
        game.entities.clear();
        game.terrain = world(&case["rectangles"]);
        game.player.x = case["start"][0].as_f64().unwrap();
        game.player.y = case["start"][1].as_f64().unwrap();
        game.player.vx = 0.0;
        game.player.vy = 0.0;
        game.player.grounded = true;
        game.player.movement = Movement::default();
        game.step(Input::default(), assets());
        assert_eq!(game.player.x, case["x"].as_f64().unwrap());
        assert_eq!(game.player.y, case["y"].as_f64().unwrap());
        assert_eq!(
            game.player.movement.phase == Phase::Fall,
            case["falling"].as_bool().unwrap(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn level_seventeen_hive_bots_spawn_above_the_floor_and_leave_the_hive() {
    let mut game = Game::load(assets(), 17, false).unwrap();
    let hive = game.entities.iter().find(|e| e.id == 242).unwrap().clone();
    game.entities.retain(|e| e.id == 242);
    game.player.invulnerable = u32::MAX;
    for _ in 0..100 {
        game.step(Input::default(), assets());
    }
    let bot = game.entities.iter().find(|e| e.id == 900).unwrap().clone();
    assert_eq!(bot.y, hive.y - 12.0);
    assert_eq!(bot.x, hive.x + if bot.dir < 0 { -25.0 } else { 26.0 });
    for _ in 0..35 {
        game.step(Input::default(), assets());
    }
    let moved = game.entities.iter().find(|e| e.id == 900).unwrap();
    assert_ne!(moved.x, bot.x);
    assert!(moved.alive);
    assert_eq!(moved.vx.abs(), 1.0);
}

#[test]
fn level_seventeen_upper_left_openings_do_not_snap_the_player_down_to_grounded() {
    use toxic2::controller::on_ground;
    let mut game = Game::load(assets(), 17, false).unwrap();
    game.entities.clear();
    let opening = (64..600)
        .flat_map(|y| (32..768).map(move |x| (f64::from(x), f64::from(y))))
        .find(|&(x, y)| {
            [-12.0, 0.0, 12.0]
                .iter()
                .all(|dx| !game.terrain.collision(x + dx, y))
                && (1..=20).any(|dy| game.terrain.collision(x, y + f64::from(dy)))
                && [-14.0, 14.0]
                    .iter()
                    .any(|dx| on_ground(&game.terrain, x + dx, y))
                && [-10.0, 0.0, 10.0]
                    .iter()
                    .all(|dx| (1..=43).all(|dy| !game.terrain.collision(x + dx, y - f64::from(dy))))
        })
        .expect("A shallow opening beside an upper-left platform");
    game.player.x = opening.0;
    game.player.y = opening.1;
    game.player.vx = 0.0;
    game.player.vy = 0.0;
    game.player.grounded = true;
    game.player.movement = Movement::default();
    game.step(Input::default(), assets());
    assert!(!game.player.grounded, "Opening at {opening:?}");
    assert_eq!(game.player.y, opening.1);
    game.step(Input::default(), assets());
    assert_eq!(game.player.y, opening.1 + 1.0);
}

#[test]
fn level_seventeen_bomb_throwers_start_on_the_floor_and_can_patrol() {
    use toxic2::controller::on_ground;
    let mut game = Game::load(assets(), 17, false).unwrap();
    game.entities.retain(|e| matches!(e.id, 226 | 227));
    game.player.invulnerable = u32::MAX;
    let starts: Vec<_> = game.entities.iter().map(|e| (e.cell, e.x)).collect();
    for e in &game.entities {
        assert!(on_ground(&game.terrain, e.x, e.y));
    }
    for _ in 0..20 {
        game.step(Input::default(), assets());
    }
    for (cell, x) in starts {
        let robot = game.entities.iter().find(|e| e.cell == cell).unwrap();
        assert_ne!(robot.x, x, "Bomb thrower {} is stuck at spawn", robot.id);
    }
}
