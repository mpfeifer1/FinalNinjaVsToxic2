use toxic2::{
    assets::{Assets, Metadata},
    game::{Game, Input, Status},
    level::Level,
};

fn arena(objects: &[(usize, usize, i32)], ground: bool) -> (Assets, Game) {
    let atlas = image::RgbaImage::from_pixel(32, 32, image::Rgba([90, 110, 90, 255]));
    let metadata: Metadata = serde_json::from_str(
        r#"{"images":{"tile_3":[0,0,32,32,0,0],"pad_base":[0,0,32,7,0,0],"platform_bomb_shape":[0,0,31,15,0,0]},"animations":{},"links":{}}"#,
    )
    .unwrap();
    let assets = Assets {
        root: ".".into(),
        metadata,
        atlas,
    };
    let mut level = Level {
        cols: 24,
        rows: 14,
        ground: vec![0; 24 * 14],
        solid: vec![0; 24 * 14],
        objects: vec![0; 24 * 14],
        background: vec![0; 24 * 14],
        lasers: vec![],
        holograms: vec![],
        texts: vec![],
    };
    level.objects[8 * 24 + 3] = 2;
    for col in 0..24 {
        if ground {
            level.ground[9 * 24 + col] = 3;
        } else {
            level.solid[9 * 24 + col] = 3;
        }
    }
    for &(col, row, id) in objects {
        level.objects[row * 24 + col] = id;
    }
    let game = Game::from_level(&assets, level, 1, false).unwrap();
    (assets, game)
}

#[test]
fn platform_bomb_freezes_into_midair_ground_after_five_frames_then_expires() {
    let (a, mut g) = arena(&[], false);
    g.player.y = 160.0;
    g.player.grounded = false;
    g.player.vy = -4.0;
    g.player.bomb_type = 2;
    g.step(
        Input {
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    g.player.x = 650.0;
    for _ in 0..4 {
        g.step(Input::default(), &a);
    }
    let (x, y) = (g.bombs[0].body.x, g.bombs[0].body.y);
    assert!(g.terrain.collision(x, y));
    for _ in 0..20 {
        g.step(Input::default(), &a);
    }
    assert_eq!(g.bombs[0].body.y, y);
    for _ in 0..135 {
        g.step(Input::default(), &a);
    }
    assert!(!g.terrain.collision(x, y));
}

#[test]
fn controller_accelerates_jumps_and_lands_without_sinking() {
    let (a, mut g) = arena(&[], false);
    for _ in 0..15 {
        g.step(
            Input {
                horizontal: 1,
                ..Input::default()
            },
            &a,
        );
    }

    assert_eq!(g.player.vx, 12.0);
    let floor = g.player.y;
    g.step(
        Input {
            jump: true,
            ..Input::default()
        },
        &a,
    );
    assert!(g.player.y < floor - 10.0);
    for _ in 0..90 {
        g.step(Input::default(), &a);
    }
    assert!(g.player.grounded);
    assert!((g.player.y - 288.0).abs() <= 1.0);
    assert_eq!(g.status, Status::Playing);
}

#[test]
fn walking_over_a_shallow_gap_falls_instead_of_snapping_to_a_lower_floor() {
    let (a, mut g) = arena(&[], false);
    g.terrain.rectangle(200, 288, 48, 12, false);
    g.player.x = 224.0;
    g.player.y = 288.0;
    g.player.vx = 0.0;
    g.player.vy = 0.0;
    g.player.grounded = true;
    g.step(Input::default(), &a);
    assert!(!g.player.grounded);
    assert_eq!(g.player.y, 288.0);
    assert_eq!(g.player.movement.phase, toxic2::controller::Phase::Fall);
    g.step(Input::default(), &a);
    assert_eq!(g.player.y, 289.0);
    for _ in 0..10 {
        g.step(Input::default(), &a);
    }
    assert!(g.player.grounded);
    assert_eq!(g.player.y, 300.0);
}

#[test]
fn a_nearby_ledge_only_supports_the_player_when_the_original_edge_rule_applies() {
    let (a, mut g) = arena(&[], false);
    g.terrain.rectangle(200, 288, 80, 12, false);
    g.player.x = 205.0;
    g.player.y = 288.0;
    g.player.vy = 0.0;
    g.player.grounded = true;
    g.step(Input::default(), &a);
    assert!(!g.player.grounded, "A shallow gap uses the center foot");

    g.terrain.rectangle(200, 300, 80, 52, false);
    g.player.x = 211.0;
    g.player.y = 288.0;
    g.player.vy = 0.0;
    g.player.grounded = true;
    g.step(Input::default(), &a);
    assert!(
        g.player.grounded,
        "A deep ledge supports the outer foot at -12"
    );
    g.player.x = 212.0;
    g.step(Input::default(), &a);
    assert!(!g.player.grounded);
}
#[test]
fn original_fuse_destroys_soft_ground_but_not_metal() {
    for ground in [true, false] {
        let (a, mut g) = arena(&[], ground);
        g.player.x = 300.0;
        g.player.y = 288.0;
        g.step(
            Input {
                duck: true,
                bomb: true,
                ..Input::default()
            },
            &a,
        );
        let x = g.bombs[0].body.x;
        g.player.x = 600.0;
        for _ in 0..99 {
            g.step(Input::default(), &a);
        }
        assert!(g.blasts.is_empty());
        for _ in 0..8 {
            g.step(Input::default(), &a);
        }
        assert_eq!(g.terrain.collision(x, 289.0), !ground);
    }
}

#[test]
fn resting_bombs_fall_into_craters_created_by_other_bombs() {
    let (a, mut g) = arena(&[], true);
    g.player.x = 300.0;
    g.player.y = 288.0;
    g.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    g.player.x = 650.0;
    let initial_y = g.bombs[0].body.y;
    g.terrain.blast(&a, g.bombs[0].body.x, initial_y);
    for _ in 0..15 {
        g.step(Input::default(), &a);
    }
    assert_eq!(g.bombs.len(), 1);
    assert!(
        g.bombs[0].body.y > initial_y + 12.0,
        "Surviving bomb must fall into the crater"
    );
    assert!(g.bombs[0].body.vy > 0.0);
}

#[test]
fn airborne_platform_bomb_deploys_under_players_feet_without_inheriting_horizontal_speed() {
    for facing in [-1, 1] {
        let (a, mut g) = arena(&[], false);
        g.player.x = 320.0;
        g.player.y = 160.0;
        g.player.grounded = false;
        g.player.vy = -4.0;
        g.player.vx = 8.0 * f64::from(facing);
        g.player.facing = facing;
        g.player.bomb_type = 2;
        g.step(
            Input {
                bomb: true,
                ..Input::default()
            },
            &a,
        );
        let b = &g.bombs[0];
        assert_eq!(b.body.x, g.player.x + f64::from(facing) * 3.0);
        assert_eq!(b.body.y, g.player.y + 11.0);
        assert_eq!(b.body.vx, 0.0);
        assert_eq!(b.body.boundaries.left, -15.0);
        for _ in 0..4 {
            g.step(Input::default(), &a);
        }
        let b = &g.bombs[0];
        assert!(g.terrain.collision(b.body.x, b.body.y));
        assert!(b.body.y > g.player.y);
    }
}

#[test]
fn downward_laser_stops_on_spider_pixels_and_reaches_floor_after_spider_is_removed() {
    let (mut a, mut g) = arena(&[(10, 2, 219), (10, 6, 241)], false);
    a.metadata
        .images
        .insert("spider".into(), [0.0, 0.0, 32.0, 32.0, -16.0, -32.0]);
    g.step(Input::default(), &a);
    let spider_y = g.entities.iter().find(|e| e.id == 241).unwrap().y;
    let stopped = g.beams[0].3;
    assert!(stopped <= spider_y && stopped >= spider_y - 33.0);
    g.entities.iter_mut().find(|e| e.id == 241).unwrap().alive = false;
    g.step(Input::default(), &a);
    assert!(g.beams[0].3 > stopped + 50.0);
}

#[test]
fn laser_obstruction_uses_opaque_pixels_not_enemy_bounds() {
    let (mut a, mut g) = arena(&[(10, 2, 219), (10, 6, 241)], false);
    a.metadata
        .images
        .insert("spider".into(), [0.0, 0.0, 32.0, 32.0, -16.0, -32.0]);
    for y in 0..32 {
        for x in 14..20 {
            a.atlas.get_pixel_mut(x, y).0[3] = 0;
        }
    }
    g.step(Input::default(), &a);
    assert!(
        g.beams[0].3 >= 287.0,
        "Beam should pass through transparent sprite pixels"
    );
}

#[test]
fn ordinary_laser_stops_on_a_bomb_without_acting_like_a_bomb_zapper() {
    let (mut a, mut g) = arena(&[(10, 2, 219)], false);
    a.metadata
        .images
        .insert("basic_bomb".into(), [0.0, 0.0, 16.0, 16.0, -8.0, -8.0]);
    g.player.x = 336.0;
    g.player.y = 288.0;
    g.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    g.player.x = 650.0;
    for _ in 0..10 {
        g.step(Input::default(), &a);
    }
    assert_eq!(g.bombs.len(), 1);
    assert!(g.beams[0].3 < g.bombs[0].body.y);
    assert!(g.blasts.is_empty());
}

#[test]
fn tutorial_gates_follow_original_terminal_hacking_and_sequential_opening() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/bomb-laser-actionscript.json")).unwrap();
    for sequence in reference["terminal"].as_array().unwrap() {
        let (a, mut g) = arena(&[(4, 8, 274), (10, 7, 275), (10, 8, 275)], false);
        g.player.x = 600.0;
        g.player.y = 288.0;
        g.player.invulnerable = u32::MAX;
        for expected in sequence.as_array().unwrap() {
            match expected["operation"].as_str().unwrap() {
                "doCollect" => g.player.x = 144.0,
                "endCollect" => g.player.x = 600.0,
                "hack" => g.blasts.push(toxic2::game::Blast {
                    x: 144.0,
                    y: 272.0,
                    kind: 1,
                    age: 4,
                }),
                _ => unreachable!(),
            }
            g.step(Input::default(), &a);
            assert_eq!(
                g.entities
                    .iter()
                    .filter(|e| e.id == 275 && e.animation_started.is_some())
                    .count(),
                expected["opened"].as_u64().unwrap() as usize,
                "Terminal operation {expected}",
            );
        }
        let first = g
            .entities
            .iter()
            .filter(|e| e.id == 275)
            .filter_map(|e| e.animation_started)
            .min();
        if let Some(first) = first {
            while g.frame < first + 11 {
                g.step(Input::default(), &a);
            }
            let gates: Vec<_> = g.entities.iter().filter(|e| e.id == 275).collect();
            assert!(gates.iter().all(|e| e.alive));
            assert_eq!(gates[0].animation_started, Some(first + 11));
            assert_eq!(gates[1].animation_started, Some(first));
            assert!(
                gates
                    .iter()
                    .all(|e| !g.terrain.collision(e.x + 16.0, e.y + 16.0))
            );
        }
    }
}

#[test]
fn bomb_emitter_collection_starts_immediately_and_records_its_animation_clock() {
    let (a, mut g) = arena(&[(4, 8, 244)], false);
    g.player.x = 144.0;
    g.player.y = 245.0;
    g.player.grounded = false;
    g.player.vy = 0.0;
    g.step(Input::default(), &a);
    let station = g.entities.iter().find(|e| e.id == 244).unwrap();
    assert_eq!(station.animation_started, Some(g.frame));
    assert_eq!(g.player.bomb_type, 2);
}

#[test]
fn damage_has_sixty_frame_invulnerability_and_acid_is_lethal() {
    let (a, mut g) = arena(&[(4, 8, 190)], false);
    g.player.x = 140.0;
    g.player.y = 288.0;
    g.step(Input::default(), &a);
    assert_eq!(g.player.health, 3);
    for _ in 0..10 {
        g.step(Input::default(), &a);
    }
    assert_eq!(g.player.health, 3);
    let (a, mut acid) = arena(&[(4, 8, 201)], false);
    acid.player.x = 140.0;
    acid.step(Input::default(), &a);
    assert_eq!(acid.status, Status::Dead);
}

#[test]
fn runner_remote_detonation_works_after_special_ammo_reverts() {
    let (a, mut g) = arena(&[], false);
    g.player.bomb_type = 4;
    g.player.ammo = 1;
    g.step(
        Input {
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    assert_eq!(g.player.bomb_type, 1);
    assert_eq!(g.bombs[0].kind, 4);
    g.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    assert!(g.bombs.is_empty());
    assert_eq!(g.blasts.len(), 1);
}

#[test]
fn secret_and_main_exits_have_distinct_progression_events() {
    for (id, status) in [(223, Status::Complete), (272, Status::Secret)] {
        let (a, mut g) = arena(&[(5, 8, id)], false);
        g.player.x = 176.0;
        g.step(Input::default(), &a);
        assert_eq!(g.status, status);
        let mut save = toxic2::game::Save::default();
        save.record(&g);
        assert_eq!(save.unlocked, 1);
        assert_eq!(save.secrets.contains(&1), id == 272);
    }
}

#[test]
fn all_original_maps_retain_objectives_bomb_stations_and_boss_exit_lifecycles() {
    let assets = Assets::load().expect("Extracted original Toxic2 assets");
    toxic2::game::progression_self_test(&assets).unwrap();
}

#[test]
fn final_boss_opens_only_the_right_exit_after_its_offscreen_death_animation() {
    use toxic2::game::{Blast, Save, scroll_position};
    let a = Assets::load().unwrap();
    for number in [20] {
        let mut g = Game::load(&a, number, false).unwrap();
        let boss = g
            .entities
            .iter()
            .find(|e| matches!(e.id, 260 | 267))
            .unwrap()
            .clone();
        let exit = g.entities.iter().find(|e| e.id == 223).unwrap().clone();
        for e in &mut g.entities {
            if !matches!(e.id, 260 | 267 | 261 | 223) {
                e.alive = false;
            }
        }
        g.player.x = boss.x - 100.0;
        g.player.y = 672.0;
        g.player.invulnerable = u32::MAX;
        g.step(Input::default(), &a);
        assert!(g.arena_active);
        for _ in 0..210 {
            g.step(Input::default(), &a);
        }
        let doors: Vec<_> = g.entities.iter().filter(|e| e.id == 261).cloned().collect();
        assert!(!doors.is_empty());
        assert!(
            doors
                .iter()
                .all(|d| g.terrain.collision(d.x + 16.0, d.y + 16.0))
        );

        g.player.x = if boss.x > g.terrain.width as f64 * 0.5 {
            12.0
        } else {
            g.terrain.width as f64 - 12.0
        };
        g.player.y = 64.0;
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        let scroll = scroll_position(g.terrain.width, g.terrain.height, g.player.x, g.player.y);
        assert!(
            !(-200.0..750.0).contains(&(boss.x + scroll[0]))
                || !(-350.0..650.0).contains(&(boss.y + scroll[1])),
            "Map {number}: the renderer must cull this boss during its lethal hit"
        );
        let target = g.entities.iter_mut().find(|e| e.id == boss.id).unwrap();
        let mother = target.mother.as_mut().unwrap();
        mother.hits = 1;
        mother.hit_record = 2;
        mother.hit = false;
        mother.state = toxic2::mother::State::Wait;
        target.health = 1;
        target.hurt = 0;
        let [x, y] = mother.heart_origin();
        g.blasts.push(Blast {
            x,
            y,
            kind: 1,
            age: 5,
        });
        g.step(Input::default(), &a);
        assert!(!g.entities.iter().find(|e| e.id == boss.id).unwrap().alive);
        assert_eq!(g.status, Status::Playing);
        for _ in 0..47 {
            g.step(Input::default(), &a);
        }
        assert!(
            doors
                .iter()
                .all(|d| g.terrain.collision(d.x + 16.0, d.y + 16.0))
        );
        g.step(Input::default(), &a);
        assert!(
            doors
                .iter()
                .all(|d| g.terrain.collision(d.x + 16.0, d.y + 16.0) == (d.x < boss.x)),
            "The original opens only the right door after frame48"
        );
        for _ in 0..15 {
            g.step(Input::default(), &a);
        }
        assert!(
            g.entities
                .iter()
                .filter(|e| e.id == 261 && e.x > boss.x)
                .all(|e| e.health == 3)
        );
        g.player.x = exit.x + 16.0;
        g.player.y = exit.y + 26.0;
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        g.player.grounded = true;
        g.player.movement = toxic2::controller::Movement::default();
        g.player.y = (0..32)
            .map(|distance| exit.y + 26.0 + f64::from(distance))
            .find(|&y| toxic2::controller::on_ground(&g.terrain, g.player.x, y))
            .unwrap();
        g.step(Input::default(), &a);
        assert_eq!(
            g.status,
            Status::Complete,
            "Map {number}: no renderer has run"
        );
        let mut save = Save::default();
        save.record(&g);
        assert_eq!(save.unlocked, number.min(19));
    }
}

#[test]
fn digger_waits_for_its_fuse_then_drills_five_fifty_pixel_pulses() {
    let (a, mut g) = arena(&[], true);
    g.player.x = 300.0;
    g.player.y = 288.0;
    g.player.bomb_type = 3;
    g.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    g.player.x = 650.0;
    for _ in 0..100 {
        g.step(Input::default(), &a);
    }
    assert!(!g.bombs[0].digging);
    assert!(g.blasts.is_empty());
    g.step(Input::default(), &a);
    assert!(g.bombs[0].digging);
    assert_eq!(g.bombs[0].pulses, 1);
    let first_y = g.bombs[0].body.y;
    for _ in 0..20 {
        g.step(Input::default(), &a);
    }
    assert_eq!(g.bombs[0].pulses, 2);
    assert_eq!(g.bombs[0].body.y, first_y + 50.0);
    for _ in 0..60 {
        g.step(Input::default(), &a);
    }
    assert!(g.bombs.is_empty());
}
