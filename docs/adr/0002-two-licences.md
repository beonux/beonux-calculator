<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0002: The arithmetic has a freer licence than the window

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

The window is under the GPL. The arithmetic is of use without it: in a terminal, on a website or in another desktop.

## Decision

`core` knows no window, has no package from outside, and is under `MIT OR Apache-2.0`. The window in `app` is under `GPL-3.0-or-later`.

## What follows

- Another project can take the arithmetic without taking the window.
- Nothing from `app` may move into `core`.
- `core` builds with Rust 1.85, that of Debian Stable. The window needs 1.92.
