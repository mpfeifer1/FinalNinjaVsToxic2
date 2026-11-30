use final_ninja::{
    game::{Game, Input, Shot, ShotKind, Sound, Status, point},
    level::{Level, Sign},
    menus::Manifest,
    presentation::{Bonuses, Parallax, Traffic, WallSlide, visible_cells},
};
use serde_json::Value;
use std::{fs, path::PathBuf};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn source(name: &str) -> String {
    fs::read_to_string(repo().join("decomps\\finalninja\\game\\scripts").join(name)).unwrap()
}

fn arena() -> Level {
    let (width, height) = (16, 12);
    let mut layers = vec![vec![Some(0); width * height]; 5];
    for column in 0..width {
        layers[2][10 * width + column] = Some(2);
    }
    Level {
        width,
        height,
        start_x: 2,
        start_y: 9,
        layers,
        signs: Vec::new(),
        message: String::new(),
    }
}

fn finish(game: &mut Game) {
    game.pickups.push(final_ninja::game::Pickup {
        id: 390,
        pos: point(game.player.pos.x - 31.0, game.player.pos.y - 32.0),
        active: true,
    });
    game.step(Input::default());
    assert_eq!(game.status, Status::Complete);
}

#[test]
fn parallax_uses_original_virtual_camera_gate_speeds_and_wraps() {
    let player = source("com\\nitrome\\engine_specific\\Player.as");
    for formula in [
        "this.virtual_canvas_x += this.g.canvas.x - this.last_canvas_x",
        "this.virtual_canvas_x * 0.05 >> 0",
        "this.virtual_canvas_x * 0.1 >> 0",
        "this.g.back.buildings_1.x += 550",
        "this.g.back.buildings_2.x -= 550",
    ] {
        assert!(player.contains(formula));
    }
    let mut back = Parallax::new(1000.0);
    assert_eq!(back.offsets(), [-50.0, -100.0]);
    back.step(1200.0, false);
    assert_eq!(back.offsets(), [-50.0, -100.0]);
    back.step(1300.0, true);
    assert_eq!(back.offsets(), [-55.0, -110.0]);
    back.step(7000.0, true);
    assert_eq!(back.offsets(), [-340.0, -130.0]);
    let mut right = Parallax::new(0.0);
    right.step(-20.0, true);
    assert_eq!(right.offsets(), [-549.0, -548.0]);
    let source = source("com\\nitrome\\engine_specific\\Back.as");
    assert!(source.contains("this.cars[this.i].x < -10"));
    assert!(source.contains("this.cars[this.i].x > 560"));
    let mut traffic = Traffic::new(25);
    for car in traffic.cars {
        assert!(matches!(car.speed.abs(), 2.0 | 3.0));
        assert!((0.0..550.0).contains(&car.position.x));
        assert!((150.0..350.0).contains(&car.position.y));
    }
    traffic.cars[0].position.x = -9.0;
    traffic.cars[0].speed = 2.0;
    traffic.cars[1].position.x = 559.0;
    traffic.cars[1].speed = -3.0;
    traffic.step();
    assert_eq!(traffic.cars[0].position.x, 555.0);
    assert_eq!(traffic.cars[1].position.x, -5.0);
}

#[test]
fn death_uses_original_lethal_delay_sound_and_nonlooping_explosion() {
    let player = source("com\\nitrome\\engine_specific\\Player.as");
    assert!(player.contains("OUCH_DEATH_DELAY:int = 20"));
    assert!(player.contains("playSound(\"aiiee\")"));
    assert!(player.contains("playSound(\"electric\")"));
    assert!(player.contains("new BangBigMC()"));
    let mut game = Game::new(arena()).unwrap();
    game.player.health = 1;
    game.hurt();
    assert_eq!(game.events, [Sound::Hurt]);
    for _ in 0..19 {
        game.step(Input::default());
        assert_eq!(game.status, Status::Playing);
        assert!(!game.events.contains(&Sound::Die));
    }
    game.step(Input::default());
    assert_eq!(game.status, Status::Dead);
    assert_eq!(game.events, [Sound::Die]);
    let position = game.player.pos;
    let effect = game
        .effects
        .iter()
        .find(|effect| effect.sprite == "BangBigMC")
        .unwrap();
    let art: Value = serde_json::from_slice(
        &fs::read(repo().join("rust\\assets\\finalninja\\art.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        effect.duration as usize,
        art["sprites"]["BangBigMC"]["frames"]
            .as_array()
            .unwrap()
            .len()
    );
    assert_eq!(effect.pos.x, (position.x + 0.1).trunc());
    assert_eq!(effect.pos.y, (position.y + 0.1).trunc());
    let duration = effect.duration;
    for _ in 0..duration {
        game.step(Input {
            horizontal: 1,
            ..Default::default()
        });
        assert!(game.events.is_empty());
        assert_eq!(game.player.pos, position);
    }
    assert!(
        game.effects
            .iter()
            .all(|effect| effect.sprite != "BangBigMC")
    );
    let mut falling = Game::new(arena()).unwrap();
    falling.player.pos = point(100.0, falling.level.height as f64 * 64.0);
    falling.player.previous = falling.player.pos;
    falling.step(Input::default());
    assert_eq!(falling.status, Status::Dead);
    assert_eq!(falling.events, [Sound::Die]);
}

#[test]
fn completion_awards_original_predicates_once_and_chains_real_score_counters() {
    let game_source = source("Game.as");
    assert!(game_source.contains("this.addScore(10000)"));
    assert!(game_source.contains("NitromeGame.bonus.cash_count.value == 0"));
    let ticker = source("finalninja_fla\\score_counter_clip_479.as");
    assert!(ticker.contains("19,this.frame20"));
    assert!(ticker.contains("\"ticker_buddha\",NitromeGame.bonus.buddha.value ? 10000 : 0,2000"));
    let mut perfect = Game::new(arena()).unwrap();
    perfect.score = 50;
    finish(&mut perfect);
    assert_eq!(
        perfect.bonuses,
        Bonuses {
            stealth: 1000,
            dodger: 1000,
            buddha: 10000,
            cream: 1000
        }
    );
    assert_eq!(perfect.score, 13050);
    assert!(perfect.events.contains(&Sound::Complete));
    perfect.step(Input::default());
    assert_eq!(perfect.score, 13050);
    let bonuses = perfect.bonuses;
    assert_eq!(bonuses.counters(19, perfect.score, 15000), [0; 6]);
    assert_eq!(
        bonuses.counters(24, perfect.score, 15000),
        [1000, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        bonuses.counters(39, perfect.score, 15000),
        [1000, 1000, 10000, 1000, 0, 0]
    );
    assert_eq!(
        bonuses.counters(1000, perfect.score, 15000),
        [1000, 1000, 10000, 1000, 13050, 15000]
    );
    // A zero-value ScoreTicker still receives one ENTER_FRAME before starting its successor.
    assert_eq!(Bonuses::default().counters(23, 100, 100), [0; 6]);
    assert_eq!(
        Bonuses::default().counters(24, 100, 100),
        [0, 0, 0, 0, 100, 0]
    );

    let mut damaged = Game::new(arena()).unwrap();
    damaged.hurt();
    damaged.player.health = 3;
    damaged.trigger_alert();
    damaged.alert_ticks = 0;
    damaged.total_coins = 1;
    finish(&mut damaged);
    assert_eq!(
        damaged.bonuses,
        Bonuses {
            buddha: 10000,
            ..Default::default()
        }
    );
    assert_eq!(damaged.score, 10000);
}

#[test]
fn killing_regular_enemies_but_not_the_required_boss_removes_buddha() {
    assert!(
        source("com\\nitrome\\engine_specific\\GunMan.as")
            .contains("NitromeGame.bonus.buddha.value = 0")
    );
    assert!(
        !source("com\\nitrome\\engine_specific\\Boss.as")
            .contains("NitromeGame.bonus.buddha.value = 0")
    );
    for (id, pacifist) in [(377, false), (381, true)] {
        let mut level = arena();
        level.layers[3][9 * level.width + 6] = Some(id);
        let mut game = Game::new(level).unwrap();
        game.actors[0].health = 1;
        let center = game.actors[0].center();
        game.shots.push(Shot {
            pos: point(center.x - 50.0, center.y),
            velocity: point(100.0, 0.0),
            kind: ShotKind::Star,
            life: 5,
        });
        game.step(Input::default());
        assert!(!game.actors[0].alive());
        assert_eq!(game.pacifist, pacifist);
        finish(&mut game);
        assert_eq!(game.bonuses.buddha, if pacifist { 10000 } else { 0 });
    }
}

#[test]
fn wall_slide_effect_fades_at_the_last_wall_position_and_only_when_falling() {
    let source = source("com\\nitrome\\engine_specific\\Player.as");
    assert!(source.contains("this.wall_slide_left.alpha += 0.1"));
    assert!(source.contains("this.wall_slide_right.alpha -= 0.1"));
    let mut slide = WallSlide::default();
    for _ in 0..10 {
        slide.step(-1, point(100.0, 200.0));
    }
    assert!((slide.alpha[0] - 1.0).abs() < 1e-10);
    slide.step(0, point(400.0, 500.0));
    assert_eq!(slide.position, point(100.0, 200.0));
    assert!((slide.alpha[0] - 0.9).abs() < 1e-10);
    slide.step(1, point(110.0, 210.0));
    assert_eq!(slide.alpha, [0.0, 0.2]);
    let mut level = arena();
    for row in 0..10 {
        level.layers[2][row * level.width + 5] = Some(2);
    }
    let mut game = Game::new(level).unwrap();
    game.player.pos = point(308.0, 200.0);
    game.player.previous = point(308.0, 194.0);
    game.step(Input {
        horizontal: 1,
        ..Default::default()
    });
    assert!(game.player.wall_sliding);
    assert!(game.player.wall_slide.alpha[1] > 0.0);
    game.step(Input {
        jump: true,
        ..Default::default()
    });
    assert!(!game.player.wall_sliding);
}

#[test]
fn original_decoration_maps_glass_hud_and_overhanging_tiles_are_preserved() {
    let assets = repo().join("rust\\assets\\finalninja");
    let art: Value = serde_json::from_slice(&fs::read(assets.join("art.json")).unwrap()).unwrap();
    let tile_maker = source("com\\nitrome\\engine_specific\\TileMaker.as");
    let array = tile_maker
        .split_once("this.class_names = new Array(")
        .unwrap()
        .1
        .split_once(");")
        .unwrap()
        .0;
    let names: Vec<_> = array.split('"').skip(1).step_by(2).collect();
    assert_eq!(
        art["tiles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|name| name.as_str().unwrap())
            .collect::<Vec<_>>(),
        names
    );
    let binary = repo().join("decomps\\finalninja\\game\\binaryData");
    let files: Vec<_> = fs::read_dir(binary)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let mut glass_count = 0;
    for number in 1..=20 {
        let bytes = fs::read(assets.join(format!("level{number:02}.xml"))).unwrap();
        let suffix = format!(".Levels_Level{number}.bin");
        let original = files
            .iter()
            .find(|file| file.to_string_lossy().ends_with(&suffix))
            .unwrap();
        assert_eq!(bytes, fs::read(original).unwrap());
        let level = Level::from_xml(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert_eq!(level.layers.len(), 5);
        for tiles in &level.layers {
            for id in tiles
                .iter()
                .flatten()
                .filter(|id| (126..=319).contains(*id))
            {
                let name = &names[*id as usize];
                if name.is_empty() {
                    continue;
                }
                let frame = art["sprites"][name]["frames"][0].as_str().unwrap();
                assert!(assets.join(frame).is_file(), "{number}: {name}");
                glass_count += usize::from((192..=208).contains(id));
            }
        }
    }
    assert!(glass_count > 100);
    let (columns, rows) = visible_cells(point(193.0, 129.0), 30, 30);
    assert!(
        columns.contains(&2),
        "SignMC90 extends 128 pixels from its preceding cell"
    );
    assert!(
        rows.contains(&1),
        "SignMC85 extends 128 pixels from its preceding cell"
    );
    let manifest = Manifest::load(&assets).unwrap();
    assert_eq!(manifest.resources["hud-health-3"].source_id, 2103);
    assert_eq!(manifest.resources["hud-health-0"].source_frame, 4);
    assert_eq!(manifest.resources["hud-buildings-1"].y, 88.0);
    assert_eq!(manifest.resources["hud-buildings-2"].y, 104.0);
    assert_eq!(manifest.resources["hud-boss-intro-1"].frames.len(), 101);
    assert_eq!(manifest.resources["hud-boss-intro-2"].frames.len(), 101);
    for name in ["hud-boss-intro-1", "hud-boss-intro-2"] {
        let resource = &manifest.resources[name];
        let image = macroquad::prelude::Image::from_file_with_format(
            &fs::read(assets.join(&resource.frames[39])).unwrap(),
            Some(macroquad::prelude::ImageFormat::Png),
        )
        .unwrap();
        let mut bounds = (usize::MAX, 0);
        for (index, pixel) in image.bytes.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 128 {
                let x = index % image.width as usize;
                bounds = (bounds.0.min(x), bounds.1.max(x));
            }
        }
        let center = resource.x + (bounds.0 + bounds.1) as f32 * 0.5;
        assert!(
            (center - 275.0).abs() <= 1.0,
            "Original boss intro must be centered despite PNG blur padding: {center}"
        );
    }
    assert_eq!(
        manifest.hud_help_in,
        [-13.0, -51.9, -82.1, -103.7, -116.7, -121.0]
    );
}

#[test]
fn tutorial_panel_uses_original_info_collision_instead_of_a_proximity_radius() {
    let info = source("com\\nitrome\\engine_specific\\Info.as");
    assert!(info.contains("new Rect(x + 12,y + 11,39,44)"));
    let mut level = arena();
    level.layers[3][9 * level.width + 4] = Some(1);
    level.signs.push(Sign {
        text: "hold jump".into(),
        number: (9 * level.width + 4) as i32,
        layer: 3,
        width: 0,
        height: 0,
    });
    let mut game = Game::new(level).unwrap();
    game.player.pos = point(200.0, 610.0);
    game.player.previous = game.player.pos;
    game.step(Input::default());
    assert!(!game.tutorial.visible);
    game.player.pos = point(285.0, 610.0);
    game.player.previous = game.player.pos;
    game.step(Input::default());
    assert!(game.tutorial.visible);
    assert_eq!(game.tutorial.tick, 0);
    assert_eq!(game.tutorial.text, "hold jump");
    game.player.pos = point(400.0, 610.0);
    game.player.previous = game.player.pos;
    game.step(Input::default());
    assert!(!game.tutorial.visible);
    assert_eq!(game.tutorial.tick, 0);
}
