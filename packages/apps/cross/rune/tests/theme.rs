use open_prompter_rune::theme;

#[test]
fn builds_linear_kits_and_theme_colors() {
    let dark = theme::linear_kit(true);
    let light = theme::linear_kit(false);
    let _ = (dark.c.page, light.c.page);
    let _ = theme::accent();
    let _ = theme::stage_bg();
    let _ = theme::stage_fg();
    let _ = theme::success();
    let _ = theme::danger();
}

#[test]
fn alpha_overlay_replaces_alpha() {
    let color = theme::with_alpha(theme::accent(), 0.25);
    assert_eq!(color.a, 0.25);
}
