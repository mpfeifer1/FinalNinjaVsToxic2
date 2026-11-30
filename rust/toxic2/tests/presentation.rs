use serde_json::Value;
use std::sync::OnceLock;
use toxic2::{
    assets::Assets,
    game::{Game, Input, Status},
    presentation,
};

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load().unwrap())
}

fn reference() -> Value {
    serde_json::from_str::<Value>(include_str!("fixtures/gameplay-actionscript.json")).unwrap()["presentation"].clone()
}

fn close(a: f32, b: &Value) {
    assert!(
        (f64::from(a) - b.as_f64().unwrap()).abs() < 0.0001,
        "{a} != source {b}"
    );
}

#[test]
fn original_toxic_sprite_font_layout_matches_executed_component_draw() {
    let a = assets();
    let p = a.metadata.presentation.as_ref().unwrap();
    let r = reference();
    for (name, expected) in r["glyphMetrics"].as_object().unwrap() {
        let glyph = &p.glyphs[name];
        assert_eq!(u64::from(glyph.id), expected["id"].as_u64().unwrap());
        close(glyph.width, &expected["width"]);
        close(glyph.advance, &expected["advance"]);
        close(glyph.rect[4], &expected["origin"][0]);
        close(glyph.rect[5], &expected["origin"][1]);
    }
    for expected in r["fontLayouts"].as_array().unwrap() {
        let letters = presentation::toxic_layout(
            expected["text"].as_str().unwrap(),
            &p.glyphs,
            expected["tracking"].as_f64().unwrap() as f32,
            expected["centered"].as_bool().unwrap(),
            expected["line_spacing"].as_f64().unwrap() as f32,
        );
        assert_eq!(letters.len(), expected["letters"].as_array().unwrap().len());
        for (letter, original) in letters.iter().zip(expected["letters"].as_array().unwrap()) {
            assert_eq!(u64::from(letter.glyph.id), original["id"].as_u64().unwrap());
            close(letter.x, &original["x"]);
            close(letter.y, &original["y"]);
        }
    }
}

#[test]
fn original_fff_eight_pixel_information_text_and_typewriter_are_preserved() {
    let a = assets();
    let p = a.metadata.presentation.as_ref().unwrap();
    let r = reference();
    assert_eq!(
        u64::from(p.body_font_id),
        r["bodyFont"]["id"].as_u64().unwrap()
    );
    close(p.body_size, &r["bodyFont"]["size"]);
    close(p.body_line_height, &r["bodyFont"]["line_height"]);
    assert!(a.root.join(&p.body_font).is_file());
    for (actual, expected) in p
        .info_color
        .iter()
        .zip(r["bodyFont"]["color"].as_array().unwrap())
    {
        assert_eq!(u64::from(*actual), expected.as_u64().unwrap());
    }
    for (age, expected) in r["infoFrames"].as_array().unwrap().iter().enumerate() {
        assert_eq!(
            presentation::revealed_text(r["infoInput"].as_str().unwrap(), age as u32),
            expected.as_str().unwrap()
        );
    }
    for expected in r["textDecoding"].as_array().unwrap() {
        assert_eq!(
            presentation::decode_info_text(expected["input"].as_str().unwrap()),
            expected["output"].as_str().unwrap()
        );
    }
    for (actual, expected) in [
        (&p.info_motion, &r["info_motion"]),
        (&p.popup_motion, &r["popup_motion"]),
    ] {
        assert_eq!(actual.len(), expected.as_array().unwrap().len());
        for (actual, expected) in actual.iter().zip(expected.as_array().unwrap()) {
            close(actual[0], &expected[0]);
            close(actual[1], &expected[1]);
        }
    }
    for (name, count) in &p.panels {
        assert_eq!(u64::from(*count), r["panels"][name].as_u64().unwrap());
        for frame in 0..*count {
            assert!(
                a.root
                    .join(&p.images[&format!("{name}/{frame}")].file)
                    .is_file()
            );
        }
    }
}

#[test]
fn original_transport_blocks_controls_until_frame_35_for_normal_and_secret_exits() {
    let a = assets();
    let r = reference();
    for (name, count) in r["pad_frames"].as_object().unwrap() {
        assert_eq!(
            u64::from(a.frame_count(name, "collect")),
            count.as_u64().unwrap()
        );
    }
    for trace in r["transports"].as_array().unwrap() {
        let secret = trace["secret"].as_bool().unwrap();
        let mut g = Game::load(a, if secret { 2 } else { 1 }, false).unwrap();
        let exit = g
            .entities
            .iter()
            .find(|e| e.id == if secret { 272 } else { 223 })
            .unwrap()
            .clone();
        g.player.x = exit.x + 16.0;
        g.player.y = (0..32)
            .map(|distance| exit.y + 26.0 + f64::from(distance))
            .find(|&y| toxic2::controller::on_ground(&g.terrain, g.player.x, y))
            .expect("Exit pad surface");
        g.player.grounded = true;
        g.player.invulnerable = u32::MAX;
        g.step(Input::default(), a);
        let position = (g.player.x, g.player.y);
        for (i, expected) in trace["frames"].as_array().unwrap().iter().enumerate() {
            if i > 0 {
                g.step(
                    Input {
                        horizontal: 1,
                        jump: true,
                        bomb: true,
                        duck: true,
                    },
                    a,
                );
            }
            assert_eq!(
                g.completion_ready(),
                expected["ready"].as_bool().unwrap(),
                "Transport frame {}",
                i + 1
            );
            assert_eq!(g.completion.as_ref().unwrap().age as usize, i);
            assert_eq!(
                g.completion.as_ref().unwrap().frames as usize,
                trace["frames"].as_array().unwrap().len()
            );
            assert_eq!((g.player.x, g.player.y), position);
            assert!(g.bombs.is_empty());
            let image = a.sprite("player", "end_right", i as u32).unwrap();
            close(image[4], &r["transportOrigin"][0]);
            close(image[5], &r["transportOrigin"][1]);
            let actual_sounds: Vec<_> = g
                .sounds
                .iter()
                .map(|name| {
                    if *name == "complete" {
                        "levelend"
                    } else {
                        *name
                    }
                })
                .collect();
            let expected_sounds: Vec<_> = expected["sounds"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap())
                .collect();
            assert_eq!(actual_sounds, expected_sounds);
        }
        assert_eq!(
            g.status,
            if secret {
                Status::Secret
            } else {
                Status::Complete
            }
        );
        g.step(Input::default(), a);
        assert_eq!(g.completion.as_ref().unwrap().popup_age, 1);
    }
}
