<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Threat model (beonux-calculator)

The app reads no file, opens no address and starts no program. One thing comes from outside: a text that a person pastes, which somebody else may have written.

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | A long text stops the window | More than 4,000 bytes, 100 brackets or about 40,000 bits are refused | `a_hostile_input_ends_at_once` in [typed.rs](../core/tests/typed.rs) |
| T2 | A short text takes seconds, such as `2^9999/3^9999` | Numbers have a largest length, and the worst sums have a limit of time | `the_longest_numbers_have_an_answer_before_anybody_waits` in [typed.rs](../core/tests/typed.rs) |
| T3 | A text crashes the app | No unsafe code, and random texts with every pull request | [fuzz/checks/typed.rs](../fuzz/checks/typed.rs) |
| T4 | A pasted number is read as another one | A comma or point in a wrong place is refused | `a_number_is_read_as_its_language_writes_it` in [typed.rs](../core/tests/typed.rs) |
| T5 | A package from outside brings something bad | Versions and commits are pinned, and `cargo deny` checks them | [Cargo.lock](../Cargo.lock), [deny.toml](../deny.toml) |

## What is not stopped

- **Who looks at the screen.** The sum and the earlier ones are readable until the window closes.
- **The clipboard.** A copied answer can be read by other apps, as every copied text can.
- **GTK.** A fault in the toolkit is a fault of the window.

## Reports

A text that stops the window or gets a wrong answer is worth a report. [SECURITY.md](../SECURITY.md) says how to send one in private.
