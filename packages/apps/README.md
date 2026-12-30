# packages/apps — OpenPrompter client applications

Native OpenPrompter clients, organized by platform family. Every app renders
the same product contract: load a script, press play, read at a steady pace —
with drift-free wall-clock scrolling, mirror modes for beam-splitter rigs and
keyboard-first control. See [`docs/`](../../docs/README.md) for the product
specification.

## Platforms

| Path                        | App                                                                                                            | Status |
| --------------------------- | -------------------------------------------------------------------------------------------------------------- | ------ |
| [`cross/rune`](cross/rune/) | OpenPrompter — native Rust/[Rune](https://github.com/anomalyco/rune) teleprompter for macOS, Linux and Windows | active |

Future platforms slot in as sibling directories — `apps/mobile/…` — each as a
thin shell over the same playback and script logic, never a reimplementation
of it.
