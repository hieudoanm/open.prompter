//! Application state: script document, file identity, playback position and
//! presentation controls. File dialogs are modal through `rfd`, matching the
//! sibling Rune apps.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rune::{
    Align, CloseResponse, DisplayTarget, OverlayPlacement, ScreenEdge, ScrollGlide, ScrollPos,
    ScrollSource, Spring, TextEdit, Tx, WindowHandle,
};

use crate::script::{self, ScriptStats};

pub const PROMPTER_SCROLL_KEY: &str = "prompter-scroll";
pub const PILL_SCROLL_KEY: &str = "pill-prompter-scroll";
const PLAYBACK_SPRING: Spring = Spring::new(0.18, 0.0);
pub const SPEED_MIN: f32 = 20.0;
pub const SPEED_MAX: f32 = 240.0;
pub const FONT_MIN: f32 = 24.0;
pub const FONT_MAX: f32 = 84.0;
pub const MARGIN_MIN: f32 = 24.0;
pub const MARGIN_MAX: f32 = 180.0;

/// A transient status-bar message.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub text: String,
    pub is_error: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    /// The normal editor + full prompter window.
    Studio,
    /// A compact capsule floating near the top of the display.
    FloatingPill,
}

impl ViewMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Studio => "Studio",
            Self::FloatingPill => "Floating pill",
        }
    }
}

pub struct State {
    pub doc: TextEdit,
    /// File the script was loaded from / will save to (`None` = untitled).
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub playing: bool,
    /// Vertical playback position in points, mirrored into the scroll viewport.
    pub scroll_y: f32,
    /// Last measured maximum scroll extent.
    pub max_scroll_y: f32,
    /// Scroll speed in points per second.
    pub speed: f32,
    pub font_size: f32,
    /// Line-height multiplier.
    pub line_height: f32,
    /// Horizontal text inset inside the stage.
    pub margin: f32,
    pub mirror_h: bool,
    pub mirror_v: bool,
    pub editor_open: bool,
    pub stage_w: f32,
    pub stage_h: f32,
    pub editor_h: f32,
    pub view_mode: ViewMode,
    /// Last measured maximum scroll extent in the floating pill.
    pub pill_max_scroll_y: f32,
    pill_viewport_h: f32,
    pill_command_y: f32,
    main_window: Option<WindowHandle>,
    floating_window: Option<WindowHandle>,
    last_poll: Option<f64>,
    pub notice: Option<Notice>,
    pub theme: ThemeMode,
}

impl State {
    pub fn new() -> Self {
        Self {
            doc: TextEdit::new(script::SEED),
            path: None,
            dirty: false,
            playing: false,
            scroll_y: 0.0,
            max_scroll_y: 0.0,
            speed: 72.0,
            font_size: 46.0,
            line_height: 1.35,
            margin: 72.0,
            mirror_h: false,
            mirror_v: false,
            editor_open: true,
            stage_w: 0.0,
            stage_h: 0.0,
            editor_h: 420.0,
            view_mode: ViewMode::Studio,
            pill_max_scroll_y: 0.0,
            pill_viewport_h: 40.0,
            pill_command_y: f32::NAN,
            main_window: None,
            floating_window: None,
            last_poll: None,
            notice: None,
            theme: ThemeMode::from_env(),
        }
    }

    pub fn attach_main_window(&mut self, handle: WindowHandle) {
        self.main_window = Some(handle);
    }

    pub fn attach_floating_window(&mut self, handle: WindowHandle) {
        self.floating_window = Some(handle);
    }

    pub fn view_mode_label(&self) -> &'static str {
        self.view_mode.label()
    }

    /// Switches between the full studio window and the compact floating pill.
    /// Window handles are absent in headless tests, so the mode itself remains
    /// independently testable.
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        if self.view_mode == mode {
            return;
        }
        self.view_mode = mode;
        // Only the visible surface advances playback. Resetting the frame clock
        // prevents the hidden interval becoming one large playback jump.
        self.last_poll = None;
        match mode {
            ViewMode::FloatingPill => {
                if let Some(window) = &self.floating_window {
                    place_floating_window(window);
                    window.show();
                }
                if let Some(window) = &self.main_window {
                    window.hide();
                }
            }
            ViewMode::Studio => {
                if let Some(window) = &self.main_window {
                    window.open();
                }
                if let Some(window) = &self.floating_window {
                    window.hide();
                }
            }
        }
    }

    pub fn toggle_floating_pill(&mut self) {
        self.set_view_mode(match self.view_mode {
            ViewMode::Studio => ViewMode::FloatingPill,
            ViewMode::FloatingPill => ViewMode::Studio,
        });
    }

    pub fn stats(&self) -> ScriptStats {
        script::stats(&self.doc.text)
    }

    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "untitled.txt".to_string());
        if self.dirty {
            format!("{name} •")
        } else {
            name
        }
    }

    /// Records an edit from the code editor.
    pub fn script_edited(&mut self) {
        self.dirty = true;
    }

    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        self.doc = TextEdit::new(content);
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.playing = false;
        self.scroll_y = 0.0;
        self.notice = Some(Notice {
            text: format!("Opened {}", path.display()),
            is_error: false,
        });
        Ok(())
    }

    pub fn new_script(&mut self) {
        self.doc = TextEdit::new("");
        self.path = None;
        self.dirty = false;
        self.playing = false;
        self.scroll_y = 0.0;
        self.notice = Some(Notice {
            text: "New script".to_string(),
            is_error: false,
        });
    }

    pub fn save_to(&mut self, path: &Path) -> Result<(), String> {
        std::fs::write(path, &self.doc.text).map_err(|e| e.to_string())?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.notice = Some(Notice {
            text: format!("Saved {}", path.display()),
            is_error: false,
        });
        Ok(())
    }

    pub fn save_prompting(&mut self) {
        if let Some(path) = self.path.clone() {
            if let Err(error) = self.save_to(&path) {
                self.notice = Some(Notice {
                    text: error,
                    is_error: true,
                });
            }
            return;
        }
        self.save_as_prompting();
    }

    pub fn save_as_prompting(&mut self) {
        if let Some(path) = pick_save(&self.path) {
            if let Err(error) = self.save_to(&path) {
                self.notice = Some(Notice {
                    text: error,
                    is_error: true,
                });
            }
        }
    }

    pub fn open_prompting(&mut self) {
        if let Some(path) = pick_open() {
            if let Err(error) = self.open(&path) {
                self.notice = Some(Notice {
                    text: error,
                    is_error: true,
                });
            }
        }
    }

    pub fn toggle_editor(&mut self) {
        self.editor_open = !self.editor_open;
    }

    fn active_scroll_key(&self) -> &'static str {
        match self.view_mode {
            ViewMode::Studio => PROMPTER_SCROLL_KEY,
            ViewMode::FloatingPill => PILL_SCROLL_KEY,
        }
    }

    pub fn toggle_playing(&mut self, tx: &mut Tx) {
        if !self.playing && self.max_scroll_y > 1.0 && self.scroll_y >= self.max_scroll_y - 1.0 {
            self.scroll_y = 0.0;
            tx.scroll_to_instant(self.active_scroll_key(), 0.0, 0.0);
        }
        self.playing = !self.playing;
        self.last_poll = None;
        if self.playing {
            tx.wake_after(Duration::ZERO);
        }
    }

    pub fn reset(&mut self, tx: &mut Tx) {
        self.playing = false;
        self.scroll_y = 0.0;
        self.last_poll = None;
        tx.scroll_to_instant(self.active_scroll_key(), 0.0, 0.0);
    }

    pub fn jump_by(&mut self, amount: f32, tx: &mut Tx) {
        self.scroll_y = script::clamp(self.scroll_y + amount, 0.0, self.max_scroll_y.max(0.0));
        tx.scroll_to_instant(self.active_scroll_key(), 0.0, self.scroll_y);
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = script::clamp(speed, SPEED_MIN, SPEED_MAX);
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = script::clamp(size, FONT_MIN, FONT_MAX);
    }

    pub fn set_margin(&mut self, margin: f32) {
        self.margin = script::clamp(margin, MARGIN_MIN, MARGIN_MAX);
    }

    pub fn mirror_label(&self) -> &'static str {
        match (self.mirror_h, self.mirror_v) {
            (false, false) => "Mirror off",
            (true, false) => "Mirror H",
            (false, true) => "Mirror V",
            (true, true) => "Mirror HV",
        }
    }

    pub fn cycle_mirror(&mut self) {
        match (self.mirror_h, self.mirror_v) {
            (false, false) => self.mirror_h = true,
            (true, false) => {
                self.mirror_h = false;
                self.mirror_v = true;
            }
            (false, true) => self.mirror_h = true,
            (true, true) => {
                self.mirror_h = false;
                self.mirror_v = false;
            }
        }
    }

    /// Advances the canonical playback position. The position is measured in
    /// studio-stage points so playback duration stays stable when the compact
    /// pill lays the same script out at a different width and type size.
    fn advance_playback(&mut self, time: f64) -> bool {
        let dt = self
            .last_poll
            .map(|last| (time - last).clamp(0.0, 0.1) as f32)
            .unwrap_or(0.0);
        self.last_poll = Some(time);
        if !self.playing {
            return false;
        }

        self.scroll_y += self.speed * dt;
        if self.max_scroll_y > 0.0 && self.scroll_y >= self.max_scroll_y {
            self.scroll_y = self.max_scroll_y;
            self.playing = false;
            true
        } else {
            false
        }
    }

    fn finish_playback_frame(&mut self, finished: bool) -> bool {
        if finished {
            self.notice = Some(Notice {
                text: "End of script".to_string(),
                is_error: false,
            });
        }
        finished
    }

    fn glide_playback_scroll(key: &'static str, y: f32, tx: &mut Tx) {
        tx.scroll_to_glide(
            key,
            0.0,
            y,
            ScrollGlide::new().spring(PLAYBACK_SPRING).pre_jump(false),
        );
    }

    /// Frame-clock playback step for the studio window. `time` is seconds
    /// since application start.
    pub fn poll(&mut self, time: f64, tx: &mut Tx) -> bool {
        if self.view_mode != ViewMode::Studio {
            return false;
        }
        let finished = self.advance_playback(time);
        if self.playing || finished {
            Self::glide_playback_scroll(PROMPTER_SCROLL_KEY, self.scroll_y, tx);
        }
        if self.playing {
            // The scroll transaction itself is live; rebuilding the view every
            // display frame just to move the same text would waste the frame.
            tx.live_only();
            tx.wake_after(Duration::ZERO);
            false
        } else {
            self.finish_playback_frame(finished)
        }
    }

    /// Frame-clock playback step for the floating pill. The pill scales the
    /// canonical studio progress into its own measured scroll extent.
    pub fn poll_floating(&mut self, time: f64, tx: &mut Tx) -> bool {
        if self.view_mode != ViewMode::FloatingPill {
            return false;
        }
        let finished = self.advance_playback(time);
        let target = self.pill_target_scroll_y();
        if self.playing || finished {
            Self::glide_playback_scroll(PILL_SCROLL_KEY, target, tx);
            self.pill_command_y = target;
        } else if !same_scroll_target(self.pill_command_y, target) {
            // Paused poll frames are event-driven. Catching up here keeps the
            // compact viewport in sync after reset, open, jump, and type-size
            // changes without continuously redrawing the pill.
            tx.scroll_to_instant(PILL_SCROLL_KEY, 0.0, target);
            self.pill_command_y = target;
            tx.live_only();
        }
        if self.playing {
            tx.live_only();
            tx.wake_after(Duration::ZERO);
            false
        } else {
            self.finish_playback_frame(finished)
        }
    }

    /// The canonical playback progress mapped into the pill's scroll extent.
    pub fn pill_target_scroll_y(&self) -> f32 {
        if self.max_scroll_y <= 0.0 || self.pill_max_scroll_y <= 0.0 {
            0.0
        } else {
            self.progress() * self.pill_max_scroll_y
        }
    }

    /// Snap the studio viewport to the canonical playback position. Called
    /// when the studio window becomes visible again after pill playback.
    pub fn sync_stage_scroll(&mut self, tx: &mut Tx) {
        tx.scroll_to_instant(PROMPTER_SCROLL_KEY, 0.0, self.scroll_y);
    }

    /// Snap the pill viewport to the canonical playback position.
    pub fn sync_floating_scroll(&mut self, tx: &mut Tx) {
        let target = self.pill_target_scroll_y();
        tx.scroll_to_instant(PILL_SCROLL_KEY, 0.0, target);
        self.pill_command_y = target;
    }

    /// Tracks the real viewport extent and position. User scrolls become the
    /// playback position, so direct manipulation and Play stay in sync.
    pub fn stage_scrolled(&mut self, pos: ScrollPos, tx: &mut Tx) {
        let size_changed = (pos.viewport[0] - self.stage_w).abs() > 0.5
            || (pos.viewport[1] - self.stage_h).abs() > 0.5;
        self.stage_w = pos.viewport[0];
        self.stage_h = pos.viewport[1];
        self.max_scroll_y = pos.max[1].max(0.0);
        let y = pos.offset[1].clamp(0.0, self.max_scroll_y);
        // During playback `scroll_y` is the moving target, while `pos.offset`
        // is the spring's displayed position and intentionally trails it.
        // Feeding that lag back into the target would make the prompter stall.
        // Direct input, momentum, resize and other non-programmatic motion do
        // become the playback position so manual adjustment stays in sync.
        if pos.source != ScrollSource::Programmatic && (y - self.scroll_y).abs() > 0.25 {
            self.scroll_y = y;
        }
        if self.playing && self.max_scroll_y > 0.0 && self.scroll_y >= self.max_scroll_y - 0.5 {
            self.playing = false;
        }
        // Position bookkeeping is needed by playback, but while playing it does
        // not itself need a view commit: the scroll transaction is already live
        // and the transport UI does not read the moving position. Size changes
        // do commit because the stage uses its measured height for centering
        // space above and below the script. Paused direct scrolling also
        // commits so the progress readout follows the user.
        if !size_changed && self.playing {
            tx.live_only();
        }
    }

    /// Tracks the compact viewport's own extent. It is intentionally inert to
    /// direct scrolling; playback position remains canonical in studio points
    /// and is mapped proportionally into this smaller layout.
    pub fn pill_scrolled(&mut self, pos: ScrollPos, tx: &mut Tx) {
        let extent_changed = (pos.max[1].max(0.0) - self.pill_max_scroll_y).abs() > 0.5;
        let size_changed = (pos.viewport[1] - self.pill_viewport_h).abs() > 0.5;
        self.pill_max_scroll_y = pos.max[1].max(0.0);
        self.pill_viewport_h = pos.viewport[1];
        if extent_changed || size_changed {
            self.sync_floating_scroll(tx);
        }
        tx.live_only();
    }

    pub fn set_stage_size(&mut self, w: f32, h: f32) {
        if w.is_finite() && w > 0.0 {
            self.stage_w = w;
        }
        if h.is_finite() && h > 0.0 {
            self.stage_h = h;
        }
    }

    pub fn set_editor_height(&mut self, h: f32) {
        if h.is_finite() && h > 0.0 && (h - self.editor_h).abs() > 0.5 {
            self.editor_h = h;
        }
    }

    pub fn progress(&self) -> f32 {
        if self.max_scroll_y <= 0.0 {
            0.0
        } else {
            (self.scroll_y / self.max_scroll_y).clamp(0.0, 1.0)
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

fn same_scroll_target(a: f32, b: f32) -> bool {
    a.is_finite() && (a - b).abs() <= 0.5
}

fn place_floating_window(window: &WindowHandle) {
    window.place(
        DisplayTarget::Primary,
        OverlayPlacement::Edge {
            edge: ScreenEdge::Top,
            margin: 36.0,
            align: Align::Center,
            inset: 0.0,
        },
    );
}

/// Shared-window poll adapter (`SharedWindowSpec` carries a function pointer).
pub fn floating_poll(s: &mut State, time: f64, tx: &mut Tx) -> bool {
    s.poll_floating(time, tx)
}

/// Re-sync the compact viewport whenever the pill is shown.
pub fn floating_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    if visible {
        s.sync_floating_scroll(tx);
    }
}

/// A close request on the pill means "leave the compact mode", not "strand
/// the app with every window hidden".
pub fn floating_close_request(s: &mut State, _tx: &mut Tx) -> CloseResponse {
    s.set_view_mode(ViewMode::Studio);
    CloseResponse::Defer
}

/// Re-sync the full stage whenever the studio window returns from pill mode.
pub fn main_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    if visible && s.view_mode == ViewMode::Studio {
        s.sync_stage_scroll(tx);
    }
}

fn pick_open() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Script", &["txt", "md", "text"])
        .add_filter("All files", &["*"])
        .pick_file()
}

fn pick_save(path: &Option<PathBuf>) -> Option<PathBuf> {
    let name = path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "script.txt".to_string());
    rfd::FileDialog::new()
        .set_file_name(name)
        .add_filter("Text", &["txt"])
        .add_filter("Markdown", &["md"])
        .save_file()
}
