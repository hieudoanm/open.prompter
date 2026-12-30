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

use open_prompter_rune::state::{
    floating_close_request, floating_poll, floating_visibility, main_visibility, ThemeMode,
    MARGIN_MAX, MARGIN_MIN,
};
use rune::CloseResponse;

#[test]
fn state_default_and_view_mode_labels() {
    let s = State::default();
    assert_eq!(ViewMode::Studio.label(), "Studio");
    assert_eq!(ViewMode::FloatingPill.label(), "Floating pill");
    assert_eq!(s.stats(), script::stats(script::SEED));
}

#[test]
fn theme_mode_cycles_and_resolves() {
    assert_eq!(ThemeMode::System.cycle(), ThemeMode::Light);
    assert_eq!(ThemeMode::Light.cycle(), ThemeMode::Dark);
    assert_eq!(ThemeMode::Dark.cycle(), ThemeMode::System);
    assert_eq!(ThemeMode::System.label(), "Auto");
    assert_eq!(ThemeMode::Light.label(), "Light");
    assert_eq!(ThemeMode::Dark.label(), "Dark");
    assert!(ThemeMode::System.effective(true));
    assert!(!ThemeMode::System.effective(false));
    assert!(!ThemeMode::Light.effective(true));
    assert!(ThemeMode::Dark.effective(false));
}

#[test]
fn open_error_is_returned_without_replacing_document() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.txt");
    let original = State::new().doc.text.clone();
    let mut s = State::new();
    assert!(s.open(&missing).is_err());
    assert_eq!(s.doc.text, original);
    assert_eq!(s.path, None);
}

#[test]
fn save_prompting_uses_existing_path_and_reports_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("script.txt");
    let mut s = State::new();
    s.doc.text = "saved text".to_string();
    s.path = Some(path.clone());
    s.save_prompting();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "saved text");
    assert!(!s.dirty);
    assert!(s.notice.as_ref().is_some_and(|n| !n.is_error));

    s.path = Some(dir.path().join("missing-parent/script.txt"));
    s.save_prompting();
    assert!(s.notice.as_ref().is_some_and(|n| n.is_error));
}

#[test]
fn new_script_resets_document_and_playback() {
    let mut s = State::new();
    s.playing = true;
    s.scroll_y = 20.0;
    s.script_edited();
    s.new_script();
    assert_eq!(s.doc.text, "");
    assert_eq!(s.path, None);
    assert!(!s.dirty);
    assert!(!s.playing);
    assert_eq!(s.scroll_y, 0.0);
    assert_eq!(
        s.notice.as_ref().map(|n| n.text.as_str()),
        Some("New script")
    );
}

#[test]
fn editor_toggle_and_size_setters_ignore_invalid_values() {
    let mut s = State::new();
    let editor_open = s.editor_open;
    s.toggle_editor();
    assert_eq!(s.editor_open, !editor_open);

    s.set_stage_size(-1.0, f32::NAN);
    assert_eq!(s.stage_w, 0.0);
    assert_eq!(s.stage_h, 0.0);
    s.set_stage_size(800.0, 600.0);
    assert_eq!((s.stage_w, s.stage_h), (800.0, 600.0));

    let old_h = s.editor_h;
    s.set_editor_height(f32::INFINITY);
    assert_eq!(s.editor_h, old_h);
    s.set_editor_height(old_h + 10.0);
    assert_eq!(s.editor_h, old_h + 10.0);
}

#[test]
fn toggle_playing_rewinds_when_started_from_end() {
    let mut s = State::new();
    s.max_scroll_y = 100.0;
    s.scroll_y = 100.0;
    let mut tx = Tx::default();
    s.toggle_playing(&mut tx);
    assert!(s.playing);
    assert_eq!(s.scroll_y, 0.0);
    s.toggle_playing(&mut tx);
    assert!(!s.playing);
}

#[test]
fn jump_and_margin_are_clamped() {
    let mut s = State::new();
    s.max_scroll_y = 100.0;
    let mut tx = Tx::default();
    s.jump_by(150.0, &mut tx);
    assert_eq!(s.scroll_y, 100.0);
    s.jump_by(-200.0, &mut tx);
    assert_eq!(s.scroll_y, 0.0);
    s.jump_by(20.0, &mut tx);
    assert_eq!(s.scroll_y, 20.0);

    s.set_margin(1.0);
    assert_eq!(s.margin, MARGIN_MIN);
    s.set_margin(500.0);
    assert_eq!(s.margin, MARGIN_MAX);
}

#[test]
fn progress_handles_unmeasured_and_partial_positions() {
    let mut s = State::new();
    assert_eq!(s.progress(), 0.0);
    s.max_scroll_y = 200.0;
    s.scroll_y = 50.0;
    assert_eq!(s.progress(), 0.25);
    s.scroll_y = 500.0;
    assert_eq!(s.progress(), 1.0);
}

#[test]
fn studio_poll_ignores_other_modes_and_pause_stays_idle() {
    let mut s = State::new();
    let mut tx = Tx::default();
    s.set_view_mode(ViewMode::FloatingPill);
    assert!(!s.poll(1.0, &mut tx));

    s.set_view_mode(ViewMode::Studio);
    assert!(!s.poll(1.0, &mut tx));
    assert!(!s.poll(1.1, &mut tx));
    assert_eq!(s.scroll_y, 0.0);
}

#[test]
fn floating_poll_catches_up_paused_position() {
    let mut s = State::new();
    s.set_view_mode(ViewMode::FloatingPill);
    s.max_scroll_y = 100.0;
    s.pill_max_scroll_y = 30.0;
    s.scroll_y = 50.0;
    let mut tx = Tx::default();
    assert!(!s.poll_floating(2.0, &mut tx));
    assert_eq!(s.pill_target_scroll_y(), 15.0);
}

#[test]
fn floating_poll_ignores_studio_mode() {
    let mut s = State::new();
    let mut tx = Tx::default();
    assert!(!s.poll_floating(0.0, &mut tx));
}

#[test]
fn stage_scroll_updates_measurements_and_stops_at_end() {
    let mut s = State::new();
    s.playing = true;
    let mut pos = ScrollPos::default();
    pos.viewport = [1024.0, 768.0];
    pos.max = [0.0, 200.0];
    pos.offset = [0.0, 200.0];
    pos.source = ScrollSource::Direct;
    let mut tx = Tx::default();
    s.stage_scrolled(pos, &mut tx);
    assert_eq!((s.stage_w, s.stage_h), (1024.0, 768.0));
    assert_eq!(s.max_scroll_y, 200.0);
    assert_eq!(s.scroll_y, 200.0);
    assert!(!s.playing);
}

#[test]
fn stage_scroll_ignores_tiny_direct_differences() {
    let mut s = State::new();
    s.scroll_y = 50.0;
    let mut pos = ScrollPos::default();
    pos.max = [0.0, 100.0];
    pos.offset = [0.0, 50.1];
    pos.source = ScrollSource::Direct;
    let mut tx = Tx::default();
    s.stage_scrolled(pos, &mut tx);
    assert_eq!(s.scroll_y, 50.0);
}

#[test]
fn pill_scroll_tracks_extent_and_size() {
    let mut s = State::new();
    s.max_scroll_y = 100.0;
    s.scroll_y = 25.0;
    let mut pos = ScrollPos::default();
    pos.viewport = [400.0, 40.0];
    pos.max = [0.0, 60.0];
    pos.offset = [0.0, 10.0];
    let mut tx = Tx::default();
    s.pill_scrolled(pos, &mut tx);
    assert_eq!(s.pill_max_scroll_y, 60.0);
    assert_eq!(s.pill_target_scroll_y(), 15.0);
}

#[test]
fn pill_target_is_zero_until_both_extents_are_measured() {
    let mut s = State::new();
    assert_eq!(s.pill_target_scroll_y(), 0.0);
    s.max_scroll_y = 100.0;
    assert_eq!(s.pill_target_scroll_y(), 0.0);
    s.pill_max_scroll_y = 50.0;
    s.scroll_y = 20.0;
    assert_eq!(s.pill_target_scroll_y(), 10.0);
}

#[test]
fn visibility_and_close_adapters_keep_windows_in_sync() {
    let mut s = State::new();
    let mut tx = Tx::default();
    main_visibility(&mut s, true, &mut tx);
    floating_visibility(&mut s, true, &mut tx);
    floating_visibility(&mut s, false, &mut tx);

    s.set_view_mode(ViewMode::FloatingPill);
    assert!(matches!(
        floating_close_request(&mut s, &mut tx),
        CloseResponse::Defer
    ));
    assert_eq!(s.view_mode, ViewMode::Studio);
}

#[test]
fn floating_poll_adapter_delegates_to_state() {
    let mut s = State::new();
    let mut tx = Tx::default();
    assert!(!floating_poll(&mut s, 0.0, &mut tx));
}
