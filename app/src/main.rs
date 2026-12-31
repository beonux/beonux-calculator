// SPDX-License-Identifier: GPL-3.0-or-later
//! Beonux Calculator.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use gtk::glib;

fn main() -> glib::ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match beonux_calculator::told(&words) {
        // The top bar asks for an answer. No window opens.
        Some(Ok(answer)) => {
            println!("{answer}");
            glib::ExitCode::SUCCESS
        }
        Some(Err(why)) => {
            eprintln!("{why}");
            glib::ExitCode::FAILURE
        }
        None => beonux_look::portal::run(&beonux_calculator::app()),
    }
}
