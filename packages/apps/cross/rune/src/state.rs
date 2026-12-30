//! Application state: script document, file identity, playback position and
//! presentation controls. File dialogs are modal through `rfd`, matching the
//! sibling Rune apps.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rune::{ScrollGlide, ScrollPos, ScrollSource, Spring, TextEdit, Tx};

use crate::script::{self, ScriptStats};

pub const PROMPTER_SCROLL_KEY: &str = "prompter-scroll";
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
            last_poll: None,
            notice: None,
            theme: ThemeMode::from_env(),
        }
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

    pub fn toggle_playing(&mut self, tx: &mut Tx) {
        if !self.playing && self.max_scroll_y > 1.0 && self.scroll_y >= self.max_scroll_y - 1.0 {
            self.scroll_y = 0.0;
            tx.scroll_to_instant(PROMPTER_SCROLL_KEY, 0.0, 0.0);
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
        tx.scroll_to_instant(PROMPTER_SCROLL_KEY, 0.0, 0.0);
    }

    pub fn jump_by(&mut self, amount: f32, tx: &mut Tx) {
        self.scroll_y = script::clamp(self.scroll_y + amount, 0.0, self.max_scroll_y.max(0.0));
        tx.scroll_to_instant(PROMPTER_SCROLL_KEY, 0.0, self.scroll_y);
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

    /// Frame-clock playback step. `time` is seconds since application start.
    pub fn poll(&mut self, time: f64, tx: &mut Tx) -> bool {
        let dt = self
            .last_poll
            .map(|last| (time - last).clamp(0.0, 0.1) as f32)
            .unwrap_or(0.0);
        self.last_poll = Some(time);
        if !self.playing {
            return false;
        }

        self.scroll_y += self.speed * dt;
        let mut finished = false;
        if self.max_scroll_y > 0.0 && self.scroll_y >= self.max_scroll_y {
            self.scroll_y = self.max_scroll_y;
            self.playing = false;
            finished = true;
        }
        tx.scroll_to_glide(
            PROMPTER_SCROLL_KEY,
            0.0,
            self.scroll_y,
            ScrollGlide::new().spring(PLAYBACK_SPRING).pre_jump(false),
        );
        if self.playing {
            // The scroll transaction itself is live; rebuilding the view every
            // display frame just to move the same text would waste the frame.
            tx.live_only();
            tx.wake_after(Duration::ZERO);
            false
        } else {
            if finished {
                self.notice = Some(Notice {
                    text: "End of script".to_string(),
                    is_error: false,
                });
            }
            finished
        }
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
