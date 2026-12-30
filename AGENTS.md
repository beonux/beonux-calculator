# Instructions for beonux-calculator

A calculator in one window. Follow `sebastienrousseau/standards` and the rules of beonux-core.

- Work on `feat/v0.0.1`, never on `main`. Run `make check`, and `make window` when `app/` changes.
- `core` has no package and no window, and builds with Rust 1.85. `gtk4` is approved by name for the window (D139 in beonux-core), nothing else is.
- No answer is rounded in silence: `≈` stands before it.
- A test of the window types as GTK does, and sets the cursor after each key. Without that, a test passed while a real keyboard wrote every sum backwards.
