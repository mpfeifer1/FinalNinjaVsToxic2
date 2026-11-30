use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf, sync::OnceLock};
use toxic2::{
    assets::Assets,
    game::{Blast, Game, Input},
};

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load().unwrap())
}

fn source() -> Value {
    serde_json::from_str(include_str!("fixtures/genesis-actionscript.json")).unwrap()
}

fn level() -> Game {
    let mut game = Game::load(assets(), 15, false).unwrap();
    game.entities.clear();
    game.player.invulnerable = u32::MAX;
    game
}

#[test]
fn original_level_fifteen_grid_stays_empty_without_explosions() {
    let mut game = level();
    let source = source();
    assert_eq!(game.level.cols as u64, source["cols"].as_u64().unwrap());
    let grid: Vec<_> = game
        .level
        .background
        .iter()
        .enumerate()
        .filter_map(|(i, id)| (*id == 240).then_some(i as u64))
        .collect();
    assert_eq!(
        grid,
        serde_json::from_value::<Vec<u64>>(source["grid"].clone()).unwrap()
    );
    let ground = game.terrain.ground.clone();
    let solid = game.terrain.solid.clone();
    for _ in 0..181 {
        game.step(Input::default(), assets());
    }
    assert!(
        game.terrain.ground == ground,
        "Construction grids must not fill on a timer"
    );
    assert!(game.terrain.solid == solid);
}

#[test]
fn level_fifteen_blasts_grow_the_original_masked_pixels_with_original_frame_timing() {
    let a = assets();
    let source = source();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let bitmaps: BTreeMap<_, _> = source["bitmaps"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, file)| {
            let image = image::open(root.join(file.as_str().unwrap()))
                .unwrap()
                .into_rgba8();
            let rect = a.sprite(name, "", 0).unwrap();
            for (x, y, pixel) in image.enumerate_pixels() {
                assert_eq!(
                    a.pixel(rect, x as usize, y as usize),
                    pixel.0,
                    "Original bitmap {name}, {x},{y}"
                );
            }
            (name.as_str(), image)
        })
        .collect();
    for trace in source["traces"].as_array().unwrap() {
        let x = trace["x"].as_f64().unwrap();
        let y = trace["y"].as_f64().unwrap();
        let edge = source["grid"][0].as_u64().unwrap() as usize;
        let edge_x = (edge % source["cols"].as_u64().unwrap() as usize * 32) as f64;
        let edge_y = (edge / source["cols"].as_u64().unwrap() as usize * 32) as f64;
        let positions = if trace["kind"] == 1 {
            vec![(x, y), (edge_x, edge_y), (50.0, 80.0)]
        } else {
            vec![(x, y)]
        };
        for (x, y) in positions {
            let mut game = level();
            let mut expected = game.terrain.solid.clone();
            game.blasts.push(Blast {
                x,
                y,
                kind: trace["kind"].as_u64().unwrap() as u8,
                age: 0,
            });
            for frame in trace["frames"].as_array().unwrap() {
                for copy in frame["writes"].as_array().unwrap() {
                    assert_eq!(copy["mask"], "genesis");
                    assert_eq!(copy["merge"], true);
                    assert_eq!(copy["dest"], copy["maskPoint"]);
                    let image = &bitmaps[copy["bitmap"].as_str().unwrap()];
                    let dx = copy["dest"]["x"].as_f64().unwrap() + x - trace["x"].as_f64().unwrap();
                    let dy = copy["dest"]["y"].as_f64().unwrap() + y - trace["y"].as_f64().unwrap();
                    for (sx, sy, pixel) in image.enumerate_pixels() {
                        let px = dx as i32 + sx as i32;
                        let py = dy as i32 + sy as i32;
                        if px < 0
                            || py < 0
                            || px >= game.terrain.width as i32
                            || py >= game.terrain.height as i32
                        {
                            continue;
                        }
                        let cell = py as usize / 32 * game.level.cols + px as usize / 32;
                        if game.level.background[cell] != 240 || pixel[3] == 0 {
                            continue;
                        }
                        let i = (py as usize * game.terrain.width + px as usize) * 4;
                        let sa = f64::from(pixel[3]) / 255.0;
                        let da = f64::from(expected[i + 3]) / 255.0;
                        let alpha = sa + da * (1.0 - sa);
                        for channel in 0..3 {
                            expected[i + channel] = ((f64::from(pixel[channel]) * sa
                                + f64::from(expected[i + channel]) * da * (1.0 - sa))
                                / alpha)
                                .round() as u8;
                        }
                        expected[i + 3] = (alpha * 255.0).round() as u8;
                    }
                }
                game.step(Input::default(), a);
                for py in (y as i32 - 41).max(0)..(y as i32 + 39).min(game.terrain.height as i32) {
                    let start =
                        (py as usize * game.terrain.width + (x as i32 - 41).max(0) as usize) * 4;
                    let end = (py as usize * game.terrain.width
                        + (x as i32 + 39).min(game.terrain.width as i32) as usize)
                        * 4;
                    assert!(
                        game.terrain.solid[start..end] == expected[start..end],
                        "Kind {}, frame {}, position {x},{y}, row {py}",
                        trace["kind"],
                        frame["age"]
                    );
                }
            }
            assert!(
                game.terrain.solid == expected,
                "No growth may leak outside the original stamp"
            );
        }
    }
}

#[test]
fn generated_level_fifteen_paths_support_the_player_and_reset_on_reload() {
    let a = assets();
    let reference = source();
    let x = reference["traces"][0]["x"].as_f64().unwrap();
    let y = reference["traces"][0]["y"].as_f64().unwrap();
    let mut game = level();
    let initial = game.terrain.solid.clone();
    game.blasts.push(Blast {
        x,
        y,
        kind: 1,
        age: 0,
    });
    for _ in 0..32 {
        game.step(Input::default(), a);
    }
    assert!(game.terrain.solid != initial);
    let top = (y as i32 - 41..y as i32 + 40)
        .find(|py| game.terrain.collision(x, f64::from(*py)))
        .unwrap();
    game.player.x = x;
    game.player.y = f64::from(top - 10);
    game.player.vx = 0.0;
    game.player.vy = 0.0;
    game.player.grounded = false;
    game.player.movement = toxic2::controller::Movement::default();
    game.player.movement.phase = toxic2::controller::Phase::Fall;
    for _ in 0..20 {
        game.step(Input::default(), a);
    }
    assert!(game.player.grounded);
    assert!((game.player.y - f64::from(top)).abs() <= 1.0);
    assert!(
        level().terrain.solid == initial,
        "Restart must clear constructed paths"
    );
}

#[test]
fn digger_pulses_use_original_game_explosion_offsets() {
    let a = assets();
    let mut game = level();
    game.player.bomb_type = 3;
    game.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        a,
    );
    game.player.x += 300.0;
    let expected = source();
    let offset = expected["offsets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["kind"] == 3)
        .unwrap();
    let dy = offset["explosion"][1].as_f64().unwrap() - offset["bomb"][1].as_f64().unwrap();
    for _ in 0..181 {
        game.step(Input::default(), a);
        if let Some(bomb) = game.bombs.first()
            && bomb.digging
            && bomb.age.is_multiple_of(20)
        {
            let blast = game.blasts.last().unwrap();
            assert!((blast.x - bomb.body.x).abs() < 0.00001);
            assert!((blast.y - bomb.body.y - dy).abs() < 0.00001);
        }
    }
}
