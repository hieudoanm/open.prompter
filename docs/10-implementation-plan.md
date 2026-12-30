# 10 — Implementation plan

## Done

- Crate skeleton: lib surface (`script`, `state`, `theme`, `view`) with tests
  exercisable headless; binary entry point

## Next

1. Playback engine wiring: clock injection in the shell, position derivation
2. Script loading via `rfd` dialog + drag-drop
3. Keyboard control map and hidden-during-playback controls
4. Mirror transforms and theme switching
5. Frameless/always-on-top window mode
6. Settings persistence under `~/.open.prompter`
7. Landing site package for downloads/docs

## Risks

- Rune is young and pinned by revision — API drift on upgrade; isolate usage
  in `view.rs`/`main.rs`
