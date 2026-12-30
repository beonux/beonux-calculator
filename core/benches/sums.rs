// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long an answer takes. Each limit is about ten times what a laptop of 2020 needs, and passing it is a failure.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

use beonux_calculator_core::{Signs, Typed, show, turn, unit_named, work_out};

/// The fastest of five rounds, so that another program does not count.
fn is_fast(name: &str, limit: f64, rounds: u32, mut work: impl FnMut()) -> bool {
    let fastest = (0..5)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..rounds {
                work();
            }
            start.elapsed().as_secs_f64() * 1e6 / f64::from(rounds)
        })
        .fold(f64::INFINITY, f64::min);
    let good = fastest <= limit;
    let word = if good { "" } else { "  TOO SLOW" };
    println!("{name:<42} {fastest:>10.1} of {limit:>8.0} microseconds{word}");
    good
}

fn main() -> ExitCode {
    let signs = Signs::PLAIN;
    let third = work_out("1/3", signs).expect("a number");
    let (inch, metre) = (
        unit_named("inch").expect("a unit"),
        unit_named("metre").expect("a unit"),
    );
    let good = [
        is_fast("an everyday sum", 35.0, 2_000, || {
            black_box(work_out(black_box("(1250×1.2+7)÷3"), signs)).ok();
        }),
        is_fast("a third with 15 digits", 15.0, 2_000, || {
            black_box(show(black_box(&third), 15, signs));
        }),
        is_fast("inches in metres", 50.0, 2_000, || {
            black_box(turn(black_box(&third), inch, metre));
        }),
        is_fast("a key and its answer", 20.0, 2_000, || {
            let mut typed = Typed::new(signs);
            typed.add("12+3");
            black_box(typed.answer(None)).ok();
        }),
        is_fast("the square root of 2", 150.0, 200, || {
            black_box(work_out(black_box("√2"), signs)).ok();
        }),
        is_fast("the longest power that is worked out", 50_000.0, 2, || {
            black_box(work_out(black_box("2^9999/3^9999"), signs)).ok();
        }),
    ];
    if good.iter().all(|one| *one) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
