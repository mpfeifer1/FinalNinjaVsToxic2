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
fn both_bosses_unlock_off_screen_on_the_lethal_tick_without_being_rendered() {
    use toxic2::game::{Blast, Save, scroll_position};
    let a = Assets::load().unwrap();
    for number in [10, 20] {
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
        g.player.y = 64.0;
        g.player.invulnerable = u32::MAX;
        g.step(Input::default(), &a);
        assert!(g.arena_active);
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
        target.health = 1;
        target.hurt = 0;
        g.blasts.push(Blast {
            x: target.x,
            y: target.y - if boss.id == 267 { 63.0 } else { 72.0 },
            kind: 1,
            age: 4,
        });
        g.step(Input::default(), &a);
        assert!(!g.entities.iter().find(|e| e.id == boss.id).unwrap().alive);
        assert_eq!(g.status, Status::Playing);
        assert!(
            g.entities.iter().filter(|e| e.id == 261).all(|e| !e.alive),
            "Arena doors must resolve on the killing tick, not on a later visibility/update tick"
        );
        assert!(
            doors
                .iter()
                .all(|d| !g.terrain.collision(d.x + 16.0, d.y + 16.0))
        );
        for _ in 0..10 {
            g.step(Input::default(), &a);
        }
        g.player.x = exit.x + 16.0;
        g.player.y = exit.y + 26.0;
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        g.player.grounded = true;
        g.player.movement = toxic2::controller::Movement::default();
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
