// SPDX-License-Identifier: GPL-3.0-or-later
//! Beonux Calculator.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use gtk::glib;
use gtk::prelude::*;

fn main() -> glib::ExitCode {
    beonux_calculator::app().run()
}
