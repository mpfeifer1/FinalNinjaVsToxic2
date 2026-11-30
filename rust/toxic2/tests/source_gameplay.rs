use serde_json::Value;
use std::sync::OnceLock;
use toxic2::{
    assets::Assets,
    controller::{Movement, Phase},
    game::{self, Game, Input, Terrain},
};

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load().expect("Recovered original assets"))
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/gameplay-actionscript.json")).unwrap()
}

fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap()
}

fn close(actual: f64, expected: f64, context: &str) {
    assert!(
        (actual - expected).abs() < 0.00001,
        "{context}: {actual} != source {expected}"
    );
}

fn environment(rectangles: &Value) -> Game {
    let mut g = Game::load(assets(), 1, false).unwrap();
    g.entities.clear();
    g.terrain = Terrain {
        width: 768,
        height: 640,
        ground: vec![0; 768 * 640 * 4],
        solid: vec![0; 768 * 640 * 4],
        conveyors: vec![],
        revision: 0,
    };
    for r in rectangles.as_array().unwrap() {
        g.terrain.rectangle(
            r[0].as_i64().unwrap() as i32,
            r[1].as_i64().unwrap() as i32,
            r[2].as_i64().unwrap() as i32,
            r[3].as_i64().unwrap() as i32,
            true,
        );
    }
    g
}

fn phase(s: &str) -> Phase {
    match s {
        "Jump" => Phase::Jump,
        "Fall" => Phase::Fall,
        "Wall" => Phase::Wall,
        "Ground" => Phase::Ground,
        _ => panic!("Unknown source phase"),
    }
}

#[test]
fn secret_two_platforms_follow_original_collapse_masks_and_only_return_on_reload() {
    let a = assets();
    let source: Value =
        serde_json::from_str(include_str!("fixtures/environment-actionscript.json")).unwrap();
    let mut g = Game::load(a, 2, true).unwrap();
    let platform = g.entities.iter().find(|e| e.id == 262).unwrap().clone();
    g.player.x = platform.x + 16.0;
    g.player.y = platform.y;
    g.player.vx = 0.0;
    g.player.vy = 0.0;
    g.player.grounded = true;
    g.player.movement = Movement::default();
    g.player.invulnerable = u32::MAX;
    for frame in source["collapse"].as_array().unwrap() {
        g.step(Input::default(), a);
        let entity = g.entities.iter().find(|e| e.cell == platform.cell).unwrap();
        assert_eq!(entity.animation_started, Some(1));
        assert_eq!(entity.alive, !frame["removed"].as_bool().unwrap());
        let stage = frame["stage"].as_u64().unwrap() as u8;
        assert_eq!(
            toxic2::environment::collapse_stage(frame["age"].as_u64().unwrap() as u32),
            stage
        );
        let mask = a.sprite(&format!("coll_{stage}"), "", 0).unwrap();
        for y in 0..32 {
            for x in 0..32 {
                let expected = a.pixel(mask, x, y);
                let expected = if expected == [0, 255, 0, 255] {
                    [0; 4]
                } else {
                    expected
                };
                let i = ((platform.y as usize + y) * g.terrain.width + platform.x as usize + x) * 4;
                assert_eq!(
                    &g.terrain.solid[i..i + 4],
                    &expected,
                    "Stage {stage}, {x},{y}"
                );
            }
        }
    }
    for _ in 0..180 {
        g.step(Input::default(), a);
    }
    assert!(
        g.player.y > platform.y,
        "Player must fall after the platform erodes"
    );
    assert!(
        !g.entities
            .iter()
            .find(|e| e.cell == platform.cell)
            .unwrap()
            .alive
    );
    assert!(
        Game::load(a, 2, true)
            .unwrap()
            .entities
            .iter()
            .any(|e| e.cell == platform.cell && e.alive)
    );
}

#[test]
fn original_level_six_spider_art_blocks_a_laser_above_the_floor() {
    let mut g = Game::load(assets(), 6, false).unwrap();
    let mut spider = g.entities.iter().find(|e| e.id == 241).unwrap().clone();
    let mut laser = spider.clone();
    (spider.x, spider.y, spider.home_x, spider.home_y) = (336.0, 350.0, 336.0, 350.0);
    laser.id = 219;
    (laser.x, laser.y, laser.home_x, laser.home_y) = (336.0, 80.0, 336.0, 80.0);
    laser.path.clear();
    g.entities = vec![laser, spider];
    g.terrain = Terrain {
        width: 768,
        height: 640,
        ground: vec![0; 768 * 640 * 4],
        solid: vec![0; 768 * 640 * 4],
        conveyors: vec![],
        revision: 0,
    };
    g.terrain.rectangle(0, 500, 768, 32, true);
    g.player.x = 600.0;
    g.player.y = 500.0;
    g.step(Input::default(), assets());
    let blocked_y = g.beams[0].3;
    assert!(blocked_y > 80.0 && blocked_y < g.entities[1].y);
    g.entities[1].alive = false;
    g.step(Input::default(), assets());
    assert!(g.beams[0].3 >= 499.0);
    assert!(g.beams[0].3 > blocked_y + 100.0);
}

#[test]
fn original_bomb_station_finishes_collecting_before_it_can_refill_again() {
    let mut g = Game::load(assets(), 5, false).unwrap();
    let station = g.entities.iter().find(|e| e.id == 244).unwrap().clone();
    g.player.invulnerable = u32::MAX;
    for tick in 0..35 {
        g.player.x = station.x + 16.0;
        g.player.y = station.y;
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        g.player.grounded = true;
        g.step(Input::default(), assets());
        assert_eq!(
            g.entities
                .iter()
                .find(|e| e.cell == station.cell)
                .unwrap()
                .animation_started,
            Some(1),
            "Collection must not restart at tick {tick}",
        );
    }
    g.player.ammo = 1;
    g.player.x = station.x + 16.0;
    g.player.y = station.y;
    g.player.vx = 0.0;
    g.player.vy = 0.0;
    g.step(Input::default(), assets());
    assert_eq!(g.player.ammo, 5);
    assert_eq!(
        g.entities
            .iter()
            .find(|e| e.cell == station.cell)
            .unwrap()
            .animation_started,
        Some(36),
    );
}

#[test]
fn original_level_one_and_four_decorative_fans_do_not_lift_the_player() {
    for level in [1, 4] {
        let fans: Vec<_> = Game::load(assets(), level, false)
            .unwrap()
            .entities
            .into_iter()
            .filter(|entity| matches!(entity.id, 186 | 187))
            .collect();
        assert!(
            !fans.is_empty(),
            "Reported level {level} must exercise original fan locations"
        );
        for fan in fans {
            for offset in [-12.0, 16.0, 44.0] {
                let mut live = Game::load(assets(), level, false).unwrap();
                let mut baseline = Game::load(assets(), level, false).unwrap();
                live.entities
                    .retain(|entity| entity.cell == fan.cell && entity.id == fan.id);
                baseline.entities.clear();
                for game in [&mut live, &mut baseline] {
                    game.player.x = fan.x + offset;
                    game.player.y = fan.y - 16.0;
                    game.player.vx = 0.0;
                    game.player.vy = 0.0;
                    game.player.grounded = false;
                    game.player.movement = Movement::default();
                    game.player.movement.phase = Phase::Fall;
                    game.player.invulnerable = u32::MAX;
                }
                for frame in 0..90 {
                    live.step(Input::default(), assets());
                    baseline.step(Input::default(), assets());
                    assert_eq!(
                        (
                            live.player.x,
                            live.player.y,
                            live.player.vy,
                            live.player.grounded,
                            live.player.movement.phase
                        ),
                        (
                            baseline.player.x,
                            baseline.player.y,
                            baseline.player.vy,
                            baseline.player.grounded,
                            baseline.player.movement.phase
                        ),
                        "Decorative fan {} at level {level}, offset {offset}, frame {frame}",
                        fan.cell
                    );
                }
            }
        }
    }
}

fn spider_contact_arena() -> Game {
    let mut spider = Game::load(assets(), 6, false)
        .unwrap()
        .entities
        .into_iter()
        .find(|entity| entity.id == 241)
        .expect("Original level-6 spider");
    spider.x = 384.0;
    spider.y = 402.0;
    spider.home_y = 402.0;
    let mut game = environment(&serde_json::json!([[0, 416, 768, 32]]));
    game.entities.push(spider);
    game.player.x = 384.0;
    game.player.y = 385.0;
    game.player.vx = 0.0;
    game.player.vy = 3.0;
    game.player.grounded = false;
    game.player.movement = Movement::default();
    game.player.movement.phase = Phase::Fall;
    game
}

#[test]
fn spider_knockback_phase_and_cooldown_match_executed_original_player_methods() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/player-contact-actionscript.json")).unwrap();
    for case in reference["contact"].as_array().unwrap() {
        let mut game = spider_contact_arena();
        game.player.movement.phase = match case["state"].as_str().unwrap() {
            "STAND" => Phase::Ground,
            "JUMP" => Phase::Jump,
            "FALL" => Phase::Fall,
            "WALL" => Phase::Wall,
            _ => unreachable!(),
        };
        if game.player.movement.phase == Phase::Ground {
            game.player.y = 416.0;
            game.player.grounded = true;
        }
        let cooldown = case["cooldown"].as_u64().unwrap() as u32;
        game.player.invulnerable = if cooldown > 0 { cooldown + 1 } else { 0 };
        let health = game.player.health;
        game.step(Input::default(), assets());
        let damage = case["damage"].as_u64().unwrap() as u8;
        assert_eq!(game.player.health, health - damage);
        assert_eq!(
            game.player.invulnerable,
            case["resultingCooldown"].as_u64().unwrap() as u32
        );
        assert_eq!(
            game.sounds.iter().filter(|sound| **sound == "hit").count(),
            case["sounds"].as_u64().unwrap() as usize
        );
        if damage > 0 {
            assert_eq!(game.player.movement.phase, Phase::Jump);
            close(game.player.vy, number(case, "vy"), "original hit impulse");
            assert_eq!(game.player.wall, 0);
        }
    }
}

#[test]
fn spider_knockback_respects_ceiling_and_does_not_repeat_during_invulnerability() {
    let mut game = spider_contact_arena();
    game.terrain.rectangle(350, 333, 70, 10, true);
    game.step(Input::default(), assets());
    assert_eq!(game.player.movement.phase, Phase::Jump);
    let health = game.player.health;
    for _ in 0..20 {
        game.step(Input::default(), assets());
        assert!(
            game.player.y - 43.0 >= 343.0,
            "Damage must not push the player through the ceiling"
        );
        assert_eq!(game.player.health, health);
        assert!(!game.sounds.contains(&"hit"));
    }
}

#[test]
fn executable_as2_wall_inputs_and_trajectories_match_native_controller() {
    for c in fixture()["players"].as_array().unwrap() {
        let mut g = environment(&c["rectangles"]);
        let initial = &c["input"];
        g.player.x = number(initial, "x");
        g.player.y = number(initial, "y");
        g.player.vx = number(initial, "vx");
        g.player.vy = number(initial, "vy");
        g.player.facing = number(initial, "facing") as i8;
        g.player.grounded = false;
        g.player.movement = Movement::default();
        g.player.movement.phase = phase(initial["phase"].as_str().unwrap());
        for (frame, (input, expected)) in c["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .zip(c["frames"].as_array().unwrap())
            .enumerate()
        {
            g.step(
                Input {
                    horizontal: toxic2::controller::horizontal_input(
                        input["left"].as_bool().unwrap(),
                        input["right"].as_bool().unwrap(),
                        number(input, "last") as i8,
                    ),
                    jump: input["jump"].as_bool().unwrap(),
                    ..Input::default()
                },
                assets(),
            );
            let context = format!("{} frame {}", c["name"], frame + 1);
            for (name, value) in [
                ("x", g.player.x),
                ("y", g.player.y),
                ("vx", g.player.vx),
                ("vy", g.player.vy),
            ] {
                close(value, number(expected, name), &format!("{context} {name}"));
            }
            assert_eq!(
                g.player.movement.phase,
                phase(expected["phase"].as_str().unwrap()),
                "{context}"
            );
            assert_eq!(
                g.player.facing,
                number(expected, "facing") as i8,
                "{context}"
            );
            assert_eq!(
                g.player.movement.wall_count,
                number(expected, "wall_count") as u32,
                "{context}"
            );
            assert_eq!(
                g.player.movement.fall_count,
                number(expected, "fall_count") as u32,
                "{context}"
            );
            assert_eq!(
                g.player.movement.can_jump,
                expected["can_jump"].as_bool().unwrap(),
                "{context}"
            );
        }
    }
}

#[test]
fn executable_as2_robot_spawn_floor_slope_fall_wall_and_ledge_match() {
    let original = Game::load(assets(), 1, false).unwrap();
    let template = original
        .entities
        .iter()
        .find(|e| matches!(e.id, 207 | 208))
        .unwrap();
    assert!(
        toxic2::controller::on_ground(&original.terrain, template.x, template.y),
        "The first enemy on the original first map must spawn on, not inside, its floor"
    );
    for c in fixture()["robots"].as_array().unwrap() {
        let g = environment(&c["rectangles"]);
        let mut e = template.clone();
        e.x = number(&c["input"], "x");
        e.y = number(&c["input"], "y");
        e.dir = number(&c["input"], "facing") as i8;
        game::init_basic_robot(&mut e, &g.terrain);
        for (frame, expected) in std::iter::once(&c["initial"])
            .chain(c["frames"].as_array().unwrap().iter())
            .enumerate()
        {
            if frame > 0 {
                game::step_basic_robot(&mut e, &g.terrain);
            }
            for (name, value) in [("x", e.x), ("y", e.y), ("vx", e.vx), ("vy", e.vy)] {
                close(
                    value,
                    number(expected, name),
                    &format!("{} frame {frame} {name}", c["name"]),
                );
            }
            assert_eq!(e.dir, number(expected, "facing") as i8);
            assert_eq!(e.falling, expected["falling"].as_bool().unwrap());
        }
    }
}

#[test]
fn original_timeline_registration_and_robot_render_bounds_are_preserved() {
    let f = fixture();
    for r in f["registrations"].as_array().unwrap() {
        let name = r["name"].as_str().unwrap();
        let state = r["label"].as_str().unwrap();
        assert_eq!(
            assets().metadata.animations[name].states[state],
            number(r, "child") as u32
        );
        for (actual, expected) in assets()
            .registration(name, state)
            .iter()
            .zip(r["matrix"].as_array().unwrap())
        {
            close(
                f64::from(*actual),
                expected.as_f64().unwrap(),
                &format!("{name}:{state}"),
            );
        }
    }
    for r in f["robotGeometry"].as_array().unwrap() {
        let geometry = assets()
            .sprite_geometry("basic_robot", "walk_right", 0, r["flip"].as_bool().unwrap())
            .unwrap();
        for (actual, expected) in geometry.bounds.iter().zip(r["bounds"].as_array().unwrap()) {
            close(
                f64::from(*actual),
                expected.as_f64().unwrap(),
                "Robot framebuffer placement",
            );
        }
        assert_eq!(geometry.flip_x, r["flip_x"].as_bool().unwrap());
        assert_eq!(geometry.flip_y, r["flip_y"].as_bool().unwrap());
    }
}

#[test]
fn zapper_scan_zap_cooldown_and_offscreen_clocks_match_executed_original_methods() {
    for trace in fixture()["zapperCases"].as_array().unwrap() {
        let mut zapper = toxic2::zapper::Zapper::default();
        let origin = [
            trace["origin"][0].as_f64().unwrap(),
            trace["origin"][1].as_f64().unwrap(),
        ];
        let size = [
            trace["size"][0].as_f64().unwrap(),
            trace["size"][1].as_f64().unwrap(),
        ];
        for expected in trace["frames"].as_array().unwrap() {
            let hit = zapper.step(
                expected["visible"].as_bool().unwrap(),
                origin,
                size,
                |x, y| {
                    trace["boxes"].as_array().unwrap().iter().position(|b| {
                        let bx = b[0].as_f64().unwrap();
                        let by = b[1].as_f64().unwrap();
                        x >= bx
                            && x < bx + b[2].as_f64().unwrap()
                            && y >= by
                            && y < by + b[3].as_f64().unwrap()
                    })
                },
            );
            for (name, actual) in [
                ("angle", i64::from(zapper.angle)),
                ("direction", i64::from(zapper.direction)),
                ("state", i64::from(zapper.state)),
                ("zap_count", i64::from(zapper.zap_count)),
                ("wait_count", i64::from(zapper.wait_count)),
            ] {
                assert_eq!(
                    actual,
                    expected[name].as_i64().unwrap(),
                    "{}: {name}",
                    trace["name"]
                );
            }
            assert_eq!(
                hit.into_iter().collect::<Vec<_>>(),
                expected["hits"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| n.as_u64().unwrap() as usize)
                    .collect::<Vec<_>>()
            );
            match zapper.beam {
                Some(beam) => {
                    for (actual, expected) in
                        beam.into_iter().zip(expected["beam"].as_array().unwrap())
                    {
                        close(actual, expected.as_f64().unwrap(), "original zap endpoint");
                    }
                }
                None => assert!(expected["beam"].is_null()),
            }
        }
    }
}

fn zapper_arena() -> Game {
    let mut game = environment(&serde_json::json!([[0, 608, 768, 32]]));
    let zapper = Game::load(assets(), 6, true)
        .unwrap()
        .entities
        .into_iter()
        .find(|e| e.id == 228 && e.x == 304.0 && e.y == 320.0)
        .expect("Original secret-6 zapper at tile origin");
    game.entities.push(zapper);
    game.player.x = 304.0;
    game.player.y = 450.0;
    game.player.grounded = false;
    game.player.movement.phase = Phase::Fall;
    game
}

#[test]
fn original_secret_six_zappers_detonate_all_bomb_types_without_becoming_enemies() {
    for kind in 1..=4 {
        let mut game = zapper_arena();
        game.bombs.push(game::Bomb {
            body: toxic2::bomb::BasicBomb::new(
                301.0,
                420.0,
                0.0,
                0.0,
                toxic2::bomb::Boundaries {
                    left: -7.0,
                    right: 7.0,
                    top: -8.0,
                    bottom: 8.0,
                },
                &game.terrain,
            ),
            kind,
            age: 0,
            pulses: 0,
            digging: false,
            dig_dir: (0.0, 1.0),
            digger_animation: toxic2::digger::DiggerAnimation::default(),
            walker: toxic2::walker::Walker::default(),
        });
        game.step(Input::default(), assets());
        assert_eq!(
            game.entities[0].zapper.as_ref().unwrap().state,
            1,
            "Bomb type {kind} should be zapped: {:?}, bomb={:?}, image={:?}",
            game.entities[0].zapper,
            game.bombs
                .first()
                .map(|b| (b.body.x, b.body.y, b.body.vx, b.body.vy)),
            assets()
                .sprite_geometry("basic_bomb", "default", 1, false)
                .map(|g| g.bounds)
        );
        assert!(game.blasts.iter().any(|b| b.kind == kind));
        if kind == 3 {
            assert!(game.bombs[0].digging);
            assert_eq!(game.bombs[0].pulses, 1);
        } else {
            assert!(game.bombs.is_empty());
        }
    }
    let mut game = zapper_arena();
    game.player.y = 335.0;
    let health = game.player.health;
    game.step(Input::default(), assets());
    assert_eq!(
        game.player.health, health,
        "Touching a safe zapper must not hurt the player"
    );
    game.player.x = 600.0;
    game.blasts.push(game::Blast {
        x: 304.0,
        y: 320.0,
        kind: 1,
        age: 4,
    });
    game.step(Input::default(), assets());
    assert!(
        game.entities[0].alive,
        "Safe zappers must not be killed by bombs"
    );
}

#[test]
fn level_six_secret_camera_matches_original_restriction_trigger_and_reveal() {
    for trace in fixture()["secretScrolls"].as_array().unwrap() {
        let mut game = Game::load(
            assets(),
            number(trace, "number") as usize,
            trace["secret"].as_bool().unwrap(),
        )
        .unwrap();
        game.entities.clear();
        for frame in trace["frames"].as_array().unwrap() {
            game.player.x = frame["trigger"][0].as_f64().unwrap();
            game.player.y = frame["trigger"][1].as_f64().unwrap();
            game.player.vx = 0.0;
            game.player.vy = 0.0;
            game.player.invulnerable = u32::MAX;
            game.step(Input::default(), assets());
            let scroll = game.camera_position(
                frame["focus"][0].as_f64().unwrap(),
                frame["focus"][1].as_f64().unwrap(),
            );
            for (actual, expected) in scroll.iter().zip(frame["scroll"].as_array().unwrap()) {
                close(
                    *actual,
                    expected.as_f64().unwrap(),
                    trace["name"].as_str().unwrap(),
                );
            }
        }
    }
}

#[test]
fn actual_level_six_secret_stays_hidden_until_the_bombed_passage_is_entered() {
    let mut game = Game::load(assets(), 6, false).unwrap();
    let secret = game.entities.iter().find(|e| e.id == 272).unwrap().clone();
    game.entities.clear();
    game.player.x = 1790.0;
    game.player.y = 1280.0;
    game.player.vx = 0.0;
    game.player.vy = 0.0;
    game.player.grounded = true;
    game.player.movement = Movement::default();
    for _ in 0..40 {
        game.step(
            Input {
                horizontal: 1,
                ..Input::default()
            },
            assets(),
        );
    }
    assert!(
        game.player.x < 1860.0,
        "Original wall must obstruct the passage"
    );
    let right = |g: &Game| 550.0 - g.camera_position(g.player.x, g.player.y)[0];
    assert!(
        right(&game) < secret.x - 15.0,
        "The blue pad must stay off-screen"
    );
    for (x, y) in [
        (1836.0, 1236.0),
        (1864.0, 1236.0),
        (1836.0, 1258.0),
        (1864.0, 1258.0),
    ] {
        game.terrain.blast(assets(), x, y);
    }
    assert!(
        right(&game) < secret.x - 15.0,
        "Bombing alone must not reveal the room"
    );
    for _ in 0..100 {
        game.step(
            Input {
                horizontal: 1,
                ..Input::default()
            },
            assets(),
        );
    }
    assert!(
        game.player.x > 1860.0,
        "Player must enter through the opened passage"
    );
    assert!(
        right(&game) > secret.x + 32.0,
        "Entering must release the camera to reveal the pad"
    );
}

#[test]
fn executable_as2_background_selection_scroll_registration_and_bitmap_copies_match() {
    let f = fixture();
    assert_eq!(
        assets().metadata.backgrounds.len(),
        f["backgrounds"].as_array().unwrap().len()
    );
    for r in f["backgrounds"].as_array().unwrap() {
        let name = r["name"].as_str().unwrap();
        let layer = &assets().metadata.backgrounds[name];
        assert_eq!(layer.id, number(r, "id") as u32);
        assert!(
            number(r, "depth") < number(&f, "gameDepth"),
            "Both source layers are behind the game"
        );
        let size = image::image_dimensions(assets().root.join(&layer.file)).unwrap();
        assert_eq!(
            [size.0, size.1],
            [
                r["size"][0].as_f64().unwrap() as u32,
                r["size"][1].as_f64().unwrap() as u32
            ]
        );
        for (actual, expected) in layer.origin.iter().zip(r["origin"].as_array().unwrap()) {
            close(
                f64::from(*actual),
                expected.as_f64().unwrap(),
                "Background registration",
            );
        }
    }
    for r in f["scrolls"].as_array().unwrap() {
        let scroll = game::scroll_position(
            number(r, "width") as usize,
            number(r, "height") as usize,
            r["player"][0].as_f64().unwrap(),
            r["player"][1].as_f64().unwrap(),
        );
        for (name, actual) in [
            ("scroll", scroll),
            ("pipes", game::parallax_position("pipes", scroll)),
            ("big_pipes", game::parallax_position("big_pipes", scroll)),
        ] {
            for (actual, expected) in actual.iter().zip(r[name].as_array().unwrap()) {
                close(*actual, expected.as_f64().unwrap(), name);
            }
        }
    }
    for r in f["backgroundTiles"].as_array().unwrap() {
        let name = r["name"].as_str().unwrap();
        let id = name.strip_prefix("tile_").unwrap().parse().unwrap();
        let rect = assets().sprite(name, "", 0).unwrap();
        let position = game::background_tile_position(
            number(r, "row") as usize,
            number(r, "col") as usize,
            id,
        );
        for (field, actual) in [
            ("position", position),
            ("size", game::background_tile_size(id, [rect[2], rect[3]])),
        ] {
            for (actual, expected) in actual.iter().zip(r[field].as_array().unwrap()) {
                close(f64::from(*actual), expected.as_f64().unwrap(), name);
            }
        }
    }
}
