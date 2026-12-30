use open_prompter_rune::{
    input,
    state::{main_visibility, State},
    theme, view,
};
use rune::{App, AppSpec, Cx, El};

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn poll(s: &mut State, time: f64, tx: &mut rune::Tx) -> bool {
    s.poll(time, tx)
}

fn main() {
    let path = rune::extra_args().first().map(std::path::PathBuf::from);
    let spec = AppSpec {
        poll: Some(poll),
        on_key: Some(input::on_key),
        min_size: Some((900.0, 520.0)),
        ..AppSpec::without_init("OpenPrompter", (1180.0, 760.0), view_fn)
    };

    let mut app = App::new(spec);
    let floating_window = app.shared_window(view::floating_pill_window());
    let app_handle = app.handle();
    let window_updates = app_handle.clone();
    let initial_floating_window = floating_window.clone();

    app.init(move || {
        let mut s = State::new();
        s.attach_floating_window(initial_floating_window);
        if let Some(path) = path {
            let _ = s.open(&path);
        }
        s
    })
    .on_window(move |window| {
        let window = window.clone();
        window_updates.update(move |s: &mut State, _tx| {
            s.attach_main_window(window);
        });
    })
    .on_visibility(main_visibility)
    .run();
}
