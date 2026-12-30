//! The screen: file toolbar, script editor, teleprompter stage and status bar.
//! Styling follows the sibling Rune apps: a Linear-inspired muted shell with
//! compact ghost controls, rounded panes and a single accent color.

use rune::{
    col, el, row, text, Align, Color, Cursor, Cx, El, ScrollPos, ScrollSpec, SharedWindowSpec,
    TextStyle, WindowOptions,
};
use rune_kit::{Button, ButtonVariant, CodeEditor, ControlSize, Kit, Slider};

use crate::input;
use crate::script;
use crate::state::{
    floating_close_request, floating_poll, floating_visibility, State, ViewMode, FONT_MAX,
    FONT_MIN, MARGIN_MAX, MARGIN_MIN, PILL_SCROLL_KEY, SPEED_MAX, SPEED_MIN,
};
use crate::theme;

fn tool(label: impl Into<String>, on_press: impl Fn(&mut State) + 'static, k: &Kit) -> El {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(on_press)
        .build(k)
}

fn separator(k: &Kit) -> El {
    el().w(1.0).h(16.0).fill(k.c.border_muted)
}

fn top_bar(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(5.0)
        .child(
            Button::new(if s.editor_open { "‹" } else { "›" })
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.toggle_editor())
                .build(k)
                .key("editor-toggle"),
        )
        .child(
            col()
                .gap(1.0)
                .child(
                    text("OpenPrompter")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(
                    text(s.title())
                        .font(k.ty.caption())
                        .color(k.c.text_muted)
                        .truncate(),
                ),
        )
        .child(el().grow(1.0))
        .child(tool("New", |s| s.new_script(), k))
        .child(tool("Open…", |s| s.open_prompting(), k))
        .child(tool("Save", |s| s.save_prompting(), k))
        .child(separator(k))
        .child(
            Button::new("Pill")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.set_view_mode(ViewMode::FloatingPill))
                .build(k)
                .key("floating-pill-mode"),
        )
        .child(separator(k))
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("theme-toggle"),
        )
}

fn pane_label(label: &'static str, k: &Kit) -> El {
    text(label).font(k.ty.small_medium).color(k.c.text_muted)
}

fn editor_pane(s: &State, k: &Kit) -> El {
    let editor = CodeEditor::new(&s.doc)
        .label("Script source")
        .language("markdown")
        .wrap(true)
        .placeholder("Write or paste your script…")
        .on_edit(|s: &mut State| &mut s.doc)
        .on_change(|s: &mut State, _tx| s.script_edited())
        .width(None)
        .height(s.editor_h)
        .build(k);

    col()
        .key("editor-pane")
        .w(350.0)
        .h_full()
        .min_h(0.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(12.0)
        .px(12.0)
        .pt(10.0)
        .pb(12.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("SCRIPT", k))
                .child(el().grow(1.0))
                .child(
                    text(if s.dirty { "edited" } else { "saved" })
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                ),
        )
        .child(
            el().grow(1.0)
                .min_h(0.0)
                .w_full()
                .on_layout(|s: &mut State, rect: [f32; 4]| s.set_editor_height(rect[3]))
                .child(editor),
        )
}

struct ControlSlider {
    key: &'static str,
    label: &'static str,
    value: f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    value_text: String,
}

fn control_slider(
    spec: ControlSlider,
    on_change: impl Fn(&mut State, f32, bool) + 'static,
    k: &Kit,
) -> El {
    Slider::new(spec.key, spec.value)
        .range(spec.range)
        .keyboard_step(5.0)
        .label(spec.label)
        .hide_label()
        .control_size(ControlSize::Small)
        .width(spec.width)
        .value_text(spec.value_text)
        .on_change(on_change)
        .build(k)
}

fn transport_bar(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            Button::new(if s.playing { "Pause" } else { "Play" })
                .variant(ButtonVariant::Submit)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State, tx: &mut rune::Tx| s.toggle_playing(tx))
                .build(k)
                .key("play-toggle"),
        )
        .child(
            Button::new("Reset")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State, tx: &mut rune::Tx| s.reset(tx))
                .build(k),
        )
        .child(separator(k))
        .child(
            text(format!("Speed {:.0}", s.speed))
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .w(62.0),
        )
        .child(control_slider(
            ControlSlider {
                key: "speed",
                label: "Scroll speed",
                value: s.speed,
                range: SPEED_MIN..=SPEED_MAX,
                width: 128.0,
                value_text: format!("{:.0} points per second", s.speed),
            },
            |s, value, _done| s.set_speed(value),
            k,
        ))
        .child(
            text(format!("Type {:.0}", s.font_size))
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .w(56.0),
        )
        .child(control_slider(
            ControlSlider {
                key: "font-size",
                label: "Text size",
                value: s.font_size,
                range: FONT_MIN..=FONT_MAX,
                width: 108.0,
                value_text: format!("{:.0} point text", s.font_size),
            },
            |s, value, _done| s.set_font_size(value),
            k,
        ))
        .child(
            text(format!("Inset {:.0}", s.margin))
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .w(62.0),
        )
        .child(control_slider(
            ControlSlider {
                key: "margin",
                label: "Text inset",
                value: s.margin,
                range: MARGIN_MIN..=MARGIN_MAX,
                width: 92.0,
                value_text: format!("{:.0} point text inset", s.margin),
            },
            |s, value, _done| s.set_margin(value),
            k,
        ))
        .child(el().grow(1.0))
        .child(
            Button::new(s.mirror_label())
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.cycle_mirror())
                .build(k)
                .key("mirror-toggle"),
        )
}

fn prompt_text(s: &State) -> El {
    let content = if s.doc.text.trim().is_empty() {
        "Write or paste a script to begin."
    } else {
        s.doc.text.as_str()
    };
    let sx = if s.mirror_h { -1.0 } else { 1.0 };
    let sy = if s.mirror_v { -1.0 } else { 1.0 };
    text(content)
        .font(TextStyle::new(s.font_size, 560.0).lh(s.font_size * s.line_height))
        .color(theme::stage_fg())
        .align(Align::Center)
        .wrap()
        .w_full()
        .scale_xy(sx, sy)
        .key("prompt-text")
}

fn prompter_stage(s: &State, _k: &Kit) -> El {
    let spacer = (s.stage_h * 0.5).max(160.0);
    let accent = theme::accent();
    let scroller = col()
        .key("prompter-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .scroll_edge_fade(42.0)
        .on_scroll_offset_state(|s: &mut State, pos: ScrollPos, tx| s.stage_scrolled(pos, tx))
        .child(
            col()
                .w_full()
                .px(s.margin)
                .child(el().h(spacer))
                .child(prompt_text(s))
                .child(el().h(spacer)),
        );

    col()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(theme::stage_bg())
        .radius(12.0)
        .clip_rounded(12.0)
        .on_layout(|s: &mut State, rect: [f32; 4]| s.set_stage_size(rect[2], rect[3]))
        .child(scroller)
        .child(
            el().pin_frac(Some(0.0), Some(0.5), Some(0.0), None)
                .h(1.0)
                .fill(theme::with_alpha(accent, 0.44))
                .key("focus-line"),
        )
        .child(
            el().absolute_frac(0.0, 0.5)
                .w(5.0)
                .h(s.font_size * 1.2)
                .mt(s.font_size * -0.6)
                .fill(accent)
                .key("focus-left"),
        )
        .child(
            el().absolute_frac(1.0, 0.5)
                .w(5.0)
                .h(s.font_size * 1.2)
                .mt(s.font_size * -0.6)
                .ml(-5.0)
                .fill(accent)
                .key("focus-right"),
        )
}

fn prompter_pane(s: &State, k: &Kit) -> El {
    let status_color = if s.playing {
        theme::success()
    } else {
        k.c.text_faint
    };
    col()
        .key("prompter-pane")
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("PROMPTER", k))
                .child(el().grow(1.0))
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .padding(6.0)
                        .fill(theme::with_alpha(status_color, 0.10))
                        .border(1.0, theme::with_alpha(status_color, 0.20))
                        .radius(999.0)
                        .child(el().size(5.0, 5.0).fill(status_color).radius(3.0))
                        .child(
                            text(if s.playing { "Playing" } else { "Paused" })
                                .font(k.ty.caption())
                                .color(status_color),
                        ),
                ),
        )
        .child(transport_bar(s, k))
        .child(prompter_stage(s, k))
}

fn status_bar(s: &State, k: &Kit) -> El {
    let stats = s.stats();
    let estimate = script::format_duration(script::reading_seconds(stats.words, 165.0));
    let progress = (s.progress() * 100.0).round() as u32;
    let position = if s.playing {
        "scrolling".to_string()
    } else {
        format!("{progress}%")
    };
    let summary = format!(
        "{} words · {} lines · ~{} read · {}",
        stats.words, stats.lines, estimate, position
    );
    let notice = s
        .notice
        .as_ref()
        .map(|n| n.text.clone())
        .unwrap_or_default();
    let notice_color = if s.notice.as_ref().is_some_and(|n| n.is_error) {
        theme::danger()
    } else {
        k.c.text_muted
    };
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(text(summary).font(k.ty.text_small).color(k.c.text_muted))
        .child(
            text(shortcut_hint())
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
        .child(el().grow(1.0))
        .child(
            text(notice)
                .font(k.ty.text_small)
                .color(notice_color)
                .truncate(),
        )
}

fn shortcut_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘O open · ⌘S save · ⌘P play · ⌘R reset"
    } else {
        "Ctrl+O open · Ctrl+S save · Ctrl+P play · Ctrl+R reset"
    }
}

/// The whole window: toolbar, editor/prompter split, status bar.
pub fn view(s: &State, k: &Kit) -> El {
    let mut body = row().w_full().grow(1.0).min_h(0.0).gap(8.0);
    if s.editor_open {
        body = body.child(editor_pane(s, k));
    }
    body = body.child(prompter_pane(s, k));

    col().w_full().h_full().fill(k.c.page).child(
        col()
            .key("frame")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(8.0)
            .gap(6.0)
            // Clears the macOS traffic lights; harmless on other platforms.
            .child(el().h(14.0))
            .child(top_bar(s, k))
            .child(body)
            .child(status_bar(s, k)),
    )
}

pub const FLOATING_PILL_WINDOW_KEY: &str = "floating-pill";
pub const FLOATING_PILL_SIZE: (f32, f32) = (760.0, 72.0);

/// Hidden-at-start secondary window sharing the same document and playback
/// state. `launcher_panel` is transparent, borderless and non-activating on
/// macOS, and an ordinary hidden borderless window on other platforms.
pub fn floating_pill_window() -> SharedWindowSpec<State> {
    SharedWindowSpec::new(
        FLOATING_PILL_WINDOW_KEY,
        "OpenPrompter Floating Pill",
        FLOATING_PILL_SIZE,
        floating_pill_view,
    )
    .options(WindowOptions::launcher_panel().always_on_top(true))
    .keep_running()
    .poll(floating_poll)
    .on_key(input::on_key)
    .on_close_request(floating_close_request)
    .on_visibility(floating_visibility)
}

fn pill_tool(label: impl Into<String>, on_press: impl Fn(&mut State) + 'static, k: &Kit) -> El {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(on_press)
        .build(k)
}

fn pill_drag_handle(k: &Kit) -> El {
    let dot = || el().size(3.0, 3.0).radius(1.5).fill(k.c.text_faint);
    row()
        .key("pill-drag-handle")
        .label("Drag floating prompter")
        .hit()
        .window_drag()
        .cursor(Cursor::Grab)
        .w(20.0)
        .h(34.0)
        .center()
        .gap(4.0)
        .child(col().gap(4.0).child(dot()).child(dot()).child(dot()))
        .child(col().gap(4.0).child(dot()).child(dot()).child(dot()))
}

fn pill_prompt_text(s: &State) -> El {
    let content = if s.doc.text.trim().is_empty() {
        "Write or paste a script to begin."
    } else {
        s.doc.text.as_str()
    };
    let size = (s.font_size * 0.44).clamp(16.0, 26.0);
    let sx = if s.mirror_h { -1.0 } else { 1.0 };
    let sy = if s.mirror_v { -1.0 } else { 1.0 };
    text(content)
        .font(TextStyle::new(size, 560.0).lh(size * 1.22))
        .color(theme::stage_fg())
        .align(Align::Center)
        .wrap()
        .w_full()
        .scale_xy(sx, sy)
        .key("pill-prompt-text")
}

fn pill_script_strip(s: &State) -> El {
    let font_size = (s.font_size * 0.44).clamp(16.0, 26.0);
    let line_height = font_size * 1.22;
    let spacer = ((40.0 - line_height) * 0.5).max(4.0);
    col()
        .key(PILL_SCROLL_KEY)
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .h(40.0)
        .fill(theme::with_alpha(theme::stage_bg(), 0.62))
        .radius(20.0)
        .clip_rounded(20.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .scroll_edge_fade(8.0)
        .inert()
        .label("Compact script preview")
        .on_scroll_offset_state(|s: &mut State, pos: ScrollPos, tx| s.pill_scrolled(pos, tx))
        .child(
            col()
                .w_full()
                .px(12.0)
                .child(el().h(spacer))
                .child(pill_prompt_text(s))
                .child(el().h(spacer)),
        )
}

/// Compact capsule UI: draggable, glanceable script preview, transport,
/// speed adjustment, and an explicit return to the studio window.
pub fn floating_pill_view(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    let k = &kit;
    let status = if s.playing {
        theme::success()
    } else {
        k.c.text_faint
    };
    let capsule_fill = theme::with_alpha(k.c.layer_01, 0.94);
    let capsule_border = theme::with_alpha(k.c.border_muted, 0.88);

    col().w_full().h_full().padding(8.0).child(
        row()
            .key("floating-pill")
            .label("OpenPrompter floating pill")
            .w_full()
            .h_full()
            .items_center()
            .gap(7.0)
            .px(10.0)
            .fill(capsule_fill)
            .border(1.0, capsule_border)
            .radius(28.0)
            .shadow(6.0, 18.0, theme::with_alpha(Color::BLACK, 0.24))
            .child(pill_drag_handle(k))
            .child(
                el().size(7.0, 7.0)
                    .radius(4.0)
                    .fill(status)
                    .key("pill-status"),
            )
            .child(
                Button::new(if s.playing { "Pause" } else { "Play" })
                    .variant(ButtonVariant::Submit)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut State, tx: &mut rune::Tx| s.toggle_playing(tx))
                    .build(k)
                    .key("pill-play-toggle"),
            )
            .child(
                Button::new("↺")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut State, tx: &mut rune::Tx| s.reset(tx))
                    .build(k)
                    .key("pill-reset"),
            )
            .child(pill_script_strip(s))
            .child(pill_tool("−", |s| s.set_speed(s.speed - 8.0), k).key("pill-speed-down"))
            .child(
                text(format!("{:.0}", s.speed))
                    .font(k.ty.caption())
                    .color(k.c.text_muted)
                    .align(Align::Center)
                    .w(28.0),
            )
            .child(pill_tool("+", |s| s.set_speed(s.speed + 8.0), k).key("pill-speed-up"))
            .child(
                Button::new("Studio")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut State| s.set_view_mode(ViewMode::Studio))
                    .build(k)
                    .key("studio-mode"),
            ),
    )
}
