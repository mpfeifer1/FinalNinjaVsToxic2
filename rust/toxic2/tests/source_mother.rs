use serde_json::Value;
use std::path::Path;
use toxic2::{
    game,
    mother::{Missile, Mother, MotherAssets, State},
};

#[test]
fn game_routes_blasts_through_mothers_cover_and_three_contact_heart() {
    use toxic2::game::{Blast, Game, Input};
    let art = toxic2::assets::Assets::load().unwrap();
    let mut game = Game::load(&art, 20, false).unwrap();
    game.player.x = 780.0;
    game.player.y = 672.0;
    game.player.invulnerable = u32::MAX;
    for _ in 0..210 {
        game.step(Input::default(), &art);
    }
    let boss = game
        .entities
        .iter()
        .find_map(|e| e.mother.as_ref())
        .unwrap();
    let [ox, oy] = boss.cover_origin();
    let (x, y) = (0..162)
        .flat_map(|y| (0..182).map(move |x| (x, y)))
        .find(|&(x, y)| {
            let i = (((oy + y) as usize) * game.terrain.width + (ox + x) as usize) * 4;
            boss.cover[(y as usize * 182 + x as usize) * 4 + 3] == 255
                && game.terrain.solid[i + 3] == 0
                && boss.underlying_ground().unwrap()[(y as usize * 182 + x as usize) * 4 + 3] == 0
        })
        .unwrap();
    let point = [f64::from(ox + x), f64::from(oy + y)];
    let heart = boss.heart_origin();
    assert!(game.terrain.collision(point[0], point[1]));
    game.blasts.push(Blast {
        x: point[0],
        y: point[1],
        kind: 1,
        age: 4,
    });
    game.step(Input::default(), &art);
    assert!(!game.terrain.collision(point[0], point[1]));
    game.blasts.clear();
    for contact in 1..=3 {
        game.blasts.push(Blast {
            x: heart[0],
            y: heart[1],
            kind: 1,
            age: 4,
        });
        game.step(Input::default(), &art);
        assert_eq!(
            game.entities.iter().find(|e| e.id == 267).unwrap().health,
            5
        );
        game.step(Input::default(), &art);
        assert_eq!(
            game.entities.iter().find(|e| e.id == 267).unwrap().health,
            if contact == 3 { 4 } else { 5 }
        );
    }
    game.player.x = 600.0;
    for _ in 0..165 {
        game.step(Input::default(), &art);
    }
    assert!(game.terrain.collision(point[0], point[1]));
    let boss = game
        .entities
        .iter()
        .find_map(|e| e.mother.as_ref())
        .unwrap();
    assert_eq!(boss.stage, 2);
}

fn assets() -> MotherAssets {
    MotherAssets::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..\\assets\\toxic2")).unwrap()
}

#[test]
fn intro_and_regrowth_shells_draw_at_the_same_world_position() {
    let assets = assets();
    let pixel = |name, age, x: f64, y: f64| {
        let frame = assets.frame(name, age).unwrap();
        let x = (x - f64::from(frame[4])).floor() as i32;
        let y = (y - f64::from(frame[5])).floor() as i32;
        if x < 0 || y < 0 || x >= frame[2] as i32 || y >= frame[3] as i32 {
            [0; 4]
        } else {
            assets
                .atlas
                .get_pixel(frame[0] as u32 + x as u32, frame[1] as u32 + y as u32)
                .0
        }
    };
    for age in [0, 20, 42] {
        let frame = assets.frame("regrowth", age).unwrap();
        let mut checked = 0;
        let mut matched = 0;
        for y in 0..frame[3] as u32 {
            for x in 0..frame[2] as u32 {
                let wx = f64::from(frame[4]) + f64::from(x);
                let wy = f64::from(frame[5]) + f64::from(y);
                let color = pixel("regrowth", age, wx, wy);
                if color[3] != 255 || !(-91.0..91.0).contains(&wx) || !(-148.0..14.0).contains(&wy)
                {
                    continue;
                }
                checked += 1;
                if (-1..=1).any(|dy| {
                    (-1..=1).any(|dx| {
                        pixel("grow", age, wx + f64::from(dx), wy + f64::from(dy)) == color
                    })
                }) {
                    matched += 1;
                }
            }
        }
        assert!(checked > 0, "Missing visible shell at age {age}");
        assert!(
            matched * 100 >= checked * 95,
            "Shell shifted at age {age}: only {matched}/{checked} pixels align"
        );
    }
}

#[test]
fn visible_head_matches_the_solid_surface_that_bombs_land_on() {
    let assets = assets();
    let collision_top = (0..assets.solid.height())
        .find(|&y| assets.solid.get_pixel(assets.solid.width() / 2, y)[3] != 0)
        .unwrap() as i32
        - assets.solid.height() as i32;
    let frame = assets.frame("pre", 0).unwrap();
    let x = (-frame[4]).floor() as u32;
    let visible_top = (0..frame[3] as u32)
        .find(|&y| {
            assets
                .atlas
                .get_pixel(frame[0] as u32 + x, frame[1] as u32 + y)[3]
                == 255
        })
        .unwrap() as f32
        + frame[5];
    assert_eq!(visible_top, collision_top as f32);
}

#[test]
fn game_runs_mothers_laser_pulse_debris_and_fixed_aim_missiles() {
    use toxic2::game::{Game, Input};
    use toxic2::mother::State;
    let art = toxic2::assets::Assets::load().unwrap();
    let mut game = Game::load(&art, 20, false).unwrap();
    game.player.x = 600.0;
    game.player.y = 672.0;
    game.player.invulnerable = u32::MAX;
    let boss = game
        .entities
        .iter_mut()
        .find_map(|e| e.mother.as_mut())
        .unwrap();
    boss.state = State::Laser;
    boss.laser.direction = 1;
    for _ in 0..32 {
        game.step(Input::default(), &art);
    }
    assert_eq!(game.beams.len(), 1);
    assert_eq!([game.beams[0].0, game.beams[0].1], [880.0, 523.0]);
    let boss = game
        .entities
        .iter_mut()
        .find_map(|e| e.mother.as_mut())
        .unwrap();
    boss.laser.active = false;
    boss.state = State::Pulse;
    for _ in 0..12 {
        game.step(Input::default(), &art);
    }
    assert!(
        game.entities
            .iter()
            .find_map(|e| e.mother.as_ref())
            .unwrap()
            .debris
            .iter()
            .any(|d| d.active)
    );
    game.entities
        .iter_mut()
        .find_map(|e| e.mother.as_mut())
        .unwrap()
        .state = State::Fire;
    for _ in 0..26 {
        game.step(Input::default(), &art);
    }
    assert!(
        !game
            .entities
            .iter()
            .find_map(|e| e.mother.as_ref())
            .unwrap()
            .missiles
            .is_empty()
    );
    assert!(game.shots.iter().all(|s| !s.missile));
}

#[test]
fn original_actionscript_mother_fight() {
    let assets = MotherAssets {
        art: serde_json::from_str(r#"{"file":"mother.png","animations":{}}"#).unwrap(),
        atlas: image::RgbaImage::new(1, 1),
        cover: image::RgbaImage::new(182, 162),
        solid: image::RgbaImage::new(174, 239),
        hole: image::RgbaImage::new(80, 80),
        border: image::RgbaImage::new(80, 80),
    };
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/mother-actionscript.json")).unwrap();
    let mut boss = Mother::new(880.0, 672.0, &assets);
    for (tick, f) in reference["frames"].as_array().unwrap().iter().enumerate() {
        let e = boss.step(800.0, 672.0, 2200.0, 800.0, |_, y| y >= 672.0, &assets);
        if f["contact"].as_bool().unwrap() {
            boss.heart_contact();
        }
        let actual = serde_json::json!({
            "state":boss.state as u8,"stage":boss.stage,"hits":boss.hits,
            "hit":boss.hit,"hit_count":boss.hit_count,"hit_record":boss.hit_record,
            "wait":boss.wait_count,"paused":boss.player_paused,"finished":boss.finished
        });
        for key in [
            "state",
            "stage",
            "hits",
            "hit",
            "hit_count",
            "hit_record",
            "wait",
            "paused",
            "finished",
        ] {
            assert_eq!(
                actual[key],
                f[key],
                "tick {tick}: {key}, visual={:?}/{}",
                boss.sprite(),
                boss.animation_age
            );
        }
        let events = f["events"].as_array().unwrap();
        let named = |name: &str| events.iter().any(|e| e[0] == name);
        assert_eq!(e.close_doors, named("close"), "doors at {tick}");
        assert_eq!(e.open_exit, named("open"), "exit at {tick}");
        assert_eq!(e.cover_changed, named("cover"), "cover at {tick}");
        assert_eq!(e.screen_shake, named("shake"), "shake at {tick}");
        assert_eq!(
            e.explosions.len(),
            events.iter().filter(|e| e[0] == "explosion").count(),
            "death at {tick}"
        );
        assert_eq!(
            boss.laser.active, f["laser"]["active"],
            "laser active at {tick}"
        );
        if boss.laser.active {
            assert_eq!(boss.laser.age, f["laser"]["age"], "laser age at {tick}");
            assert_eq!(
                boss.laser.degrees, f["laser"]["degrees"],
                "laser degrees at {tick}"
            );
            if let Some(end) = f["laser"]["end"].as_array() {
                for (i, value) in end.iter().enumerate() {
                    assert!(
                        (boss.laser.end[i] - value.as_f64().unwrap()).abs() < 1e-10,
                        "beam endpoint {i} at {tick}"
                    );
                }
            }
        }
        if let Some(shot) = events.iter().find(|e| e[0] == "missile") {
            let missile = boss.missiles.last().unwrap();
            assert_eq!(missile.age, 0, "shot tick {tick}");
            assert_eq!(
                missile.rotation,
                shot[1].as_f64().unwrap(),
                "shot aim {tick}"
            );
        }
    }
    assert!(boss.finished);
}

#[test]
fn cover_is_pixel_cut_restored_and_blocks_bombs() {
    let assets = assets();
    let mut boss = Mother::new(300.0, 300.0, &assets);
    let mut terrain = game::Terrain {
        width: 600,
        height: 400,
        ground: vec![0; 600 * 400 * 4],
        solid: vec![0; 600 * 400 * 4],
        revision: 0,
        conveyors: vec![],
    };
    boss.sync_terrain(&mut terrain);
    assert!(!boss.cover_collision(300.0, 250.0));
    boss.state = State::Grow;
    for _ in 0..44 {
        boss.step(220.0, 300.0, 600.0, 400.0, |_, _| false, &assets);
    }
    assert_eq!(boss.state, State::Wait);
    let intact = boss.cover.clone();
    let pixel = (0..162)
        .flat_map(|y| (0..182).map(move |x| (x, y)))
        .find(|&(x, y)| intact[(y * 182 + x) * 4 + 3] == 255)
        .unwrap();
    let wx = 209.0 + pixel.0 as f64;
    let wy = 152.0 + pixel.1 as f64;
    assert!(boss.cover_collision(wx, wy));
    boss.cut_cover(wx, wy, &assets);
    assert!(!boss.cover_collision(wx, wy));
    boss.sync_terrain(&mut terrain);
    let index = ((wy as usize) * 600 + wx as usize) * 4;
    assert_eq!(terrain.ground[index + 3], 0);
    assert!(boss.heart_overlap(&assets, |_, _| true));
    assert!(!boss.heart_overlap(&assets, |_, _| false));
    assert!(!boss.heart_contact());
    assert!(!boss.heart_contact());
    assert!(boss.heart_contact());
    for _ in 0..163 {
        boss.step(220.0, 300.0, 600.0, 400.0, |_, _| false, &assets);
    }
    assert_eq!(boss.cover, intact);
    boss.sync_terrain(&mut terrain);
    assert_eq!(terrain.ground[index + 3], 255);
    boss.cut_cover(wx, wy, &assets);
    boss.sync_terrain(&mut terrain);
    assert_eq!(terrain.ground[index + 3], 0);
}

#[test]
fn original_missile_flight() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/mother-actionscript.json")).unwrap();
    for flight in reference["missiles"].as_array().unwrap() {
        let mut missile = Missile::new(880.0, 523.0, flight["direction"].as_f64().unwrap());
        for frame in flight["frames"].as_array().unwrap() {
            missile.step(2200.0, 800.0);
            assert!(
                (missile.x - frame[0].as_f64().unwrap()).abs() < 1e-10,
                "direction {}, age {}, actual {}, expected {}",
                flight["direction"],
                missile.age,
                missile.x,
                frame[0]
            );
            assert!((missile.y - frame[1].as_f64().unwrap()).abs() < 1e-10);
            assert_eq!(missile.active, !frame[2].as_bool().unwrap());
        }
    }
}

#[test]
fn original_falling_debris_and_hidden_head_mask() {
    let assets = assets();
    let boss = Mother::new(300.0, 300.0, &assets);
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/mother-actionscript.json")).unwrap();
    let mut debris = boss.debris[0].clone();
    debris.active = true;
    for frame in reference["debris"].as_array().unwrap() {
        debris.step(800.0);
        assert_eq!(debris.y, frame[0].as_f64().unwrap());
        assert_eq!(debris.active, frame[2].as_bool().unwrap());
    }
    let f = assets.frame("head_mask", 0).unwrap();
    let point = (0..f[3] as u32)
        .find_map(|y| {
            (0..f[2] as u32).find_map(|x| {
                (assets.atlas.get_pixel(f[0] as u32 + x, f[1] as u32 + y)[3] != 0).then_some((x, y))
            })
        })
        .expect("Original invisible head shape must be usable as a pixel hit mask");
    assert!(boss.danger_pixel(
        &assets,
        300.0 + f64::from(f[4]) + f64::from(point.0),
        151.0 + f64::from(f[5]) + f64::from(point.1)
    ));
    assert!(boss.sprites().iter().all(|s| s.name != "head_mask"));
    assert_eq!(assets.art.animations["laser_hold"].frames.len(), 135);
}
