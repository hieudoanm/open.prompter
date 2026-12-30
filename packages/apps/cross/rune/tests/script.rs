use open_prompter_rune::script;

#[test]
fn stats_count_words_chars_and_lines() {
    let stats = script::stats("one two\nthree");
    assert_eq!(stats.words, 3);
    assert_eq!(stats.lines, 2);
    assert_eq!(stats.chars, 13);
}

#[test]
fn empty_stats_are_zero() {
    assert_eq!(script::stats(""), script::ScriptStats::default());
}

#[test]
fn reading_time_uses_words_per_minute() {
    assert_eq!(script::reading_seconds(330, 165.0), 120.0);
    assert_eq!(script::reading_seconds(0, 165.0), 0.0);
}

#[test]
fn duration_format_is_minutes_and_seconds() {
    assert_eq!(script::format_duration(61.0), "1:01");
    assert_eq!(script::format_duration(0.0), "0:00");
}

#[test]
fn wrapped_lines_counts_blank_lines_and_overflow() {
    assert_eq!(script::estimated_wrapped_lines("", 400.0, 40.0), 1);
    assert_eq!(script::estimated_wrapped_lines("abc", 400.0, 40.0), 1);
    assert!(script::estimated_wrapped_lines("abcdefghijklmnopqrstuvwxyz", 90.0, 40.0) > 1);
}
