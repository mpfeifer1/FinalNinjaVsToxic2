use serde_json::Value;
use std::sync::OnceLock;
use toxic2::{
    assets::Assets,
    first_boss::{FirstBoss, State},
    game::{Blast, Game, Input, Terrain},
};

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load().unwrap())
}

#[test]
fn bigfoot_matches_original_actionscript_and_swf_callbacks_through_all_three_phases() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/boss-actionscript.json")).unwrap();
    let game = Game::load(assets(), 10, false).unwrap();
    let mut entity = game.entities.iter().find(|e| e.id == 260).unwrap().clone();
    entity.first_boss = None;
    entity.dir = -1;
    let mut boss = FirstBoss::new(-1);
    let mut terrain = Terrain {
        width: 1760,
        height: 800,
        ground: vec![0; 1760 * 800 * 4],
        solid: vec![0; 1760 * 800 * 4],
        revision: 0,
        conveyors: vec![],
    };
    terrain.rectangle(0, 672, 1760, 128, true);
    for (frame, expected) in source["frames"].as_array().unwrap().iter().enumerate() {
        let player = [
            expected["player"][0].as_f64().unwrap(),
            expected["player"][1].as_f64().unwrap(),
        ];
        let events = boss.step(
            &mut entity,
            player,
            [600.0, 272.0, 550.0, 400.0],
            &terrain,
            assets(),
        );
        if expected["hit"].as_bool().unwrap() {
            entity.health -= 1;
            boss.hit(entity.health);
        }

        for (key, actual) in [("x", entity.x), ("y", entity.y), ("vy", entity.vy)] {
            assert!(
                (actual - expected[key].as_f64().unwrap()).abs() < 0.00001,
                "frame {frame} {key}: {actual} != {} (stage {}, state {:?})",
                expected[key],
                boss.stage,
                boss.state
            );
        }
        for (key, actual) in [
            ("stage", u64::from(boss.stage)),
            ("state", boss.state as u64),
            ("next_stage", u64::from(boss.next_stage)),
            ("wait", u64::from(boss.wait_count)),
            ("health", entity.health as u64),
            ("direction", u64::from(entity.dir > 0)),
        ] {
            assert_eq!(
                actual,
                expected[key].as_u64().unwrap(),
                "frame {frame} {key}"
            );
        }
        assert_eq!(
            boss.player_paused,
            expected["paused"].as_bool().unwrap(),
            "frame {frame} player pause"
        );
        assert_eq!(
            boss.removed,
            expected["removed"].as_bool().unwrap(),
            "frame {frame} removal"
        );
        let (name, age) = boss.sprite();
        assert_eq!(
            name,
            expected["visual"][0].as_str().unwrap(),
            "frame {frame}"
        );
        let count = assets().frame_count(name, "");
        assert_eq!(
            u64::from(age % count),
            expected["visual"][1].as_u64().unwrap(),
            "frame {frame} {name} animation"
        );
        let original = expected["events"].as_array().unwrap();
        for (event, actual) in [
            ("close", events.close_doors),
            ("open", events.open_exit),
            ("release", events.release_camera),
            ("shot", events.shots),
        ] {
            assert_eq!(
                actual,
                original.iter().any(|e| e[0] == event),
                "frame {frame} {event}"
            );
        }
        assert_eq!(
            events.stomp,
            original.iter().any(|e| e[0] == "sound" && e[1] == "stomp"),
            "frame {frame} stomp"
        );
    }
}

fn enter_arena() -> Game {
    let mut game = Game::load(assets(), 10, false).unwrap();
    let floor = (192..800)
        .find(|&y| toxic2::controller::on_ground(&game.terrain, 880.0, f64::from(y)))
        .unwrap();
    game.player.x = 780.0;
    game.player.y = f64::from(floor);
    game.player.vx = 0.0;
    game.player.vy = 0.0;
    game.player.grounded = true;
    game.player.invulnerable = u32::MAX;
    game
}

#[test]
fn original_level_ten_entrance_waits_closes_the_doors_and_drops_before_fighting() {
    let mut game = enter_arena();
    let y = game.entities.iter().find(|e| e.id == 260).unwrap().y;
    game.step(Input::default(), assets());
    assert!(game.arena_active);
    for _ in 0..49 {
        game.step(Input::default(), assets());
    }
    assert!(
        game.entities
            .iter()
            .filter(|e| e.id == 261)
            .all(|e| { !game.terrain.collision(e.x + 16.0, e.y + 16.0) })
    );
    game.step(Input::default(), assets());
    assert!(
        game.entities
            .iter()
            .filter(|e| e.id == 261)
            .all(|e| { game.terrain.collision(e.x + 16.0, e.y + 16.0) })
    );
    for _ in 0..50 {
        game.step(Input::default(), assets());
    }
    assert_eq!(game.entities.iter().find(|e| e.id == 260).unwrap().y, y);
    game.step(Input::default(), assets());
    assert_eq!(
        game.entities.iter().find(|e| e.id == 260).unwrap().y,
        y + 1.0
    );
    for _ in 0..100 {
        game.step(Input::default(), assets());
        let boss = game.entities.iter().find(|e| e.id == 260).unwrap();
        if boss.first_boss.as_ref().unwrap().stage == 1 {
            assert!(toxic2::controller::on_ground(&game.terrain, boss.x, boss.y));
            assert!(game.sounds.contains(&"stomp"));
            assert!(!boss.first_boss.as_ref().unwrap().player_paused);
            return;
        }
    }
    panic!("Boss did not land");
}

#[test]
fn offscreen_bigfoot_death_keeps_left_gate_closed_and_runs_original_right_exit_sequence() {
    let mut game = enter_arena();
    for _ in 0..180 {
        game.step(Input::default(), assets());
    }
    let entity = game.entities.iter_mut().find(|e| e.id == 260).unwrap();
    let boss = entity.first_boss.as_mut().unwrap();
    boss.stage = 3;
    boss.state = State::Fire;
    entity.health = 1;
    entity.hurt = 0;
    let shape = assets()
        .sprite_geometry("boss1_fire", "", 0, false)
        .unwrap();
    let sample = (0..shape.source[3] as usize)
        .flat_map(|y| (0..shape.source[2] as usize).map(move |x| (x, y)))
        .find(|&(x, y)| assets().pixel(shape.source, x, y)[3] != 0)
        .unwrap();
    game.blasts.push(Blast {
        x: entity.x + f64::from(shape.source[4]) + sample.0 as f64,
        y: entity.y + f64::from(shape.source[5]) + sample.1 as f64,
        kind: 1,
        age: 4,
    });
    game.player.x = 12.0;
    game.player.y = 64.0;
    game.player.grounded = false;
    game.step(Input::default(), assets());
    assert!(game.entities.iter().find(|e| e.id == 260).unwrap().alive);
    game.step(Input::default(), assets());
    assert!(!game.entities.iter().find(|e| e.id == 260).unwrap().alive);
    assert_eq!(game.boss_debris.len(), 16);
    for _ in 0..30 {
        game.step(Input::default(), assets());
    }
    assert!(
        game.entities
            .iter()
            .filter(|e| e.id == 261)
            .all(|e| { game.terrain.collision(e.x + 16.0, e.y + 16.0) })
    );
    game.player.x = 1030.0;
    game.player.y = 672.0;
    game.player.vx = 0.0;
    game.player.vy = 0.0;
    game.player.grounded = true;
    for _ in 0..49 {
        game.step(Input::default(), assets());
    }
    assert!(
        game.entities
            .iter()
            .filter(|e| e.id == 261)
            .all(|e| { game.terrain.collision(e.x + 16.0, e.y + 16.0) })
    );
    game.step(Input::default(), assets());
    assert!(
        game.entities
            .iter()
            .filter(|e| e.id == 261)
            .all(|e| { game.terrain.collision(e.x + 16.0, e.y + 16.0) == (e.x < 880.0) })
    );
    for _ in 0..50 {
        game.step(Input::default(), assets());
    }
    let boss = game
        .entities
        .iter()
        .find(|e| e.id == 260)
        .unwrap()
        .first_boss
        .as_ref()
        .unwrap();
    assert!(boss.removed);
    assert!(!boss.player_paused);
}
