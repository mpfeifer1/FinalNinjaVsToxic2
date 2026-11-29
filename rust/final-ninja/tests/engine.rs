use final_ninja::{
    geometry::{Point, Rect, Side},
    level::Level,
    physics::{Particle, Spring},
};
use serde_json::Value;
use std::{fs, path::PathBuf};

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-11 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}

#[test]
fn particle_trajectories_match_recovered_actionscript() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/actionscript.json")).unwrap();
    for case in reference["particles"].as_array().unwrap() {
        let input = &case["input"];
        let mut particle = Particle::new(number(input, "x"), number(input, "y"));
        particle.add_velocity(number(input, "vx"), number(input, "vy"));
        for frame in case["frames"].as_array().unwrap() {
            particle.verlet(
                number(input, "ax"),
                number(input, "ay"),
                number(input, "damping"),
            );
            close(particle.dot.position.x, number(frame, "x"));
            close(particle.dot.position.y, number(frame, "y"));
            close(particle.previous.x, number(frame, "px"));
            close(particle.previous.y, number(frame, "py"));
            close(particle.speed(), number(frame, "speed"));
        }
    }
}

#[test]
fn rectangle_collision_rules_match_recovered_actionscript() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/actionscript.json")).unwrap();
    for case in reference["rectangles"].as_array().unwrap() {
        let rect = &case["rect"];
        let rect = Rect::new(
            rect[0].as_f64().unwrap(),
            rect[1].as_f64().unwrap(),
            rect[2].as_f64().unwrap(),
            rect[3].as_f64().unwrap(),
        );
        let point = Point {
            x: case["point"][0].as_f64().unwrap(),
            y: case["point"][1].as_f64().unwrap(),
        };
        let side = match case["side"].as_u64().unwrap() {
            1 => Side::Up,
            2 => Side::Right,
            4 => Side::Down,
            8 => Side::Left,
            _ => panic!("Unexpected side"),
        };
        assert_eq!(rect.side_of(point), side);
        assert_eq!(rect.contains(point), case["contains"].as_bool().unwrap());
        assert_eq!(
            rect.intersects_circle(point, 3.0),
            case["circle"].as_bool().unwrap()
        );
    }
}

#[test]
fn pin_and_copy_preserve_original_particle_anchor_rules() {
    let mut particle = Particle::new(1.0, 2.0);
    particle.add_velocity(3.0, 4.0);
    particle.verlet(0.0, 1.3, 0.99);
    let mut copy = particle.copy();
    let copy_anchor = copy.dot.position;
    particle.pin();
    copy.pin();
    assert_eq!(particle.dot.position, Point { x: 1.0, y: 2.0 });
    assert_eq!(copy.dot.position, copy_anchor);
    assert_eq!(particle.speed(), 0.0);
    assert_eq!(copy.speed(), 0.0);
    particle.pin_to(12.0, -4.0);
    particle.add_velocity(2.0, 0.0);
    particle.reverse(2.0);
    close(particle.x_speed(), -2.0);
    particle.pin();
    assert_eq!(particle.dot.position, Point { x: 12.0, y: -4.0 });
}

#[test]
fn spring_constraints_move_endpoints_without_changing_the_midpoint() {
    let mut a = Point { x: 0.0, y: 0.0 };
    let mut b = Point { x: 10.0, y: 0.0 };
    let spring = Spring::new(&a, &b);
    b.x = 20.0;
    spring.update(&mut a, &mut b);
    assert_eq!(a.x, 5.0);
    assert_eq!(b.x, 15.0);
    Spring::constrain_from_a(&a, &mut b, 0.0, 4.0);
    assert_eq!(b.x, 9.0);
    Spring::constrain_from_b(&mut a, &b, 6.0, 8.0);
    assert_eq!(a.x, 3.0);
    a = b;
    Spring::constrain_from_a(&b, &mut a, 2.0, 4.0);
    assert_eq!(a, b);
    spring.update(&mut a, &mut b);
    assert_eq!(a, b);
}

#[test]
fn loads_all_twenty_original_maps() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("finalninja");
    for number in 1..=20 {
        let xml = fs::read_to_string(assets.join(format!("level{number:02}.xml"))).unwrap();
        let level = Level::from_xml(&xml).unwrap();
        assert!(level.width > 0 && level.height > 0);
        assert_eq!(level.layers.len(), 5);
        for layer in &level.layers {
            assert_eq!(layer.len(), level.width * level.height);
            assert!(
                layer.iter().all(Option::is_some),
                "Missing tile in level {number}"
            );
        }
        assert!(level.player_start().x.is_finite() && level.player_start().y.is_finite());
    }
}

#[test]
fn level_decoder_preserves_parse_int_suffixes_and_grid_size() {
    let level = Level::from_xml(
        r#"<root><level width="2" height="1" start_x="1" start_y="0"/>
        <tiles values="3,126undefined,999"/><tiles values="7"/>
        <sign text="A &amp; B" n="3" layer="1" width="2" height="4"/>
        <msg text="Ready &amp; waiting"/></root>"#,
    )
    .unwrap();
    assert_eq!(level.layers[0], vec![Some(3), Some(126)]);
    assert_eq!(level.layers[1], vec![Some(7), None]);
    assert_eq!(level.signs[0].text, "A & B");
    assert_eq!(level.message, "Ready & waiting");
    assert_eq!(level.player_start(), Point { x: 96.0, y: 43.0 });
    assert!(Level::from_xml("<root/>").is_err());
}
