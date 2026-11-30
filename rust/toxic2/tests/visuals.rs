use serde_json::Value;
use std::{collections::BTreeMap, sync::OnceLock};
use toxic2::{
    assets::Assets,
    game::{Game, Save},
    presentation,
};

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load().unwrap())
}

fn source() -> Value {
    serde_json::from_str(include_str!("fixtures/visuals-actionscript.json")).unwrap()
}

fn visual_metadata() -> Value {
    serde_json::from_slice(&std::fs::read(assets().root.join("visuals.json")).unwrap()).unwrap()
}

fn pixels(name: &str, frame: u32) -> Vec<[u8; 4]> {
    let a = assets();
    let r = a.sprite(name, "default", frame).unwrap();
    (0..r[3] as usize)
        .flat_map(|y| (0..r[2] as usize).map(move |x| a.pixel(r, x, y)))
        .collect()
}

#[test]
fn original_acid_tiles_preserve_nested_flow_splash_surface_and_bubble_layers() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/environment-actionscript.json")).unwrap();
    for (tile, expected) in source["tiles"].as_object().unwrap() {
        let layers = toxic2::environment::acid_tile(tile.parse().unwrap(), 37);
        let expected = expected.as_array().unwrap();
        assert_eq!(layers.len(), expected.len(), "Tile {tile}");
        for (layer, original) in layers.iter().zip(expected) {
            assert_eq!(layer.name, original["name"].as_str().unwrap());
            for (field, value) in [
                ("x", layer.x),
                ("y", layer.y),
                ("sx", layer.sx),
                ("sy", layer.sy),
            ] {
                assert!((f64::from(value) - original[field].as_f64().unwrap()).abs() < 0.00001);
            }
            assert_eq!(layer.age, 37);
        }
    }
}

#[test]
fn original_bottom_acid_tracks_camera_and_covers_the_short_level_eight_viewport() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/environment-actionscript.json")).unwrap();
    for case in source["pools"].as_array().unwrap() {
        let scroll = [
            case["scroll"][0].as_f64().unwrap(),
            case["scroll"][1].as_f64().unwrap(),
        ];
        let layers = toxic2::environment::acid_pool(
            scroll,
            case["width"].as_u64().unwrap() as usize,
            case["height"].as_u64().unwrap() as usize,
            0,
        );
        for (name, field, dx) in [
            ("acid_surface_left", "surface", 0.0),
            ("acid_wall", "wall", 0.0),
            ("acid_bubbles", "atmosphere", 0.0),
            ("acid_smoke", "atmosphere", 14.5),
        ] {
            let layer = layers.iter().find(|l| l.name == name).unwrap();
            assert!((f64::from(layer.x) - case[field][0].as_f64().unwrap() - dx).abs() < 0.0001);
            let dy = if name == "acid_smoke" { 10.0 } else { 0.0 };
            assert!((f64::from(layer.y) - case[field][1].as_f64().unwrap() - dy).abs() < 0.0001);
        }
        if case["height"] == 384 {
            let fill = layers.iter().find(|l| l.name == "acid_fill").unwrap();
            assert!(fill.y <= 384.0 && fill.y + 32.0 * fill.sy >= 400.0);
        }
    }
}

#[test]
fn exported_original_acid_timelines_contain_changing_pixels_not_static_placeholders() {
    let a = assets();
    let bytes = std::fs::read(a.root.join("environment.json")).unwrap();
    let metadata: Value = serde_json::from_slice(&bytes).unwrap();
    let environment: toxic2::environment::Environment = serde_json::from_slice(&bytes).unwrap();
    let atlas = image::open(a.root.join(&environment.file))
        .unwrap()
        .into_rgba8();
    let source: Value =
        serde_json::from_str(include_str!("fixtures/environment-actionscript.json")).unwrap();
    for (name, original) in source["animations"].as_object().unwrap() {
        let frames = &environment.animations[name].frames;
        assert_eq!(frames.len() as u64, original["count"].as_u64().unwrap());
        assert_eq!(
            metadata["animations"][name]["source_id"],
            original["source_id"]
        );
        assert_eq!(
            environment.frame(name, frames.len() as u32),
            Some(frames[0])
        );
        let pixels = |r: &[f32; 6]| {
            image::imageops::crop_imm(&atlas, r[0] as u32, r[1] as u32, r[2] as u32, r[3] as u32)
                .to_image()
        };
        for frame in frames {
            assert!(frame[0] + frame[2] <= atlas.width() as f32);
            assert!(frame[1] + frame[3] <= atlas.height() as f32);
        }
        if frames.len() > 1 {
            let first = pixels(&frames[0]);
            assert!(
                frames.iter().skip(1).any(|r| pixels(r) != first),
                "{name} must animate"
            );
        }
    }
}

#[test]
fn original_spider_legs_are_animated_in_the_registered_root_not_a_static_body() {
    let a = assets();
    let source = source();
    let metadata = visual_metadata();
    assert_eq!(metadata["sha256"], source["sha256"]);
    assert_eq!(source["spiderLegs"].as_array().unwrap().len(), 4);
    for leg in source["spiderLegs"].as_array().unwrap() {
        let id = leg["id"].as_u64().unwrap().to_string();
        assert_eq!(source["timelines"][id]["frames"], 31);
    }
    let expected = source["timelines"]["2202"]["frames"].as_u64().unwrap() as u32;
    assert_eq!(a.frame_count("spider_visual", "default"), expected);
    assert_eq!(metadata["animations"]["spider_visual"]["source_id"], 2205);
    assert_eq!(presentation::spider_visual_frame(1), 0);
    assert_eq!(presentation::spider_visual_frame(expected + 1), 0);
    let first = pixels("spider_visual", 0);
    for frame in [7, 15, 23] {
        let geometry = a
            .sprite_geometry("spider_visual", "default", frame, false)
            .unwrap();
        let image = pixels("spider_visual", frame);
        assert_eq!(first.len(), image.len());
        let width = geometry.source[2] as usize;
        let moving_arm_pixels = first
            .iter()
            .zip(&image)
            .enumerate()
            .filter(|(index, (a, b))| {
                let x = (index % width) as f32 + geometry.bounds[0];
                x.abs() > 80.0 && a != b
            })
            .count();
        assert!(
            moving_arm_pixels > 100,
            "Missing leg animation at frame {frame}"
        );
    }
}

#[test]
fn original_hud_positions_masks_font_digits_and_saved_cell_total_are_preserved() {
    let source = source();
    let metadata = visual_metadata();
    for original in source["hud"].as_array().unwrap() {
        let name = match original["id"].as_u64().unwrap() {
            453 => "bomb",
            1559 => "health",
            2162 => "cells",
            565 => "boss",
            1926 => "pause",
            _ => unreachable!(),
        };
        assert_eq!(
            metadata["hud"][name][0].as_f64(),
            original["matrix"][4].as_f64()
        );
        assert_eq!(
            metadata["hud"][name][1].as_f64(),
            original["matrix"][5].as_f64()
        );
    }
    for (digit, advance) in source["numericAdvances"].as_object().unwrap() {
        assert_eq!(
            metadata["numeric_advances"][digit].as_f64(),
            advance.as_f64()
        );
    }
    let advances: BTreeMap<char, f32> =
        serde_json::from_value(source["numericAdvances"].clone()).unwrap();
    assert_eq!(
        presentation::hud_digits(101, &advances),
        vec![('1', 0.0), ('0', -4.0), ('1', -11.0)]
    );
    let green = |name: &str| {
        pixels(name, 0)
            .iter()
            .filter(|p| p[3] > 0 && p[1] > 150 && p[0] < 160)
            .count()
    };
    let mut previous = 0;
    for health in 0..=4 {
        let current = green(&format!("hud_health_{health}"));
        assert!(current > previous);
        previous = current;
    }
    let a = assets();
    let mut g = Game::load(a, 1, false).unwrap();
    let mut save = Save::default();
    save.cells.extend(["level1:10".into(), "secret2:20".into()]);
    g.cells.extend([10, 11]);
    assert_eq!(presentation::hud_cell_count(&save, &g), 3);
    save.record(&g);
    assert_eq!(presentation::hud_cell_count(&save, &g), 3);
    g.secret = true;
    assert_eq!(presentation::hud_cell_count(&save, &g), 5);
    for kind in 2..=4 {
        assert_ne!(
            pixels(&format!("hud_bomb_{kind}_1"), 0),
            pixels(&format!("hud_bomb_{kind}_5"), 0)
        );
    }
}

#[test]
fn original_collection_and_emitter_clips_finish_independently_then_respawn() {
    let source = source();
    let a = assets();
    let count = source["timelines"]["928"]["frames"].as_u64().unwrap() as u32;
    let emitter_count = source["timelines"]["470"]["frames"].as_u64().unwrap() as u32;
    assert_eq!(count, 35);
    assert_eq!(emitter_count, 34);
    assert_eq!(
        source["pickupEvents"][0],
        serde_json::json!(["pickup", "collect"])
    );
    assert_eq!(
        source["pickupEvents"][1],
        serde_json::json!(["spawner", "collect"])
    );
    for id in [244, 245, 246, 273] {
        let normal = presentation::pickup_visual(id, 0, None);
        let collect = presentation::pickup_visual(id, 0, Some(0));
        assert_eq!(a.frame_count(collect.name, "default"), count);
        assert_ne!(normal.name, collect.name);
        assert_ne!(pixels(collect.name, 0), pixels(collect.name, 20));
    }
    for age in 0..=count {
        let collection = presentation::pickup_age(51 + age, Some(51));
        assert_eq!(collection.is_some(), age < count);
        let emitter = presentation::spawner_visual(collection);
        assert_eq!(emitter.name == "spawner_collect", age < emitter_count);
    }
}

#[test]
fn original_gate_motion_runs_after_collision_is_cleared_and_holds_its_endpoints() {
    let source = source();
    let a = assets();
    let duration = source["timelines"]["1296"]["frames"].as_u64().unwrap() as u32;
    assert_eq!(a.frame_count("gate_open", "default"), duration);
    assert_eq!(
        a.frame_count("gate_close", "default"),
        source["timelines"]["1295"]["frames"].as_u64().unwrap() as u32
    );
    assert_eq!(
        presentation::gate_visual(1, None).unwrap().name,
        "gate_closed"
    );
    for age in 0..duration {
        let frame = presentation::gate_visual(2, Some(age)).unwrap();
        assert_eq!(frame.name, "gate_open");
        assert_eq!(frame.frame, age);
    }
    assert!(presentation::gate_visual(2, Some(duration)).is_none());
    assert!(presentation::gate_visual(3, None).is_none());
    assert_eq!(presentation::gate_visual(3, Some(10)).unwrap().frame, 10);
    assert_eq!(presentation::gate_visual(4, Some(100)).unwrap().frame, 14);
    assert_ne!(pixels("gate_open", 0), pixels("gate_open", 7));
    assert_ne!(pixels("gate_close", 0), pixels("gate_close", 7));
}

#[test]
fn original_gate_and_station_collision_fills_do_not_hide_their_metal_art() {
    let source = source();
    for (level, id, name) in [(1, 275, "door"), (4, 245, "station")] {
        let game = Game::load(assets(), level, false).unwrap();
        let rendered = presentation::solid_pixels(&game);
        let entity = game
            .entities
            .iter()
            .find(|e| e.id == id || id == 273 && matches!(e.id, 244..=246))
            .unwrap();
        let index = (entity.y as usize * game.terrain.width + entity.x as usize) * 4;
        let expected: Vec<u8> = source["collisionFills"][name]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u8)
            .collect();
        assert_eq!(&rendered[index..index + 4], &expected);
        assert_eq!(&game.terrain.solid[index..index + 4], &[78, 105, 98, 255]);
    }
}
