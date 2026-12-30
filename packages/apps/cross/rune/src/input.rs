//! Keyboard shortcuts shared by the studio window and the floating pill.

use rune::{Key, KeyEvent, Tx};

use crate::state::{State, ViewMode};

pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.view_mode == ViewMode::FloatingPill && (ev.key == Key::Escape || ev.is_command('w')) {
        s.set_view_mode(ViewMode::Studio);
        return true;
    }
    if ev.is_command('s') {
        s.save_prompting();
        return true;
    }
    if ev.is_command('o') {
        s.open_prompting();
        return true;
    }
    if ev.is_command('n') {
        s.new_script();
        return true;
    }
    if ev.is_command('p') {
        s.toggle_playing(tx);
        return true;
    }
    if ev.is_command('r') {
        s.reset(tx);
        return true;
    }
    if matches!(ev.key, Key::Text(ref text) if text == " ") && !ev.mods.cmd && !ev.mods.ctrl {
        s.toggle_playing(tx);
        return true;
    }
    false
}
