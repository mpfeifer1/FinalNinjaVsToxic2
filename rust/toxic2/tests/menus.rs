use serde_json::Value;
use toxic2::{
    assets::Assets,
    menus::{Manifest, button_state, frame_at, title_motion},
};

fn original() -> Value {
    serde_json::from_str(include_str!("fixtures/menus-actionscript.json")).unwrap()
}

#[test]
fn original_swf_screen_layouts_include_all_main_and_secret_zones() {
    let assets = Assets::load().unwrap();
    let menu = Manifest::load(&assets.root).unwrap();
    let original = original();
    for (name, source) in original["screens"].as_object().unwrap() {
        let screen = &menu.screens[name];
        assert_eq!(screen.source_frame as u64, source["frame"]);
        for expected in source["buttons"].as_array().unwrap() {
            let id = expected["id"].as_u64().unwrap() as u32;
            let button = screen
                .buttons
                .iter()
                .find(|b| b.id == id)
                .unwrap_or_else(|| panic!("{name} missing SWF clip {id}"));
            for (actual, field) in [
                (button.x, "x"),
                (button.y, "y"),
                (button.sx, "sx"),
                (button.sy, "sy"),
            ] {
                if let Some(expected) = expected[field].as_f64() {
                    assert!(
                        (actual as f64 - expected).abs() < 0.0001,
                        "{name}/{id}/{field}"
                    );
                }
            }
        }
    }
    let levels: Vec<_> = menu.screens["map"]
        .buttons
        .iter()
        .filter_map(|b| b.level())
        .collect();
    assert_eq!(levels.len(), 30);
    assert_eq!(levels.iter().filter(|(_, secret)| *secret).count(), 10);
    for secret in toxic2::game::SECRET_LEVELS {
        assert!(levels.contains(&(secret, true)));
    }
    assert_eq!(menu.resources["help"].frames.len(), 560);
    assert!(menu.resources["title"].frames.len() > 1);
}

#[test]
fn original_stopped_button_clock_never_alternates_completion_highlights() {
    let source = original();
    for (age, expected) in source["clock"].as_array().unwrap().iter().enumerate() {
        let hover = (30..120).contains(&age);
        let down = age == 60;
        assert_eq!(
            button_state(true, hover, down).source_label(),
            expected.as_str().unwrap()
        );
        assert_eq!(frame_at(age as u32, 13, true), 0);
    }
    assert_eq!(button_state(false, true, true).source_label(), "off");
    let assets = Assets::load().unwrap();
    let menu = Manifest::load(&assets.root).unwrap();
    for name in [
        "level_complete",
        "level_complete_found_secret",
        "secret_level_complete",
        "game_complete",
    ] {
        for button in &menu.screens[name].buttons {
            for state in ["up", "over"] {
                let resource = &menu.resources[&format!("button-{}-{state}", button.id)];
                assert_eq!(
                    resource.frames.len(),
                    1,
                    "stopped source state {name}/{state}"
                );
                assert!(assets.root.join(&resource.frames[0]).is_file());
                assert_eq!(
                    resource.source_frame as u64,
                    source["buttonLabels"][button.id.to_string()][state]
                );
            }
        }
    }
}

#[test]
fn original_headers_use_source_centering_and_missing_optional_export_has_playable_fallback() {
    let assets = Assets::load().unwrap();
    let menu = Manifest::load(&assets.root).unwrap();
    for (resource, text) in [
        ("map", "map"),
        ("help", "help"),
        ("level_complete", "zone complete"),
    ] {
        let label = menu.resources[resource]
            .texts
            .iter()
            .find(|label| label.text == text)
            .unwrap();
        assert!(
            label.centered,
            "{resource} must retain the SWF centered=true construct property"
        );
    }

    let fallback = Manifest::native_fallback();
    assert_eq!(
        fallback.screens["map"]
            .buttons
            .iter()
            .filter_map(|b| b.level())
            .count(),
        30
    );
    for action in ["resume", "retry", "map"] {
        assert!(
            fallback.screens["game_paused"]
                .buttons
                .iter()
                .any(|b| b.action == action)
        );
    }
}

#[test]
fn original_title_parallax_continues_through_both_wrap_boundaries() {
    let source = original();
    for sample in source["titleClock"].as_array().unwrap() {
        let age = sample["age"].as_u64().unwrap() as u32;
        for (actual, expected) in title_motion(age)
            .iter()
            .zip(sample["shifts"].as_array().unwrap())
        {
            assert!(
                (*actual as f64 - expected.as_f64().unwrap()).abs() < 0.0001,
                "title age {age}"
            );
        }
    }
}
