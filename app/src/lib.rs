// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of Beonux Calculator.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod app_menu;
mod icons;
mod keys;
mod past;
mod shape;
mod tell;
mod units;
mod window;
mod words;

use gtk::prelude::*;
use gtk::{gio, glib};

pub use tell::told;

/// The app, ready to run.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Calculator")
        .build();
    app.set_option_context_summary(Some(
        "  beonux-calculator sum TEXT   Write the answer to this sum, without a window",
    ));
    let quit = gio::SimpleAction::new("quit", None);
    let weak = app.downgrade();
    quit.connect_activate(move |_, _| {
        weak.upgrade().iter().for_each(|app| app.quit());
    });
    app.add_action(&quit);
    app.connect_startup(|app| {
        glib::set_application_name(&words::say("Calculator"));
        beonux_look::style::install(include_str!("style.css"));
        for (action, keys) in window::KEYS {
            app.set_accels_for_action(action, keys);
        }
    });
    app.connect_activate(window::Window::present);
    app
}
