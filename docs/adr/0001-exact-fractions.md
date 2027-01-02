<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0001: Exact fractions instead of floating point

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Most calculators work with floating point numbers. `0.1 + 0.2` is then a little more than 0.3, and a third times three may not be one. People blame themselves for such answers.

## Decision

A number is a fraction of two whole numbers of any length. Only the root that never ends is rounded, after 40 digits. An answer that had to be rounded for the window begins with `≈`.

## What follows

- An answer is right, or it says that it is rounded.
- Long numbers take time, so their length has a limit, and a benchmark holds it.
- There are no sines and no logarithms in 0.0.1: their values are no fractions.
