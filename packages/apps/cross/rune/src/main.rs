use open_prompter_rune::{state::State, theme, view};
use rune::{App, AppSpec, Cx, El, Key, KeyEvent};

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn poll(s: &mut State, time: f64, tx: &mut rune::Tx) -> bool {
    s.poll(time, tx)
}

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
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

fn main() {
    let path = rune::extra_args().first().map(std::path::PathBuf::from);
    let spec = AppSpec {
        poll: Some(poll),
        on_key: Some(on_key),
        min_size: Some((900.0, 520.0)),
        ..AppSpec::without_init("OpenPrompter", (1180.0, 760.0), view_fn)
    };
    App::new(spec)
        .init(move || {
            let mut s = State::new();
            if let Some(path) = path {
                let _ = s.open(&path);
            }
            s
        })
        .run();
}
