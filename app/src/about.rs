// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows behind the last lines of the menu: the guide, and the one on Calculator itself.

use beonux_look::about::{self, About};
use beonux_look::guide;
use gtk::prelude::*;

use crate::words::say;

/// The manual, which is a part of the program.
const MANUAL: &str = include_str!("USER-MANUAL.md");

/// Open the user guide beside the window of the app.
pub fn guide(over: &impl IsA<gtk::Window>) -> gtk::Window {
    guide::open(over, &say("Calculator User Guide"), MANUAL)
}

/// Open the window on the app over its own.
pub fn open(over: &impl IsA<gtk::Window>) -> gtk::Window {
    about::open(
        over,
        &About {
            title: &say("About Calculator"),
            name: &say("Calculator"),
            version: &say(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            sentence: &say("Works out a whole sum with exact fractions and converts units."),
            licence: &[
                say("© 2026 Sebastien Rousseau and Beonux contributors"),
                say(concat!("Free software, ", env!("CARGO_PKG_LICENSE"))),
            ]
            .join("\n"),
            page: (&say("Website"), "https://beonux.com"),
            close: &say("Close"),
        },
    )
}
