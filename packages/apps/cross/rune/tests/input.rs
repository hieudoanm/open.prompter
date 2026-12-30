use open_prompter_rune::input::on_key;
use open_prompter_rune::state::{State, ViewMode};
use rune::{Key, KeyEvent, Mods, Tx};

fn command(c: char) -> KeyEvent {
    KeyEvent {
        key: Key::Command(c),
        mods: Mods::CMD,
    }
}

fn text(text: &str) -> KeyEvent {
    KeyEvent {
        key: Key::Text(text.to_string()),
        mods: Mods::NONE,
    }
}

#[test]
fn command_n_creates_a_new_script() {
    let mut s = State::new();
    s.script_edited();
    let mut tx = Tx::default();
    assert!(on_key(&mut s, &command('n'), &mut tx));
    assert_eq!(s.doc.text, "");
    assert!(!s.dirty);
    assert_eq!(s.path, None);
}

#[test]
fn command_p_and_space_toggle_playback() {
    let mut s = State::new();
    let mut tx = Tx::default();
    assert!(on_key(&mut s, &command('p'), &mut tx));
    assert!(s.playing);
    assert!(on_key(&mut s, &text(" "), &mut tx));
    assert!(!s.playing);
}

#[test]
fn modified_space_is_not_playback_toggle() {
    let mut s = State::new();
    let mut tx = Tx::default();
    let ev = KeyEvent {
        key: Key::Text(" ".to_string()),
        mods: Mods::CMD,
    };
    assert!(!on_key(&mut s, &ev, &mut tx));
    assert!(!s.playing);
}

#[test]
fn command_r_resets_playback() {
    let mut s = State::new();
    s.playing = true;
    s.scroll_y = 40.0;
    let mut tx = Tx::default();
    assert!(on_key(&mut s, &command('r'), &mut tx));
    assert!(!s.playing);
    assert_eq!(s.scroll_y, 0.0);
}

#[test]
fn escape_and_command_w_leave_floating_pill() {
    for ev in [
        KeyEvent {
            key: Key::Escape,
            mods: Mods::NONE,
        },
        command('w'),
    ] {
        let mut s = State::new();
        s.set_view_mode(ViewMode::FloatingPill);
        let mut tx = Tx::default();
        assert!(on_key(&mut s, &ev, &mut tx));
        assert_eq!(s.view_mode, ViewMode::Studio);
    }
}

#[test]
fn unrelated_keys_are_not_consumed() {
    let mut s = State::new();
    let mut tx = Tx::default();
    assert!(!on_key(&mut s, &text("x"), &mut tx));
}
