use open_prompter_rune::script;
use open_prompter_rune::state::{State, ViewMode, FONT_MAX, FONT_MIN};
use rune::{ScrollPos, ScrollSource, Tx};

#[test]
fn title_marks_dirty_document() {
    let mut s = State::new();
    assert_eq!(s.title(), "untitled.txt");
    s.script_edited();
    assert_eq!(s.title(), "untitled.txt •");
}

#[test]
fn save_and_open_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("script.txt");
    let mut s = State::new();
    s.doc.text = "hello prompter".to_string();
    s.script_edited();
    s.save_to(&path).unwrap();
    assert!(!s.dirty);

    let mut opened = State::new();
    opened.open(&path).unwrap();
    assert_eq!(opened.doc.text, "hello prompter");
    assert_eq!(opened.path.as_deref(), Some(path.as_path()));
}

#[test]
fn clamps_presentation_controls() {
    let mut s = State::new();
    s.set_font_size(1.0);
    assert_eq!(s.font_size, FONT_MIN);
    s.set_font_size(500.0);
    assert_eq!(s.font_size, FONT_MAX);
    s.set_speed(0.0);
    assert_eq!(s.speed, 20.0);
}

#[test]
fn mirror_cycles_through_modes() {
    let mut s = State::new();
    assert_eq!(s.mirror_label(), "Mirror off");
    s.cycle_mirror();
    assert_eq!(s.mirror_label(), "Mirror H");
    s.cycle_mirror();
    assert_eq!(s.mirror_label(), "Mirror V");
    s.cycle_mirror();
    assert_eq!(s.mirror_label(), "Mirror HV");
    s.cycle_mirror();
    assert_eq!(s.mirror_label(), "Mirror off");
}

#[test]
fn playback_advances_and_stops_at_measured_end() {
    let mut s = State::new();
    s.doc = rune::TextEdit::new(script::SEED);
    s.playing = true;
    s.speed = 100.0;
    s.max_scroll_y = 10.0;
    let mut tx = Tx::default();
    assert!(!s.poll(0.0, &mut tx));
    assert!(!s.poll(0.05, &mut tx));
    assert_eq!(s.scroll_y, 5.0);
    assert!(s.poll(0.10, &mut tx));
    assert_eq!(s.scroll_y, 10.0);
    assert!(!s.playing);
}

#[test]
fn reset_returns_to_start() {
    let mut s = State::new();
    s.playing = true;
    s.scroll_y = 44.0;
    let mut tx = Tx::default();
    s.reset(&mut tx);
    assert_eq!(s.scroll_y, 0.0);
    assert!(!s.playing);
}

#[test]
fn programmatic_scroll_lag_does_not_rewind_playback_target() {
    let mut s = State::new();
    s.playing = true;
    s.scroll_y = 50.0;
    let mut pos = ScrollPos::default();
    pos.viewport = [800.0, 600.0];
    pos.max = [0.0, 100.0];
    pos.offset = [0.0, 48.0];
    pos.source = ScrollSource::Programmatic;
    let mut tx = Tx::default();
    s.stage_scrolled(pos, &mut tx);
    assert_eq!(s.scroll_y, 50.0);

    pos.source = ScrollSource::Direct;
    pos.offset = [0.0, 30.0];
    s.stage_scrolled(pos, &mut tx);
    assert_eq!(s.scroll_y, 30.0);
}

#[test]
fn floating_pill_mode_switches_without_window_handles() {
    let mut s = State::new();
    assert_eq!(s.view_mode, ViewMode::Studio);
    s.set_view_mode(ViewMode::FloatingPill);
    assert_eq!(s.view_mode, ViewMode::FloatingPill);
    assert_eq!(s.view_mode_label(), "Floating pill");
    s.toggle_floating_pill();
    assert_eq!(s.view_mode, ViewMode::Studio);
}

#[test]
fn inactive_studio_poll_does_not_reset_floating_playback_clock() {
    let mut s = State::new();
    s.set_view_mode(ViewMode::FloatingPill);
    s.playing = true;
    s.speed = 100.0;
    s.max_scroll_y = 100.0;
    s.pill_max_scroll_y = 50.0;
    let mut tx = Tx::default();

    assert!(!s.poll_floating(1.0, &mut tx));
    assert!(!s.poll(1.0, &mut tx));
    assert!(!s.poll_floating(1.05, &mut tx));
    assert_eq!(s.scroll_y, 5.0);
    assert_eq!(s.pill_target_scroll_y(), 2.5);
}

#[test]
fn floating_pill_playback_is_authoritative_and_scales_target() {
    let mut s = State::new();
    s.set_view_mode(ViewMode::FloatingPill);
    s.playing = true;
    s.speed = 100.0;
    s.max_scroll_y = 10.0;
    s.pill_max_scroll_y = 20.0;
    let mut tx = Tx::default();

    assert!(!s.poll(0.0, &mut tx));
    assert_eq!(s.scroll_y, 0.0);
    assert!(!s.poll_floating(0.0, &mut tx));
    assert!(!s.poll_floating(0.05, &mut tx));
    assert_eq!(s.scroll_y, 5.0);
    assert_eq!(s.pill_target_scroll_y(), 10.0);
}
