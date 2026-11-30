use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf};
use toxic2::{
    assets::Assets,
    bomb::{BasicBomb, Boundaries, CollisionWorld},
    digger::DiggerAnimation,
    game::{Bomb, Game, Input},
    level::Level,
};

fn reference() -> Value {
    serde_json::from_str(include_str!("fixtures/digger-actionscript.json")).unwrap()
}

struct World<'a>(&'a str);

impl CollisionWorld for World<'_> {
    fn scenery_collision(&self, x: f64, y: f64) -> bool {
        match self.0 {
            "right" => x >= 25.0,
            "left" => x <= -25.0,
            "up" => y <= -25.0,
            "down" => y >= 25.0,
            "corner" => x <= -25.0 || y >= 25.0,
            _ => false,
        }
    }

    fn conveyor_speed(&self, _: &BasicBomb) -> Option<f64> {
        None
    }
}

fn boundaries() -> Boundaries {
    Boundaries {
        left: -8.5,
        right: 8.5,
        top: -8.5,
        bottom: 8.5,
    }
}

#[test]
fn attachment_selection_and_nested_clock_follow_executed_digger_as2() {
    for trace in reference()["traces"].as_array().unwrap() {
        let world = World(trace["plane"].as_str().unwrap());
        let mut body = BasicBomb::new(
            0.0,
            0.0,
            trace["vx"].as_f64().unwrap(),
            trace["vy"].as_f64().unwrap(),
            boundaries(),
            &world,
        );
        let mut animation = if trace["placed"] == true {
            DiggerAnimation::placed()
        } else {
            DiggerAnimation::default()
        };
        for row in trace["rows"].as_array().unwrap().iter().take(101) {
            animation.step(&mut body, &world);
            for (field, actual) in [
                ("x", body.x),
                ("y", body.y),
                ("vx", body.vx),
                ("vy", body.vy),
            ] {
                let expected = row[field].as_f64().unwrap();
                assert!(
                    (actual - expected).abs() < 1e-8,
                    "{} tick {} {field}: {actual} != {expected}",
                    trace["name"],
                    row["tick"]
                );
            }
            assert_eq!(
                animation.attachment.label(),
                row["state"].as_str().unwrap(),
                "{} tick {}",
                trace["name"],
                row["tick"]
            );
            assert_eq!(
                animation.age.saturating_sub(1),
                row["blink"].as_u64().unwrap() as u32
            );
        }
    }
}

fn bitmap_images(assets: &Assets) -> BTreeMap<u32, image::RgbaImage> {
    std::fs::read_dir(assets.root.join("original").join("images"))
        .unwrap()
        .map(Result::unwrap)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".png") {
                return None;
            }
            let id = name.split(['_', '.']).next()?.parse().ok()?;
            Some((id, image::open(e.path()).unwrap().into_rgba8()))
        })
        .collect()
}

fn assert_original_bitmap(
    assets: &Assets,
    bitmaps: &BTreeMap<u32, image::RgbaImage>,
    sprite: &str,
    state: &str,
    frame: u32,
    expected: &Value,
) {
    let geometry = assets.sprite_geometry(sprite, state, frame, false).unwrap();
    let bitmap = &bitmaps[&(expected["bitmap"]["id"].as_u64().unwrap() as u32)];
    let origin = expected["bitmap"]["origin"].as_array().unwrap();
    let dx = origin[0].as_f64().unwrap() as f32 - geometry.bounds[0];
    let dy = origin[1].as_f64().unwrap() as f32 - geometry.bounds[1];
    let sx = expected["bitmap"]["scale"][0].as_f64().unwrap() as f32;
    let sy = expected["bitmap"]["scale"][1].as_f64().unwrap() as f32;
    assert!((dx - dx.round()).abs() < 0.01 && (dy - dy.round()).abs() < 0.01);
    for (x, y, pixel) in bitmap.enumerate_pixels() {
        if pixel.0[3] != 0 {
            assert_eq!(
                assets.pixel(
                    geometry.source,
                    (dx + sx * (x as f32 + if sx < 0.0 { 1.0 } else { 0.0 })) as usize,
                    (dy + sy * (y as f32 + if sy < 0.0 { 1.0 } else { 0.0 })) as usize
                ),
                pixel.0,
                "{sprite}:{state} frame {frame} pixel ({x},{y})",
            );
        }
    }
}

#[test]
fn nested_shell_and_fuse_rasters_match_original_swf_bitmap_layers() {
    let assets = Assets::load().unwrap();
    let bitmaps = bitmap_images(&assets);
    let source = reference();
    for (state, frames) in source["selector_states"].as_object().unwrap() {
        if state == "hidden" {
            continue;
        }
        for (frame, expected) in frames.as_array().unwrap().iter().enumerate() {
            assert_original_bitmap(
                &assets,
                &bitmaps,
                "digger_shell",
                state,
                frame as u32,
                expected,
            );
        }
    }
    for (frame, expected) in source["fuse"]
        .as_array()
        .unwrap()
        .iter()
        .take(101)
        .enumerate()
    {
        assert_original_bitmap(&assets, &bitmaps, "digger_fuse", "", frame as u32, expected);
    }
    for (frame, expected) in source["robot"].as_array().unwrap().iter().enumerate() {
        // The robot has an outer registration of (-19,-45).
        let mut expected = expected.clone();
        expected["bitmap"]["origin"][0] =
            (expected["bitmap"]["origin"][0].as_f64().unwrap() - 19.0).into();
        expected["bitmap"]["origin"][1] =
            (expected["bitmap"]["origin"][1].as_f64().unwrap() - 45.0).into();
        assert_original_bitmap(
            &assets,
            &bitmaps,
            "digger_robot",
            "",
            frame as u32,
            &expected,
        );
    }
}

#[test]
fn conveyors_and_laser_display_parts_follow_original_nested_timelines() {
    let assets = Assets::load().unwrap();
    let bitmaps = bitmap_images(&assets);
    let source = reference();
    for conveyor in source["conveyors"].as_array().unwrap() {
        let name = conveyor["name"].as_str().unwrap();
        let frames = conveyor["frames"].as_array().unwrap();
        assert_eq!(assets.frame_count(name, ""), frames.len() as u32);
        for (frame, expected) in frames.iter().enumerate() {
            let mut expected = expected.clone();
            for axis in 0..2 {
                expected["bitmap"]["origin"][axis] =
                    (expected["bitmap"]["origin"][axis].as_f64().unwrap()
                        + conveyor["origin"][axis].as_f64().unwrap())
                    .into();
            }
            assert_original_bitmap(&assets, &bitmaps, name, "", frame as u32, &expected);
        }
    }
    assert_original_bitmap(
        &assets,
        &bitmaps,
        "laser_head",
        "",
        0,
        &source["laser_head"],
    );
    for (frame, expected) in source["laser_spark"].as_array().unwrap().iter().enumerate() {
        assert_original_bitmap(&assets, &bitmaps, "laser_spark", "", frame as u32, expected);
    }
    for laser in source["lasers"].as_array().unwrap() {
        for row in laser["rows"].as_array().unwrap() {
            assert_eq!(
                toxic2::presentation::laser_rotation(
                    laser["id"].as_i64().unwrap() as i32,
                    row["frame"].as_u64().unwrap() as u32
                ),
                row["rotation"].as_f64().unwrap() as f32
            );
            for ((width, color), expected) in toxic2::presentation::LASER_STROKES
                .iter()
                .zip(row["strokes"].as_array().unwrap())
            {
                assert_eq!(*width, expected["width"].as_f64().unwrap() as f32);
                let packed =
                    u32::from(color[0]) << 16 | u32::from(color[1]) << 8 | u32::from(color[2]);
                assert_eq!(packed, expected["color"].as_u64().unwrap() as u32);
            }
        }
    }
}

#[test]
fn production_fuse_callback_hides_both_layers_without_restart_on_attachment() {
    let a = Assets::load().unwrap();
    let mut level = Level {
        cols: 24,
        rows: 64,
        ground: vec![0; 24 * 64],
        solid: vec![0; 24 * 64],
        objects: vec![0; 24 * 64],
        background: vec![0; 24 * 64],
        lasers: vec![],
        holograms: vec![],
        texts: vec![],
    };
    level.objects[60 * 24 + 20] = 2;
    for col in 0..24 {
        level.solid[62 * 24 + col] = 3;
    }
    let mut g = Game::from_level(&a, level, 1, false).unwrap();
    g.bombs.push(Bomb {
        body: BasicBomb::new(200.0, 200.0, 0.0, 0.0, boundaries(), &g.terrain),
        kind: 3,
        age: 0,
        pulses: 0,
        digging: false,
        dig_dir: (0.0, 1.0),
        digger_animation: DiggerAnimation::placed(),
        walker: toxic2::walker::Walker::default(),
    });
    let fixture = reference();
    let trace = fixture["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["placed"] == true)
        .unwrap();
    for row in trace["rows"].as_array().unwrap() {
        g.step(Input::default(), &a);
        let b = &g.bombs[0];
        assert_eq!(
            b.digger_layers().is_none(),
            row["hidden"].as_bool().unwrap(),
            "tick {}",
            row["tick"]
        );
        if let Some((state, blink, fuse)) = b.digger_layers() {
            assert_eq!(state, row["state"].as_str().unwrap());
            assert_eq!(blink, row["blink"].as_u64().unwrap() as u32);
            assert_eq!(fuse + 1, row["tick"].as_u64().unwrap() as u32);
        }
    }
    g.bombs.clear();
    g.player.x = 500.0;
    g.player.y = 100.0;
    g.player.grounded = false;
    g.player.bomb_type = 3;
    g.step(
        Input {
            duck: true,
            bomb: true,
            ..Input::default()
        },
        &a,
    );
    assert_eq!(
        g.bombs[0].digger_layers().unwrap().0,
        "normal",
        "Holding duck in midair does not pass DUCK to the original initPlayer"
    );
    g.bombs.clear();
    g.bombs.push(Bomb {
        body: BasicBomb::new(200.0, 200.0, 3.0, -3.0, boundaries(), &g.terrain),
        kind: 3,
        age: 0,
        pulses: 0,
        digging: false,
        dig_dir: (0.0, 0.0),
        digger_animation: DiggerAnimation::default(),
        walker: toxic2::walker::Walker::default(),
    });
    for row in fixture["traces"][0]["rows"].as_array().unwrap() {
        g.step(Input::default(), &a);
        let b = &g.bombs[0];
        assert_eq!(
            b.digger_layers().is_none(),
            row["hidden"].as_bool().unwrap()
        );
        assert!((b.body.x - 200.0 - row["x"].as_f64().unwrap()).abs() < 1e-8);
        assert!((b.body.y - 200.0 - row["y"].as_f64().unwrap()).abs() < 1e-8);
        assert_eq!(u64::from(b.pulses), row["explosions"].as_u64().unwrap());
        if !row["explosion_position"].is_null() {
            let blast = g.blasts.last().unwrap();
            assert!(
                (blast.x - 200.0 - row["explosion_position"][0].as_f64().unwrap()).abs() < 1e-8
            );
            assert!(
                (blast.y - 190.0 - row["explosion_position"][1].as_f64().unwrap()).abs() < 1e-8,
                "Game.createExplosion places the explosion ten pixels above DiggerBomb's callback"
            );
        }
    }
}

#[test]
fn independent_source_fixture_remains_regenerable() {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("reference-digger.mjs");
    let status = std::process::Command::new("node")
        .arg(script)
        .arg("--check")
        .status()
        .unwrap();
    assert!(status.success());
}
