# Instructions for beonux-calculator

A calculator in one window. Follow `sebastienrousseau/standards` and the rules of beonux-core.

- Work on `feat/v0.0.1`, never on `main`. Run `make check`, and `make window` when `app/` changes.
- A release is called `beonux-calculator 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- `core` has no package and no window, and builds with Rust 1.85. `gtk4` is approved by name for the window (D139 in beonux-core), nothing else is.
- No answer is rounded in silence: `≈` stands before it.
- A test of the window types as GTK does, and sets the cursor after each key. Without that, a test passed while a real keyboard wrote every sum backwards.
