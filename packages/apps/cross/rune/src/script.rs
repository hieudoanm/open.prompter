//! Pure script helpers shared by the app state and tests.

/// Seed document shown on first launch.
pub const SEED: &str = "Welcome to OpenPrompter.\n\nWrite or paste your script on the left, then press Play.\n\nUse the speed, text size, and margin controls to tune the reading surface. Mirror horizontally when using a beam-splitter teleprompter rig.\n\nKeyboard shortcuts: Command-O opens a script, Command-S saves it, Command-P toggles playback, and Command-R returns to the beginning.\n\nThis is your stage. Breathe, look at the lens, and speak naturally.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScriptStats {
    pub words: usize,
    pub chars: usize,
    pub lines: usize,
}

pub fn stats(text: &str) -> ScriptStats {
    ScriptStats {
        words: text.split_whitespace().count(),
        chars: text.chars().count(),
        lines: if text.is_empty() {
            0
        } else {
            text.lines().count()
        },
    }
}

/// Estimated reading time in seconds at `wpm` words per minute.
pub fn reading_seconds(words: usize, wpm: f32) -> f32 {
    if words == 0 || wpm <= 0.0 {
        0.0
    } else {
        words as f32 * 60.0 / wpm
    }
}

pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.clamp(min, max)
}

/// Approximate wrapped-line count for a prompter width. Rendering remains the
/// source of truth, but this gives state transitions and tests a deterministic
/// content estimate without needing a font measurer.
pub fn estimated_wrapped_lines(text: &str, width: f32, font_size: f32) -> usize {
    if text.is_empty() {
        return 1;
    }
    let chars_per_line = (width / (font_size * 0.52)).floor().max(8.0) as usize;
    text.lines()
        .map(|line| {
            let chars = line.chars().count();
            if chars == 0 {
                1
            } else {
                chars.div_ceil(chars_per_line)
            }
        })
        .sum()
}

pub fn format_duration(seconds: f32) -> String {
    let seconds = seconds.max(0.0).round() as u64;
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}
