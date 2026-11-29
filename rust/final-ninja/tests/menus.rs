use final_ninja::menus::{
    Action, Manifest, Pointer, Screen, frame_index, help_page, primary_action, slash_translation,
};
use std::{fs, path::PathBuf};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn manifest() -> Manifest {
    Manifest::load(&repo().join("rust").join("assets").join("finalninja")).unwrap()
}

fn source(name: &str) -> String {
    fs::read_to_string(
        repo()
            .join("decomps")
            .join("finalninja")
            .join("game")
            .join("scripts")
            .join(name),
    )
    .unwrap()
}

#[test]
fn restored_screens_match_the_original_main_timeline_and_popup_labels() {
    let m = manifest();
    let main = source("finalninja_fla\\MainTimeline.as");
    assert!(main.contains("frameRate=\"25\""));
    assert!(main.contains("30,this.frame31,40,this.frame41,50,this.frame51"));
    assert!(main.contains("80,this.frame81,90,this.frame91"));
    for (name, id, frame) in [
        ("intro", 0, 21),
        ("title", 0, 31),
        ("credits", 0, 41),
        ("help", 0, 51),
        ("scores", 0, 61),
        ("select", 0, 81),
        ("ending", 0, 91),
        ("complete", 1896, 2),
        ("dead", 1896, 16),
        ("final", 1896, 30),
        ("paused", 1896, 46),
        ("game-help", 1896, 61),
    ] {
        let screen = &m.screens[name];
        assert_eq!(
            (screen.source_id, screen.source_frame),
            (id, frame),
            "{name}"
        );
        let resource = &m.resources[name];
        assert_eq!((resource.source_id, resource.source_frame), (id, frame));
    }
    let popup = source("finalninja_fla\\popup_clip_477.as");
    assert!(
        popup.contains(
            "1,this.frame2,15,this.frame16,29,this.frame30,45,this.frame46,60,this.frame61"
        )
    );
    assert!(popup.contains("Score.value == 0"));
}

#[test]
fn level_map_preserves_source_route_not_the_removed_native_grid() {
    let m = manifest();
    let positions = [
        (66., 280.),
        (66., 244.),
        (66., 208.),
        (112., 208.),
        (158., 208.),
        (158., 172.),
        (204., 172.),
        (250., 172.),
        (250., 208.),
        (250., 244.),
        (250., 280.),
        (296., 280.),
        (342., 280.),
        (342., 244.),
        (342., 208.),
        (388., 208.),
        (434., 208.),
        (434., 172.),
        (480., 172.),
        (480., 136.),
    ];
    for (index, (x, y)) in positions.into_iter().enumerate() {
        let button = m.levels.iter().find(|b| b.level == index + 1).unwrap();
        assert_eq!((button.x, button.y), (x, y));
        assert!((button.scale_x - 0.98851013).abs() < 0.000001);
        for state in ["up", "over"] {
            assert!(
                m.resources
                    .contains_key(&format!("level-{}-{state}", index + 1))
            );
        }
    }
    let chooser = source("com\\nitrome\\game\\LevelChooserButton.as");
    assert!(chooser.contains("this.level_num.text = \"??\""));
    assert!(chooser.contains("if(this.active)"));
    assert!(chooser.contains("up_col:int = 4485631"));
    assert!(chooser.contains("over_col:int = 16580718"));
}

#[test]
fn source_buttons_keep_their_own_states_and_screen_specific_actions() {
    let m = manifest();
    for layout in m.screens.values() {
        for button in &layout.buttons {
            let states: &[&str] = if matches!(button.id, 1919 | 1927) {
                &["_on_up", "_on_over", "_off_up", "_off_over"]
            } else {
                &["_up", "_over"]
            };
            for state in states {
                assert!(
                    m.resources
                        .contains_key(&format!("button-{}{state}", button.id))
                );
            }
        }
    }
    let buttons = &m.screens["title"].buttons;
    for (id, action, x) in [
        (1775, "select", 54.),
        (1780, "scores", 190.),
        (1785, "credits", 464.),
        (1790, "help", 331.),
    ] {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        assert_eq!((b.action.as_str(), b.x, b.y), (action, x, 370.));
    }
    for (name, actions) in [
        ("paused", &["resume", "quit"][..]),
        ("complete", &["select", "next"][..]),
        ("dead", &["retry", "submit", "quit"][..]),
        ("final", &["ending"][..]),
    ] {
        let actual: Vec<_> = m.screens[name]
            .buttons
            .iter()
            .map(|b| b.action.as_str())
            .collect();
        assert_eq!(actual, actions);
    }
    let button = source("com\\nitrome\\game\\SimpleButton.as");
    assert!(button.contains("MouseEvent.CLICK"));
    assert!(button.contains("gotoAndStop(\"_over\")"));
    assert!(!button.contains("_down"));
}

#[test]
fn popup_and_help_animations_use_original_25hz_tracks() {
    let m = manifest();
    assert_eq!(
        m.popup_in,
        [550., 421.1, 309.4, 214.85, 137.5, 77.35, 34.4, 8.6, 0.]
    );
    assert_eq!(
        m.popup_out,
        [
            0., -8.6, -34.4, -77.35, -137.5, -214.85, -309.4, -421.1, -550.
        ]
    );
    assert_eq!(m.popup_offset(100, false), 0.);
    assert_eq!(m.popup_offset(100, true), -550.);
    assert_eq!(m.resources["intro"].frames.len(), 73);
    assert!(
        source("finalninja_fla\\title_anim_548.as").contains("addFrameScript(72,this.frame73)")
    );
    assert_eq!(m.resources["ending"].frames.len(), 766);
    assert!(
        source("finalninja_fla\\endinganim_553.as").contains("addFrameScript(765,this.frame766)")
    );
    for (index, length) in [75, 56, 75, 75, 53, 95].into_iter().enumerate() {
        assert_eq!(
            m.resources[&format!("help-{}", index + 1)].frames.len(),
            length
        );
    }
    assert_eq!(help_page(6, true), 1);
    assert_eq!(help_page(1, false), 6);
    assert_eq!(frame_index(76, 75, true), 1);
    assert_eq!(frame_index(80, 73, false), 72);
    assert!(source("com\\nitrome\\game\\HelpArrowButtonRight.as").contains("currentFrame + 1"));
}

#[test]
fn pointer_clicks_fire_only_after_releasing_the_same_button() {
    let mut pointer = Pointer::default();
    assert_eq!(pointer.update(Some("play"), true, false), None);
    assert_eq!(pointer.update(Some("play"), false, false), None);
    assert_eq!(
        pointer.update(Some("play"), false, true).as_deref(),
        Some("play")
    );
    pointer.update(Some("retry"), true, false);
    assert_eq!(pointer.update(Some("quit"), false, true), None);
    pointer.update(None, true, false);
    assert_eq!(pointer.update(Some("play"), false, true), None);
    pointer.update(Some("play"), true, false);
    pointer.reset();
    assert_eq!(pointer.update(Some("play"), false, true), None);
}

#[test]
fn pause_help_and_game_over_are_overlays_not_new_gameplay_sessions() {
    for screen in [
        Screen::Paused,
        Screen::GameHelp,
        Screen::Dead,
        Screen::Complete,
        Screen::Final,
    ] {
        assert!(screen.over_game());
        assert!(screen.popup());
    }

    assert!(!Screen::Help.over_game());
    assert!(!Screen::Playing.popup());
    let pause = source("com\\nitrome\\game\\ContinueGameHelpButton.as");
    assert!(pause.contains("game.pauseGame()"));
    let quit = source("com\\nitrome\\game\\QuitGameButton.as");
    assert!(quit.contains("doTween(\"choose_level\")"));
}

#[test]
fn slash_transition_preserves_two_setup_frames_and_fifteen_slide_steps() {
    assert_eq!(slash_translation(0, 100.).to_array(), [0., 0.]);
    assert_eq!(slash_translation(1, 100.).to_array(), [0., 0.]);
    assert_eq!(slash_translation(16, 100.).to_array(), [-200., 400.]);
    assert_eq!(slash_translation(200, -100.).to_array(), [-200., -400.]);
    let source = source("com\\nitrome\\game\\Transition.as");
    assert!(source.contains("TWEEN_DELAY:int = 15"));
    assert!(source.contains("this.state = FADE"));
    assert!(source.contains("this.state = SLIDE"));
}

#[test]
fn ending_controls_are_interactive_and_fade_with_the_original_movie() {
    let m = manifest();
    assert_eq!(m.ending_panel.len(), 15);
    assert_eq!(m.ending_panel[0].alpha, 0.);
    assert_eq!(m.ending_panel[14].alpha, 1.);
    assert!(m.ending_panel.windows(2).all(|p| p[0].alpha <= p[1].alpha));
    let controls = &m.screens["ending-panel"].buttons;
    assert_eq!(
        (controls[0].id, controls[0].action.as_str()),
        (1794, "title")
    );
    assert_eq!(
        (controls[1].id, controls[1].action.as_str()),
        (1763, "submit")
    );
    assert!(
        source("finalninja_fla\\endtextstuff_561.as").contains("\"your score is \" + Score.value")
    );
    let copyright = m.screens["title"]
        .buttons
        .iter()
        .find(|b| b.id == 118)
        .unwrap();
    assert!((copyright.scale_x - 0.9923248).abs() < 0.000001);
    assert!((copyright.scale_y - 0.079055786).abs() < 0.000001);
}

#[test]
fn separate_sound_options_round_trip_without_losing_legacy_progress() {
    use final_ninja::progress::Progress;
    let mut progress: Progress = serde_json::from_str(r#"{"unlocked":8,"muted":true}"#).unwrap();
    assert!(progress.muted);
    assert!(progress.effects_muted);
    progress.record(8, 3200, 5);
    progress.effects_muted = true;
    let restored: Progress =
        serde_json::from_slice(&serde_json::to_vec(&progress).unwrap()).unwrap();
    assert!(restored.muted && restored.effects_muted);
    assert_eq!(restored.unlocked, 9);
    assert_eq!(restored.results[7].score, 3200);
}

#[test]
fn primary_shortcuts_preserve_retry_next_resume_and_final_level_flow() {
    for (screen, expected) in [
        (Screen::Paused, Action::Resume),
        (Screen::GameHelp, Action::Resume),
        (Screen::Dead, Action::Retry),
        (Screen::Complete, Action::Next),
        (Screen::Final, Action::Ending),
    ] {
        assert_eq!(primary_action(screen, 0, 7), None);
        assert_eq!(primary_action(screen, 8, 7), Some(expected));
    }
    assert_eq!(primary_action(Screen::Title, 0, 7), Some(Action::Select));
    assert_eq!(primary_action(Screen::Select, 0, 7), Some(Action::Play(7)));
    assert_eq!(primary_action(Screen::Ending, 764, 20), None);
    assert_eq!(primary_action(Screen::Ending, 765, 20), Some(Action::Title));
    assert!(source("com\\nitrome\\game\\PopUpHolder.as").contains("Key.isDown(Keyboard.SPACE)"));
}
