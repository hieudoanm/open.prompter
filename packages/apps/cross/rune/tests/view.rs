use open_prompter_rune::input;
use open_prompter_rune::state::{Notice, State, ThemeMode, ViewMode};
use open_prompter_rune::{theme, view};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};

fn studio_view(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn settle(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

fn click_role(rt: &mut Runtime<State>, role: &str, name: &str) {
    let element = rt
        .find_by_role(role, name)
        .unwrap_or_else(|err| panic!("missing {role} named {name}: {err}"));
    let x = element.rect[0] + element.rect[2] * 0.5;
    let y = element.rect[1] + element.rect[3] * 0.5;
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn text_key(text: &str) -> KeyEvent {
    KeyEvent {
        key: Key::Text(text.to_string()),
        mods: Mods::NONE,
    }
}

#[test]
fn studio_tree_builds_across_state_variants() {
    for dark in [true, false] {
        let kit = theme::linear_kit(dark);
        let mut s = State::new();
        let _ = view::view(&s, &kit);

        s.dirty = true;
        s.playing = true;
        s.editor_open = false;
        s.mirror_h = true;
        s.mirror_v = true;
        s.notice = Some(Notice {
            text: "saved".to_string(),
            is_error: false,
        });
        let _ = view::view(&s, &kit);

        s.editor_open = true;
        s.playing = false;
        s.mirror_h = false;
        s.mirror_v = true;
        s.doc.text.clear();
        s.notice = Some(Notice {
            text: "error".to_string(),
            is_error: true,
        });
        let _ = view::view(&s, &kit);

        s.mirror_h = true;
        s.mirror_v = false;
        s.notice = None;
        let _ = view::view(&s, &kit);
    }
}

#[test]
fn theme_constants_and_shared_window_spec_are_constructible() {
    let spec = view::floating_pill_window();
    let _ = spec;
    assert_eq!(view::FLOATING_PILL_WINDOW_KEY, "floating-pill");
    assert_eq!(view::FLOATING_PILL_SIZE, (760.0, 72.0));
}

#[test]
fn studio_runtime_layouts_scrolls_and_drives_controls() {
    let mut rt = Runtime::new(
        State::new(),
        studio_view,
        (1180.0, 760.0),
        Env::new(true, 1.0),
    );
    rt.on_key = Some(input::on_key);
    settle(&mut rt);

    assert!(rt.find("prompt-text").is_some());
    assert!(rt.find("focus-line").is_some());
    assert!(rt.state.stage_w > 0.0);
    assert!(rt.state.stage_h > 0.0);
    assert!(rt.state.max_scroll_y > 0.0);
    assert!(rt.state.editor_h > 0.0);

    rt.click("editor-toggle");
    assert!(!rt.state.editor_open);
    rt.click("editor-toggle");
    assert!(rt.state.editor_open);

    assert_eq!(rt.state.theme, ThemeMode::from_env());
    rt.click("theme-toggle");
    assert_eq!(rt.state.theme, ThemeMode::System.cycle());

    rt.click("play-toggle");
    assert!(rt.state.playing);
    rt.click("play-toggle");
    assert!(!rt.state.playing);

    rt.click("mirror-toggle");
    assert!(rt.state.mirror_h);
    assert!(!rt.state.mirror_v);

    click_role(&mut rt, "button", "Reset");
    assert_eq!(rt.state.scroll_y, 0.0);

    click_role(&mut rt, "button", "New");
    assert_eq!(rt.state.doc.text, "");

    rt.click("floating-pill-mode");
    assert_eq!(rt.state.view_mode, ViewMode::FloatingPill);
}

#[test]
fn studio_keyboard_shortcuts_work_in_runtime() {
    let mut rt = Runtime::new(
        State::new(),
        studio_view,
        (1180.0, 760.0),
        Env::new(false, 1.0),
    );
    rt.on_key = Some(input::on_key);
    settle(&mut rt);

    rt.key(KeyEvent {
        key: Key::Command('p'),
        mods: Mods::CMD,
    });
    rt.frame(1.0 / 60.0);
    assert!(rt.state.playing);

    rt.key(text_key(" "));
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.playing);
}

#[test]
fn slider_controls_update_presentation_values() {
    let mut rt = Runtime::new(
        State::new(),
        studio_view,
        (1180.0, 760.0),
        Env::new(true, 1.0),
    );
    settle(&mut rt);

    let speed_before = rt.state.speed;
    rt.click("speed");
    assert_ne!(rt.state.speed, speed_before);

    let font_before = rt.state.font_size;
    rt.click("font-size");
    assert_ne!(rt.state.font_size, font_before);

    let margin_before = rt.state.margin;
    rt.click("margin");
    assert_ne!(rt.state.margin, margin_before);
}

#[test]
fn editor_input_marks_document_dirty() {
    let mut rt = Runtime::new(
        State::new(),
        studio_view,
        (1180.0, 760.0),
        Env::new(true, 1.0),
    );
    settle(&mut rt);

    click_role(&mut rt, "textbox", "Script source");
    rt.paste("x");
    rt.frame(1.0 / 60.0);
    assert!(rt.state.dirty);
    assert!(rt.state.doc.text.contains('x'));
}

#[test]
fn floating_pill_runtime_builds_and_drives_controls() {
    let mut rt = Runtime::new(
        State::new(),
        view::floating_pill_view,
        view::FLOATING_PILL_SIZE,
        Env::new(true, 2.0),
    );
    settle(&mut rt);

    assert!(rt.find("floating-pill").is_some());
    assert!(rt.find("pill-drag-handle").is_some());
    assert!(rt.find("pill-prompt-text").is_some());
    assert!(rt.state.pill_max_scroll_y > 0.0);

    rt.click("pill-play-toggle");
    assert!(rt.state.playing);
    rt.click("pill-play-toggle");
    assert!(!rt.state.playing);

    let speed = rt.state.speed;
    rt.click("pill-speed-down");
    assert_eq!(rt.state.speed, speed - 8.0);
    rt.click("pill-speed-up");
    assert_eq!(rt.state.speed, speed);

    rt.click("pill-reset");
    assert_eq!(rt.state.scroll_y, 0.0);

    rt.click("studio-mode");
    assert_eq!(rt.state.view_mode, ViewMode::Studio);
}

#[test]
fn floating_pill_tree_builds_in_light_mode_and_variants() {
    for dark in [true, false] {
        let mut s = State::new();
        s.theme = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        s.playing = true;
        s.mirror_h = true;
        s.mirror_v = true;
        let mut rt = Runtime::new(
            s,
            view::floating_pill_view,
            view::FLOATING_PILL_SIZE,
            Env::new(dark, 1.0),
        );
        settle(&mut rt);
        assert!(rt.find("pill-status").is_some());
    }

    let mut empty = State::new();
    empty.doc.text.clear();
    let mut rt = Runtime::new(
        empty,
        view::floating_pill_view,
        view::FLOATING_PILL_SIZE,
        Env::new(false, 1.0),
    );
    settle(&mut rt);
    assert!(rt.find("pill-prompt-text").is_some());
}
