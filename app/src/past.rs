// SPDX-License-Identifier: GPL-3.0-or-later
//! The sums of this window. A sum that is pressed comes back, and nothing is kept when the window closes.

use gtk::prelude::*;

use crate::words::say;

/// The list, newest sum first.
#[derive(Debug, Clone)]
pub struct Past {
    /// Everything.
    pub all: gtk::Box,
    list: gtk::Box,
    empty: gtk::Label,
}

impl Past {
    /// A list that is not shown yet.
    pub fn new() -> Self {
        let empty = gtk::Label::builder()
            .label(say("Your sums appear here until you close the window."))
            .css_classes(["quiet"])
            .wrap(true)
            .vexpand(true)
            .build();
        let list = gtk::Box::new(gtk::Orientation::Vertical, 5);
        let room = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["past"])
            .vexpand(true)
            .visible(false)
            .build();
        all.append(&empty);
        all.append(&room);
        Self { all, list, empty }
    }

    /// Remember a sum and its answer. `again` hears when it is pressed.
    pub fn add(&self, sum: &str, answer: &str, again: impl Fn(&str) + 'static) {
        let line = |text: &str, class: &str| {
            gtk::Label::builder()
                .label(text)
                .css_classes([class])
                .xalign(1.0)
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::WordChar)
                .build()
        };
        let both = gtk::Box::new(gtk::Orientation::Vertical, 2);
        both.append(&line(sum, "quiet"));
        both.append(&line(answer, "name"));
        let button = gtk::Button::builder()
            .child(&both)
            .css_classes(["sum"])
            .tooltip_text(say("Use this sum again"))
            .build();
        let sum = sum.to_owned();
        button.connect_clicked(move |_| again(&sum));
        self.list.prepend(&button);
        self.empty.set_visible(false);
    }

    /// Forget all of them.
    pub fn clear(&self) {
        while let Some(line) = self.list.first_child() {
            self.list.remove(&line);
        }
        self.empty.set_visible(true);
    }
}
