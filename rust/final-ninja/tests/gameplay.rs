#![allow(unused_crate_dependencies)]

use final_ninja::{
    game::{Game, Input, Rope, Shot, ShotKind, Status, point},
    level::Level,
    progress::Progress,
};

fn arena() -> Level {
    let (width, height) = (20, 12);
    let mut layers = vec![vec![Some(0); width * height]; 5];
    for column in 0..width {
        layers[2][width + column] = Some(2);
        layers[2][10 * width + column] = Some(2);
    }
    Level {
        width,
        height,
        start_x: 2,
        start_y: 9,
        layers,
        signs: Vec::new(),
        message: String::new(),
    }
}
fn neutral(game: &mut Game, frames: usize) {
    for _ in 0..frames {
        game.step(Input::default());
    }
}

#[test]
fn running_and_variable_jump_land_on_original_tile_geometry() {
    let mut game = Game::new(arena()).unwrap();
    neutral(&mut game, 2);
    assert!(game.player.grounded);
    let start = game.player.pos;
    for _ in 0..20 {
        game.step(Input {
            horizontal: 1,
            ..Default::default()
        });
    }
    assert!(game.player.pos.x > start.x + 150.0);
    assert_eq!(game.player.pos.y, start.y);
    let mut high = Game::new(arena()).unwrap();
    let mut low = Game::new(arena()).unwrap();
    neutral(&mut high, 1);
    neutral(&mut low, 1);
    let (mut high_y, mut low_y) = (high.player.pos.y, low.player.pos.y);
    for tick in 0..90 {
        high.step(Input {
            jump: tick < 16,
            ..Default::default()
        });
        low.step(Input {
            jump: tick == 0,
            ..Default::default()
        });
        high_y = high_y.min(high.player.pos.y);
        low_y = low_y.min(low.player.pos.y);
    }
    assert!(
        high_y < low_y - 20.0,
        "Held jump must rise higher: {high_y}, {low_y}"
    );
    assert!(high.player.grounded && low.player.grounded);
    assert_eq!(high.player.pos.y, start.y);
}

#[test]
fn held_mouse_attaches_climbs_and_releases_a_physical_rope() {
    let mut game = Game::new(arena()).unwrap();
    for _ in 0..25 {
        game.step(Input {
            mouse: true,
            aim: point(160.0, 0.0),
            ..Default::default()
        });
    }
    let before = game
        .player
        .rope
        .as_ref()
        .expect("Hook must reach ceiling")
        .length;
    let original_y = game.player.pos.y;
    for _ in 0..20 {
        game.step(Input {
            mouse: true,
            jump: true,
            ..Default::default()
        });
    }
    assert!(game.player.rope.as_ref().unwrap().length < before - 100.0);
    assert!(game.player.pos.y < original_y - 100.0);
    game.step(Input::default());
    assert!(game.player.rope.is_none());
}

#[test]
fn rope_wraps_an_obstruction_and_unwraps_when_visible() {
    let mut level = arena();
    level.layers[2][3 * level.width + 4] = Some(2);
    let mut game = Game::new(level).unwrap();
    game.player.pos = point(400.0, 280.0);
    game.player.previous = game.player.pos;
    game.player.rope = Some(Rope {
        nodes: vec![point(220.0, 180.0)],
        length: 400.0,
        speed: 3.0,
    });
    game.step(Input {
        mouse: true,
        ..Default::default()
    });
    assert!(game.player.rope.as_ref().unwrap().nodes.len() > 1);
    game.player.pos = point(220.0, 300.0);
    game.player.previous = game.player.pos;
    game.step(Input {
        mouse: true,
        ..Default::default()
    });
    assert_eq!(game.player.rope.as_ref().unwrap().nodes.len(), 1);
}

#[test]
fn climbing_reaches_wall_hook_and_auto_jumps_but_not_under_a_ceiling_or_in_midair() {
    for (x, pivot_x) in [(372.0, 383.8), (460.0, 448.2)] {
        let mut level = arena();
        for row in 2..10 {
            level.layers[2][row * level.width + 6] = Some(2);
        }
        let mut game = Game::new(level).unwrap();
        for _ in 0..3 {
            game.step(Input {
                mouse: true,
                ..Default::default()
            });
        }
        game.shots.clear();
        game.player.pos = point(x, 520.0);
        game.player.previous = game.player.pos;
        game.player.rope = Some(Rope {
            nodes: vec![point(pivot_x, 300.0)],
            length: 221.0,
            speed: 3.0,
        });
        for _ in 0..100 {
            game.step(Input {
                mouse: true,
                jump: true,
                ..Default::default()
            });
            if game.player.rope.is_none() {
                break;
            }
        }
        assert!(
            game.player.rope.is_none(),
            "Climbing must exit the wall hook: {:?}",
            game.player
        );
        assert!(game.player.pos.y < 342.0);
        assert!(
            game.player.pos.y < game.player.previous.y,
            "Exit must launch upward"
        );
    }
    for blocked in [false, true] {
        let mut level = arena();
        let y = if blocked {
            level.layers[2][4 * level.width + 5] = Some(2);
            level.layers[2][5 * level.width + 6] = Some(2);
            341.0
        } else {
            330.0
        };
        let mut game = Game::new(level).unwrap();
        for _ in 0..3 {
            game.step(Input {
                mouse: true,
                ..Default::default()
            });
        }
        game.shots.clear();
        game.player.pos = point(372.0, y);
        game.player.previous = game.player.pos;
        game.player.rope = Some(Rope {
            nodes: vec![point(383.8, y - 30.0)],
            length: 32.0,
            speed: 3.0,
        });
        game.step(Input {
            mouse: true,
            jump: true,
            ..Default::default()
        });
        assert!(
            game.player.rope.is_some(),
            "Do not auto-jump without wall contact and head clearance"
        );
    }
}

#[test]
fn projectiles_cannot_tunnel_through_a_wall_or_complete_a_distant_exit() {
    let mut level = arena();
    level.layers[2][9 * level.width + 4] = Some(2);
    level.layers[3][9 * level.width + 5] = Some(377);
    level.layers[3][9 * level.width + 8] = Some(390);
    let mut game = Game::new(level).unwrap();
    game.shots.push(Shot {
        pos: point(180.0, 619.0),
        velocity: point(300.0, 0.0),
        kind: ShotKind::Star,
        life: 5,
    });
    game.step(Input::default());
    assert_eq!(game.actors[0].health, 2);
    assert!(game.shots.is_empty());
    game.player.pos = point(498.0, 608.0);
    game.player.previous = game.player.pos;
    game.shots.push(Shot {
        pos: point(510.0, 608.0),
        velocity: point(60.0, 0.0),
        kind: ShotKind::Star,
        life: 5,
    });
    game.step(Input::default());
    assert_eq!(game.status, Status::Playing);
    game.player.pos = point(543.0, 608.0);
    game.player.previous = game.player.pos;
    game.step(Input::default());
    assert_eq!(game.status, Status::Complete);
}

#[test]
fn shuriken_collect_cash_and_health_while_damage_has_a_grace_period() {
    let mut level = arena();
    level.layers[3][9 * level.width + 3] = Some(375);
    level.layers[3][9 * level.width + 4] = Some(376);
    let mut game = Game::new(level).unwrap();
    game.hurt();
    game.hurt();
    assert_eq!(game.player.health, 2);
    game.shots.push(Shot {
        pos: point(180.0, 625.0),
        velocity: point(140.0, 0.0),
        kind: ShotKind::Star,
        life: 10,
    });
    game.step(Input::default());
    assert_eq!((game.coins, game.score, game.player.health), (1, 50, 3));
    neutral(&mut game, 61);
    game.hurt();
    assert_eq!(game.player.health, 2);
}

#[test]
fn scanners_detect_visible_ninja_but_ignore_grounded_cloak() {
    let mut level = arena();
    level.layers[3][9 * level.width + 5] = Some(349);
    let mut visible = Game::new(level.clone()).unwrap();
    let mut cloaked = Game::new(level).unwrap();
    for _ in 0..70 {
        visible.step(Input::default());
        cloaked.step(Input {
            down: true,
            ..Default::default()
        });
    }
    assert!(visible.alert_ticks > 0);
    assert_eq!(cloaked.alert_ticks, 0);
    assert!(cloaked.player.cloaked);
}

#[test]
fn blade_guards_deflect_until_their_recovery_window() {
    let mut level = arena();
    level.layers[3][9 * level.width + 6] = Some(379);
    let mut game = Game::new(level).unwrap();
    game.actors[0].mode = 6;
    let fire = |game: &mut Game| {
        let target = game.actors[0].center();
        game.shots.push(Shot {
            pos: point(target.x - 25.0, target.y),
            velocity: point(30.0, 0.0),
            kind: ShotKind::Star,
            life: 3,
        });
        game.step(Input::default());
    };
    fire(&mut game);
    assert_eq!(game.actors[0].health, 3);
    assert_eq!(game.actors[0].mode, 7);
    for _ in 0..3 {
        game.actors[0].mode = 4;
        game.actors[0].state_ticks = 0;
        fire(&mut game);
    }
    assert!(!game.actors[0].alive());
    assert_eq!(game.score, 70);
}

#[test]
fn alerts_activate_gates_and_spawn_one_child_at_a_time() {
    let mut level = arena();
    level.layers[2][9 * level.width + 5] = Some(354);
    level.layers[2][9 * level.width + 7] = Some(363);
    level.layers[3][9 * level.width + 7] = Some(335);
    let mut game = Game::new(level).unwrap();
    assert!(!game.map.solid(352.0, 608.0));
    assert!(game.actors.is_empty());
    game.alert_ticks = 5;
    game.alert_presentation.alpha = 1.0;
    game.step(Input::default());
    assert!(game.map.solid(352.0, 608.0));
    assert_eq!(game.actors.len(), 1);
    assert!(!game.map.solid(game.actors[0].pos.x, game.actors[0].pos.y));
    game.step(Input::default());
    assert_eq!(game.actors.len(), 1);
    game.actors[0].health = 0;
    game.step(Input::default());
    assert_eq!(game.actors.len(), 2);
    neutral(&mut game, 3);
    assert!(!game.map.solid(352.0, 608.0));
}

#[test]
fn falling_out_of_the_map_ends_the_run_and_retry_restores_the_stage() {
    let level = arena();
    let mut game = Game::new(level.clone()).unwrap();
    game.player.pos.y = 900.0;
    game.player.previous = game.player.pos;
    game.step(Input::default());
    assert_eq!(game.status, Status::Dead);
    let location = game.player.pos;
    game.step(Input {
        horizontal: 1,
        ..Default::default()
    });
    assert_eq!(game.player.pos, location);
    let retry = Game::new(level).unwrap();
    assert_eq!(
        (retry.status, retry.player.health, retry.coins),
        (Status::Playing, 3, 0)
    );
    assert_eq!(retry.player.pos, point(160.0, 619.0));
}

#[test]
fn second_boss_has_a_turning_window_before_the_chainsaw_becomes_dangerous() {
    let mut level = arena();
    level.layers[3][9 * level.width + 6] = Some(382);
    let mut game = Game::new(level).unwrap();
    let boss = game.actors[0].pos;
    game.player.pos = point(boss.x - 100.0, boss.y + 10.0);
    game.player.previous = game.player.pos;
    neutral(&mut game, 19);
    assert_eq!(game.player.health, 3);
    assert_eq!(game.actors[0].sword_angle, -95.0);
    neutral(&mut game, 1);
    assert_eq!(game.actors[0].sword_angle, -99.0);
    assert_eq!(game.player.health, 2);
}

#[test]
fn defeating_boss_advances_only_after_the_death_sequence() {
    let mut level = arena();
    level.layers[3][9 * level.width + 6] = Some(381);
    let mut game = Game::new(level).unwrap();
    game.actors[0].health = 1;
    let center = game.actors[0].center();
    game.shots.push(Shot {
        pos: point(center.x - 50.0, center.y),
        velocity: point(100.0, 0.0),
        kind: ShotKind::Star,
        life: 5,
    });
    game.step(Input::default());
    assert!(!game.actors[0].alive());
    assert_eq!(game.score, 1000);
    assert_eq!(game.status, Status::Playing);
    neutral(&mut game, 74);
    assert_eq!(game.status, Status::Complete);
}

#[test]
fn progress_survives_replacement_and_does_not_reduce_personal_bests() {
    let folder = std::env::temp_dir().join(format!("final-ninja-save-test-{}", std::process::id()));
    let file = folder.join("progress.json");
    let mut progress = Progress::default();
    progress.record(1, 700, 8);
    progress.save(&file).unwrap();
    progress.record(1, 100, 2);
    progress.save(&file).unwrap();
    let loaded = Progress::load(&file);
    assert_eq!(loaded.unlocked, 2);
    assert_eq!((loaded.results[0].score, loaded.results[0].coins), (700, 8));
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(folder).unwrap();
}

#[test]
fn every_original_map_has_a_valid_spawn_and_working_native_encounters() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    for number in 1..=20 {
        let level = Level::from_xml(
            &std::fs::read_to_string(root.join(format!("level{number:02}.xml"))).unwrap(),
        )
        .unwrap();
        let mut game = Game::new(level).unwrap();
        assert!(
            !game.map.solid(game.player.pos.x, game.player.pos.y),
            "Invalid spawn in {number}"
        );
        assert!(
            game.pickups.iter().any(|p| p.id == 390)
                || game.actors.iter().any(|a| matches!(a.id, 381 | 382))
        );
        for tick in 0..200 {
            game.step(Input {
                horizontal: i32::from(tick < 20),
                jump: tick % 40 < 10,
                ..Default::default()
            });
            assert!(game.player.pos.x.is_finite() && game.player.pos.y.is_finite());
        }
    }
}

fn motion_reference() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/motion.json")).unwrap()
}

#[test]
fn stealth_fades_and_input_latching_match_executed_actionscript() {
    use final_ninja::presentation::StealthAppearance;
    let reference = motion_reference();
    let mut appearance = StealthAppearance::default();
    for frame in reference["stealth"].as_array().unwrap() {
        let cloaked = frame["cloaked"].as_bool().unwrap();
        appearance.step(cloaked);
        same_number(
            appearance.camouflage,
            numeric(frame, "camouflage"),
            "stealth camouflage",
        );
        same_number(
            appearance.outline,
            numeric(frame, "outline"),
            "stealth outline",
        );
        same_number(appearance.eyes, numeric(frame, "eyes"), "stealth eyes");
        same_number(
            appearance.body_alpha(cloaked),
            if cloaked {
                1.0 - numeric(frame, "camouflage")
            } else {
                1.0
            },
            "camouflaged body",
        );
    }
    for case in reference["stealthInputs"].as_array().unwrap() {
        let mut game = Game::new(arena()).unwrap();
        game.step(Input::default());
        for (input, expected) in case["input"]["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .zip(case["frames"].as_array().unwrap())
        {
            game.alert_ticks = if input["alert"].as_bool().unwrap_or(false) {
                20
            } else {
                0
            };
            game.player.immunity = if input["hurt"].as_bool().unwrap_or(false) {
                10
            } else {
                0
            };
            game.step(Input {
                horizontal: input["horizontal"].as_i64().unwrap_or(0) as i32,
                jump: input["jump"].as_bool().unwrap_or(false),
                down: input["down"].as_bool().unwrap_or(false),
                mouse: input["mouse"].as_bool().unwrap_or(false),
                ..Default::default()
            });
            assert_eq!(
                game.player.cloaked,
                expected["cloaked"].as_bool().unwrap(),
                "{}",
                case["input"]["name"]
            );
        }
    }
}

#[test]
fn laser_collision_cycles_and_visual_fades_match_executed_actionscript() {
    use final_ninja::game::LaserCycle;
    for case in motion_reference()["lasers"].as_array().unwrap() {
        let input = &case["input"];
        let mut laser = LaserCycle::new(
            input["timed"].as_bool().unwrap(),
            input["frame"].as_u64().unwrap() as u32,
        );
        for expected in case["frames"].as_array().unwrap() {
            laser.step();
            assert_eq!(laser.active, expected["active"].as_bool().unwrap());
            same_number(
                laser.alpha,
                numeric(expected, "alpha"),
                "laser warm-up/cool-down",
            );
        }
    }
}

#[test]
fn swing_kicks_match_original_tangents_direction_and_contact_rules() {
    for case in motion_reference()["swings"].as_array().unwrap() {
        let input = &case["input"];
        let pos = point(
            input["pos"][0].as_f64().unwrap(),
            input["pos"][1].as_f64().unwrap(),
        );
        let rope = Rope {
            nodes: vec![point(400.0, 200.0)],
            length: 400.0,
            speed: 3.0,
        };
        let mut previous = point(pos.x - 2.0, pos.y + 1.0);
        rope.swing_input(
            pos,
            &mut previous,
            input["horizontal"].as_i64().unwrap() as i32,
            input["flags"].as_u64().unwrap() != 0,
        );
        same_number(previous.x, numeric(case, "px"), "swing kick x");
        same_number(previous.y, numeric(case, "py"), "swing kick y");
    }
}

#[test]
fn sustained_rope_pumping_does_not_apply_running_acceleration() {
    let mut level = arena();
    level.width = 100;
    level.height = 100;
    level.layers = vec![vec![Some(0); 10000]; 5];
    let mut game = Game::new(level).unwrap();
    for _ in 0..3 {
        game.step(Input {
            mouse: true,
            ..Default::default()
        });
    }
    game.shots.clear();
    game.player.pos = point(3200.0, 3300.0);
    game.player.previous = game.player.pos;
    game.player.rope = Some(Rope {
        nodes: vec![point(3200.0, 3000.0)],
        length: 300.0,
        speed: 3.0,
    });
    let mut fastest: f64 = 0.0;
    for _ in 0..800 {
        let previous = game.player.pos;
        game.step(Input {
            mouse: true,
            horizontal: if previous.x <= 3200.0 { 1 } else { -1 },
            ..Default::default()
        });
        fastest = fastest.max(final_ninja::game::distance(previous, game.player.pos));
        assert_eq!(game.status, Status::Playing);
        assert!(game.player.rope.is_some());
    }
    assert!(
        fastest < 60.0,
        "Rope pumping must not produce runaway velocity: {fastest}"
    );
}

#[test]
fn flying_shields_and_damage_match_executed_actionscript() {
    let reference = motion_reference();
    let mut alpha = 1.0;
    for frame in reference["flyingShields"].as_array().unwrap() {
        alpha = final_ninja::game::flying_shield_step(alpha, frame["firing"].as_bool().unwrap());
        same_number(alpha, numeric(frame, "alpha"), "flying shield alpha");
    }
    for case in reference["flyingHits"].as_array().unwrap() {
        let mut level = arena();
        level.layers[3][6 * level.width + 6] = Some(366);
        let mut game = Game::new(level).unwrap();
        game.actors[0].firing = case["firing"].as_bool().unwrap();
        game.actors[0].shield_alpha = 0.6;
        for expected in case["frames"].as_array().unwrap() {
            let target = game.actors[0].center();
            game.shots.push(Shot {
                pos: point(target.x - 25.0, target.y),
                velocity: point(30.0, 0.0),
                kind: ShotKind::Star,
                life: 3,
            });
            game.step(Input::default());
            assert_eq!(
                game.actors[0].health,
                expected["health"].as_i64().unwrap() as i32
            );
            assert_eq!(
                !game.actors[0].alive(),
                expected["killed"].as_bool().unwrap()
            );
            if !game.actors[0].firing {
                assert_eq!(game.actors[0].shield_alpha, numeric(expected, "shield"));
            }
        }
    }
}

#[test]
fn flying_sentries_animate_their_gun_and_laser_during_patrol_turns() {
    for crossover in [false, true] {
        let mut level = arena();
        level.layers[3][9 * level.width + 6] = Some(365);
        let mut game = Game::new(level).unwrap();
        let origin = game.actors[0].pos;
        assert_eq!(game.actors[0].aim, point(0.0, 1.0));
        let step = |game: &mut Game| {
            if crossover {
                game.step_crossover_world();
            } else {
                game.step(Input::default());
            }
        };
        step(&mut game);
        assert_eq!(game.actors[0].mode, 60);
        for frame in 1..=60 {
            step(&mut game);
            let bot = &game.actors[0];
            assert_eq!(bot.pos, origin, "patrol must pause while turning");
            let angle = (90.0 - f64::from(frame) * 3.0).to_radians();
            assert!((bot.aim.x - angle.cos()).abs() < 1e-8);
            assert!((bot.aim.y - angle.sin()).abs() < 1e-8);
            let (start, end) = bot.sensor.unwrap();
            let ray = point(end.x - start.x, end.y - start.y);
            assert!(
                (ray.x * bot.aim.y - ray.y * bot.aim.x).abs() < 1e-8,
                "laser must follow the rotating gun"
            );
        }
        step(&mut game);
        assert_eq!(game.actors[0].pos, point(origin.x, origin.y - 4.0));
    }
}

#[test]
fn flying_gun_charge_and_fire_cycles_match_executed_actionscript() {
    for case in motion_reference()["flyingFireCycles"].as_array().unwrap() {
        let mut level = arena();
        level.layers[3][9 * level.width + 6] = Some(366);
        let mut game = Game::new(level).unwrap();
        game.actors[0].firing = true;
        game.actors[0].sensor_strength = 1.0;
        for (frame, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            game.player.pos = point(
                if frame < case["foundTicks"].as_u64().unwrap() as usize {
                    704.0
                } else {
                    100.0
                },
                619.0,
            );
            game.player.previous = game.player.pos;
            game.step(Input::default());
            assert_eq!(
                game.actors[0].firing,
                expected["firing"].as_bool().unwrap(),
                "frame {frame}"
            );
            assert_eq!(
                game.actors[0].firing_count,
                expected["count"].as_u64().unwrap() as u32,
                "frame {frame}"
            );
            assert_eq!(
                game.actors[0].gun_frame == Some(0),
                expected["charged"].as_bool().unwrap()
            );
            assert_eq!(
                game.shots
                    .iter()
                    .filter(|s| s.kind == ShotKind::Bullet)
                    .count(),
                expected["bullets"].as_u64().unwrap() as usize
            );
            assert!(game.actors[0].sensor.is_some());
        }
    }
}

#[test]
fn both_bosses_complete_without_ever_entering_the_players_view() {
    for boss in [381, 382] {
        let mut level = arena();
        level.width = 100;
        level.layers = vec![vec![Some(0); 1200]; 5];
        for column in 0..100 {
            level.layers[2][1000 + column] = Some(2);
        }
        level.layers[3][9 * 100 + 60] = Some(boss);
        let mut game = Game::new(level).unwrap();
        game.actors[0].health = 1;
        let target = game.actors[0].center();
        game.shots.push(Shot {
            pos: point(target.x - 40.0, target.y),
            velocity: point(50.0, 0.0),
            kind: ShotKind::Star,
            life: 3,
        });
        game.step(Input::default());
        assert!(!game.actors[0].alive());
        assert!(final_ninja::game::distance(game.player.pos, target) > 1400.0);
        neutral(&mut game, 74);
        assert_eq!(
            game.status,
            Status::Complete,
            "Boss {boss} must complete offscreen"
        );
    }
}

#[test]
fn original_level_six_foreground_sensors_trigger_mines_but_ignore_stealth() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    let level =
        Level::from_xml(&std::fs::read_to_string(root.join("level06.xml")).unwrap()).unwrap();
    let expected_sensors = level.layers[4]
        .iter()
        .flatten()
        .filter(|id| matches!(id, 346..=353 | 391..=394))
        .count();
    assert!(expected_sensors > 0);
    let mut probe = Game::new(level.clone()).unwrap();
    assert_eq!(
        probe
            .devices
            .iter()
            .filter(|d| matches!(d.id, 346..=353 | 391..=394))
            .count(),
        expected_sensors
    );
    probe.step(Input::default());
    let (_, end) = probe
        .devices
        .iter()
        .find(|d| d.id == 348 && d.pos == point(256.0, 512.0))
        .unwrap()
        .beam
        .unwrap();
    let position = point(end.x, end.y - 21.0);
    for hidden in [false, true] {
        let mut game = Game::new(level.clone()).unwrap();
        neutral(&mut game, 60);
        assert_eq!(game.status, Status::Playing);
        assert_eq!(game.alert_ticks, 0);
        game.player.pos = position;
        game.player.previous = position;
        game.player.grounded = true;
        game.step(Input {
            down: hidden,
            ..Default::default()
        });
        assert_eq!(game.player.cloaked, hidden);
        assert_eq!(game.alert_ticks > 0, !hidden);
        assert_eq!(
            game.actors
                .iter()
                .any(|a| a.spawned && matches!(a.id, 335 | 360 | 369 | 370)),
            !hidden
        );
    }
}

fn numeric(value: &serde_json::Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn same_number(actual: f64, expected: f64, context: &str) {
    assert!(
        (actual - expected).abs() <= 1e-10,
        "{context}: Rust {actual:.15} != ActionScript {expected:.15}"
    );
}

#[test]
fn rope_controls_match_executed_actionscript_check_keys() {
    for case in motion_reference()["controls"].as_array().unwrap() {
        let input = &case["input"];
        let flags = input["flags"].as_u64().unwrap();
        let pos = point(
            input["pos"][0].as_f64().unwrap(),
            input["pos"][1].as_f64().unwrap(),
        );
        let mut rope = Rope {
            nodes: vec![point(
                input["pivot"][0].as_f64().unwrap(),
                input["pivot"][1].as_f64().unwrap(),
            )],
            length: numeric(input, "length"),
            speed: numeric(input, "speed"),
        };
        for expected in case["frames"].as_array().unwrap() {
            let jumped = rope.control(
                pos,
                Input {
                    jump: input["up"].as_bool().unwrap_or(false),
                    down: input["down"].as_bool().unwrap_or(false),
                    ..Default::default()
                },
                flags & 1 != 0,
                flags & 4 != 0,
                if flags & 2 != 0 {
                    1
                } else if flags & 8 != 0 {
                    -1
                } else {
                    0
                },
            );
            let name = input["name"].as_str().unwrap();
            same_number(rope.length, numeric(expected, "length"), name);
            same_number(rope.speed, numeric(expected, "speed"), name);
            assert_eq!(jumped, expected["jumped"].as_bool().unwrap(), "{name}");
        }
    }
}

#[test]
fn rope_top_jump_trajectories_match_executed_actionscript_on_both_walls() {
    for case in motion_reference()["jumps"].as_array().unwrap() {
        let input = &case["input"];
        let mut level = arena();
        for row in 2..10 {
            level.layers[2][row * level.width + 6] = Some(2);
        }
        let mut game = Game::new(level).unwrap();
        for _ in 0..3 {
            game.step(Input {
                mouse: true,
                aim: point(160.0, 0.0),
                ..Default::default()
            });
        }
        game.shots.clear();
        game.player.pos = point(
            input["pos"][0].as_f64().unwrap(),
            input["pos"][1].as_f64().unwrap(),
        );
        game.player.previous = game.player.pos;
        game.player.grounded = false;
        game.player.rope = Some(Rope {
            nodes: vec![point(
                input["pivot"][0].as_f64().unwrap(),
                input["pivot"][1].as_f64().unwrap(),
            )],
            length: numeric(input, "length"),
            speed: numeric(input, "speed"),
        });
        for (frame, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
            game.step(Input {
                mouse: true,
                jump: frame < input["held"].as_u64().unwrap() as usize,
                ..Default::default()
            });
            same_number(game.player.pos.x, numeric(expected, "x"), "rope-top jump x");
            same_number(game.player.pos.y, numeric(expected, "y"), "rope-top jump y");
            same_number(
                game.player.previous.x,
                numeric(expected, "px"),
                "rope-top jump px",
            );
            same_number(
                game.player.previous.y,
                numeric(expected, "py"),
                "rope-top jump py",
            );
            assert_eq!(
                game.player.rope.is_some(),
                expected["attached"].as_bool().unwrap()
            );
        }
    }
}

#[test]
fn camera_steps_and_player_registration_match_executed_actionscript() {
    use final_ninja::presentation::{player_registration, scroll_step};
    let reference = motion_reference();
    for case in reference["cameras"].as_array().unwrap() {
        let input = &case["input"];
        let mut camera = point(
            input["start"][0].as_f64().unwrap(),
            input["start"][1].as_f64().unwrap(),
        );
        let target = point(
            input["target"][0].as_f64().unwrap(),
            input["target"][1].as_f64().unwrap(),
        );
        for expected in case["frames"].as_array().unwrap() {
            camera = scroll_step(camera, target);
            same_number(camera.x, expected[0].as_f64().unwrap(), "camera x");
            same_number(camera.y, expected[1].as_f64().unwrap(), "camera y");
        }
    }
    for case in reference["registrations"].as_array().unwrap() {
        let registration = player_registration(point(
            case["pos"][0].as_f64().unwrap(),
            case["pos"][1].as_f64().unwrap(),
        ));
        assert_eq!(registration.x, case["expected"][0].as_f64().unwrap());
        assert_eq!(registration.y, case["expected"][1].as_f64().unwrap());
    }
}

#[test]
fn sensor_angles_phases_and_warmup_match_executed_actionscript() {
    use final_ninja::game::ScannerCycle;
    for case in motion_reference()["scannerCases"].as_array().unwrap() {
        let id = case["id"].as_i64().unwrap() as i32;
        let mut scanner = ScannerCycle::new(id, case["frame"].as_u64().unwrap() as u32).unwrap();
        for expected in case["frames"].as_array().unwrap() {
            scanner.step(expected["alert"].as_bool().unwrap());
            assert_eq!(
                scanner.angle,
                expected["angle"].as_i64().unwrap() as i32,
                "sensor {id}"
            );
            same_number(
                scanner.strength,
                numeric(expected, "strength"),
                "sensor strength",
            );
        }
    }
}

#[test]
fn fixed_sensors_emit_from_the_original_edge_in_all_four_directions() {
    use final_ninja::game::ScannerCycle;
    let map = Game::new(arena()).unwrap().map;
    let origin = point(320.0, 320.0);
    for (id, offset, direction) in [
        (346, point(32.0, 0.0), point(0.0, -1.0)),
        (347, point(64.0, 32.0), point(1.0, 0.0)),
        (348, point(32.0, 64.0), point(0.0, 1.0)),
        (349, point(0.0, 32.0), point(-1.0, 0.0)),
    ] {
        let scanner = ScannerCycle::new(id, 0).unwrap();
        let (start, end) = scanner.beam(&map, origin);
        assert_eq!(start, point(origin.x + offset.x, origin.y + offset.y));
        let dir = direction;
        assert!((end.x - start.x) * dir.x + (end.y - start.y) * dir.y > 0.0);
        same_number(
            (end.x - start.x) * dir.y - (end.y - start.y) * dir.x,
            0.0,
            "sensor ray axis",
        );
    }
}

#[test]
fn complete_alert_sequence_matches_executed_actionscript_without_retrigger_extension() {
    use final_ninja::game::Sound;
    let mut game = Game::new(arena()).unwrap();
    let mut sounds = 0;
    for expected in motion_reference()["alerts"].as_array().unwrap() {
        if expected["trigger"].as_bool().unwrap() {
            game.trigger_alert();
            sounds += game
                .events
                .iter()
                .filter(|sound| **sound == Sound::Alert)
                .count();
        }
        game.step(Input::default());
        assert_eq!(game.alert_ticks, expected["ticks"].as_u64().unwrap() as u32);
        assert_eq!(game.map.alert, game.alert_ticks > 0);
        assert_eq!(
            game.alert_presentation.text,
            expected["text"].as_str().unwrap()
        );
        assert_eq!(sounds, expected["sounds"].as_u64().unwrap() as usize);
        same_number(
            game.alert_presentation.alpha,
            numeric(expected, "alpha"),
            "alarm panel fade",
        );
        same_number(
            game.alert_presentation.color_offset,
            numeric(expected, "offset"),
            "alarm color pulse",
        );
    }
}

#[test]
fn electric_edges_and_corners_match_original_construction_and_animate() {
    use final_ninja::presentation::electric_arcs;
    let reference = motion_reference();
    for case in reference["electrics"].as_array().unwrap() {
        let blocked = std::array::from_fn(|i| case["blocked"][i].as_bool().unwrap());
        let arcs = electric_arcs(blocked);
        let expected = case["arcs"].as_array().unwrap();
        assert_eq!(arcs.len(), expected.len());
        for ((sprite, pos, rotation), expected) in arcs.iter().zip(expected) {
            assert_eq!(*sprite, expected["sprite"].as_str().unwrap());
            assert_eq!(pos.x, numeric(expected, "x"));
            assert_eq!(pos.y, numeric(expected, "y"));
            assert_eq!(*rotation, numeric(expected, "rotation"));
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("art.json")).unwrap()).unwrap();
    for sprite in ["ElectricStraightMC", "ElectricCornerMC"] {
        let frames = manifest["sprites"][sprite]["frames"].as_array().unwrap();
        assert_eq!(
            frames.len(),
            reference["electricTimelines"][sprite].as_u64().unwrap() as usize
        );
        let images: std::collections::BTreeSet<_> = frames
            .iter()
            .map(|path| std::fs::read(root.join(path.as_str().unwrap())).unwrap())
            .collect();
        assert!(
            images.len() > 1,
            "{sprite} must not be a repeated static export"
        );
    }
}

#[test]
fn authored_wall_mine_can_exit_and_spawn_payloads_do_not_start_in_doors() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    let mut embedded = Vec::new();
    for number in 1..=20 {
        let level = Level::from_xml(
            &std::fs::read_to_string(root.join(format!("level{number:02}.xml"))).unwrap(),
        )
        .unwrap();
        let game = Game::new(level).unwrap();
        for actor in &game.actors {
            if game.map.solid(actor.pos.x, actor.pos.y) {
                embedded.push((number, actor.id, actor.pos));
            }
        }
    }
    let origin = point(36.0 * 64.0 + 32.0, 14.0 * 64.0 + 32.0);
    assert_eq!(
        embedded,
        vec![(3, 335, origin)],
        "Only this original map-authored overlap is intentional"
    );
    let level =
        Level::from_xml(&std::fs::read_to_string(root.join("level03.xml")).unwrap()).unwrap();
    let mut game = Game::new(level).unwrap();
    let mine = game
        .actors
        .iter()
        .position(|actor| actor.pos == origin)
        .unwrap();
    game.player.pos = point(origin.x - 200.0, origin.y - 100.0);
    game.player.previous = game.player.pos;
    game.player.health = 10000;
    neutral(&mut game, 8);
    assert_eq!(game.actors[mine].pos, point(origin.x, origin.y + 64.0));
    assert!(
        !game
            .map
            .solid(game.actors[mine].pos.x, game.actors[mine].pos.y)
    );
}

#[test]
fn spotlight_paths_follow_every_original_swf_frame_and_wrap() {
    use final_ninja::game::SpotlightCycle;
    for timeline in motion_reference()["spotlightTimelines"].as_array().unwrap() {
        let spotlight = SpotlightCycle::new(timeline["id"].as_i64().unwrap() as i32).unwrap();
        let positions = timeline["positions"].as_array().unwrap();
        for frame in 0..positions.len() * 2 + 1 {
            let expected = &positions[frame % positions.len()];
            let center = spotlight.center(point(384.0, 640.0), frame as u32);
            same_number(
                center.x,
                416.0 + expected[0].as_f64().unwrap(),
                "spotlight horizontal position",
            );
            same_number(
                center.y,
                672.0 + expected[1].as_f64().unwrap(),
                "spotlight vertical position",
            );
        }
    }
}

#[test]
fn spotlight_and_light_trail_fades_match_executed_actionscript() {
    use final_ninja::game::SpotlightCycle;
    let mut spotlight = SpotlightCycle::new(372).unwrap();
    for (frame, expected) in motion_reference()["spotlightFades"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        spotlight.step(expected["alert"].as_bool().unwrap());
        same_number(
            spotlight.alpha,
            numeric(expected, "alpha"),
            "spotlight fade",
        );
        same_number(
            spotlight.beam_alpha,
            numeric(expected, "beamAlpha"),
            "light trail fade",
        );
        let center = spotlight.center(point(384.0, 640.0), frame as u32);
        same_number(
            center.x,
            expected["beam"][0].as_f64().unwrap(),
            "light trail x",
        );
        same_number(
            center.y,
            expected["beam"][1].as_f64().unwrap(),
            "light trail y",
        );
    }
}

#[test]
fn spotlight_detection_matches_original_circle_edges_alpha_and_stealth() {
    use final_ninja::game::SpotlightCycle;
    for case in motion_reference()["spotlightHits"].as_array().unwrap() {
        let mut spotlight = SpotlightCycle::new(case["id"].as_i64().unwrap() as i32).unwrap();
        spotlight.alpha = numeric(case, "alpha");
        assert_eq!(
            spotlight.detects(
                point(
                    case["origin"][0].as_f64().unwrap(),
                    case["origin"][1].as_f64().unwrap()
                ),
                case["frame"].as_u64().unwrap() as u32,
                point(
                    case["player"][0].as_f64().unwrap(),
                    case["player"][1].as_f64().unwrap()
                ),
                case["cloaked"].as_bool().unwrap(),
            ),
            case["alarm"].as_bool().unwrap(),
            "spotlight case {case}"
        );
    }
}

#[test]
fn original_level_eight_moving_spotlights_trigger_alarm_unless_cloaked() {
    use final_ninja::game::Sound;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    let level =
        Level::from_xml(&std::fs::read_to_string(root.join("level08.xml")).unwrap()).unwrap();
    let origin = point(6.0 * 64.0, 10.0 * 64.0);
    for frame in [1, 50, 100, 150, 200] {
        for cloaked in [false, true] {
            let mut game = Game::new(level.clone()).unwrap();
            assert_eq!(
                game.devices
                    .iter()
                    .filter(|d| d.spotlight.is_some())
                    .count(),
                16
            );
            game.devices.retain(|d| d.id == 372 && d.pos == origin);
            assert_eq!(game.devices.len(), 1);
            game.actors.clear();
            game.frame = frame - 1;
            let center = game.devices[0]
                .spotlight
                .as_ref()
                .unwrap()
                .center(origin, frame);
            game.player.pos = center;
            game.player.previous = center;
            game.player.grounded = true;
            game.step(Input {
                down: cloaked,
                ..Default::default()
            });
            assert_eq!(game.player.cloaked, cloaked);
            assert_eq!(game.alert_ticks > 0, !cloaked, "sweep frame {frame}");
            assert_eq!(game.events.contains(&Sound::Alert), !cloaked);
        }
    }
}

#[test]
fn blue_mines_match_actionscript_child_composition_in_every_direction() {
    use final_ninja::presentation::mine_layers;
    let reference = motion_reference();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("art.json")).unwrap()).unwrap();
    let level =
        Level::from_xml(&std::fs::read_to_string(root.join("level02.xml")).unwrap()).unwrap();
    assert!(
        Game::new(level)
            .unwrap()
            .actors
            .iter()
            .any(|a| matches!(a.id, 335 | 360 | 369 | 370))
    );
    for case in reference["mines"].as_array().unwrap() {
        let layers = mine_layers(case["direction"].as_i64().unwrap() as i32);
        assert_eq!(layers.len(), case["layers"].as_array().unwrap().len());
        for ((sprite, degrees), expected) in
            layers.into_iter().zip(case["layers"].as_array().unwrap())
        {
            assert_eq!(sprite, expected[0].as_str().unwrap());
            assert_eq!(degrees, expected[1].as_f64().unwrap());
            for frame in manifest["sprites"][sprite]["frames"].as_array().unwrap() {
                assert!(
                    root.join(frame.as_str().unwrap()).is_file(),
                    "{sprite} frame missing"
                );
            }
        }
    }
}

#[test]
fn presentation_uses_one_clock_and_does_not_change_physics_at_different_display_rates() {
    use final_ninja::presentation::Presentation;
    let mut previous_final = None;
    for fps in [30, 60, 144] {
        let mut game = Game::new(arena()).unwrap();
        let mut display = Presentation::new(game.player.pos, point(0.0, 0.0));
        let mut accumulator = 0.0;
        let mut intermediate_frames = 0;
        for _ in 0..fps * 2 {
            accumulator += 1.0 / fps as f64;
            while accumulator + 1e-12 >= final_ninja::game::TICK_SECONDS {
                game.step(Input {
                    horizontal: 1,
                    ..Default::default()
                });
                display.advance(
                    game.player.pos,
                    point((game.player.pos.x - 275.0).max(0.0), 0.0),
                );
                accumulator = (accumulator - final_ninja::game::TICK_SECONDS).max(0.0);
            }
            let previous = display.sample(0.0);
            let current = display.sample(1.0);
            let fraction = accumulator / final_ninja::game::TICK_SECONDS;
            let sampled = display.sample(fraction);
            let expected = previous.player.x - previous.camera.x
                + ((current.player.x - current.camera.x) - (previous.player.x - previous.camera.x))
                    * fraction;
            same_number(
                sampled.player.x - sampled.camera.x,
                expected,
                "shared presentation clock",
            );
            if sampled.player.x != previous.player.x && sampled.player.x != current.player.x {
                intermediate_frames += 1;
            }
        }
        assert!(
            intermediate_frames > 0,
            "Display must interpolate between 25 Hz physics poses"
        );
        assert_eq!(game.frame, 50);
        if let Some(expected) = previous_final {
            assert_eq!(game.player.pos, expected);
        }
        previous_final = Some(game.player.pos);
        display.snap();
        assert_eq!(display.sample(0.0).player, display.sample(1.0).player);
    }
}
